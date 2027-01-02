//! The shape of the interface of `session`, fixed against SPECS.md sections
//! 4, 5, 7.5 to 7.7, 10, 12.4, 13.4 and 13.7. These tests call no placeholder: they
//! build values of the interface's plain types, check the numbers the spec
//! gives, and check that the entry points have the signatures the frame loop
//! of section 5.4 needs.

mod api {
    pub use session::*;
}
mod support;

use net::{ConnectError, ConnectionId, HostError, TransportEvent};
use protocol::event::{JoinFailure, LpChange, PhaseName};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchFile, MatchOutcome, OutReason};
use protocol::message::{AiLevel, BattleSpeed, LobbyState, MatchSettings, Seat, SeatKind};
use protocol::report::ReportDigest;
use protocol::{CloseCode, GameEvent, Invite, MatchId, MismatchReport, PathKind, StateDigest};
use session::draft::{DraftEdit, DraftPlan, DraftShown, EditRefusal};
use session::match_flow::BattlePacer;
use session::report::ReportRequest;
use session::view::{
    BanStage, BanView, Banner, BattleView, BuildStage, BuildView, ChatLine, ChatView, Confirmation,
    ConnectionStatus, DamageRow, EscapeOptions, GameOverView, HostingState, JoinState, LobbyView,
    MatchCheck, MatchEnd, MatchView, OnlineView, PackDamage, PhaseView, Place, PlayMode,
    PlayerRoundStatistics, PlayerView, ResultClock, ResultView, RevealedBan, RoundCheck,
    RoundStatistics, RoundSummary, SyncLine, TickDigest, TickFraction, View,
};
use session::{
    Command, CommandOwner, FLOW_CONSTANTS, Output, PresentationEvent, RandomSource, Refusal,
    Session, SessionConfig, StartBlocked, SurrenderBlocked, TransportInput, TransportRequest,
};
use sim::{
    BattleEvent, BattleState, BeaconFault, Fx, LayoutId, LevelFault, MatchState, PackId,
    PlacedPack, PlacementFault, PlannedBeacon, PlannedPack, Rng, RoundOutcome, RoundPlan,
    RoundResult, Slot, TeamId, Tech, TechFault, UnitId, UnitKind, Vec2, WallLayoutId,
};
use support::CountingSource;

// ---------------------------------------------------------------------------
// Values the tests build views from. All of them are plain data of `sim` and
// `protocol`, which is what lets a screen be tested without a working match
// (section 15.6, "Tests first").
// ---------------------------------------------------------------------------

fn match_state() -> MatchState {
    MatchState {
        layout: LayoutId::Duel,
        wall_layout: WallLayoutId::NONE,
        banned: Vec::new(),
        round: 1,
        players: Vec::new(),
        pack_totals: Vec::new(),
        rules: sim::MatchRules::standard(),
        offer: None,
    }
}

fn battle_state() -> BattleState {
    BattleState {
        tick: 0,
        rng: Rng::default(),
        next_projectile_id: 1,
        spawn_count: [0; Slot::COUNT],
        arena_width: Fx::ZERO,
        arena_height: Fx::ZERO,
        walls: Vec::new(),
        players: Vec::new(),
        units: Vec::new(),
        projectiles: Vec::new(),
        delayed_blasts: Vec::new(),
        grounds: Vec::new(),
        fields: Vec::new(),
        spawns: [0; Slot::COUNT],
        longest_battle_ticks: 5_400,
    }
}

fn lobby_state() -> LobbyState {
    LobbyState {
        layout: 0,
        settings: MatchSettings {
            walls: 0,
            draft_ban: false,
            ..MatchSettings::online_start()
        },
        seats: vec![
            Seat {
                slot: 0,
                kind: SeatKind::Person,
                level: AiLevel::Random,
                name: "Player 1".to_string(),
                colour: 1,
                ready: false,
                shares: false,
            },
            Seat {
                slot: 1,
                kind: SeatKind::Empty,
                level: AiLevel::Random,
                name: String::new(),
                colour: 0,
                ready: false,
                shares: false,
            },
        ],
    }
}

fn players() -> Vec<PlayerView<'static>> {
    vec![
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
            name: "",
            colour: 2,
            speed: BattleSpeed::X1,
            wants_rematch: true,
            gone: false,
            points: 0,
            went_out: None,
            shares: false,
        },
    ]
}

fn match_view<'a>(state: &'a MatchState, phase: PhaseView<'a>) -> MatchView<'a> {
    MatchView {
        mode: PlayMode::AgainstAi,
        match_id: MatchId([0; 16]),
        local_slot: Slot(0),
        players: players(),
        state,
        phase,
        escape: EscapeOptions {
            surrender: Ok(()),
            leaving_forfeits: true,
        },
        paused: false,
        last_digest: Some(TickDigest {
            tick: 30,
            digest: StateDigest([0; 16]),
        }),
        last_round: None,
        match_check: None,
        round_robin: None,
    }
}

/// Section 10.7, "Damage this round": two rows of one battle. Player 1's
/// Strikers come from two packs, in purchase order.
fn damage_rows() -> Vec<DamageRow> {
    vec![
        DamageRow {
            owner: Slot(0),
            kind: UnitKind::Striker,
            packs: vec![
                PackDamage {
                    pack: PackId(1),
                    damage_dealt: 900,
                    damage_soaked: 0,
                    kills: 0,
                },
                PackDamage {
                    pack: PackId(9),
                    damage_dealt: 300,
                    damage_soaked: 0,
                    kills: 0,
                },
            ],
        },
        DamageRow {
            owner: Slot(1),
            kind: UnitKind::Chaff,
            packs: vec![PackDamage {
                pack: PackId(0x0100_0001),
                damage_dealt: 450,
                damage_soaked: 0,
                kills: 0,
            }],
        },
    ]
}

// ---------------------------------------------------------------------------
// Section 12.4: the timers and limits of the match flow and the network.
// ---------------------------------------------------------------------------

/// Section 12.4, from "Ban phase" on: the table that lives in `session`.
/// Every value is the table's, in milliseconds where the table gives seconds.
#[test]
fn section_12_4_the_flow_constants_are_the_table_from_ban_phase_on() {
    let c = FLOW_CONSTANTS;
    assert_eq!(c.ban_phase_ms, 30_000, "Ban phase: 30 s");
    assert_eq!(c.show_bans_ms, 2_000, "Showing the revealed bans: 2 s");
    assert_eq!(c.build_phase_ms, 60_000, "Build phase: 60 s");
    assert_eq!(c.result_screen_ms, 10_000, "Result screen: 10 s (Q325)");
    assert_eq!(c.waiting_allowance_ms, 60_000, "Waiting allowance: 60 s");
    assert_eq!(c.late_grace_ms, 5_000, "Grace before late: 5 s");
    assert_eq!(c.keep_alive_ms, 2_000, "Keep-alive interval: 2 s");
    assert_eq!(c.join_timeout_ms, 20_000, "Joining gives up after 20 s");
    assert_eq!(c.hello_timeout_ms, 10_000, "Hello within 10 s");
    assert_eq!(
        c.silence_timeout_ms, 30_000,
        "Silence outside a match: 30 s"
    );
    assert_eq!(c.leave_surrender_wait_ms, 2_000, "Leave match waits 2 s");
    assert_eq!(
        c.battle_speeds,
        [BattleSpeed::X1, BattleSpeed::X2, BattleSpeed::X4],
        "Battle speeds: 1, 2, 4"
    );
    assert_eq!(c.chat_max_chars, 200, "Chat message length: 200");
    assert_eq!(c.chat_rate_messages, 5, "Chat rate limit: 5 messages");
    assert_eq!(c.chat_rate_window_ms, 10_000, "Chat rate limit: in 10 s");
    assert_eq!(c.display_name_max_chars, 24, "Display name length: 24");
    assert_eq!(c.placement_step, 10, "Placement step by keyboard: 10");
    assert_eq!(c.placement_step_fine, 1, "Placement step with Shift: 1");
}

/// Section 4.2 gives the same timers again; the two tables must agree.
#[test]
fn section_4_2_the_timers_of_the_match_flow() {
    assert_eq!(FLOW_CONSTANTS.ban_phase_ms / 1_000, 30);
    assert_eq!(FLOW_CONSTANTS.show_bans_ms / 1_000, 2);
    assert_eq!(FLOW_CONSTANTS.build_phase_ms / 1_000, 60);
    assert_eq!(FLOW_CONSTANTS.result_screen_ms / 1_000, 10);
    assert_eq!(FLOW_CONSTANTS.waiting_allowance_ms / 1_000, 60);
    assert_eq!(FLOW_CONSTANTS.late_grace_ms / 1_000, 5);
}

/// Section 5.4, step 3: at most 8 ticks per frame.
#[test]
fn section_5_4_a_frame_runs_at_most_eight_ticks() {
    assert_eq!(BattlePacer::MAX_TICKS_PER_FRAME, 8);
}

// ---------------------------------------------------------------------------
// Commands: what a player can do in each state (sections 4.1 and 10).
// ---------------------------------------------------------------------------

/// One command of every kind, with the place in the spec that names it.
fn every_command() -> Vec<(Command, &'static str)> {
    vec![
        (
            Command::Host {
                name: "Player 1".to_string(),
            },
            "10.2 Host match",
        ),
        (
            Command::Join {
                invite: "MG1".to_string(),
                name: "Player 2".to_string(),
            },
            "10.2 Connect",
        ),
        (Command::CancelJoin, "10.2 Cancel"),
        (
            Command::PlayAgainstAi {
                name: "Player 1".to_string(),
            },
            "10.2 Play against the AI",
        ),
        (Command::DismissNotice, "10.2 message line"),
        (
            Command::Remember(Box::default()),
            "12.11 remembered match settings",
        ),
        (Command::SetShares(true), "22.1 Share matches"),
        (Command::SetColour(3), "10.3 Team entry"),
        (Command::SetReady(true), "10.3 Ready"),
        (Command::SetName("Wren".to_string()), "10.3 Own name"),
        (
            Command::SetMatchSettings(MatchSettings {
                walls: 6,
                draft_ban: true,
                ..MatchSettings::online_start()
            }),
            "10.3 Match settings",
        ),
        (Command::SetLayout(LayoutId::Ffa4), "16.8 Mode"),
        (Command::StartMatch, "10.3 Start match"),
        (
            Command::AddAi { slot: Slot(1) },
            "16.4 an AI in an empty seat",
        ),
        (Command::RemoveAi { slot: Slot(1) }, "16.4 the AI taken out"),
        (
            Command::SetAiLevel {
                slot: Slot(1),
                level: AiLevel::Hard,
            },
            "10.3 an AI seat's level",
        ),
        (Command::ToggleBan(UnitKind::Sniper), "10.4 toggle a ban"),
        (Command::ConfirmBans, "10.4 Confirm bans"),
        (Command::Draft(DraftEdit::Undo), "10.5 the draft plan"),
        (Command::LockIn, "10.5 Lock in"),
        (Command::SetSpeed(BattleSpeed::X4), "10.6 speed control"),
        (Command::Continue, "10.7 Continue"),
        (Command::SetRematch(true), "10.8 Rematch"),
        (Command::SetPaused(true), "4.1 escape menu against the AI"),
        (Command::Surrender, "10.10 Surrender"),
        (
            Command::Leave,
            "10.3 Leave, 10.10 Leave match, 10.8 Main menu",
        ),
        (Command::SendChat("GG".to_string()), "10.11 send"),
        (
            Command::SetMuted {
                slot: Slot(1),
                muted: true,
            },
            "10.11 Mute",
        ),
    ]
}

/// Sections 4.1 and 10: every action the state table and the screens give a
/// player is a command. The match below has no wildcard, so a command added
/// later must be added to `every_command` too.
#[test]
fn sections_4_1_and_10_every_player_action_is_a_command() {
    let commands = every_command();
    assert_eq!(commands.len(), 28);
    for (command, _named_in) in &commands {
        match command {
            Command::Host { .. }
            | Command::Join { .. }
            | Command::CancelJoin
            | Command::PlayAgainstAi { .. }
            | Command::DismissNotice
            | Command::Remember(_)
            | Command::SetShares(_)
            | Command::SetColour(_)
            | Command::SetReady(_)
            | Command::SetName(_)
            | Command::SetMatchSettings(_)
            | Command::SetLayout(_)
            | Command::StartMatch
            | Command::AddAi { .. }
            | Command::RemoveAi { .. }
            | Command::SetAiLevel { .. }
            | Command::ToggleBan(_)
            | Command::ConfirmBans
            | Command::Draft(_)
            | Command::LockIn
            | Command::SetSpeed(_)
            | Command::Continue
            | Command::SetRematch(_)
            | Command::SetPaused(_)
            | Command::Surrender
            | Command::Leave
            | Command::SendChat(_)
            | Command::SetMuted { .. } => {}
        }
    }
    // No two entries of the list are the same kind of command.
    for (index, (command, named_in)) in commands.iter().enumerate() {
        let first = commands.iter().position(|(other, _)| {
            std::mem::discriminant(other) == std::mem::discriminant(command)
        });
        assert_eq!(first, Some(index), "{named_in} is listed twice");
    }
}

/// Section 15.6, "One package, one place": the draft plan's edits go to the
/// draft module (package 22); hosting, joining and chat exist only online
/// (package 23, sections 7.3 and 7.9); everything else is the match a player
/// can also play against the AI (package 21, section 4).
#[test]
fn section_15_6_each_command_is_routed_to_the_module_that_owns_it() {
    for (command, named_in) in every_command() {
        let expected = match &command {
            Command::Draft(_) => CommandOwner::Draft,
            Command::Host { .. }
            | Command::Join { .. }
            | Command::CancelJoin
            // Section 10.2: the notice it clears is left by a session that
            // failed or closed, so it is the network side's.
            | Command::DismissNotice
            | Command::SendChat(_)
            | Command::SetMuted { .. } => CommandOwner::Online,
            _ => CommandOwner::Match,
        };
        assert_eq!(command.owner(), expected, "{named_in}");
    }
}

/// R8.25 and section 10.5: buy (the pack drops into the deploy zone, so a
/// buy names only the kind), move one pack or several together, rotate,
/// sell, buy a tech, undo.
#[test]
fn r8_25_the_draft_edits() {
    let edits = [
        DraftEdit::Buy {
            kind: UnitKind::Striker,
        },
        DraftEdit::Move {
            packs: vec![PackId(1), PackId(6)],
            delta: Vec2::ZERO,
        },
        DraftEdit::Rotate {
            packs: vec![PackId(1)],
        },
        DraftEdit::Refund {
            packs: vec![PackId(1)],
        },
        DraftEdit::BuyTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        },
        DraftEdit::BuyLevel { pack: PackId(1) },
        DraftEdit::RefundTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        },
        DraftEdit::TakeBackLevel { pack: PackId(1) },
        // R20.8: taking a card with its whole choice, marking Skip, and
        // leaving nothing chosen.
        DraftEdit::TakeCard {
            position: 1,
            kind: Some(UnitKind::Striker),
            tech: Some(Tech::RangeBoost),
            pack: Some(PackId(1)),
        },
        DraftEdit::SkipCard,
        DraftEdit::ClearCard,
        // R20.24, R20.25: selling one pack, and the beacon.
        DraftEdit::Sell { pack: PackId(1) },
        DraftEdit::DrawBeacon {
            beacon: PlannedBeacon {
                centre: Vec2::ZERO,
                bend: Vec2::ZERO,
                end: Vec2::ZERO,
            },
        },
        DraftEdit::RemoveBeacon,
        DraftEdit::Undo,
    ];
    for edit in &edits {
        match edit {
            DraftEdit::Buy { .. }
            | DraftEdit::Move { .. }
            | DraftEdit::Rotate { .. }
            | DraftEdit::Refund { .. }
            | DraftEdit::BuyTech { .. }
            | DraftEdit::BuyLevel { .. }
            | DraftEdit::RefundTech { .. }
            | DraftEdit::TakeBackLevel { .. }
            | DraftEdit::TakeCard { .. }
            | DraftEdit::SkipCard
            | DraftEdit::ClearCard
            | DraftEdit::Sell { .. }
            | DraftEdit::DrawBeacon { .. }
            | DraftEdit::RemoveBeacon
            | DraftEdit::Undo => {}
        }
    }
    assert_eq!(edits.len(), 15);
}

/// Section 10.5: each reason the Build screen shows for a refused edit has a
/// value, so the screen can say why (R8.25): the three of "Cannot buy". A
/// move or rotation that is not valid is the exception: the dragged packs
/// turn to the warning colour and carry a cross, without a sentence. No
/// value says "You need a pack of this kind" or refuses a sale for a tech's
/// sake any more (Q126, Q151).
#[test]
fn section_10_5_every_reason_for_a_refused_edit_has_a_value() {
    let reasons = [
        (EditRefusal::NotEnoughGold, "Not enough gold"),
        (EditRefusal::PackLimit, "3 packs already bought this round"),
        (EditRefusal::NoRoom, "No room in the deploy zone"),
        // Not shown as a sentence. The three placement faults stay apart for
        // the rules and the tests; the screen shows all of them alike.
        (
            EditRefusal::Placement(PlacementFault::OverlapsPack),
            "warning colour and a cross: it overlaps another pack",
        ),
        (
            EditRefusal::Placement(PlacementFault::OverlapsWall),
            "warning colour and a cross: it overlaps a wall's blocked rectangle",
        ),
        (
            EditRefusal::Placement(PlacementFault::OutsideDeployZone),
            "warning colour and a cross: a move that leaves the deploy zone",
        ),
        // Not shown as a sentence either: the tech card reads "Owned", a
        // tech of another kind is on no card, a banned kind is absent from
        // the shop, and Undo is disabled.
        (EditRefusal::Tech(TechFault::AlreadyOwned), "Owned"),
        (
            EditRefusal::Tech(TechFault::NotForKind),
            "not a tech of that kind",
        ),
        // R17.10: the info box says "Not enough XP"; it offers no level for
        // a pack that is not the player's own of an earlier round.
        (EditRefusal::Level(LevelFault::NotEnoughXp), "Not enough XP"),
        (
            EditRefusal::Level(LevelFault::NoSuchPack),
            "no pack of an earlier round",
        ),
        (EditRefusal::KindBanned, "absent from the shop (R8.29)"),
        // R8.25: nothing is said; a right click or `build.refund` on a tile or
        // Level up with no purchase of this build phase does nothing.
        (
            EditRefusal::NothingToRefund,
            "no tech or level of this build phase to sell",
        ),
        // R20.8: the offer panel says why a card cannot be taken (section
        // 20.10); an edit that would change nothing says nothing.
        (EditRefusal::Card, "the card cannot be taken"),
        (EditRefusal::NoCardTaken, "nothing to change"),
        (EditRefusal::NothingToUndo, "Undo with no step left"),
        (
            EditRefusal::NoOwnPack,
            "no pack the edit can change is named",
        ),
        // R20.23 to R20.25: package 71 gives them their looks (section
        // 20.10).
        (EditRefusal::NoSellLeft, "no sell left this round"),
        (EditRefusal::NoMoveLeft, "no move left this round"),
        (EditRefusal::Beacon(BeaconFault::NoCard), "no beacon"),
        (
            EditRefusal::Beacon(BeaconFault::MeetsWall),
            "the path meets a wall",
        ),
        (EditRefusal::NoBeacon, "no beacon drawn"),
    ];
    for (index, (reason, text)) in reasons.iter().enumerate() {
        let first = reasons.iter().position(|(other, _)| other == reason);
        assert_eq!(first, Some(index), "{text} shares a value with another");
        // Every reason there is, so that one taken away or added is seen
        // here.
        match reason {
            EditRefusal::NotEnoughGold
            | EditRefusal::PackLimit
            | EditRefusal::KindBanned
            | EditRefusal::NoRoom
            | EditRefusal::Placement(_)
            | EditRefusal::Tech(TechFault::NotForKind | TechFault::AlreadyOwned)
            | EditRefusal::Level(LevelFault::NotEnoughXp | LevelFault::NoSuchPack)
            | EditRefusal::NothingToRefund
            | EditRefusal::Card
            | EditRefusal::NoCardTaken
            | EditRefusal::NothingToUndo
            | EditRefusal::NoOwnPack
            | EditRefusal::NoSellLeft
            | EditRefusal::NoMoveLeft
            | EditRefusal::Beacon(_)
            | EditRefusal::NoBeacon => {}
        }
    }
    assert_eq!(reasons.len(), 21);
}

/// Sections 10.3, 10.4 and 10.10 and R7.21: the reasons outside the draft.
#[test]
fn the_reasons_for_a_refused_command() {
    let refusals = [
        Refusal::NotNow,
        Refusal::Draft(EditRefusal::NotEnoughGold),
        // 10.4: "You can ban 2".
        Refusal::BanLimit,
        // 10.3: a swatch another player holds is marked "taken".
        Refusal::ColourTaken,
        // 10.3: "Waiting for all seats to be filled".
        Refusal::Start(StartBlocked::SeatsNotFilled),
        // 10.3: "Waiting for all players to be ready".
        Refusal::Start(StartBlocked::NotAllReady),
        // 10.10: "The round is being confirmed".
        Refusal::Surrender(SurrenderBlocked::RoundBeingConfirmed),
        // R7.21: "The other player has left".
        Refusal::Surrender(SurrenderBlocked::OtherPlayerLeft),
    ];
    for (index, refusal) in refusals.iter().enumerate() {
        let first = refusals.iter().position(|other| other == refusal);
        assert_eq!(first, Some(index), "{refusal:?} is listed twice");
    }
}

// ---------------------------------------------------------------------------
// The frame loop of section 5.4: what goes in and what comes out.
// ---------------------------------------------------------------------------

/// Section 5.4, step 2: "transport requests (start hosting, connect, send,
/// close)": the four operations of section 5.2 that are not polling.
#[test]
fn section_5_4_the_transport_requests() {
    let invite = Invite {
        endpoint_id: [0; 32],
        relay: None,
    };
    let requests = [
        TransportRequest::StartHosting,
        TransportRequest::Connect { invite },
        TransportRequest::Send {
            connection: ConnectionId(1),
            bytes: vec![0x4D, 0x47, 0x44, 0x31],
        },
        TransportRequest::Close {
            connection: ConnectionId(1),
            code: CloseCode::Normal,
        },
    ];
    for request in &requests {
        match request {
            TransportRequest::StartHosting
            | TransportRequest::Connect { .. }
            | TransportRequest::Send { .. }
            | TransportRequest::Close { .. } => {}
        }
    }
    assert_eq!(requests.len(), 4);
}

/// Section 5.4, step 2: `game` polls the transport and passes its events in
/// with the update; the two operations that answer at once (section 5.2:
/// start hosting returns the invite's contents, connect returns the
/// connection) are passed in the same way.
#[test]
fn section_5_4_what_game_passes_in_with_the_update() {
    let inputs = [
        TransportInput::HostingStarted(Ok(Invite {
            endpoint_id: [0; 32],
            relay: None,
        })),
        TransportInput::HostingStarted(Err(HostError::Unavailable)),
        TransportInput::ConnectStarted(Ok(ConnectionId(7))),
        TransportInput::ConnectStarted(Err(ConnectError::RelayRefused)),
        TransportInput::Event(TransportEvent::Connected {
            connection: ConnectionId(7),
            path: PathKind::Direct,
        }),
    ];
    for input in &inputs {
        match input {
            TransportInput::HostingStarted(_)
            | TransportInput::ConnectStarted(_)
            | TransportInput::Event(_) => {}
        }
    }
}

/// Section 5.4, step 2: an update returns transport requests, game events,
/// match-file contents with the seats whose names a shared copy keeps
/// (R22.4), a request for a mismatch report when one is due, and
/// presentation events. An update in which nothing happened returns nothing.
#[test]
fn section_5_4_what_an_update_returns() {
    let Output {
        transport,
        game_events,
        match_files,
        shared_names,
        report_requests,
        presentation,
        ticks_run,
    } = Output::default();
    let _: &Vec<TransportRequest> = &transport;
    let _: &Vec<GameEvent> = &game_events;
    let _: &Vec<MatchFile> = &match_files;
    let _: &Vec<Vec<u8>> = &shared_names;
    let _: &Vec<ReportRequest> = &report_requests;
    let _: &Vec<PresentationEvent> = &presentation;
    assert!(transport.is_empty());
    assert!(game_events.is_empty());
    assert!(match_files.is_empty());
    assert!(shared_names.is_empty());
    assert!(report_requests.is_empty());
    assert!(presentation.is_empty());
    assert_eq!(ticks_run, 0);
}

/// Section 15.6, "Events of the tick": the presentation events of R6.6 are
/// passed on unchanged.
#[test]
fn r6_6_a_tick_event_is_passed_on_unchanged() {
    let event = BattleEvent::BarrierBroken { unit: UnitId(5) };
    let PresentationEvent::Battle(passed_on) = PresentationEvent::Battle(event) else {
        panic!("a battle event did not stay a battle event");
    };
    assert_eq!(passed_on, event);
    // Section 10.12, "Start": the camera is placed when a match starts.
    assert_ne!(
        PresentationEvent::MatchStarted,
        PresentationEvent::Battle(event)
    );
}

/// R5.3: the random source is a source of bytes that is handed in: 16 for a
/// match ID, 32 for a nonce.
#[test]
fn r5_3_the_random_source_is_handed_in_as_a_source_of_bytes() {
    let mut source: Box<dyn RandomSource> = Box::new(CountingSource(0));
    let mut match_id = [0u8; 16];
    source.fill(&mut match_id);
    let mut nonce = [0u8; 32];
    source.fill(&mut nonce);
    assert_eq!(match_id[15], 15);
    assert_eq!(nonce[0], 16);
    assert_eq!(nonce[31], 47);
}

/// Section 5.1: a session is made from its settings and a random source, and
/// starts with no lobby and no match.
#[test]
fn a_session_is_constructed_from_its_configuration_and_a_random_source() {
    let config = SessionConfig {
        game_version: env!("CARGO_PKG_VERSION").to_string(),
        corrupt_tick: None,
    };
    let _session: Session = Session::new(config, Box::new(CountingSource(0)));
}

/// R5.3 and section 5.4: the entry points `game` calls. `update` takes the
/// time since the program started in milliseconds and what arrived; commands
/// are answered at once; the view borrows from the session.
#[test]
fn r5_3_the_entry_points_take_time_from_outside() {
    let _new: fn(SessionConfig, Box<dyn RandomSource>) -> Session = Session::new;
    let _update: fn(&mut Session, u64, Vec<TransportInput>) -> Output = Session::update;
    let _command: fn(&mut Session, Command) -> Result<(), Refusal> = Session::command;
    let _view: for<'a> fn(&'a Session) -> View<'a> = Session::view;
}

// ---------------------------------------------------------------------------
// The view (sections 4.1, 5.4 and 10).
// ---------------------------------------------------------------------------

/// Section 4.1: every state of the state machine has a place in the view,
/// named as the event log names it (section 13.2). The wait for plans, the
/// Reveal state, is the Build view with its controls disabled.
#[test]
fn section_4_1_every_state_of_the_state_machine_has_a_view() {
    let state = match_state();
    let battle = battle_state();
    let plan = RoundPlan::default();
    let result = RoundResult {
        outcome: RoundOutcome::Draw,
        winner_team: None,
        lp_losses: Vec::new(),
    };
    let picks = [UnitKind::Sniper];

    let ban = PhaseView::Ban(BanView {
        timer_left_ms: Some(30_000),
        picks: &picks,
        stage: BanStage::Choosing,
    });
    let build = |stage, timer_left_ms| {
        PhaseView::Build(BuildView {
            round: 1,
            timer_left_ms,
            stage,
            plan: &plan,
            skip_clicked: false,
            own_sold: 0,
            can_undo: false,
            sells_left: 1,
            moves_left: 0,
            planning: None,
        })
    };
    let fight = PhaseView::Battle(BattleView {
        round: 1,
        attempt: 0,
        battle: &battle,
        previous_positions: &[],
        tick_fraction: TickFraction {
            numerator: 0,
            denominator: 1,
        },
        speed_in_use: BattleSpeed::X1,
    });
    let rows = damage_rows();
    let outcome = PhaseView::Result(ResultView {
        round: 1,
        attempt: 0,
        battle: &battle,
        result: &result,
        lp: &[],
        points: None,
        confirmation: Confirmation::ComputedLocally,
        damage: Some(&rows),
        spent: &[],
        clock: ResultClock::Running { left_ms: 4_000 },
    });
    let over = PhaseView::GameOver(GameOverView {
        end: MatchEnd {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(0)),
            reason: FileEndReason::LifePoints,
            out_slot: None,
            out_reason: OutReason::None,
            round: 3,
        },
        rounds: &[],
        statistics: &[],
        rematch_available: true,
        placings: &[],
    });

    assert_eq!(ban.name(), PhaseName::Ban);
    assert_eq!(
        build(BuildStage::Planning, Some(60_000)).name(),
        PhaseName::Build
    );
    assert_eq!(
        build(BuildStage::LockedIn, Some(12_000)).name(),
        PhaseName::Build
    );
    assert_eq!(
        build(BuildStage::WaitingForPlans, None).name(),
        PhaseName::Reveal
    );
    assert_eq!(fight.name(), PhaseName::Battle);
    assert_eq!(outcome.name(), PhaseName::Result);
    assert_eq!(over.name(), PhaseName::GameOver);

    // A match view holds any of them; the lobby and "no session" are the two
    // places outside a match.
    let in_match = Place::Match(match_view(&state, fight));
    let lobby = lobby_state();
    let in_lobby = Place::Lobby(LobbyView {
        mode: PlayMode::Online,
        local_slot: Slot(0),
        lobby: &lobby,
        start: Err(StartBlocked::SeatsNotFilled),
    });
    for place in [Place::Menu, in_lobby, in_match] {
        match place {
            Place::Menu | Place::Lobby(_) | Place::Match(_) => {}
        }
    }
}

/// Section 5.4, "The local player": only `session` knows the local slot, and
/// the presentation asks it through the view, in the lobby and in a match.
#[test]
fn section_5_4_the_view_names_the_local_slot() {
    let lobby = lobby_state();
    let in_lobby = LobbyView {
        mode: PlayMode::AgainstAi,
        local_slot: Slot(0),
        lobby: &lobby,
        start: Ok(()),
    };
    assert_eq!(in_lobby.local_slot, Slot(0));

    let state = match_state();
    let picks = [];
    let in_match = match_view(
        &state,
        PhaseView::Ban(BanView {
            timer_left_ms: Some(30_000),
            picks: &picks,
            stage: BanStage::Confirmed,
        }),
    );
    assert_eq!(in_match.local_slot, Slot(0));
}

/// Section 10.1: one lobby, one escape menu and one end screen serve every
/// way of playing; sections 4.3, 13.3 and 13.7 name the ways.
#[test]
fn the_ways_of_playing() {
    for mode in [
        PlayMode::Online,
        PlayMode::AgainstAi,
        PlayMode::Replay,
        PlayMode::Sandbox,
    ] {
        match mode {
            PlayMode::Online | PlayMode::AgainstAi | PlayMode::Replay | PlayMode::Sandbox => {}
        }
    }
}

/// Section 10.4: choosing, confirmed, revealed with each player's bans.
#[test]
fn section_10_4_the_states_of_the_ban_phase() {
    let revealed = [RevealedBan {
        slot: Slot(1),
        kind: UnitKind::Artillery,
    }];
    for stage in [
        BanStage::Choosing,
        BanStage::Confirmed,
        BanStage::Revealed(&revealed),
    ] {
        match stage {
            BanStage::Choosing | BanStage::Confirmed | BanStage::Revealed(_) => {}
        }
    }
}

/// Section 10.7, "States of the status line" (UI6, HR3): checking, verified,
/// not verified, not confirmed, and against the AI; and the three states of
/// the screen's clock (R7.22). "Verified, and against the AI: nothing is
/// shown"; the other three each have their words, and not verified and not
/// confirmed a warning icon.
#[test]
fn section_10_7_the_states_of_the_status_line() {
    let states = [
        (
            Confirmation::Checking,
            Some("Checking with the other player..."),
        ),
        (Confirmation::Verified, None),
        (
            Confirmation::NotVerified,
            Some("The two games computed different results. ..."),
        ),
        (
            Confirmation::NotConfirmed,
            Some("The other player disconnected before confirming."),
        ),
        (Confirmation::ComputedLocally, None),
    ];
    for (state, line) in states {
        let silent = match state {
            Confirmation::Checking | Confirmation::NotVerified | Confirmation::NotConfirmed => {
                false
            }
            Confirmation::Verified | Confirmation::ComputedLocally => true,
        };
        assert_eq!(line.is_none(), silent, "{state:?}");
    }
    for clock in [
        ResultClock::NotStarted,
        ResultClock::Running { left_ms: 3_000 },
        ResultClock::WaitingForHost,
    ] {
        match clock {
            ResultClock::NotStarted | ResultClock::Running { .. } | ResultClock::WaitingForHost => {
            }
        }
    }
}

/// Section 10.7: each player's line shows LP before and after; section 10.8:
/// the table of rounds with each round's winner, and each round's status,
/// from which the screen names the rounds that were not verified or not
/// confirmed, and says nothing when every round was verified.
#[test]
fn sections_10_7_and_10_8_the_lines_of_the_result_screens() {
    let line = LpChange {
        player: Slot(1),
        before: 3_000,
        after: 2_868,
    };
    assert_eq!(line.before - line.after, 132);
    let rounds = [
        RoundSummary {
            round: 1,
            outcome: Some(RoundOutcome::Win),
            winner_team: Some(TeamId(0)),
            status: AttemptStatus::Verified,
        },
        RoundSummary {
            round: 2,
            outcome: Some(RoundOutcome::Win),
            winner_team: Some(TeamId(1)),
            status: AttemptStatus::NotConfirmed,
        },
    ];
    let named: Vec<u32> = rounds
        .iter()
        .filter(|round| round.status != AttemptStatus::Verified)
        .map(|round| round.round)
        .collect();
    assert_eq!(named, [2]);
}

/// Section 10.7, "Damage this round" (UI10): one row for each unit kind each
/// player fielded, with the owner and the kind; a row's bar is divided into
/// one segment per pack of that kind, in purchase order; the number beside
/// the bar is the row's total. The chart "is not shown when the round is not
/// verified or not confirmed, because those statistics are discarded".
#[test]
fn section_10_7_the_damage_of_a_round_by_kind_owner_and_pack() {
    let rows = damage_rows();
    assert_eq!(rows[0].owner, Slot(0));
    assert_eq!(rows[0].kind, UnitKind::Striker);
    assert_eq!(
        rows[0]
            .packs
            .iter()
            .map(|part| part.pack)
            .collect::<Vec<_>>(),
        [PackId(1), PackId(9)],
        "segments in purchase order"
    );
    assert_eq!(rows[0].total(), 1_200);
    assert_eq!(rows[1].total(), 450);
    // Ranked by the damage the kind dealt, highest first.
    assert!(rows[0].total() >= rows[1].total());

    let battle = battle_state();
    let result = RoundResult {
        outcome: RoundOutcome::Draw,
        winner_team: None,
        lp_losses: Vec::new(),
    };
    let screen = |confirmation, damage| ResultView {
        round: 2,
        attempt: 0,
        battle: &battle,
        result: &result,
        lp: &[],
        points: None,
        confirmation,
        damage,
        spent: &[],
        clock: ResultClock::NotStarted,
    };
    assert!(screen(Confirmation::Verified, Some(&rows)).damage.is_some());
    assert!(screen(Confirmation::NotVerified, None).damage.is_none());
    assert!(screen(Confirmation::NotConfirmed, None).damage.is_none());
}

/// Section 10.8, "Match statistics" (UI11): per round and player, the army
/// value at the start of the round's battle and the gold spent on techs up
/// to and including that round (the tech share is that gold as a percentage
/// of that gold plus the army value); and the damage each kind dealt in the
/// round. "A round that did not count has no statistics and shows as a gap."
#[test]
fn section_10_8_the_match_statistics_by_round() {
    let standing = |slot, army_value, tech_gold| PlayerRoundStatistics {
        slot: Slot(slot),
        army_value,
        unit_gold: army_value,
        tech_gold,
        level_gold: 0,
        card_gold: 0,
        gold_from_cards: 0,
    };
    let statistics = [
        RoundStatistics {
            round: 1,
            players: vec![standing(0, 200, 0), standing(1, 200, 0)],
            damage: Some(damage_rows()),
        },
        RoundStatistics {
            round: 2,
            players: vec![standing(0, 400, 200), standing(1, 600, 0)],
            // Not verified or not confirmed: the round did not count.
            damage: None,
        },
    ];
    // Tech share of player 1 in round 2: 200 of 200 + 400, a third.
    let player = statistics[1].players[0];
    assert_eq!(
        player.tech_gold * 100 / (player.tech_gold + player.army_value),
        33
    );
    // Damage by unit kind: the kind's damage in a round is its row's total.
    let strikers = statistics[0].damage.as_ref().and_then(|rows| {
        rows.iter()
            .find(|row| row.owner == Slot(0) && row.kind == UnitKind::Striker)
    });
    assert_eq!(strikers.map(DamageRow::total), Some(1_200));
    assert!(statistics[1].damage.is_none(), "a gap");

    let over = GameOverView {
        end: MatchEnd {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(0)),
            reason: FileEndReason::Forfeit,
            out_slot: Some(Slot(1)),
            out_reason: OutReason::ConnectionLost,
            round: 2,
        },
        rounds: &[],
        statistics: &statistics,
        rematch_available: false,
        placings: &[],
    };
    assert_eq!(over.statistics.len(), 2);
}

/// Section 13.7, "Overlay": "the status (verified, not verified, not
/// confirmed) and result code of the last finished round and of the match".
/// They are in the view of the match, not in the views of the result
/// screens, which show neither (R6.27, section 7.5).
#[test]
fn section_13_7_the_status_and_result_code_for_the_debug_overlay() {
    let state = match_state();
    let picks = [];
    let mut view = match_view(
        &state,
        PhaseView::Ban(BanView {
            timer_left_ms: Some(30_000),
            picks: &picks,
            stage: BanStage::Choosing,
        }),
    );
    // Before any battle has finished there is nothing to show.
    assert_eq!(view.last_round, None);
    assert_eq!(view.match_check, None);

    let digest = StateDigest([0x9F; 16]);
    view.last_round = Some(RoundCheck {
        round: 2,
        attempt: 1,
        status: AttemptStatus::Verified,
        digest,
    });
    view.match_check = Some(MatchCheck {
        status: AttemptStatus::Verified,
        digest,
    });
    for status in [
        AttemptStatus::Verified,
        AttemptStatus::NotVerified,
        AttemptStatus::NotConfirmed,
    ] {
        let check = MatchCheck { status, digest };
        assert_eq!(check.digest, digest, "{status:?}");
    }
}

/// Section 10.5: "above each pack's box a label ... with the pack's name and
/// the round it was bought, as "Strikers · R2"". The view carries both parts
/// for every pack: a pack of an earlier round has its round in the match
/// state (R8.17); a pack of the draft was bought in the round being planned.
/// The same view says which packs are marked as movable: the draft's, while
/// the player is planning.
#[test]
fn section_10_5_the_view_has_each_packs_kind_and_round() {
    let earlier = PlacedPack {
        kind: UnitKind::Striker,
        centre: Vec2::ZERO,
        rotated: true,
        first_unit_id: UnitId(1),
        round: 2,
        level: 1,
        xp: 0,
        paid: sim::data::pack(UnitKind::Striker).cost,
    };
    assert_eq!((earlier.kind, earlier.round), (UnitKind::Striker, 2));

    let plan = RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Chaff as u8,
            centre: Vec2::ZERO,
            rotated: true,
            first_unit_id: UnitId(7),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let build = BuildView {
        round: 3,
        timer_left_ms: Some(60_000),
        stage: BuildStage::Planning,
        plan: &plan,
        skip_clicked: false,
        own_sold: 0,
        can_undo: true,
        sells_left: 1,
        moves_left: 0,
        planning: None,
    };
    let labels: Vec<(Option<UnitKind>, u32)> = build
        .plan
        .packs
        .iter()
        .map(|pack| (UnitKind::from_number(pack.kind), build.round))
        .collect();
    assert_eq!(labels, [(Some(UnitKind::Chaff), 3)]);
    assert_eq!(build.stage, BuildStage::Planning);
}

/// Section 7.5, "The sync line", and section 10.1, "Banner".
#[test]
fn sections_7_5_and_10_1_the_sync_line_and_the_banner() {
    for line in [
        SyncLine::InSync { tick: 120 },
        SyncLine::WaitingForCheck,
        SyncLine::ResultsDiffer,
    ] {
        match line {
            SyncLine::InSync { .. } | SyncLine::WaitingForCheck | SyncLine::ResultsDiffer => {}
        }
    }
    for banner in [
        Banner::WaitingForOthers,
        Banner::WaitingFor {
            slot: Slot(1),
            allowance_left_ms: 43_000,
        },
        Banner::Disconnected { slot: Slot(1) },
        Banner::ConnectionLost,
    ] {
        match banner {
            Banner::WaitingForOthers
            | Banner::WaitingFor { .. }
            | Banner::Disconnected { .. }
            | Banner::ConnectionLost => {}
        }
    }
}

/// Section 4.3: against the AI there is no network session, so the online
/// part of the view is empty: nothing hosted or joined, no invite, no chat,
/// no banner, no sync line, no connection.
#[test]
fn section_4_3_the_online_part_of_the_view_is_empty_without_a_network() {
    let online = OnlineView::default();
    assert_eq!(online.hosting, HostingState::Idle);
    assert_eq!(online.joining, JoinState::Idle);
    assert_eq!(online.notice, None);
    assert_eq!(online.invite, None);
    assert!(online.chat.is_none());
    assert_eq!(online.banner, None);
    assert_eq!(online.sync, None);
    assert!(online.connections.is_empty());

    let _whole = View {
        place: Place::Menu,
        online,
    };
}

/// Sections 7.3 and 10.2: the states of hosting and joining, with the failure
/// the Join panel or the main menu shows; sections 10.11 and 13.7: chat lines
/// with their sender, mutes, and a connection's path and round trip.
#[test]
fn the_online_part_of_the_view_when_there_is_a_network() {
    let lines = [ChatLine {
        from: Slot(1),
        text: "Good Luck!".to_string(),
        at_ms: 12_000,
    }];
    // Section 10.11: the Mute button of a muted player "stays drawn pressed
    // in": the view says, per player, whether they are muted.
    let mut muted = [false; Slot::COUNT];
    muted[1] = true;
    let chat = ChatView {
        lines: &lines,
        muted,
    };
    assert!(chat.muted[1] && !chat.muted[0]);
    let online = OnlineView {
        hosting: HostingState::Failed,
        joining: JoinState::Failed {
            failure: JoinFailure::Version,
            host_version: Some("0.3.0"),
        },
        notice: Some(JoinFailure::Closed),
        invite: Some("mg1"),
        chat: Some(ChatView {
            lines: &lines,
            muted: [false; Slot::COUNT],
        }),
        banner: Some(Banner::ConnectionLost),
        waiting_for: [false; Slot::COUNT],
        locked_in: [false; Slot::COUNT],
        sync: Some(SyncLine::ResultsDiffer),
        connections: vec![ConnectionStatus {
            slot: Slot(0),
            path: PathKind::Relay,
            round_trip_ms: Some(80),
        }],
    };
    for hosting in [
        HostingState::Idle,
        HostingState::Starting,
        HostingState::Failed,
    ] {
        match hosting {
            HostingState::Idle | HostingState::Starting | HostingState::Failed => {}
        }
    }
    for joining in [JoinState::Idle, JoinState::Connecting, online.joining] {
        match joining {
            JoinState::Idle | JoinState::Connecting | JoinState::Failed { .. } => {}
        }
    }
}

/// Section 13.5: `mech-harness play --builder A --builder B` plays "an
/// offline match between two AI players", slot 0 at level A and slot 1 at
/// level B (R19.1).
#[test]
fn section_13_5_a_match_between_two_ai_seats_can_be_started() {
    let _start: fn(&mut Session, [AiLevel; 2]) -> Result<(), Refusal> =
        Session::start_ai_only_match;
    let levels = [AiLevel::Easy, AiLevel::Hard];
    assert_ne!(levels[0], levels[1]);
}

// ---------------------------------------------------------------------------
// The draft plan (package 22) and the report re-run (package 24).
// ---------------------------------------------------------------------------

/// Section 15.6: the Build screen runs the draft plan's edits. The functions
/// it calls work on `sim` values, so a test needs no working match.
#[test]
fn the_draft_plan_works_on_sim_values() {
    let _new: fn(Slot) -> DraftPlan = DraftPlan::new;
    let _plan: for<'a> fn(&'a DraftPlan) -> &'a RoundPlan = DraftPlan::plan;
    // R20.8: the draft with its memory of Skip, which a plan alone does
    // not hold.
    let _shown: for<'a> fn(&'a DraftPlan) -> DraftShown<'a> = DraftPlan::shown;
    let _can_undo: fn(&DraftPlan) -> bool = DraftPlan::can_undo;
    let _apply: fn(&mut DraftPlan, &MatchState, &DraftEdit) -> Result<(), EditRefusal> =
        DraftPlan::apply;
    let _check: fn(&MatchState, Slot, DraftShown<'_>, &DraftEdit) -> Result<(), EditRefusal> =
        |state, slot, draft, edit| session::draft::check_edit(state, slot, draft, edit);
    let _gold: fn(&MatchState, Slot, DraftShown<'_>) -> u32 =
        |state, slot, draft| session::draft::gold_left(state, slot, draft);
    // R8.25: what the sale of a tech or a level taken back would give back.
    let _back: fn(&MatchState, Slot, DraftShown<'_>, &DraftEdit) -> Option<u32> =
        |state, slot, draft, edit| session::draft::gold_back(state, slot, draft, edit);
    // Section 10.5, "Cannot buy": the reason a faded shop item gives, the
    // room in the deploy zone included.
    let _can_buy: fn(&MatchState, Slot, DraftShown<'_>, UnitKind) -> Result<(), EditRefusal> =
        |state, slot, draft, kind| session::draft::can_buy(state, slot, draft, kind);

    // Section 10.5, "Buying": a buy names the kind alone, and the pack
    // drops at the centre of the deploy zone, lying across its owner's
    // screen. There is no placement ghost to ask about.
    let mut state = sim::rules::new_match(sim::LayoutId::Duel, sim::WallLayoutId::NONE);
    sim::rules::begin_round(&mut state);
    let mut draft = DraftPlan::new(Slot(1));
    let buy = DraftEdit::Buy {
        kind: UnitKind::Sniper,
    };
    assert_eq!(
        session::draft::can_buy(&state, Slot(1), draft.plan(), UnitKind::Sniper),
        Ok(())
    );
    assert_eq!(draft.apply(&state, &buy), Ok(()));
    let dropped = draft.plan().packs[0];
    let centre_of_the_zone = Vec2 {
        x: sim::Fx::from_int(1_500),
        y: sim::Fx::from_int(1_750),
    };
    assert_eq!(
        (dropped.centre, dropped.rotated),
        (centre_of_the_zone, true)
    );
    assert!(draft.can_undo());
    assert_eq!(draft.apply(&state, &DraftEdit::Undo), Ok(()));
    assert_eq!(
        draft.apply(&state, &DraftEdit::Undo),
        Err(EditRefusal::NothingToUndo)
    );
}

/// Section 13.4: the re-run is a function that takes the round's recorded
/// inputs and the digests seen and returns the report; section 5.3: `game`
/// calls it on a worker thread, which works on its own copy of the inputs.
#[test]
fn section_13_4_the_report_rerun_is_a_function_of_the_recorded_inputs() {
    fn its_own_copy_on_another_thread<T: Clone + Send + 'static>() {}
    its_own_copy_on_another_thread::<ReportRequest>();

    let _rerun: fn(&ReportRequest) -> MismatchReport = session::report::rerun;

    fn request(match_file: MatchFile, digests: Vec<ReportDigest>) -> ReportRequest {
        ReportRequest {
            match_file,
            round: 2,
            attempt: 0,
            board: 0,
            pairs: Vec::new(),
            out: Vec::new(),
            player: Slot(1),
            digests,
            corrupt_tick: Some(60),
        }
    }
    let _request: fn(MatchFile, Vec<ReportDigest>) -> ReportRequest = request;
}

/// Section 13.7, "Fault injection": one function corrupts a battle when its
/// tick count becomes the chosen tick; the match, a replay and the re-run all
/// call it.
#[test]
fn section_13_7_the_fault_injection_hook_is_one_function() {
    let _hook: fn(&mut BattleState, u32) = session::match_flow::corrupt_if_due;
}

/// R5.3: `session` never reads a clock or a random source of its own. The
/// search covers the code of every source file, comments left out.
#[test]
fn r5_3_session_reads_no_clock_and_no_random_source_of_its_own() {
    let banned = [
        "Instant",
        "SystemTime",
        "UNIX_EPOCH",
        "getrandom",
        "thread_rng",
        "RandomState",
        "sleep",
    ];
    let mut files = Vec::new();
    rust_files(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 10, "the source files were not found");
    for path in files {
        let text = std::fs::read_to_string(&path).expect("a readable source file");
        for line in text.lines() {
            let code = line.split("//").next().unwrap_or("");
            for word in code.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                assert!(
                    !banned.contains(&word),
                    "R5.3: `{word}` appears in {path:?}"
                );
            }
        }
    }
}

fn rust_files(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("cannot list {dir:?}: {e}"));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}
