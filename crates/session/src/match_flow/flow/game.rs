//! The match of one client: what it holds from `Start` to Game over, the
//! phases of section 4.1, and what every phase shares: commands, messages,
//! the passing of time and the events' context (SPECS.md sections 4.1, 5.4
//! and 13.2).

use protocol::event::{EventKind, EventSeat, PhaseName, Placing};
use protocol::hash::walls_in_use;
use protocol::match_file::{AttemptStatus, FileSeat, OutReason};
use protocol::message::{self as wire, AiLevel, BattleSpeed, LobbyState, PhaseKind, SeatKind};
use protocol::{EventContext, GameEvent, MatchId, Message};
use sim::rules::situation::Situation;
use sim::rules::{begin_round, new_match_with};
use sim::{LayoutId, MatchState, Slot, TeamId, UnitKind};

use super::Ctx;
use super::exchange::Exchange;
use super::fight::Fight;
use super::placings::{OutHow, PlacingRule, Standing, WentOut, placings};
use super::points::scores_points;
use super::robin::Robin;
use super::round_boards::{deal_round_offer, deal_situation_offer};
use super::round_robin::PairingHistory;
use crate::command::{Command, Refusal, SurrenderBlocked};
use crate::constants::FLOW_CONSTANTS;
use crate::draft::DraftPlan;
use crate::match_flow::record::{MatchRecord, out_numbers};
use crate::output::PresentationEvent;
use crate::view::{
    MatchEnd, PlanningPicture, PlayMode, RevealedBan, RoundCheck, RoundStatistics, RoundSummary,
    TickDigest,
};

/// A match on one client, from `Start` to the moment the player leaves it
/// or everyone is back in the lobby.
#[derive(Debug)]
pub(super) struct Match {
    /// Online, or against the AI.
    pub(super) mode: PlayMode,
    /// The local player's slot (section 5.4). In a match between two AI
    /// seats it is slot 0, where no person sits.
    pub(super) local_slot: Slot,
    /// The lobby the match started from: a rematch returns to it (R7.16).
    pub(super) lobby: LobbyState,
    /// The match ID of `Start`.
    pub(super) match_id: MatchId,
    /// The match state (R8.17).
    pub(super) state: MatchState,
    /// The players, in slot order.
    pub(super) players: Vec<Player>,
    /// The state of section 4.1 the match is in.
    pub(super) phase: MatchPhase,
    /// Whether the timers and the battle stand still (section 4.1; only
    /// against the AI).
    pub(super) paused: bool,
    /// The match file as it grows (section 13.3).
    pub(super) record: MatchRecord,
    /// The rounds that reached a battle, for the Game over screen.
    pub(super) summaries: Vec<RoundSummary>,
    /// R8.30: how the match was decided, from the first match-ending event
    /// on. A round that decides the match on life points sets it while its
    /// Result screen is still up; nothing changes it afterwards.
    pub(super) decided: Option<MatchEnd>,
    /// The match statistics (UI11): one entry per round that reached a
    /// battle, kept "for as long as the match lasts" (section 10.8).
    pub(super) statistics: Vec<RoundStatistics>,
    /// Section 13.7: the last round whose status became final, for the
    /// debug overlay.
    pub(super) last_check: Option<RoundCheck>,
    /// The latest digest of the current battle (section 13.7).
    pub(super) last_digest: Option<TickDigest>,
    /// R20.4: the round seed the next round's offer reads: that of the
    /// last attempt begun of the round fought last
    /// ([`seed_for_next_offer`]); 0 before the first battle, when no round
    /// reads it.
    pub(super) seed_for_offer: u64,
    /// Section 13.3: the players who were out when the present round's
    /// build phase started, whom its offer was worked out without (R20.4);
    /// the match file records them with the round.
    pub(super) out_at_build: Vec<u8>,
    /// What a round robin keeps besides (section 16.3): the round's pairs,
    /// and what the next round is paired by. Empty in every other mode.
    pub(super) robin: Robin,
    /// R16.11: every player's place, in place order, once the match is on
    /// Game over; empty before. Game over's table shows them (section
    /// 16.7).
    pub(super) placings: Vec<Placing>,
}

/// One player of a match.
#[derive(Debug)]
pub(super) struct Player {
    /// The player's slot.
    pub(super) slot: Slot,
    /// The player's team.
    pub(super) team: TeamId,
    /// A person or the AI.
    pub(super) kind: SeatKind,
    /// The display name of the lobby's seat.
    pub(super) name: String,
    /// The team entry of the lobby's seat.
    pub(super) colour: u8,
    /// For an AI seat, the level that makes its plans (R19.1, section
    /// 8.12): the lobby seat's.
    pub(super) level: AiLevel,
    /// The chosen battle speed (R7.18).
    pub(super) speed: BattleSpeed,
    /// Whether the player asked for a rematch (R7.16). The AI always agrees
    /// (section 8.12).
    pub(super) wants_rematch: bool,
    /// R22.12: whether the player shares their matches, as their game last
    /// said: the lobby seat's at `Start`, then each `SetShare`. Never an
    /// AI's.
    pub(super) shares: bool,
    /// Why the player is gone, once they are (section 7.6).
    pub(super) gone: Option<OutReason>,
    /// When and how the player went out (R8.30), once they are out: what
    /// the placings (R16.11) and Game over's table (section 16.7) go by.
    pub(super) went_out: Option<WentOut>,
    /// The player's points in a free-for-all (R16.3); 0 in every other
    /// match.
    pub(super) points: u32,
}

/// The states of section 4.1 after the lobby. Reveal is a stage of the ban
/// and build phases' plan exchange; Battle and Result are one value, because
/// the Result screen keeps the battle's final state.
#[derive(Debug)]
pub(super) enum MatchPhase {
    /// Ban.
    Ban(BanPhase),
    /// Build n and Reveal n.
    Build(BuildPhase),
    /// Battle n and Result n.
    Fight(Box<Fight>),
    /// Game over.
    GameOver(MatchEnd),
}

/// The ban phase (R8.29).
#[derive(Debug)]
pub(super) struct BanPhase {
    /// The exchange of the pick lists.
    pub(super) exchange: Exchange,
    /// The local player's picks, in the order picked.
    pub(super) picks: Vec<UnitKind>,
    /// The revealed bans, once they are applied, and what is left of their
    /// 2 s.
    pub(super) shown: Option<ShownBans>,
}

/// The revealed bans while they are shown (R7.9).
#[derive(Debug)]
pub(super) struct ShownBans {
    /// Every player's bans, in slot order.
    pub(super) bans: Vec<RevealedBan>,
    /// What is left of the 2 s, in milliseconds.
    pub(super) left_ms: u32,
}

/// A build phase.
#[derive(Debug)]
pub(super) struct BuildPhase {
    /// The exchange of the round plans.
    pub(super) exchange: Exchange,
    /// The local player's draft plan (R8.25).
    pub(super) draft: DraftPlan,
    /// The board as the local player is planning it, for the match state,
    /// the round's pairs and the draft as they stand: worked out again by
    /// [`Match::picture_planning`] after each change of one of them, and
    /// never between.
    /// Boxed, so that the phases stay close in size.
    pub(super) planning: Box<PlanningPicture>,
}

/// What a command of a match leaves the session in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum MatchStep {
    /// The session stays in the match.
    Stay,
    /// The player left: the session goes to the main menu.
    Leave,
}

/// Whether the client in `local_slot` paces a lobby or a match: it is the
/// host, or plays against the AI (section 7.3, R7.7).
pub(super) fn paces(mode: PlayMode, local_slot: Slot) -> bool {
    mode == PlayMode::AgainstAi || local_slot == Slot(0)
}

/// The first `Phase` after `Start`: (0, 0, ban) with draft/ban on, otherwise
/// (1, 0, build) (section 7.3); from a situation, its round's build phase
/// (section 13.11).
pub(super) fn first_phase(
    lobby: &LobbyState,
    situation: Option<&Situation>,
) -> (u32, u8, PhaseKind) {
    if let Some(situation) = situation {
        (situation.round, 0, PhaseKind::Build)
    } else if lobby.settings.draft_ban {
        (0, 0, PhaseKind::Ban)
    } else {
        (1, 0, PhaseKind::Build)
    }
}

/// The state a match of `lobby` with the ID `match_id` starts in (R8.20), or
/// the one `situation` gives (section 13.11). `None` when the lobby's layout
/// is not one of the game's, or the situation does not fit the match.
pub(super) fn starting_state(
    lobby: &LobbyState,
    match_id: &MatchId,
    situation: Option<&Situation>,
) -> Option<MatchState> {
    let layout = LayoutId::from_number(lobby.layout)?;
    let walls = walls_in_use(layout, lobby.settings.walls, match_id);
    let rules = lobby.settings.rules();
    match situation {
        Some(situation) => situation.start(layout, walls, rules).ok(),
        None => Some(new_match_with(layout, walls, rules)),
    }
}

/// R8.30: takes note of every player of `players` who is out in `state` and
/// was not before, as having gone out now, in the round the match is in, by
/// `how`: what the placings (R16.11) and Game over's table go by.
pub(super) fn note_who_went_out(state: &MatchState, players: &mut [Player], how: OutHow) {
    let round = state.round;
    for player in players {
        let out = state.player(player.slot).is_some_and(|held| held.out);
        if out && player.went_out.is_none() {
            player.went_out = Some(WentOut { round, how });
        }
    }
}

/// The players of a match as it starts (section 7.3), in slot order: one
/// per player of `state`, each with what the lobby's seat of that slot
/// holds.
fn players_at_start(state: &MatchState, lobby: &LobbyState) -> Vec<Player> {
    state
        .players
        .iter()
        .map(|player| {
            let seat = lobby.seats.iter().find(|seat| seat.slot == player.slot.0);
            let kind = seat.map_or(SeatKind::Empty, |seat| seat.kind);
            let own_level = seat.map_or(AiLevel::Random, |seat| seat.level);
            Player {
                slot: player.slot,
                team: player.team,
                kind,
                name: seat.map(|seat| seat.name.clone()).unwrap_or_default(),
                colour: seat.map_or(0, |seat| seat.colour),
                // Section 13.3: "0 for a person".
                level: if kind == SeatKind::Ai {
                    own_level
                } else {
                    AiLevel::Random
                },
                // Section 7.3: "Every player's battle speed is 1 at
                // Start."
                speed: BattleSpeed::X1,
                wants_rematch: kind == SeatKind::Ai,
                shares: kind == SeatKind::Person && seat.is_some_and(|seat| seat.shares),
                gone: None,
                went_out: None,
                points: 0,
            }
        })
        .collect()
}

/// Section 13.11: the points of `situation` and who went out in which round
/// before it. How they went out is not said: the rounds were not played, so
/// each is said to have gone out the way of the mode, on life points, or by
/// surrendering where nobody has any (R16.3).
fn take_standings(players: &mut [Player], situation: &Situation, layout: LayoutId) {
    let how = if scores_points(layout) {
        OutHow::Surrender
    } else {
        OutHow::LifePoints
    };
    for (player, given) in players.iter_mut().zip(&situation.players) {
        player.points = given.points;
        player.went_out = given.out.map(|round| WentOut { round, how });
    }
}

/// Section 13.3: the seats of the match file, one per player of the match,
/// in slot order.
fn file_seats(players: &[Player]) -> Vec<FileSeat> {
    players
        .iter()
        .map(|player| FileSeat {
            slot: player.slot.0,
            team: player.team.0,
            kind: player.kind,
            colour: player.colour,
            builder: player.level,
            // Section 13.3, field 6: the name the match showed for the
            // seat (A133).
            name: player.name.clone(),
        })
        .collect()
}

/// A number of milliseconds as a timer counts it: more than a timer can hold
/// ends any timer.
pub(super) fn timer_ms(elapsed_ms: u64) -> u32 {
    u32::try_from(elapsed_ms).unwrap_or(u32::MAX)
}

impl Match {
    /// `Start` (section 7.3): the match of `lobby` with the ID `match_id`,
    /// in its first phase. An AI seat plays at its lobby seat's level
    /// (R19.2). With a `situation` the match starts from that instead, in
    /// its round's build phase, with no ban phase (section 13.11). `None`
    /// when [`starting_state`] has none.
    pub(super) fn begin(
        ctx: &mut Ctx<'_>,
        mode: PlayMode,
        local_slot: Slot,
        lobby: LobbyState,
        match_id: MatchId,
        situation: Option<&Situation>,
    ) -> Option<Match> {
        let state = starting_state(&lobby, &match_id, situation)?;
        let walls = state.wall_layout;
        let mut players = players_at_start(&state, &lobby);
        if let Some(situation) = situation {
            take_standings(&mut players, situation, state.layout);
        }
        let record = MatchRecord::start(
            &ctx.config.game_version,
            match_id,
            &lobby,
            walls,
            file_seats(&players),
            situation,
        );
        let started = EventKind::MatchStarted {
            layout: lobby.layout,
            walls: lobby.settings.walls,
            walls_in_use: walls.0,
            draft_ban: lobby.settings.draft_ban,
            settings: lobby.settings,
            seats: players
                .iter()
                .map(|player| EventSeat {
                    player: player.slot,
                    team: player.team,
                    kind: player.kind,
                })
                .collect(),
        };
        let draft_ban = lobby.settings.draft_ban;
        // R4.1: the ban phase has no timer when the build timer is No limit.
        let ban_timer_ms = lobby
            .settings
            .build_timer_ms()
            .map(|_| FLOW_CONSTANTS.ban_phase_ms);
        let mut game = Match {
            mode,
            local_slot,
            lobby,
            match_id,
            state,
            players,
            // Replaced at once, below, by the first phase.
            phase: MatchPhase::Ban(BanPhase {
                exchange: Exchange::new(PhaseKind::Ban, 0, ban_timer_ms),
                picks: Vec::new(),
                shown: None,
            }),
            paused: false,
            record,
            summaries: Vec::new(),
            decided: None,
            statistics: Vec::new(),
            last_check: None,
            last_digest: None,
            seed_for_offer: 0,
            out_at_build: Vec::new(),
            robin: Robin::default(),
            placings: Vec::new(),
        };
        // `match_started` is outside any round, whatever the first phase is.
        game.log_in_match(ctx, started);
        ctx.pending
            .presentation
            .push(PresentationEvent::MatchStarted);
        if let Some(situation) = situation {
            game.enter_situation(ctx, situation);
        } else if draft_ban {
            game.log(
                ctx,
                EventKind::PhaseStarted {
                    phase: PhaseName::Ban,
                },
            );
        } else {
            game.enter_build(ctx);
        }
        Some(game)
    }

    /// Whether this client paces the match, and so writes the `Phase`
    /// messages (R7.7).
    pub(super) fn paces(&self) -> bool {
        paces(self.mode, self.local_slot)
    }

    /// The player in `slot`.
    pub(super) fn player(&self, slot: Slot) -> Option<&Player> {
        self.players.iter().find(|player| player.slot == slot)
    }

    /// The player in `slot`, for changing.
    pub(super) fn player_mut(&mut self, slot: Slot) -> Option<&mut Player> {
        self.players.iter_mut().find(|player| player.slot == slot)
    }

    /// Whether a person sits in the local slot: not so in a match between
    /// two AI seats (section 13.5).
    pub(super) fn local_is_person(&self) -> bool {
        self.player(self.local_slot)
            .is_some_and(|player| player.kind == SeatKind::Person)
    }

    /// Whether the player in `slot` is out (R8.30), or is no player of the
    /// match at all.
    pub(super) fn is_out(&self, slot: Slot) -> bool {
        self.state.player(slot).is_none_or(|player| player.out)
    }

    /// R8.30: takes note of every player who is out and was not before, as
    /// having gone out now, in the round the match is in, by `how`. Called
    /// after each thing that puts players out: a round's life points, a
    /// surrender, a forfeit.
    pub(super) fn note_who_went_out(&mut self, how: OutHow) {
        note_who_went_out(&self.state, &mut self.players, how);
    }

    /// What the placings go by (R16.11): one standing per player, in slot
    /// order, with the points of a free-for-all (R16.3).
    pub(super) fn standings(&self) -> Vec<Standing> {
        self.players
            .iter()
            .map(|player| Standing {
                slot: player.slot,
                team: player.team,
                points: player.points,
                out_round: player.went_out.map(|went| went.round),
            })
            .collect()
    }

    /// R16.11: every player's place in a match that ended with
    /// `winner_team` as its winner, or with none.
    pub(super) fn placings(&self, winner_team: Option<TeamId>) -> Vec<Placing> {
        placings(
            PlacingRule::of(self.state.layout),
            winner_team,
            &self.standings(),
        )
    }

    /// Whether the match is on Game over.
    pub(super) fn is_over(&self) -> bool {
        matches!(self.phase, MatchPhase::GameOver(_))
    }

    /// R7.21: whether every other player still in the match is gone, which
    /// settles a duel: "the other player has left".
    pub(super) fn others_are_gone(&self) -> bool {
        let mut others = self
            .players
            .iter()
            .filter(|player| player.slot != self.local_slot && !self.is_out(player.slot))
            .peekable();
        others.peek().is_some() && others.all(|player| player.gone.is_some())
    }

    /// R7.18: the speed the battle is paced at: the lowest chosen by the
    /// people who are still in the match and not gone. The AI's speed does
    /// not count (section 4.3); with no person at all it is 1x.
    pub(super) fn speed_in_use(&self) -> BattleSpeed {
        self.players
            .iter()
            .filter(|player| {
                player.kind == SeatKind::Person
                    && player.gone.is_none()
                    && !self.is_out(player.slot)
            })
            .map(|player| player.speed)
            .min_by_key(|speed| speed.number())
            .unwrap_or(BattleSpeed::X1)
    }

    /// Section 13.2: the context of an event written now: the match; inside
    /// a round also the round and the attempt. The ban phase and Game over
    /// are inside no round.
    pub(super) fn context(&self) -> EventContext {
        let (round, attempt) = match &self.phase {
            MatchPhase::Build(build) => (Some(build.exchange.round), Some(0)),
            MatchPhase::Fight(fight) => (Some(fight.round), Some(fight.attempt)),
            MatchPhase::Ban(_) | MatchPhase::GameOver(_) => (None, None),
        };
        EventContext {
            match_id: Some(self.match_id),
            round,
            attempt,
            tick: None,
        }
    }

    /// Section 13.2: "events inside a battle also have `tick`". The context
    /// of an event that can happen while a battle runs (a speed change, a
    /// surrender, a forfeit): [`Match::context`], with the battle's tick
    /// while its battle is not over.
    pub(super) fn context_in_battle(&self) -> EventContext {
        let tick = match &self.phase {
            MatchPhase::Fight(fight) if fight.ended.is_none() => Some(fight.ticks()),
            _ => None,
        };
        EventContext {
            tick,
            ..self.context()
        }
    }

    /// Writes a game event with [`Match::context_in_battle`].
    pub(super) fn log_in_battle(&self, ctx: &mut Ctx<'_>, kind: EventKind) {
        ctx.pending.game_events.push(GameEvent {
            context: self.context_in_battle(),
            kind,
        });
    }

    /// Section 7.6: whether the Result screen shows a round that was not
    /// verified on attempt 1, which settles the match with no winner.
    pub(super) fn not_verified_again(&self) -> bool {
        matches!(
            &self.phase,
            MatchPhase::Fight(fight)
                if fight.attempt > 0
                    && fight
                        .ended
                        .as_ref()
                        .is_some_and(|ended| ended.status == Some(AttemptStatus::NotVerified))
        )
    }

    /// Writes a game event with the context of the present state.
    pub(super) fn log(&self, ctx: &mut Ctx<'_>, kind: EventKind) {
        ctx.pending.game_events.push(GameEvent {
            context: self.context(),
            kind,
        });
    }

    /// Writes a game event that is inside the match but inside no round.
    pub(super) fn log_in_match(&self, ctx: &mut Ctx<'_>, kind: EventKind) {
        ctx.pending.game_events.push(GameEvent {
            context: EventContext {
                match_id: Some(self.match_id),
                ..EventContext::default()
            },
            kind,
        });
    }

    /// Says a message of the local client (section 7.2) and handles it as
    /// every client handles it when it arrives: "on the sender: when it is
    /// sent".
    pub(super) fn say_and_hear(&mut self, ctx: &mut Ctx<'_>, message: Message) {
        ctx.outgoing.push(message.clone());
        self.hear(ctx, &message);
    }

    /// R7.7: the client that paces the match starts the phase `next` (a
    /// round, an attempt and a phase): it says the host's `Phase` and
    /// enters the phase as every client does when the message arrives.
    pub(super) fn say_phase(&mut self, ctx: &mut Ctx<'_>, next: (u32, u8, PhaseKind)) {
        let (round, attempt, phase) = next;
        self.say_and_hear(
            ctx,
            Message::Phase(wire::Phase {
                from: self.local_slot.0,
                round,
                attempt,
                phase,
            }),
        );
    }

    /// Starts the build phase of the next round (R8.20): the round's gold,
    /// a new draft plan and the build timer of the match's settings, or none
    /// with No limit (R4.1).
    pub(super) fn enter_build(&mut self, ctx: &mut Ctx<'_>) {
        begin_round(&mut self.state);
        // R20.4: "The offer is worked out once, when the build phase
        // starts".
        deal_round_offer(&mut self.state, &self.match_id, self.seed_for_offer);
        self.open_build(ctx);
    }

    /// Section 13.11: the match starts in the build phase of `situation`,
    /// whose state it has: the round's gold is granted already, and the
    /// offer is worked out only where the situation leaves it to R20.4.
    fn enter_situation(&mut self, ctx: &mut Ctx<'_>, situation: &Situation) {
        self.seed_for_offer = situation.seed_before;
        self.robin.history = PairingHistory::before(situation);
        deal_situation_offer(&mut self.state, &self.match_id, situation);
        self.open_build(ctx);
    }

    /// The build phase of the round the match state is in begins, its gold
    /// granted and its offer worked out.
    fn open_build(&mut self, ctx: &mut Ctx<'_>) {
        self.out_at_build = out_numbers(&self.state);
        self.phase = MatchPhase::Build(BuildPhase {
            exchange: Exchange::new(
                PhaseKind::Build,
                self.state.round,
                self.lobby.settings.build_timer_ms(),
            ),
            draft: DraftPlan::new(self.local_slot),
            planning: Box::default(),
        });
        // The digest shown is of "the current battle": there is none now.
        self.last_digest = None;
        self.log(
            ctx,
            EventKind::PhaseStarted {
                phase: PhaseName::Build,
            },
        );
        // R16.4: "at the start of each build phase n, every client works
        // out the round's pairs".
        self.pair_round(ctx);
        self.picture_planning();
    }

    /// Works out the planning picture of the build phase the match is in,
    /// if it is in one. Whatever changes the match state, the round's pairs
    /// or the draft during a build phase calls it; the view checks in a
    /// debug build that none forgot.
    pub(in crate::match_flow) fn picture_planning(&mut self) {
        let MatchPhase::Build(build) = &self.phase else {
            return;
        };
        let planning = self.planning_of(build.draft.plan());
        if let MatchPhase::Build(build) = &mut self.phase {
            *build.planning = planning;
        }
    }

    /// The planning picture for `plan` as the match stands.
    pub(super) fn planning_of(&self, plan: &sim::RoundPlan) -> PlanningPicture {
        PlanningPicture::of(&self.state, self.local_slot, &self.robin.pairs, plan)
    }

    /// Section 5.4, step 2: lets `elapsed_ms` of real time pass for the
    /// state the match is in: its timer runs down, or the battle runs the
    /// ticks that are due. Time counts for that one state only; what the
    /// state's end leads to starts with its own time untouched. Nothing
    /// passes while the match is paused (section 4.1).
    pub(super) fn pass_time(&mut self, ctx: &mut Ctx<'_>, elapsed_ms: u64) {
        if self.paused {
            return;
        }
        match &mut self.phase {
            MatchPhase::Ban(BanPhase {
                shown: Some(shown), ..
            }) => {
                shown.left_ms = shown.left_ms.saturating_sub(timer_ms(elapsed_ms));
            }
            MatchPhase::Ban(_) | MatchPhase::Build(_) => self.count_exchange_timer(ctx, elapsed_ms),
            MatchPhase::Fight(fight) => {
                if fight.ended.is_some() {
                    self.count_result_clock(elapsed_ms);
                } else {
                    self.run_battle(ctx, elapsed_ms);
                }
            }
            MatchPhase::GameOver(_) => {}
        }
    }

    /// Does everything that follows from the present state without more
    /// time or input: an AI seat's commitment, the reveal, the plans'
    /// validation, the start of the battle, the end of a Result screen and
    /// the host's next `Phase`.
    pub(super) fn progress(&mut self, ctx: &mut Ctx<'_>) {
        loop {
            let moved = match &self.phase {
                MatchPhase::Ban(_) | MatchPhase::Build(_) => self.exchange_step(ctx),
                MatchPhase::Fight(_) => self.result_step(ctx),
                MatchPhase::GameOver(_) => false,
            };
            if !moved {
                break;
            }
        }
    }

    /// Handles one message of a match as arrived from the player in its
    /// `from`: another client's, an AI seat's, or the local client's own
    /// when it is sent. A message of no use in the present state is ignored.
    pub(super) fn hear(&mut self, ctx: &mut Ctx<'_>, message: &Message) {
        match message {
            Message::Phase(phase) => self.hear_phase(ctx, phase),
            Message::Commit(commit) => self.hear_commit(ctx, commit),
            Message::Reveal(reveal) => self.hear_reveal(reveal),
            Message::Continue(said) => self.hear_continue(said),
            Message::Surrender(said) => self.surrender(ctx, Slot(said.from)),
            Message::Speed(said) => self.hear_speed(ctx, said),
            Message::Rematch(said) => self.hear_rematch(ctx, said),
            Message::SetShare(said) => self.hear_share(*said),
            _ => {}
        }
    }

    /// R22.12: a player's `SetShare`: "every client gives that player the
    /// value, at Game over too, so that the `Lobby` of a rematch has each
    /// seat's choice as it stands". A player who is gone keeps the choice
    /// their game last said, and an AI's seat never shares.
    fn hear_share(&mut self, said: wire::SetShare) {
        let Some(player) = self.player_mut(Slot(said.from)) else {
            return;
        };
        if player.kind != SeatKind::Person {
            return;
        }
        player.shares = said.shares;
        let seat = self
            .lobby
            .seats
            .iter_mut()
            .find(|seat| seat.slot == said.from && seat.kind == SeatKind::Person);
        if let Some(seat) = seat {
            seat.shares = said.shares;
        }
    }

    /// R22.12: the local player's choice on Share matches is now `shares`:
    /// the game says `SetShare`, which the host relays. A replay and the
    /// sandbox have nobody to tell and nothing to share.
    pub(super) fn local_shares(&mut self, ctx: &mut Ctx<'_>, shares: bool) {
        let told = matches!(self.mode, PlayMode::Online | PlayMode::AgainstAi);
        if !told || !self.local_is_person() {
            return;
        }
        let from = self.local_slot.0;
        self.say_and_hear(ctx, Message::SetShare(wire::SetShare { from, shares }));
    }

    /// Hands the match file as it stands to the update's output (section
    /// 13.3), and with it the seats whose names a shared copy of it keeps
    /// (R22.4): the people who share now. They are read here, as the file
    /// is written, so that a `SetShare` taken just before counts whatever
    /// the match does next.
    pub(super) fn write_file(&self, ctx: &mut Ctx<'_>) {
        let named = self
            .players
            .iter()
            .filter(|player| player.kind == SeatKind::Person && player.shares)
            .map(|player| player.slot.0)
            .collect();
        ctx.pending.match_files.push(self.record.file());
        ctx.pending.shared_names.push(named);
    }

    /// What the match holds of the local player's choice on Share matches,
    /// if the local player is a person.
    pub(super) fn local_shares_now(&self) -> Option<bool> {
        let local = self.local_slot;
        self.players
            .iter()
            .find(|player| player.slot == local && player.kind == SeatKind::Person)
            .map(|player| player.shares)
    }

    /// R7.18: a player's `Speed`: "a change applies on each client when the
    /// message arrives".
    fn hear_speed(&mut self, ctx: &mut Ctx<'_>, said: &wire::Speed) {
        if self.is_over() {
            return;
        }
        let Some(player) = self.player_mut(Slot(said.from)) else {
            return;
        };
        player.speed = said.speed;
        let changed = EventKind::SpeedChanged {
            player: Slot(said.from),
            speed: said.speed,
            in_use: self.speed_in_use(),
        };
        self.log_in_battle(ctx, changed);
    }

    /// R7.16: a player's `Rematch`, on Game over.
    fn hear_rematch(&mut self, ctx: &mut Ctx<'_>, said: &wire::Rematch) {
        if !self.is_over() {
            return;
        }
        let Some(player) = self.player_mut(Slot(said.from)) else {
            return;
        };
        player.wants_rematch = said.wanted;
        self.log(
            ctx,
            EventKind::Rematch {
                player: Slot(said.from),
                wanted: said.wanted,
            },
        );
    }

    /// R7.16: whether a rematch can still be asked for: "not once a player
    /// is gone".
    pub(super) fn rematch_available(&self) -> bool {
        self.players.iter().all(|player| player.gone.is_none())
    }

    /// R7.16: whether every player has asked for a rematch on Game over, so
    /// that the host returns everyone to the lobby. A match with no person
    /// in it has nobody to ask.
    pub(super) fn rematch_agreed(&self) -> bool {
        self.is_over()
            && self.local_is_person()
            && self.rematch_available()
            && self.players.iter().all(|player| player.wants_rematch)
    }

    /// R7.21 and section 10.10: why the local player cannot surrender now,
    /// if so, in a match that is not over.
    pub(super) fn surrender_blocked(&self) -> Option<SurrenderBlocked> {
        match &self.phase {
            MatchPhase::Fight(fight) if fight.ended.is_some() => {
                Some(SurrenderBlocked::RoundBeingConfirmed)
            }
            _ if self.others_are_gone() => Some(SurrenderBlocked::OtherPlayerLeft),
            _ => None,
        }
    }

    /// Whether the local player may still commit in a phase of `kind`: a
    /// person who is in the match, in that phase, before their commitment.
    pub(super) fn local_may_commit(&self, kind: PhaseKind) -> bool {
        self.exchange().is_some_and(|exchange| {
            exchange.kind == kind
                && !exchange.has_committed(self.local_slot)
                && self.local_is_person()
                && !self.is_out(self.local_slot)
        })
    }

    /// Carries out one command of the local player in a match, or refuses
    /// it (section 4.1, "What a player can do").
    pub(super) fn command(
        &mut self,
        ctx: &mut Ctx<'_>,
        command: Command,
    ) -> Result<MatchStep, Refusal> {
        let local = self.local_slot.0;
        match command {
            Command::ToggleBan(kind) => self.toggle_ban(kind)?,
            Command::ConfirmBans => {
                if !self.local_may_commit(PhaseKind::Ban) {
                    return Err(Refusal::NotNow);
                }
                self.lock_in(ctx);
            }
            Command::LockIn => {
                if !self.local_may_commit(PhaseKind::Build) {
                    return Err(Refusal::NotNow);
                }
                self.lock_in(ctx);
            }
            Command::SetSpeed(speed) => {
                // The speed control is the Battle screen's (R7.18): there is
                // none on any other screen, the Result screen included.
                let in_battle =
                    matches!(&self.phase, MatchPhase::Fight(fight) if fight.ended.is_none());
                if !in_battle || !self.local_is_person() {
                    return Err(Refusal::NotNow);
                }
                self.say_and_hear(ctx, Message::Speed(wire::Speed { from: local, speed }));
            }
            Command::Continue => {
                let Some((round, attempt)) = self.local_may_continue() else {
                    return Err(Refusal::NotNow);
                };
                self.say_and_hear(
                    ctx,
                    Message::Continue(wire::Continue {
                        from: local,
                        round,
                        attempt,
                    }),
                );
            }
            Command::SetRematch(wanted) => {
                if !self.is_over() || !self.local_is_person() || !self.rematch_available() {
                    return Err(Refusal::NotNow);
                }
                self.say_and_hear(
                    ctx,
                    Message::Rematch(wire::Rematch {
                        from: local,
                        wanted,
                    }),
                );
            }
            Command::SetPaused(paused) => {
                // "In an online match time keeps running"; and on Game over
                // nothing runs that could be paused.
                if self.mode != PlayMode::AgainstAi || self.is_over() {
                    return Err(Refusal::NotNow);
                }
                self.paused = paused;
            }
            Command::Surrender => {
                if self.is_over() || !self.local_is_person() || self.is_out(self.local_slot) {
                    return Err(Refusal::NotNow);
                }
                if let Some(blocked) = self.surrender_blocked() {
                    return Err(Refusal::Surrender(blocked));
                }
                let surrender = Message::Surrender(wire::Surrender { from: local });
                if self.paces() {
                    // R7.21: "on the host: when it sends it".
                    self.say_and_hear(ctx, surrender);
                } else {
                    // A joiner's takes effect when it comes back from the
                    // host.
                    ctx.outgoing.push(surrender);
                }
            }
            Command::Leave => {
                self.leave(ctx);
                return Ok(MatchStep::Leave);
            }
            Command::Host { .. }
            | Command::Join { .. }
            | Command::CancelJoin
            | Command::PlayAgainstAi { .. }
            | Command::Remember(_)
            | Command::SetShares(_)
            | Command::SetAiLevel { .. }
            | Command::DismissNotice
            | Command::SetColour(_)
            | Command::SetReady(_)
            | Command::SetName(_)
            | Command::SetMatchSettings(_)
            | Command::SetLayout(_)
            | Command::StartMatch
            | Command::AddAi { .. }
            | Command::RemoveAi { .. }
            | Command::Draft(_)
            | Command::SendChat(_)
            | Command::SetMuted { .. } => return Err(Refusal::NotNow),
        }
        Ok(MatchStep::Stay)
    }

    /// Section 10.4: toggles a kind between normal and banned, while the
    /// local player is choosing. "A third pick is refused."
    fn toggle_ban(&mut self, kind: UnitKind) -> Result<(), Refusal> {
        if !self.local_may_commit(PhaseKind::Ban) {
            return Err(Refusal::NotNow);
        }
        let MatchPhase::Ban(ban) = &mut self.phase else {
            return Err(Refusal::NotNow);
        };
        // A spawned kind cannot be banned (R21.13): it has no card, and a
        // list that named it would be an invalid one (R8.29), a forfeit.
        if kind.is_spawned_kind() {
            return Err(Refusal::NotNow);
        }
        if let Some(index) = ban.picks.iter().position(|pick| *pick == kind) {
            ban.picks.remove(index);
            return Ok(());
        }
        let most = self.state.rules.bans_per_player;
        if u32::try_from(ban.picks.len()).map_or(true, |count| count >= most) {
            return Err(Refusal::BanLimit);
        }
        ban.picks.push(kind);
        Ok(())
    }
}
