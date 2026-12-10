//! The lobby and the match state machine (SPECS.md sections 4 and 7.4), and
//! the functions the rest of the crate calls into.
//!
//! Owned by package 21, which fills in every body in this file and chooses
//! the private fields of [`Flow`].
//!
//! The flow is the whole of a match for one client, written as if a network
//! were there: what the local client says goes into
//! `Session::outgoing` as the messages of section 7.2, and what other
//! players say comes in through [`receive`]. Against the AI the flow produces
//! the AI's nonce, commitment and plan itself and hands them to [`receive`]
//! "exactly as if they had arrived from another player" (section 4.3); in an
//! online match [`crate::online`] does the handing. Where the local client is
//! the host, or plays against the AI, the flow also paces the match: it
//! writes the host's `Lobby`, `Start` and `Phase` messages (R7.1, R7.7).
//!
//! Package 23 builds on this file once it is filled in: it may call anything
//! `pub(crate)` here and changes nothing here.

use protocol::match_file::{AttemptStatus, OutReason};
use protocol::message::{self as wire, AiBuilder, PhaseKind};
use protocol::{MatchId, Message};
use sim::{LayoutId, MatchState, Slot};

use self::game::{Match, MatchPhase, MatchStep, first_phase};
use self::lobby::{Lobby, LobbyStep};
use super::record::MatchRecord;
use crate::command::{Command, Refusal};
use crate::draft::DraftPlan;
use crate::output::Output;
use crate::random::RandomSource;
use crate::session::{Session, SessionConfig};
use crate::view::Place;

mod exchange;
mod fight;
mod game;
mod lobby;
mod outcome;
#[cfg(test)]
mod tests;
mod views;

/// The state of the lobby and the match of one client. Its default is a
/// session with no lobby and no match. Its private fields are package 21's.
#[derive(Debug, Default)]
pub(crate) struct Flow {
    /// The time the flow has counted up to, in milliseconds since the
    /// program started: timers and the battle are paced from it. `None`
    /// until the first update tells the session a time.
    clock_ms: Option<u64>,
    /// Where the session is.
    stage: Stage,
}

/// The top of the state machine of section 4.1: no lobby and no match, the
/// Lobby state, or a match in any state from Ban to Game over.
#[derive(Debug, Default)]
enum Stage {
    /// The main menu.
    #[default]
    Menu,
    /// The Lobby state.
    Lobby(Lobby),
    /// Every state from Ban to Game over.
    Match(Box<Match>),
}

/// What the flow works with besides its own state: the parts of the session
/// it reads and writes, borrowed apart from [`Flow`] itself.
struct Ctx<'a> {
    /// What the session was told when it was made.
    config: &'a SessionConfig,
    /// R5.3: the random source, for match IDs and nonces only.
    random: &'a mut dyn RandomSource,
    /// The messages the local client says (section 7.2).
    outgoing: &'a mut Vec<Message>,
    /// What the next update returns.
    pending: &'a mut Output,
}

/// Borrows the flow, what it works with, and the time of the latest update
/// out of the session.
fn parts(session: &mut Session) -> (&mut Flow, Ctx<'_>, u64) {
    let ctx = Ctx {
        config: &session.config,
        random: &mut *session.random,
        outgoing: &mut session.outgoing,
        pending: &mut session.pending,
    };
    (&mut session.flow, ctx, session.now_ms)
}

impl Flow {
    /// The match file of the match the session is in, as it stands.
    pub(super) fn record(&self) -> Option<&MatchRecord> {
        match &self.stage {
            Stage::Match(game) => Some(&game.record),
            Stage::Menu | Stage::Lobby(_) => None,
        }
    }

    /// Lets the real time up to `now_ms` pass for the state the match is in
    /// (section 5.4, step 2). It is called before anything else is handled
    /// at that time, so that what a message or a round's confirmation
    /// starts, starts at the moment it arrives: "a client starts that
    /// phase's timer when the message arrives" (R7.7).
    ///
    /// Time is measured from one update to the next. Before its first
    /// update a session has been told no time (R5.3), so that update only
    /// sets the clock: nothing has elapsed for whatever a command started
    /// before it.
    fn pass_time(&mut self, ctx: &mut Ctx<'_>, now_ms: u64) {
        let Some(clock_ms) = self.clock_ms else {
            return;
        };
        let elapsed_ms = now_ms.saturating_sub(clock_ms);
        if elapsed_ms == 0 {
            return;
        }
        self.clock_ms = Some(now_ms);
        if let Stage::Match(game) = &mut self.stage {
            game.pass_time(ctx, elapsed_ms);
        }
    }

    /// What follows once a command, a message or the passing of time was
    /// handled: everything the match does by itself, and the return to the
    /// lobby when every player asked for a rematch (R7.16), which the host
    /// says with `Lobby`.
    fn follow_up(&mut self, ctx: &mut Ctx<'_>) {
        let Stage::Match(game) = &mut self.stage else {
            return;
        };
        game.progress(ctx);
        if game.paces() && game.rematch_agreed() {
            let lobby = Lobby::after_rematch(game.mode, game.local_slot, game.lobby.clone());
            lobby.say_lobby(ctx);
            self.stage = Stage::Lobby(lobby);
        }
    }

    /// `Start` (section 7.3) on the client that owns the lobby: a fresh
    /// match ID of 16 random bytes, "followed at once by the first Phase".
    fn start_match(&mut self, ctx: &mut Ctx<'_>, builders: Option<[AiBuilder; 2]>) {
        let Stage::Lobby(lobby) = &self.stage else {
            return;
        };
        let mut match_id = MatchId([0; 16]);
        ctx.random.fill(&mut match_id.0);
        let from = lobby.local_slot.0;
        ctx.outgoing.push(Message::Start(wire::Start {
            from,
            match_id,
            lobby: lobby.state.clone(),
        }));
        let (round, attempt, phase) = first_phase(&lobby.state);
        ctx.outgoing.push(Message::Phase(wire::Phase {
            from,
            round,
            attempt,
            phase,
        }));
        self.begin_match(ctx, match_id, builders);
    }

    /// The match of the lobby the session is in begins, in its first phase.
    /// A lobby whose layout is not one of the game's stays as it is.
    fn begin_match(
        &mut self,
        ctx: &mut Ctx<'_>,
        match_id: MatchId,
        builders: Option<[AiBuilder; 2]>,
    ) {
        let Stage::Lobby(lobby) = &self.stage else {
            return;
        };
        if LayoutId::from_number(lobby.state.layout).is_none() {
            return;
        }
        let begun = Match::begin(
            ctx,
            lobby.mode,
            lobby.local_slot,
            lobby.state.clone(),
            match_id,
            builders,
        );
        if let Some(game) = begun {
            self.stage = Stage::Match(Box::new(game));
            self.follow_up(ctx);
        }
    }

    /// Carries out one command of the match's, or refuses it.
    fn command(&mut self, ctx: &mut Ctx<'_>, command: Command) -> Result<(), Refusal> {
        match &mut self.stage {
            Stage::Menu => match command {
                Command::PlayAgainstAi { name } => {
                    self.stage = Stage::Lobby(Lobby::against_ai(&name));
                    Ok(())
                }
                _ => Err(Refusal::NotNow),
            },
            Stage::Lobby(lobby) => {
                match lobby.command(ctx, command)? {
                    LobbyStep::Stay => {}
                    LobbyStep::Leave => self.stage = Stage::Menu,
                    LobbyStep::Start => self.start_match(ctx, None),
                }
                Ok(())
            }
            Stage::Match(game) => {
                let step = game.command(ctx, command)?;
                self.follow_up(ctx);
                if step == MatchStep::Leave {
                    self.stage = Stage::Menu;
                }
                Ok(())
            }
        }
    }

    /// Handles one message, as arrived from the player in its `from`.
    fn hear(&mut self, ctx: &mut Ctx<'_>, message: &Message) {
        match &mut self.stage {
            Stage::Menu => {
                // Section 7.3: a joiner "on Welcome opens the lobby".
                if let Message::Welcome(welcome) = message {
                    self.stage = Stage::Lobby(Lobby::joined(welcome));
                }
            }
            Stage::Lobby(_) => self.hear_in_lobby(ctx, message),
            Stage::Match(game) => {
                // R7.16: the host's `Lobby` on Game over brings a joiner
                // back to the lobby.
                if let Message::Lobby(said) = message {
                    if said.from == 0 && !game.paces() && game.is_over() {
                        self.stage = Stage::Lobby(Lobby {
                            mode: game.mode,
                            local_slot: game.local_slot,
                            state: said.lobby.clone(),
                            starting: None,
                        });
                    }
                    return;
                }
                game.hear(ctx, message);
                self.follow_up(ctx);
            }
        }
    }

    /// Handles one message in the Lobby state (section 7.3). The host's
    /// client applies `SetColour` and `SetReady`; a joiner takes the host's
    /// `Lobby`, and its `Start` with the first `Phase`.
    fn hear_in_lobby(&mut self, ctx: &mut Ctx<'_>, message: &Message) {
        let Stage::Lobby(lobby) = &mut self.stage else {
            return;
        };
        let from_host = message.sender() == 0 && !lobby.paces();
        match message {
            Message::SetColour(said) if lobby.paces() => {
                // A choice the host cannot apply changes nothing.
                let _refused = lobby.set_colour(ctx, Slot(said.from), said.colour);
            }
            Message::SetReady(said) if lobby.paces() => {
                lobby.set_ready(ctx, Slot(said.from), said.ready);
            }
            Message::Lobby(said) if from_host => lobby.state = said.lobby.clone(),
            Message::Start(said) if from_host => {
                lobby.state = said.lobby.clone();
                lobby.starting = Some(said.match_id);
            }
            // `Start` "is followed at once by the first Phase". The spec
            // gives the match two beginnings on a joiner, `Start` and the
            // phase message its timers run from (section 4.2); here the
            // joiner's match begins, on screen and in the log, when that
            // first `Phase` arrives, so that no state exists in which a
            // match has started and has no phase.
            Message::Phase(said) if from_host => {
                let asked = (said.round, said.attempt, said.phase);
                if let Some(match_id) = lobby.starting
                    && asked == first_phase(&lobby.state)
                {
                    self.begin_match(ctx, match_id, None);
                }
            }
            _ => {}
        }
    }

    /// Section 7.6: a player is gone.
    fn gone(&mut self, ctx: &mut Ctx<'_>, slot: Slot, reason: OutReason) {
        match &mut self.stage {
            Stage::Menu => {}
            // "In the lobby, the seat is emptied (or, if the host is gone,
            // the joiner returns to the main menu)."
            Stage::Lobby(lobby) => {
                if lobby.paces() {
                    if slot != lobby.local_slot {
                        lobby.empty_seat(ctx, slot);
                    }
                } else if slot == Slot(0) {
                    self.stage = Stage::Menu;
                }
            }
            Stage::Match(game) => {
                game.gone(ctx, slot, reason);
                self.follow_up(ctx);
            }
        }
    }
}

/// What an edit of the draft plan works on (R8.25): the match state the plan
/// must stay valid against, and the local player's draft.
pub(crate) struct Planning<'a> {
    /// The match state (R8.17).
    pub(crate) match_state: &'a MatchState,
    /// The local player's draft plan of this round.
    pub(crate) draft: &'a mut DraftPlan,
}

/// Carries out one command whose owner is the match
/// ([`crate::CommandOwner::Match`]), or refuses it: the lobby's (colour,
/// ready, match settings, start), the ban phase's, lock-in, the battle
/// speed, Continue, rematch, pause, surrender and leaving, and "Play against
/// the AI". Called by [`Session::command`] unless [`crate::online`] took the
/// command.
pub(crate) fn command(session: &mut Session, command: Command) -> Result<(), Refusal> {
    let (flow, mut ctx, _) = parts(session);
    flow.command(&mut ctx, command)
}

/// Section 13.5: starts a match between two AI seats, each with its own
/// builder, with no person in it. Called by
/// [`Session::start_ai_only_match`].
pub(crate) fn start_ai_only_match(
    session: &mut Session,
    builders: [AiBuilder; 2],
) -> Result<(), Refusal> {
    let (flow, mut ctx, _) = parts(session);
    if !matches!(flow.stage, Stage::Menu) {
        return Err(Refusal::NotNow);
    }
    flow.stage = Stage::Lobby(Lobby::of_two_ai_seats(builders));
    flow.start_match(&mut ctx, Some(builders));
    Ok(())
}

/// Opens the lobby of an online session the local client hosts, with the
/// host in seat 0 under `name` (section 7.3). [`crate::online`] calls it
/// once hosting has started.
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn open_online_lobby(session: &mut Session, name: &str) {
    if !matches!(session.flow.stage, Stage::Menu) {
        return;
    }
    // The first milestone offers the duel; a test can ask for the test
    // layout (section 7.12).
    let layout = session.online.host_layout.unwrap_or(LayoutId::Duel);
    let seats = (0u8..)
        .zip(sim::data::layout(layout).seats)
        .map(|(slot, _)| wire::Seat {
            slot,
            // Section 7.2: an empty seat has no name and colour 0.
            kind: wire::SeatKind::Empty,
            name: String::new(),
            colour: 0,
            ready: false,
        })
        .collect();
    let mut lobby = Lobby {
        mode: crate::view::PlayMode::Online,
        local_slot: Slot(0),
        state: wire::LobbyState {
            layout: layout as u8,
            // As against the AI, each setting opens at the first value its
            // control lists (section 10.3): walls off, draft/ban off, the
            // random builder.
            settings: wire::MatchSettings {
                walls: wire::WALLS_OFF,
                draft_ban: false,
                ai_builder: AiBuilder::Random,
            },
            seats,
        },
        starting: None,
    };
    if let Some(seat) = lobby.state.seats.first_mut() {
        *seat = wire::Seat {
            slot: 0,
            kind: wire::SeatKind::Person,
            name: lobby::display_name(name),
            colour: 1,
            ready: false,
        };
    }
    session.flow.stage = Stage::Lobby(lobby);
}

/// Seats a player who said `Hello` to the host's lobby: the lowest empty
/// slot and the lowest free colour entry (R7.6). Answers the slot, which
/// [`crate::online`] puts in `Welcome` and ties to the connection, or `None`
/// when no seat is empty. Whether the joiner is let in at all (version,
/// match already started) is checked by [`crate::online`] before the call.
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn seat_joiner(session: &mut Session, name: &str) -> Option<Slot> {
    let Stage::Lobby(lobby) = &mut session.flow.stage else {
        return None;
    };
    if lobby.mode != crate::view::PlayMode::Online || !lobby.paces() {
        return None;
    }
    let seats = &mut lobby.state.seats;
    // The team entries of section 12.6 are numbered 1 to 8.
    let colour = (1..=8u8).find(|colour| {
        !seats
            .iter()
            .any(|seat| seat.kind != wire::SeatKind::Empty && seat.colour == *colour)
    })?;
    let seat = seats
        .iter_mut()
        .find(|seat| seat.kind == wire::SeatKind::Empty)?;
    // "An empty name becomes 'Player' and the slot number plus 1."
    let mut shown = lobby::display_name(name);
    if shown.is_empty() {
        shown = format!("Player {}", u32::from(seat.slot) + 1);
    }
    *seat = wire::Seat {
        slot: seat.slot,
        kind: wire::SeatKind::Person,
        name: shown,
        colour,
        ready: false,
    };
    Some(Slot(seat.slot))
}

/// Section 5.4, steps 2 and 3: advances the state machine and its timers to
/// `Session::now_ms`, lets an AI seat act (section 8.12), and runs the
/// battle ticks that are due. Called once by every [`Session::update`],
/// after what arrived was handed in.
pub(crate) fn advance(session: &mut Session) {
    let (flow, mut ctx, now_ms) = parts(session);
    match flow.clock_ms {
        Some(_) => flow.pass_time(&mut ctx, now_ms),
        // The first update sets the clock.
        None => flow.clock_ms = Some(now_ms),
    }
    flow.follow_up(&mut ctx);
}

/// Handles one message that changes the lobby or the match, as arrived from
/// the player in its `from` (R7.4). The flow calls it for an AI seat's
/// messages (section 4.3); [`crate::online`] calls it for another client's,
/// after the checks of R7.3, R7.4 and R7.19 and at the moment the message is
/// due (R7.19, "Kept"). A message the flow has no use for is ignored.
#[allow(dead_code, reason = "called from package 21 on")]
pub(crate) fn receive(session: &mut Session, message: &Message) {
    let (flow, mut ctx, now_ms) = parts(session);
    flow.pass_time(&mut ctx, now_ms);
    flow.hear(&mut ctx, message);
}

/// Tells the flow how the confirmation of the current round and attempt
/// ended (section 7.5): verified, not verified (R7.12) or not confirmed
/// (R7.13). The Result screen's clock starts, and what follows is the Result
/// row of section 4.1: life points change only when verified. Against the
/// AI the flow settles a round itself when its battle ends (section 4.3).
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn settle_round(session: &mut Session, status: AttemptStatus) {
    let (flow, mut ctx, now_ms) = parts(session);
    flow.pass_time(&mut ctx, now_ms);
    if let Stage::Match(game) = &mut flow.stage {
        game.settle(&mut ctx, status);
    }
    flow.follow_up(&mut ctx);
}

/// Tells the flow that a player is gone (section 7.6): their connection
/// closed, their waiting allowance ran out, or the host said so. The flow
/// applies the forfeit rule of section 4.1 for the state it is in: at once
/// in Ban, Build and Reveal; at the end of the Result screen, unless that
/// round already settled the match. `reason` is what the match file and the
/// `forfeit` event record.
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn player_gone(session: &mut Session, slot: Slot, reason: OutReason) {
    let (flow, mut ctx, now_ms) = parts(session);
    flow.pass_time(&mut ctx, now_ms);
    flow.gone(&mut ctx, slot, reason);
}

/// The draft plan and the match state it is edited against, while the local
/// player may edit: in a build phase, before locking in (section 4.1).
/// `None` in every other state.
pub(crate) fn planning(session: &mut Session) -> Option<Planning<'_>> {
    let Stage::Match(game) = &mut session.flow.stage else {
        return None;
    };
    if !game.local_may_commit(PhaseKind::Build) {
        return None;
    }
    let MatchPhase::Build(build) = &mut game.phase else {
        return None;
    };
    Some(Planning {
        match_state: &game.state,
        draft: &mut build.draft,
    })
}

/// Where the session is, with what its screens show: everything of the view
/// but [`crate::view::OnlineView`].
pub(crate) fn view(session: &Session) -> Place<'_> {
    match &session.flow.stage {
        Stage::Menu => Place::Menu,
        Stage::Lobby(lobby) => Place::Lobby(lobby.view()),
        Stage::Match(game) => Place::Match(game.view()),
    }
}
