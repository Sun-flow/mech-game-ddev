//! The session and its three entry points: commands, the update and the view
//! (SPECS.md sections 5.1 and 5.4).
//!
//! This file belongs to the interface. Each entry point is written as calls
//! into one function per module, so that the packages that fill the modules
//! in never edit this file or each other's (section 15.6).

use protocol::Message;
use protocol::message::AiBuilder;

use crate::command::{Command, CommandOwner, Refusal};
use crate::match_flow::Flow;
use crate::online::Online;
use crate::output::{Output, TransportInput};
use crate::random::RandomSource;
use crate::view::View;
use crate::{match_flow, online};

/// What a session is told when it is made, and keeps for its lifetime.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct SessionConfig {
    /// The version of the `game` package as Cargo knows it (section 7.2):
    /// the `game_version` of `Hello`, the `host_version` of `Refuse` and the
    /// `game_version` of the match file. ASCII, at most 32 bytes.
    pub game_version: String,
    /// Fault injection (section 13.7): `--debug-corrupt TICK`. `None` in a
    /// normal run.
    pub corrupt_tick: Option<u32>,
}

/// The lobby and the match state machine of section 4 for one client.
///
/// One session lasts as long as the program: it starts with no lobby and no
/// match, and returns there whenever the player goes back to the main menu.
/// `game` drives it each frame in the order of section 5.4: the commands of
/// the frame, then one [`Session::update`], then [`Session::view`] for the
/// interface and the renderer.
#[allow(
    dead_code,
    reason = "the modules of packages 21 to 24 read these fields as they are filled in"
)]
pub struct Session {
    /// What the session was told when it was made.
    pub(crate) config: SessionConfig,
    /// R5.3: the random source handed in, for match IDs and nonces only.
    pub(crate) random: Box<dyn RandomSource>,
    /// R5.3: the time of the latest update, in milliseconds since the
    /// program started. A command is handled at this time.
    pub(crate) now_ms: u64,
    /// The lobby and the match (package 21).
    pub(crate) flow: Flow,
    /// The network side of the lobby and the match (package 23).
    pub(crate) online: Online,
    /// The messages of section 7.2 that the local client says, in order, as
    /// the match flow writes them: its own (`SetReady`, `Commit`, `Reveal`,
    /// `Digest`, `Continue`, `Speed`, ...) and, where it paces the match,
    /// the host's (`Lobby`, `Start`, `Phase`). [`online::send`] turns them
    /// into transport requests at the end of each update, after which the
    /// list is emptied; against the AI nobody listens (section 4.3).
    pub(crate) outgoing: Vec<Message>,
    /// What the next update returns: every module appends to it, also while
    /// a command is handled.
    pub(crate) pending: Output,
}

impl Session {
    /// A session with no lobby and no match: the main menu.
    pub fn new(config: SessionConfig, random: Box<dyn RandomSource>) -> Session {
        Session {
            config,
            random,
            now_ms: 0,
            flow: Flow::default(),
            online: Online::default(),
            outgoing: Vec::new(),
            pending: Output::default(),
        }
    }

    /// Carries out one command of the local player, or refuses it and says
    /// why. What it causes (messages, events) is returned by the next
    /// [`Session::update`].
    ///
    /// The command goes to the module that owns it ([`Command::owner`]). A
    /// command of the match is shown to [`online`] first, which takes it
    /// where an online session handles it differently: a joiner's lobby
    /// choices and surrender go to the host and take effect when they come
    /// back (sections 7.3 and R7.21).
    pub fn command(&mut self, command: Command) -> Result<(), Refusal> {
        match command.owner() {
            CommandOwner::Draft => self.edit_draft(command),
            CommandOwner::Online => online::command(self, command),
            CommandOwner::Match => match online::intercept(self, &command) {
                Some(answer) => answer,
                None => match_flow::command(self, command),
            },
        }
    }

    /// Section 13.5, `mech-harness play`: starts an offline match between
    /// two AI players on the `duel` layout, walls random, without draft/ban,
    /// with `builders[0]` in slot 0 and `builders[1]` in slot 1: "the one
    /// case where two seats have different builders". No person plays, so
    /// no command follows; the caller drives [`Session::update`] until the
    /// match is decided or it has seen enough rounds. The view's local slot
    /// is 0, as in a replay. Refused unless the session is at the main menu.
    pub fn start_ai_only_match(&mut self, builders: [AiBuilder; 2]) -> Result<(), Refusal> {
        match_flow::start_ai_only_match(self, builders)
    }

    /// Section 5.4, step 1: an edit of the local player's draft plan. It is
    /// refused unless the session is in a build phase and the local player
    /// has not locked in (section 4.1).
    fn edit_draft(&mut self, command: Command) -> Result<(), Refusal> {
        let Command::Draft(edit) = command else {
            return Err(Refusal::NotNow);
        };
        let Some(planning) = match_flow::planning(self) else {
            return Err(Refusal::NotNow);
        };
        planning
            .draft
            .apply(planning.match_state, &edit)
            .map_err(Refusal::Draft)
    }

    /// Section 5.4, step 2: takes what arrived from the transport, advances
    /// the state machine and its timers, runs the battle ticks that are due,
    /// and returns what `game` passes on.
    ///
    /// `now_ms` is the time since the program started, in milliseconds, from
    /// the monotonic clock `game` reads; a test passes a fake clock (R5.3,
    /// CQ5). It never goes back. `arrived` holds the transport's events and
    /// answers in the order `game` got them.
    pub fn update(&mut self, now_ms: u64, arrived: Vec<TransportInput>) -> Output {
        self.now_ms = now_ms;
        online::receive(self, arrived);
        match_flow::advance(self);
        online::send(self);
        self.outgoing.clear();
        std::mem::take(&mut self.pending)
    }

    /// The view of the match for the interface (section 5.1). It borrows
    /// from the session and is made again each frame; making it changes
    /// nothing.
    pub fn view(&self) -> View<'_> {
        View {
            place: match_flow::view(self),
            online: online::view(self),
        }
    }
}
