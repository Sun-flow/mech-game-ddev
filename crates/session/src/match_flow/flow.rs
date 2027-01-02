//! The lobby and the match state machine (SPECS.md sections 4 and 7.4), and
//! the functions the rest of the crate calls into.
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
//! The two functions of a host's lobby, [`open_online_lobby`] and
//! [`seat_joiner`], are here because the lobby is this module's (treemom,
//! 2026-12-10).

use protocol::envelope::FROM_HOST;
use protocol::event::PairingBoard;
use protocol::match_file::{AttemptStatus, OutReason};
use protocol::message::{self as wire, AiLevel, MatchSettings, PhaseKind};
use protocol::{MatchId, Message};
use sim::rules::situation::Situation;
use sim::{LayoutId, MatchState, Slot};

pub(crate) use self::facts::At;
pub(crate) use self::facts::at;
pub(crate) use self::facts::context;
pub(crate) use self::facts::first_phase_awaited;
pub(crate) use self::facts::has_person;
pub(crate) use self::facts::lobby_state;
pub(crate) use self::facts::match_id;
pub(crate) use self::facts::others_are_gone;
pub(crate) use self::facts::out_player_may_follow;
pub(crate) use self::facts::phase_that_follows;
use self::game::{Match, MatchPhase, MatchStep, first_phase, starting_state};
use self::lobby::{Lobby, LobbyStep};
pub use self::placings::OutHow;
pub use self::placings::WentOut;
pub use self::points::PointsGain;
pub use self::points::points_decision;
pub use self::points::points_gained;
pub use self::points::scores_points;
pub use self::round_boards::Fought;
pub use self::round_boards::ai_opponent;
pub use self::round_boards::attempt_digest;
pub use self::round_boards::board_number;
pub use self::round_boards::boards_of_round;
pub use self::round_boards::counted;
pub use self::round_boards::create_round_battle;
pub use self::round_boards::deal_round_offer;
pub(crate) use self::round_boards::deal_situation_offer;
pub(crate) use self::round_boards::give_gold_of_cards;
pub use self::round_boards::result_on;
pub use self::round_boards::seed_for_next_offer;
pub use self::round_boards::starting_board;
pub use self::round_robin::PairingHistory;
pub use self::round_robin::board_result;
pub use self::round_robin::counted_units;
pub use self::round_robin::create_board;
pub use self::round_robin::half_turned;
pub use self::round_robin::is_round_robin;
pub(crate) use self::snap::MatchSnap;
#[cfg(test)]
pub(crate) use self::snap::PlayerSnap;
pub(crate) use self::snap::Step;
pub(crate) use self::snap::snapshot;
pub use self::statistics::at_battle_start;
pub use self::statistics::damage_rows;
pub use self::statistics::pack_damage;
pub use self::statistics::round_spending;
pub(crate) use self::views::confirmation_of;
pub(crate) use self::views::match_status;
pub use self::vote::ban_vote;
pub use self::vote::match_bans;
use super::record::MatchRecord;
use crate::command::{Command, Refusal, RememberedSettings};
use crate::draft::DraftPlan;
use crate::output::Output;
use crate::random::RandomSource;
use crate::session::{Session, SessionConfig};
use crate::view::{Place, RoundRobinView};

mod exchange;
mod facts;
mod fight;
mod game;
mod lobby;
mod outcome;
mod placings;
mod points;
mod robin;
mod round_boards;
mod round_robin;
mod snap;
mod statistics;
#[cfg(test)]
mod tests;
mod views;
mod vote;

/// The state of the lobby and the match of one client. Its default is a
/// session with no lobby and no match.
#[derive(Debug, Default)]
pub(crate) struct Flow {
    /// The time the flow has counted up to, in milliseconds since the
    /// program started: timers and the battle are paced from it. `None`
    /// until the first update tells the session a time.
    clock_ms: Option<u64>,
    /// Where the session is.
    stage: Stage,
    /// Section 12.11: the host's remembered match settings, which a lobby
    /// this client opens starts from (A142).
    remembered: RememberedSettings,
    /// R22.12: whether the local player shares their matches, as the
    /// interface last said; no until it has.
    shares: bool,
    /// Section 13.11: the situation the next match starts from; none in the
    /// game, whose matches begin as section 4.1 says.
    next_situation: Option<Situation>,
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
            let lobby = Lobby::after_rematch(
                game.mode,
                game.local_slot,
                game.lobby.clone(),
                &self.remembered,
            );
            lobby.say_lobby(ctx);
            self.stage = Stage::Lobby(lobby);
        }
    }

    /// `Start` (section 7.3) on the client that owns the lobby: a fresh
    /// match ID of 16 random bytes, "followed at once by the first Phase".
    fn start_match(&mut self, ctx: &mut Ctx<'_>) {
        let Stage::Lobby(lobby) = &self.stage else {
            return;
        };
        let mut match_id = MatchId([0; 16]);
        ctx.random.fill(&mut match_id.0);
        // Section 13.11: "a situation that does not fit the match's layout
        // and walls starts no match", so nothing is said of one.
        if starting_state(&lobby.state, &match_id, self.next_situation.as_ref()).is_none() {
            return;
        }
        let from = lobby.local_slot.0;
        ctx.outgoing.push(Message::Start(wire::Start {
            from,
            match_id,
            lobby: lobby.state.clone(),
        }));
        let (round, attempt, phase) = first_phase(&lobby.state, self.next_situation.as_ref());
        ctx.outgoing.push(Message::Phase(wire::Phase {
            from,
            round,
            attempt,
            phase,
        }));
        self.begin_match(ctx, match_id);
    }

    /// The match of the lobby the session is in begins, in its first phase.
    /// A lobby whose layout is not one of the game's stays as it is, and so
    /// does one whose match a situation does not fit (section 13.11). The
    /// situation is the one match's: a rematch begins in round 1.
    fn begin_match(&mut self, ctx: &mut Ctx<'_>, match_id: MatchId) {
        let Stage::Lobby(lobby) = &self.stage else {
            return;
        };
        let begun = Match::begin(
            ctx,
            lobby.mode,
            lobby.local_slot,
            lobby.state.clone(),
            match_id,
            self.next_situation.as_ref(),
        );
        if let Some(game) = begun {
            self.next_situation = None;
            self.stage = Stage::Match(Box::new(game));
            self.say_own_choice(ctx);
            self.follow_up(ctx);
        }
    }

    /// R22.12: the local player's choice on Share matches changed, or was
    /// said for the first time. In a lobby and in a match the other
    /// players' games are told.
    fn set_shares(&mut self, ctx: &mut Ctx<'_>, shares: bool) {
        self.shares = shares;
        match &mut self.stage {
            Stage::Menu => {}
            Stage::Lobby(lobby) => lobby.local_shares(ctx, shares),
            Stage::Match(game) => game.local_shares(ctx, shares),
        }
    }

    /// R22.12: a client whose seat, as the host said the lobby or the match
    /// stands, holds another choice than its player's says `SetShare` once:
    /// "as after a change made while `Start` was on its way". The owner of
    /// a lobby keeps its own seat itself and says nothing here.
    fn say_own_choice(&mut self, ctx: &mut Ctx<'_>) {
        let shares = self.shares;
        match &mut self.stage {
            Stage::Menu => {}
            Stage::Lobby(lobby) => {
                if !lobby.paces() && lobby.local_seat_shares() == Some(!shares) {
                    lobby.local_shares(ctx, shares);
                }
            }
            Stage::Match(game) => {
                if game.local_shares_now() == Some(!shares) {
                    game.local_shares(ctx, shares);
                }
            }
        }
    }

    /// Carries out one command of the match's, or refuses it.
    fn command(&mut self, ctx: &mut Ctx<'_>, command: Command) -> Result<(), Refusal> {
        if let Command::Remember(remembered) = command {
            self.remembered = *remembered;
            return Ok(());
        }
        if let Command::SetShares(shares) = command {
            self.set_shares(ctx, shares);
            return Ok(());
        }
        match &mut self.stage {
            Stage::Menu => match command {
                Command::PlayAgainstAi { name } => {
                    self.stage =
                        Stage::Lobby(Lobby::against_ai(&name, &self.remembered, self.shares));
                    Ok(())
                }
                _ => Err(Refusal::NotNow),
            },
            Stage::Lobby(lobby) => {
                match lobby.command(ctx, command)? {
                    // R19.2: the level the player last gave an AI seat is
                    // the one a lobby opened later starts its AI seats at.
                    // A joiner gives no seat a level, so joining keeps it.
                    LobbyStep::Stay => {
                        if lobby.paces() {
                            self.remembered.ai_level = lobby.ai_level;
                        }
                    }
                    LobbyStep::Leave => self.stage = Stage::Menu,
                    LobbyStep::Start => self.start_match(ctx),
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
                    let (slot, lobby) = (Slot(welcome.your_slot), welcome.lobby.clone());
                    self.stage = Stage::Lobby(Lobby::joined(slot, lobby));
                    self.say_own_choice(ctx);
                }
            }
            Stage::Lobby(_) => self.hear_in_lobby(ctx, message),
            Stage::Match(game) => {
                // R7.16: the host's `Lobby` on Game over brings a joiner
                // back to the lobby.
                if let Message::Lobby(said) = message {
                    if said.from == FROM_HOST && !game.paces() && game.is_over() {
                        // A client that does not pace its match is a joiner
                        // of an online one.
                        self.stage =
                            Stage::Lobby(Lobby::joined(game.local_slot, said.lobby.clone()));
                        self.say_own_choice(ctx);
                    }
                    return;
                }
                game.hear(ctx, message);
                self.follow_up(ctx);
            }
        }
    }

    /// Handles one message in the Lobby state (section 7.3). The host's
    /// client applies `SetColour`, `SetReady`, `SetName` and `SetShare`; a
    /// joiner takes the host's `Lobby`, and its `Start` with the first
    /// `Phase`.
    fn hear_in_lobby(&mut self, ctx: &mut Ctx<'_>, message: &Message) {
        let Stage::Lobby(lobby) = &mut self.stage else {
            return;
        };
        let from_host = message.sender() == FROM_HOST && !lobby.paces();
        match message {
            Message::SetColour(said) if lobby.paces() => {
                // A choice the host cannot apply changes nothing.
                let _refused = lobby.set_colour(ctx, Slot(said.from), said.colour);
            }
            Message::SetReady(said) if lobby.paces() => {
                lobby.set_ready(ctx, Slot(said.from), said.ready);
            }
            Message::SetName(said) if lobby.paces() => {
                lobby.set_name(ctx, Slot(said.from), &said.name);
            }
            Message::SetShare(said) if lobby.paces() => {
                lobby.set_shares(ctx, Slot(said.from), said.shares);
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
                    && asked == first_phase(&lobby.state, self.next_situation.as_ref())
                {
                    self.begin_match(ctx, match_id);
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
/// ([`crate::CommandOwner::Match`]), or refuses it. Called by
/// [`Session::command`] unless [`crate::online`] took the command.
pub(crate) fn command(session: &mut Session, command: Command) -> Result<(), Refusal> {
    let (flow, mut ctx, _) = parts(session);
    flow.command(&mut ctx, command)
}

/// Sections 13.5 and 16.9: starts a match on `layout` in which every seat
/// is an AI, with no person in it: the seats with an even slot play at
/// `levels[0]` and those with an odd slot at `levels[1]`, with `settings`
/// but for draft/ban, which is off. Called by
/// [`Session::start_ai_only_match_with`].
pub(crate) fn start_ai_only_match(
    session: &mut Session,
    layout: LayoutId,
    levels: [AiLevel; 2],
    settings: MatchSettings,
) -> Result<(), Refusal> {
    // A seat of the random builder has level 0, which no `Lobby` or `Start`
    // on the wire may carry (R19.3): such a match exists only where nobody
    // listens, in a session with no network (section 4.3).
    if !session.online.is_off() {
        return Err(Refusal::NotNow);
    }
    let (flow, mut ctx, _) = parts(session);
    if !matches!(flow.stage, Stage::Menu) || layout == LayoutId::Test8 {
        return Err(Refusal::NotNow);
    }
    flow.stage = Stage::Lobby(Lobby::of_ai_seats(layout, levels, settings));
    flow.start_match(&mut ctx);
    // Section 13.11: a situation that does not fit the layout and the walls
    // starts no match.
    if matches!(flow.stage, Stage::Lobby(_)) {
        flow.stage = Stage::Menu;
        return Err(Refusal::NotNow);
    }
    Ok(())
}

/// Section 13.11: the next match of `session` starts from `situation`.
/// Refused unless the session is at the main menu. Called by
/// [`Session::start_next_match_from`].
pub(crate) fn start_next_match_from(
    session: &mut Session,
    situation: Situation,
) -> Result<(), Refusal> {
    if !matches!(session.flow.stage, Stage::Menu) {
        return Err(Refusal::NotNow);
    }
    session.flow.next_situation = Some(situation);
    Ok(())
}

/// Opens the lobby of an online session the local client hosts, with the
/// host in seat 0 under `name` (section 7.3), on the `duel` layout, the one
/// the first milestone ships (section 7.12). [`crate::online`] calls it once
/// hosting has started. Nothing is said on the wire: nobody has joined yet.
/// The lobby opens from the main menu only; anywhere else the call changes
/// nothing.
pub(crate) fn open_online_lobby(session: &mut Session, name: &str) {
    open_online_lobby_on(session, name, LayoutId::Duel);
}

/// [`open_online_lobby`] on a layout of the caller's choice: the eight-client
/// test of section 7.12 hosts its lobby on `test-8` through this.
pub(crate) fn open_online_lobby_on(session: &mut Session, name: &str, layout: LayoutId) {
    if matches!(session.flow.stage, Stage::Menu) {
        let lobby = Lobby::hosted(name, layout, &session.flow.remembered, session.flow.shares);
        session.flow.stage = Stage::Lobby(lobby);
    }
}

/// Seats a player who said `Hello` to the host's lobby: the lowest empty
/// slot and the lowest free colour entry (R7.6), and says the `Lobby` that
/// follows. Answers the slot, which [`crate::online`] puts in `Welcome` and
/// ties to the connection, or `None` when no seat is empty or the session is
/// not in a lobby it hosts. Whether the joiner is let in at all (version,
/// match already started) is checked by [`crate::online`] before the call.
/// The seat takes `shares`, the choice the joiner's `Hello` said (R22.12).
///
/// The `Lobby` goes into `Session::outgoing` like every message of the flow,
/// with no addressee. R7.6 wants "`Welcome` ..., then `Lobby` to every other
/// client", and a `Lobby` before `Welcome` is a protocol error at the joiner
/// (R7.19): [`crate::online`] sends the `Welcome`, which carries the same
/// lobby, to the joiner first, and leaves the joiner out of this one `Lobby`
/// or sends it after the `Welcome`.
pub(crate) fn seat_joiner(session: &mut Session, name: &str, shares: bool) -> Option<Slot> {
    let (flow, mut ctx, _) = parts(session);
    let Stage::Lobby(lobby) = &mut flow.stage else {
        return None;
    };
    lobby.seat_joiner(&mut ctx, name, shares)
}

/// R22.12: whether the local player shares their matches, as the interface
/// last said: what a joiner's `Hello` carries.
pub(crate) fn shares(session: &Session) -> bool {
    session.flow.shares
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
/// round already settled the match. Who forfeits at once in Battle (R7.13,
/// three or more players) is said by [`absent_players_forfeit`]. `reason` is what the match file and the
/// `forfeit` event record.
pub(crate) fn player_gone(session: &mut Session, slot: Slot, reason: OutReason) {
    let (flow, mut ctx, now_ms) = parts(session);
    flow.pass_time(&mut ctx, now_ms);
    flow.gone(&mut ctx, slot, reason);
}

/// R7.13 with three or more players: the players in `slots`, each of them
/// gone in Battle before their `last` digest arrived, forfeit now, in that
/// order, each for the reason they are gone. [`crate::online`] holds the
/// digests and so says who; a slot whose player is not gone is passed over.
/// `true` when a player went out with it.
pub(crate) fn absent_players_forfeit(session: &mut Session, slots: &[Slot]) -> bool {
    let (flow, mut ctx, now_ms) = parts(session);
    flow.pass_time(&mut ctx, now_ms);
    let Stage::Match(game) = &mut flow.stage else {
        return false;
    };
    let went_out = game.forfeit_gone(&mut ctx, slots);
    flow.follow_up(&mut ctx);
    went_out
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

/// Works out the planning picture again after an edit of the draft.
pub(crate) fn picture_planning(session: &mut Session) {
    if let Stage::Match(game) = &mut session.flow.stage {
        game.picture_planning();
    }
}

/// Whether the match the session is in is decided (R8.30, R16.3): from the
/// first match-ending event on, a round that decides it on life points or
/// on points included, while its Result screen is still up. Only the tests
/// of the points ask: the network side asks which `Phase` follows
/// ([`phase_that_follows`]).
#[cfg(test)]
pub(crate) fn is_decided(session: &Session) -> bool {
    matches!(&session.flow.stage, Stage::Match(game) if game.decided.is_some())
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

/// What the screens of a round robin are shown besides the view of the
/// match (SPECS.md section 16.8): the round's pairs, every board of the
/// battle, and how each board of every round ended. `None` outside a match
/// and in every other mode.
pub fn round_robin(session: &Session) -> Option<RoundRobinView<'_>> {
    match &session.flow.stage {
        Stage::Match(game) => game.round_robin_view(),
        Stage::Menu | Stage::Lobby(_) => None,
    }
}

/// Section 16.9: what the re-run of a mismatch report is handed of the
/// round of a round robin whose boards are being fought or are on the
/// Result screen: "the round's pairs (R16.4, R16.5) and the players who
/// were out when that attempt's boards were created (R16.6)", the pairs in
/// board order and the players in slot order. Both are empty outside such
/// a round.
pub(crate) fn boards_created_from(session: &Session) -> (Vec<PairingBoard>, Vec<Slot>) {
    let Stage::Match(game) = &session.flow.stage else {
        return (Vec::new(), Vec::new());
    };
    match &game.phase {
        MatchPhase::Fight(fight) if game.is_round_robin() => (
            fight.boards.iter().filter_map(|board| board.pair).collect(),
            fight.out_at_start.clone(),
        ),
        MatchPhase::Fight(_)
        | MatchPhase::Ban(_)
        | MatchPhase::Build(_)
        | MatchPhase::GameOver(_) => (Vec::new(), Vec::new()),
    }
}
