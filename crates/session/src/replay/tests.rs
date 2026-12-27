//! The stepper, from the sentences of SPECS.md it implements: sections
//! 13.3, 13.4, 13.5, 13.7 and 16.9, with the rules they name.

use protocol::event::PairingBoard;
use protocol::hash::{round_digest, round_seed};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePair, FilePlan, FileRound, MatchOutcome, NOBODY,
    OutReason,
};
use protocol::message::{AiLevel, MatchSettings};
use protocol::plan::{encode_ban_list, encode_round_plan};
use protocol::{MatchFile, MatchId, Nonce, StateDigest};
use sim::data::{Card, layout};
use sim::rules::{HeldCard, apply_plan, begin_round, new_match, put_out, round_result};
use sim::state::create_battle;
use sim::{
    BattleState, Fx, LayoutId, MatchState, PlannedPack, RoundPlan, Slot, TeamId, UnitId, UnitKind,
    Vec2, WallLayoutId,
};

use super::{BattleRun, CannotReplay, Stepper, stop_tick};
use crate::match_flow::{ban_vote, board_result, create_board, result_on};
use crate::support::leavers::{free_for_all_with_a_leaver, live_end, round_robin_with_leavers};
use crate::support::{Seeded, VERSION, config, digest_of};
use crate::view::{Confirmation, Place};
use crate::{Session, SessionConfig};

/// The match ID of the hand-made files.
const MATCH: MatchId = MatchId([0x4D; 16]);

/// A match file on `layout_id` with no walls, holding `bans` and `rounds`.
fn file_on(layout_id: LayoutId, bans: Vec<FilePlan>, rounds: Vec<FileRound>) -> MatchFile {
    MatchFile {
        game_version: VERSION.to_string(),
        match_id: MATCH,
        layout: layout_id as u8,
        settings: MatchSettings {
            walls: 0,
            draft_ban: false,
            ..MatchSettings::online_start()
        },
        walls_in_use: 0,
        seats: Vec::new(),
        bans,
        rounds,
        outcome: MatchOutcome::NotFinished,
        placings: Vec::new(),
        winner_team: NOBODY,
        reason: FileEndReason::None,
        out_slot: NOBODY,
        out_reason: OutReason::None,
        out_at_end: Vec::new(),
        started: 0,
        situation: None,
    }
}

/// The nonce of `slot` in `round`.
fn nonce(slot: u8, round: u32) -> Nonce {
    Nonce([slot.wrapping_add(0x10).wrapping_add(round as u8); 32])
}

/// A pack of `kind` for `slot` on `layout_id`, `dx` and `dy` in from the
/// top-left corner of its deploy zone, whose first unit has the counter
/// `counter`.
fn pack(
    layout_id: LayoutId,
    slot: u8,
    kind: UnitKind,
    counter: u32,
    dx: i32,
    dy: i32,
) -> PlannedPack {
    let corner = layout(layout_id).seats[usize::from(slot)].deploy_zone.min;
    PlannedPack {
        kind: kind as u8,
        centre: Vec2 {
            x: corner.x + Fx::from_int(dx),
            y: corner.y + Fx::from_int(dy),
        },
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
    }
}

/// A plan of `slot` on `layout_id` with a Sniper, or with nothing.
fn plan_of(layout_id: LayoutId, slot: u8, sniper: bool) -> RoundPlan {
    let packs = if sniper {
        vec![pack(layout_id, slot, UnitKind::Sniper, 1, 100, 100)]
    } else {
        Vec::new()
    };
    RoundPlan {
        packs,
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// The revealed plan of `slot` in `round`.
fn revealed(slot: u8, round: u32, plan: &RoundPlan) -> FilePlan {
    FilePlan {
        slot,
        nonce: nonce(slot, round),
        plan: encode_round_plan(plan),
    }
}

/// An attempt with `status` and nobody out; its tick and digest are not
/// looked at by the stepper.
fn attempt(attempt: u8, status: AttemptStatus) -> FileAttempt {
    FileAttempt {
        attempt,
        final_tick: 1,
        digest: StateDigest([1; 16]),
        status,
        out: Vec::new(),
    }
}

/// Round 1 on `layout_id`: slot 0 fields a Sniper, every other player of
/// `slots` commits an empty plan; one verified attempt.
fn sniper_round(layout_id: LayoutId, slots: std::ops::Range<u8>) -> FileRound {
    let plans = slots
        .map(|slot| revealed(slot, 1, &plan_of(layout_id, slot, slot == 0)))
        .collect();
    FileRound {
        round: 1,
        plans,
        pairs: Vec::new(),
        attempts: vec![attempt(0, AttemptStatus::Verified)],
        out_at_build: Vec::new(),
    }
}

/// Round 1 of a duel in which both players field a Sniper.
fn duel_round(attempts: Vec<FileAttempt>) -> FileRound {
    FileRound {
        round: 1,
        plans: (0..2)
            .map(|slot| revealed(slot, 1, &plan_of(LayoutId::Duel, slot, true)))
            .collect(),
        pairs: Vec::new(),
        attempts,
        out_at_build: Vec::new(),
    }
}

/// Round 1 of a round robin in which every player of `slots` fields a
/// Sniper, with `pairs` and one verified attempt at which `out` were out.
fn robin_round(slots: std::ops::Range<u8>, pairs: Vec<FilePair>, out: Vec<u8>) -> FileRound {
    FileRound {
        round: 1,
        plans: slots
            .map(|slot| revealed(slot, 1, &plan_of(LayoutId::Rr8, slot, true)))
            .collect(),
        pairs,
        attempts: vec![FileAttempt {
            out,
            ..attempt(0, AttemptStatus::Verified)
        }],
        out_at_build: Vec::new(),
    }
}

fn pair(board: u8, seat0: u8, seat1: u8, copy: bool) -> FilePair {
    FilePair {
        board,
        seat0,
        seat1,
        copy,
    }
}

fn life_points(stepper: &Stepper) -> Vec<i32> {
    stepper.state().players.iter().map(|p| p.lp).collect()
}

fn out(stepper: &Stepper) -> Vec<bool> {
    stepper.state().players.iter().map(|p| p.out).collect()
}

/// The slots of the players who are out, in slot order.
fn slots_out(stepper: &Stepper) -> Vec<u8> {
    let mut out: Vec<u8> = stepper
        .state()
        .players
        .iter()
        .filter(|player| player.out)
        .map(|player| player.slot.0)
        .collect();
    out.sort_unstable();
    out
}

// ---------------------------------------------------------------------------
// Whole matches: the stepper against the match that was played.
// ---------------------------------------------------------------------------

/// Rebuilds `file` with the stepper as `mech-harness run` does: every
/// attempt of every round is run, one that never finished to the tick the file
/// records, and every other is counted and must end at the tick and with
/// the digest the file records (DV4). The stepper after the file's end.
fn rebuilt(file: &MatchFile) -> Stepper {
    let mut stepper = Stepper::start(file, None).expect("a known layout");
    let round_robin = stepper.state().layout == LayoutId::Rr8;
    let mut bytes = Vec::new();
    for file_round in &file.rounds {
        let begun = stepper.begin_round(file_round).expect("rounds in order");
        for held in &file_round.attempts {
            let stop_at = stop_tick(held);
            let at = (file_round.round, held.attempt);
            if round_robin {
                let mut boards = stepper.boards(&begun, held).expect("valid plans");
                assert_eq!(boards.len(), file_round.pairs.len());
                for board in &mut boards {
                    board.run.run_to(stop_at, |_| {});
                }
                if stop_at.is_some() {
                    continue;
                }
                // Section 16.9: the attempt holds "the tick on which its
                // last board ended" and the digest of every board's.
                let digests: Vec<StateDigest> = boards
                    .iter()
                    .map(|board| board.run.digest(&mut bytes))
                    .collect();
                let tick = boards.iter().map(|board| board.run.battle().tick).max();
                assert_eq!(tick, Some(held.final_tick), "{at:?}");
                assert_eq!(round_digest(&digests), held.digest, "{at:?}");
                let ended: Vec<(PairingBoard, &BattleState)> = boards
                    .iter()
                    .map(|board| (board.pair, board.run.battle()))
                    .collect();
                stepper.count_boards(held.status, &ended);
            } else {
                let mut run = stepper.battle(&begun, held).expect("valid plans");
                run.run_to(stop_at, |_| {});
                if stop_at.is_some() {
                    continue;
                }
                assert!(run.is_over());
                assert_eq!(run.battle().tick, held.final_tick, "{at:?}");
                assert_eq!(run.digest(&mut bytes), held.digest, "{at:?}");
                stepper.count(held.status, run.battle());
            }
        }
    }
    stepper.finish(file);
    stepper
}

/// What a duel of AI seats, played by `session` until it is decided, wrote
/// and held at Game over: its file, and every player's life points and
/// whether they were out, in slot order.
fn played_duel(seed: u64) -> (MatchFile, Vec<i32>, Vec<bool>) {
    let config = SessionConfig {
        corrupt_tick: None,
        ..config()
    };
    let mut session = Session::new(config, Box::new(Seeded(seed)));
    session
        .start_ai_only_match([AiLevel::Random, AiLevel::Hard])
        .expect("a session at the main menu");
    let mut file = None;
    let mut now_ms = 0;
    while file.is_none() {
        assert!(now_ms < 100_000_000, "the match was never decided");
        let output = session.update(now_ms, Vec::new());
        now_ms += 1_000;
        file = output
            .match_files
            .into_iter()
            .find(|file| file.outcome != MatchOutcome::NotFinished);
    }
    let view = session.view();
    let Place::Match(shown) = &view.place else {
        panic!("a decided match is on Game over");
    };
    let mut players: Vec<_> = shown.state.players.iter().collect();
    players.sort_by_key(|player| player.slot);
    (
        file.expect("a decided match"),
        players.iter().map(|player| player.lp).collect(),
        players.iter().map(|player| player.out).collect(),
    )
}

/// Every player's points as the stepper holds them, in slot order.
fn points(stepper: &Stepper) -> Vec<u32> {
    stepper.points().iter().map(|(_, points)| *points).collect()
}

/// Section 13.3: "A match file contains every input of the match, so
/// replaying it reproduces every battle". A duel that `session` played is
/// rebuilt by the stepper: every attempt's battle ends at the tick and with
/// the digest the file records, and the life points it counts are the
/// match's and decide it as the file says.
#[test]
fn section_13_3_a_duel_the_session_played_is_rebuilt_from_its_file() {
    let (file, lp, was_out) = played_duel(7);
    assert_eq!(file.reason, FileEndReason::LifePoints);
    assert!(file.rounds.len() > 1);
    let stepper = rebuilt(&file);
    assert_eq!(life_points(&stepper), lp);
    assert_eq!(out(&stepper), was_out);
    assert!(stepper.points().is_empty());
    assert_eq!(stepper.match_status(), AttemptStatus::Verified);
    let standing: Vec<u8> = stepper
        .state()
        .players
        .iter()
        .filter(|player| !player.out)
        .map(|player| player.team.0)
        .collect();
    assert_eq!(standing, [file.winner_team]);
}

/// The level and the experience of every pack of every player, in slot
/// order and each player's in purchase order.
fn levels_and_xp(state: &MatchState) -> Vec<Vec<(u32, u32)>> {
    let mut players: Vec<_> = state.players.iter().collect();
    players.sort_by_key(|player| player.slot);
    players
        .iter()
        .map(|player| {
            player
                .packs
                .iter()
                .map(|placed| (placed.level, placed.xp))
                .collect()
        })
        .collect()
}

/// R17.9, R17.10, AC93 and section 13.3: the file records the Starting gold
/// setting and each plan's levels, so the stepper ends with every pack at
/// the level and with the experience the live match held, having matched
/// every battle's digest on the way ([`rebuilt`]).
#[test]
fn r17_9_a_replayed_duel_holds_the_live_matchs_levels_and_experience() {
    let config = SessionConfig {
        corrupt_tick: None,
        ..config()
    };
    let mut session = Session::new(config, Box::new(Seeded(1)));
    session
        .start_ai_only_match([AiLevel::Random, AiLevel::Hard])
        .expect("a session at the main menu");
    let mut file = None;
    let mut now_ms = 0;
    while file.is_none() {
        assert!(now_ms < 100_000_000, "the match was never decided");
        let output = session.update(now_ms, Vec::new());
        now_ms += 1_000;
        file = output
            .match_files
            .into_iter()
            .find(|file| file.outcome != MatchOutcome::NotFinished);
    }
    let file = file.expect("a decided match");
    let view = session.view();
    let Place::Match(shown) = &view.place else {
        panic!("a decided match is on Game over");
    };
    let live = levels_and_xp(shown.state);

    // R17.13: the setting starts at 100 and is in the file.
    assert_eq!(file.settings.starting_gold, 100);
    // The AI bought levels (section 8.12), and the file holds them.
    let levels_bought: usize = file
        .rounds
        .iter()
        .flat_map(|round| &round.plans)
        .map(|plan| {
            protocol::plan::decode_round_plan(&plan.plan)
                .expect("a plan that decodes")
                .levels
                .len()
        })
        .sum();
    assert!(levels_bought > 0, "no level was bought in the match");
    assert!(
        live.iter().flatten().any(|&(level, _)| level > 1),
        "{live:?}"
    );
    assert!(live.iter().flatten().any(|&(_, xp)| xp > 0), "{live:?}");

    let stepper = rebuilt(&file);
    assert_eq!(levels_and_xp(stepper.state()), live);
}

/// Section 16.9: a replay "uses what the file records, so that it matches
/// the live match also when a player went out mid-round". In the
/// free-for-all slot 1 surrendered during attempt 0 of round 1, which was
/// fought again without them; in the round robin players went out after a
/// round's pairs were worked out and during a battle, and a later round
/// has a bye (R16.5). The stepper ends every attempt as the file records,
/// with the points, the life points and the players out of the live match.
#[test]
fn section_16_9_the_stepper_matches_a_match_in_which_a_player_went_out_mid_round() {
    let live = live_end(&free_for_all_with_a_leaver());
    assert_eq!(live.file.rounds[0].attempts[1].out, [1]);
    let stepper = rebuilt(&live.file);
    assert_eq!(points(&stepper), live.points);
    assert_eq!(life_points(&stepper), live.life_points);
    assert_eq!(slots_out(&stepper), live.out);
    // On purpose not the live match's line, which ended verified: this
    // test counts every attempt, attempt 0 too, which was not verified and
    // was fought again, and the stepper keeps the worst status it counted.
    assert_eq!(stepper.match_status(), AttemptStatus::NotVerified);

    let live = live_end(&round_robin_with_leavers());
    let pairs = live.file.rounds.iter().flat_map(|round| &round.pairs);
    assert!(pairs.clone().any(|pair| pair.copy), "a round with a bye");
    let stepper = rebuilt(&live.file);
    assert!(stepper.points().is_empty());
    assert_eq!(life_points(&stepper), live.life_points);
    assert_eq!(slots_out(&stepper), live.out);
    assert_eq!(stepper.match_status(), AttemptStatus::Verified);
}

// ---------------------------------------------------------------------------
// The start and the build phase.
// ---------------------------------------------------------------------------

/// Section 12.5: a file whose layout or wall layout is not one of the
/// table's cannot be rebuilt.
#[test]
fn section_12_5_an_unknown_layout_or_wall_layout_is_not_started() {
    let mut file = file_on(LayoutId::Duel, Vec::new(), Vec::new());
    assert!(Stepper::start(&file, None).is_some());
    file.walls_in_use = WallLayoutId::MAX + 1;
    assert!(Stepper::start(&file, None).is_none());
    file.walls_in_use = 0;
    file.layout = 200;
    assert!(Stepper::start(&file, None).is_none());
}

fn ban(slot: u8, kinds: &[UnitKind]) -> FilePlan {
    let numbers: Vec<u8> = kinds.iter().map(|kind| *kind as u8).collect();
    FilePlan {
        slot,
        nonce: Nonce([slot; 32]),
        plan: encode_ban_list(&numbers),
    }
}

/// R16.10: the stepper bans what the match banned: the vote over the
/// valid lists, not every named kind. R7.11: a player whose list is not
/// valid is out, and their picks do not count.
#[test]
fn r16_10_the_ban_vote_is_applied_and_a_list_that_is_not_valid_puts_its_player_out() {
    let lists = [
        vec![UnitKind::Sniper, UnitKind::Chaff],
        vec![UnitKind::Striker, UnitKind::Dragoon],
        vec![UnitKind::Scout, UnitKind::Shield],
    ];
    let mut bans: Vec<FilePlan> = lists
        .iter()
        .zip(0..)
        .map(|(list, slot)| ban(slot, list))
        .collect();
    // Slot 3 names a kind twice: not valid.
    bans.push(ban(3, &[UnitKind::Ranger, UnitKind::Ranger]));
    let file = file_on(LayoutId::Test8, bans, Vec::new());
    let stepper = Stepper::start(&file, None).expect("a known layout");

    let mut expected = ban_vote(&MATCH, &lists);
    assert_eq!(expected.len(), 4);
    expected.sort();
    assert_eq!(stepper.state().banned, expected);
    assert_eq!(stepper.ban_forfeits(), [Slot(3)]);
    assert_eq!(slots_out(&stepper), [3]);
}

/// Section 13.3: the rounds of a file follow from `Start`, one after the
/// other; a round whose number is not the next one does not.
#[test]
fn section_13_3_a_round_out_of_order_does_not_follow() {
    let mut second = duel_round(Vec::new());
    second.round = 2;
    let file = file_on(LayoutId::Duel, Vec::new(), vec![second]);
    let mut stepper = Stepper::start(&file, None).expect("a duel");
    assert_eq!(
        stepper.begin_round(&file.rounds[0]),
        Err(CannotReplay::OutOfOrder)
    );
}

/// Section 16.9: "A file whose round of a round robin has an attempt and
/// no pairs cannot be replayed to the end." A round with neither (its
/// plans were not valid, or the match ended in it) can. The re-run of a
/// board is handed its pair and does not ask the file for one.
#[test]
fn section_16_9_a_round_of_a_round_robin_with_an_attempt_and_no_pairs_cannot_be_replayed() {
    let file = file_on(
        LayoutId::Rr8,
        Vec::new(),
        vec![robin_round(0..8, Vec::new(), Vec::new())],
    );
    let mut stepper = Stepper::start(&file, None).expect("a round robin");
    assert_eq!(
        stepper.begin_round(&file.rounds[0]),
        Err(CannotReplay::NoPairs)
    );
    let mut for_a_board = Stepper::start(&file, None).expect("a round robin");
    let begun = for_a_board.build_phase(&file.rounds[0]).expect("round 1");
    assert!(begun.pairs.is_empty());
    assert!(begun.nonces.is_some());

    let mut no_attempt = file.clone();
    no_attempt.rounds[0].attempts.clear();
    let mut stepper = Stepper::start(&no_attempt, None).expect("a round robin");
    assert!(stepper.begin_round(&no_attempt.rounds[0]).is_ok());

    // Outside a round robin no round has pairs, and none is asked for.
    let duel = file_on(
        LayoutId::Duel,
        Vec::new(),
        vec![duel_round(vec![attempt(0, AttemptStatus::Verified)])],
    );
    let mut stepper = Stepper::start(&duel, None).expect("a duel");
    let begun = stepper.begin_round(&duel.rounds[0]).expect("round 1");
    assert!(begun.pairs.is_empty());
    assert!(
        stepper
            .boards(&begun, &duel.rounds[0].attempts[0])
            .is_none()
    );
}

/// R7.9: "each revealed plan, in slot order, is decoded, validated and
/// applied", and the battle's seed is made from the match ID, the round,
/// the attempt and the nonces of the plans applied. R8.14: the battle is
/// created from the match state with that seed.
#[test]
fn r7_9_the_battle_of_an_attempt_is_created_from_the_plans_and_the_seed_of_their_nonces() {
    let file = file_on(LayoutId::Duel, Vec::new(), vec![duel_round(Vec::new())]);
    let mut stepper = Stepper::start(&file, None).expect("a duel");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    assert_eq!(begun.round, 1);
    assert_eq!(
        begun.nonces,
        Some(vec![(Slot(0), nonce(0, 1)), (Slot(1), nonce(1, 1))])
    );
    assert!(begun.forfeits.is_empty());

    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    for slot in 0..2 {
        let plan = plan_of(LayoutId::Duel, slot, true);
        apply_plan(&mut state, Slot(slot), &plan).expect("a valid plan");
    }
    assert_eq!(stepper.state(), &state);
    for number in 0..2 {
        let seed = round_seed(&MATCH, 1, number, &[nonce(0, 1), nonce(1, 1)]);
        let held = attempt(number, AttemptStatus::NotVerified);
        let run = stepper.battle(&begun, &held).expect("valid plans");
        assert_eq!(run.battle(), &create_battle(&state, seed));
        assert_eq!(run.battle().tick, 0);
    }
}

/// R7.11: a player whose plan is not valid is out; "if that leaves one
/// team in the match, as in a duel, that team wins ...; either way the
/// battle is not run". Section 13.3: such a round has no attempt, and one
/// a file holds all the same is not replayed. A plan of a player who is
/// out is not looked at afterwards.
#[test]
fn r7_11_a_plan_that_is_not_valid_puts_its_player_out_and_the_round_has_no_battle() {
    let mut round_1 = duel_round(vec![attempt(0, AttemptStatus::Verified)]);
    round_1.plans[1].plan = vec![0xFF; 3];
    let mut round_2 = duel_round(Vec::new());
    round_2.round = 2;
    let file = file_on(LayoutId::Duel, Vec::new(), vec![round_1, round_2]);
    let mut stepper = Stepper::start(&file, None).expect("a duel");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    assert_eq!(begun.nonces, None);
    assert_eq!(begun.forfeits, [Slot(1)]);
    assert!(
        stepper
            .battle(&begun, &file.rounds[0].attempts[0])
            .is_none()
    );
    assert_eq!(out(&stepper), [false, true]);
    // Nothing is run or counted for it.
    stepper.count_round(&begun, &file.rounds[0]);
    assert_eq!(life_points(&stepper), [3_000, 3_000]);

    // Round 2 holds a plan of slot 1 again; it is not looked at, and slot
    // 0's Sniper pack of round 1 cannot be placed a second time.
    let begun = stepper.begin_round(&file.rounds[1]).expect("round 2");
    assert_eq!(begun.forfeits, [Slot(0)]);
}

/// R7.11 with three or more players (A176): "the round goes on without the
/// players who forfeited ...: after a build phase Battle n follows as after
/// any reveal, with no units of a player who forfeited (R8.14) and its
/// seeds made from the nonces of the plans that passed". Section 16.9: "the
/// round's attempts are replayed without them, as the live match fought
/// them".
#[test]
fn r7_11_a_round_of_a_free_for_all_is_replayed_without_the_player_of_a_plan_that_is_not_valid() {
    let mut round = FileRound {
        plans: (0..4)
            .map(|slot| revealed(slot, 1, &plan_of(LayoutId::Ffa4, slot, true)))
            .collect(),
        ..sniper_round(LayoutId::Ffa4, 0..4)
    };
    round.plans[2].plan = vec![0xFF; 3];
    let file = file_on(LayoutId::Ffa4, Vec::new(), vec![round]);
    let mut stepper = Stepper::start(&file, None).expect("a free-for-all");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    assert_eq!(begun.forfeits, [Slot(2)]);
    assert_eq!(slots_out(&stepper), [2]);
    assert_eq!(
        begun.nonces,
        Some(vec![
            (Slot(0), nonce(0, 1)),
            (Slot(1), nonce(1, 1)),
            (Slot(3), nonce(3, 1)),
        ])
    );
    let run = stepper
        .battle(&begun, &file.rounds[0].attempts[0])
        .expect("the round's battle");
    let seed = round_seed(&MATCH, 1, 0, &[nonce(0, 1), nonce(1, 1), nonce(3, 1)]);
    assert_eq!(run.battle(), &create_battle(stepper.state(), seed));
    let owners: Vec<Slot> = run.battle().units.iter().map(|unit| unit.owner).collect();
    assert_eq!(owners, [Slot(0), Slot(1), Slot(3)]);
}

/// R7.11: with three or more players too, "if that leaves one team in the
/// match ... that team wins ...; either way the battle is not run": an
/// attempt such a round holds is not replayed (Q189). And a file written
/// under the rule before A176, whose round with a plan that is not valid
/// has no attempt though the match went on, is replayed as it stands: no
/// battle in that round, and the next round follows.
#[test]
fn r7_11_a_round_whose_plans_ended_the_match_has_no_battle_and_one_without_attempts_is_passed() {
    let invalid = |slots: &[usize], attempts: Vec<FileAttempt>| {
        let mut round = FileRound {
            plans: (0..4)
                .map(|slot| revealed(slot, 1, &plan_of(LayoutId::Ffa4, slot, true)))
                .collect(),
            attempts,
            ..sniper_round(LayoutId::Ffa4, 0..4)
        };
        for slot in slots {
            round.plans[*slot].plan = vec![0xFF; 3];
        }
        round
    };
    // Three of four plans are not valid: one team is left.
    let decided = invalid(&[1, 2, 3], vec![attempt(0, AttemptStatus::Verified)]);
    let file = file_on(LayoutId::Ffa4, Vec::new(), vec![decided]);
    let mut stepper = Stepper::start(&file, None).expect("a free-for-all");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    assert_eq!(begun.forfeits, [Slot(1), Slot(2), Slot(3)]);
    assert_eq!(begun.nonces, None);
    assert!(
        stepper
            .battle(&begun, &file.rounds[0].attempts[0])
            .is_none()
    );

    // The rule before A176: slot 2 is out, the round has no attempt, and
    // round 2 is fought by the three who are left.
    let mut round_2 = FileRound {
        round: 2,
        plans: [0u8, 1, 3]
            .iter()
            .map(|slot| revealed(*slot, 2, &plan_of(LayoutId::Ffa4, *slot, false)))
            .collect(),
        ..sniper_round(LayoutId::Ffa4, 0..0)
    };
    round_2.attempts = vec![attempt(0, AttemptStatus::Verified)];
    let file = file_on(
        LayoutId::Ffa4,
        Vec::new(),
        vec![invalid(&[2], Vec::new()), round_2],
    );
    let mut stepper = Stepper::start(&file, None).expect("a free-for-all");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    assert_eq!(begun.forfeits, [Slot(2)]);
    stepper.count_round(&begun, &file.rounds[0]);
    let begun = stepper.begin_round(&file.rounds[1]).expect("round 2");
    assert!(begun.forfeits.is_empty());
    assert_eq!(slots_out(&stepper), [2]);
    let run = stepper
        .battle(&begun, &file.rounds[1].attempts[0])
        .expect("the battle of round 2");
    let owners: Vec<Slot> = run.battle().units.iter().map(|unit| unit.owner).collect();
    assert_eq!(owners, [Slot(0), Slot(1), Slot(3)]);
}

/// Section 16.9: "In a free-for-all and a round robin, a player who is in
/// the match and has no plan in a round's list is out from the start of
/// that round"; nobody forfeited, and the round has its battle. "A duel's
/// file ends in the round a player goes out": on the other layouts nobody
/// is put out for a plan the round does not hold.
#[test]
fn section_16_9_a_player_with_no_plan_is_out_of_a_round_of_the_larger_battles() {
    let file = file_on(
        LayoutId::Ffa4,
        Vec::new(),
        vec![sniper_round(LayoutId::Ffa4, 0..3)],
    );
    let mut free_for_all = Stepper::start(&file, None).expect("a free-for-all");
    let begun = free_for_all.begin_round(&file.rounds[0]).expect("round 1");
    assert_eq!(slots_out(&free_for_all), [3]);
    assert!(begun.forfeits.is_empty());
    assert!(
        free_for_all
            .battle(&begun, &file.rounds[0].attempts[0])
            .is_some()
    );

    let pairs = vec![pair(1, 0, 1, false)];
    let file = file_on(
        LayoutId::Rr8,
        Vec::new(),
        vec![robin_round(0..6, pairs, Vec::new())],
    );
    let mut round_robin = Stepper::start(&file, None).expect("a round robin");
    let begun = round_robin.begin_round(&file.rounds[0]).expect("round 1");
    assert_eq!(slots_out(&round_robin), [6, 7]);
    assert!(begun.forfeits.is_empty());
    // The re-run of a board reads the round in the same way.
    let mut for_a_board = Stepper::start(&file, None).expect("a round robin");
    for_a_board.build_phase(&file.rounds[0]).expect("round 1");
    assert_eq!(slots_out(&for_a_board), [6, 7]);

    for layout_id in [LayoutId::Test8, LayoutId::Duel] {
        let file = file_on(layout_id, Vec::new(), vec![sniper_round(layout_id, 0..1)]);
        let mut stepper = Stepper::start(&file, None).expect("a known layout");
        stepper.begin_round(&file.rounds[0]).expect("round 1");
        assert!(slots_out(&stepper).is_empty(), "{layout_id:?}");
    }
}

// ---------------------------------------------------------------------------
// An attempt's battle, and what it changes.
// ---------------------------------------------------------------------------

/// Section 16.9: "Before a replay creates an attempt's battle or boards,
/// it puts out every player of that attempt's `out` who is not out yet:
/// their plans stay applied, they have no units (R8.14)". The battle's seed
/// still holds the nonce of the plan they revealed (R7.9).
#[test]
fn section_16_9_the_players_of_an_attempts_out_are_put_out_before_its_battle() {
    let first = attempt(0, AttemptStatus::NotVerified);
    let second = FileAttempt {
        out: vec![1],
        ..attempt(1, AttemptStatus::Verified)
    };
    let file = file_on(
        LayoutId::Duel,
        Vec::new(),
        vec![duel_round(vec![first, second])],
    );
    let mut stepper = Stepper::start(&file, None).expect("a duel");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    let attempts = &file.rounds[0].attempts;
    let run = stepper.battle(&begun, &attempts[0]).expect("valid plans");
    assert!(run.battle().units.iter().any(|unit| unit.owner == Slot(1)));
    assert!(slots_out(&stepper).is_empty());

    let mut state = stepper.state().clone();
    put_out(&mut state, Slot(1));
    let seed = round_seed(&MATCH, 1, 1, &[nonce(0, 1), nonce(1, 1)]);
    let run = stepper.battle(&begun, &attempts[1]).expect("valid plans");
    assert_eq!(run.battle(), &create_battle(&state, seed));
    assert!(run.battle().units.iter().all(|unit| unit.owner == Slot(0)));
    assert!(!run.battle().units.is_empty());
    assert_eq!(slots_out(&stepper), [1]);
    let packs = |slot| stepper.state().player(Slot(slot)).map(|p| p.packs.len());
    assert_eq!(packs(1), Some(1), "the plan stays applied");
}

/// Section 16.9: "After the last round it puts out every player of
/// `out_at_end`."
#[test]
fn section_16_9_the_players_of_out_at_end_are_out_after_the_last_round() {
    let mut file = file_on(LayoutId::Ffa4, Vec::new(), Vec::new());
    file.out_at_end = vec![1, 3];
    let mut stepper = Stepper::start(&file, None).expect("a free-for-all");
    assert!(slots_out(&stepper).is_empty());
    stepper.finish(&file);
    assert_eq!(slots_out(&stepper), [1, 3]);
}

/// Section 7.5: "LP changes are applied in exactly one case: the round is
/// verified". The Result screen's status line follows the status the file
/// recorded.
#[test]
fn section_7_5_only_a_verified_attempt_changes_life_points() {
    let round = sniper_round(LayoutId::Duel, 0..2);
    let file = file_on(LayoutId::Duel, Vec::new(), vec![round]);
    let mut stepper = Stepper::start(&file, None).expect("a duel");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    let held = attempt(0, AttemptStatus::NotVerified);
    let mut first = stepper.battle(&begun, &held).expect("valid plans");
    first.run_to_end();
    let counted = stepper.count(AttemptStatus::NotVerified, first.battle());
    assert_eq!(counted.confirmation, Confirmation::NotVerified);
    assert_eq!(counted.points, None);
    assert_eq!(life_points(&stepper), [3_000, 3_000]);
    assert!(
        counted
            .lp
            .iter()
            .all(|change| change.before == change.after)
    );

    let held = attempt(1, AttemptStatus::Verified);
    let mut second = stepper.battle(&begun, &held).expect("valid plans");
    second.run_to_end();
    let counted = stepper.count(AttemptStatus::Verified, second.battle());
    assert_eq!(counted.confirmation, Confirmation::Verified);
    assert_eq!(counted.result, round_result(second.battle()));
    assert_eq!(counted.result.winner_team, Some(TeamId(0)));
    // R8.16: the Sniper that stands costs the loser its 100.
    assert_eq!(life_points(&stepper), [3_000, 2_900]);
    let changes: Vec<(u8, i32, i32)> = counted
        .lp
        .iter()
        .map(|change| (change.player.0, change.before, change.after))
        .collect();
    assert_eq!(changes, [(0, 3_000, 3_000), (1, 3_000, 2_900)]);
}

/// Section 13.7: "verified while every finished round was; otherwise not
/// verified if the last attempt of some round was not verified, and not
/// confirmed if none was but one was not confirmed". A not-verified attempt
/// stays in the line whatever is counted after it.
#[test]
fn section_13_7_the_match_line_over_the_attempts_counted() {
    use AttemptStatus::{NotConfirmed, NotVerified, Verified};
    let file = file_on(LayoutId::Duel, Vec::new(), vec![duel_round(Vec::new())]);
    // The line after each of the statuses is counted, in order.
    let lines = |statuses: &[AttemptStatus]| -> Vec<AttemptStatus> {
        let mut stepper = Stepper::start(&file, None).expect("a duel");
        let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
        let held = attempt(0, NotVerified);
        let run = stepper.battle(&begun, &held).expect("valid plans");
        assert_eq!(stepper.match_status(), Verified);
        statuses
            .iter()
            .map(|status| {
                let counted = stepper.count(*status, run.battle());
                assert_eq!(
                    counted.confirmation == Confirmation::NotConfirmed,
                    *status == NotConfirmed
                );
                stepper.match_status()
            })
            .collect()
    };
    assert_eq!(
        lines(&[Verified, NotConfirmed, Verified]),
        [Verified, NotConfirmed, NotConfirmed]
    );
    assert_eq!(
        lines(&[Verified, NotVerified, NotConfirmed, NotConfirmed, Verified]),
        [Verified, NotVerified, NotVerified, NotVerified, NotVerified]
    );
    assert_eq!(
        lines(&[NotConfirmed, NotVerified, NotConfirmed]),
        [NotConfirmed, NotVerified, NotVerified]
    );
}

/// R16.3: "In a free-for-all no player has LP", and after a round that
/// counts "every player who was in the battle gains the sum of the unit
/// values ... of their own units alive in the final state"; points change
/// only after a verified attempt (section 16.9).
#[test]
fn r16_3_a_free_for_all_gains_points_and_takes_no_life_points() {
    let file = file_on(
        LayoutId::Ffa4,
        Vec::new(),
        vec![sniper_round(LayoutId::Ffa4, 0..4)],
    );
    let mut stepper = Stepper::start(&file, None).expect("a free-for-all");
    assert_eq!(points(&stepper), [0; 4]);
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    let held = &file.rounds[0].attempts[0];
    let mut run = stepper.battle(&begun, held).expect("valid plans");
    run.run_to_end();

    let counted = stepper.count(AttemptStatus::NotVerified, run.battle());
    assert!(counted.lp.is_empty());
    let changes = counted.points.expect("the points of a free-for-all");
    let seen: Vec<(u8, u32, u32)> = changes
        .iter()
        .map(|change| (change.player.0, change.before, change.after))
        .collect();
    assert_eq!(seen, [(0, 0, 0), (1, 0, 0), (2, 0, 0), (3, 0, 0)]);
    assert_eq!(points(&stepper), [0; 4]);

    let counted = stepper.count(AttemptStatus::Verified, run.battle());
    assert!(counted.lp.is_empty());
    let changes = counted.points.expect("the points of a free-for-all");
    let seen: Vec<(u8, u32, u32)> = changes
        .iter()
        .map(|change| (change.player.0, change.before, change.after))
        .collect();
    // Section 12.2: a Sniper's unit value is 100.
    assert_eq!(seen, [(0, 0, 100), (1, 0, 0), (2, 0, 0), (3, 0, 0)]);
    assert_eq!(points(&stepper), [100, 0, 0, 0]);
    assert_eq!(life_points(&stepper), [3_000; 4]);
    assert!(slots_out(&stepper).is_empty());
}

/// R16.3: "A round's result lists no LP loss there, in a live match and in
/// a replay of its match file alike" (A175), though R8.16 by itself lists
/// one for every player who lost the battle.
#[test]
fn r16_3_a_replayed_free_for_all_round_lists_no_life_point_loss() {
    let file = file_on(
        LayoutId::Ffa4,
        Vec::new(),
        vec![sniper_round(LayoutId::Ffa4, 0..4)],
    );
    let mut stepper = Stepper::start(&file, None).expect("a free-for-all");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    let held = &file.rounds[0].attempts[0];
    let mut run = stepper.battle(&begun, held).expect("valid plans");
    run.run_to_end();
    assert!(!round_result(run.battle()).lp_losses.is_empty());

    for status in [AttemptStatus::NotVerified, AttemptStatus::Verified] {
        let counted = stepper.count(status, run.battle());
        assert_eq!(counted.result.lp_losses, []);
        assert_eq!(counted.result.outcome, round_result(run.battle()).outcome);
    }
    assert_eq!(result_on(LayoutId::Ffa4, None, run.battle()).lp_losses, []);
    // A duel's result keeps what R8.16 lists.
    assert_eq!(
        result_on(LayoutId::Duel, None, run.battle()),
        round_result(run.battle())
    );
}

/// The stepper after round 1 of a match on `layout_id` is counted without
/// being shown, as the re-run counts the rounds before the one it wants:
/// slot 0 fielded a Sniper against nobody, and the round was verified.
fn after_a_round_counted_unseen(layout_id: LayoutId) -> Stepper {
    let seats = layout(layout_id).seats.len() as u8;
    let file = file_on(
        layout_id,
        Vec::new(),
        vec![sniper_round(layout_id, 0..seats)],
    );
    let mut stepper = Stepper::start(&file, None).expect("a known layout");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    stepper.count_round(&begun, &file.rounds[0]);
    assert!(slots_out(&stepper).is_empty());
    stepper
}

/// Section 16.9: "in every mode the verified attempt of each earlier round is
/// run again first and counted". A free-for-all gives slot 0 the points of
/// its Sniper, 100, and takes no life points (R16.3); on a layout with life
/// points the same round costs every other player 100 (R8.16).
#[test]
fn section_16_9_an_earlier_round_is_counted_unseen_in_a_free_for_all_too() {
    let stepper = after_a_round_counted_unseen(LayoutId::Ffa4);
    assert_eq!(life_points(&stepper), [3_000; 4]);
    assert_eq!(points(&stepper), [100, 0, 0, 0]);
    let stepper = after_a_round_counted_unseen(LayoutId::Test8);
    let mut with_life_points = vec![2_900; 8];
    with_life_points[0] = 3_000;
    assert_eq!(life_points(&stepper), with_life_points);
}

/// The players of `stepper` in `slots` hold `card` since round 1.
fn give(stepper: &mut Stepper, card: Card, slots: &[usize]) {
    for slot in slots {
        stepper.state.players[*slot].cards.push(HeldCard {
            card,
            kind: None,
            tech: None,
            round: 1,
            used: false,
        });
    }
}

fn gold(stepper: &Stepper) -> Vec<u32> {
    stepper.state().players.iter().map(|p| p.gold).collect()
}

/// R20.11: Consolation Fund gives "50 when the battle on the holder's board
/// ended with living units of exactly one team, and not theirs", in a round
/// robin on the board the player fights on as themselves, and only after an
/// attempt that counts. Section 16.9: an earlier round counted for a
/// re-run gives it too.
///
/// Slots 0, 2, 4 and 6 field a Sniper and the others nothing. Slot 0 fights
/// slot 1 and slot 2 slot 3; slot 4 fights a copy of slot 1, who has lost on
/// their own board already and gets nothing more for the copy.
#[test]
fn r20_11_a_round_robins_loser_gets_the_consolation_of_their_own_board_once() {
    let pairs = vec![
        pair(1, 0, 1, false),
        pair(2, 2, 3, false),
        pair(3, 4, 1, true),
    ];
    let mut round = robin_round(0..5, pairs, Vec::new());
    for plan in &mut round.plans {
        let sniper = plan.slot % 2 == 0;
        *plan = revealed(plan.slot, 1, &plan_of(LayoutId::Rr8, plan.slot, sniper));
    }
    let file = file_on(LayoutId::Rr8, Vec::new(), vec![round]);
    let started = || {
        let mut stepper = Stepper::start(&file, None).expect("a round robin");
        let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
        give(&mut stepper, Card::ConsolationFund, &[0, 1, 2, 3, 4]);
        (stepper, begun)
    };
    // Slots 1 and 3 lost: 50 each.
    let (mut stepper, begun) = started();
    let mut expected = gold(&stepper);
    expected[1] += 50;
    expected[3] += 50;
    let held = &file.rounds[0].attempts[0];
    let mut boards = stepper.boards(&begun, held).expect("three boards");
    for board in &mut boards {
        board.run.run_to_end();
    }
    let ended: Vec<_> = boards
        .iter()
        .map(|board| (board.pair, board.run.battle()))
        .collect();
    let before = gold(&stepper);
    stepper.count_boards(AttemptStatus::NotVerified, &ended);
    assert_eq!(gold(&stepper), before);
    stepper.count_boards(AttemptStatus::Verified, &ended);
    assert_eq!(gold(&stepper), expected);

    let (mut unseen, begun) = started();
    unseen.count_round(&begun, &file.rounds[0]);
    assert_eq!(gold(&unseen), expected);
    assert_eq!(unseen.state(), stepper.state());
}

/// R20.11: Consolation Fund "gives nothing after a draw, a timeout and in a
/// free-for-all"; Salvage Rights gives in every mode, here nothing, because
/// slot 0's Sniper destroyed nothing.
#[test]
fn r20_11_a_free_for_all_gives_no_consolation() {
    let file = file_on(
        LayoutId::Ffa4,
        Vec::new(),
        vec![sniper_round(LayoutId::Ffa4, 0..4)],
    );
    let mut stepper = Stepper::start(&file, None).expect("a free-for-all");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    give(&mut stepper, Card::ConsolationFund, &[0, 1, 2, 3]);
    give(&mut stepper, Card::SalvageRights, &[0, 1, 2, 3]);
    let before = gold(&stepper);
    stepper.count_round(&begun, &file.rounds[0]);
    assert_eq!(points(&stepper), [100, 0, 0, 0]);
    assert_eq!(gold(&stepper), before);
}

// ---------------------------------------------------------------------------
// A round robin's boards.
// ---------------------------------------------------------------------------

/// Round 1 of a round robin of seven: slot 7 reveals no plan, so slot 6
/// has the bye and fights a copy of slot 0 (R16.5); slot 5 went out after
/// the pairs were worked out.
fn round_of_seven() -> MatchFile {
    let pairs = vec![
        pair(1, 0, 1, false),
        pair(2, 2, 3, false),
        pair(3, 4, 5, false),
        pair(4, 6, 0, true),
    ];
    file_on(
        LayoutId::Rr8,
        Vec::new(),
        vec![robin_round(0..7, pairs, vec![5])],
    )
}

/// Section 16.9: "A round robin's pairs are those of the round's `pairs`;
/// a replay works none out", and each board is created by R16.6 after the
/// players of the attempt's `out` are put out: such a player "has no units
/// on their board, which is fought all the same".
#[test]
fn r16_6_the_boards_of_an_attempt_are_those_of_the_files_pairs() {
    let file = round_of_seven();
    let held = &file.rounds[0].attempts[0];
    let mut stepper = Stepper::start(&file, None).expect("a round robin");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    let pairs: Vec<PairingBoard> = file.rounds[0]
        .pairs
        .iter()
        .map(|pair| PairingBoard::from(*pair))
        .collect();
    assert_eq!(begun.pairs, pairs);
    assert_eq!(slots_out(&stepper), [7], "slot 7 revealed no plan");
    // A round robin's attempt is fought on boards, not in one battle,
    // and asking for one puts nobody out.
    assert!(stepper.battle(&begun, held).is_none());
    assert_eq!(slots_out(&stepper), [7]);

    let nonces = begun.nonces.clone().expect("valid plans");
    let mut state = stepper.state().clone();
    put_out(&mut state, Slot(5));
    let boards = stepper.boards(&begun, held).expect("valid plans");
    assert_eq!(slots_out(&stepper), [5, 7]);
    assert_eq!(boards.len(), 4);
    for (board, pair) in boards.iter().zip(&pairs) {
        let (seed, expected) = create_board(&state, &MATCH, held.attempt, pair, &nonces);
        assert_eq!(board.pair, *pair);
        assert_eq!(board.seed, seed);
        assert_eq!(board.run.battle(), &expected);
    }
    let owners = |board: usize| -> Vec<u8> {
        let mut owners: Vec<u8> = boards[board]
            .run
            .battle()
            .units
            .iter()
            .map(|unit| unit.owner.0)
            .collect();
        owners.dedup();
        owners
    };
    assert_eq!(owners(0), [0, 1]);
    assert_eq!(owners(2), [4], "slot 5 is out and has no units");
    assert_eq!(owners(3), [0, 6], "the copy of slot 0 and slot 6");
}

/// R16.8: "LP changes are applied, all at once, only when the round is
/// verified." R16.5: on a copy's board "only the real player's LP can
/// change". Each board's result is that of R8.16 between its two players.
#[test]
fn r16_8_the_boards_of_a_verified_attempt_change_life_points_all_at_once() {
    let file = round_of_seven();
    let held = &file.rounds[0].attempts[0];
    let mut stepper = Stepper::start(&file, None).expect("a round robin");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    let mut boards = stepper.boards(&begun, held).expect("valid plans");
    for board in &mut boards {
        board.run.run_to_end();
        assert!(board.run.is_over());
    }
    let ended: Vec<(PairingBoard, &BattleState)> = boards
        .iter()
        .map(|board| (board.pair, board.run.battle()))
        .collect();

    let counted = stepper.count_boards(AttemptStatus::NotConfirmed, &ended);
    assert_eq!(counted.confirmation, Confirmation::NotConfirmed);
    assert_eq!(life_points(&stepper), [3_000; 8]);
    assert_eq!(stepper.match_status(), AttemptStatus::NotConfirmed);

    // What each player loses on the board they are a real player of.
    let mut expected = [3_000; 8];
    for (pair, battle) in &ended {
        for loss in &round_result(battle).lp_losses {
            if !(pair.copy && loss.slot == pair.seat1) {
                expected[usize::from(loss.slot.0)] -= loss.loss;
            }
        }
    }
    let counted = stepper.count_boards(AttemptStatus::Verified, &ended);
    assert_eq!(counted.confirmation, Confirmation::Verified);
    assert_eq!(life_points(&stepper), expected);
    let results: Vec<_> = ended
        .iter()
        .map(|(pair, battle)| board_result(pair, battle))
        .collect();
    assert_eq!(counted.results, results);
    let after: Vec<i32> = counted.lp.iter().map(|change| change.after).collect();
    assert_eq!(after, expected);
    assert!(counted.lp.iter().all(|change| change.before == 3_000));
    // Slot 5 was out when the boards were created: slot 4's Sniper won
    // their board against nobody, and R8.16 takes life points only from
    // the players of a battle. Slot 0 lost only what its own board cost,
    // whatever became of its copy.
    assert_eq!(results[2].winner_team, Some(TeamId(4)));
    assert!(results[2].lp_losses.iter().all(|loss| loss.loss == 0));
    assert_eq!(expected[5], 3_000);
    let own_board: i32 = results[0]
        .lp_losses
        .iter()
        .filter(|loss| loss.slot == Slot(0))
        .map(|loss| loss.loss)
        .sum();
    assert_eq!(expected[0], 3_000 - own_board);
    assert!(results[3].lp_losses.iter().all(|loss| loss.slot == Slot(6)));
}

/// Section 16.9: the re-run of a round robin's board "puts out the players
/// it was handed and creates the board of the pair it was handed, by
/// R16.6"; their plans stay applied.
#[test]
fn r16_6_a_board_is_created_from_the_pair_and_the_players_out_handed_in() {
    let file = file_on(
        LayoutId::Rr8,
        Vec::new(),
        vec![robin_round(0..8, Vec::new(), Vec::new())],
    );
    let handed = PairingBoard {
        board: 2,
        seat0: Slot(4),
        seat1: Slot(5),
        copy: false,
    };
    let mut stepper = Stepper::start(&file, None).expect("a round robin");
    let begun = stepper.build_phase(&file.rounds[0]).expect("round 1");
    let nonces = begun.nonces.clone().expect("valid plans");
    let mut state = stepper.state().clone();
    put_out(&mut state, Slot(5));
    let (_, expected) = create_board(&state, &MATCH, 1, &handed, &nonces);
    let run = stepper
        .board(&begun, 1, &handed, &[Slot(5)])
        .expect("valid plans");
    assert_eq!(run.battle(), &expected);
    // The player who is out has no units on the board; the other does.
    assert!(run.battle().units.iter().all(|unit| unit.owner != Slot(5)));
    assert!(!run.battle().units.is_empty());
}

// ---------------------------------------------------------------------------
// The battle run.
// ---------------------------------------------------------------------------

/// A real battle: both players of a duel field a Chaff pack and a Sniper.
fn a_battle(corrupt_tick: Option<u32>) -> BattleRun {
    // The Chaff packs near the middle line, a Sniper behind each.
    let plan = |slot: u8, chaff: i32, sniper: i32| RoundPlan {
        packs: vec![
            pack(LayoutId::Duel, slot, UnitKind::Chaff, 1, chaff, 800),
            pack(LayoutId::Duel, slot, UnitKind::Sniper, 19, sniper, 900),
        ],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let round = FileRound {
        round: 1,
        plans: vec![
            revealed(0, 1, &plan(0, 380, 300)),
            revealed(1, 1, &plan(1, 100, 180)),
        ],
        pairs: Vec::new(),
        attempts: Vec::new(),
        out_at_build: Vec::new(),
    };
    let file = file_on(LayoutId::Duel, Vec::new(), vec![round]);
    let mut stepper = Stepper::start(&file, corrupt_tick).expect("a duel");
    let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
    let held = attempt(0, AttemptStatus::Verified);
    stepper.battle(&begun, &held).expect("valid plans")
}

/// The ticks at which a digest is due while `run` runs to its end, each
/// with its digest.
fn digests_of(mut run: BattleRun) -> Vec<(u32, StateDigest)> {
    let mut digests = Vec::new();
    let mut bytes = Vec::new();
    run.run_to(None, |run| {
        if run.digest_due() {
            assert_eq!(run.digest(&mut bytes), digest_of(run.battle()));
            digests.push((run.battle().tick, run.digest(&mut bytes)));
        }
    });
    assert!(run.is_over());
    digests
}

/// R6.28: a digest is taken "at tick 0, after every tick whose new count
/// is a multiple of 30, and of the final state", once for a tick that is
/// both. R8.15: the battle ends, and no tick runs after its end.
#[test]
fn r6_28_a_digest_is_due_at_tick_0_every_30_ticks_and_at_the_end() {
    let mut run = a_battle(None);
    assert!(run.digest_due());
    assert!(!run.is_over());
    assert!(run.tick());
    assert!(!run.digest_due());
    run.run_to_end();
    assert!(run.is_over());
    assert!(run.digest_due());
    let final_tick = run.battle().tick;
    assert!(!run.tick());
    assert_eq!(run.into_battle().tick, final_tick);

    let ticks: Vec<u32> = digests_of(a_battle(None)).iter().map(|d| d.0).collect();
    assert!(final_tick > 60, "the battle is a real one");
    let mut expected: Vec<u32> = (0..=final_tick)
        .filter(|tick| tick.is_multiple_of(30))
        .collect();
    if !final_tick.is_multiple_of(30) {
        expected.push(final_tick);
    }
    assert_eq!(ticks, expected);
}

/// Section 13.5: "An attempt with `status` 4 is run to the tick the file
/// records": its battle is left at that tick although it is not over. An
/// attempt that finished has no such tick.
#[test]
fn section_13_5_a_battle_that_never_finished_is_run_to_the_tick_the_file_records() {
    let unfinished = FileAttempt {
        final_tick: 45,
        digest: StateDigest([0; 16]),
        ..attempt(0, AttemptStatus::NotFinished)
    };
    assert_eq!(stop_tick(&unfinished), Some(45));
    for status in [
        AttemptStatus::Verified,
        AttemptStatus::NotVerified,
        AttemptStatus::NotConfirmed,
    ] {
        assert_eq!(stop_tick(&attempt(0, status)), None);
    }

    let mut run = a_battle(None);
    let mut seen = Vec::new();
    run.run_to(stop_tick(&unfinished), |run| seen.push(run.battle().tick));
    assert_eq!(seen, (0..=45).collect::<Vec<u32>>());
    assert_eq!(run.battle().tick, 45);
    assert!(!run.is_over());
    assert!(run.is_done(Some(45)));
    assert!(!run.is_done(None));
    // A run that is already there is seen once and runs no tick.
    let mut visits = 0;
    run.run_to(Some(45), |_| visits += 1);
    assert_eq!((run.battle().tick, visits), (45, 1));
}

/// Section 13.7: the fault is applied "when the tick count becomes that
/// tick", before that tick's digest is taken; for tick 0, when the battle
/// is created. Every digest before that tick is the honest run's, and that
/// tick's is not.
#[test]
fn section_13_7_every_battle_of_the_stepper_goes_through_the_fault_injection() {
    let honest = digests_of(a_battle(None));
    let at_start = digests_of(a_battle(Some(0)));
    assert_ne!(at_start[0], honest[0]);
    let at_30 = digests_of(a_battle(Some(30)));
    assert_eq!(at_30[0], honest[0]);
    assert_eq!(at_30[1].0, 30);
    assert_ne!(at_30[1], honest[1]);
    // A tick at which no digest is due: the next digest shows it.
    let at_31 = digests_of(a_battle(Some(31)));
    assert_eq!(at_31[..2], honest[..2]);
    assert_ne!(at_31[2], honest[2]);
}

/// Section 13.7: the boards of a round robin go through the fault
/// injection too, each of them, and so does the board of the re-run.
#[test]
fn section_13_7_every_board_goes_through_the_fault_injection() {
    let file = round_of_seven();
    let held = &file.rounds[0].attempts[0];
    let boards_with = |corrupt_tick: Option<u32>| {
        let mut stepper = Stepper::start(&file, corrupt_tick).expect("a round robin");
        let begun = stepper.begin_round(&file.rounds[0]).expect("round 1");
        let boards = stepper.boards(&begun, held).expect("valid plans");
        let handed = boards[0].pair;
        let alone = stepper
            .board(&begun, held.attempt, &handed, &[])
            .expect("valid plans");
        let mut digests: Vec<StateDigest> = boards
            .iter()
            .map(|board| digest_of(board.run.battle()))
            .collect();
        digests.push(digest_of(alone.battle()));
        digests
    };
    let honest = boards_with(None);
    let corrupted = boards_with(Some(0));
    assert_eq!(honest.len(), 5);
    for (honest, corrupted) in honest.iter().zip(&corrupted) {
        assert_ne!(honest, corrupted);
    }
    // The board built alone is the first of the attempt's boards.
    assert_eq!(honest[4], honest[0]);
    assert_eq!(corrupted[4], corrupted[0]);
}
