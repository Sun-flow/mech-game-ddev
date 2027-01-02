//! The table the online tests play at (SPECS.md sections 7.8 and 13.8):
//! sessions in one process on the in-memory transport, a seeded random
//! source and a fake clock; and a bare transport end, for what a session
//! would never say.
//!
//! Shared by the test files beside this folder, through `src/lib.rs` by the
//! tests inside the crate, and by `#[path]` by `game/src/tools/replay/tests/leavers.rs` and
//! `harness/tests/leavers.rs` and `stepper_cross_check.rs` (renaming here
//! breaks them), with the small helpers more than one of them
//! needs. Each names the crate's public items in a module `api` beside this
//! one.

#![allow(dead_code, reason = "each test file uses its own part of the table")]

pub mod gold_cards;
pub mod leavers;

use net::{
    CloseReason, ConnectionId, DelayModel, MemoryNetwork, MemoryTransport, Transport,
    TransportEvent,
};
use protocol::event::{EventKind, PhaseName};
use protocol::hash::state_digest;
use protocol::invite::parse_invite;
use protocol::match_file::AttemptStatus;
use protocol::message::{
    self as wire, AiLevel, LobbyState, MatchSettings, PhaseKind, Seat, SeatKind, decode_message,
    encode_message,
};
use protocol::{
    CloseCode, GameEvent, MatchFile, MatchId, Message, MessageType, Nonce, StateDigest,
};
use sim::data::layout;
use sim::num::split_mix_64;
use sim::rules::situation::Situation;
use sim::state::write_state_bytes;
use sim::{BattleState, Fx, LayoutId, PackId, Slot, UnitKind, Vec2};

use super::api::draft::DraftEdit;
use super::api::view::{
    Banner, Confirmation, MatchEnd, MatchView, OnlineView, PhaseView, Place, ResultClock,
    RoundSummary, SyncLine,
};
use super::api::{
    Command, Output, PresentationEvent, RandomSource, Refusal, ReportRequest, Session,
    SessionConfig, TransportInput, TransportRequest,
};

/// The game version the test sessions are told.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// One frame of a 60 Hz game, rounded: the step the battles are driven with.
pub const FRAME_MS: u64 = 16;

/// Section 7.8, the first run: "a one-way delay drawn evenly from 20 to 150
/// ms per message; 2% of messages delayed by a further 200 to 1,000 ms".
pub const LOSSY: DelayModel = DelayModel {
    min_ms: 20,
    max_ms: 150,
    extra_percent: 2,
    extra_min_ms: 200,
    extra_max_ms: 1_000,
};

/// Section 7.8, the second run: "a fixed one-way delay of 500 ms".
pub const SLOW: DelayModel = fixed_delay(500);

/// A fixed one-way delay.
pub const fn fixed_delay(delay_ms: u32) -> DelayModel {
    DelayModel {
        min_ms: delay_ms,
        max_ms: delay_ms,
        extra_percent: 0,
        extra_min_ms: 0,
        extra_max_ms: 0,
    }
}

/// R5.3: a seeded random source for tests (SplitMix64), so a run is the same
/// every time.
pub struct Seeded(pub u64);

impl RandomSource for Seeded {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            *byte = split_mix_64(&mut self.0) as u8;
        }
    }
}

/// How many values [`first_that_gives`] tries before it says that none does.
const TRIES: u64 = 100;

/// SPECS.md 13.8: finds a draw a test of the draw itself can use: it calls
/// `attempt` with `likely`, then with 0, 1, 2 and so on, and returns what
/// the first call that finds one gives; `wanted` names it for the message
/// when none does. A test that needs a certain match state starts from it
/// instead ([`Table::duel_from`], A267).
///
/// `likely` is a value that found it at once when the test was written; when
/// a change moves it the test searches, and only takes longer.
pub fn first_that_gives<T>(
    likely: u64,
    wanted: &str,
    mut attempt: impl FnMut(u64) -> Option<T>,
) -> T {
    std::iter::once(likely)
        .chain((0..TRIES).filter(|value| *value != likely))
        .find_map(&mut attempt)
        .unwrap_or_else(|| panic!("none of {TRIES} values gives {wanted}"))
}

/// R5.3: a random source that counts up from a start value, so the n-th
/// byte drawn is known: with start 0 it is `n % 256`.
pub struct CountingSource(pub u8);

impl RandomSource for CountingSource {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            *byte = self.0;
            self.0 = self.0.wrapping_add(1);
        }
    }
}

/// The bytes number `from` to `from + N - 1` that a `CountingSource(0)`
/// gives.
pub fn drawn<const N: usize>(from: usize) -> [u8; N] {
    std::array::from_fn(|i| ((from + i) % 256) as u8)
}

/// The nonce a session draws when `from` bytes were drawn before it.
pub fn nonce_at(from: usize) -> Nonce {
    Nonce(drawn(from))
}

/// R6.27: the digest of a battle state.
pub fn digest_of(battle: &BattleState) -> StateDigest {
    let mut bytes = Vec::new();
    write_state_bytes(battle, &mut bytes);
    state_digest(&bytes)
}

/// Buying one pack of `kind`: it drops into the local player's deploy zone
/// at the free spot nearest the zone's centre (R8.25).
pub fn buy(kind: UnitKind) -> Command {
    Command::Draft(DraftEdit::Buy { kind })
}

/// The match settings most tests play with: no walls, no draft/ban, and
/// every other setting as an online lobby starts
/// (section 4.4).
pub const PLAIN: MatchSettings = MatchSettings {
    walls: 0,
    draft_ban: false,
    ..MatchSettings::online_start()
};

/// Section 7.2: a seat a person sits in.
pub fn person_seat(slot: u8, name: &str, colour: u8, ready: bool) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Person,
        level: AiLevel::Random,
        name: name.to_string(),
        colour,
        ready,
        shares: false,
    }
}

/// An AI's seat as a lobby shows it: its made-up name, a team entry, and
/// READY whatever happens (section 10.3).
pub fn ai_seat(slot: u8, name: &str, colour: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Ai,
        level: AiLevel::Medium,
        name: name.to_string(),
        colour,
        ready: true,
        shares: false,
    }
}

/// A seat nobody sits in (section 7.2): no name, colour 0.
pub fn empty_seat(slot: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Empty,
        level: AiLevel::Random,
        name: String::new(),
        colour: 0,
        ready: false,
        shares: false,
    }
}

/// The config of a test session on [`VERSION`].
pub fn config() -> SessionConfig {
    SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: None,
    }
}

/// One session with no network and a fake clock (R5.3), and the game events
/// and match files its updates returned. The tests of the match flow each
/// drive one with commands and time; what a test hands in or reads besides
/// is its own, on a type that wraps this one.
pub struct Solo {
    pub session: Session,
    pub now_ms: u64,
    pub events: Vec<GameEvent>,
    pub files: Vec<MatchFile>,
}

impl Solo {
    /// A session at the main menu on `config`, with a counting source that
    /// starts at 0 and its clock at `now_ms`, a time since the program
    /// started.
    pub fn new(config: SessionConfig, now_ms: u64) -> Solo {
        Solo {
            session: Session::new(config, Box::new(CountingSource(0))),
            now_ms,
            events: Vec::new(),
            files: Vec::new(),
        }
    }

    /// Lets `dt_ms` of real time pass and updates the session once. The
    /// update's game events and match files are kept, and all of what it
    /// returned is handed back.
    pub fn step(&mut self, dt_ms: u64) -> Output {
        self.now_ms += dt_ms;
        let output = self.session.update(self.now_ms, Vec::new());
        self.events.extend(output.game_events.iter().cloned());
        self.files.extend(output.match_files.iter().cloned());
        output
    }

    /// Gives a command that must be carried out.
    pub fn ok(&mut self, command: Command) {
        let shown = format!("{command:?}");
        assert_eq!(self.session.command(command), Ok(()), "{shown}");
    }

    /// What the match view shows, through `read`.
    pub fn in_match<R>(&self, read: impl FnOnce(&MatchView<'_>) -> R) -> R {
        match self.session.view().place {
            Place::Match(view) => read(&view),
            other => panic!("the session is not in a match: {other:?}"),
        }
    }
}

/// One client at the table: a session, its transport, and everything its
/// updates returned.
pub struct Client {
    pub session: Session,
    /// `None` once the test took the transport away (a game that quit).
    pub transport: Option<MemoryTransport>,
    /// Answers of the transport that the next update is handed (section
    /// 5.4).
    answers: Vec<TransportInput>,
    pub events: Vec<GameEvent>,
    pub files: Vec<MatchFile>,
    /// For each of `files`, the slots whose names a shared copy keeps
    /// (R22.4).
    pub shared_names: Vec<Vec<u8>>,
    pub reports: Vec<ReportRequest>,
    /// Every presentation event, in order (section 5.4, step 2).
    pub presentation: Vec<PresentationEvent>,
    /// Every message the session asked the transport to send, in order.
    pub sent: Vec<Message>,
    /// Every transport request, in order.
    pub requests: Vec<TransportRequest>,
    /// A frozen client is not updated: it says nothing and hears nothing.
    pub frozen: bool,
}

impl Client {
    /// Does what `game` does around one update (section 5.4): polls the
    /// transport, updates the session and carries out its requests.
    fn update(&mut self, now_ms: u64) {
        let mut arrived = std::mem::take(&mut self.answers);
        if let Some(transport) = &mut self.transport {
            while let Some(event) = transport.poll() {
                arrived.push(TransportInput::Event(event));
            }
        }
        let output = self.session.update(now_ms, arrived);
        self.events.extend(output.game_events);
        self.files.extend(output.match_files);
        self.shared_names.extend(output.shared_names);
        self.reports.extend(output.report_requests);
        self.presentation.extend(output.presentation);
        for request in output.transport {
            self.requests.push(request.clone());
            let Some(transport) = &mut self.transport else {
                continue;
            };
            match request {
                TransportRequest::StartHosting => self
                    .answers
                    .push(TransportInput::HostingStarted(transport.start_hosting())),
                TransportRequest::Connect { invite } => self
                    .answers
                    .push(TransportInput::ConnectStarted(transport.connect(&invite))),
                TransportRequest::Send { connection, bytes } => {
                    let message = decode_message(&bytes).expect("a session sends whole messages");
                    self.sent.push(message);
                    // A message for a connection that just closed is lost.
                    let _ = transport.send(connection, &bytes);
                }
                TransportRequest::Close { connection, code } => transport.close(connection, code),
            }
        }
    }

    /// Hands the session, with its next update, something a transport can
    /// report that the in-memory transport never does: its own idle limit
    /// (section 7.6) or a change of path (section 13.2).
    pub fn inject(&mut self, event: TransportEvent) {
        self.answers.push(TransportInput::Event(event));
    }

    /// The connection the session last asked the transport to send on.
    pub fn connection(&self) -> ConnectionId {
        self.requests
            .iter()
            .rev()
            .find_map(|request| match request {
                TransportRequest::Send { connection, .. } => Some(*connection),
                _ => None,
            })
            .expect("the session sent something")
    }

    /// The names of the events written so far, in order.
    pub fn event_names(&self) -> Vec<&'static str> {
        self.events.iter().map(|event| event.kind.name()).collect()
    }

    /// Whether an event of this kind was written.
    pub fn wrote(&self, kind: &EventKind) -> bool {
        self.events.iter().any(|event| event.kind == *kind)
    }
}

/// Sessions on one in-memory network, with its fake clock.
pub struct Table {
    pub network: MemoryNetwork,
    pub now_ms: u64,
    pub clients: Vec<Client>,
}

impl Table {
    /// An empty table whose delays and random sources follow from `seed`.
    pub fn new(seed: u64) -> Table {
        Table {
            network: MemoryNetwork::new(seed),
            now_ms: 0,
            clients: Vec::new(),
        }
    }

    /// Seats one more client, at the main menu, and answers its index.
    pub fn add_with(&mut self, config: SessionConfig) -> usize {
        let source = Seeded(0x5EED_0000 + self.clients.len() as u64 * 7919);
        self.add_drawing_from(config, source)
    }

    /// Seats one more client, which draws its random bytes from `source`: a
    /// match's ID and nonces, and so every offer of cards (R20.4), are
    /// others with another.
    pub fn add_drawing_from(&mut self, config: SessionConfig, source: Seeded) -> usize {
        let index = self.clients.len();
        let mut client = Client {
            session: Session::new(config, Box::new(source)),
            transport: Some(self.network.transport()),
            answers: Vec::new(),
            events: Vec::new(),
            files: Vec::new(),
            shared_names: Vec::new(),
            reports: Vec::new(),
            presentation: Vec::new(),
            sent: Vec::new(),
            requests: Vec::new(),
            frozen: false,
        };
        client.update(self.now_ms);
        self.clients.push(client);
        index
    }

    /// Seats one more client on [`VERSION`].
    pub fn add(&mut self) -> usize {
        self.add_with(config())
    }

    /// Lets `dt_ms` pass on the fake clock and updates every client that is
    /// not frozen once, in the order they were seated.
    pub fn step(&mut self, dt_ms: u64) {
        self.now_ms += dt_ms;
        self.network.advance_to(self.now_ms);
        for client in &mut self.clients {
            if !client.frozen {
                client.update(self.now_ms);
            }
        }
    }

    /// Steps by `dt_ms` for `total_ms`.
    pub fn run(&mut self, dt_ms: u64, total_ms: u64) {
        let mut left = total_ms;
        while left > 0 {
            let step = dt_ms.min(left);
            self.step(step);
            left -= step;
        }
    }

    /// Steps by `dt_ms` until `done` holds, for at most `most_ms`.
    pub fn until(&mut self, dt_ms: u64, most_ms: u64, what: &str, done: impl Fn(&Table) -> bool) {
        let mut waited = 0;
        while !done(self) {
            assert!(waited < most_ms, "not reached within {most_ms} ms: {what}");
            self.step(dt_ms);
            waited += dt_ms;
        }
    }

    /// Gives a command that must be carried out.
    pub fn ok(&mut self, client: usize, command: Command) {
        let shown = format!("{command:?}");
        assert_eq!(
            self.clients[client].session.command(command),
            Ok(()),
            "client {client}: {shown}"
        );
    }

    /// Gives a command that must be refused, and answers why it was.
    pub fn refused(&mut self, client: usize, command: Command) -> Refusal {
        let shown = format!("{command:?}");
        self.clients[client]
            .session
            .command(command)
            .expect_err(&format!("client {client}: {shown} was carried out"))
    }

    /// Takes a client's transport away, as when its game quits: every
    /// connection of it fails on the other side.
    pub fn unplug(&mut self, client: usize) {
        self.clients[client].transport = None;
        self.clients[client].frozen = true;
    }

    // ----- what the views show -----

    /// The online part of a client's view, through `read`.
    pub fn online<R>(&self, client: usize, read: impl FnOnce(&OnlineView<'_>) -> R) -> R {
        read(&self.clients[client].session.view().online)
    }

    /// Whether the client is at the main menu.
    pub fn at_menu(&self, client: usize) -> bool {
        matches!(self.clients[client].session.view().place, Place::Menu)
    }

    /// The lobby as the client shows it with the local slot, or `None`
    /// outside the lobby.
    pub fn lobby(&self, client: usize) -> Option<(Slot, LobbyState)> {
        match self.clients[client].session.view().place {
            Place::Lobby(view) => Some((view.local_slot, view.lobby.clone())),
            _ => None,
        }
    }

    /// What the client's match view shows, through `read`.
    pub fn in_match<R>(&self, client: usize, read: impl FnOnce(&MatchView<'_>) -> R) -> R {
        match self.clients[client].session.view().place {
            Place::Match(view) => read(&view),
            other => panic!("client {client} is not in a match: {other:?}"),
        }
    }

    /// The state of section 4.1 the client's match is in, or `None` outside
    /// a match.
    pub fn phase(&self, client: usize) -> Option<PhaseName> {
        match self.clients[client].session.view().place {
            Place::Match(view) => Some(view.phase.name()),
            _ => None,
        }
    }

    /// The match ID of the match the client is in.
    pub fn match_id(&self, client: usize) -> MatchId {
        self.in_match(client, |view| view.match_id)
    }

    /// The round and attempt of the client's battle or Result screen.
    pub fn battle_of(&self, client: usize) -> Option<(u32, u8)> {
        self.in_match(client, |view| match &view.phase {
            PhaseView::Battle(battle) => Some((battle.round, battle.attempt)),
            PhaseView::Result(result) => Some((result.round, result.attempt)),
            _ => None,
        })
    }

    /// The tick the client's battle has reached, on the Battle screen.
    pub fn battle_tick(&self, client: usize) -> Option<u32> {
        self.in_match(client, |view| match &view.phase {
            PhaseView::Battle(battle) => Some(battle.battle.tick),
            _ => None,
        })
    }

    /// The Result screen's confirmation and clock.
    pub fn result(&self, client: usize) -> Option<(Confirmation, ResultClock)> {
        self.in_match(client, |view| match &view.phase {
            PhaseView::Result(result) => Some((result.confirmation, result.clock)),
            _ => None,
        })
    }

    /// How the match ended, on Game over.
    pub fn end(&self, client: usize) -> Option<MatchEnd> {
        match self.clients[client].session.view().place {
            Place::Match(view) => match &view.phase {
                PhaseView::GameOver(over) => Some(over.end),
                _ => None,
            },
            _ => None,
        }
    }

    /// The rounds of the Game over screen.
    pub fn rounds(&self, client: usize) -> Vec<RoundSummary> {
        self.in_match(client, |view| match &view.phase {
            PhaseView::GameOver(over) => over.rounds.to_vec(),
            other => panic!("client {client} is not on Game over: {other:?}"),
        })
    }

    /// Whether the Game over screen offers a rematch.
    pub fn rematch_available(&self, client: usize) -> bool {
        self.in_match(client, |view| match &view.phase {
            PhaseView::GameOver(over) => over.rematch_available,
            other => panic!("client {client} is not on Game over: {other:?}"),
        })
    }

    /// The banner line.
    pub fn banner(&self, client: usize) -> Option<Banner> {
        self.online(client, |online| online.banner)
    }

    /// The sync line.
    pub fn sync(&self, client: usize) -> Option<SyncLine> {
        self.online(client, |online| online.sync)
    }

    /// The chat lines the client shows: sender and text, oldest first.
    pub fn chat(&self, client: usize) -> Vec<(u8, String)> {
        self.online(client, |online| {
            online.chat.map_or_else(Vec::new, |chat| {
                chat.lines
                    .iter()
                    .map(|line| (line.from.0, line.text.clone()))
                    .collect()
            })
        })
    }

    // ----- hosting, joining and starting -----

    /// The client hosts under `name`; answers the invite text once its
    /// lobby is open.
    pub fn host(&mut self, client: usize, name: &str) -> String {
        self.ok(
            client,
            Command::Host {
                name: name.to_string(),
            },
        );
        self.until(FRAME_MS, 1_000, "the host's lobby", |table| {
            table.lobby(client).is_some()
        });
        self.online(client, |online| {
            online.invite.expect("a host shows its invite").to_string()
        })
    }

    /// The client joins `invite` under `name` and is stepped into the lobby.
    pub fn join(&mut self, client: usize, invite: &str, name: &str) {
        self.ok(
            client,
            Command::Join {
                invite: invite.to_string(),
                name: name.to_string(),
            },
        );
        self.until(FRAME_MS, 5_000, "the joiner's lobby", |table| {
            table.lobby(client).is_some()
        });
    }

    /// A table with `delay` in force and the lobby of a duel open: client 0
    /// hosts as "Player 1" and client 1 has joined as "Player 2".
    pub fn duel_lobby(seed: u64, delay: DelayModel) -> Table {
        let mut table = Table::new(seed);
        table.network.set_delay(delay);
        let host = table.add();
        let joiner = table.add();
        let invite = table.host(host, "Player 1");
        table.join(joiner, &invite, "Player 2");
        table
    }

    /// Every client says it is ready, the host starts the match, and
    /// everyone is stepped into its first phase.
    pub fn start(&mut self) {
        for client in 0..self.clients.len() {
            self.ok(client, Command::SetReady(true));
        }
        self.until(FRAME_MS, 5_000, "everyone ready", |table| {
            table
                .lobby(0)
                .is_some_and(|(_, lobby)| lobby.seats.iter().all(|seat| seat.ready))
        });
        self.ok(0, Command::StartMatch);
        self.until(FRAME_MS, 5_000, "everyone in the match", |table| {
            (0..table.clients.len()).all(|client| table.phase(client).is_some())
        });
    }

    /// A duel between two sessions, just started with `settings`.
    pub fn duel(seed: u64, delay: DelayModel, settings: MatchSettings) -> Table {
        let mut table = Table::duel_lobby(seed, delay);
        table.set_settings(settings);
        table.start();
        table
    }

    /// As [`Table::duel`], but the match starts from `situation` (section
    /// 13.11), which both sessions are told while they are at the main menu.
    pub fn duel_from(
        seed: u64,
        delay: DelayModel,
        settings: MatchSettings,
        situation: &Situation,
    ) -> Table {
        let mut table = Table::new(seed);
        table.network.set_delay(delay);
        let host = table.add();
        let joiner = table.add();
        table.start_next_match_from(situation);
        let invite = table.host(host, "Player 1");
        table.join(joiner, &invite, "Player 2");
        table.set_settings(settings);
        table.start();
        table
    }

    /// Section 13.11: every client's next match starts from `situation`.
    pub fn start_next_match_from(&mut self, situation: &Situation) {
        for client in &mut self.clients {
            client
                .session
                .start_next_match_from(situation.clone())
                .expect("at the main menu");
        }
    }

    /// The host edits the match settings, if they differ from what a lobby
    /// opens with.
    pub fn set_settings(&mut self, settings: MatchSettings) {
        if self
            .lobby(0)
            .is_some_and(|(_, lobby)| lobby.settings != settings)
        {
            self.ok(0, Command::SetMatchSettings(settings));
            self.until(FRAME_MS, 5_000, "the settings everywhere", |table| {
                (0..table.clients.len()).all(|client| {
                    table
                        .lobby(client)
                        .is_some_and(|(_, l)| l.settings == settings)
                })
            });
        }
    }

    /// The client buys one pack of `kind` and puts it, not rotated, with its
    /// centre `dx` and `dy` in from the top-left corner of its own deploy
    /// zone, which is read from the layout data (section 12.5).
    pub fn buy(&mut self, client: usize, kind: UnitKind, dx: i32, dy: i32) {
        let (layout_id, slot) = self.in_match(client, |view| (view.state.layout, view.local_slot));
        let centre = in_zone(layout_id, slot, dx, dy);
        self.buy_at(client, kind, centre);
    }

    /// The client buys one pack of `kind` and puts it, not rotated, with its
    /// centre `dx` and `dy` in from the bottom-right corner of its own deploy
    /// zone: the corner opposite the one [`Table::buy`] counts from.
    pub fn buy_far(&mut self, client: usize, kind: UnitKind, dx: i32, dy: i32) {
        let (layout_id, slot) = self.in_match(client, |view| (view.state.layout, view.local_slot));
        let centre = in_zone_far(layout_id, slot, dx, dy);
        self.buy_at(client, kind, centre);
    }

    /// The client buys one pack of `kind`, which drops into its deploy zone
    /// (R8.25), then turns it to not rotated and moves it to `centre`: the
    /// edits a player makes to put a bought pack where they want it.
    fn buy_at(&mut self, client: usize, kind: UnitKind, centre: Vec2) {
        self.ok(client, Command::Draft(DraftEdit::Buy { kind }));
        let pack = self.last_draft_pack(client);
        let packs = vec![PackId(pack.first_unit_id.0)];
        if pack.rotated {
            // Turning where it dropped can overlap a neighbour; then move
            // it first and turn it at its spot.
            let turned = self.clients[client]
                .session
                .command(Command::Draft(DraftEdit::Rotate {
                    packs: packs.clone(),
                }));
            if turned.is_err() {
                self.move_draft_pack(client, centre);
                self.ok(client, Command::Draft(DraftEdit::Rotate { packs }));
                assert_eq!(self.last_draft_pack(client).centre, centre);
                return;
            }
        }
        self.move_draft_pack(client, centre);
    }

    /// Moves the client's last bought pack so its centre is `centre`.
    fn move_draft_pack(&mut self, client: usize, centre: Vec2) {
        let pack = self.last_draft_pack(client);
        if pack.centre == centre {
            return;
        }
        let delta = Vec2 {
            x: centre.x - pack.centre.x,
            y: centre.y - pack.centre.y,
        };
        self.ok(
            client,
            Command::Draft(DraftEdit::Move {
                packs: vec![PackId(pack.first_unit_id.0)],
                delta,
            }),
        );
    }

    /// The last pack of the client's draft plan.
    fn last_draft_pack(&self, client: usize) -> sim::PlannedPack {
        self.in_match(client, |view| match &view.phase {
            PhaseView::Build(build) => *build.plan.packs.last().expect("a bought pack"),
            other => panic!("client {client} is not in a build phase: {other:?}"),
        })
    }

    /// Every client that may still lock in does, and everyone is stepped
    /// out of the build phase: into the battle or beyond.
    pub fn lock_in_all(&mut self) {
        let round = self.in_match(0, |view| view.state.round);
        for client in 0..self.clients.len() {
            if self.phase(client) == Some(PhaseName::Build) {
                // A client that is out, or has locked in, is refused.
                let _ = self.clients[client].session.command(Command::LockIn);
            }
        }
        self.until(FRAME_MS, 10_000, "every battle begun", |table| {
            (0..table.clients.len()).all(|client| {
                table.clients[client].frozen
                    || !matches!(
                        table.phase(client),
                        Some(PhaseName::Build | PhaseName::Reveal)
                    )
                    || table.in_match(client, |view| view.state.round) != round
            })
        });
    }

    /// Steps until every client that is not frozen shows a Result screen
    /// whose status is final, or Game over.
    pub fn until_results_final(&mut self, most_ms: u64) {
        self.until(FRAME_MS, most_ms, "every result final", |table| {
            (0..table.clients.len()).all(|client| {
                table.clients[client].frozen
                    || table.end(client).is_some()
                    || table
                        .result(client)
                        .is_some_and(|(confirmation, _)| confirmation != Confirmation::Checking)
            })
        });
    }

    /// Every client presses Continue on its Result screen, and everyone is
    /// stepped to what follows: the next phase or Game over.
    pub fn continue_all(&mut self) {
        let before: Vec<Option<(u32, u8)>> = (0..self.clients.len())
            .map(|client| self.battle_of(client))
            .collect();
        for client in 0..self.clients.len() {
            if self.result(client).is_some() {
                let _ = self.clients[client].session.command(Command::Continue);
            }
        }
        self.until(FRAME_MS, 10_000, "after the Result screen", |table| {
            (0..table.clients.len()).all(|client| {
                table.clients[client].frozen
                    || table.result(client).is_none()
                    || table.battle_of(client) != before[client]
            })
        });
    }

    /// The status of every `round_result` the client wrote, in order.
    pub fn statuses(&self, client: usize) -> Vec<AttemptStatus> {
        self.clients[client]
            .events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::RoundResult { status, .. } => Some(*status),
                _ => None,
            })
            .collect()
    }
}

/// The point `dx` and `dy` in from the top-left corner of the deploy zone of
/// `slot` on `layout_id` (section 12.5).
pub fn in_zone(layout_id: LayoutId, slot: Slot, dx: i32, dy: i32) -> Vec2 {
    let corner = layout(layout_id).seats[usize::from(slot.0)].deploy_zone.min;
    Vec2 {
        x: corner.x + Fx::from_int(dx),
        y: corner.y + Fx::from_int(dy),
    }
}

/// [`in_zone`] on `duel`, for the player in `slot`.
pub fn in_duel_zone(slot: u8, dx: i32, dy: i32) -> Vec2 {
    in_zone(LayoutId::Duel, Slot(slot), dx, dy)
}

/// The point `dx` and `dy` in from the bottom-right corner of the deploy
/// zone of `slot` on `layout_id` (section 12.5).
pub fn in_zone_far(layout_id: LayoutId, slot: Slot, dx: i32, dy: i32) -> Vec2 {
    let corner = layout(layout_id).seats[usize::from(slot.0)].deploy_zone.max;
    Vec2 {
        x: corner.x - Fx::from_int(dx),
        y: corner.y - Fx::from_int(dy),
    }
}

/// A bare end of the in-memory transport: a client or a host that says
/// exactly what the test tells it to, for what a session would never say
/// (R7.3, R7.19) and for reading what a session sends.
pub struct Wire {
    pub transport: MemoryTransport,
    /// The connection to the other end, once there is one.
    pub connection: Option<ConnectionId>,
    /// The messages heard and not yet taken, in order.
    pub heard: Vec<Message>,
    /// Bytes heard that are no message of this protocol version.
    pub strange: Vec<Vec<u8>>,
    /// Why the connection closed, once it has.
    pub closed: Option<CloseReason>,
    /// The `n` of the next `Ping` this end sends.
    next_ping: u32,
}

impl Wire {
    fn new(transport: MemoryTransport, connection: Option<ConnectionId>) -> Wire {
        Wire {
            transport,
            connection,
            heard: Vec::new(),
            strange: Vec::new(),
            closed: None,
            next_ping: 0,
        }
    }

    /// A bare client that connects to `invite`.
    pub fn joiner(network: &MemoryNetwork, invite: &str) -> Wire {
        let mut transport = network.transport();
        let invite = parse_invite(invite).expect("a valid invite");
        let connection = transport.connect(&invite).expect("a connection attempt");
        Wire::new(transport, Some(connection))
    }

    /// A bare host, with its invite text.
    pub fn host(network: &MemoryNetwork) -> (Wire, String) {
        let mut transport = network.transport();
        let invite = transport.start_hosting().expect("hosting in memory");
        (
            Wire::new(transport, None),
            protocol::invite::encode_invite(&invite),
        )
    }

    /// Takes in everything that arrived.
    pub fn poll(&mut self) {
        while let Some(event) = self.transport.poll() {
            match event {
                TransportEvent::Connected { connection, .. } => {
                    self.connection = Some(connection);
                }
                TransportEvent::Message { bytes, .. } => match decode_message(&bytes) {
                    Ok(message) => self.heard.push(message),
                    Err(_) => self.strange.push(bytes),
                },
                TransportEvent::Closed { reason, .. } => self.closed = Some(reason),
                TransportEvent::PathChanged { .. } => {}
            }
        }
    }

    /// Everything heard since the last call, keep-alives left out.
    pub fn take(&mut self) -> Vec<Message> {
        self.poll();
        std::mem::take(&mut self.heard)
            .into_iter()
            .filter(|message| !matches!(message, Message::Ping(_) | Message::Pong(_)))
            .collect()
    }

    /// Everything heard since the last call, keep-alives included.
    pub fn take_all(&mut self) -> Vec<Message> {
        self.poll();
        std::mem::take(&mut self.heard)
    }

    /// Says one message.
    pub fn say(&mut self, message: Message) {
        self.say_bytes(&encode_message(&message));
    }

    /// Sends bytes as one transport message.
    pub fn say_bytes(&mut self, bytes: &[u8]) {
        let connection = self.connection.expect("a connection");
        // After a close the message is lost, as on a network.
        let _ = self.transport.send(connection, bytes);
    }

    /// Closes the connection with `code`.
    pub fn close(&mut self, code: CloseCode) {
        if let Some(connection) = self.connection {
            self.transport.close(connection, code);
        }
    }

    /// The close code the other end closed with, if it closed.
    pub fn closed_with(&mut self) -> Option<u32> {
        self.poll();
        match self.closed {
            Some(CloseReason::Peer { code }) => Some(code),
            _ => None,
        }
    }

    /// Says `Hello` as a client of [`VERSION`] named `name`.
    pub fn hello(&mut self, name: &str) {
        self.say(Message::Hello(wire::Hello {
            from: 255,
            game_version: VERSION.to_string(),
            name: name.to_string(),
            shares: false,
        }));
    }

    /// Says one keep-alive `Ping` from `from`, so that this end does not
    /// count as silent (section 7.6).
    pub fn ping(&mut self, from: u8) {
        let n = self.next_ping;
        self.next_ping += 1;
        self.say(Message::Ping(wire::Ping { from, n }));
    }
}

/// Steps the table by `dt_ms` for `total_ms`, with `wire` saying a `Ping`
/// from `from` at every step, as a client that is alive does.
pub fn run_alive(table: &mut Table, wire: &mut Wire, from: u8, dt_ms: u64, total_ms: u64) {
    let mut left = total_ms;
    while left > 0 {
        let step = dt_ms.min(left);
        wire.ping(from);
        table.step(step);
        left -= step;
    }
}

/// The types of `messages`, in order.
pub fn types(messages: &[Message]) -> Vec<MessageType> {
    messages.iter().map(Message::message_type).collect()
}

/// The first `Phase` in `messages`, as (round, attempt, phase).
pub fn first_phase(messages: &[Message]) -> Option<(u32, u8, PhaseKind)> {
    messages.iter().find_map(|message| match message {
        Message::Phase(phase) => Some((phase.round, phase.attempt, phase.phase)),
        _ => None,
    })
}

/// The `late` and `allowance_ms` of every `player_late` a client wrote
/// about `slot`, in order.
pub fn late_events(table: &Table, client: usize, slot: u8) -> Vec<(bool, u32)> {
    table.clients[client]
        .events
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::PlayerLate {
                player,
                late,
                allowance_ms,
            } if player == Slot(slot) => Some((late, allowance_ms)),
            _ => None,
        })
        .collect()
}

/// The life points of every player as a client's match state holds them,
/// in slot order.
pub fn life_points(table: &Table, client: usize) -> Vec<i32> {
    table.in_match(client, |view| {
        view.state.players.iter().map(|player| player.lp).collect()
    })
}
