//! A match against the AI, headless (SPECS.md sections 4, 5.4, 6.7, 7.4,
//! 7.5, 7.7, 8.9 to 8.11, 12.4, 13.2, 13.3 and 13.7).
//!
//! Every test drives the public interface of a [`Session`] with a fake clock
//! and a fixed random source (R5.2, R5.3). Expected values come from the
//! spec, from `sim` and `protocol` applied to the match's inputs (the hashes
//! of section 7.4, the rules of section 8), or from a hand calculation.
//!
//! Steps 7 and 8 of the tick may still be empty while this file is written,
//! so no test depends on a projectile landing or on who wins a battle that
//! has units on both sides: such a battle is compared with `sim` run on the
//! same inputs. A battle with units on one side only is over after one tick
//! (R8.15).

mod api {
    pub use session::*;
}
mod support;

use std::ops::{Deref, DerefMut};

use ai::Opponent;
use protocol::event::{EventKind, EventSeat, LpChange, PhaseName, PlayerCount};
use protocol::hash::{
    card_offer_seed, plan_commitment, random_wall_layout, round_seed, wild_drop_seed,
};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, FileSeat, MatchOutcome, NOBODY,
    OutReason, decode_match_file, encode_match_file,
};
use protocol::message::{AiLevel, BattleSpeed, MatchSettings, PhaseKind, SeatKind};
use protocol::plan::{decode_round_plan, encode_ban_list, encode_round_plan};
use protocol::{Commitment, EventContext, EventLevel, GameEvent, MatchFile, MatchId, StateDigest};
use session::draft::{DraftEdit, EditRefusal};
use session::match_flow::BattlePacer;
use session::replay::{Stepper, stop_tick};
use session::view::{
    BanStage, BanView, BuildStage, BuildView, Confirmation, EscapeOptions, GameOverView,
    MatchCheck, MatchEnd, MatchView, OnlineView, PhaseView, Place, PlayMode, PlayerView,
    ResultClock, RevealedBan, RoundCheck, RoundSummary, TickDigest,
};
use session::{
    Command, FLOW_CONSTANTS, Output, PresentationEvent, Refusal, Session, SessionConfig,
    StartBlocked, SurrenderBlocked,
};
use sim::data::{Asks, Card, SKIP_GOLD, card_row};
use sim::rules::{
    MatchDecision, apply_plan, apply_round_result, begin_round, card_cost, deal_offer,
    match_decision, new_match, new_match_with, record_statistics, round_result, validate_plan,
};
use sim::state::{BattleStatus, TickFrame, create_battle, step};
use sim::{
    BattleState, Fx, HeldCard, LayoutId, MatchState, PackId, PlannedBeacon, RoundPlan, Slot,
    TeamId, UnitId, UnitKind, Vec2, WallLayoutId,
};
use support::{
    CountingSource, Solo, VERSION, ai_seat, buy, digest_of, drawn, nonce_at, person_seat,
};

// ---------------------------------------------------------------------------
// The fake clock, the fixed random source and a session that is driven by
// both.
// ---------------------------------------------------------------------------

/// The match ID a session draws when `from` bytes were drawn before it.
fn match_id_at(from: usize) -> MatchId {
    MatchId(drawn(from))
}

/// The settings a lobby opens with: no walls, no draft/ban.
const PLAIN: MatchSettings = MatchSettings {
    walls: 0,
    draft_ban: false,
    ..MatchSettings::against_ai_start()
};

/// The flow's timers, in the unit of the clock.
const BAN_MS: u64 = FLOW_CONSTANTS.ban_phase_ms as u64;
const SHOW_BANS_MS: u64 = FLOW_CONSTANTS.show_bans_ms as u64;
const BUILD_MS: u64 = FLOW_CONSTANTS.build_phase_ms as u64;
const RESULT_MS: u64 = FLOW_CONSTANTS.result_screen_ms as u64;

/// A session with its fake clock, and everything its updates returned: the
/// rig the match flow's tests share, with every update's whole output kept
/// too.
struct Run {
    solo: Solo,
    outputs: Vec<Output>,
}

impl Deref for Run {
    type Target = Solo;

    fn deref(&self) -> &Solo {
        &self.solo
    }
}

impl DerefMut for Run {
    fn deref_mut(&mut self) -> &mut Solo {
        &mut self.solo
    }
}

impl Run {
    /// A session at the main menu, with a counting source that starts at 0.
    /// Its clock starts at an arbitrary time since the program started.
    fn with(corrupt_tick: Option<u32>) -> Run {
        let config = SessionConfig {
            game_version: VERSION.to_string(),
            corrupt_tick,
        };
        let mut run = Run {
            solo: Solo::new(config, 5_000),
            outputs: Vec::new(),
        };
        run.step(0);
        run
    }

    /// A match against the AI with the plain settings, in Build 1, whose
    /// random source starts at `first` in place of 0: another match ID and
    /// other nonces, so other offers.
    fn started_from(first: u8) -> Run {
        Run::started_from_with(first, PLAIN)
    }

    /// [`Run::started_from`] with `settings` in place of the plain ones.
    fn started_from_with(first: u8, settings: MatchSettings) -> Run {
        let config = SessionConfig {
            game_version: VERSION.to_string(),
            corrupt_tick: None,
        };
        let mut solo = Solo::new(config.clone(), 5_000);
        solo.session = Session::new(config, Box::new(CountingSource(first)));
        let mut run = Run {
            solo,
            outputs: Vec::new(),
        };
        run.step(0);
        run.ok(Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        });
        if settings != PLAIN {
            run.ok(Command::SetMatchSettings(settings));
        }
        run.ok(Command::SetReady(true));
        run.ok(Command::StartMatch);
        run.step(0);
        run
    }

    fn new() -> Run {
        Run::with(None)
    }

    /// A session in the lobby against the AI, with `settings` and the local
    /// player ready.
    fn in_lobby(settings: MatchSettings, corrupt_tick: Option<u32>) -> Run {
        let mut run = Run::with(corrupt_tick);
        run.ok(Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        });
        if settings != PLAIN {
            run.ok(Command::SetMatchSettings(settings));
        }
        run.ok(Command::SetReady(true));
        run
    }

    /// A match against the AI with `settings`, just started: what `Start`
    /// caused is already collected.
    fn started_with(settings: MatchSettings) -> Run {
        let mut run = Run::in_lobby(settings, None);
        run.ok(Command::StartMatch);
        run.step(0);
        run
    }

    /// A match against the AI with the plain settings, in Build 1.
    fn started() -> Run {
        Run::started_with(PLAIN)
    }

    /// Lets `dt_ms` of real time pass and updates the session once.
    fn step(&mut self, dt_ms: u64) -> Output {
        let output = self.solo.step(dt_ms);
        self.outputs.push(output.clone());
        output
    }

    /// Gives a command that must be refused, and answers why it was.
    fn refused(&mut self, command: Command) -> Refusal {
        let shown = format!("{command:?}");
        self.session
            .command(command)
            .expect_err(&format!("{shown} was carried out"))
    }

    /// The state of section 4.1 the match is in, or `None` outside a match.
    fn phase(&self) -> Option<PhaseName> {
        match self.session.view().place {
            Place::Match(view) => Some(view.phase.name()),
            _ => None,
        }
    }

    /// The match state (R8.17) as the view shows it.
    fn state(&self) -> MatchState {
        self.in_match(|view| view.state.clone())
    }

    /// The Build view's parts that do not borrow.
    fn build(&self) -> (u32, Option<u32>, BuildStage, RoundPlan, bool) {
        self.in_match(|view| match &view.phase {
            PhaseView::Build(build) => (
                build.round,
                build.timer_left_ms,
                build.stage,
                build.plan.clone(),
                build.can_undo,
            ),
            other => panic!("not in a build phase: {other:?}"),
        })
    }

    /// The battle state of the Battle view.
    fn battle(&self) -> BattleState {
        self.in_match(|view| match &view.phase {
            PhaseView::Battle(battle) => battle.battle.clone(),
            other => panic!("not in a battle: {other:?}"),
        })
    }

    /// The clock of the Result view.
    fn result_clock(&self) -> ResultClock {
        self.in_match(|view| match &view.phase {
            PhaseView::Result(result) => result.clock,
            other => panic!("not on the Result screen: {other:?}"),
        })
    }

    /// The Game over view's parts that do not borrow. The
    /// third is the digest of the match so far, which the debug overlay
    /// shows as the match's result code (section 13.7).
    fn game_over(&self) -> (MatchEnd, Vec<RoundSummary>, Option<StateDigest>, bool) {
        self.in_match(|view| match &view.phase {
            PhaseView::GameOver(GameOverView {
                end,
                rounds,
                rematch_available,
                ..
            }) => (
                *end,
                rounds.to_vec(),
                view.match_check.map(|check| check.digest),
                *rematch_available,
            ),
            other => panic!("not on Game over: {other:?}"),
        })
    }

    /// Updates with `dt_ms` per update until `done` holds, at most `most`
    /// times.
    fn until(&mut self, dt_ms: u64, most: u32, done: impl Fn(&Run) -> bool) {
        for _ in 0..most {
            if done(self) {
                return;
            }
            self.step(dt_ms);
        }
        assert!(done(self), "not reached after {most} updates");
    }

    /// Plays one round in which the local player buys nothing: lock in, the
    /// battle (one tick: only the AI has units, if anyone), and Continue.
    /// Returns the match file saved after the Result screen.
    fn quick_round(&mut self) -> MatchFile {
        let files_before = self.files.len();
        self.ok(Command::LockIn);
        self.step(0);
        assert_eq!(self.phase(), Some(PhaseName::Battle));
        self.step(34);
        assert_eq!(self.phase(), Some(PhaseName::Result));
        self.ok(Command::Continue);
        self.step(0);
        assert_eq!(self.files.len(), files_before + 1);
        self.files[files_before].clone()
    }
}

/// The events of the normal level: the table of section 13.2 without the
/// four detail events.
fn normal(events: &[GameEvent]) -> Vec<GameEvent> {
    events
        .iter()
        .filter(|event| event.kind.level() == EventLevel::Normal)
        .cloned()
        .collect()
}

/// The names of the normal-level events, in order.
fn names(events: &[GameEvent]) -> Vec<&'static str> {
    normal(events)
        .iter()
        .map(|event| event.kind.name())
        .collect()
}

/// The states entered, in order: the `phase` of every `phase_started`.
fn phases_started(events: &[GameEvent]) -> Vec<PhaseName> {
    events
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::PhaseStarted { phase } => Some(phase),
            _ => None,
        })
        .collect()
}

/// The context of an event inside a match but outside a round.
fn in_match_context(match_id: MatchId) -> EventContext {
    EventContext {
        match_id: Some(match_id),
        ..EventContext::default()
    }
}

/// The context of an event inside a round.
fn in_round(match_id: MatchId, round: u32, attempt: u8) -> EventContext {
    EventContext {
        match_id: Some(match_id),
        round: Some(round),
        attempt: Some(attempt),
        tick: None,
    }
}

/// The context of an event inside a battle.
fn at_tick(match_id: MatchId, round: u32, attempt: u8, tick: u32) -> EventContext {
    EventContext {
        tick: Some(tick),
        ..in_round(match_id, round, attempt)
    }
}

fn event(context: EventContext, kind: EventKind) -> GameEvent {
    GameEvent { context, kind }
}

/// How many units of the battle each player has that satisfy `counted`, in
/// slot order.
fn counts(battle: &BattleState, counted: impl Fn(&sim::Unit) -> bool) -> Vec<PlayerCount> {
    battle
        .players
        .iter()
        .map(|player| PlayerCount {
            player: player.slot,
            count: battle
                .units
                .iter()
                .filter(|unit| unit.owner == player.slot && counted(unit))
                .count() as u32,
        })
        .collect()
}

/// A duel's match state at the start of Build 1 (R8.20).
fn build_one_state(walls: WallLayoutId) -> MatchState {
    let mut state = new_match(LayoutId::Duel, walls);
    begin_round(&mut state);
    state
}

// ---------------------------------------------------------------------------
// Section 4.3 and section 10.3: the lobby against the AI.
// ---------------------------------------------------------------------------
/// R16.11 for a duel: the winner first and the other player second; with no
/// winner (a draw, or a match that could not be verified) both share first
/// place.
fn duel_placings(winner: Option<u8>) -> Vec<protocol::event::Placing> {
    let placing = |player: u8, place: u8| protocol::event::Placing {
        player: Slot(player),
        place,
    };
    match winner {
        Some(winner) => vec![placing(winner, 1), placing(1 - winner, 2)],
        None => vec![placing(0, 1), placing(1, 1)],
    }
}

/// Section 4.3: "Play against the AI opens the same lobby with the AI in
/// the second seat and no network session." Section 10.3: "seat 1 reads AI
/// opponent and READY; there is no invite."
#[test]
fn section_4_3_play_against_the_ai_opens_the_lobby_with_the_ai_in_the_second_seat() {
    let mut run = Run::new();
    assert_eq!(run.session.view().place, Place::Menu);

    run.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });

    let view = run.session.view();
    // No network session: nothing hosted or joined, no invite, no chat.
    assert_eq!(view.online, OnlineView::default());
    let Place::Lobby(lobby) = view.place else {
        panic!("the lobby did not open");
    };
    assert_eq!(lobby.mode, PlayMode::AgainstAi);
    assert_eq!(lobby.local_slot, Slot(0));
    assert_eq!(lobby.lobby.layout, LayoutId::Duel as u8);
    assert_eq!(lobby.lobby.settings, PLAIN);
    assert_eq!(
        lobby.lobby.seats,
        vec![person_seat(0, "Player 1", 1, false), ai_seat(1, "Anvil", 2)]
    );
    // Section 10.3, "Not all ready".
    assert_eq!(lobby.start, Err(StartBlocked::NotAllReady));

    // Opening a lobby against the AI asks nothing of the transport and
    // writes no event.
    assert_eq!(run.step(16), Output::default());
}

/// R7.6 and section 10.1: a name is trimmed, stripped of control characters
/// and cut to 24 characters.
#[test]
fn r7_6_the_display_name_is_trimmed_stripped_and_cut() {
    let mut run = Run::new();
    run.ok(Command::PlayAgainstAi {
        name: "  NAME\u{7} 0123456789012345678901234567890 \n".to_string(),
    });
    let Place::Lobby(lobby) = run.session.view().place else {
        panic!("the lobby did not open");
    };
    let name = &lobby.lobby.seats[0].name;
    assert_eq!(name, "NAME 0123456789012345678");
    assert_eq!(
        name.chars().count(),
        FLOW_CONSTANTS.display_name_max_chars as usize
    );
}

/// Section 10.3 (A190): against the AI the player changes their name in the
/// lobby too; it is cleaned, the AI's seat and every ready stay, and in a
/// match the command is refused.
#[test]
fn section_10_3_the_name_changes_in_the_lobby_against_the_ai() {
    let mut run = Run::new();
    run.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    let seats = |run: &Run| match run.session.view().place {
        Place::Lobby(lobby) => lobby.lobby.seats.clone(),
        other => panic!("not in the lobby: {other:?}"),
    };
    let before = seats(&run);
    run.ok(Command::SetReady(true));
    run.ok(Command::SetName("  Kestrel\u{7} ".to_string()));
    let after = seats(&run);
    assert_eq!(after[0].name, "Kestrel");
    assert!(after[0].ready);
    assert_eq!(after[1], before[1]);
    run.ok(Command::StartMatch);
    assert_eq!(
        run.refused(Command::SetName("Wren".to_string())),
        Refusal::NotNow
    );
}

/// Section 10.3: the controls of the lobby and the reason each is refused.
#[test]
fn section_10_3_the_lobby_against_the_ai_and_its_refusals() {
    let mut run = Run::new();
    run.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    let lobby_now = |run: &Run| match run.session.view().place {
        Place::Lobby(lobby) => (lobby.lobby.clone(), lobby.start),
        other => panic!("not in the lobby: {other:?}"),
    };

    // "Start is possible when every seat of the layout is filled and ready,
    // the host's own included" (section 7.3).
    assert_eq!(
        run.refused(Command::StartMatch),
        Refusal::Start(StartBlocked::NotAllReady)
    );
    // A lobby is open already.
    assert_eq!(
        run.refused(Command::PlayAgainstAi {
            name: "Player 1".to_string()
        }),
        Refusal::NotNow
    );

    // "Entry taken: a swatch another player holds ... cannot be picked."
    assert_eq!(run.refused(Command::SetColour(2)), Refusal::ColourTaken);
    // The entries are 1 to 8 (section 12.6).
    assert_eq!(run.refused(Command::SetColour(0)), Refusal::NotNow);
    assert_eq!(run.refused(Command::SetColour(9)), Refusal::NotNow);
    run.ok(Command::SetColour(5));
    assert_eq!(lobby_now(&run).0.seats[0].colour, 5);
    assert_eq!(lobby_now(&run).0.seats[1].colour, 2);
    // The entry the player holds is not taken by another.
    run.ok(Command::SetColour(5));

    // Ready toggles; with every seat ready Start is enabled.
    run.ok(Command::SetReady(true));
    assert!(lobby_now(&run).0.seats[0].ready);
    assert_eq!(lobby_now(&run).1, Ok(()));
    run.ok(Command::SetReady(false));
    assert_eq!(lobby_now(&run).1, Err(StartBlocked::NotAllReady));
    run.ok(Command::SetReady(true));

    // "A setting changed: every READY clears." The AI's seat reads READY
    // whatever happens.
    let changed = MatchSettings {
        walls: 3,
        draft_ban: true,
        ..MatchSettings::against_ai_start()
    };
    run.ok(Command::SetMatchSettings(changed));
    let (lobby, start) = lobby_now(&run);
    assert_eq!(lobby.settings, changed);
    assert!(!lobby.seats[0].ready);
    assert!(lobby.seats[1].ready);
    assert_eq!(start, Err(StartBlocked::NotAllReady));
    // The walls setting is 0 to 6 (section 7.2).
    assert_eq!(
        run.refused(Command::SetMatchSettings(MatchSettings {
            walls: 7,
            ..changed
        })),
        Refusal::NotNow
    );
    assert_eq!(lobby_now(&run).0.settings, changed);

    // What belongs to a match is refused in the lobby.
    for command in [
        Command::ToggleBan(UnitKind::Sniper),
        Command::ConfirmBans,
        Command::Draft(DraftEdit::Undo),
        Command::LockIn,
        Command::SetSpeed(BattleSpeed::X2),
        Command::Continue,
        Command::SetRematch(true),
        Command::SetPaused(true),
        Command::Surrender,
    ] {
        assert_eq!(run.refused(command.clone()), Refusal::NotNow, "{command:?}");
    }

    // Nothing of this wrote an event or a file.
    assert_eq!(run.step(16), Output::default());

    // "Leave ... The main menu."
    run.ok(Command::Leave);
    assert_eq!(run.session.view().place, Place::Menu);

    // A new lobby starts afresh.
    run.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    let (lobby, _) = lobby_now(&run);
    assert_eq!(lobby.settings, PLAIN);
    assert_eq!(lobby.seats[0].colour, 1);
    assert!(!lobby.seats[0].ready);
}

/// Section 4.1: at the main menu there is no lobby and no match, so nothing
/// of either can be done.
#[test]
fn the_main_menu_refuses_every_command_of_a_lobby_or_a_match() {
    let mut run = Run::new();
    for command in [
        Command::SetColour(3),
        Command::SetReady(true),
        Command::SetMatchSettings(PLAIN),
        Command::StartMatch,
        Command::ToggleBan(UnitKind::Sniper),
        Command::ConfirmBans,
        Command::Draft(DraftEdit::Undo),
        Command::LockIn,
        Command::SetSpeed(BattleSpeed::X2),
        Command::Continue,
        Command::SetRematch(true),
        Command::SetPaused(true),
        Command::Surrender,
        Command::Leave,
    ] {
        assert_eq!(run.refused(command.clone()), Refusal::NotNow, "{command:?}");
    }
    assert_eq!(run.session.view().place, Place::Menu);
    assert_eq!(run.step(16), Output::default());
}

// ---------------------------------------------------------------------------
// Section 7.3: Start.
// ---------------------------------------------------------------------------

/// Section 20.10 and R17.16: the view's planning picture is the board as the
/// draft leaves it, worked out again by the session after each edit and kept
/// between: the player with the packs of the draft, and their units' first
/// targets.
#[test]
fn the_planning_picture_follows_each_edit_of_the_draft() {
    let mut run = Run::in_lobby(PLAIN, None);
    run.ok(Command::StartMatch);
    run.step(0);
    let picture = |run: &Run| {
        let view = run.session.view();
        let Place::Match(in_match) = &view.place else {
            panic!("a match");
        };
        let PhaseView::Build(build) = &in_match.phase else {
            panic!("a build phase");
        };
        let kept = build.planning.expect("the session keeps the picture");
        // It is the one any reader works out for the same state and plan.
        let again = session::view::PlanningPicture::of(in_match.state, Slot(0), &[], build.plan);
        assert_eq!(*kept, again);
        kept.clone()
    };
    let state = build_one_state(WallLayoutId::NONE);
    let before = picture(&run);
    assert!(before.board.is_none() && before.pair.is_none(), "a duel");
    assert!(before.after.as_ref().is_some_and(|me| me.packs.is_empty()));
    assert!(before.first_targets(&state).is_empty());

    run.ok(buy(UnitKind::Sniper));
    let bought = picture(&run);
    let me = bought.after.as_ref().expect("the local player");
    assert_eq!(me.packs.len(), 1);
    assert_eq!(
        bought.first_targets(&state).len(),
        1,
        "one Sniper, with no target"
    );
    // No time has to pass for it: the same picture stays for the next frame.
    assert_eq!(picture(&run), bought);

    run.ok(Command::Draft(DraftEdit::Undo));
    assert_eq!(picture(&run), before);
}

/// Section 7.3: "`Start` carries a fresh `match_id` of 16 random bytes and is
/// followed at once by the first `Phase`: ... otherwise (1, 0, build). Every
/// player's battle speed is 1 at `Start`." R8.20: 3,000 LP, and 200 gold at
/// the start of Build 1. Section 13.2: `match_started` and `phase_started`.
#[test]
fn section_7_3_start_draws_the_match_id_and_opens_build_1() {
    let mut run = Run::in_lobby(PLAIN, None);
    run.ok(Command::StartMatch);
    let output = run.step(0);

    // R5.3: 16 bytes for a match ID, the first bytes drawn.
    let id = match_id_at(0);
    assert_eq!(
        output.game_events,
        vec![
            event(
                in_match_context(id),
                EventKind::MatchStarted {
                    layout: 0,
                    walls: 0,
                    walls_in_use: 0,
                    draft_ban: false,
                    settings: protocol::message::MatchSettings {
                        walls: 0,
                        draft_ban: false,
                        ..protocol::message::MatchSettings::against_ai_start()
                    },
                    seats: vec![
                        EventSeat {
                            player: Slot(0),
                            team: TeamId(0),
                            kind: SeatKind::Person,
                        },
                        EventSeat {
                            player: Slot(1),
                            team: TeamId(1),
                            kind: SeatKind::Ai,
                        },
                    ],
                },
            ),
            event(
                in_round(id, 1, 0),
                EventKind::PhaseStarted {
                    phase: PhaseName::Build,
                },
            ),
        ]
    );
    // Section 10.12: the camera is placed when the match starts.
    assert_eq!(output.presentation, vec![PresentationEvent::MatchStarted]);
    assert!(output.match_files.is_empty());
    assert!(output.transport.is_empty());
    assert!(output.report_requests.is_empty());
    assert_eq!(output.ticks_run, 0);

    let state = build_one_state(WallLayoutId::NONE);
    assert_eq!(state.round, 1);
    assert_eq!(state.players[0].gold, 300, "R8.20, R17.13: 100 + 200 x 1");
    assert_eq!(state.players[1].lp, 3_000, "R8.20");
    let no_plan = RoundPlan::default();
    // The board as the draft leaves it: the player as the state has them.
    let planning = session::view::PlanningPicture::of(&state, Slot(0), &[], &no_plan);
    assert_eq!(planning.after.as_ref(), state.player(Slot(0)));
    let view = run.session.view();
    assert_eq!(view.online, OnlineView::default());
    assert_eq!(
        view.place,
        Place::Match(MatchView {
            mode: PlayMode::AgainstAi,
            match_id: id,
            local_slot: Slot(0),
            players: vec![
                PlayerView {
                    slot: Slot(0),
                    team: TeamId(0),
                    kind: SeatKind::Person,
                    name: "Player 1",
                    colour: 1,
                    speed: BattleSpeed::X1,
                    wants_rematch: false,
                    gone: false,
                    points: 0,
                    went_out: None,
                    shares: false,
                },
                PlayerView {
                    slot: Slot(1),
                    team: TeamId(1),
                    kind: SeatKind::Ai,
                    name: "Anvil",
                    colour: 2,
                    speed: BattleSpeed::X1,
                    // Section 8.12: the AI "always agrees to a rematch".
                    wants_rematch: true,
                    gone: false,
                    points: 0,
                    went_out: None,
                    shares: false,
                },
            ],
            state: &state,
            phase: PhaseView::Build(BuildView {
                round: 1,
                timer_left_ms: None,
                stage: BuildStage::Planning,
                plan: &no_plan,
                skip_clicked: false,
                own_sold: 0,
                can_undo: false,
                sells_left: 1,
                moves_left: 0,
                planning: Some(&planning),
            }),
            escape: EscapeOptions {
                surrender: Ok(()),
                leaving_forfeits: true,
            },
            paused: false,
            last_digest: None,
            // Section 13.7: "`None` until there is one."
            last_round: None,
            match_check: None,
            round_robin: None,
        })
    );

    // The lobby is behind: its controls are refused now.
    assert_eq!(run.refused(Command::StartMatch), Refusal::NotNow);
    assert_eq!(run.refused(Command::SetReady(false)), Refusal::NotNow);
    assert_eq!(run.refused(Command::SetColour(4)), Refusal::NotNow);
    assert_eq!(
        run.refused(Command::SetMatchSettings(PLAIN)),
        Refusal::NotNow
    );
}

/// R5.3: the session is told the time by its updates and reads no clock.
/// Before the first update it has been told none, so that update only sets
/// the clock: whatever a command started before it has all of its time
/// left, however late the first update comes.
#[test]
fn r5_3_time_is_counted_from_one_update_to_the_next() {
    let config = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(CountingSource(0)));
    for command in [
        Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        },
        // The ban phase's timer; against the AI the build phase has none
        // (section 4.3).
        Command::SetMatchSettings(MatchSettings {
            draft_ban: true,
            // R4.1: the ban phase has its timer while the build phase has one.
            build_timer_s: 60,
            ..PLAIN
        }),
        Command::SetReady(true),
        Command::StartMatch,
    ] {
        assert_eq!(session.command(command), Ok(()));
    }
    let timer = |session: &Session| match session.view().place {
        Place::Match(view) => match &view.phase {
            PhaseView::Ban(ban) => ban.timer_left_ms,
            other => panic!("not in a ban phase: {other:?}"),
        },
        other => panic!("not in a match: {other:?}"),
    };
    session.update(1_000_000, Vec::new());
    assert_eq!(timer(&session), Some(FLOW_CONSTANTS.ban_phase_ms));
    session.update(1_000_250, Vec::new());
    assert_eq!(timer(&session), Some(FLOW_CONSTANTS.ban_phase_ms - 250));
}

/// R7.10: the `walls` setting is off, one of the five layouts, or random;
/// with random the match uses layout 1 + (v % 5) from the match ID.
#[test]
fn r7_10_the_wall_layout_in_use_follows_the_setting_and_the_match_id() {
    let walls_of = |walls: u8| {
        let run = Run::started_with(MatchSettings { walls, ..PLAIN });
        let in_event = run
            .events
            .iter()
            .find_map(|event| match event.kind {
                EventKind::MatchStarted {
                    walls,
                    walls_in_use,
                    ..
                } => Some((walls, walls_in_use)),
                _ => None,
            })
            .expect("a match_started event");
        (in_event, run.state().wall_layout)
    };

    assert_eq!(walls_of(0), ((0, 0), WallLayoutId::NONE));
    assert_eq!(walls_of(3), ((3, 3), WallLayoutId(3)));
    assert_eq!(walls_of(5), ((5, 5), WallLayoutId(5)));

    let random = random_wall_layout(LayoutId::Duel, &match_id_at(0));
    assert!((1..=5).contains(&random.0));
    assert_eq!(walls_of(6), ((6, random.0), random));
}

// ---------------------------------------------------------------------------
// Sections 4.1, 4.2 and 12.4: the build phase and its timer.
// ---------------------------------------------------------------------------

/// Section 4.3 (A126): against the AI the build phase has no timer, and
/// only locking in ends it (R8.28), however long the player takes. The 60 s
/// of an online match are tested in `online.rs`.
#[test]
fn section_4_3_against_the_ai_the_build_phase_has_no_timer() {
    let mut run = Run::started();
    assert_eq!(run.build().1, None);

    // Section 5.4, step 1: a build action edits the local draft plan.
    run.ok(buy(UnitKind::Sniper));
    let (round, _, stage, plan, can_undo) = run.build();
    assert_eq!((round, stage, can_undo), (1, BuildStage::Planning, true));
    assert_eq!(plan.packs.len(), 1);

    // Far longer than an online build phase: nothing happens.
    for _ in 0..10 {
        assert_eq!(run.step(BUILD_MS), Output::default());
    }
    assert_eq!(run.build().1, None);
    assert_eq!(run.build().2, BuildStage::Planning);
    assert_eq!(run.phase(), Some(PhaseName::Build));

    // Locking in: the AI locks in "as soon as every human player has locked
    // in" (section 8.12), and with every commitment and plan in the battle
    // starts (R7.9).
    run.ok(Command::LockIn);
    let output = run.step(1);
    let revealed: Vec<_> = output
        .game_events
        .iter()
        .filter_map(|event| match &event.kind {
            EventKind::PlanRevealed {
                player,
                plan,
                gold_after,
            } => Some((*player, plan.clone(), *gold_after)),
            _ => None,
        })
        .collect();
    assert_eq!(revealed.len(), 2);
    // A Sniper pack costs 100 of round 1's 300 gold (section 12.2, R17.13).
    assert_eq!(revealed[0], (Slot(0), plan, 200));
    assert_eq!(run.phase(), Some(PhaseName::Battle));
}

/// Section 4.1: after locking in "the plan cannot change" (R7.8); a second
/// lock-in and an edit are refused.
#[test]
fn r7_8_after_lock_in_the_plan_cannot_change() {
    let mut run = Run::started();
    run.ok(buy(UnitKind::Sniper));
    run.ok(Command::LockIn);
    assert_eq!(run.refused(Command::LockIn), Refusal::NotNow);
    assert_eq!(run.refused(buy(UnitKind::Sniper)), Refusal::NotNow);
    assert_eq!(
        run.refused(Command::Draft(DraftEdit::Undo)),
        Refusal::NotNow
    );
    // The ban phase's controls do not exist in a match without draft/ban.
    assert_eq!(
        run.refused(Command::ToggleBan(UnitKind::Sniper)),
        Refusal::NotNow
    );
    assert_eq!(run.refused(Command::ConfirmBans), Refusal::NotNow);
}

/// Section 4.1: "In a match against the AI, opening the escape menu pauses
/// the timers and the battle."
#[test]
fn section_4_1_the_escape_menu_pauses_the_timers_and_the_battle_against_the_ai() {
    // The ban timer (the build phase has none against the AI, section 4.3).
    let mut run = Run::started_with(MatchSettings {
        draft_ban: true,
        // R4.1: the ban phase has its timer while the build phase has one.
        build_timer_s: 60,
        ..PLAIN
    });
    let ban_timer = |run: &Run| {
        run.in_match(|view| match &view.phase {
            PhaseView::Ban(ban) => ban.timer_left_ms,
            other => panic!("not in a ban phase: {other:?}"),
        })
    };
    run.step(1_000);
    run.ok(Command::SetPaused(true));
    assert!(run.in_match(|view| view.paused));
    assert_eq!(run.step(20_000), Output::default());
    assert_eq!(ban_timer(&run), Some(FLOW_CONSTANTS.ban_phase_ms - 1_000));
    // Longer than the whole phase: still nothing.
    run.step(BAN_MS);
    assert_eq!(run.phase(), Some(PhaseName::Ban));
    run.ok(Command::SetPaused(false));
    assert!(!run.in_match(|view| view.paused));
    run.step(1_000);
    assert_eq!(ban_timer(&run), Some(FLOW_CONSTANTS.ban_phase_ms - 2_000));
    // The timer's end confirms the picks; the revealed bans show, then
    // Build 1.
    run.step(BAN_MS);
    run.step(SHOW_BANS_MS);
    assert_eq!(run.phase(), Some(PhaseName::Build));

    // The battle: both sides have units, far apart.
    run.ok(buy(UnitKind::Sniper));
    run.ok(Command::LockIn);
    run.step(0);
    assert_eq!(run.step(120).ticks_run, 3, "120 ms: 3.6 ticks");
    run.ok(Command::SetPaused(true));
    let fraction = |run: &Run| {
        run.in_match(|view| match &view.phase {
            PhaseView::Battle(battle) => battle.tick_fraction,
            other => panic!("not in a battle: {other:?}"),
        })
    };
    let fraction_before = fraction(&run);
    let output = run.step(1_000);
    assert_eq!(output.ticks_run, 0);
    assert_eq!(output, Output::default());
    assert_eq!(run.battle().tick, 3);
    assert_eq!(fraction(&run), fraction_before);
    run.ok(Command::SetPaused(false));
    // 0.6 + 0.6 ticks.
    assert_eq!(run.step(20).ticks_run, 1);
    assert_eq!(run.battle().tick, 4);

    // The Result screen's clock.
    let mut run = Run::started();
    run.ok(Command::LockIn);
    run.step(0);
    run.step(34);
    assert_eq!(
        run.result_clock(),
        ResultClock::Running {
            left_ms: FLOW_CONSTANTS.result_screen_ms
        }
    );
    run.ok(Command::SetPaused(true));
    run.step(10 * RESULT_MS);
    assert_eq!(
        run.result_clock(),
        ResultClock::Running {
            left_ms: FLOW_CONSTANTS.result_screen_ms
        }
    );
    run.ok(Command::SetPaused(false));
    run.step(1_000);
    assert_eq!(
        run.result_clock(),
        ResultClock::Running {
            left_ms: FLOW_CONSTANTS.result_screen_ms - 1_000
        }
    );

    // Section 10.10: "If the match reaches Game over while the menu is
    // open, the menu ... close": nothing is paused on Game over, and there
    // is nothing to pause.
    run.ok(Command::Continue);
    run.step(0);
    run.ok(Command::SetPaused(true));
    run.ok(Command::Surrender);
    assert_eq!(run.phase(), Some(PhaseName::GameOver));
    assert!(!run.in_match(|view| view.paused));
    assert_eq!(run.refused(Command::SetPaused(true)), Refusal::NotNow);
}

// ---------------------------------------------------------------------------
// Section 7.4: commit, then reveal.
// ---------------------------------------------------------------------------

/// R19.5 through the flow: from round 2 on, the AI's plan is its level's
/// for the opponent `session` hands it, "the units the opponent placed in
/// an earlier round": in a duel, the other player's packs in the match
/// state at the start of the build phase.
#[test]
fn r19_5_the_ai_reads_what_the_other_player_placed_in_an_earlier_round() {
    let mut run = Run::started();
    run.ok(buy(UnitKind::Sniper));
    run.ok(Command::LockIn);
    run.until(1_000, 1_500, |run| run.phase() == Some(PhaseName::Result));
    run.ok(Command::Continue);
    run.step(0);
    assert_eq!(run.phase(), Some(PhaseName::Build));

    let before = run.state();
    assert_eq!(before.round, 2);
    let read = Opponent::of_round(&before, Slot(1), None);
    let kinds: Vec<UnitKind> = read.packs.iter().map(|pack| pack.kind).collect();
    assert_eq!(kinds, vec![UnitKind::Sniper]);
    assert!(read.packs[0].across.is_some(), "a duel reads positions");
    let expected = ai::plan_round(&before, &match_id_at(0), Slot(1), AiLevel::Medium, &read);

    run.ok(Command::LockIn);
    run.until(1_000, 1_500, |run| run.files.len() >= 2);
    let file = run.files.last().expect("a match file");
    assert_eq!(file.rounds[1].plans[1].slot, 1);
    assert_eq!(file.rounds[1].plans[1].plan, encode_round_plan(&expected));
}

/// R7.8, R7.9 and section 4.3: the nonce, the commitment, the validation and
/// the round seed, for the local player and for the AI, "exactly as if they
/// had arrived from another player". Section 13.5: the nonces are drawn in
/// slot order, after the match ID. R8.14: the battle is created from the
/// applied plans and the seed, and R6.28: its tick-0 digest is taken.
#[test]
fn r7_8_r7_9_the_commitments_the_plans_and_the_round_seed_of_both_seats() {
    let mut run = Run::started();
    let before = run.state();
    assert_eq!(before, build_one_state(WallLayoutId::NONE));

    run.ok(buy(UnitKind::Sniper));
    let own_plan = run.build().3;
    run.ok(Command::LockIn);
    let output = run.step(0);

    let id = match_id_at(0);
    // R5.3: 32 bytes for a nonce, drawn when the value is needed.
    let own_nonce = nonce_at(16);
    let ai_nonce = nonce_at(48);
    let own_bytes = encode_round_plan(&own_plan);
    // Section 8.12: the AI's plan for the round, from the match state at the
    // start of the build phase.
    // Section 16.4: the lobby's AI plays at Medium, and reads the other
    // player's packs of earlier rounds (R19.5): none yet.
    let ai_plan = ai::plan_round(
        &before,
        &id,
        Slot(1),
        AiLevel::Medium,
        &Opponent::of_round(&before, Slot(1), None),
    );
    assert!(
        !ai_plan.packs.is_empty(),
        "the AI spends its first 200 gold"
    );
    let ai_bytes = encode_round_plan(&ai_plan);

    // R7.8: the commitments.
    let own_commitment = plan_commitment(&id, 1, 0, PhaseKind::Build, 0, &own_nonce, &own_bytes);
    let ai_commitment = plan_commitment(&id, 1, 0, PhaseKind::Build, 1, &ai_nonce, &ai_bytes);
    // R7.9: validated and applied in slot order (R8.22).
    let mut after = before.clone();
    let own_gold = apply_plan(&mut after, Slot(0), &own_plan).expect("the draft plan is valid");
    let ai_gold = apply_plan(&mut after, Slot(1), &ai_plan).expect("the AI's plan is valid");
    // R17.13: the starting 100 and round 1's 200, less the plan's 100.
    assert_eq!(own_gold, 200);
    // R7.9: the seed, from the nonces of the applied plans in slot order.
    let seed = round_seed(&id, 1, 0, &[own_nonce, ai_nonce]);
    // R8.14.
    let battle = create_battle(&after, seed);
    let tick_0 = digest_of(&battle);

    let round = in_round(id, 1, 0);
    assert_eq!(
        output.game_events,
        vec![
            event(
                round,
                EventKind::PlanCommitted {
                    player: Slot(0),
                    commitment: own_commitment,
                },
            ),
            event(
                round,
                EventKind::PlanCommitted {
                    player: Slot(1),
                    commitment: ai_commitment,
                },
            ),
            event(
                round,
                EventKind::PhaseStarted {
                    phase: PhaseName::Reveal,
                },
            ),
            event(
                round,
                EventKind::PlanRevealed {
                    player: Slot(0),
                    plan: own_plan.clone(),
                    gold_after: own_gold,
                },
            ),
            event(
                round,
                EventKind::PlanRevealed {
                    player: Slot(1),
                    plan: ai_plan.clone(),
                    gold_after: ai_gold,
                },
            ),
            event(
                round,
                EventKind::PhaseStarted {
                    phase: PhaseName::Battle,
                },
            ),
            event(
                round,
                EventKind::BattleStarted {
                    board: 0,
                    seed,
                    units: counts(&battle, |_| true),
                    digest: tick_0,
                },
            ),
            event(
                at_tick(id, 1, 0, 0),
                EventKind::DigestSent {
                    board: 0,
                    last: false,
                    digest: tick_0,
                },
            ),
        ]
    );
    assert_eq!(output.ticks_run, 0);

    // The view: the plans are in the match state, and the battle stands at
    // tick 0.
    assert_eq!(run.state(), after);
    run.in_match(|view| {
        let PhaseView::Battle(shown) = &view.phase else {
            panic!("not in a battle: {:?}", view.phase);
        };
        assert_eq!((shown.round, shown.attempt), (1, 0));
        assert_eq!(shown.battle, &battle);
        assert!(shown.previous_positions.is_empty(), "no tick has run");
        assert_eq!(shown.tick_fraction.numerator, 0);
        assert_eq!(shown.speed_in_use, BattleSpeed::X1);
        assert_eq!(
            view.last_digest,
            Some(TickDigest {
                tick: 0,
                digest: tick_0
            })
        );
    });

    // Section 13.3: the match file holds the nonces and the plans as they
    // were revealed, in slot order. (The match ends here by a surrender, so
    // the attempt is not finished: status 4, the tick reached, no digest.)
    run.ok(Command::Surrender);
    run.step(0);
    let file = run.files.last().expect("a match file at Game over");
    assert_eq!(
        file.rounds,
        vec![FileRound {
            round: 1,
            plans: vec![
                FilePlan {
                    slot: 0,
                    nonce: own_nonce,
                    plan: own_bytes,
                },
                FilePlan {
                    slot: 1,
                    nonce: ai_nonce,
                    plan: ai_bytes,
                },
            ],
            pairs: Vec::new(),
            attempts: vec![FileAttempt {
                attempt: 0,
                final_tick: 0,
                digest: StateDigest([0; 16]),
                status: AttemptStatus::NotFinished,
                out: Vec::new(),
            }],
            out_at_build: Vec::new(),
        }]
    );
}

/// R7.8: a commitment hides the plan and binds it: two matches that differ
/// only in the local plan have different commitments for slot 0 and, with
/// the same nonces, different round seeds only if the nonces differ (R7.9:
/// the seed is made of nonces, not plans).
#[test]
fn r7_9_the_round_seed_depends_on_the_nonces_not_on_the_plans() {
    let seed_and_commitment = |purchase: Option<Command>| {
        let mut run = Run::started();
        if let Some(purchase) = purchase {
            run.ok(purchase);
        }
        run.ok(Command::LockIn);
        let output = run.step(0);
        let seed = output
            .game_events
            .iter()
            .find_map(|event| match event.kind {
                EventKind::BattleStarted { seed, .. } => Some(seed),
                _ => None,
            })
            .expect("a battle_started event");
        let commitment: Commitment = output
            .game_events
            .iter()
            .find_map(|event| match event.kind {
                EventKind::PlanCommitted {
                    player: Slot(0),
                    commitment,
                } => Some(commitment),
                _ => None,
            })
            .expect("the local plan_committed event");
        (seed, commitment)
    };
    let (seed_empty, commitment_empty) = seed_and_commitment(None);
    let (seed_sniper, commitment_sniper) = seed_and_commitment(Some(buy(UnitKind::Sniper)));
    assert_ne!(commitment_empty, commitment_sniper);
    assert_eq!(seed_empty, seed_sniper);
    assert_eq!(
        seed_empty,
        round_seed(&match_id_at(0), 1, 0, &[nonce_at(16), nonce_at(48)])
    );
}

// ---------------------------------------------------------------------------
// Section 13.2: the events of a round, in order; section 4.1: every state.
// ---------------------------------------------------------------------------

/// Section 13.2: the events the session writes for one round against the
/// AI, in order, from `Start` to the next build phase; and section 5.4: the
/// match file is handed over after the Result screen, never before
/// `match_started` was.
#[test]
fn section_13_2_the_events_of_a_round_in_order() {
    let mut run = Run::in_lobby(PLAIN, None);
    run.ok(Command::StartMatch);
    let started = run.step(0);
    assert_eq!(
        names(&started.game_events),
        ["match_started", "phase_started"]
    );

    run.ok(Command::LockIn);
    let locked_in = run.step(0);
    assert_eq!(
        names(&locked_in.game_events),
        [
            "plan_committed",
            "plan_committed",
            "phase_started",
            "plan_revealed",
            "plan_revealed",
            "phase_started",
            "battle_started",
            "digest_sent",
        ]
    );

    // Only the AI has units: the battle is over after one tick (R8.15).
    let fought = run.step(34);
    assert_eq!(fought.ticks_run, 1);
    assert_eq!(
        names(&fought.game_events),
        [
            "digest_sent",
            "battle_ended",
            "phase_started",
            "round_result"
        ]
    );
    assert!(fought.match_files.is_empty());

    // Section 4.2: the Result screen lasts 10 s.
    let waited = run.step(RESULT_MS - 1);
    assert_eq!(waited, Output::default());
    let next = run.step(1);
    assert_eq!(names(&next.game_events), ["phase_started"]);
    assert_eq!(next.match_files.len(), 1, "after every Result screen");

    assert_eq!(
        phases_started(&run.events),
        [
            PhaseName::Build,
            PhaseName::Reveal,
            PhaseName::Battle,
            PhaseName::Result,
            PhaseName::Build,
        ]
    );
    // Against the AI there is nobody to receive from (section 13.2).
    assert!(
        !names(&run.events).contains(&"digest_received"),
        "digests appear as digest_sent only"
    );
    // Every event of the match carries the match ID; players appear only as
    // their slot (HR7), which the event type guarantees.
    let id = match_id_at(0);
    assert!(
        run.events
            .iter()
            .all(|event| event.context.match_id == Some(id))
    );
    // The second build phase is round 2, attempt 0.
    assert_eq!(
        run.events.last(),
        Some(&event(
            in_round(id, 2, 0),
            EventKind::PhaseStarted {
                phase: PhaseName::Build
            }
        ))
    );
}

/// Section 4.1: every state of the state machine is entered, in the order
/// its exits allow, in a match with draft/ban that ends by a surrender:
/// Ban, Build 1, Reveal 1, Battle 1, Result 1, Build 2, Game over.
#[test]
fn section_4_1_every_state_is_entered_in_order() {
    let mut run = Run::started_with(MatchSettings {
        draft_ban: true,
        ..PLAIN
    });
    assert_eq!(run.phase(), Some(PhaseName::Ban));
    run.ok(Command::ConfirmBans);
    run.step(SHOW_BANS_MS);
    assert_eq!(run.phase(), Some(PhaseName::Build));
    run.quick_round();
    assert_eq!(run.phase(), Some(PhaseName::Build));
    run.ok(Command::Surrender);
    run.step(0);
    assert_eq!(run.phase(), Some(PhaseName::GameOver));

    assert_eq!(
        phases_started(&run.events),
        [
            PhaseName::Ban,
            PhaseName::Build,
            PhaseName::Reveal,
            PhaseName::Battle,
            PhaseName::Result,
            PhaseName::Build,
            PhaseName::GameOver,
        ]
    );
}

// ---------------------------------------------------------------------------
// Section 5.4, step 3, and R7.18: battle pacing and speed.
// ---------------------------------------------------------------------------

/// A match in Battle 1 with a Sniper of the local player in the far corner
/// of its zone and the AI's packs in the AI's half: the two armies start
/// more than 300 apart, so the battle lasts well beyond the few dozen ticks
/// the pacing tests run.
fn in_a_long_battle(corrupt_tick: Option<u32>) -> Run {
    let mut run = Run::in_lobby(PLAIN, corrupt_tick);
    run.ok(Command::StartMatch);
    run.ok(buy(UnitKind::Sniper));
    run.ok(Command::LockIn);
    run.step(0);
    assert_eq!(run.phase(), Some(PhaseName::Battle));
    run
}

/// Section 5.4, step 3: "one tick for every 1/30 s accumulated ..., at most
/// 8 ticks per frame; time beyond that is dropped". Section 6.8: the view
/// carries the fraction of a tick since the latest tick and where each unit
/// stood one tick before.
#[test]
fn section_5_4_the_battle_runs_one_tick_per_thirtieth_of_a_second() {
    let mut run = in_a_long_battle(None);
    let shown = |run: &Run| {
        run.in_match(|view| match &view.phase {
            PhaseView::Battle(battle) => (
                battle.battle.tick,
                battle.tick_fraction,
                battle.previous_positions.to_vec(),
            ),
            other => panic!("the battle ended early: {other:?}"),
        })
    };
    let thousandths = |run: &Run| {
        let (_, fraction, _) = shown(run);
        assert!(fraction.denominator > 0);
        u64::from(fraction.numerator) * 1_000 / u64::from(fraction.denominator)
    };

    assert_eq!(run.step(0).ticks_run, 0);
    assert_eq!(shown(&run).0, 0);

    // 100 ms are 3 ticks.
    let before = run.battle();
    assert_eq!(run.step(100).ticks_run, 3);
    let (tick, _, previous) = shown(&run);
    assert_eq!(tick, 3);
    assert_eq!(thousandths(&run), 0);

    // Section 6.8: the positions one tick before the latest, in ascending
    // ID order: here those after two ticks of `sim`.
    let mut two_ticks = before.clone();
    let mut frame = TickFrame::default();
    step(&mut two_ticks, &mut frame);
    step(&mut two_ticks, &mut frame);
    let expected: Vec<(UnitId, Vec2)> = two_ticks
        .units
        .iter()
        .map(|unit| (unit.id, unit.pos))
        .collect();
    assert_eq!(previous, expected);
    step(&mut two_ticks, &mut frame);
    assert_eq!(run.battle(), two_ticks, "three ticks of sim");

    // 33 ms are 0.99 ticks: none runs, and the fraction says so.
    assert_eq!(run.step(33).ticks_run, 0);
    assert_eq!(shown(&run).0, 3);
    assert_eq!(thousandths(&run), 990);
    // 1 ms more: 1.02 ticks.
    assert_eq!(run.step(1).ticks_run, 1);
    assert_eq!(shown(&run).0, 4);
    assert_eq!(thousandths(&run), 20);

    // A slow frame: 10 s are 300 ticks, of which 8 run; the rest is dropped.
    assert_eq!(BattlePacer::MAX_TICKS_PER_FRAME, 8);
    assert_eq!(run.step(10_000).ticks_run, 8);
    assert_eq!(shown(&run).0, 12);
    assert_eq!(thousandths(&run), 0);
    assert_eq!(run.step(0).ticks_run, 0, "no burst afterwards");
    assert_eq!(run.step(33).ticks_run, 0);
    assert_eq!(shown(&run).0, 12);

    // Every tick run is counted in the output (section 13.7 times them).
    let total: u32 = run.outputs.iter().map(|output| output.ticks_run).sum();
    assert_eq!(total, 12);
}

/// R7.18: the chosen speed is 1 at `Start`; the battle is paced at the
/// lowest speed chosen by the people in the match, and "the AI's battle
/// speed does not count" (section 4.3). Section 13.2: `speed_changed`.
#[test]
fn r7_18_the_battle_is_paced_at_the_speed_the_player_chose() {
    let mut run = in_a_long_battle(None);
    let speeds = |run: &Run| {
        run.in_match(|view| {
            let in_use = match &view.phase {
                PhaseView::Battle(battle) => battle.speed_in_use,
                other => panic!("the battle ended early: {other:?}"),
            };
            (view.players[0].speed, view.players[1].speed, in_use)
        })
    };
    assert_eq!(
        speeds(&run),
        (BattleSpeed::X1, BattleSpeed::X1, BattleSpeed::X1)
    );
    assert_eq!(run.step(100).ticks_run, 3);

    run.ok(Command::SetSpeed(BattleSpeed::X2));
    // "A change applies ... on the sender: when it is sent."
    assert_eq!(
        speeds(&run),
        (BattleSpeed::X2, BattleSpeed::X1, BattleSpeed::X2)
    );
    let output = run.step(100);
    assert_eq!(output.ticks_run, 6, "100 ms at 2x");
    let changed: Vec<_> = output
        .game_events
        .iter()
        .filter(|event| event.kind.name() == "speed_changed")
        .map(|event| event.kind.clone())
        .collect();
    assert_eq!(
        changed,
        vec![EventKind::SpeedChanged {
            player: Slot(0),
            speed: BattleSpeed::X2,
            in_use: BattleSpeed::X2,
        }]
    );

    run.ok(Command::SetSpeed(BattleSpeed::X4));
    assert_eq!(run.step(50).ticks_run, 6, "50 ms at 4x");
    assert_eq!(run.step(100).ticks_run, 8, "12 ticks owed, 8 run");
    assert_eq!(
        speeds(&run),
        (BattleSpeed::X4, BattleSpeed::X1, BattleSpeed::X4)
    );

    // "Any player can bring it back to 1x at once."
    run.ok(Command::SetSpeed(BattleSpeed::X1));
    assert_eq!(run.step(100).ticks_run, 3);
    assert_eq!(run.battle().tick, 26);
}

/// R7.18: the speed "is kept from round to round within a match", and is 1
/// again at the next `Start`. The speed control is the Battle screen's.
#[test]
fn r7_18_the_chosen_speed_is_kept_from_round_to_round() {
    let mut run = Run::started();
    assert_eq!(
        run.refused(Command::SetSpeed(BattleSpeed::X2)),
        Refusal::NotNow,
        "there is no speed control on the Build screen"
    );
    run.ok(Command::LockIn);
    // The battle stands at tick 0.
    run.ok(Command::SetSpeed(BattleSpeed::X2));
    run.step(34);
    assert_eq!(run.phase(), Some(PhaseName::Result));
    run.ok(Command::Continue);
    run.step(0);
    assert_eq!(run.phase(), Some(PhaseName::Build));
    assert_eq!(run.in_match(|view| view.players[0].speed), BattleSpeed::X2);

    // A rematch is a new `Start`.
    run.ok(Command::Surrender);
    run.ok(Command::SetRematch(true));
    run.ok(Command::SetReady(true));
    run.ok(Command::StartMatch);
    assert_eq!(run.in_match(|view| view.players[0].speed), BattleSpeed::X1);
}

// ---------------------------------------------------------------------------
// Sections 6.7 and 7.5: digests; R6.6: the events of the tick.
// ---------------------------------------------------------------------------

/// R6.28: a digest of the starting state, then "after every tick whose new
/// tick value is a multiple of 30", and of the final state; "when the
/// battle ends on a tick that is a multiple of 30, only one digest is
/// computed for that tick, and it is the final one". Section 4.3: against
/// the AI they are written as `digest_sent` events. R6.6 and section 15.6:
/// the tick's presentation events are passed on unchanged.
///
/// The whole battle is run beside the session with `sim`, and compared at
/// every update, so the test holds whatever the battle's outcome is.
#[test]
fn r6_28_a_digest_at_tick_0_every_30th_tick_and_the_final_state() {
    let mut run = in_a_long_battle(None);
    let id = match_id_at(0);
    let mut beside = run.battle();
    let mut frame = TickFrame::default();
    let mut expected_digests = vec![(0, false, digest_of(&beside))];
    let mut over = false;
    let events_before = run.events.len();

    let mut updates = 0;
    while !over {
        updates += 1;
        assert!(updates < 2_000, "a battle is at most 5,400 ticks");
        // 100 ms: 3 ticks at 1x.
        let output = run.step(100);
        let mut expected_presentation = Vec::new();
        for _ in 0..output.ticks_run {
            over = step(&mut beside, &mut frame) == BattleStatus::Over;
            expected_presentation
                .extend(frame.events.iter().copied().map(PresentationEvent::Battle));
            if over || beside.tick.is_multiple_of(30) {
                expected_digests.push((beside.tick, over, digest_of(&beside)));
            }
        }
        assert_eq!(output.presentation, expected_presentation, "R6.6");
        let latest = *expected_digests.last().expect("the tick-0 digest");
        run.in_match(|view| {
            assert_eq!(
                view.last_digest,
                Some(TickDigest {
                    tick: latest.0,
                    digest: latest.2
                }),
                "section 13.7: the last digest"
            );
            match &view.phase {
                PhaseView::Battle(shown) => {
                    assert!(!over);
                    assert_eq!(output.ticks_run, 3);
                    assert_eq!(shown.battle, &beside);
                }
                PhaseView::Result(shown) => {
                    assert!(over, "the session ended the battle before sim did");
                    assert_eq!(shown.battle, &beside);
                }
                other => panic!("neither Battle nor Result: {other:?}"),
            }
        });
    }
    assert!(beside.tick >= 30, "the armies start far apart");

    // The digests the session wrote, with their ticks.
    let sent: Vec<(u32, bool, StateDigest)> = run.events[events_before..]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::DigestSent { last, digest, .. } => {
                assert_eq!(event.context, at_tick(id, 1, 0, event.context.tick?));
                Some((event.context.tick?, last, digest))
            }
            _ => None,
        })
        .collect();
    // The tick-0 digest was written with `battle_started`, before this
    // test's loop.
    assert_eq!(sent, expected_digests[1..]);
    // "Only one digest for that tick": no tick appears twice.
    let ticks: Vec<u32> = sent.iter().map(|(tick, _, _)| *tick).collect();
    let mut once = ticks.clone();
    once.dedup();
    assert_eq!(ticks, once);
    // Every digest but the final one is of a 30th tick, and only the final
    // one is marked `last`.
    for (tick, last, _) in &sent[..sent.len() - 1] {
        assert_eq!((tick % 30, *last), (0, false));
    }
    let (final_tick, last, final_digest) = *sent.last().expect("a final digest");
    assert!(last);
    assert_eq!(final_tick, beside.tick);

    // Section 13.2: `battle_ended` with the survivors and the final digest.
    let ended: Vec<_> = run
        .events
        .iter()
        .filter(|event| event.kind.name() == "battle_ended")
        .cloned()
        .collect();
    assert_eq!(
        ended,
        vec![event(
            at_tick(id, 1, 0, final_tick),
            EventKind::BattleEnded {
                board: 0,
                survivors: counts(&beside, |unit| unit.alive),
                digest: final_digest,
            }
        )]
    );

    // Section 13.2, the detail level: every death, spawn, broken barrier
    // and intercepted rocket of the simulation's event list is an event
    // with its tick; the count of each is that of `sim`'s run. (The run
    // beside the session collected them per update, so only the totals are
    // compared here; the order is that of the presentation events.)
    let detail = |name: &str| {
        run.events
            .iter()
            .filter(|event| event.kind.name() == name)
            .count()
    };
    let presented = |wanted: fn(&sim::BattleEvent) -> bool| {
        run.outputs
            .iter()
            .flat_map(|output| &output.presentation)
            .filter(|event| match event {
                PresentationEvent::Battle(event) => wanted(event),
                PresentationEvent::MatchStarted => false,
            })
            .count()
    };
    assert_eq!(
        detail("unit_died"),
        presented(|event| matches!(event, sim::BattleEvent::Died { .. }))
    );
    assert_eq!(
        detail("unit_spawned"),
        presented(|event| matches!(event, sim::BattleEvent::Spawned { .. }))
    );
    assert_eq!(
        detail("barrier_broken"),
        presented(|event| matches!(event, sim::BattleEvent::BarrierBroken { .. }))
    );
    assert_eq!(
        detail("rocket_intercepted"),
        presented(|event| matches!(event, sim::BattleEvent::RocketIntercepted { .. }))
    );
    assert_eq!(
        detail("interception_missed"),
        presented(|event| matches!(event, sim::BattleEvent::InterceptionMissed { .. }))
    );
}

// ---------------------------------------------------------------------------
// Sections 4.3, 7.5, 8.8 and 8.11: the result of a round against the AI.
// ---------------------------------------------------------------------------

/// Section 4.3: "Results need no confirmation and are shown with a check
/// mark and the words Computed by this game ... LP changes are applied when
/// the battle ends." R8.16: the result is computed from the final state.
/// Section 13.2: `battle_ended` and `round_result`, status verified.
#[test]
fn section_4_3_the_result_is_computed_by_this_game_and_lp_change_when_the_battle_ends() {
    let mut run = Run::started();
    run.ok(Command::LockIn);
    run.step(0);
    let id = match_id_at(0);

    // Only the AI has units: one tick of `sim` ends the battle.
    let mut final_state = run.battle();
    assert!(!final_state.units.is_empty());
    let mut frame = TickFrame::default();
    assert_eq!(step(&mut final_state, &mut frame), BattleStatus::Over);
    let result = round_result(&final_state);
    assert_eq!(result.winner_team, Some(TeamId(1)));
    let digest = digest_of(&final_state);
    // R8.16: the loser loses the unit values of the winner's living units.
    let lost = result
        .lp_losses
        .iter()
        .find(|loss| loss.slot == Slot(0))
        .expect("a loss for player 0")
        .loss;
    assert!(lost > 0);
    let lp = vec![
        LpChange {
            player: Slot(0),
            before: 3_000,
            after: 3_000 - lost,
        },
        LpChange {
            player: Slot(1),
            before: 3_000,
            after: 3_000,
        },
    ];

    // The AI's Summoners summon their first Thralls in that tick (R21.14).
    let spawned: Vec<GameEvent> = frame
        .events
        .iter()
        .filter_map(|event_of_tick| match *event_of_tick {
            sim::BattleEvent::Spawned { unit, .. } => Some(event(
                at_tick(id, 1, 0, 1),
                EventKind::UnitSpawned {
                    unit,
                    kind: final_state.unit(unit).expect("the new unit").kind,
                },
            )),
            _ => None,
        })
        .collect();

    let output = run.step(34);
    assert_eq!(output.ticks_run, 1);
    let (first, rest) = output.game_events.split_at(spawned.len());
    assert_eq!(first, spawned);
    assert_eq!(
        rest,
        vec![
            event(
                at_tick(id, 1, 0, 1),
                EventKind::DigestSent {
                    board: 0,
                    last: true,
                    digest,
                },
            ),
            event(
                at_tick(id, 1, 0, 1),
                EventKind::BattleEnded {
                    board: 0,
                    survivors: counts(&final_state, |unit| unit.alive),
                    digest,
                },
            ),
            event(
                in_round(id, 1, 0),
                EventKind::PhaseStarted {
                    phase: PhaseName::Result,
                },
            ),
            event(
                in_round(id, 1, 0),
                EventKind::RoundResult {
                    board: 0,
                    outcome: result.outcome,
                    winner_team: result.winner_team,
                    lp: lp.clone(),
                    status: AttemptStatus::Verified,
                    points: None,
                },
            ),
        ]
    );

    run.in_match(|view| {
        let PhaseView::Result(shown) = &view.phase else {
            panic!("not on the Result screen: {:?}", view.phase);
        };
        assert_eq!((shown.round, shown.attempt), (1, 0));
        assert_eq!(shown.battle, &final_state);
        assert_eq!(shown.result, &result);
        assert_eq!(shown.lp, lp.as_slice());
        assert_eq!(shown.confirmation, Confirmation::ComputedLocally);
        // Section 13.7: the status and the digest of the last finished
        // round, and of the match so far, are for the debug overlay.
        assert_eq!(
            view.last_round,
            Some(RoundCheck {
                round: 1,
                attempt: 0,
                status: AttemptStatus::Verified,
                digest,
            })
        );
        assert_eq!(
            view.match_check,
            Some(MatchCheck {
                status: AttemptStatus::Verified,
                digest,
            })
        );
        assert_eq!(
            shown.clock,
            ResultClock::Running {
                left_ms: FLOW_CONSTANTS.result_screen_ms
            }
        );
        // The LP changes are applied already.
        assert_eq!(view.state.players[0].lp, 3_000 - lost);
        assert_eq!(view.state.players[1].lp, 3_000);
        // R7.21: "On the Result screen the escape menu's Surrender is
        // disabled, because the round is being confirmed."
        assert_eq!(
            view.escape.surrender,
            Err(SurrenderBlocked::RoundBeingConfirmed)
        );
    });
    assert_eq!(
        run.refused(Command::Surrender),
        Refusal::Surrender(SurrenderBlocked::RoundBeingConfirmed)
    );
    // The statistics of the round are in the match state (R8.16, UN15).
    let mut expected_state = run.state();
    expected_state.pack_totals.clear();
    let mut recorded = expected_state.clone();
    record_statistics(&mut recorded, &final_state);
    assert_eq!(run.state().pack_totals, recorded.pack_totals);
}

/// Section 4.2 and R7.22: the Result screen lasts 10 s "or earlier when the
/// local player ... sent Continue"; the AI "continues at once" (section
/// 8.12). Then Build n + 1 (section 4.1), with 200 x n gold added to what
/// the player kept (R8.20).
#[test]
fn section_4_2_the_result_screen_ends_after_4_s_or_on_continue() {
    // By the clock.
    let mut run = Run::started();
    run.ok(Command::LockIn);
    run.step(0);
    assert_eq!(run.refused(Command::Continue), Refusal::NotNow, "in Battle");
    run.step(34);
    run.step(1_500);
    assert_eq!(
        run.result_clock(),
        ResultClock::Running {
            left_ms: FLOW_CONSTANTS.result_screen_ms - 1_500
        }
    );
    run.step(RESULT_MS - 1_501);
    assert_eq!(run.result_clock(), ResultClock::Running { left_ms: 1 });
    run.step(1);
    assert_eq!(run.phase(), Some(PhaseName::Build));
    let (round, timer, stage, plan, can_undo) = run.build();
    assert_eq!(round, 2);
    assert_eq!(timer, None, "no build timer against the AI");
    assert_eq!(stage, BuildStage::Planning);
    assert_eq!(plan, RoundPlan::default(), "a new draft each build phase");
    assert!(!can_undo);
    let state = run.state();
    assert_eq!(state.round, 2);
    // Nothing was bought in round 1: 300 kept (R17.13: the starting 100 and
    // round 1's 200) + 200 x 2.
    assert_eq!(state.players[0].gold, 700);

    // By Continue.
    let mut run = Run::started();
    run.ok(Command::LockIn);
    run.step(0);
    run.step(34);
    run.ok(Command::Continue);
    assert_eq!(run.phase(), Some(PhaseName::Build));
    assert_eq!(run.build().0, 2);
    assert_eq!(run.refused(Command::Continue), Refusal::NotNow, "in Build");
    let output = run.step(0);
    assert_eq!(names(&output.game_events), ["phase_started"]);
    assert_eq!(output.match_files.len(), 1);
}

// ---------------------------------------------------------------------------
// Section 13.3: the match file.
// ---------------------------------------------------------------------------

/// Plays the rounds of a match file again with `sim` alone, from the file's
/// inputs (DV4), and checks every attempt's final tick and digest. Returns
/// the match state after the last round, and the round seed the next
/// round's offer reads (R20.4).
fn replay(file: &MatchFile) -> (MatchState, u64) {
    let layout = LayoutId::from_number(file.layout).expect("a known layout");
    let mut state = new_match_with(
        layout,
        WallLayoutId(file.walls_in_use),
        file.settings.rules(),
    );
    let mut seed_of_round_before = 0;
    for round in &file.rounds {
        begin_round(&mut state);
        assert_eq!(state.round, round.round);
        deal_offer_of_round(&mut state, &file.match_id, seed_of_round_before);
        let mut nonces = Vec::new();
        for plan in &round.plans {
            let decoded = decode_round_plan(&plan.plan).expect("a plan that decodes");
            apply_plan(&mut state, Slot(plan.slot), &decoded).expect("a valid plan");
            nonces.push(plan.nonce);
        }
        for attempt in &round.attempts {
            let seed = round_seed(&file.match_id, round.round, attempt.attempt, &nonces);
            seed_of_round_before = seed;
            let mut battle = create_battle(&state, seed);
            let mut frame = TickFrame::default();
            if attempt.status == AttemptStatus::NotFinished {
                continue;
            }
            while step(&mut battle, &mut frame) == BattleStatus::Running {}
            assert_eq!(battle.tick, attempt.final_tick);
            assert_eq!(digest_of(&battle), attempt.digest);
            if attempt.status == AttemptStatus::Verified {
                record_statistics(&mut state, &battle);
                apply_round_result(&mut state, &round_result(&battle));
            }
        }
    }
    (state, seed_of_round_before)
}

/// R20.4: the offer of the round `state` is in, from `sim` and the seeds of
/// `protocol` alone: "the first 8 bytes ... of BLAKE3(`mgd/cards/1`,
/// `match_id`, `round` ..., the round seed of the round before".
fn deal_offer_of_round(state: &mut MatchState, match_id: &MatchId, seed_of_round_before: u64) {
    let round = state.round;
    let seed = card_offer_seed(match_id, round, seed_of_round_before);
    deal_offer(state, seed, |slot| {
        wild_drop_seed(match_id, round, seed_of_round_before, slot.0)
    });
}

/// Section 13.3: the file's contents, field by field; the whole file "is
/// written again ... after every Result screen and at Game over"; it
/// survives being written and read (the layout of section 7.2); and
/// "replaying it reproduces every battle" (DV4). Section 4.3: against the
/// AI "each finished battle has the status verified".
#[test]
fn section_13_3_the_match_file_after_every_result_screen_and_at_game_over() {
    let settings = MatchSettings {
        walls: 2,
        draft_ban: false,
        ..MatchSettings::against_ai_start()
    };
    let mut run = Run::in_lobby(settings, None);
    run.ok(Command::SetColour(7));
    run.ok(Command::SetReady(true));
    run.ok(Command::StartMatch);
    run.step(0);
    assert!(run.files.is_empty(), "no Result screen yet");
    let id = match_id_at(0);

    let mut after_round = Vec::new();
    for round in 1..=3u32 {
        let file = run.quick_round();
        assert_eq!(file.rounds.len(), round as usize);
        after_round.push(file);
    }
    assert_eq!(run.files.len(), 3);

    let first = &after_round[0];
    // Fields 1 to 6.
    assert_eq!(first.game_version, VERSION);
    assert_eq!(first.match_id, id);
    assert_eq!(first.layout, 0);
    assert_eq!(first.settings, settings);
    assert_eq!(first.walls_in_use, 2);
    assert_eq!(
        first.seats,
        vec![
            FileSeat {
                slot: 0,
                team: 0,
                kind: SeatKind::Person,
                colour: 7,
                // "0 for a person".
                builder: AiLevel::Random,
                // A133: the name the match showed for the seat.
                name: "Player 1".to_string(),
            },
            FileSeat {
                slot: 1,
                team: 1,
                kind: SeatKind::Ai,
                colour: 2,
                // Section 16.4: the lobby's AI plays at Medium.
                builder: AiLevel::Medium,
                // A duel's AI seat has no name of its own (section 4.3).
                name: "Anvil".to_string(),
            },
        ]
    );
    // Field 7: "empty when draft/ban is off".
    assert!(first.bans.is_empty());
    // Field 9 while the match goes on.
    for file in &after_round {
        assert_eq!(file.outcome, MatchOutcome::NotFinished);
        assert_eq!(file.winner_team, NOBODY);
        assert_eq!(file.reason, FileEndReason::None);
        assert_eq!(file.out_slot, NOBODY);
        assert_eq!(file.out_reason, OutReason::None);
    }

    // Field 8: one entry per round, each with both plans in slot order and
    // one finished attempt. The nonces are drawn in slot order, two per
    // round, after the match ID (section 13.5).
    let last = &after_round[2];
    for (index, round) in last.rounds.iter().enumerate() {
        assert_eq!(round.round, index as u32 + 1);
        let slots: Vec<u8> = round.plans.iter().map(|plan| plan.slot).collect();
        assert_eq!(slots, [0, 1]);
        assert_eq!(round.plans[0].nonce, nonce_at(16 + 64 * index));
        assert_eq!(round.plans[1].nonce, nonce_at(48 + 64 * index));
        assert_eq!(
            round.plans[0].plan,
            encode_round_plan(&RoundPlan::default())
        );
        assert_eq!(round.attempts.len(), 1);
        assert_eq!(round.attempts[0].attempt, 0);
        assert_eq!(round.attempts[0].final_tick, 1);
        assert_eq!(round.attempts[0].status, AttemptStatus::Verified);
        assert_ne!(round.attempts[0].digest, StateDigest([0; 16]));
    }
    // Each save is the whole file again: the earlier rounds are unchanged.
    assert_eq!(after_round[1].rounds[..1], first.rounds[..]);
    assert_eq!(last.rounds[..2], after_round[1].rounds[..]);

    // The file survives encoding and decoding, bit for bit.
    for file in &after_round {
        let bytes = encode_match_file(file);
        assert_eq!(decode_match_file(&bytes).as_ref(), Ok(file));
    }

    // DV4: the file reproduces every battle and the match state. The view
    // is in Build 4: one `begin_round` further than the replayed rounds.
    // Neither player named a card, so each skipped the offers of rounds 2
    // and 3 for 50 gold (R20.6), and Build 4 has its own offer (R20.4).
    let (mut expected, seed_of_round_before) = replay(last);
    begin_round(&mut expected);
    deal_offer_of_round(&mut expected, &last.match_id, seed_of_round_before);
    assert_eq!(expected.round, 4);
    assert_eq!(
        expected.offer.as_ref().map(|offer| offer.cards.len()),
        Some(4)
    );
    assert_eq!(run.state(), expected);

    // At Game over the file is written again, with the outcome (field 9).
    run.ok(Command::Surrender);
    let output = run.step(0);
    assert_eq!(output.match_files.len(), 1);
    let ended = &output.match_files[0];
    assert_eq!(ended.rounds, last.rounds);
    assert_eq!(ended.outcome, MatchOutcome::Won);
    assert_eq!(ended.winner_team, 1);
    assert_eq!(ended.reason, FileEndReason::Surrender);
    assert_eq!(ended.out_slot, 0);
    assert_eq!(ended.out_reason, OutReason::None, "0 for a surrender");
    let bytes = encode_match_file(ended);
    assert_eq!(decode_match_file(&bytes).as_ref(), Ok(ended));
    // A133: of personal information the file holds only each seat's
    // display name.
    assert!(
        bytes
            .windows(b"Player 1".len())
            .any(|window| window == b"Player 1"),
        "the match file keeps the seat's display name"
    );
}

// ---------------------------------------------------------------------------
// Section 4.1, R7.21 and R8.30: surrender, leaving, and the end of a match.
// ---------------------------------------------------------------------------

/// Section 4.1: "when one takes effect that player is out, and in a duel
/// every client moves to Game over with the other player as winner and the
/// reason surrendered." Section 13.2: `surrender`, `phase_started`,
/// `match_ended`. Section 13.3: the file's field 9.
#[test]
fn section_4_1_a_surrender_in_build_ends_the_match_for_the_other_player() {
    let mut run = Run::started();
    run.ok(Command::Surrender);
    let output = run.step(0);
    let id = match_id_at(0);

    let kinds: Vec<EventKind> = output
        .game_events
        .iter()
        .map(|event| event.kind.clone())
        .collect();
    assert_eq!(
        kinds,
        vec![
            EventKind::Surrender { player: Slot(0) },
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(1)),
                reason: protocol::event::MatchEndReason::Surrender,
                // No round reached its battle.
                rounds: 0,
                placings: duel_placings(Some(1)),
            },
        ]
    );
    assert!(
        output
            .game_events
            .iter()
            .all(|event| event.context.match_id == Some(id))
    );

    assert_eq!(output.match_files.len(), 1, "at Game over");
    let file = &output.match_files[0];
    assert!(file.rounds.is_empty(), "no round had every Reveal in");
    assert_eq!(
        (
            file.outcome,
            file.winner_team,
            file.reason,
            file.out_slot,
            file.out_reason
        ),
        (
            MatchOutcome::Won,
            1,
            FileEndReason::Surrender,
            0,
            OutReason::None
        )
    );

    let (end, rounds, match_code, rematch_available) = run.game_over();
    assert_eq!(
        end,
        MatchEnd {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(1)),
            reason: FileEndReason::Surrender,
            out_slot: Some(Slot(0)),
            out_reason: OutReason::None,
            round: 1,
        }
    );
    assert!(rounds.is_empty());
    assert_eq!(match_code, None, "no battle finished");
    assert!(rematch_available);
    // R8.30: the player who surrenders is out at once, whatever their LP.
    let state = run.state();
    assert!(state.players[0].out);
    assert_eq!(state.players[0].lp, 3_000);
    assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(1)));
}

/// R7.21: "A player can surrender in Ban, Build, Reveal and Battle." Section
/// 13.3: an attempt whose status never became final has status 4, the tick
/// it had reached and 16 zero bytes as digest; the Game over screen lists
/// the round as not finished.
#[test]
fn r7_21_a_surrender_during_the_battle_leaves_the_attempt_unfinished() {
    let mut run = in_a_long_battle(None);
    assert_eq!(run.step(200).ticks_run, 6);
    run.ok(Command::Surrender);
    let output = run.step(0);
    assert_eq!(
        names(&output.game_events),
        ["surrender", "phase_started", "match_ended"],
        "no battle_ended and no round_result"
    );
    assert_eq!(
        output.game_events.last().map(|event| event.kind.clone()),
        Some(EventKind::MatchEnded {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(1)),
            reason: protocol::event::MatchEndReason::Surrender,
            rounds: 1,
            placings: duel_placings(Some(1)),
        })
    );
    let file = &output.match_files[0];
    assert_eq!(
        file.rounds[0].attempts,
        vec![FileAttempt {
            attempt: 0,
            final_tick: 6,
            digest: StateDigest([0; 16]),
            status: AttemptStatus::NotFinished,
            out: Vec::new(),
        }]
    );
    let bytes = encode_match_file(file);
    assert_eq!(decode_match_file(&bytes).as_ref(), Ok(file));

    let (end, rounds, match_code, _) = run.game_over();
    assert_eq!(end.reason, FileEndReason::Surrender);
    assert_eq!(end.round, 1);
    assert_eq!(
        rounds,
        vec![RoundSummary {
            round: 1,
            outcome: None,
            winner_team: None,
            status: AttemptStatus::NotFinished,
        }]
    );
    assert_eq!(match_code, None);
    // The battle stopped: no tick runs on Game over.
    assert_eq!(run.step(1_000), Output::default());
}

/// R7.21 with draft/ban: a surrender in the ban phase. Section 13.3: "bans:
/// ... empty when ... the match ended before the bans were revealed".
#[test]
fn r7_21_a_surrender_in_the_ban_phase() {
    let mut run = Run::started_with(MatchSettings {
        draft_ban: true,
        ..PLAIN
    });
    run.ok(Command::ToggleBan(UnitKind::Scout));
    run.ok(Command::Surrender);
    let output = run.step(0);
    assert_eq!(
        names(&output.game_events),
        ["surrender", "phase_started", "match_ended"]
    );
    let file = &output.match_files[0];
    assert!(file.bans.is_empty());
    assert!(file.rounds.is_empty());
    assert_eq!(file.outcome, MatchOutcome::Won);
    assert_eq!(file.reason, FileEndReason::Surrender);
    let (end, _, _, _) = run.game_over();
    // The match ended before round 1.
    assert_eq!(end.round, 0);
    assert!(run.state().banned.is_empty());
}

/// R8.30: "Once a match is decided it stays decided: nothing that happens
/// afterwards ... changes the winner." R7.21: later match-ending events are
/// ignored.
#[test]
fn r8_30_once_decided_the_match_stays_decided() {
    let mut run = Run::started();
    run.quick_round();
    run.ok(Command::Surrender);
    run.step(0);
    let end = run.game_over();
    let state = run.state();
    let events = run.events.len();
    let files = run.files.len();

    for command in [
        Command::Surrender,
        Command::LockIn,
        Command::Continue,
        Command::ConfirmBans,
        Command::SetSpeed(BattleSpeed::X4),
        Command::SetPaused(true),
        buy(UnitKind::Sniper),
    ] {
        assert_eq!(run.refused(command.clone()), Refusal::NotNow, "{command:?}");
    }
    // Time changes nothing either: no timer runs on Game over (section 4.1).
    for _ in 0..5 {
        assert_eq!(run.step(60_000), Output::default());
    }
    assert_eq!(run.game_over(), end);
    assert_eq!(run.state(), state);
    assert_eq!(run.events.len(), events);
    assert_eq!(run.files.len(), files);
    // The table of rounds of the Game over screen: round 1 was computed by
    // this game and counts as verified (section 4.3).
    assert_eq!(end.1.len(), 1);
    assert_eq!(end.1[0].round, 1);
    assert_eq!(end.1[0].status, AttemptStatus::Verified);
    assert_eq!(end.1[0].winner_team, Some(TeamId(1)));
    // The match's digest is the final digest of the last round (section
    // 13.7).
    assert_eq!(end.2, Some(run.files[0].rounds[0].attempts[0].digest));
}

/// Section 4.1: Game over, "All players asked for a rematch -> Lobby (same
/// seats, colours and settings)"; R7.16: "every ready cleared ... A new
/// Start gives a new match_id"; section 8.12: the AI always agrees.
#[test]
fn r7_16_a_rematch_returns_to_the_lobby_with_the_same_seats_colours_and_settings() {
    let settings = MatchSettings {
        walls: 4,
        draft_ban: false,
        ..MatchSettings::against_ai_start()
    };
    let mut run = Run::in_lobby(settings, None);
    run.ok(Command::SetColour(6));
    run.ok(Command::SetReady(true));
    run.ok(Command::StartMatch);
    assert_eq!(run.refused(Command::SetRematch(true)), Refusal::NotNow);
    run.ok(Command::Surrender);
    run.step(0);

    run.ok(Command::SetRematch(true));
    let output = run.step(0);
    assert_eq!(
        output
            .game_events
            .iter()
            .map(|event| event.kind.clone())
            .collect::<Vec<_>>(),
        vec![EventKind::Rematch {
            player: Slot(0),
            wanted: true
        }]
    );
    let Place::Lobby(lobby) = run.session.view().place else {
        panic!("not back in the lobby");
    };
    assert_eq!(lobby.mode, PlayMode::AgainstAi);
    assert_eq!(lobby.local_slot, Slot(0));
    assert_eq!(lobby.lobby.settings, settings);
    assert_eq!(
        lobby.lobby.seats,
        vec![person_seat(0, "Player 1", 6, false), ai_seat(1, "Anvil", 2)]
    );
    assert_eq!(lobby.start, Err(StartBlocked::NotAllReady));

    // A new `Start`: a new match ID (the next 16 bytes of the source: the
    // first match drew its ID and no nonce), life points and gold afresh.
    run.ok(Command::SetReady(true));
    run.ok(Command::StartMatch);
    run.step(0);
    assert_eq!(run.in_match(|view| view.match_id), match_id_at(16));
    assert_eq!(run.state(), build_one_state(WallLayoutId(4)));
    assert_eq!(run.files.len(), 1, "only the first match's file so far");
}

/// R7.21: "Leave match is a surrender followed by leaving the session";
/// section 10.8: Main menu on Game over leaves the session.
#[test]
fn r7_21_leaving_a_match_is_a_surrender_followed_by_leaving() {
    let mut run = Run::started();
    run.ok(Command::Leave);
    assert_eq!(run.session.view().place, Place::Menu);
    let output = run.step(0);
    assert_eq!(
        names(&output.game_events),
        ["surrender", "phase_started", "match_ended"]
    );
    assert_eq!(output.match_files.len(), 1);
    assert_eq!(output.match_files[0].reason, FileEndReason::Surrender);
    assert_eq!(output.match_files[0].out_slot, 0);

    // From Game over: the main menu, at once, and nothing more is written.
    let mut run = Run::started();
    run.ok(Command::Surrender);
    run.step(0);
    run.ok(Command::Leave);
    assert_eq!(run.session.view().place, Place::Menu);
    assert_eq!(run.step(0), Output::default());

    // A session lasts as long as the program: a new lobby can be opened.
    run.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    assert!(matches!(run.session.view().place, Place::Lobby(_)));
}

/// R7.21: "On the Result screen, where there is no surrender, it sends
/// Leave only and the rules for a gone player apply": the player who leaves
/// forfeits, having left (section 7.6), unless the round already settled
/// the match.
#[test]
fn r7_21_leaving_on_the_result_screen_forfeits_as_a_player_who_left() {
    let mut run = Run::started();
    run.ok(Command::LockIn);
    run.step(0);
    run.step(34);
    assert_eq!(run.phase(), Some(PhaseName::Result));
    assert!(run.in_match(|view| view.escape.leaving_forfeits));
    run.ok(Command::Leave);
    assert_eq!(run.session.view().place, Place::Menu);
    let output = run.step(0);
    assert_eq!(
        output
            .game_events
            .iter()
            .map(|event| event.kind.clone())
            .collect::<Vec<_>>(),
        vec![
            EventKind::Forfeit {
                player: Slot(0),
                reason: OutReason::Left,
            },
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(1)),
                reason: protocol::event::MatchEndReason::Forfeit,
                rounds: 1,
                placings: duel_placings(Some(1)),
            },
        ]
    );
    assert_eq!(output.match_files.len(), 1);
    let file = &output.match_files[0];
    assert_eq!(
        (file.outcome, file.reason, file.out_slot, file.out_reason),
        (
            MatchOutcome::Won,
            FileEndReason::Forfeit,
            0,
            OutReason::Left
        )
    );
    // The round itself was finished and counted.
    assert_eq!(file.rounds[0].attempts[0].status, AttemptStatus::Verified);
}

// ---------------------------------------------------------------------------
// Section 8.10: draft and ban.
// ---------------------------------------------------------------------------

/// R8.29: one ban phase before round 1; each player picks 0, 1 or 2 kinds;
/// picks are exchanged like plans; the banned set is the union; a banned
/// kind cannot be bought. The AI's pick list is always empty. Section 4.2:
/// the revealed bans are shown for 2 s. Section 10.4: the states of the
/// screen. Section 13.3: the file's `bans`.
#[test]
fn r8_29_the_ban_phase_picks_commits_reveals_and_bans() {
    let mut run = Run::in_lobby(
        MatchSettings {
            draft_ban: true,
            // R4.1: the ban phase has its timer while the build phase has one.
            build_timer_s: 60,
            ..PLAIN
        },
        None,
    );
    run.ok(Command::StartMatch);
    let output = run.step(0);
    let id = match_id_at(0);
    // Section 7.3: with draft/ban on the first phase is the ban phase.
    assert_eq!(
        output
            .game_events
            .iter()
            .map(|event| event.kind.clone())
            .collect::<Vec<_>>(),
        vec![
            EventKind::MatchStarted {
                layout: 0,
                walls: 0,
                walls_in_use: 0,
                draft_ban: true,
                settings: protocol::message::MatchSettings {
                    walls: 0,
                    draft_ban: true,
                    build_timer_s: 60,
                    ..protocol::message::MatchSettings::against_ai_start()
                },
                seats: vec![
                    EventSeat {
                        player: Slot(0),
                        team: TeamId(0),
                        kind: SeatKind::Person,
                    },
                    EventSeat {
                        player: Slot(1),
                        team: TeamId(1),
                        kind: SeatKind::Ai,
                    },
                ],
            },
            EventKind::PhaseStarted {
                phase: PhaseName::Ban
            },
        ]
    );

    let ban = |run: &Run| {
        run.in_match(|view| match &view.phase {
            PhaseView::Ban(BanView {
                timer_left_ms,
                picks,
                stage,
            }) => (
                *timer_left_ms,
                picks.to_vec(),
                match stage {
                    BanStage::Choosing => "choosing".to_string(),
                    BanStage::Confirmed => "confirmed".to_string(),
                    BanStage::Revealed(bans) => format!("{bans:?}"),
                },
            ),
            other => panic!("not in the ban phase: {other:?}"),
        })
    };
    assert_eq!(
        ban(&run),
        (
            Some(FLOW_CONSTANTS.ban_phase_ms),
            vec![],
            "choosing".to_string()
        )
    );
    // The match state before round 1: round 0, no gold yet (R8.20).
    assert_eq!(run.state(), new_match(LayoutId::Duel, WallLayoutId::NONE));

    // Section 10.4, "Choosing": a card toggles; "a third pick is refused
    // with You can ban 2".
    run.ok(Command::ToggleBan(UnitKind::Sniper));
    run.ok(Command::ToggleBan(UnitKind::Chaff));
    assert_eq!(ban(&run).1, [UnitKind::Sniper, UnitKind::Chaff]);
    assert_eq!(
        run.refused(Command::ToggleBan(UnitKind::Scout)),
        Refusal::BanLimit
    );
    run.ok(Command::ToggleBan(UnitKind::Sniper));
    assert_eq!(ban(&run).1, [UnitKind::Chaff]);
    run.ok(Command::ToggleBan(UnitKind::Sniper));
    assert_eq!(ban(&run).1, [UnitKind::Chaff, UnitKind::Sniper]);
    // The build phase's controls are not the ban phase's.
    assert_eq!(run.refused(Command::LockIn), Refusal::NotNow);
    assert_eq!(run.refused(buy(UnitKind::Scout)), Refusal::NotNow);
    run.step(1_000);
    assert_eq!(ban(&run).0, Some(FLOW_CONSTANTS.ban_phase_ms - 1_000));

    // Confirm: commit, the AI commits, both reveal, the bans are applied.
    run.ok(Command::ConfirmBans);
    let output = run.step(0);
    let own_nonce = nonce_at(16);
    let ai_nonce = nonce_at(48);
    // Section 7.2: a ban list is a list of kind numbers; Chaff is kind 6
    // and Sniper kind 7 (section 12.1).
    let own_bytes = encode_ban_list(&[6, 7]);
    let ai_bytes = encode_ban_list(&[]);
    assert_eq!(
        output
            .game_events
            .iter()
            .map(|event| event.kind.clone())
            .collect::<Vec<_>>(),
        vec![
            // R7.8: round 0, attempt 0, the ban phase.
            EventKind::PlanCommitted {
                player: Slot(0),
                commitment: plan_commitment(&id, 0, 0, PhaseKind::Ban, 0, &own_nonce, &own_bytes),
            },
            EventKind::PlanCommitted {
                player: Slot(1),
                commitment: plan_commitment(&id, 0, 0, PhaseKind::Ban, 1, &ai_nonce, &ai_bytes),
            },
            EventKind::BansRevealed {
                banned: vec![UnitKind::Chaff, UnitKind::Sniper],
            },
        ]
    );
    let revealed = vec![
        RevealedBan {
            slot: Slot(0),
            kind: UnitKind::Chaff,
        },
        RevealedBan {
            slot: Slot(0),
            kind: UnitKind::Sniper,
        },
    ];
    assert_eq!(ban(&run).2, format!("{revealed:?}"));
    assert_eq!(run.state().banned, [UnitKind::Chaff, UnitKind::Sniper]);
    assert_eq!(run.phase(), Some(PhaseName::Ban));
    // The cards are locked.
    assert_eq!(
        run.refused(Command::ToggleBan(UnitKind::Scout)),
        Refusal::NotNow
    );
    assert_eq!(run.refused(Command::ConfirmBans), Refusal::NotNow);

    // "Showing the revealed bans: 2 s", then Build 1 (R7.9).
    assert_eq!(run.step(SHOW_BANS_MS - 1), Output::default());
    assert_eq!(run.phase(), Some(PhaseName::Ban));
    let output = run.step(1);
    assert_eq!(
        output.game_events,
        vec![event(
            in_round(id, 1, 0),
            EventKind::PhaseStarted {
                phase: PhaseName::Build
            }
        )]
    );
    let mut expected = build_one_state(WallLayoutId::NONE);
    expected.banned = vec![UnitKind::Chaff, UnitKind::Sniper];
    assert_eq!(run.state(), expected);
    assert_eq!(run.build().1, Some(60_000), "the host's build timer");

    // Domain rule 16: a banned kind cannot be bought by anyone.
    assert_eq!(
        run.refused(buy(UnitKind::Sniper)),
        Refusal::Draft(EditRefusal::KindBanned)
    );
    run.ok(buy(UnitKind::Scout));
    run.ok(Command::LockIn);
    let output = run.step(0);
    let ai_packs: Vec<u8> = output
        .game_events
        .iter()
        .find_map(|event| match &event.kind {
            EventKind::PlanRevealed {
                player: Slot(1),
                plan,
                ..
            } => Some(plan.packs.iter().map(|pack| pack.kind).collect()),
            _ => None,
        })
        .expect("the AI's plan_revealed");
    assert!(!ai_packs.is_empty());
    assert!(!ai_packs.contains(&(UnitKind::Chaff as u8)));
    assert!(!ai_packs.contains(&(UnitKind::Sniper as u8)));
    assert!(!names(&run.events).contains(&"plan_invalid"));

    // Section 13.3, field 7: the ban lists in slot order, as revealed. The
    // nonces of round 1 are the next two the source gives.
    run.ok(Command::Surrender);
    run.step(0);
    let file = run.files.last().expect("a match file at Game over");
    assert_eq!(
        file.bans,
        vec![
            FilePlan {
                slot: 0,
                nonce: own_nonce,
                plan: own_bytes,
            },
            FilePlan {
                slot: 1,
                nonce: ai_nonce,
                plan: ai_bytes,
            },
        ]
    );
    assert_eq!(file.rounds[0].plans[0].nonce, nonce_at(80));
    assert_eq!(file.rounds[0].plans[1].nonce, nonce_at(112));
    assert!(file.settings.draft_ban);
    let bytes = encode_match_file(file);
    assert_eq!(decode_match_file(&bytes).as_ref(), Ok(file));
}

/// Section 4.1, Ban: "Timer end confirms the current picks." Section 4.2:
/// the ban phase lasts 30 s.
#[test]
fn section_4_2_the_ban_timer_confirms_the_current_picks_when_it_ends() {
    let mut run = Run::started_with(MatchSettings {
        draft_ban: true,
        // R4.1: the ban phase has its timer while the build phase has one.
        build_timer_s: 60,
        ..PLAIN
    });
    run.ok(Command::ToggleBan(UnitKind::Scout));
    assert_eq!(run.step(BAN_MS - 1), Output::default());
    assert_eq!(run.phase(), Some(PhaseName::Ban));
    assert!(run.state().banned.is_empty());

    let output = run.step(1);
    assert_eq!(
        names(&output.game_events),
        ["plan_committed", "plan_committed", "bans_revealed"]
    );
    assert_eq!(run.state().banned, [UnitKind::Scout]);
    assert_eq!(run.phase(), Some(PhaseName::Ban));
    run.step(SHOW_BANS_MS);
    assert_eq!(run.phase(), Some(PhaseName::Build));
}

/// R8.29: a player may pick no kind at all; then nothing is banned.
#[test]
fn r8_29_no_pick_bans_nothing() {
    let mut run = Run::started_with(MatchSettings {
        draft_ban: true,
        ..PLAIN
    });
    run.ok(Command::ConfirmBans);
    let output = run.step(0);
    assert_eq!(
        output.game_events.last().map(|event| event.kind.clone()),
        Some(EventKind::BansRevealed { banned: vec![] })
    );
    run.step(SHOW_BANS_MS);
    assert!(run.state().banned.is_empty());
    run.ok(buy(UnitKind::Sniper));
}

// ---------------------------------------------------------------------------
// Section 13.7: fault injection in a match.
// ---------------------------------------------------------------------------

/// Section 13.7: `--debug-corrupt TICK` "adds 1 raw unit to the HP of the
/// lowest-ID living unit in every battle on this client ... applied when
/// the state's tick count becomes TICK, before that tick's digest is taken
/// (for 0: when the battle is created)".
#[test]
fn section_13_7_the_fault_is_injected_before_the_digest_of_its_tick() {
    let clean = in_a_long_battle(None);
    let clean_battle = clean.battle();
    // The lowest ID is the local Sniper's: slot 0, counter 1.
    assert_eq!(clean_battle.units[0].id, UnitId::from_parts(Slot(0), 1));
    let tick_0 = |run: &Run| {
        run.events
            .iter()
            .find_map(|event| match event.kind {
                EventKind::BattleStarted { digest, .. } => Some(digest),
                _ => None,
            })
            .expect("a battle_started event")
    };
    assert_eq!(tick_0(&clean), digest_of(&clean_battle));

    // TICK 0: when the battle is created, before the tick-0 digest.
    let at_zero = in_a_long_battle(Some(0));
    let mut expected = clean_battle.clone();
    expected.units[0].hp = Fx::from_raw(clean_battle.units[0].hp.raw() + 1);
    assert_eq!(at_zero.battle(), expected);
    assert_eq!(tick_0(&at_zero), digest_of(&expected));
    assert_ne!(tick_0(&at_zero), tick_0(&clean));

    // TICK 5: the tick-0 digest is the clean one, and after five ticks the
    // state differs by that one raw unit.
    let mut clean = clean;
    let mut at_five = in_a_long_battle(Some(5));
    assert_eq!(tick_0(&at_five), tick_0(&clean));
    assert_eq!(at_five.battle(), clean_battle);
    // 134 ms are 4.02 ticks.
    assert_eq!(clean.step(134).ticks_run, 4);
    assert_eq!(at_five.step(134).ticks_run, 4);
    assert_eq!(at_five.battle(), clean.battle(), "not yet");
    assert_eq!(clean.step(33).ticks_run, 1);
    assert_eq!(at_five.step(33).ticks_run, 1);
    let mut expected = clean.battle();
    assert_eq!(expected.tick, 5);
    expected.units[0].hp = Fx::from_raw(expected.units[0].hp.raw() + 1);
    assert_eq!(at_five.battle(), expected);

    // TICK 30: applied before that tick's digest is taken, so the digest of
    // tick 30 is that of the corrupted state.
    let mut at_thirty = in_a_long_battle(Some(30));
    let mut clean = in_a_long_battle(None);
    for _ in 0..10 {
        assert_eq!(clean.step(100).ticks_run, 3);
        assert_eq!(at_thirty.step(100).ticks_run, 3);
    }
    let digest_30 = |run: &Run| {
        run.events
            .iter()
            .find_map(|event| match event.kind {
                EventKind::DigestSent { digest, .. } if event.context.tick == Some(30) => {
                    Some(digest)
                }
                _ => None,
            })
            .expect("a digest of tick 30")
    };
    let mut expected = clean.battle();
    assert_eq!(expected.tick, 30);
    assert_eq!(digest_30(&clean), digest_of(&expected));
    expected.units[0].hp = Fx::from_raw(expected.units[0].hp.raw() + 1);
    assert_eq!(at_thirty.battle(), expected);
    assert_eq!(digest_30(&at_thirty), digest_of(&expected));
}

// ---------------------------------------------------------------------------
// Section 13.5: a match between two AI seats.
// ---------------------------------------------------------------------------

/// Section 13.5: "an offline match between two AI players on the duel
/// layout, walls random, without draft/ban", slot 0 at level A and slot 1
/// at level B, which the file's seats hold (section 13.3, field 6); "session
/// draws the match ID first (16 bytes), then in each round the nonces in
/// slot order (32 bytes each)". It runs until it is decided or, here, three
/// rounds were played.
#[test]
fn section_13_5_a_match_between_two_ai_seats_runs_by_itself() {
    let mut run = Run::new();
    let builders = [AiLevel::Easy, AiLevel::Hard];
    assert_eq!(run.session.start_ai_only_match(builders), Ok(()));
    // "Refused unless the session is at the main menu."
    assert_eq!(
        run.session.start_ai_only_match(builders),
        Err(Refusal::NotNow)
    );
    let output = run.step(0);
    let id = match_id_at(0);
    let walls = random_wall_layout(LayoutId::Duel, &id);

    assert_eq!(
        output.game_events[0],
        event(
            in_match_context(id),
            EventKind::MatchStarted {
                layout: 0,
                walls: 6,
                walls_in_use: walls.0,
                draft_ban: false,
                settings: protocol::message::MatchSettings {
                    walls: 6,
                    draft_ban: false,
                    ..protocol::message::MatchSettings::against_ai_start()
                },
                seats: vec![
                    EventSeat {
                        player: Slot(0),
                        team: TeamId(0),
                        kind: SeatKind::Ai,
                    },
                    EventSeat {
                        player: Slot(1),
                        team: TeamId(1),
                        kind: SeatKind::Ai,
                    },
                ],
            }
        )
    );
    // Nobody is waited for: both seats lock in at once and the battle
    // starts with the match.
    assert_eq!(
        names(&output.game_events),
        [
            "match_started",
            "phase_started",
            "plan_committed",
            "plan_committed",
            "phase_started",
            "plan_revealed",
            "plan_revealed",
            "phase_started",
            "battle_started",
            "digest_sent",
        ]
    );
    run.in_match(|view| {
        assert_eq!(view.mode, PlayMode::AgainstAi);
        assert_eq!(view.local_slot, Slot(0), "as in a replay");
        assert_eq!(view.match_id, id);
        assert_eq!(view.state.wall_layout, walls);
        let kinds: Vec<SeatKind> = view.players.iter().map(|player| player.kind).collect();
        assert_eq!(kinds, [SeatKind::Ai, SeatKind::Ai]);
    });
    // No person plays, so no command of a player is taken.
    for command in [
        Command::LockIn,
        Command::Surrender,
        Command::Continue,
        Command::SetSpeed(BattleSpeed::X4),
        Command::SetRematch(true),
        buy(UnitKind::Sniper),
    ] {
        assert_eq!(run.refused(command.clone()), Refusal::NotNow, "{command:?}");
    }

    // The caller drives the updates: a second of real time each, of which a
    // frame runs at most 8 ticks.
    const ROUNDS: usize = 3;
    run.until(1_000, 1_500, |run| {
        run.files.len() >= ROUNDS || run.phase() == Some(PhaseName::GameOver)
    });
    assert!(run.outputs.iter().all(|output| output.ticks_run <= 8));
    assert!(!names(&run.events).contains(&"plan_invalid"));
    assert!(!names(&run.events).contains(&"forfeit"));
    assert!(!names(&run.events).contains(&"surrender"));

    let decided = run.phase() == Some(PhaseName::GameOver);
    let last = run.files.last().expect("a match file");
    assert_eq!(last.game_version, VERSION);
    assert_eq!(last.match_id, id);
    assert_eq!(last.layout, 0);
    assert_eq!(
        last.settings,
        MatchSettings {
            walls: 6,
            draft_ban: false,
            ..MatchSettings::against_ai_start()
        }
    );
    assert_eq!(last.walls_in_use, walls.0);
    assert_eq!(
        last.seats,
        vec![
            FileSeat {
                slot: 0,
                team: 0,
                kind: SeatKind::Ai,
                colour: 1,
                builder: AiLevel::Easy,
                name: String::new(),
            },
            FileSeat {
                slot: 1,
                team: 1,
                kind: SeatKind::Ai,
                colour: 2,
                builder: AiLevel::Hard,
                name: String::new(),
            },
        ]
    );
    assert!(last.bans.is_empty());
    if decided {
        assert_ne!(last.outcome, MatchOutcome::NotFinished);
    } else {
        assert_eq!(last.rounds.len(), ROUNDS);
        assert_eq!(last.outcome, MatchOutcome::NotFinished);
    }
    for (index, round) in last.rounds.iter().enumerate() {
        assert_eq!(round.round, index as u32 + 1);
        assert_eq!(round.plans[0].slot, 0);
        assert_eq!(round.plans[0].nonce, nonce_at(16 + 64 * index));
        assert_eq!(round.plans[1].slot, 1);
        assert_eq!(round.plans[1].nonce, nonce_at(48 + 64 * index));
        assert_eq!(round.attempts.len(), 1);
        assert_eq!(round.attempts[0].status, AttemptStatus::Verified);
    }

    // Round 1's plans are the levels' (section 8.12), each seat with its
    // own level and nothing to read of the other yet (R19.5).
    let state = build_one_state(walls);
    for (slot, builder) in [(0u8, builders[0]), (1u8, builders[1])] {
        let plan = ai::plan_round(&state, &id, Slot(slot), builder, &Opponent::nothing());
        assert_eq!(
            last.rounds[0].plans[usize::from(slot)].plan,
            encode_round_plan(&plan)
        );
    }

    // The file reproduces every battle (DV4), and survives being written.
    replay(last);
    let bytes = encode_match_file(last);
    assert_eq!(decode_match_file(&bytes).as_ref(), Ok(last));

    // The caller has seen enough: it leaves, and the session is at the
    // main menu again.
    run.ok(Command::Leave);
    assert_eq!(run.session.view().place, Place::Menu);
}

// ---------------------------------------------------------------------------
// HR1, HR2: the same inputs give the same match.
// ---------------------------------------------------------------------------

/// Two sessions with the same random source, the same clock and the same
/// commands return the same outputs, update for update, and the same match
/// files (R5.3, CQ5).
#[test]
fn two_sessions_with_the_same_inputs_produce_the_same_outputs_and_match_files() {
    fn play() -> Run {
        let mut run = Run::in_lobby(
            MatchSettings {
                walls: 6,
                draft_ban: true,
                ..MatchSettings::against_ai_start()
            },
            None,
        );
        run.ok(Command::StartMatch);
        run.step(16);
        run.ok(Command::ToggleBan(UnitKind::Artillery));
        run.ok(Command::ConfirmBans);
        run.until(16, 200, |run| run.phase() == Some(PhaseName::Build));
        // Round 1: a Sniper in the corner, and a battle at changing speeds.
        run.ok(buy(UnitKind::Sniper));
        run.step(700);
        run.ok(Command::LockIn);
        run.step(16);
        run.ok(Command::SetSpeed(BattleSpeed::X4));
        for frame in 0..40 {
            run.step(16 + frame % 5);
        }
        run.ok(Command::SetPaused(true));
        run.step(500);
        run.ok(Command::SetPaused(false));
        run.until(250, 1_000, |run| run.phase() == Some(PhaseName::Result));
        run.until(1_000, 10, |run| run.phase() == Some(PhaseName::Build));
        // Round 2: nothing bought (the Sniper of round 1 fights again,
        // R8.27); then a surrender in Build 3.
        run.ok(Command::LockIn);
        run.until(250, 1_000, |run| run.phase() == Some(PhaseName::Result));
        run.ok(Command::Continue);
        run.step(16);
        run.ok(Command::Surrender);
        run.step(16);
        run
    }
    let first = play();
    let second = play();
    assert_eq!(first.outputs.len(), second.outputs.len());
    assert_eq!(first.outputs, second.outputs);
    assert_eq!(first.files, second.files);
    assert_eq!(first.files.len(), 3, "two Result screens and Game over");
    assert_eq!(first.session.view().place, second.session.view().place);
    assert!(first.outputs.iter().any(|output| output.ticks_run > 0));
}

/// R5.3: everything random comes from the source handed in: a different
/// source gives a different match ID and different nonces, and so another
/// seed.
#[test]
fn r5_3_another_random_source_gives_another_match() {
    let seed_of = |start: u8| {
        let config = SessionConfig {
            game_version: VERSION.to_string(),
            corrupt_tick: None,
        };
        let mut session = Session::new(config, Box::new(CountingSource(start)));
        for command in [
            Command::PlayAgainstAi {
                name: "Player 1".to_string(),
            },
            Command::SetReady(true),
            Command::StartMatch,
            Command::LockIn,
        ] {
            assert_eq!(session.command(command), Ok(()));
        }
        let output = session.update(1_000, Vec::new());
        output
            .game_events
            .iter()
            .find_map(|event| match event.kind {
                EventKind::BattleStarted { seed, .. } => Some((event.context.match_id, seed)),
                _ => None,
            })
            .expect("a battle_started event")
    };
    let (id_a, seed_a) = seed_of(0);
    let (id_b, seed_b) = seed_of(100);
    assert_eq!(id_a, Some(match_id_at(0)));
    assert_eq!(id_b, Some(match_id_at(100)));
    assert_ne!(seed_a, seed_b);
}

/// Section 16.9, `play`: "Every seat of the layout is an AI. `--builder` is
/// still given exactly twice: the seats with an even slot use A and those
/// with an odd slot B ... Walls are random among those the layout allows
/// (R16.1), and everything else is as section 13.5 says, the random source
/// included."
#[test]
fn section_16_9_a_match_of_ai_seats_on_a_larger_layout_runs_by_itself() {
    let builders = [AiLevel::Random, AiLevel::Hard];
    for (layout, seats) in [(LayoutId::Ffa4, 4u8), (LayoutId::Rr8, 8u8)] {
        let mut run = Run::new();
        assert_eq!(run.session.start_ai_only_match_on(layout, builders), Ok(()));
        // "Refused unless the session is at the main menu."
        assert_eq!(
            run.session.start_ai_only_match_on(layout, builders),
            Err(Refusal::NotNow)
        );
        run.step(0);
        let id = match_id_at(0);
        let walls = random_wall_layout(layout, &id);
        run.until(1_000, 1_500, |run| {
            run.files.len() >= 2 || run.phase() == Some(PhaseName::GameOver)
        });
        assert!(!names(&run.events).contains(&"plan_invalid"));
        assert!(!names(&run.events).contains(&"forfeit"));

        let last = run.files.last().expect("a match file");
        assert_eq!(last.match_id, id);
        assert_eq!(last.layout, layout as u8);
        assert_eq!(
            last.settings,
            MatchSettings {
                walls: 6,
                draft_ban: false,
                ..MatchSettings::against_ai_start()
            }
        );
        assert_eq!(last.walls_in_use, walls.0);
        let expected: Vec<FileSeat> = (0..seats)
            .map(|slot| FileSeat {
                slot,
                team: slot,
                kind: SeatKind::Ai,
                colour: slot + 1,
                name: String::new(),
                builder: builders[usize::from(slot % 2)],
            })
            .collect();
        assert_eq!(last.seats, expected, "{layout:?}");
        assert!(last.bans.is_empty());
        assert_eq!(last.rounds.len(), 2, "{layout:?}");
        for (index, round) in last.rounds.iter().enumerate() {
            assert_eq!(round.round, index as u32 + 1);
            assert_eq!(round.plans.len(), usize::from(seats));
            // The nonces are drawn in slot order, after the match ID.
            for (slot, plan) in round.plans.iter().enumerate() {
                assert_eq!(usize::from(plan.slot), slot);
                let drawn_before = 16 + 32 * (usize::from(seats) * index + slot);
                assert_eq!(plan.nonce, nonce_at(drawn_before), "{layout:?}");
            }
            assert_eq!(round.attempts.len(), 1);
            assert_eq!(round.attempts[0].status, AttemptStatus::Verified);
        }
    }
}

/// Section 13.5: on the `duel` layout the entry with a layout is the one
/// without.
#[test]
fn section_16_9_a_match_of_ai_seats_on_the_duel_layout_is_section_13_5s() {
    let builders = [AiLevel::Medium, AiLevel::Random];
    let mut with_layout = Run::new();
    let mut without = Run::new();
    assert_eq!(
        with_layout
            .session
            .start_ai_only_match_on(LayoutId::Duel, builders),
        Ok(())
    );
    assert_eq!(without.session.start_ai_only_match(builders), Ok(()));
    for run in [&mut with_layout, &mut without] {
        run.until(1_000, 1_500, |run| !run.files.is_empty());
    }
    assert_eq!(with_layout.files, without.files);
    // The test layout is not one a match is played on.
    assert_eq!(
        Run::new()
            .session
            .start_ai_only_match_on(LayoutId::Test8, builders),
        Err(Refusal::NotNow)
    );
}

/// R4.1 (A142): the ban phase follows the build timer: with No limit it has
/// no timer, and waits for the picks to be confirmed.
#[test]
fn r4_1_with_no_limit_the_ban_phase_has_no_timer() {
    let mut run = Run::started_with(MatchSettings {
        draft_ban: true,
        ..PLAIN
    });
    let ban_timer = |run: &Run| {
        run.in_match(|view| match &view.phase {
            PhaseView::Ban(ban) => ban.timer_left_ms,
            other => panic!("not in the ban phase: {other:?}"),
        })
    };
    assert_eq!(ban_timer(&run), None);
    for _ in 0..10 {
        run.step(BUILD_MS);
    }
    assert_eq!(ban_timer(&run), None);
    assert_eq!(run.phase(), Some(PhaseName::Ban));
}

/// R4.3 and R8.29 (A142): the match's settings give the starting life
/// points, the gold, the packs per round and the bans per player.
#[test]
fn r4_3_the_match_reads_its_numbers_from_the_settings() {
    let mut run = Run::started_with(MatchSettings {
        starting_lp: 1_500,
        gold_per_round: 300,
        packs_per_round: 2,
        ..PLAIN
    });
    let state = run.state();
    assert!(state.players.iter().all(|player| player.lp == 1_500));
    // R17.13: the starting 100, and 300 x 1.
    assert!(state.players.iter().all(|player| player.gold == 400));
    // Two Chaff packs cost 2 x 20; a third is over the 2 packs per round.
    run.ok(buy(UnitKind::Chaff));
    run.ok(buy(UnitKind::Chaff));
    assert_eq!(
        run.refused(buy(UnitKind::Chaff)),
        Refusal::Draft(session::EditRefusal::PackLimit)
    );

    let mut run = Run::started_with(MatchSettings {
        draft_ban: true,
        bans_per_player: 1,
        build_timer_s: 60,
        ..PLAIN
    });
    run.ok(Command::ToggleBan(UnitKind::Sniper));
    assert_eq!(
        run.refused(Command::ToggleBan(UnitKind::Chaff)),
        Refusal::BanLimit
    );
}

/// Section 12.11 (A142): a lobby opens with the settings remembered for its
/// kind and mode; the mode chosen takes its own; remembered settings that
/// are not all valid are not used.
#[test]
fn section_12_11_a_lobby_opens_with_the_remembered_settings() {
    let settings_of = |run: &Run| match run.session.view().place {
        Place::Lobby(lobby) => lobby.lobby.settings,
        other => panic!("not in the lobby: {other:?}"),
    };
    let duel = MatchSettings {
        build_timer_s: 120,
        starting_lp: 5_000,
        ..MatchSettings::against_ai_start()
    };
    let free_for_all = MatchSettings {
        walls: 8,
        points_to_win: 2_000,
        ..MatchSettings::against_ai_start()
    };
    let mut run = Run::new();
    run.ok(Command::Remember(Box::new(session::RememberedSettings {
        against_ai: [Some(duel), Some(free_for_all), None],
        ..session::RememberedSettings::default()
    })));
    run.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    assert_eq!(settings_of(&run), duel);
    run.ok(Command::SetLayout(LayoutId::Ffa4));
    assert_eq!(settings_of(&run), free_for_all);
    // No table for the round robin: the lobby keeps what it has, with a
    // walls setting the mode does not allow made off.
    run.ok(Command::SetLayout(LayoutId::Rr8));
    assert_eq!(
        settings_of(&run),
        MatchSettings {
            walls: 0,
            ..free_for_all
        }
    );

    let mut run = Run::new();
    let broken = MatchSettings {
        packs_per_round: 9,
        ..duel
    };
    run.ok(Command::Remember(Box::new(session::RememberedSettings {
        against_ai: [Some(broken), None, None],
        ..session::RememberedSettings::default()
    })));
    run.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    assert_eq!(settings_of(&run), PLAIN);
}

/// R4.3 and section 13.3 (A142): a match file of a match with other
/// numbers replays to the same digests with `sim` alone, from the settings
/// it records.
#[test]
fn r4_3_a_match_file_with_other_numbers_replays_the_same() {
    let settings = MatchSettings {
        starting_lp: 1_500,
        gold_per_round: 300,
        packs_per_round: 5,
        longest_battle_s: 240,
        ..PLAIN
    };
    let mut run = Run::started_with(settings);
    run.quick_round();
    let file = run.quick_round();
    assert_eq!(file.settings, settings);
    let (replayed, _) = replay(&file);
    assert_eq!(replayed.rules, settings.rules());
    assert_eq!(replayed.round, 2);
}

// ---------------------------------------------------------------------------
// Section 8.9, the reinforcement cards' base (R20.1 to R20.9).
// ---------------------------------------------------------------------------

/// Rebuilds the duel of `file` with `session`'s stepper, as the Replays
/// screen and `mech-harness run` do: every attempt must end at the tick and
/// with the digest the file records. The match state after the last round.
fn stepped(file: &MatchFile) -> MatchState {
    let mut stepper = Stepper::start(file, None).expect("a known layout");
    let mut bytes = Vec::new();
    for file_round in &file.rounds {
        let begun = stepper.begin_round(file_round).expect("rounds in order");
        for held in &file_round.attempts {
            let mut run = stepper.battle(&begun, held).expect("valid plans");
            run.run_to(stop_tick(held), |_| {});
            assert!(run.is_over());
            assert_eq!(run.battle().tick, held.final_tick);
            assert_eq!(run.digest(&mut bytes), held.digest);
            stepper.count(held.status, run.battle());
        }
    }
    stepper.finish(file);
    stepper.state().clone()
}

/// The events of `round` with the given name, in order.
fn of_round<'a>(events: &'a [GameEvent], round: u32, name: &str) -> Vec<&'a EventKind> {
    events
        .iter()
        .filter(|event| event.context.round == Some(round) && event.kind.name() == name)
        .map(|event| &event.kind)
        .collect()
}

/// R20.2, R20.4, R20.6, R20.7 and section 13.2, in a match against the AI:
/// round 1 has no offer; round 2 has one of four cards, which is logged as
/// `card_offered` before the plans; the local player takes a card and holds
/// it, and so does the AI (R20.31); each plan's `card_taken` follows its
/// `plan_revealed`; and the match file reproduces all of it, with `sim`
/// alone and with the stepper (DV4). In round 3 the player names none, which
/// is a skip for 50 gold.
#[test]
fn r20_4_a_round_from_the_second_has_an_offer_and_a_card_taken_is_held_and_replayed() {
    // The first match, by where its random source starts, in which the AI
    // takes a card of round 2's offer: what is dealt depends on the match
    // ID, and the AI skips an offer that is worth too little to it.
    let ai_takes_a_card = |first: &u8| {
        let mut run = Run::started_from(*first);
        run.quick_round();
        run.quick_round();
        !run.state().players[1].cards.is_empty()
    };
    let first = (0..=u8::MAX)
        .find(ai_takes_a_card)
        .expect("a match in which the AI takes a card in round 2");
    let mut run = Run::started_from(first);
    assert_eq!(run.state().offer, None);
    run.quick_round();
    assert!(of_round(&run.events, 1, "card_offered").is_empty());
    assert!(of_round(&run.events, 1, "card_taken").is_empty());

    // Build 2: the offer, the same in the view's match state.
    let before = run.state();
    assert_eq!(before.round, 2);
    let offer = before.offer.clone().expect("round 2 has an offer");
    assert_eq!(offer.cards.len(), 4);
    // The first card of the offer that asks for no choice.
    let (index, offered) = offer
        .cards
        .iter()
        .enumerate()
        .find(|(_, offered)| card_row(offered.card).asks == Asks::NONE)
        .expect("a card of the offer that asks for nothing");
    let position = u8::try_from(index + 1).unwrap();
    let cost = card_cost(&before.players[0], offered);
    run.ok(Command::Draft(DraftEdit::TakeCard {
        position,
        kind: None,
        tech: None,
        pack: None,
    }));
    let file = run.quick_round();
    let ai_plan = of_round(&run.events, 2, "plan_revealed")
        .into_iter()
        .find_map(|kind| match kind {
            EventKind::PlanRevealed { player, plan, .. } if *player == Slot(1) => {
                Some(plan.clone())
            }
            _ => None,
        })
        .expect("the AI's plan");
    let ai_takes = *offer.at(ai_plan.card).expect("the AI takes a card");

    // Section 13.2: one `card_offered`, before the first `plan_revealed`.
    let round_2: Vec<&'static str> = run
        .events
        .iter()
        .filter(|event| event.context.round == Some(2))
        .map(|event| event.kind.name())
        .filter(|name| ["card_offered", "plan_revealed", "card_taken"].contains(name))
        .collect();
    assert_eq!(
        round_2,
        [
            "card_offered",
            "plan_revealed",
            "card_taken",
            "plan_revealed",
            "card_taken"
        ]
    );
    assert_eq!(
        of_round(&run.events, 2, "card_offered"),
        [&EventKind::CardOffered {
            cards: offer.cards.clone()
        }]
    );
    assert_eq!(
        of_round(&run.events, 2, "card_taken"),
        [
            &EventKind::CardTaken {
                player: Slot(0),
                card: Some(offered.card),
                kind: offered.kind,
            },
            &EventKind::CardTaken {
                player: Slot(1),
                card: Some(ai_takes.card),
                kind: ai_takes.kind,
            },
        ]
    );

    // What each plan left: the player paid the card and got no skip gold,
    // and the AI's plan leaves what the check says.
    let revealed = of_round(&run.events, 2, "plan_revealed");
    for kind in revealed {
        let EventKind::PlanRevealed {
            player,
            plan,
            gold_after,
        } = kind
        else {
            unreachable!("filtered by name");
        };
        if *player == Slot(0) {
            assert_eq!(plan.card, position);
            assert_eq!(*gold_after, before.players[0].gold - cost);
        } else {
            let gold = validate_plan(&before, *player, plan).expect("a valid plan");
            assert_eq!(*gold_after, gold);
        }
    }

    // R20.7: a card is held from round 2 on, by the player who took it.
    let now = run.state();
    assert_eq!(now.round, 3);
    assert_eq!(
        now.players[0].cards,
        [HeldCard {
            card: offered.card,
            kind: offered.kind,
            tech: None,
            round: 2,
            used: false,
        }]
    );
    let held_by_the_ai: Vec<(Card, Option<UnitKind>, u32)> = now.players[1]
        .cards
        .iter()
        .map(|held| (held.card, held.kind, held.round))
        .collect();
    assert_eq!(held_by_the_ai, [(ai_takes.card, ai_takes.kind, 2)]);
    // Round 3 has its own offer, worked out again.
    assert!(now.offer.is_some());

    // DV4: the file gives the same match state to `sim` alone and to the
    // stepper, and both are the live match one `begin_round` earlier.
    let (replayed, seed_of_round_before) = replay(&file);
    assert_eq!(stepped(&file), replayed);
    let mut expected = replayed;
    begin_round(&mut expected);
    deal_offer_of_round(&mut expected, &file.match_id, seed_of_round_before);
    assert_eq!(now, expected);

    // R20.6: in round 3 the player buys nothing and names no card.
    run.quick_round();
    assert_eq!(
        of_round(&run.events, 3, "card_taken")[0],
        &EventKind::CardTaken {
            player: Slot(0),
            card: None,
            kind: None,
        }
    );
    let EventKind::PlanRevealed {
        player: Slot(0),
        gold_after,
        ..
    } = of_round(&run.events, 3, "plan_revealed")[0]
    else {
        panic!("slot 0's plan comes first");
    };
    assert_eq!(*gold_after, now.players[0].gold + SKIP_GOLD);
}

/// A match in Build 2 whose offer holds `card`, with the card's place in it:
/// in round 1 the player bought one pack of each of `kinds`. The match is the
/// first, by where its random source starts, that offers the card: what is
/// dealt also depends on what the players own (R20.4).
fn in_build_2_with(card: Card, kinds: &[UnitKind]) -> (Run, u8) {
    (0..=u8::MAX)
        .find_map(|first| {
            let mut run = Run::started_from(first);
            for kind in kinds {
                run.ok(buy(*kind));
            }
            run.ok(Command::LockIn);
            run.until(100, 10_000, |run| run.phase() == Some(PhaseName::Result));
            run.ok(Command::Continue);
            run.step(0);
            let offer = run.state().offer.expect("round 2 has an offer");
            let index = offer.cards.iter().position(|dealt| dealt.card == card)?;
            Some((run, u8::try_from(index + 1).unwrap()))
        })
        .expect("a match whose second round offers the card")
}

/// R20.24 and R20.25 through a whole match: a pack of round 1 is sold in
/// round 2 and a beacon is drawn about the other one. The battle has the
/// beacon and its followers, the next build phase has neither, the gold paid
/// comes back, and the match file gives the same battles and the same match
/// state again.
#[test]
fn r20_24_and_r20_25_a_sale_and_a_beacon_are_played_and_replayed() {
    let (mut run, position) =
        in_build_2_with(Card::MobileBeacon, &[UnitKind::Striker, UnitKind::Chaff]);
    let before = run.state();
    let [strikers, chaff] = before.players[0].packs[..] else {
        panic!("two packs: {:?}", before.players[0].packs);
    };
    let sold = PackId(chaff.first_unit_id.0);
    let up = |from: Vec2, dy: i32| Vec2 {
        x: from.x,
        y: from.y - Fx::from_int(dy),
    };
    // Straight towards the other player, in this plain arena.
    let beacon = PlannedBeacon {
        centre: strikers.centre,
        bend: up(strikers.centre, 100),
        end: up(strikers.centre, 200),
    };
    run.ok(Command::Draft(DraftEdit::TakeCard {
        position,
        kind: None,
        tech: None,
        pack: None,
    }));
    run.ok(Command::Draft(DraftEdit::Sell { pack: sold }));
    run.ok(Command::Draft(DraftEdit::DrawBeacon { beacon }));
    run.ok(Command::LockIn);
    run.step(0);

    let battle = run.battle();
    assert_eq!(battle.players[0].beacon, Some(beacon));
    assert_eq!(battle.players[1].beacon, None);
    let own = |unit: &&sim::state::Unit| unit.owner == Slot(0);
    assert_eq!(
        battle.units.iter().filter(own).count(),
        sim::data::pack(UnitKind::Striker).size as usize,
        "the Chaff were sold"
    );
    assert!(
        battle
            .units
            .iter()
            .all(|unit| (unit.route_left == 2) == (unit.owner == Slot(0)))
    );

    run.until(100, 10_000, |run| run.phase() == Some(PhaseName::Result));
    run.ok(Command::Continue);
    run.step(0);
    let now = run.state();
    assert_eq!(now.players[0].beacon, None);
    assert_eq!(now.players[0].packs.len(), 1);
    // The card's 50 paid, the Chaff's price back, and round 3's 3 x 200.
    assert_eq!(
        now.players[0].gold,
        before.players[0].gold - 50 + chaff.paid + 3 * PLAIN.rules().gold_per_round
    );

    // DV4: the file gives the same battles to `sim` alone and to the stepper.
    let file = run.files.last().expect("a match file").clone();
    let (replayed, seed_of_round_before) = replay(&file);
    assert_eq!(stepped(&file), replayed);
    let mut expected = replayed;
    begin_round(&mut expected);
    deal_offer_of_round(&mut expected, &file.match_id, seed_of_round_before);
    assert_eq!(now, expected);
}

/// R20.1: with the setting off no round has an offer, nothing is logged
/// about cards, nobody gains a skip's gold, and a plan that names a card is
/// refused; the match file records the setting.
#[test]
fn r20_1_with_the_cards_off_a_match_plays_as_before() {
    let settings = MatchSettings {
        cards: false,
        ..PLAIN
    };
    // The first match, by where its random source starts, in which the AI
    // skips round 2's offer, as the player does: what is dealt depends on
    // the match ID, and an AI that takes a card has no skip's gold and may
    // buy other packs.
    let ai_skips = |first: &u8| {
        let mut on = Run::started_from(*first);
        on.quick_round();
        on.quick_round();
        on.state().players[1].cards.is_empty()
    };
    let first = (0..=u8::MAX)
        .find(ai_skips)
        .expect("a match in which the AI skips the offer of round 2");
    let mut on = Run::started_from(first);
    let mut off = Run::started_from_with(first, settings);
    on.quick_round();
    off.quick_round();
    assert!(on.state().offer.is_some());
    assert_eq!(off.state().offer, None);
    assert_eq!(
        off.refused(Command::Draft(DraftEdit::TakeCard {
            position: 1,
            kind: None,
            tech: None,
            pack: None,
        })),
        Refusal::Draft(EditRefusal::Card)
    );
    on.quick_round();
    let file = off.quick_round();
    assert_eq!(file.settings, settings);
    assert!(
        !names(&off.events)
            .iter()
            .any(|name| name.starts_with("card_"))
    );
    // Both matches are in Build 3 with the same plans but for the skips:
    // one skip each, of round 2, apart.
    for slot in 0..2 {
        assert_eq!(on.state().players[slot].cards, []);
        assert_eq!(
            on.state().players[slot].packs,
            off.state().players[slot].packs
        );
        assert_eq!(
            on.state().players[slot].gold,
            off.state().players[slot].gold + SKIP_GOLD
        );
    }
    let (replayed, _) = replay(&file);
    assert_eq!(stepped(&file), replayed);
}
