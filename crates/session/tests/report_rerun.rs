//! The re-run that builds a mismatch report (SPECS.md section 13.4, with
//! sections 6.5, 13.3 and 13.7).
//!
//! The requests are made by hand from match files written here, and the
//! expected battles are worked out with `sim`'s own functions, step by step,
//! as section 13.3 says a replay goes: the match state of R8.20, each round's
//! gold and plans in slot order, the round seed of R7.9, the battle of
//! R8.14, and the results of the rounds that counted. The last test plays a
//! duel with a corrupted client on the in-memory transport and re-runs the
//! requests both sessions made.

mod api {
    pub use session::*;
}
mod support;

use proptest::prelude::*;
use protocol::hash::{entity_hash, round_seed};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, FileSeat, MatchOutcome, NOBODY,
    OutReason, encode_match_file,
};
use protocol::message::{AiLevel, SeatKind};
use protocol::plan::encode_round_plan;
use protocol::report::{EntityHash, ReportDigest};
use protocol::{MatchFile, MatchId, Nonce, StateDigest};
use session::report::rerun;
use session::{ReportRequest, SessionConfig};
use sim::rules::{
    MatchState, apply_plan, apply_round_result, begin_round, new_match, put_out, round_result,
};
use sim::state::{
    BattleStatus, TickFrame, create_battle, step, write_projectile_bytes, write_unit_bytes,
};
use sim::{
    BattleState, Fx, LayoutId, PlannedPack, RoundPlan, Slot, UnitId, UnitKind, Vec2, WallLayoutId,
};
use support::{PLAIN, Table, VERSION, config, digest_of, in_duel_zone, in_zone};

/// The match ID of the hand-made files.
const MATCH: MatchId = MatchId([0x4D; 16]);

// ---------------------------------------------------------------------------
// Match files by hand.
// ---------------------------------------------------------------------------

/// A pack of `kind` for `slot` whose first unit has the counter `counter`.
fn pack(slot: u8, kind: UnitKind, counter: u32, centre: Vec2) -> PlannedPack {
    PlannedPack {
        kind: kind as u8,
        centre,
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
    }
}

/// Round 1 of slot 0: a Scout pack 380 from the back of the zone and a
/// Sniper (200 gold), so that the two Scout packs start 1,240 apart and the
/// two Snipers 600. The Scouts' bullets are the battle's projectiles, as the
/// Sniper's shots are instant (R8.11); the battle lasts to tick 483.
fn plan_0_round_1() -> RoundPlan {
    RoundPlan {
        packs: vec![
            pack(0, UnitKind::Scout, 1, in_duel_zone(0, 380, 800)),
            pack(0, UnitKind::Sniper, 7, in_duel_zone(0, 580, 900)),
        ],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// Round 1 of slot 1: a Scout pack 380 from the back of the zone and a
/// Sniper.
fn plan_1_round_1() -> RoundPlan {
    RoundPlan {
        packs: vec![
            pack(1, UnitKind::Scout, 1, in_duel_zone(1, 620, 800)),
            pack(1, UnitKind::Sniper, 7, in_duel_zone(1, 180, 900)),
        ],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// Round 2 of slot `slot`: one more Sniper (the next counter is 8).
fn plan_round_2(slot: u8) -> RoundPlan {
    let dx = if slot == 0 { 580 } else { 180 };
    RoundPlan {
        packs: vec![pack(slot, UnitKind::Sniper, 8, in_duel_zone(slot, dx, 700))],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// The nonce of `slot` in `round`.
fn nonce(slot: u8, round: u32) -> Nonce {
    Nonce([slot.wrapping_add(0x10).wrapping_add(round as u8); 32])
}

/// One revealed plan.
fn file_plan(slot: u8, round: u32, plan: &RoundPlan) -> FilePlan {
    FilePlan {
        slot,
        nonce: nonce(slot, round),
        plan: encode_round_plan(plan),
    }
}

/// A round of the file with the plans of both players and `attempts`.
fn file_round(round: u32, plans: [&RoundPlan; 2], attempts: Vec<FileAttempt>) -> FileRound {
    FileRound {
        round,
        plans: vec![file_plan(0, round, plans[0]), file_plan(1, round, plans[1])],
        pairs: Vec::new(),
        attempts,
        out_at_build: Vec::new(),
    }
}

/// An attempt with `status`. The re-run does not read its tick or digest.
fn attempt(attempt: u8, status: AttemptStatus) -> FileAttempt {
    FileAttempt {
        attempt,
        final_tick: 0,
        digest: StateDigest([0; 16]),
        status,
        out: Vec::new(),
    }
}

/// A match file of a duel between two people, no walls, no draft/ban, with
/// `rounds`, as it stands while the match goes on (`outcome` 0).
fn duel_file(rounds: Vec<FileRound>) -> MatchFile {
    MatchFile {
        game_version: VERSION.to_string(),
        match_id: MATCH,
        layout: 0,
        settings: PLAIN,
        walls_in_use: 0,
        seats: (0..2)
            .map(|slot| FileSeat {
                slot,
                team: slot,
                kind: SeatKind::Person,
                colour: slot + 1,
                builder: AiLevel::Random,
                name: String::new(),
            })
            .collect(),
        bans: Vec::new(),
        rounds,
        placings: Vec::new(),
        outcome: MatchOutcome::NotFinished,
        winner_team: NOBODY,
        reason: FileEndReason::None,
        out_slot: NOBODY,
        out_reason: OutReason::None,
        out_at_end: Vec::new(),
        started: 0,
        situation: None,
    }
}

/// The file of a match that is in round 1, attempt 0, not verified.
fn round_1_file() -> MatchFile {
    duel_file(vec![file_round(
        1,
        [&plan_0_round_1(), &plan_1_round_1()],
        vec![attempt(0, AttemptStatus::NotVerified)],
    )])
}

// ---------------------------------------------------------------------------
// The expected battles, worked out with `sim`.
// ---------------------------------------------------------------------------

/// The match state at the start of `duel` with no walls, after the build
/// phase of round 1 with both plans applied.
fn state_after_round_1_plans() -> MatchState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    apply_plan(&mut state, Slot(0), &plan_0_round_1()).expect("plan 0 is valid");
    apply_plan(&mut state, Slot(1), &plan_1_round_1()).expect("plan 1 is valid");
    state
}

/// The battle of `round` and `attempt` from `state` (R7.9, R8.14).
fn battle_of(state: &MatchState, round: u32, attempt: u8) -> BattleState {
    let seed = round_seed(&MATCH, round, attempt, &[nonce(0, round), nonce(1, round)]);
    create_battle(state, seed)
}

/// Section 13.7, by hand: 1 raw unit of HP for the lowest-ID living unit.
fn corrupt(battle: &mut BattleState) {
    if let Some(unit) = battle.units.iter_mut().find(|unit| unit.alive) {
        unit.hp = Fx::from_raw(unit.hp.raw() + 1);
    }
}

/// The state after one tick count, as the window describes it.
#[derive(Clone, Debug)]
struct Snapshot {
    tick: u32,
    digest: StateDigest,
    units: Vec<EntityHash>,
    projectiles: Vec<EntityHash>,
    over: bool,
}

/// Section 13.4: "the first 8 bytes of BLAKE3 over that entity's canonical
/// bytes".
fn snapshot(battle: &BattleState, over: bool) -> Snapshot {
    Snapshot {
        tick: battle.tick,
        digest: digest_of(battle),
        units: battle
            .units
            .iter()
            .map(|unit| {
                let mut bytes = Vec::new();
                write_unit_bytes(unit, &mut bytes);
                EntityHash {
                    id: unit.id.0,
                    hash: entity_hash(&bytes),
                }
            })
            .collect(),
        projectiles: battle
            .projectiles
            .iter()
            .map(|projectile| {
                let mut bytes = Vec::new();
                write_projectile_bytes(projectile, &mut bytes);
                EntityHash {
                    id: projectile.id.0,
                    hash: entity_hash(&bytes),
                }
            })
            .collect(),
        over,
    }
}

/// Runs `battle` to its end and returns the state after every tick count,
/// tick 0 first. With `corrupt_tick`, the fault is applied when the tick
/// count becomes that tick, before its digest.
fn run(mut battle: BattleState, corrupt_tick: Option<u32>) -> Vec<Snapshot> {
    let mut frame = TickFrame::default();
    if corrupt_tick == Some(0) {
        corrupt(&mut battle);
    }
    let mut snapshots = vec![snapshot(&battle, false)];
    loop {
        let over = step(&mut battle, &mut frame) == BattleStatus::Over;
        if corrupt_tick == Some(battle.tick) {
            corrupt(&mut battle);
        }
        snapshots.push(snapshot(&battle, over));
        if over {
            return snapshots;
        }
    }
}

/// R6.28: the digests a client sends for the run `snapshots`, as `player`:
/// tick 0, every 30th tick, and the final one with `last` set.
fn sent_digests(snapshots: &[Snapshot], player: u8) -> Vec<ReportDigest> {
    snapshots
        .iter()
        .filter(|snap| snap.tick.is_multiple_of(30) || snap.over)
        .map(|snap| ReportDigest {
            player: Slot(player),
            tick: snap.tick,
            last: snap.over,
            digest: snap.digest,
        })
        .collect()
}

/// The digest at `tick` of `player`'s list changed to one that differs.
fn spoil(digests: &mut [ReportDigest], player: u8, tick: u32) {
    let digest = digests
        .iter_mut()
        .find(|digest| digest.player == Slot(player) && digest.tick == tick)
        .expect("a digest at that tick");
    digest.digest.0[0] ^= 0xFF;
}

/// The run of round 1, attempt 0 of [`round_1_file`].
fn round_1_run() -> Vec<Snapshot> {
    run(battle_of(&state_after_round_1_plans(), 1, 0), None)
}

fn final_tick(snapshots: &[Snapshot]) -> u32 {
    snapshots.last().expect("a run has tick 0").tick
}

/// A request for round 1, attempt 0 of [`round_1_file`] by player 0, with
/// both players' digests as `received` says player 1's are.
fn round_1_request(digests: Vec<ReportDigest>) -> ReportRequest {
    ReportRequest {
        match_file: round_1_file(),
        round: 1,
        attempt: 0,
        board: 0,
        pairs: Vec::new(),
        out: Vec::new(),
        player: Slot(0),
        digests,
        corrupt_tick: None,
    }
}

/// The digests of both players for the run `snapshots`: player 0's, then
/// player 1's, as section 13.4 lists them ("local first").
fn both_digests(snapshots: &[Snapshot]) -> Vec<ReportDigest> {
    let mut digests = sent_digests(snapshots, 0);
    digests.extend(sent_digests(snapshots, 1));
    digests
}

/// The window of section 13.4 for `first_bad_tick`, from `snapshots`.
fn expected_window(snapshots: &[Snapshot], first_bad_tick: u32) -> Vec<(u32, StateDigest)> {
    let from = first_bad_tick.saturating_sub(30);
    snapshots
        .iter()
        .filter(|snap| (from..=first_bad_tick).contains(&snap.tick))
        .map(|snap| (snap.tick, snap.digest))
        .collect()
}

fn window_of(report: &protocol::MismatchReport) -> Vec<(u32, StateDigest)> {
    report
        .window
        .iter()
        .map(|tick| (tick.tick, tick.digest))
        .collect()
}

// ---------------------------------------------------------------------------
// The report's fields.
// ---------------------------------------------------------------------------

/// The battle the tests use lasts past tick 150, and has projectiles in
/// flight between ticks 120 and 150.
#[test]
fn the_test_battle_lasts_past_tick_150() {
    let snapshots = round_1_run();
    assert!(final_tick(&snapshots) > 150, "{}", final_tick(&snapshots));
}

/// Section 13.4: "`match`, `round`, `attempt`, `player` (the local slot)";
/// `match_file`, "a whole match file (its 12 header bytes included)"; and
/// `digests`, "every digest sent (with the local slot) and received".
#[test]
fn section_13_4_the_report_names_the_match_and_carries_the_file_and_every_digest() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 60);
    let request = round_1_request(digests.clone());

    let report = rerun(&request);

    assert_eq!(report.match_id, MATCH);
    assert_eq!(report.round, 1);
    assert_eq!(report.attempt, 0);
    assert_eq!(report.player, Slot(0));
    assert_eq!(report.match_file, encode_match_file(&round_1_file()));
    assert_eq!(report.digests, digests);
}

/// Section 13.4 and A133: the report's copy of the match file has every
/// seat's name emptied, and the re-run does not depend on the names.
#[test]
fn section_13_4_the_reports_match_file_holds_no_display_name() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 60);
    let plain = rerun(&round_1_request(digests.clone()));
    let mut named = round_1_request(digests);
    for (seat, name) in named
        .match_file
        .seats
        .iter_mut()
        .zip(["Kestrel", "Halcyon"])
    {
        seat.name = name.to_string();
    }

    let report = rerun(&named);

    assert_eq!(report, plain);
    assert_eq!(report.match_file, encode_match_file(&round_1_file()));
    assert!(
        !report
            .match_file
            .windows(7)
            .any(|window| window == b"Kestrel")
    );
}

/// Section 13.4: `first_bad_tick` is "the lowest tick at which a received
/// digest differed from the local one".
#[test]
fn section_13_4_the_first_bad_tick_is_the_lowest_tick_at_which_a_received_digest_differed() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 90);
    spoil(&mut digests, 1, 60);
    let report = rerun(&round_1_request(digests));
    assert_eq!(report.first_bad_tick, 60);
}

/// The request names the local player: its digests are the ones sent, and
/// every other player's are the ones received.
#[test]
fn section_13_4_the_digests_of_the_player_the_request_names_are_the_local_ones() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 90);
    let mut request = round_1_request(digests);
    request.player = Slot(1);
    let report = rerun(&request);
    // Player 0's digests, received, differ from player 1's own at tick 90;
    // and the second run does not reproduce what player 1 sent there.
    assert_eq!(report.player, Slot(1));
    assert_eq!(report.first_bad_tick, 90);
    assert!(!report.self_consistent);
}

/// When no received digest differs, the first bad tick is the local final
/// tick, so that the window shows the end of the battle (a reading: section
/// 13.4 has a report only for a round that is not verified).
#[test]
fn section_13_4_with_no_difference_the_window_ends_at_the_local_final_tick() {
    let snapshots = round_1_run();
    let end = final_tick(&snapshots);
    let report = rerun(&round_1_request(both_digests(&snapshots)));
    assert_eq!(report.first_bad_tick, end);
    assert!(report.self_consistent);
    assert_eq!(window_of(&report), expected_window(&snapshots, end));
}

/// Section 7.5: a `last` digest for another tick than the local final tick
/// "counts as differing at the lower of its own tick and the client's final
/// tick".
#[test]
fn section_7_5_a_last_digest_for_another_tick_counts_at_the_lower_tick() {
    let snapshots = round_1_run();
    let end = final_tick(&snapshots);
    let mut digests = sent_digests(&snapshots, 0);
    // Player 1's battle ended earlier, on tick 75.
    digests.extend(
        sent_digests(&snapshots, 1)
            .into_iter()
            .filter(|digest| digest.tick < 75),
    );
    digests.push(ReportDigest {
        player: Slot(1),
        tick: 75,
        last: true,
        digest: StateDigest([7; 16]),
    });
    let report = rerun(&round_1_request(digests));
    assert_eq!(report.first_bad_tick, 75);
    assert!(end > 75);

    // Player 1's battle ended later: its last digest counts at the local
    // final tick.
    let mut digests = both_digests(&snapshots);
    let last = digests
        .iter_mut()
        .find(|digest| digest.player == Slot(1) && digest.last)
        .expect("a last digest");
    last.tick = end + 40;
    let report = rerun(&round_1_request(digests));
    assert_eq!(report.first_bad_tick, end);
}

/// Section 7.5: "any digest for a tick after" the local final tick has no
/// counterpart and counts at the final tick.
#[test]
fn section_7_5_a_digest_for_a_tick_after_the_local_end_counts_at_the_final_tick() {
    let snapshots = round_1_run();
    let end = final_tick(&snapshots);
    let mut digests = both_digests(&snapshots);
    let after = (end / 30 + 1) * 30;
    digests.push(ReportDigest {
        player: Slot(1),
        tick: after,
        last: false,
        digest: StateDigest([3; 16]),
    });
    let report = rerun(&round_1_request(digests));
    assert_eq!(report.first_bad_tick, end);
}

/// Section 13.4: the window holds "one object for every tick from
/// `first_bad_tick` - 30 ... to `first_bad_tick`, from the second run:
/// `tick`, `digest` (the state digest after that many ticks), `units` and
/// `projectiles`, each a list of `id` and `hash`".
#[test]
fn section_13_4_the_window_holds_every_tick_from_30_before_the_first_bad_tick() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 420);
    let report = rerun(&round_1_request(digests));

    assert_eq!(report.first_bad_tick, 420);
    assert_eq!(report.window.len(), 31);
    assert_eq!(window_of(&report), expected_window(&snapshots, 420));
    for tick in &report.window {
        let snap = &snapshots[tick.tick as usize];
        assert_eq!(tick.units, snap.units, "units at tick {}", tick.tick);
        assert_eq!(
            tick.projectiles, snap.projectiles,
            "projectiles at tick {}",
            tick.tick
        );
    }
    // Dead units stay in the list (section 6.5), so every tick lists every
    // unit of the battle.
    let units = snapshots[0].units.len();
    assert!(report.window.iter().all(|tick| tick.units.len() == units));
    assert!(
        report
            .window
            .iter()
            .any(|tick| !tick.projectiles.is_empty()),
        "the test battle has projectiles in flight in the window"
    );
}

/// Section 13.4: the window starts at "`first_bad_tick` - 30 (or 0, if that
/// is higher)". A first bad tick of 0 gives one item.
#[test]
fn section_13_4_the_window_starts_at_0_when_the_first_bad_tick_is_below_30() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 0);
    let report = rerun(&round_1_request(digests));
    assert_eq!(report.first_bad_tick, 0);
    assert_eq!(window_of(&report), vec![(0, snapshots[0].digest)]);

    // A last digest at tick 12 gives the ticks 0 to 12.
    let mut digests = sent_digests(&snapshots, 0);
    digests.push(ReportDigest {
        player: Slot(1),
        tick: 0,
        last: false,
        digest: snapshots[0].digest,
    });
    digests.push(ReportDigest {
        player: Slot(1),
        tick: 12,
        last: true,
        digest: StateDigest([1; 16]),
    });
    let report = rerun(&round_1_request(digests));
    assert_eq!(report.first_bad_tick, 12);
    assert_eq!(window_of(&report), expected_window(&snapshots, 12));
    assert_eq!(report.window.len(), 13);
}

/// Section 13.4: `self_consistent` says "whether the second run reproduced
/// the digests this client sent during the battle".
#[test]
fn section_13_4_self_consistent_when_the_second_run_reproduces_the_sent_digests() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 30);
    assert!(rerun(&round_1_request(digests.clone())).self_consistent);

    // This client sent something else at tick 60 than the second run gives.
    spoil(&mut digests, 0, 60);
    assert!(!rerun(&round_1_request(digests.clone())).self_consistent);
}

/// A client whose battle ended on another tick than the second run's is not
/// self-consistent either, even with the same digests.
#[test]
fn section_13_4_a_sent_last_digest_on_another_tick_is_not_reproduced() {
    let snapshots = round_1_run();
    let end = final_tick(&snapshots);
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 30);
    let local_last = digests
        .iter_mut()
        .find(|digest| digest.player == Slot(0) && digest.last)
        .expect("a last digest");
    local_last.last = false;
    // Not a 30th tick, unless the battle ended on one: then the sent digest
    // simply moves to a tick the run has no digest for.
    if end.is_multiple_of(30) {
        local_last.tick = end + 1;
    }
    assert!(!rerun(&round_1_request(digests)).self_consistent);
}

// ---------------------------------------------------------------------------
// The battle that is run again.
// ---------------------------------------------------------------------------

/// Section 13.7: the fault injection applies to "every battle on this
/// client, ... the re-run for a mismatch report included", when the tick
/// count becomes TICK and before that tick's digest.
#[test]
fn section_13_7_the_fault_injection_applies_to_the_re_run() {
    let clean = round_1_run();
    let corrupted = run(battle_of(&state_after_round_1_plans(), 1, 0), Some(30));
    assert_ne!(clean[30].digest, corrupted[30].digest);
    assert_eq!(clean[29].digest, corrupted[29].digest);

    // The corrupted client is player 0: its digests differ from 30 on.
    let mut digests = sent_digests(&corrupted, 0);
    digests.extend(sent_digests(&clean, 1));
    let mut request = round_1_request(digests);
    request.corrupt_tick = Some(30);
    let report = rerun(&request);

    assert_eq!(report.first_bad_tick, 30);
    assert!(report.self_consistent);
    assert_eq!(window_of(&report), expected_window(&corrupted, 30));
    // Without the fault the second run does not reproduce what was sent.
    request.corrupt_tick = None;
    assert!(!rerun(&request).self_consistent);
}

/// Fault injection at tick 0 is applied "when the battle is created".
#[test]
fn section_13_7_a_fault_at_tick_0_is_applied_when_the_battle_is_created() {
    let corrupted = run(battle_of(&state_after_round_1_plans(), 1, 0), Some(0));
    let mut digests = sent_digests(&corrupted, 0);
    digests.extend(sent_digests(&round_1_run(), 1));
    let mut request = round_1_request(digests);
    request.corrupt_tick = Some(0);
    let report = rerun(&request);
    assert_eq!(report.first_bad_tick, 0);
    assert!(report.self_consistent);
    assert_eq!(window_of(&report), vec![(0, corrupted[0].digest)]);
}

/// R7.12: attempt 1 is the same round run again with "the plans and nonces
/// ... of attempt 0"; its seed is R7.9's with the attempt byte 1.
#[test]
fn r7_12_attempt_1_runs_with_the_seed_of_attempt_1() {
    let snapshots = run(battle_of(&state_after_round_1_plans(), 1, 1), None);
    assert_ne!(snapshots[0].digest, round_1_run()[0].digest);
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 60);
    let mut file = round_1_file();
    file.rounds[0].attempts = vec![
        attempt(0, AttemptStatus::NotVerified),
        attempt(1, AttemptStatus::NotVerified),
    ];
    let request = ReportRequest {
        match_file: file,
        attempt: 1,
        ..round_1_request(digests)
    };
    let report = rerun(&request);
    assert_eq!(report.attempt, 1);
    assert!(report.self_consistent);
    assert_eq!(window_of(&report), expected_window(&snapshots, 60));
}

/// Section 13.3: the file holds "every input of the match", so the battle
/// of a later round is built from the packs of every earlier round and the
/// life points the rounds that counted left.
#[test]
fn section_13_3_a_later_round_is_built_from_the_earlier_rounds() {
    // Round 1 is run and counts.
    let mut state = state_after_round_1_plans();
    let round_1 = battle_of(&state, 1, 0);
    let mut frame = TickFrame::default();
    let mut battle = round_1;
    while step(&mut battle, &mut frame) != BattleStatus::Over {}
    apply_round_result(&mut state, &round_result(&battle));
    // Round 2: the gold of R8.20 and one more pack each.
    begin_round(&mut state);
    apply_plan(&mut state, Slot(0), &plan_round_2(0)).expect("plan 0 is valid");
    apply_plan(&mut state, Slot(1), &plan_round_2(1)).expect("plan 1 is valid");
    let snapshots = run(battle_of(&state, 2, 0), None);
    assert!(final_tick(&snapshots) > 30);

    let file = duel_file(vec![
        file_round(
            1,
            [&plan_0_round_1(), &plan_1_round_1()],
            vec![attempt(0, AttemptStatus::Verified)],
        ),
        file_round(
            2,
            [&plan_round_2(0), &plan_round_2(1)],
            vec![attempt(0, AttemptStatus::NotVerified)],
        ),
    ]);
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 30);
    let request = ReportRequest {
        match_file: file,
        round: 2,
        ..round_1_request(digests)
    };
    let report = rerun(&request);
    assert!(report.self_consistent);
    assert_eq!(window_of(&report), expected_window(&snapshots, 30));
    // Round 1's units are in round 2's battle: 2 x (6 + 1) + 2 more.
    assert_eq!(report.window[0].units.len(), 16);
}

/// Section 16.9: the re-run reads a free-for-all's file by its mode, as a
/// replay does: "a player who is in the match and has no plan in a round's
/// list is out before the round's plans are applied". Slot 3 fielded a
/// Sniper in round 1 and reveals no plan in round 2: the battle of round 2
/// that is run again holds the other three Snipers and not theirs.
#[test]
fn section_16_9_the_rerun_of_a_free_for_all_leaves_out_a_player_with_no_plan() {
    let sniper = |slot: u8| RoundPlan {
        packs: vec![pack(
            slot,
            UnitKind::Sniper,
            1,
            in_zone(LayoutId::Ffa4, Slot(slot), 100, 100),
        )],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let nothing = RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let mut state = new_match(LayoutId::Ffa4, WallLayoutId::NONE);
    begin_round(&mut state);
    for slot in 0..4 {
        apply_plan(&mut state, Slot(slot), &sniper(slot)).expect("the plan is valid");
    }
    // Round 1 counted, and takes no life points (R16.3). Round 2:
    begin_round(&mut state);
    put_out(&mut state, Slot(3));
    let nonces: Vec<Nonce> = (0..3).map(|slot| nonce(slot, 2)).collect();
    let battle = create_battle(&state, round_seed(&MATCH, 2, 0, &nonces));
    assert_eq!(battle.units.len(), 3);
    let snapshots = run(battle, None);

    let round = |round: u32, plans: Vec<FilePlan>, status| FileRound {
        round,
        plans,
        pairs: Vec::new(),
        attempts: vec![attempt(0, status)],
        out_at_build: Vec::new(),
    };
    let file = MatchFile {
        layout: LayoutId::Ffa4 as u8,
        ..duel_file(vec![
            round(
                1,
                (0..4)
                    .map(|slot| file_plan(slot, 1, &sniper(slot)))
                    .collect(),
                AttemptStatus::Verified,
            ),
            round(
                2,
                (0..3).map(|slot| file_plan(slot, 2, &nothing)).collect(),
                AttemptStatus::NotVerified,
            ),
        ])
    };
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 0);
    let request = ReportRequest {
        match_file: file,
        round: 2,
        ..round_1_request(digests)
    };
    let report = rerun(&request);
    assert_eq!(report.first_bad_tick, 0);
    assert!(report.self_consistent);
    assert_eq!(window_of(&report), expected_window(&snapshots, 0));
    let owners: Vec<u32> = report.window[0].units.iter().map(|unit| unit.id).collect();
    let expected: Vec<u32> = (0..3)
        .map(|slot| UnitId::from_parts(Slot(slot), 1).0)
        .collect();
    assert_eq!(owners, expected);
}

// ---------------------------------------------------------------------------
// Input it cannot use (R5.5).
// ---------------------------------------------------------------------------

/// R5.5: the re-run "is also called by tools on files, so nothing in it may
/// panic on its input". A request whose battle cannot be built from the
/// file still gives a report, with the fields it can fill: no window, and
/// not self-consistent, since nothing was reproduced.
#[test]
fn r5_5_a_request_whose_battle_cannot_be_built_gives_a_report_without_a_window() {
    let snapshots = round_1_run();
    let mut digests = both_digests(&snapshots);
    spoil(&mut digests, 1, 60);
    let base = round_1_request(digests);

    let mut unknown_layout = base.clone();
    unknown_layout.match_file.layout = 9;
    let mut no_such_round = base.clone();
    no_such_round.round = 3;
    let mut no_such_attempt = base.clone();
    no_such_attempt.attempt = 1;
    let mut garbage_plan = base.clone();
    garbage_plan.match_file.rounds[0].plans[1].plan = vec![0xFF; 7];
    let mut no_rounds = base.clone();
    no_rounds.match_file.rounds.clear();

    for request in [
        unknown_layout,
        no_such_round,
        no_such_attempt,
        garbage_plan,
        no_rounds,
    ] {
        let report = rerun(&request);
        assert_eq!(report.first_bad_tick, 60);
        assert!(report.window.is_empty());
        assert!(!report.self_consistent);
        assert_eq!(report.digests, request.digests);
        assert_eq!(report.match_file, encode_match_file(&request.match_file));
    }
}

/// Digests of any shape, a fault at any tick and any player never make the
/// re-run panic.
#[test]
fn r5_5_odd_digests_never_panic() {
    let mut request = round_1_request(vec![
        ReportDigest {
            player: Slot(7),
            tick: u32::MAX,
            last: true,
            digest: StateDigest([0; 16]),
        },
        ReportDigest {
            player: Slot(0),
            tick: u32::MAX,
            last: false,
            digest: StateDigest([0; 16]),
        },
    ]);
    request.corrupt_tick = Some(u32::MAX);
    request.player = Slot(200);
    let report = rerun(&request);
    assert!(report.window.len() <= 31);
    request.digests.clear();
    let report = rerun(&request);
    assert!(report.window.len() <= 31);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// R5.5: any bytes as a revealed plan, and any digests, give a report
    /// and never a panic.
    #[test]
    fn r5_5_any_plan_bytes_and_digests_give_a_report(
        plan in proptest::collection::vec(any::<u8>(), 0..48),
        digests in proptest::collection::vec((0u8..3, 0u32..400, any::<bool>(), any::<u8>()), 0..8),
        round in 0u32..3,
        attempt in 0u8..3,
    ) {
        let mut request = round_1_request(
            digests
                .iter()
                .map(|&(player, tick, last, byte)| ReportDigest {
                    player: Slot(player),
                    tick,
                    last,
                    digest: StateDigest([byte; 16]),
                })
                .collect(),
        );
        request.match_file.rounds[0].plans[0].plan = plan;
        request.round = round;
        request.attempt = attempt;
        let report = rerun(&request);
        prop_assert!(report.window.len() <= 31);
        prop_assert_eq!(report.digests, request.digests);
    }
}

// ---------------------------------------------------------------------------
// Both sides of a corrupted duel (sections 13.4 and 13.7).
// ---------------------------------------------------------------------------

/// Section 13.4 with a corrupted client: each client's request, re-run,
/// gives a self-consistent report whose first bad tick is the tick of the
/// fault, and whose windows agree before it and differ at it, in the unit
/// the fault changed: the lowest-ID living unit.
#[test]
fn section_13_4_both_sides_of_a_corrupted_duel_report_the_same_first_bad_tick() {
    let mut table = Table::new(24);
    let host = table.add();
    let joiner = table.add_with(SessionConfig {
        corrupt_tick: Some(30),
        ..config()
    });
    let invite = table.host(host, "Player 1");
    table.join(joiner, &invite, "Player 2");
    table.start();
    table.buy(0, UnitKind::Chaff, 400, 800);
    table.buy(1, UnitKind::Chaff, 80, 800);
    table.lock_in_all();
    table.until_results_final(60_000);

    let reports: Vec<_> = (0..2)
        .map(|client| {
            let requests = &table.clients[client].reports;
            assert_eq!(requests.len(), 1, "client {client}");
            rerun(&requests[0])
        })
        .collect();
    for (client, report) in reports.iter().enumerate() {
        assert_eq!(report.player, Slot(client as u8));
        assert_eq!((report.round, report.attempt), (1, 0));
        assert_eq!(report.first_bad_tick, 30, "client {client}");
        assert!(report.self_consistent, "client {client}");
        assert_eq!(report.window.len(), 31);
    }
    let (clean, corrupted) = (&reports[0].window, &reports[1].window);
    for (a, b) in clean.iter().zip(corrupted).take(30) {
        assert_eq!(a, b, "tick {}", a.tick);
    }
    let (a, b) = (&clean[30], &corrupted[30]);
    assert_eq!((a.tick, b.tick), (30, 30));
    assert_ne!(a.digest, b.digest);
    let differing: Vec<u32> = a
        .units
        .iter()
        .zip(&b.units)
        .filter(|(x, y)| x != y)
        .map(|(x, _)| x.id)
        .collect();
    assert_eq!(differing.len(), 1);
    assert_eq!(a.projectiles, b.projectiles);
}
