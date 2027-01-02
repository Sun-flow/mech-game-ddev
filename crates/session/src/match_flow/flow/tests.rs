//! Tests of the match flow's crate-internal side: what the local client says
//! (`Session::outgoing`), and what the functions [`receive`],
//! [`settle_round`] and [`player_gone`] do when another client's messages,
//! a round's confirmation and a gone player are handed in, as the online
//! module will hand them (SPECS.md sections 4.1, 7.4, 7.5, 7.6 and 8.11).
//!
//! The other client here is the host of a duel, and the local client its
//! joiner in slot 1: a joiner's lobby opens on `Welcome`, so the tests need
//! nothing but messages. Battles have no units, or units on one side only,
//! so each is over after one tick (R8.15) and its outcome follows from
//! R8.16 alone.

use std::ops::{Deref, DerefMut};

use protocol::event::{EventKind, LpChange, MatchEndReason, PhaseName, PlanInvalidReason};
use protocol::hash::{plan_commitment, round_seed};
use protocol::match_file::{
    AttemptStatus, FileEndReason, FilePlan, MatchOutcome, NOBODY, OutReason, decode_match_file,
    encode_match_file,
};
use protocol::message::{
    BattleSpeed, Commit, Continue, Digest, Lobby, LobbyState, Phase, PhaseKind, Rematch, Reveal,
    Seat, SeatKind, SetColour, SetReady, Speed, Start, Surrender, Welcome,
};
use protocol::plan::encode_round_plan;
use protocol::{GameEvent, MatchFile, MatchId, Message, Nonce, StateDigest};
use sim::data::layout;
use sim::{
    Fx, LayoutId, PlannedPack, RoundOutcome, RoundPlan, Slot, TeamId, UnitId, UnitKind, Vec2,
};

use super::{
    MatchPhase, Stage, open_online_lobby, open_online_lobby_on, player_gone, receive, seat_joiner,
    settle_round,
};
use crate::command::{Command, Refusal, StartBlocked, SurrenderBlocked};
use crate::constants::FLOW_CONSTANTS;
use crate::draft::DraftEdit;
use crate::match_flow::{advance, match_file};
use crate::output::Output;
use crate::session::SessionConfig;
use crate::support::{PLAIN, Solo, buy, empty_seat, in_duel_zone, nonce_at, person_seat};
use crate::view::{
    BuildStage, Confirmation, DamageRow, MatchEnd, PackDamage, PhaseView, Place, PlayMode,
    PlayerRoundStatistics, ResultClock, RoundStatistics,
};

/// The match ID the host's `Start` carries in these tests.
const ID: MatchId = MatchId([9; 16]);

/// The host's nonce in these tests.
const HOST_NONCE: Nonce = Nonce([7; 32]);

/// The Result screen's 10 s, in the unit of the clock.
const RESULT_MS: u64 = FLOW_CONSTANTS.result_screen_ms as u64;

/// A lobby of two people, both ready.
fn lobby_of_two() -> LobbyState {
    LobbyState {
        layout: 0,
        settings: PLAIN,
        seats: vec![
            person_seat(0, "Player 1", 1, true),
            person_seat(1, "Player 2", 2, true),
        ],
    }
}

/// A session with its fake clock: the rig the match flow's tests share,
/// with the messages this file hands in and the views it reads.
struct Client(Solo);

impl Deref for Client {
    type Target = Solo;

    fn deref(&self) -> &Solo {
        &self.0
    }
}

impl DerefMut for Client {
    fn deref_mut(&mut self) -> &mut Solo {
        &mut self.0
    }
}

impl Client {
    /// A session at the main menu.
    fn new() -> Client {
        let config = SessionConfig {
            game_version: env!("CARGO_PKG_VERSION").to_string(),
            corrupt_tick: None,
        };
        Client(Solo::new(config, 1_000))
    }

    /// A joiner in slot 1 of the host's lobby.
    fn joined() -> Client {
        let mut client = Client::new();
        client.hear(Message::Welcome(Welcome {
            from: 0,
            your_slot: 1,
            lobby: lobby_of_two(),
        }));
        client
    }

    /// A joiner in Build 1 of a duel without walls and without draft/ban.
    fn in_build_1() -> Client {
        let mut client = Client::joined();
        client.hear(Message::Start(Start {
            from: 0,
            match_id: ID,
            lobby: lobby_of_two(),
        }));
        client.hear_phase(1, 0, PhaseKind::Build);
        client.step(0);
        client
    }

    /// A message arrives.
    fn hear(&mut self, message: Message) {
        receive(&mut self.session, &message);
    }

    /// The host's `Phase` arrives.
    fn hear_phase(&mut self, round: u32, attempt: u8, phase: PhaseKind) {
        self.hear(Message::Phase(Phase {
            from: 0,
            round,
            attempt,
            phase,
        }));
    }

    /// The host's `Commit` to `bytes` for `round` arrives.
    fn hear_commit(&mut self, round: u32, bytes: &[u8]) {
        let commitment = plan_commitment(&ID, round, 0, PhaseKind::Build, 0, &HOST_NONCE, bytes);
        self.hear(Message::Commit(Commit {
            from: 0,
            round,
            attempt: 0,
            phase: PhaseKind::Build,
            commitment,
        }));
    }

    /// The host's `Reveal` of `bytes` for `round` arrives, with `nonce`.
    fn hear_reveal(&mut self, round: u32, nonce: Nonce, bytes: &[u8]) {
        self.hear(Message::Reveal(Reveal {
            from: 0,
            round,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce,
            plan: bytes.to_vec(),
        }));
    }

    /// Lets `dt_ms` pass and advances the flow as an update does, without
    /// the end of the update that empties the list of messages said.
    fn advance_only(&mut self, dt_ms: u64) {
        self.now_ms += dt_ms;
        self.session.now_ms = self.now_ms;
        advance(&mut self.session);
    }

    /// What the local client said since the last update.
    fn said(&self) -> Vec<Message> {
        self.session.outgoing.clone()
    }

    fn phase(&self) -> PhaseName {
        self.in_match(|view| view.phase.name())
    }

    /// The Result view's confirmation and clock.
    fn result(&self) -> (Confirmation, ResultClock) {
        self.in_match(|view| match &view.phase {
            PhaseView::Result(result) => (result.confirmation, result.clock),
            other => panic!("not on the Result screen: {other:?}"),
        })
    }

    /// How the match ended, and whether a rematch is available.
    fn game_over(&self) -> (MatchEnd, bool) {
        self.in_match(|view| match &view.phase {
            PhaseView::GameOver(over) => (over.end, over.rematch_available),
            other => panic!("not on Game over: {other:?}"),
        })
    }

    /// Life points by slot.
    fn lp(&self) -> Vec<i32> {
        self.in_match(|view| view.state.players.iter().map(|player| player.lp).collect())
    }

    /// Plays the plan exchange of `round` with the host revealing
    /// `host_bytes`: lock in, the host's commitment, the host's reveal.
    fn exchange(&mut self, round: u32, host_bytes: &[u8]) {
        self.ok(Command::LockIn);
        self.hear_commit(round, host_bytes);
        self.hear_reveal(round, HOST_NONCE, host_bytes);
    }

    /// From Build 1 to the Result screen of round 1 with nothing bought on
    /// either side: a battle with no units, over after one tick, a draw.
    fn play_an_empty_round_to_its_result(&mut self) {
        self.exchange(1, &empty_plan());
        self.step(34);
        assert_eq!(self.phase(), PhaseName::Result);
    }
}

/// The bytes of a plan with nothing in it.
fn empty_plan() -> Vec<u8> {
    encode_round_plan(&RoundPlan::default())
}

/// Buying a Sniper (cost 100, one unit worth 100, a box of 20 x 20). It
/// drops into the local player's deploy zone, at the free spot nearest the
/// zone's centre (R8.25).
fn buy_sniper() -> Command {
    Command::Draft(DraftEdit::Buy {
        kind: UnitKind::Sniper,
    })
}

/// The kinds of the events, in order.
fn kinds(events: &[GameEvent]) -> Vec<EventKind> {
    events.iter().map(|event| event.kind.clone()).collect()
}

/// The names of the events, in order.
fn names(events: &[GameEvent]) -> Vec<&'static str> {
    events.iter().map(|event| event.kind.name()).collect()
}

/// The outcome fields of a match file (field 9 of section 13.3).
fn outcome(file: &MatchFile) -> (MatchOutcome, u8, FileEndReason, u8, OutReason) {
    (
        file.outcome,
        file.winner_team,
        file.reason,
        file.out_slot,
        file.out_reason,
    )
}

// ---------------------------------------------------------------------------
// What the local client says (section 7.2), written as if a network were
// there.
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

/// Sections 4.3 and 7.3: against the AI the flow paces the match, so it
/// writes the host's `Lobby`, `Start` and `Phase` and the local player's own
/// messages, in order; the AI's are handed in and never said.
#[test]
fn section_7_2_against_the_ai_the_flow_writes_the_local_and_the_hosts_messages() {
    let mut client = Client::new();
    client.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    client.ok(Command::SetReady(true));
    let Place::Lobby(view) = client.session.view().place else {
        panic!("not in the lobby");
    };
    let lobby = view.lobby.clone();
    // "Sends Lobby after every change."
    assert_eq!(
        client.said(),
        vec![Message::Lobby(Lobby {
            from: 0,
            lobby: lobby.clone()
        })]
    );
    client.step(0);
    assert!(
        client.said().is_empty(),
        "the list is emptied by the update"
    );

    // `Start` with a fresh match ID, "followed at once by the first Phase".
    client.ok(Command::StartMatch);
    let id = MatchId(nonce_at(0).0[..16].try_into().expect("16 bytes"));
    assert_eq!(
        client.said(),
        vec![
            Message::Start(Start {
                from: 0,
                match_id: id,
                lobby,
            }),
            Message::Phase(Phase {
                from: 0,
                round: 1,
                attempt: 0,
                phase: PhaseKind::Build,
            }),
        ]
    );
    client.step(0);

    // R7.8, R7.9, section 7.5: Commit, then Reveal, then the tick-0 digest.
    client.ok(Command::LockIn);
    let own_nonce = nonce_at(16);
    let own_bytes = empty_plan();
    let said = client.said();
    assert_eq!(said.len(), 3, "{said:?}");
    assert_eq!(
        said[0],
        Message::Commit(Commit {
            from: 0,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            commitment: plan_commitment(&id, 1, 0, PhaseKind::Build, 0, &own_nonce, &own_bytes),
        })
    );
    assert_eq!(
        said[1],
        Message::Reveal(Reveal {
            from: 0,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce: own_nonce,
            plan: own_bytes,
        })
    );
    let Message::Digest(Digest {
        from: 0,
        round: 1,
        attempt: 0,
        board: 0,
        tick: 0,
        last: false,
        digest: tick_0,
    }) = said[2]
    else {
        panic!("not the tick-0 digest: {:?}", said[2]);
    };
    let output = client.step(0);
    assert!(kinds(&output.game_events).contains(&EventKind::DigestSent {
        board: 0,
        last: false,
        digest: tick_0
    }));

    // The battle (only the AI has units): the last digest.
    client.advance_only(34);
    let said = client.said();
    assert!(
        matches!(
            said.as_slice(),
            [Message::Digest(Digest {
                from: 0,
                round: 1,
                attempt: 0,
                tick: 1,
                last: true,
                ..
            })]
        ),
        "{said:?}"
    );
    client.step(0);

    // R7.22: Continue, then the host's next `Phase`.
    client.ok(Command::Continue);
    assert_eq!(
        client.said(),
        vec![
            Message::Continue(Continue {
                from: 0,
                round: 1,
                attempt: 0,
            }),
            Message::Phase(Phase {
                from: 0,
                round: 2,
                attempt: 0,
                phase: PhaseKind::Build,
            }),
        ]
    );
    client.step(0);

    // R7.21: the surrender; R7.16: the rematch and the lobby that follows.
    client.ok(Command::Surrender);
    assert_eq!(
        client.said(),
        vec![Message::Surrender(Surrender { from: 0 })]
    );
    client.step(0);
    client.ok(Command::SetRematch(true));
    let said = client.said();
    assert_eq!(
        said[0],
        Message::Rematch(Rematch {
            from: 0,
            wanted: true
        })
    );
    assert!(matches!(said[1], Message::Lobby(_)), "{said:?}");
    assert_eq!(said.len(), 2);
}

/// R7.18: the local player's `Speed`.
#[test]
fn r7_18_a_speed_change_is_said() {
    let mut client = Client::new();
    for command in [
        Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        },
        Command::SetReady(true),
        Command::StartMatch,
        Command::LockIn,
    ] {
        client.ok(command);
    }
    client.step(0);
    client.ok(Command::SetSpeed(BattleSpeed::X4));
    assert_eq!(
        client.said(),
        vec![Message::Speed(Speed {
            from: 0,
            speed: BattleSpeed::X4
        })]
    );
}

// ---------------------------------------------------------------------------
// A joiner: the lobby, `Start` and `Phase` arrive from the host.
// ---------------------------------------------------------------------------

/// Section 7.3: "on Welcome opens the lobby". The host owns the lobby: the
/// joiner cannot edit the settings or start the match. Section 4.2: "each
/// client runs its own timer from the moment it receives the phase message
/// from the host" (R7.7).
#[test]
fn section_7_3_a_joiner_follows_the_hosts_lobby_start_and_phase() {
    let mut client = Client::joined();
    {
        let Place::Lobby(view) = client.session.view().place else {
            panic!("the lobby did not open");
        };
        assert_eq!(view.mode, PlayMode::Online);
        assert_eq!(view.local_slot, Slot(1));
        assert_eq!(view.lobby, &lobby_of_two());
    }
    assert_eq!(
        client.session.command(Command::StartMatch),
        Err(Refusal::NotNow)
    );
    assert_eq!(
        client
            .session
            .command(Command::SetMatchSettings(lobby_of_two().settings)),
        Err(Refusal::NotNow)
    );

    // The host's `Lobby` replaces the joiner's copy.
    let mut changed = lobby_of_two();
    changed.settings.walls = 2;
    changed.seats[0].ready = false;
    client.hear(Message::Lobby(Lobby {
        from: 0,
        lobby: changed.clone(),
    }));
    {
        let Place::Lobby(view) = client.session.view().place else {
            panic!("not in the lobby");
        };
        assert_eq!(view.lobby, &changed);
    }

    // `Start`, then the first `Phase`, which starts the timer.
    client.hear(Message::Start(Start {
        from: 0,
        match_id: ID,
        lobby: lobby_of_two(),
    }));
    client.step(500);
    client.hear_phase(1, 0, PhaseKind::Build);
    let output = client.step(0);
    assert_eq!(
        names(&output.game_events),
        ["match_started", "phase_started"]
    );
    assert!(client.said().is_empty());
    client.in_match(|view| {
        assert_eq!(view.mode, PlayMode::Online);
        assert_eq!(view.match_id, ID);
        assert_eq!(view.local_slot, Slot(1));
        assert_eq!(view.state.round, 1);
        let kinds: Vec<SeatKind> = view.players.iter().map(|player| player.kind).collect();
        assert_eq!(kinds, [SeatKind::Person, SeatKind::Person]);
        assert_eq!(view.players[0].name, "Player 1");
        assert_eq!(view.players[1].name, "Player 2");
        let PhaseView::Build(build) = &view.phase else {
            panic!("not in Build 1: {:?}", view.phase);
        };
        assert_eq!(build.round, 1);
        assert_eq!(build.timer_left_ms, Some(FLOW_CONSTANTS.build_phase_ms));
        assert_eq!(build.stage, BuildStage::Planning);
    });
    // "In an online match time keeps running": a pause is refused.
    assert_eq!(
        client.session.command(Command::SetPaused(true)),
        Err(Refusal::NotNow)
    );
}

/// Section 7.3: "The host's client owns the lobby: it applies SetColour
/// (only an entry no other seat holds) and SetReady": a joiner's choices are
/// said to the host and take effect when the host's `Lobby` comes back.
/// Section 7.6: "if the host is gone, the joiner returns to the main menu".
#[test]
fn section_7_3_a_joiners_lobby_choices_go_to_the_host() {
    let mut client = Client::joined();
    // The host holds entry 1.
    assert_eq!(
        client.session.command(Command::SetColour(1)),
        Err(Refusal::ColourTaken)
    );
    assert_eq!(
        client.session.command(Command::SetColour(0)),
        Err(Refusal::NotNow)
    );
    client.ok(Command::SetColour(4));
    client.ok(Command::SetReady(false));
    assert_eq!(
        client.said(),
        vec![
            Message::SetColour(SetColour { from: 1, colour: 4 }),
            Message::SetReady(SetReady {
                from: 1,
                ready: false
            }),
        ]
    );
    // Nothing changed yet: the host's `Lobby` says how the lobby stands.
    {
        let Place::Lobby(view) = client.session.view().place else {
            panic!("not in the lobby");
        };
        assert_eq!(view.lobby, &lobby_of_two());
    }
    let mut applied = lobby_of_two();
    applied.seats[1].colour = 4;
    applied.seats[1].ready = false;
    client.hear(Message::Lobby(Lobby {
        from: 0,
        lobby: applied.clone(),
    }));
    {
        let Place::Lobby(view) = client.session.view().place else {
            panic!("not in the lobby");
        };
        assert_eq!(view.lobby, &applied);
    }

    // Another joiner gone changes nothing here; the host gone closes the
    // lobby.
    player_gone(&mut client.session, Slot(1), OutReason::ConnectionLost);
    assert!(matches!(client.session.view().place, Place::Lobby(_)));
    player_gone(&mut client.session, Slot(0), OutReason::Left);
    assert_eq!(client.session.view().place, Place::Menu);
    assert_eq!(client.step(0), Output::default());
}

// ---------------------------------------------------------------------------
// Section 7.4: the plan exchange between two clients.
// ---------------------------------------------------------------------------

/// R7.8 and R7.9 on a joiner: `Commit` when the player locks in; `Reveal`
/// only "when a client holds a Commit from every player"; the battle when it
/// "holds every Reveal", with the seed from the nonces in slot order.
/// Section 4.1: Build (locked in), then Reveal, then Battle.
#[test]
fn r7_9_a_client_reveals_only_when_every_commitment_is_in() {
    let mut client = Client::in_build_1();
    // Slot 1's deploy zone is x 840 to 1,680 (section 12.5).
    client.ok(buy_sniper());
    let own_plan = client.in_match(|view| match &view.phase {
        PhaseView::Build(build) => build.plan.clone(),
        other => panic!("not in Build 1: {other:?}"),
    });
    let own_bytes = encode_round_plan(&own_plan);
    let own_nonce = nonce_at(0);

    client.ok(Command::LockIn);
    assert_eq!(
        client.said(),
        vec![Message::Commit(Commit {
            from: 1,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            commitment: plan_commitment(&ID, 1, 0, PhaseKind::Build, 1, &own_nonce, &own_bytes),
        })]
    );
    let stage = |client: &Client| {
        client.in_match(|view| match &view.phase {
            PhaseView::Build(build) => (build.stage, build.timer_left_ms.is_some()),
            other => panic!("not in Build 1: {other:?}"),
        })
    };
    // Locked in; the timer still runs for the other player.
    assert_eq!(stage(&client), (BuildStage::LockedIn, true));
    assert_eq!(client.phase(), PhaseName::Build);
    let output = client.step(100);
    assert_eq!(names(&output.game_events), ["plan_committed"]);

    // A commitment from a slot that is not in the match is no use.
    client.hear(Message::Commit(Commit {
        from: 5,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        commitment: plan_commitment(&ID, 1, 0, PhaseKind::Build, 5, &HOST_NONCE, &empty_plan()),
    }));
    assert_eq!(stage(&client), (BuildStage::LockedIn, true));

    // The host's commitment: every commitment is in, so the client reveals.
    let host_bytes = empty_plan();
    client.hear_commit(1, &host_bytes);
    assert_eq!(
        client.said(),
        vec![Message::Reveal(Reveal {
            from: 1,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce: own_nonce,
            plan: own_bytes.clone(),
        })]
    );
    // Section 4.1, Reveal: no timer.
    assert_eq!(stage(&client), (BuildStage::WaitingForPlans, false));
    assert_eq!(client.phase(), PhaseName::Reveal);
    let output = client.step(100);
    assert_eq!(
        names(&output.game_events),
        ["plan_committed", "phase_started"]
    );
    // R7.8: "After this the plan cannot change": a second commitment from
    // the host is no use, and the first one stands.
    client.hear_commit(1, &[1, 2, 3]);

    // The host's plan: the battle is created and started at once.
    client.hear_reveal(1, HOST_NONCE, &host_bytes);
    assert_eq!(client.phase(), PhaseName::Battle);
    let said = client.said();
    assert!(
        matches!(
            said.as_slice(),
            [Message::Digest(Digest {
                from: 1,
                round: 1,
                attempt: 0,
                tick: 0,
                last: false,
                ..
            })]
        ),
        "{said:?}"
    );
    let output = client.step(0);
    assert_eq!(
        names(&output.game_events),
        [
            "plan_revealed",
            "plan_revealed",
            "phase_started",
            "battle_started",
            "digest_sent"
        ]
    );
    let seed = output
        .game_events
        .iter()
        .find_map(|event| match event.kind {
            EventKind::BattleStarted { seed, .. } => Some(seed),
            _ => None,
        })
        .expect("a battle_started event");
    // "The N of every player whose plan was applied this round, in slot
    // order": the host's, then the joiner's.
    assert_eq!(seed, round_seed(&ID, 1, 0, &[HOST_NONCE, own_nonce]));

    // Section 13.3: the round has its entry now, plans in slot order.
    let file = match_file(&client.session);
    assert_eq!(
        file.rounds[0].plans,
        vec![
            FilePlan {
                slot: 0,
                nonce: HOST_NONCE,
                plan: host_bytes,
            },
            FilePlan {
                slot: 1,
                nonce: own_nonce,
                plan: own_bytes,
            },
        ]
    );
    assert_eq!(file.match_id, ID);
    assert_eq!(file.outcome, MatchOutcome::NotFinished);
}

/// One way a revealed plan is invalid: what it is called, the bytes the host
/// committed to and revealed, the nonce it revealed them with, and the
/// reason and index the log names.
type InvalidCase = (&'static str, Vec<u8>, Nonce, PlanInvalidReason, Option<u32>);

/// The host's Sniper pack, unit 1 of slot 0, inside its deploy zone.
fn host_sniper() -> PlannedPack {
    PlannedPack {
        kind: UnitKind::Sniper as u8,
        centre: Vec2 {
            x: Fx::from_int(100),
            y: Fx::from_int(100),
        },
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(0), 1),
    }
}

/// AC90: "A plan that levels a pack without the `xp` ... is rejected with
/// reason `level` on every client." The host places a Sniper in round 1,
/// which meets nobody and earns nothing, and levels it in round 2.
#[test]
fn ac90_a_plan_that_levels_a_pack_without_the_xp_is_rejected() {
    let mut client = Client::in_build_1();
    let placed = encode_round_plan(&RoundPlan {
        packs: vec![host_sniper()],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    client.exchange(1, &placed);
    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::Verified);
    client.step(0);
    client.hear_phase(2, 0, PhaseKind::Build);
    client.step(0);
    assert_eq!(client.phase(), PhaseName::Build);
    client.in_match(|view| {
        let pack = &view.state.players[0].packs[0];
        assert_eq!((pack.level, pack.xp), (1, 0));
    });

    let levelled = encode_round_plan(&RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: vec![UnitId::from_parts(Slot(0), 1)],
        ..RoundPlan::default()
    });
    client.exchange(2, &levelled);
    let output = client.step(0);
    let events = kinds(&output.game_events);
    assert!(
        events.contains(&EventKind::PlanInvalid {
            player: Slot(0),
            reason: PlanInvalidReason::Level,
            index: Some(0),
        }),
        "{events:?}"
    );
    assert!(events.contains(&EventKind::Forfeit {
        player: Slot(0),
        reason: OutReason::InvalidPlan,
    }));
    assert_eq!(output.ticks_run, 0, "the battle is not run");
}

/// R7.11: "A revealed plan is invalid if it does not match its commitment,
/// does not decode, leaves bytes over, or fails validation ... every player
/// whose plan is invalid forfeits, with the reason sent a plan that breaks
/// the rules, and the failing entry is logged. If that leaves one team in
/// the match, as in a duel, that team wins ...; either way the battle is
/// not run." Section 13.3: "A round whose reveal ended the match, a plan
/// having been invalid (R7.11), has its plans and an empty `attempts`
/// list".
#[test]
fn r7_11_a_plan_that_breaks_the_rules_forfeits_the_match() {
    // A pack of player 0 whose unit ID carries slot 1 (R8.22, step 2).
    let wrong_owner = encode_round_plan(&RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: Vec2 {
                x: Fx::from_int(100),
                y: Fx::from_int(100),
            },
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(1), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    // AC90, R8.22: a plan that levels a pack of this round fails the step
    // between 4 and 5.
    let level_this_round = encode_round_plan(&RoundPlan {
        packs: vec![host_sniper()],
        techs: Vec::new(),
        levels: vec![UnitId::from_parts(Slot(0), 1)],
        ..RoundPlan::default()
    });
    let mut left_over = empty_plan();
    left_over.push(0);
    let cases: [InvalidCase; 5] = [
        (
            "does not match its commitment",
            empty_plan(),
            Nonce([8; 32]),
            PlanInvalidReason::Commitment,
            None,
        ),
        (
            "does not decode",
            vec![0xFF],
            HOST_NONCE,
            PlanInvalidReason::Decode,
            None,
        ),
        (
            "leaves bytes over",
            left_over,
            HOST_NONCE,
            PlanInvalidReason::Leftover,
            None,
        ),
        (
            "fails validation",
            wrong_owner,
            HOST_NONCE,
            PlanInvalidReason::UnitId,
            Some(0),
        ),
        (
            "levels a pack of this round",
            level_this_round,
            HOST_NONCE,
            PlanInvalidReason::Level,
            Some(0),
        ),
    ];
    for (case, host_bytes, revealed_nonce, reason, index) in cases {
        let mut client = Client::in_build_1();
        client.ok(Command::LockIn);
        client.hear_commit(1, &host_bytes);
        client.step(0);
        client.hear_reveal(1, revealed_nonce, &host_bytes);
        let output = client.step(0);

        assert_eq!(
            kinds(&output.game_events),
            vec![
                EventKind::PlanInvalid {
                    player: Slot(0),
                    reason,
                    index,
                },
                // R7.9: the players are gone through in slot order, and a
                // valid plan is applied.
                EventKind::PlanRevealed {
                    player: Slot(1),
                    plan: RoundPlan::default(),
                    // R17.13: the starting 100 and round 1's 200.
                    gold_after: 300,
                },
                EventKind::Forfeit {
                    player: Slot(0),
                    reason: OutReason::InvalidPlan,
                },
                EventKind::PhaseStarted {
                    phase: PhaseName::GameOver,
                },
                EventKind::MatchEnded {
                    outcome: MatchOutcome::Won,
                    winner_team: Some(TeamId(1)),
                    reason: MatchEndReason::Forfeit,
                    rounds: 0,
                    placings: duel_placings(Some(1)),
                },
            ],
            "{case}"
        );
        assert_eq!(output.ticks_run, 0, "{case}");

        assert_eq!(output.match_files.len(), 1, "{case}");
        let file = &output.match_files[0];
        assert_eq!(file.rounds.len(), 1, "{case}");
        assert_eq!(
            file.rounds[0].plans,
            vec![
                FilePlan {
                    slot: 0,
                    nonce: revealed_nonce,
                    plan: host_bytes,
                },
                FilePlan {
                    slot: 1,
                    nonce: nonce_at(0),
                    plan: empty_plan(),
                },
            ],
            "as it was revealed, valid or not: {case}"
        );
        assert!(file.rounds[0].attempts.is_empty(), "{case}");
        assert_eq!(
            outcome(file),
            (
                MatchOutcome::Won,
                1,
                FileEndReason::Forfeit,
                0,
                OutReason::InvalidPlan
            ),
            "{case}"
        );
        let bytes = encode_match_file(file);
        assert_eq!(decode_match_file(&bytes).as_ref(), Ok(file), "{case}");

        let (end, _) = client.game_over();
        assert_eq!(
            end,
            MatchEnd {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(1)),
                reason: FileEndReason::Forfeit,
                out_slot: Some(Slot(0)),
                out_reason: OutReason::InvalidPlan,
                round: 1,
            },
            "{case}"
        );
        assert!(client.in_match(|view| view.state.players[0].out), "{case}");
    }
}

/// R7.11: "If that leaves no team in the match (both plans of a duel were
/// invalid), the match is a draw." Section 13.3: "With reason 5 (both plans
/// invalid), out_slot is 255 and out_reason 0."
///
/// The local player's own plan is always valid, so the second invalid plan
/// is handed in as messages that name slot 1, before the local player locks
/// in: every client reaches its verdict from the bytes it holds, whoever
/// they came from.
#[test]
fn r7_11_two_invalid_plans_make_the_match_a_draw() {
    let mut client = Client::in_build_1();
    let junk = vec![0xFF];
    let own_nonce = Nonce([3; 32]);
    client.hear(Message::Commit(Commit {
        from: 1,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        commitment: plan_commitment(&ID, 1, 0, PhaseKind::Build, 1, &own_nonce, &junk),
    }));
    // The commitment stands: the local player can no longer lock in.
    assert_eq!(
        client.session.command(Command::LockIn),
        Err(Refusal::NotNow)
    );
    client.hear_commit(1, &junk);
    assert_eq!(client.phase(), PhaseName::Reveal);
    client.hear(Message::Reveal(Reveal {
        from: 1,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        nonce: own_nonce,
        plan: junk.clone(),
    }));
    client.step(0);
    client.hear_reveal(1, HOST_NONCE, &junk);
    let output = client.step(0);

    assert_eq!(
        kinds(&output.game_events),
        vec![
            EventKind::PlanInvalid {
                player: Slot(0),
                reason: PlanInvalidReason::Decode,
                index: None,
            },
            EventKind::PlanInvalid {
                player: Slot(1),
                reason: PlanInvalidReason::Decode,
                index: None,
            },
            EventKind::Forfeit {
                player: Slot(0),
                reason: OutReason::InvalidPlan,
            },
            EventKind::Forfeit {
                player: Slot(1),
                reason: OutReason::InvalidPlan,
            },
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver,
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::Draw,
                winner_team: None,
                reason: MatchEndReason::BothInvalid,
                rounds: 0,
                placings: duel_placings(None),
            },
        ]
    );
    assert_eq!(output.ticks_run, 0, "the battle is not run");
    assert_eq!(output.match_files.len(), 1);
    let file = &output.match_files[0];
    assert_eq!(
        outcome(file),
        (
            MatchOutcome::Draw,
            NOBODY,
            FileEndReason::BothInvalid,
            NOBODY,
            OutReason::None
        )
    );
    assert!(file.rounds[0].attempts.is_empty());
    let bytes = encode_match_file(file);
    assert_eq!(decode_match_file(&bytes).as_ref(), Ok(file));
    let (end, _) = client.game_over();
    assert_eq!(
        end,
        MatchEnd {
            outcome: MatchOutcome::Draw,
            winner_team: None,
            reason: FileEndReason::BothInvalid,
            out_slot: None,
            out_reason: OutReason::None,
            round: 1,
        }
    );
    assert!(client.in_match(|view| view.state.players.iter().all(|player| player.out)));
}

// ---------------------------------------------------------------------------
// Section 7.5: how a round's confirmation ends.
// ---------------------------------------------------------------------------

/// R7.22: while the confirmation is awaited the Result screen shows
/// "Checking with the other player...", Continue is disabled and the 10 s
/// have not started; "the timer starts when the status is final". Verified:
/// the LP changes are applied. Then the host's `Phase` is awaited: "Waiting
/// for the host...".
#[test]
fn r7_22_the_result_screen_waits_for_the_confirmation_and_then_for_the_host() {
    let mut client = Client::in_build_1();
    client.ok(buy_sniper());
    client.exchange(1, &empty_plan());
    client.step(0);
    let output = client.step(34);
    assert_eq!(output.ticks_run, 1);
    // No `round_result` yet: the result is not final.
    assert_eq!(
        names(&output.game_events),
        ["digest_sent", "battle_ended", "phase_started"]
    );
    assert_eq!(
        client.result(),
        (Confirmation::Checking, ResultClock::NotStarted)
    );
    assert_eq!(
        client.session.command(Command::Continue),
        Err(Refusal::NotNow)
    );
    assert_eq!(
        client.session.command(Command::Surrender),
        Err(Refusal::Surrender(SurrenderBlocked::RoundBeingConfirmed))
    );
    // "The LP changes are shown as pending": nothing is applied.
    assert_eq!(client.lp(), [3_000, 3_000]);
    // However long it takes, the clock does not start.
    assert_eq!(client.step(10 * RESULT_MS), Output::default());
    assert_eq!(
        client.result(),
        (Confirmation::Checking, ResultClock::NotStarted)
    );
    // Section 13.3: an attempt whose status is not final has status 4, the
    // tick it had reached and 16 zero bytes.
    let file = match_file(&client.session);
    assert_eq!(file.rounds[0].attempts.len(), 1);
    assert_eq!(
        file.rounds[0].attempts[0].status,
        AttemptStatus::NotFinished
    );
    assert_eq!(file.rounds[0].attempts[0].final_tick, 1);
    assert_eq!(file.rounds[0].attempts[0].digest, StateDigest([0; 16]));

    // Verified: the one Sniper of slot 1 lives, worth 100 (section 12.2).
    settle_round(&mut client.session, AttemptStatus::Verified);
    let output = client.step(0);
    assert_eq!(
        kinds(&output.game_events),
        vec![EventKind::RoundResult {
            board: 0,
            outcome: RoundOutcome::Win,
            winner_team: Some(TeamId(1)),
            lp: vec![
                LpChange {
                    player: Slot(0),
                    before: 3_000,
                    after: 2_900,
                },
                LpChange {
                    player: Slot(1),
                    before: 3_000,
                    after: 3_000,
                },
            ],
            status: AttemptStatus::Verified,
            points: None,
        }]
    );
    assert_eq!(client.lp(), [2_900, 3_000]);
    assert_eq!(
        client.result(),
        (
            Confirmation::Verified,
            ResultClock::Running {
                left_ms: FLOW_CONSTANTS.result_screen_ms
            }
        )
    );

    // The 10 s: the screen is done, the file is written, and the joiner
    // waits for the host (it never writes a `Phase` itself).
    client.step(RESULT_MS - 1);
    assert_eq!(client.result().1, ResultClock::Running { left_ms: 1 });
    client.advance_only(1);
    assert!(client.said().is_empty(), "a joiner sends no Phase");
    let output = client.step(0);
    assert_eq!(output.match_files.len(), 1);
    assert_eq!(
        output.match_files[0].rounds[0].attempts[0].status,
        AttemptStatus::Verified
    );
    assert_ne!(
        output.match_files[0].rounds[0].attempts[0].digest,
        StateDigest([0; 16])
    );
    assert!(output.game_events.is_empty());
    assert_eq!(
        client.result(),
        (Confirmation::Verified, ResultClock::WaitingForHost)
    );
    assert_eq!(client.step(60_000), Output::default());

    // The host's `Phase` (2, 0, build).
    client.hear_phase(2, 0, PhaseKind::Build);
    assert_eq!(client.phase(), PhaseName::Build);
    client.in_match(|view| {
        assert_eq!(view.state.round, 2);
        // R8.20: 200 kept (R17.13: the match started with 100) + 200 x 2.
        assert_eq!(view.state.players[1].gold, 600);
    });
}

/// R7.22: "a Phase that arrives while the Result screen is still counting
/// ends the screen at once"; and the screen is done "earlier when the local
/// player and every other player who is not gone have sent Continue".
#[test]
fn r7_22_the_result_screen_ends_early_on_the_hosts_phase_or_when_all_continue() {
    // The host's `Phase` during the countdown.
    let mut client = Client::in_build_1();
    client.play_an_empty_round_to_its_result();
    settle_round(&mut client.session, AttemptStatus::Verified);
    client.step(1_000);
    client.hear_phase(2, 0, PhaseKind::Build);
    assert_eq!(client.phase(), PhaseName::Build);
    let output = client.step(0);
    assert_eq!(output.match_files.len(), 1, "after every Result screen");
    assert_eq!(names(&output.game_events), ["phase_started"]);

    // Both players continue.
    let mut client = Client::in_build_1();
    client.play_an_empty_round_to_its_result();
    settle_round(&mut client.session, AttemptStatus::Verified);
    client.step(0);
    client.ok(Command::Continue);
    assert_eq!(
        client.said(),
        vec![Message::Continue(Continue {
            from: 1,
            round: 1,
            attempt: 0
        })]
    );
    assert!(
        matches!(client.result().1, ResultClock::Running { .. }),
        "the host has not continued"
    );
    client.hear(Message::Continue(Continue {
        from: 0,
        round: 1,
        attempt: 0,
    }));
    assert_eq!(client.result().1, ResultClock::WaitingForHost);
    // A draw with no units: nobody lost LP (R8.16).
    assert_eq!(client.lp(), [3_000, 3_000]);
}

/// R7.22: a `Continue` "for this round and attempt" that arrives while the
/// local battle still runs is kept: the other client's battle ended first.
#[test]
fn r7_22_a_continue_that_arrives_during_the_local_battle_is_kept() {
    let mut client = Client::in_build_1();
    client.exchange(1, &empty_plan());
    assert_eq!(client.phase(), PhaseName::Battle);
    // One for another attempt is of no use.
    client.hear(Message::Continue(Continue {
        from: 0,
        round: 1,
        attempt: 1,
    }));
    client.hear(Message::Continue(Continue {
        from: 0,
        round: 1,
        attempt: 0,
    }));
    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::Verified);
    assert!(matches!(client.result().1, ResultClock::Running { .. }));
    client.ok(Command::Continue);
    assert_eq!(client.result().1, ResultClock::WaitingForHost);
}

/// R7.12: a round that is not verified does not count: "no LP changes and
/// its statistics are discarded"; after the Result screen the host sends
/// `Phase` (n, 1, replay) and the battle runs again as attempt 1 with the
/// same plans and nonces, "and the seed differs because attempt is part of
/// it" (section 7.4). "If attempt 1 is also not verified ... the match ends
/// with Match ended: results could not be verified and no winner."
#[test]
fn r7_12_a_round_that_is_not_verified_is_replayed_once_and_then_ends_the_match() {
    let mut client = Client::in_build_1();
    client.ok(buy_sniper());
    client.exchange(1, &empty_plan());
    client.step(0);
    client.step(34);
    let state_before = client.in_match(|view| view.state.clone());

    settle_round(&mut client.session, AttemptStatus::NotVerified);
    let output = client.step(0);
    assert_eq!(
        kinds(&output.game_events),
        vec![EventKind::RoundResult {
            board: 0,
            outcome: RoundOutcome::Win,
            winner_team: Some(TeamId(1)),
            lp: vec![
                LpChange {
                    player: Slot(0),
                    before: 3_000,
                    after: 3_000,
                },
                LpChange {
                    player: Slot(1),
                    before: 3_000,
                    after: 3_000,
                },
            ],
            status: AttemptStatus::NotVerified,
            points: None,
        }]
    );
    assert_eq!(client.result().0, Confirmation::NotVerified);
    assert_eq!(
        client.in_match(|view| view.state.clone()),
        state_before,
        "no LP change, no statistics"
    );

    let output = client.step(RESULT_MS);
    assert_eq!(client.result().1, ResultClock::WaitingForHost);
    assert_eq!(output.match_files.len(), 1);
    assert_eq!(
        output.match_files[0].rounds[0].attempts[0].status,
        AttemptStatus::NotVerified
    );
    // Only the replay follows from this state (R7.7): the next build phase
    // is no use.
    client.hear_phase(2, 0, PhaseKind::Build);
    assert_eq!(client.phase(), PhaseName::Result);

    // The replay: nothing is exchanged again.
    client.hear_phase(1, 1, PhaseKind::Replay);
    assert_eq!(client.phase(), PhaseName::Battle);
    let output = client.step(0);
    assert_eq!(
        names(&output.game_events),
        ["phase_started", "battle_started", "digest_sent"]
    );
    let seed = output
        .game_events
        .iter()
        .find_map(|event| match event.kind {
            EventKind::BattleStarted { seed, .. } => {
                assert_eq!(event.context.round, Some(1));
                assert_eq!(event.context.attempt, Some(1));
                Some(seed)
            }
            _ => None,
        })
        .expect("a battle_started event");
    assert_eq!(seed, round_seed(&ID, 1, 1, &[HOST_NONCE, nonce_at(0)]));
    assert_ne!(seed, round_seed(&ID, 1, 0, &[HOST_NONCE, nonce_at(0)]));
    client.in_match(|view| match &view.phase {
        PhaseView::Battle(battle) => assert_eq!((battle.round, battle.attempt), (1, 1)),
        other => panic!("not in the replay: {other:?}"),
    });

    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(0);
    let output = client.step(RESULT_MS);
    assert_eq!(
        kinds(&output.game_events),
        vec![
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::NotVerified,
                winner_team: None,
                reason: MatchEndReason::NotVerified,
                rounds: 1,
                placings: duel_placings(None),
            },
        ]
    );
    let (end, rematch_available) = client.game_over();
    assert_eq!(
        end,
        MatchEnd {
            outcome: MatchOutcome::NotVerified,
            winner_team: None,
            reason: FileEndReason::None,
            out_slot: None,
            out_reason: OutReason::None,
            round: 1,
        }
    );
    // R7.16: "Rematch is available after every kind of ending, a match
    // that could not be verified included".
    assert!(rematch_available);
    assert_eq!(client.lp(), [3_000, 3_000]);

    let file = output.match_files.last().expect("a file at Game over");
    let statuses: Vec<(u8, AttemptStatus)> = file.rounds[0]
        .attempts
        .iter()
        .map(|attempt| (attempt.attempt, attempt.status))
        .collect();
    assert_eq!(
        statuses,
        [
            (0, AttemptStatus::NotVerified),
            (1, AttemptStatus::NotVerified)
        ]
    );
    // "With outcome 0 or 3, winner_team is 255 and reason is 0."
    assert_eq!(
        outcome(file),
        (
            MatchOutcome::NotVerified,
            NOBODY,
            FileEndReason::None,
            NOBODY,
            OutReason::None
        )
    );
    let bytes = encode_match_file(file);
    assert_eq!(decode_match_file(&bytes).as_ref(), Ok(file));
}

/// R7.13: "If another player is gone before their last digest arrived, the
/// round is not confirmed: ... no LP changes are applied ... and that player
/// forfeits when the Result screen ends, which ends a duel with the
/// remaining player as winner."
#[test]
fn r7_13_a_round_that_is_not_confirmed_ends_with_the_absent_players_forfeit() {
    let mut client = Client::in_build_1();
    client.ok(buy_sniper());
    client.exchange(1, &empty_plan());
    client.step(0);
    // The host's connection closes during the battle: the battle finishes.
    player_gone(&mut client.session, Slot(0), OutReason::ConnectionLost);
    assert_eq!(client.phase(), PhaseName::Battle);
    assert!(client.in_match(|view| view.players[0].gone));
    assert!(!client.in_match(|view| view.players[1].gone));
    let output = client.step(34);
    assert_eq!(
        names(&output.game_events),
        ["digest_sent", "battle_ended", "phase_started"]
    );
    settle_round(&mut client.session, AttemptStatus::NotConfirmed);
    let output = client.step(0);
    assert_eq!(names(&output.game_events), ["round_result"]);
    assert_eq!(
        client.result(),
        (
            Confirmation::NotConfirmed,
            ResultClock::Running {
                left_ms: FLOW_CONSTANTS.result_screen_ms
            }
        )
    );
    assert_eq!(client.lp(), [3_000, 3_000]);

    let output = client.step(RESULT_MS);
    assert_eq!(
        kinds(&output.game_events),
        vec![
            EventKind::Forfeit {
                player: Slot(0),
                reason: OutReason::ConnectionLost,
            },
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(1)),
                reason: MatchEndReason::Forfeit,
                rounds: 1,
                placings: duel_placings(Some(1)),
            },
        ]
    );
    assert_eq!(output.match_files.len(), 1);
    let file = &output.match_files[0];
    assert_eq!(
        file.rounds[0].attempts[0].status,
        AttemptStatus::NotConfirmed
    );
    assert_eq!(
        outcome(file),
        (
            MatchOutcome::Won,
            1,
            FileEndReason::Forfeit,
            0,
            OutReason::ConnectionLost
        )
    );
    assert_eq!(client.lp(), [3_000, 3_000], "the round never counted");
    // R7.16: no rematch "once a player is gone".
    let (_, rematch_available) = client.game_over();
    assert!(!rematch_available);
    assert_eq!(
        client.session.command(Command::SetRematch(true)),
        Err(Refusal::NotNow)
    );
}

// ---------------------------------------------------------------------------
// Sections 4.1 and 7.6: a player who is gone, and a surrender from the host.
// ---------------------------------------------------------------------------

/// Section 4.1: "A player forfeits when they are gone ... during Ban, Build
/// or Reveal": at once, with the reason shown and logged.
#[test]
fn section_4_1_a_player_gone_in_build_or_reveal_forfeits_at_once() {
    // In Build.
    let mut client = Client::in_build_1();
    player_gone(&mut client.session, Slot(0), OutReason::Overdue);
    let output = client.step(0);
    assert_eq!(
        kinds(&output.game_events),
        vec![
            EventKind::Forfeit {
                player: Slot(0),
                reason: OutReason::Overdue,
            },
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(1)),
                reason: MatchEndReason::Forfeit,
                rounds: 0,
                placings: duel_placings(Some(1)),
            },
        ]
    );
    assert_eq!(
        outcome(&output.match_files[0]),
        (
            MatchOutcome::Won,
            1,
            FileEndReason::Forfeit,
            0,
            OutReason::Overdue
        )
    );
    let (end, rematch_available) = client.game_over();
    assert_eq!(end.out_slot, Some(Slot(0)));
    assert_eq!(end.out_reason, OutReason::Overdue);
    assert!(!rematch_available);

    // In Reveal: every commitment is in, the host's plan never comes.
    let mut client = Client::in_build_1();
    client.ok(Command::LockIn);
    client.hear_commit(1, &empty_plan());
    assert_eq!(client.phase(), PhaseName::Reveal);
    client.step(0);
    player_gone(&mut client.session, Slot(0), OutReason::Left);
    let output = client.step(0);
    assert_eq!(
        names(&output.game_events),
        ["forfeit", "phase_started", "match_ended"]
    );
    // Section 13.3: "a round that ended earlier has none" (no entry).
    assert!(output.match_files[0].rounds.is_empty());
    assert_eq!(
        outcome(&output.match_files[0]),
        (
            MatchOutcome::Won,
            1,
            FileEndReason::Forfeit,
            0,
            OutReason::Left
        )
    );
}

/// R7.21: "A surrender takes effect on a client when the message arrives
/// from the host: that player is out and, in a duel, the match is over with
/// the other player as winner."
#[test]
fn r7_21_a_surrender_takes_effect_when_it_arrives_from_the_host() {
    let mut client = Client::in_build_1();
    client.hear(Message::Surrender(Surrender { from: 0 }));
    let output = client.step(0);
    assert_eq!(
        kinds(&output.game_events),
        vec![
            EventKind::Surrender { player: Slot(0) },
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(1)),
                reason: MatchEndReason::Surrender,
                rounds: 0,
                placings: duel_placings(Some(1)),
            },
        ]
    );
    let (end, rematch_available) = client.game_over();
    assert_eq!(end.winner_team, Some(TeamId(1)));
    assert_eq!(end.out_slot, Some(Slot(0)));
    assert!(rematch_available);

    // "Unless the match is already over or that player is already out:
    // those it ignores": a later surrender changes nothing (R8.30).
    client.hear(Message::Surrender(Surrender { from: 1 }));
    player_gone(&mut client.session, Slot(1), OutReason::ConnectionLost);
    assert_eq!(client.step(0), Output::default());
    assert_eq!(client.game_over().0, end);
    assert!(!client.in_match(|view| view.state.players[1].out));

    // R7.16 on a joiner: the rematch requests, and the host's `Lobby`
    // brings everyone back.
    let mut client = Client::in_build_1();
    client.hear(Message::Surrender(Surrender { from: 0 }));
    client.step(0);
    client.ok(Command::SetRematch(true));
    assert_eq!(
        client.said(),
        vec![Message::Rematch(Rematch {
            from: 1,
            wanted: true
        })]
    );
    assert_eq!(client.phase(), PhaseName::GameOver, "the host decides");
    client.hear(Message::Rematch(Rematch {
        from: 0,
        wanted: true,
    }));
    assert!(client.in_match(|view| view.players[0].wants_rematch));
    assert!(client.in_match(|view| view.players[1].wants_rematch));
    let output = client.step(0);
    assert_eq!(names(&output.game_events), ["rematch", "rematch"]);
    let mut again = lobby_of_two();
    for seat in &mut again.seats {
        seat.ready = false;
    }
    client.hear(Message::Lobby(Lobby {
        from: 0,
        lobby: again.clone(),
    }));
    let Place::Lobby(view) = client.session.view().place else {
        panic!("not back in the lobby");
    };
    assert_eq!(view.lobby, &again);
    assert_eq!(view.local_slot, Slot(1));
}

// ---------------------------------------------------------------------------
// Section 8.11: winning the match on life points.
// ---------------------------------------------------------------------------

/// R8.30: "After each round that counts, a player whose LP is 0 or less is
/// out. If exactly one team still has a player who is not out, that team
/// wins the match." And: "Once a match is decided it stays decided."
///
/// The joiner buys Snipers (cost 100, one unit worth 100) and the host
/// nothing, so every battle is over after one tick with the joiner's team
/// alone, and the host loses 100 LP per Sniper on the field (R8.16). With
/// 200 x n gold per round and at most 3 packs per round (R8.20, R8.22) the
/// joiner fields 2, 5, 8, 11 and 14 Snipers: the host's LP are 2,800,
/// 2,300, 1,500, 400 and -1,000.
#[test]
fn r8_30_a_player_at_0_lp_or_less_is_out_and_the_other_team_wins() {
    let mut client = Client::in_build_1();
    let host_lp_after = [2_800, 2_300, 1_500, 400, -1_000];
    let bought_in_round = [2, 3, 3, 3, 3];
    let mut snipers = 0;
    for (index, (&expected_lp, &to_buy)) in host_lp_after.iter().zip(&bought_in_round).enumerate() {
        let round = index as u32 + 1;
        assert_eq!(client.phase(), PhaseName::Build);
        for _ in 0..to_buy {
            // Each drops at the free spot nearest the centre of the joiner's
            // deploy zone (R8.25), so none lies on another.
            client.ok(buy_sniper());
            snipers += 1;
        }
        client.exchange(round, &empty_plan());
        let output = client.step(34);
        assert_eq!(output.ticks_run, 1, "round {round}");
        assert_eq!(client.phase(), PhaseName::Result);
        settle_round(&mut client.session, AttemptStatus::Verified);
        assert_eq!(client.lp(), [expected_lp, 3_000], "round {round}");
        client.step(0);

        if round < 5 {
            assert!(!client.in_match(|view| view.state.players[0].out));
            client.step(RESULT_MS);
            assert_eq!(client.result().1, ResultClock::WaitingForHost);
            client.hear_phase(round + 1, 0, PhaseKind::Build);
        }
    }
    assert_eq!(snipers, 14);

    // Round 5 decided the match; the Result screen is shown first.
    assert_eq!(client.phase(), PhaseName::Result);
    assert!(client.in_match(|view| view.state.players[0].out));
    assert!(!client.in_match(|view| view.state.players[1].out));
    // Section 7.6, a player gone in Result: "if the round already settled
    // the match ..., nothing changes".
    player_gone(&mut client.session, Slot(0), OutReason::ConnectionLost);
    // Section 10.10: leaving no longer costs the match.
    assert!(!client.in_match(|view| view.escape.leaving_forfeits));
    // A `Phase` for a sixth round is no use: the match is decided (R7.7).
    client.hear_phase(6, 0, PhaseKind::Build);
    assert_eq!(client.phase(), PhaseName::Result);

    let output = client.step(RESULT_MS);
    assert_eq!(
        kinds(&output.game_events),
        vec![
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver
            },
            EventKind::MatchEnded {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(1)),
                reason: MatchEndReason::Lp,
                rounds: 5,
                placings: duel_placings(Some(1)),
            },
        ],
        "decided on life points: no forfeit"
    );
    let (end, _) = client.game_over();
    let decided = MatchEnd {
        outcome: MatchOutcome::Won,
        winner_team: Some(TeamId(1)),
        reason: FileEndReason::LifePoints,
        out_slot: None,
        out_reason: OutReason::None,
        round: 5,
    };
    assert_eq!(end, decided);
    assert_eq!(output.match_files.len(), 1);
    let file = &output.match_files[0];
    assert_eq!(file.rounds.len(), 5);
    assert_eq!(
        outcome(file),
        (
            MatchOutcome::Won,
            1,
            FileEndReason::LifePoints,
            NOBODY,
            OutReason::None
        )
    );
    let bytes = encode_match_file(file);
    assert_eq!(decode_match_file(&bytes).as_ref(), Ok(file));

    // It stays decided: a surrender of the winner and a closed connection
    // change nothing.
    client.hear(Message::Surrender(Surrender { from: 1 }));
    player_gone(&mut client.session, Slot(1), OutReason::ConnectionLost);
    assert_eq!(client.step(60_000), Output::default());
    assert_eq!(client.game_over().0, decided);
    assert!(!client.in_match(|view| view.state.players[1].out));
    assert_eq!(client.lp(), [-1_000, 3_000]);
}

// ---------------------------------------------------------------------------
// R7.18: the speed in use between two people.
// ---------------------------------------------------------------------------

/// R7.18: "Every client paces its battle at the lowest speed chosen by the
/// players ... who are still in the match and not gone ... A change applies
/// on each client when the message arrives."
#[test]
fn r7_18_the_speed_in_use_is_the_lowest_chosen_by_the_players_not_gone() {
    // Both players field a Sniper, in opposite corners: the battle lasts.
    let host_plan = encode_round_plan(&RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: Vec2 {
                x: Fx::from_int(100),
                y: Fx::from_int(100),
            },
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(0), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    let mut client = Client::in_build_1();
    client.ok(buy_sniper());
    client.exchange(1, &host_plan);
    client.step(0);
    let in_use = |client: &Client| {
        client.in_match(|view| match &view.phase {
            PhaseView::Battle(battle) => battle.speed_in_use,
            other => panic!("the battle ended early: {other:?}"),
        })
    };
    assert_eq!(in_use(&client), BattleSpeed::X1);

    // The joiner alone asks for 4x: still 1x.
    client.ok(Command::SetSpeed(BattleSpeed::X4));
    assert_eq!(in_use(&client), BattleSpeed::X1);
    assert_eq!(client.step(100).ticks_run, 3);

    // The host asks for 2x: the lowest is 2x.
    client.hear(Message::Speed(Speed {
        from: 0,
        speed: BattleSpeed::X2,
    }));
    assert_eq!(in_use(&client), BattleSpeed::X2);
    let output = client.step(100);
    assert_eq!(output.ticks_run, 6);
    assert_eq!(
        kinds(&output.game_events)
            .into_iter()
            .filter(|kind| kind.name() == "speed_changed")
            .collect::<Vec<_>>(),
        vec![EventKind::SpeedChanged {
            player: Slot(0),
            speed: BattleSpeed::X2,
            in_use: BattleSpeed::X2,
        }]
    );
    // Section 13.2: "events inside a battle also have `tick`".
    assert!(
        output
            .game_events
            .iter()
            .filter(|event| event.kind.name() == "speed_changed")
            .all(|event| event.context.tick.is_some()),
        "a speed change during a battle carries the tick"
    );

    // Both at 4x.
    client.hear(Message::Speed(Speed {
        from: 0,
        speed: BattleSpeed::X4,
    }));
    assert_eq!(in_use(&client), BattleSpeed::X4);
    // The host back to 1x: "any player can bring it back to 1x at once".
    client.hear(Message::Speed(Speed {
        from: 0,
        speed: BattleSpeed::X1,
    }));
    assert_eq!(in_use(&client), BattleSpeed::X1);
    // A player who is gone no longer counts.
    player_gone(&mut client.session, Slot(0), OutReason::ConnectionLost);
    assert_eq!(in_use(&client), BattleSpeed::X4);
}

// ---------------------------------------------------------------------------
// R5.5: a message the flow has no use for.
// ---------------------------------------------------------------------------

/// "A message the flow has no use for is ignored": at the main menu, in the
/// wrong state, from a slot that does not exist. Nothing panics and nothing
/// changes.
#[test]
fn a_message_the_flow_has_no_use_for_is_ignored() {
    let stray = [
        Message::Phase(Phase {
            from: 0,
            round: 3,
            attempt: 0,
            phase: PhaseKind::Build,
        }),
        Message::Commit(Commit {
            from: 7,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            commitment: plan_commitment(&ID, 1, 0, PhaseKind::Build, 7, &HOST_NONCE, &[]),
        }),
        Message::Reveal(Reveal {
            from: 0,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce: HOST_NONCE,
            plan: vec![0xFF; 40],
        }),
        Message::Continue(Continue {
            from: 0,
            round: 9,
            attempt: 1,
        }),
        Message::Surrender(Surrender { from: 7 }),
        Message::Speed(Speed {
            from: 7,
            speed: BattleSpeed::X4,
        }),
        Message::Rematch(Rematch {
            from: 0,
            wanted: true,
        }),
        Message::Digest(Digest {
            from: 0,
            round: 1,
            attempt: 0,
            board: 0,
            tick: 0,
            last: false,
            digest: StateDigest([1; 16]),
        }),
    ];

    // At the main menu.
    let mut client = Client::new();
    for message in &stray {
        client.hear(message.clone());
    }
    assert_eq!(client.session.view().place, Place::Menu);
    assert_eq!(client.step(0), Output::default());

    // In Build 1, before anything was committed.
    let mut client = Client::in_build_1();
    let before = format!("{:?}", client.session.view());
    for message in &stray {
        client.hear(message.clone());
    }
    assert_eq!(format!("{:?}", client.session.view()), before);
    assert_eq!(client.step(0), Output::default());
    assert_eq!(client.phase(), PhaseName::Build);
}

/// A joiner on the Result screen of a replay that was not verified either:
/// the round "not verified on attempt 1" of section 7.6.
fn not_verified_twice() -> Client {
    let mut client = Client::in_build_1();
    client.play_an_empty_round_to_its_result();
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(RESULT_MS);
    client.hear_phase(1, 1, PhaseKind::Replay);
    client.step(0);
    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(0);
    // Section 13.7: the match so far is "not verified if the last attempt
    // of some round was not verified".
    client.in_match(|view| {
        let round = view.last_round.expect("a round has finished");
        assert_eq!((round.round, round.attempt), (1, 1));
        assert_eq!(round.status, AttemptStatus::NotVerified);
        let whole = view.match_check.expect("a round has finished");
        assert_eq!(whole.status, AttemptStatus::NotVerified);
        assert_eq!(whole.digest, round.digest);
    });
    client
}

/// What a match that could not be verified records (R7.12): "no winner".
const NOT_VERIFIED: (MatchOutcome, u8, FileEndReason, u8, OutReason) = (
    MatchOutcome::NotVerified,
    NOBODY,
    FileEndReason::None,
    NOBODY,
    OutReason::None,
);

/// Section 7.6: "In Result: if the round already settled the match (it is
/// verified and decided it, or it is not verified on attempt 1), nothing
/// changes". Leaving such a screen forfeits nothing: the match ends with no
/// winner (R7.12), as it does on the client that stays.
#[test]
fn section_7_6_leaving_a_round_not_verified_twice_forfeits_nothing() {
    let mut client = not_verified_twice();
    client.ok(Command::Leave);
    let output = client.step(0);
    assert!(
        !names(&output.game_events).contains(&"forfeit"),
        "nobody forfeits"
    );
    let file = output.match_files.last().expect("a file at the end");
    assert_eq!(outcome(file), NOT_VERIFIED);
}

/// Section 7.6, the same words: a player who is gone on such a screen, the
/// local player included, does not forfeit; the match ends with no winner.
#[test]
fn section_7_6_a_player_gone_after_a_round_not_verified_twice_does_not_forfeit() {
    for slot in [Slot(0), Slot(1)] {
        let mut client = not_verified_twice();
        player_gone(&mut client.session, slot, OutReason::ConnectionLost);
        let output = client.step(RESULT_MS);
        assert!(
            !names(&output.game_events).contains(&"forfeit"),
            "nobody forfeits ({slot:?} gone)"
        );
        let file = output.match_files.last().expect("a file at the end");
        assert_eq!(outcome(file), NOT_VERIFIED, "{slot:?} gone");
    }
}

// ---------------------------------------------------------------------------
// Section 7.3: the lobby of a host.
// ---------------------------------------------------------------------------

/// A host whose lobby is open, under the name "Player 1".
fn hosting() -> Client {
    let mut client = Client::new();
    open_online_lobby(&mut client.session, "Player 1");
    client
}

/// The lobby the view shows, with the local slot, the mode and Start.
fn lobby_shown(client: &Client) -> (LobbyState, Slot, PlayMode, Result<(), StartBlocked>) {
    match client.session.view().place {
        Place::Lobby(view) => (view.lobby.clone(), view.local_slot, view.mode, view.start),
        other => panic!("not in a lobby: {other:?}"),
    }
}

/// Section 7.3, Hosting: "the client starts a session, opens the lobby with
/// the host in seat 0". The duel layout has two seats, so the other is
/// empty, and Start waits for it (section 10.3). Opening it says nothing on
/// the wire: nobody is connected yet.
#[test]
fn section_7_3_hosting_opens_the_lobby_with_the_host_in_seat_0() {
    let client = hosting();
    let (lobby, local_slot, mode, start) = lobby_shown(&client);
    assert_eq!(mode, PlayMode::Online);
    assert_eq!(local_slot, Slot(0));
    assert_eq!(
        lobby,
        LobbyState {
            layout: LayoutId::Duel as u8,
            settings: PLAIN,
            seats: vec![person_seat(0, "Player 1", 1, false), empty_seat(1)],
        }
    );
    assert_eq!(lobby.seats.len(), layout(LayoutId::Duel).seats.len());
    assert_eq!(start, Err(StartBlocked::SeatsNotFilled));
    assert!(client.said().is_empty());
}

/// The lobby opens from the main menu only: in a lobby or a match the call
/// changes nothing.
#[test]
fn section_7_3_hosting_does_not_replace_a_lobby_or_a_match() {
    let mut client = Client::joined();
    let before = lobby_shown(&client);
    open_online_lobby(&mut client.session, "Player 1");
    assert_eq!(lobby_shown(&client), before);

    let mut client = Client::in_build_1();
    let before = client.in_match(|view| view.state.clone());
    open_online_lobby(&mut client.session, "Player 1");
    assert_eq!(client.phase(), PhaseName::Build);
    assert_eq!(client.in_match(|view| view.state.clone()), before);
    assert!(client.said().is_empty());

    // A host's own lobby, with a joiner seated, is not opened afresh.
    let mut client = hosting();
    assert_eq!(
        seat_joiner(&mut client.session, "Player 2", false),
        Some(Slot(1))
    );
    client.step(0);
    let before = lobby_shown(&client);
    open_online_lobby(&mut client.session, "NAME");
    assert_eq!(lobby_shown(&client), before);
    assert!(client.said().is_empty());
}

/// Section 10.2: "A player who empties the field is shown to others as
/// "Player" and their seat number (R7.6)": the host too.
#[test]
fn section_10_2_a_host_without_a_name_is_player_1() {
    let mut client = Client::new();
    open_online_lobby(&mut client.session, " \n ");
    assert_eq!(lobby_shown(&client).0.seats[0].name, "Player 1");
}

/// Section 7.12: "8 simulated clients ... join a lobby on the test layout
/// `test-8`": a lobby hosted on that layout has its eight seats, and seven
/// joiners get slots 1 to 7 and the entries 2 to 8 in order (section 12.6:
/// "On joining, a player gets the lowest-numbered free entry"). An eighth
/// finds no seat.
#[test]
fn section_7_12_a_lobby_on_test_8_seats_seven_joiners() {
    let mut client = Client::new();
    open_online_lobby_on(&mut client.session, "Player 1", LayoutId::Test8);
    let (lobby, ..) = lobby_shown(&client);
    assert_eq!(lobby.layout, LayoutId::Test8 as u8);
    assert_eq!(lobby.seats.len(), layout(LayoutId::Test8).seats.len());
    assert_eq!(lobby.seats.len(), 8);
    assert!(
        lobby.seats[1..]
            .iter()
            .all(|seat| seat.kind == SeatKind::Empty)
    );

    for slot in 1..8u8 {
        assert_eq!(
            seat_joiner(&mut client.session, "", false),
            Some(Slot(slot))
        );
        let (lobby, ..) = lobby_shown(&client);
        let seat = &lobby.seats[usize::from(slot)];
        assert_eq!(seat.slot, slot);
        assert_eq!(seat.colour, slot + 1);
        assert_eq!(seat.name, format!("Player {}", slot + 1));
    }
    assert_eq!(seat_joiner(&mut client.session, "", false), None);
}

/// R7.6: "`Welcome` with the lowest empty slot and the lowest free colour
/// entry, then `Lobby` to every other client." "The name is trimmed and
/// stripped of control characters". The flow answers the slot and says the
/// `Lobby`; `Refuse` 2 "if no seat is empty" is the `None`.
#[test]
fn r7_6_a_joiner_gets_the_lowest_empty_slot_and_the_lowest_free_colour() {
    let mut client = hosting();
    assert_eq!(
        seat_joiner(&mut client.session, "  NA\u{7}ME \n", false),
        Some(Slot(1))
    );
    let (lobby, ..) = lobby_shown(&client);
    assert_eq!(
        lobby.seats[1],
        Seat {
            slot: 1,
            kind: SeatKind::Person,
            level: protocol::message::AiLevel::Random,
            name: "NAME".to_string(),
            // The host holds entry 1.
            colour: 2,
            ready: false,
            shares: false,
        }
    );
    assert_eq!(
        client.said(),
        vec![Message::Lobby(Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    );

    // No seat is empty now.
    client.step(0);
    assert_eq!(seat_joiner(&mut client.session, "Player 3", false), None);
    assert_eq!(lobby_shown(&client).0, lobby);
    assert!(client.said().is_empty());
}

/// R7.6: the lowest free entry is 1 when the host moved off it, and "an
/// empty name becomes "Player" and the slot number plus 1".
#[test]
fn r7_6_the_lowest_free_colour_and_the_name_of_a_nameless_joiner() {
    let mut client = hosting();
    client.ok(Command::SetColour(2));
    assert_eq!(
        seat_joiner(&mut client.session, " \t ", false),
        Some(Slot(1))
    );
    let (lobby, ..) = lobby_shown(&client);
    assert_eq!(lobby.seats[0].colour, 2);
    assert_eq!(lobby.seats[1].colour, 1);
    assert_eq!(lobby.seats[1].name, "Player 2");
}

/// Only a host's lobby seats anyone: not the main menu, a lobby against the
/// AI, a joiner's lobby or a match.
#[test]
fn r7_6_only_a_hosts_lobby_seats_a_joiner() {
    let mut at_menu = Client::new();
    assert_eq!(seat_joiner(&mut at_menu.session, "Player 2", false), None);
    assert_eq!(at_menu.session.view().place, Place::Menu);

    let mut against_ai = Client::new();
    against_ai.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    assert_eq!(
        seat_joiner(&mut against_ai.session, "Player 2", false),
        None
    );

    // A joiner's copy of a lobby that has an empty seat: the seat is the
    // host's to give.
    let mut theirs = lobby_of_two();
    theirs.layout = LayoutId::Test8 as u8;
    theirs.seats.extend((2..8).map(empty_seat));
    let mut joiner = Client::new();
    joiner.hear(Message::Welcome(Welcome {
        from: 0,
        your_slot: 1,
        lobby: theirs,
    }));
    let before = lobby_shown(&joiner);
    assert_eq!(before.1, Slot(1));
    assert_eq!(seat_joiner(&mut joiner.session, "NAME", false), None);
    assert_eq!(lobby_shown(&joiner), before);
    assert!(joiner.said().is_empty());

    let mut in_match = Client::in_build_1();
    assert_eq!(seat_joiner(&mut in_match.session, "Player 2", false), None);
}

/// Section 7.3: "The host's client owns the lobby: it applies `SetColour`
/// (only an entry no other seat holds) and `SetReady`, and sends `Lobby`
/// after every change".
#[test]
fn section_7_3_the_host_applies_a_joiners_colour_and_ready() {
    let mut client = hosting();
    assert_eq!(
        seat_joiner(&mut client.session, "Player 2", false),
        Some(Slot(1))
    );
    client.step(0);

    // Entry 1 is the host's: nothing changes and nothing is said.
    client.hear(Message::SetColour(SetColour { from: 1, colour: 1 }));
    assert_eq!(lobby_shown(&client).0.seats[1].colour, 2);
    assert!(client.said().is_empty());

    client.hear(Message::SetColour(SetColour { from: 1, colour: 5 }));
    let (lobby, ..) = lobby_shown(&client);
    assert_eq!(lobby.seats[1].colour, 5);
    assert_eq!(
        client.said(),
        vec![Message::Lobby(Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    );
    client.step(0);

    client.hear(Message::SetReady(SetReady {
        from: 1,
        ready: true,
    }));
    let (lobby, ..) = lobby_shown(&client);
    assert!(lobby.seats[1].ready);
    assert_eq!(
        client.said(),
        vec![Message::Lobby(Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    );
}

/// Section 7.3: "Start is possible when every seat of the layout is filled
/// and ready, the host's own included. `Start` carries a fresh `match_id`
/// ... and is followed at once by the first `Phase`".
#[test]
fn section_7_3_a_host_starts_when_every_seat_is_filled_and_ready() {
    let mut client = hosting();
    assert_eq!(
        client.session.command(Command::StartMatch),
        Err(Refusal::Start(StartBlocked::SeatsNotFilled))
    );
    assert_eq!(
        seat_joiner(&mut client.session, "Player 2", false),
        Some(Slot(1))
    );
    assert_eq!(lobby_shown(&client).3, Err(StartBlocked::NotAllReady));
    client.hear(Message::SetReady(SetReady {
        from: 1,
        ready: true,
    }));
    assert_eq!(
        client.session.command(Command::StartMatch),
        Err(Refusal::Start(StartBlocked::NotAllReady))
    );
    client.ok(Command::SetReady(true));
    let (lobby, _, _, start) = lobby_shown(&client);
    assert_eq!(start, Ok(()));
    client.step(0);

    client.ok(Command::StartMatch);
    // The match ID is the first 16 bytes the session draws (R5.3).
    let match_id = MatchId(std::array::from_fn(|i| i as u8));
    assert_eq!(
        client.said(),
        vec![
            Message::Start(Start {
                from: 0,
                match_id,
                lobby,
            }),
            Message::Phase(Phase {
                from: 0,
                round: 1,
                attempt: 0,
                phase: PhaseKind::Build,
            }),
        ]
    );
    client.in_match(|view| {
        assert_eq!(view.mode, PlayMode::Online);
        assert_eq!(view.local_slot, Slot(0));
        assert_eq!(view.match_id, match_id);
        assert_eq!(view.players[0].name, "Player 1");
        assert_eq!(view.players[1].name, "Player 2");
    });
    assert_eq!(client.phase(), PhaseName::Build);
}

/// Section 7.3, Leaving: "the host empties the seat and sends `Lobby`"; the
/// seat can then be taken again, with its colour free again.
#[test]
fn section_7_3_the_host_empties_the_seat_of_a_player_who_is_gone() {
    let mut client = hosting();
    assert_eq!(
        seat_joiner(&mut client.session, "Player 2", false),
        Some(Slot(1))
    );
    client.step(0);

    player_gone(&mut client.session, Slot(1), OutReason::Left);
    let (lobby, ..) = lobby_shown(&client);
    assert_eq!(lobby.seats[1], empty_seat(1));
    assert_eq!(
        client.said(),
        vec![Message::Lobby(Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    );
    client.step(0);

    assert_eq!(
        seat_joiner(&mut client.session, "NAME", false),
        Some(Slot(1))
    );
    let (lobby, ..) = lobby_shown(&client);
    assert_eq!(lobby.seats[1].name, "NAME");
    assert_eq!(lobby.seats[1].colour, 2);
}

// ---------------------------------------------------------------------------
// R8.30: both players out in the same round. Section 13.7: a replay under
// fault injection.
// ---------------------------------------------------------------------------

/// R8.16: when the time runs out "the round is a draw, and every player
/// loses 1 LP for each living enemy unit". R8.30: "a player whose LP is 0
/// or less is out", and with no team left the match is a draw.
///
/// No match played by the rules gets two players to 1 LP in a few rounds,
/// so this test sets the life points, and the tick just before the time
/// limit, by hand: one Sniper each, still alive when the time runs out.
#[test]
fn r8_30_both_players_at_0_lp_in_the_same_round_make_the_match_a_draw() {
    let mut client = Client::in_build_1();
    client.ok(buy_sniper());
    let host_corner = layout(LayoutId::Duel).seats[0].deploy_zone.min;
    let host_plan = encode_round_plan(&RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: Vec2 {
                x: host_corner.x + Fx::from_int(100),
                y: host_corner.y + Fx::from_int(100),
            },
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(0), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    client.exchange(1, &host_plan);
    client.step(0);
    assert_eq!(client.phase(), PhaseName::Battle);

    let time_limit = sim::data::rule_constants().longest_battle_ticks;
    {
        let Stage::Match(game) = &mut client.session.flow.stage else {
            panic!("not in a match");
        };
        for player in &mut game.state.players {
            player.lp = 1;
        }
        let MatchPhase::Fight(fight) = &mut game.phase else {
            panic!("not in a battle");
        };
        let battle = &mut fight.boards[0].battle;
        assert!(battle.units.iter().all(|unit| unit.alive));
        battle.tick = time_limit - 1;
    }
    let output = client.step(34);
    assert_eq!(output.ticks_run, 1);
    assert_eq!(client.phase(), PhaseName::Result);

    settle_round(&mut client.session, AttemptStatus::Verified);
    let output = client.step(0);
    assert_eq!(
        kinds(&output.game_events),
        vec![EventKind::RoundResult {
            board: 0,
            outcome: RoundOutcome::Timeout,
            winner_team: None,
            lp: vec![
                LpChange {
                    player: Slot(0),
                    before: 1,
                    after: 0,
                },
                LpChange {
                    player: Slot(1),
                    before: 1,
                    after: 0,
                },
            ],
            status: AttemptStatus::Verified,
            points: None,
        }]
    );
    assert_eq!(client.lp(), [0, 0]);

    let output = client.step(RESULT_MS);
    let (end, _) = client.game_over();
    assert_eq!(
        end,
        MatchEnd {
            outcome: MatchOutcome::Draw,
            winner_team: None,
            reason: FileEndReason::BothOut,
            out_slot: None,
            out_reason: OutReason::None,
            round: 1,
        }
    );
    assert_eq!(
        kinds(&output.game_events).last(),
        Some(&EventKind::MatchEnded {
            outcome: MatchOutcome::Draw,
            winner_team: None,
            reason: MatchEndReason::BothOut,
            rounds: 1,
            placings: duel_placings(None),
        })
    );
    let file = output.match_files.last().expect("a file at Game over");
    assert_eq!(
        outcome(file),
        (
            MatchOutcome::Draw,
            NOBODY,
            FileEndReason::BothOut,
            NOBODY,
            OutReason::None
        )
    );
}

/// The tick-0 digest of the battle that starts in `output`.
fn tick_0_digest(output: &Output) -> StateDigest {
    output
        .game_events
        .iter()
        .find_map(|event| match event.kind {
            EventKind::BattleStarted { digest, .. } => Some(digest),
            _ => None,
        })
        .expect("a battle_started event")
}

/// A joiner started with `--debug-corrupt` `corrupt_tick`, through round 1
/// with one Sniper of its own, a round not verified, and into the replay:
/// the tick-0 digests of attempt 0 and of attempt 1.
fn replay_digests(corrupt_tick: Option<u32>) -> (StateDigest, StateDigest) {
    let mut client = Client::in_build_1();
    client.session.config.corrupt_tick = corrupt_tick;
    client.ok(buy_sniper());
    client.exchange(1, &empty_plan());
    let first = tick_0_digest(&client.step(0));
    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(RESULT_MS);
    client.hear_phase(1, 1, PhaseKind::Replay);
    let second = tick_0_digest(&client.step(0));
    (first, second)
}

/// Section 13.7: "adds 1 raw unit to the HP of the lowest-ID living unit in
/// every battle on this client, replays ... included". With TICK 0 the one unit's HP is 1
/// raw unit higher when the replay's tick-0 digest is taken, as it was in
/// the first attempt, so both digests differ from a clean client's.
#[test]
fn section_13_7_a_replay_goes_through_the_fault_hook_too() {
    let (clean_first, clean_replay) = replay_digests(None);
    let (faulty_first, faulty_replay) = replay_digests(Some(0));
    assert_ne!(faulty_first, clean_first);
    assert_ne!(faulty_replay, clean_replay);
    // A tick the short battle never reaches changes nothing.
    assert_eq!(replay_digests(Some(2_000)), (clean_first, clean_replay));
}

/// Section 13.7, the debug overlay's match line: "verified while every
/// finished round was; otherwise not verified if the last attempt of some
/// round was not verified". While a round that was not verified is being
/// replayed, its last finished attempt is the one that was not verified;
/// once the replay is verified, the match is.
#[test]
fn section_13_7_the_match_status_follows_the_last_attempt_of_each_round() {
    let mut client = Client::in_build_1();
    client.in_match(|view| assert_eq!((view.last_round, view.match_check), (None, None)));
    client.play_an_empty_round_to_its_result();
    client.in_match(|view| {
        assert_eq!(view.last_round, None, "the status is not final yet");
        assert_eq!(view.match_check, None);
    });
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(RESULT_MS);
    client.hear_phase(1, 1, PhaseKind::Replay);
    client.step(0);
    assert_eq!(client.phase(), PhaseName::Battle);
    client.in_match(|view| {
        let round = view.last_round.expect("attempt 0 has finished");
        assert_eq!((round.round, round.attempt), (1, 0));
        assert_eq!(round.status, AttemptStatus::NotVerified);
        let whole = view.match_check.expect("attempt 0 has finished");
        assert_eq!(whole.status, AttemptStatus::NotVerified);
        assert_eq!(whole.digest, round.digest);
    });

    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::Verified);
    client.in_match(|view| {
        let round = view.last_round.expect("attempt 1 has finished");
        assert_eq!((round.round, round.attempt), (1, 1));
        assert_eq!(round.status, AttemptStatus::Verified);
        let whole = view.match_check.expect("attempt 1 has finished");
        assert_eq!(whole.status, AttemptStatus::Verified);
        assert_eq!(whole.digest, round.digest);
    });
}

// ---------------------------------------------------------------------------
// Section 10.7, "Damage this round" (UI10), and section 10.8, the match
// statistics (UI11).
// ---------------------------------------------------------------------------

/// The host's plan of round 1 in these tests: one pack of Strikers.
fn one_pack_of_strikers() -> Vec<u8> {
    encode_round_plan(&RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Striker as u8,
            centre: in_duel_zone(0, 200, 200),
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(0), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    })
}

/// A joiner on the Result screen of round 1, status still awaited: its two
/// packs of one Sniper each against the host's pack of Strikers.
fn after_a_fought_round() -> Client {
    let mut client = Client::in_build_1();
    client.ok(buy(UnitKind::Sniper));
    client.ok(buy(UnitKind::Sniper));
    client.exchange(1, &one_pack_of_strikers());
    for _ in 0..2_000 {
        if client.phase() == PhaseName::Result {
            break;
        }
        client.step(250);
    }
    assert_eq!(client.phase(), PhaseName::Result);
    client
}

/// What the Result view shows of the round's damage, and the damage each
/// pack's units dealt, summed here from the final state the view shows.
fn damage_shown(client: &Client) -> (Option<Vec<DamageRow>>, impl Fn(Slot, u32) -> PackDamage) {
    client.in_match(|view| match &view.phase {
        PhaseView::Result(result) => {
            let units = result.battle.units.clone();
            let of_pack = move |slot: Slot, counter: u32| {
                let pack = sim::PackId(UnitId::from_parts(slot, counter).0);
                let of_pack = || units.iter().filter(|unit| unit.pack_id == pack);
                PackDamage {
                    pack,
                    damage_dealt: of_pack().map(|unit| unit.damage_dealt).sum(),
                    damage_soaked: of_pack().map(|unit| unit.damage_soaked).sum(),
                    kills: of_pack().map(|unit| unit.kills).sum(),
                }
            };
            (result.damage.map(<[DamageRow]>::to_vec), of_pack)
        }
        other => panic!("not on the Result screen: {other:?}"),
    })
}

/// The rows of round 1 of [`after_a_fought_round`], worked out from the
/// final state: one row per kind each player fielded, a segment per pack in
/// purchase order, the higher total first and on a tie the lower slot.
fn rows_expected(client: &Client) -> Vec<DamageRow> {
    let (_, of_pack) = damage_shown(client);
    let strikers = DamageRow {
        owner: Slot(0),
        kind: UnitKind::Striker,
        packs: vec![of_pack(Slot(0), 1)],
    };
    let snipers = DamageRow {
        owner: Slot(1),
        kind: UnitKind::Sniper,
        packs: vec![of_pack(Slot(1), 1), of_pack(Slot(1), 2)],
    };
    if snipers.total() > strikers.total() {
        vec![snipers, strikers]
    } else {
        vec![strikers, snipers]
    }
}

/// Section 10.7: "One row for each unit kind each player fielded in the
/// battle, ranked by the damage that kind dealt in the round, highest first
/// ... A bar is divided into one segment per pack of that kind, in purchase
/// order". The view: "While the status is being checked these are the rows
/// this client computed from its own final state."
#[test]
fn ui10_the_damage_rows_come_from_the_clients_own_final_state() {
    let mut client = after_a_fought_round();
    assert_eq!(client.result().0, Confirmation::Checking);
    let expected = rows_expected(&client);
    assert!(
        expected.iter().any(|row| row.total() > 0),
        "somebody was hit"
    );
    // A unit that fell still counts towards its pack.
    client.in_match(|view| match &view.phase {
        PhaseView::Result(result) => assert!(
            result
                .battle
                .units
                .iter()
                .any(|unit| !unit.alive && unit.damage_dealt > 0),
            "a unit that dealt damage fell"
        ),
        other => panic!("not on the Result screen: {other:?}"),
    });
    assert_eq!(damage_shown(&client).0, Some(expected.clone()));

    // A verified round keeps them.
    settle_round(&mut client.session, AttemptStatus::Verified);
    assert_eq!(damage_shown(&client).0, Some(expected));
}

/// Section 10.7: the chart "is not shown when the round is not verified or
/// not confirmed, because those statistics are discarded."
#[test]
fn ui10_a_round_that_does_not_count_has_no_damage_rows() {
    for status in [AttemptStatus::NotVerified, AttemptStatus::NotConfirmed] {
        let mut client = after_a_fought_round();
        settle_round(&mut client.session, status);
        assert_eq!(damage_shown(&client).0, None, "{status:?}");
    }
}

/// The match statistics of the Game over view.
fn statistics_shown(client: &Client) -> Vec<RoundStatistics> {
    client.in_match(|view| match &view.phase {
        PhaseView::GameOver(over) => over.statistics.to_vec(),
        other => panic!("not on Game over: {other:?}"),
    })
}

/// The host surrenders, which ends a duel (R7.21).
fn host_surrenders(client: &mut Client) {
    client.hear(Message::Surrender(Surrender { from: 0 }));
    client.step(0);
    assert_eq!(client.phase(), PhaseName::GameOver);
}

/// Section 10.8: the statistics have "one entry per round that reached a
/// battle", with each player's army value (R8.26) "at the start of each
/// round's battle" and the damage rows of a counted round.
#[test]
fn ui11_a_counted_round_has_its_army_values_and_its_damage() {
    let mut client = after_a_fought_round();
    let rows = rows_expected(&client);
    settle_round(&mut client.session, AttemptStatus::Verified);
    host_surrenders(&mut client);
    assert_eq!(
        statistics_shown(&client),
        vec![RoundStatistics {
            round: 1,
            players: vec![
                PlayerRoundStatistics {
                    slot: Slot(0),
                    army_value: sim::data::pack(UnitKind::Striker).cost,
                    unit_gold: sim::data::pack(UnitKind::Striker).cost,
                    tech_gold: 0,
                    level_gold: 0,
                    card_gold: 0,
                    gold_from_cards: 0,
                },
                PlayerRoundStatistics {
                    slot: Slot(1),
                    army_value: 2 * sim::data::pack(UnitKind::Sniper).cost,
                    unit_gold: 2 * sim::data::pack(UnitKind::Sniper).cost,
                    tech_gold: 0,
                    level_gold: 0,
                    card_gold: 0,
                    gold_from_cards: 0,
                },
            ],
            damage: Some(rows),
        }]
    );
}

/// Section 10.8: "A round that did not count has no statistics and shows as
/// a gap", and "a round that was replayed has one entry, for its last
/// attempt". Spending on techs: the gold the player has spent on techs up
/// to and including that round; a kind's second tech costs more than its
/// first (R8.22).
#[test]
fn ui11_gaps_replays_and_the_gold_spent_on_techs() {
    let sniper = sim::data::pack(UnitKind::Sniper).cost;
    let techs = sim::data::techs_for(UnitKind::Sniper);
    // Neither takes a card, so each round from 2 on is a skip, which gives
    // 50 gold.
    let points = |army_value: u32, tech_gold: u32, skips: u32| {
        vec![
            PlayerRoundStatistics {
                slot: Slot(0),
                army_value: 0,
                unit_gold: 0,
                tech_gold: 0,
                level_gold: 0,
                card_gold: 0,
                gold_from_cards: skips * sim::data::SKIP_GOLD,
            },
            PlayerRoundStatistics {
                slot: Slot(1),
                army_value,
                unit_gold: army_value,
                tech_gold,
                level_gold: 0,
                card_gold: 0,
                gold_from_cards: skips * sim::data::SKIP_GOLD,
            },
        ]
    };
    // The one Sniper of the local player meets nobody: its row reads 0.
    let no_damage = |packs: &[u32]| {
        Some(vec![DamageRow {
            owner: Slot(1),
            kind: UnitKind::Sniper,
            packs: packs
                .iter()
                .map(|counter| PackDamage {
                    pack: sim::PackId(UnitId::from_parts(Slot(1), *counter).0),
                    damage_dealt: 0,
                    damage_soaked: 0,
                    kills: 0,
                })
                .collect(),
        }])
    };

    // Round 1: not verified, replayed, verified.
    let mut client = Client::in_build_1();
    client.ok(buy(UnitKind::Sniper));
    client.play_an_empty_round_to_its_result();
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(RESULT_MS);
    client.hear_phase(1, 1, PhaseKind::Replay);
    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::Verified);
    client.step(RESULT_MS);

    // Round 2: the first tech for Snipers; verified.
    client.hear_phase(2, 0, PhaseKind::Build);
    client.ok(Command::Draft(DraftEdit::BuyTech {
        kind: UnitKind::Sniper,
        tech: techs[0],
    }));
    client.exchange(2, &empty_plan());
    client.step(34);
    settle_round(&mut client.session, AttemptStatus::Verified);
    client.step(RESULT_MS);

    // Round 3: a second Sniper and a second tech; not confirmed.
    client.hear_phase(3, 0, PhaseKind::Build);
    client.ok(buy(UnitKind::Sniper));
    client.ok(Command::Draft(DraftEdit::BuyTech {
        kind: UnitKind::Sniper,
        tech: techs[1],
    }));
    client.exchange(3, &empty_plan());
    client.step(34);
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::NotConfirmed);
    host_surrenders(&mut client);

    let first = sim::rules::tech_cost(0);
    let second = sim::rules::tech_cost(1);
    assert!(second > first);
    assert_eq!(
        statistics_shown(&client),
        vec![
            RoundStatistics {
                round: 1,
                players: points(sniper, 0, 0),
                damage: no_damage(&[1]),
            },
            RoundStatistics {
                round: 2,
                players: points(sniper, first, 1),
                damage: no_damage(&[1]),
            },
            RoundStatistics {
                round: 3,
                players: points(2 * sniper, first + second, 2),
                damage: None,
            },
        ]
    );
}

/// Section 10.8: a match that ends before any battle has no statistics.
#[test]
fn ui11_a_match_without_a_battle_has_no_statistics() {
    let mut client = Client::in_build_1();
    host_surrenders(&mut client);
    assert!(statistics_shown(&client).is_empty());
}

/// Section 7.5: only a verified round counts. A match that ends while the
/// round's status is still awaited leaves that round a gap (section 10.8).
#[test]
fn ui11_a_round_still_being_checked_when_the_match_ends_is_a_gap() {
    let mut client = after_a_fought_round();
    assert_eq!(client.result().0, Confirmation::Checking);
    host_surrenders(&mut client);
    let statistics = statistics_shown(&client);
    assert_eq!(statistics.len(), 1);
    assert_eq!(statistics[0].round, 1);
    assert_eq!(statistics[0].damage, None);
}

/// R7.12: a round not verified on the replay too ends the match, and "its
/// statistics are discarded": one entry for the round, a gap.
#[test]
fn ui11_a_round_not_verified_twice_is_a_gap() {
    let mut client = after_a_fought_round();
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(RESULT_MS);
    client.hear_phase(1, 1, PhaseKind::Replay);
    for _ in 0..2_000 {
        client.step(250);
        if client.phase() == PhaseName::Result {
            break;
        }
    }
    assert_eq!(client.phase(), PhaseName::Result);
    settle_round(&mut client.session, AttemptStatus::NotVerified);
    client.step(RESULT_MS);
    assert_eq!(client.phase(), PhaseName::GameOver);
    let statistics = statistics_shown(&client);
    assert_eq!(statistics.len(), 1);
    assert_eq!(statistics[0].round, 1);
    assert_eq!(statistics[0].damage, None);
}
