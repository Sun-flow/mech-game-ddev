//! `mech-harness verify FILE` (SPECS.md section 13.5): "the same, comparing
//! each attempt's final tick and final digest against those recorded in the
//! file (attempts with `status` 4 are not compared), each AI seat's plans
//! against the builder's, and, where the file says the match was decided on
//! life points, that the replayed life points decide it the same way; exits
//! with status 1 on any difference."

mod common;

use ai::Opponent;
use common::{
    battle_of, battle_with, duel_file, fight, file_plan, harness, life_points, nonce, people,
    played_on, round_1_plan, state_after_round_1_plans, write_match_file,
};
use protocol::StateDigest;
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, MatchFile, MatchOutcome, NOBODY,
};
use protocol::message::{AiLevel, SeatKind};
use protocol::plan::encode_round_plan;
use sim::rules::{
    MatchDecision, MatchState, RoundOutcome, apply_plan, apply_round_result, begin_round,
    match_decision, new_match,
};
use sim::{LayoutId, RoundPlan, Slot, UnitKind, WallLayoutId};
use std::process::{Child, Command, Output, Stdio};

/// What `verify` printed and how it exited.
struct Verified {
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

fn verify(name: &str, file: &MatchFile) -> Verified {
    let path = write_match_file(name, file);
    let output = harness(&["verify", &path]);
    let run = harness(&["run", &path]);
    let verified = Verified {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    };
    // "The same": what `verify` prints is what `run` prints.
    assert_eq!(verified.stdout, String::from_utf8_lossy(&run.stdout));
    verified
}

/// A file of one round of two people whose recorded attempt is the one the
/// replay gives.
fn true_file() -> MatchFile {
    let state = state_after_round_1_plans();
    let fought = fight(battle_of(&state, 1, 0));
    duel_file(vec![FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan(1, 1, &round_1_plan(1)),
        ],
        pairs: Vec::new(),
        attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
        out_at_build: Vec::new(),
    }])
}

fn attempt_of(file: &mut MatchFile) -> &mut FileAttempt {
    &mut file.rounds[0].attempts[0]
}

#[test]
fn section_13_5_a_file_whose_attempts_replay_as_recorded_verifies() {
    let verified = verify("verify-true", &true_file());
    assert_eq!(verified.status, Some(0), "{}", verified.stderr);
    assert!(verified.stdout.ends_with("end unfinished - -\n"));
}

/// AC153 (R22.4, R22.10): the copy of a match a player shares, the file
/// with the names of the players who agreed alone (here the sender's) and
/// with `started` 0, replays as the file does: what is fetched from the service can be verified.
#[test]
fn ac153_a_shared_copy_of_a_match_verifies() {
    let (_, mut file) = played_on("verify-shared-source", "duel", 11, 3);
    assert!(!file.rounds.is_empty());
    for (seat, name) in file.seats.iter_mut().zip(["Kestrel", "Halcyon"]) {
        seat.name = name.to_string();
    }
    file.started = 1_798_797_000_000;
    let whole = verify("verify-shared-whole", &file);
    assert_eq!(whole.status, Some(0), "{}", whole.stderr);

    let mut copy = file.shared_copy(&[file.seats[0].slot]);
    assert_eq!(copy.seats[0].name, "Kestrel");
    assert_eq!(copy.started, 0);
    let shared = verify("verify-shared-copy", &copy);
    assert_eq!(shared.status, Some(0), "{}", shared.stderr);
    assert_eq!(shared.stdout, whole.stdout);

    // A copy someone changed does not.
    copy.rounds[0].attempts[0].digest.0[0] ^= 1;
    assert_eq!(verify("verify-shared-changed", &copy).status, Some(1));
}

#[test]
fn section_13_5_a_different_final_digest_fails_with_status_1() {
    let mut file = true_file();
    attempt_of(&mut file).digest.0[3] ^= 1;
    let verified = verify("verify-digest", &file);
    assert_eq!(verified.status, Some(1));
    assert!(!verified.stderr.is_empty());
}

#[test]
fn section_13_5_a_different_final_tick_fails_with_status_1() {
    let mut file = true_file();
    attempt_of(&mut file).final_tick += 1;
    assert_eq!(verify("verify-tick", &file).status, Some(1));
}

/// Attempts that are not verified are compared too: only status 4 is not.
#[test]
fn section_13_5_an_attempt_of_status_2_or_3_is_compared() {
    for status in [AttemptStatus::NotVerified, AttemptStatus::NotConfirmed] {
        let mut file = true_file();
        attempt_of(&mut file).status = status;
        assert_eq!(verify("verify-status-2-3", &file).status, Some(0));
        attempt_of(&mut file).final_tick -= 1;
        assert_eq!(verify("verify-status-2-3", &file).status, Some(1));
    }
}

/// "Attempts with `status` 4 are not compared."
#[test]
fn section_13_5_an_attempt_of_status_4_is_not_compared() {
    let mut file = true_file();
    *attempt_of(&mut file) = FileAttempt {
        attempt: 0,
        final_tick: 61,
        digest: StateDigest([0; 16]),
        status: AttemptStatus::NotFinished,
        out: Vec::new(),
    };
    let verified = verify("verify-status-4", &file);
    assert_eq!(verified.status, Some(0), "{}", verified.stderr);
}

/// A duel of a person in slot 0 and an AI seat in slot 1 whose level is
/// `builder`, round 1, with the AI's plan as `ai_plan` says.
fn ai_file(builder: AiLevel, ai_plan: impl FnOnce(&MatchState) -> Vec<u8>) -> MatchFile {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    // R8.31: the AI plans from the state at the start of the build phase.
    let ai_bytes = ai_plan(&state);
    apply_plan(&mut state, Slot(0), &round_1_plan(0)).expect("the person's plan is valid");
    let ai_round_plan =
        protocol::plan::decode_round_plan(&ai_bytes).expect("the AI's plan decodes");
    apply_plan(&mut state, Slot(1), &ai_round_plan).expect("the AI's plan is valid");
    let fought = fight(battle_of(&state, 1, 0));
    let mut file = duel_file(vec![FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            FilePlan {
                slot: 1,
                nonce: nonce(1, 1),
                plan: ai_bytes,
            },
        ],
        pairs: Vec::new(),
        attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
        out_at_build: Vec::new(),
    }]);
    file.seats = people();
    file.seats[1].kind = SeatKind::Ai;
    file.seats[1].builder = builder;
    file
}

/// The plan the level makes for slot 1 in round 1 (R8.31), when the other
/// player has placed nothing yet (R19.5).
fn builders_plan(state: &MatchState, builder: AiLevel) -> Vec<u8> {
    encode_round_plan(&ai::plan_round(
        state,
        &common::MATCH,
        Slot(1),
        builder,
        &Opponent::nothing(),
    ))
}

/// Section 13.3: "a replay also produces them again from R8.31, at the
/// level of the seat's `builder` and with the opponent that level reads
/// (R19.5), and compares".
#[test]
fn section_13_5_an_ai_seat_whose_plan_is_its_builders_verifies() {
    for builder in [
        AiLevel::Random,
        AiLevel::Easy,
        AiLevel::Medium,
        AiLevel::Hard,
    ] {
        let file = ai_file(builder, |state| builders_plan(state, builder));
        let verified = verify("verify-ai-plan", &file);
        assert_eq!(verified.status, Some(0), "{builder:?}: {}", verified.stderr);
    }
}

/// An AI seat whose plan is valid but not its builder's is a difference.
#[test]
fn section_13_5_an_ai_seat_with_another_plan_fails_with_status_1() {
    let file = ai_file(AiLevel::Random, |_| {
        encode_round_plan(&sim::RoundPlan {
            packs: vec![common::pack(
                1,
                sim::UnitKind::Sniper,
                1,
                common::in_zone(1, 100, 100),
            )],
            techs: Vec::new(),
            levels: Vec::new(),
            ..sim::RoundPlan::default()
        })
    });
    let verified = verify("verify-ai-other-plan", &file);
    assert_eq!(verified.status, Some(1));
    // A person's plan is never compared: the same plan in a person's seat
    // verifies.
    let mut as_person = file.clone();
    as_person.seats = people();
    assert_eq!(verify("verify-person-plan", &as_person).status, Some(0));
}

/// "Where the file says the match was decided on life points, that the
/// replayed life points decide it the same way."
#[test]
fn section_13_5_a_life_point_decision_the_replay_does_not_give_fails() {
    let mut file = true_file();
    file.outcome = MatchOutcome::Won;
    file.winner_team = 0;
    file.reason = FileEndReason::LifePoints;
    let verified = verify("verify-lp-decision", &file);
    assert_eq!(verified.status, Some(1));
    assert!(verified.stdout.ends_with("end win 0 lp\n"));

    // A surrender is not decided on life points and is not checked.
    file.reason = FileEndReason::Surrender;
    file.out_slot = 1;
    assert_eq!(verify("verify-surrender", &file).status, Some(0));
}

/// A match decided on life points, replayed: the winner is the team whose
/// player is not out. Slot 0 buys the packs of round 1 and slot 1 buys
/// nothing, ever, so each round slot 0's army wins at once and slot 1 loses
/// the value of its survivors (R8.16) until its life points are gone.
#[test]
fn section_13_5_a_life_point_decision_the_replay_gives_verifies() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    apply_plan(&mut state, Slot(0), &round_1_plan(0)).expect("the plan is valid");
    let mut rounds = Vec::new();
    let empty = sim::RoundPlan::default();
    let mut round = 1;
    let winner = loop {
        let fought = fight(battle_with(
            &state,
            round,
            0,
            &[nonce(0, round), nonce(1, round)],
        ));
        apply_round_result(&mut state, &fought.result);
        let plans = if round == 1 {
            [round_1_plan(0), empty.clone()]
        } else {
            [empty.clone(), empty.clone()]
        };
        rounds.push(FileRound {
            round,
            plans: vec![
                file_plan(0, round, &plans[0]),
                file_plan(1, round, &plans[1]),
            ],
            pairs: Vec::new(),
            attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
            out_at_build: Vec::new(),
        });
        if let sim::rules::MatchDecision::Won(team) = sim::rules::match_decision(&state) {
            break team;
        }
        assert!(round < 200, "{:?}", life_points(&state));
        round += 1;
        begin_round(&mut state);
        for slot in 0..2 {
            apply_plan(&mut state, Slot(slot), &empty).expect("an empty plan is valid");
        }
    };
    assert_eq!(winner.0, 0, "slot 0's team wins");
    let mut file = duel_file(rounds);
    file.outcome = MatchOutcome::Won;
    file.winner_team = winner.0;
    file.reason = FileEndReason::LifePoints;
    // Section 16.9: `out_at_end` lists the loser, as the match writes it.
    file.out_at_end = vec![1];
    let verified = verify("verify-lp-true", &file);
    assert_eq!(verified.status, Some(0), "{}", verified.stderr);

    file.winner_team = 1 - winner.0;
    assert_eq!(verify("verify-lp-wrong-team", &file).status, Some(1));
}

/// A pack bought in a build phase: its kind, and its centre `dx` and `dy` in
/// from the top-left corner of the buyer's deploy zone. Slot 0's zone ends
/// at the centre line, 1,000 in: a `dx` of 870 stands 130 from it.
type Buy = (UnitKind, i32, i32);

/// A duel in which both players reach 0 life points in the same round, as
/// what slot 0 and slot 1 buy in each round:
///
/// - rounds 1 to 10: slot 1's Sniper, Chaff and Skirmishers win on an empty
///   field, and slot 0 loses their value each round (R8.16), down to 2 LP;
/// - rounds 11 to 13: slot 0's Shields, which slot 1's Chaff and Skirmishers
///   hurt by only 1 HP a hit (R8.12), win with their Chaff and Skirmishers,
///   and slot 1 loses the value of their survivors, down to 31 LP;
/// - round 14: slot 0 adds six Shields and slot 1 four Sentinels (two
///   packs: with one, slot 0's Skirmishers wear the Sentinels down 1 HP a
///   hit), which neither side can kill in time: the time runs out with both sides alive,
///   both lose 1 LP for each living enemy unit, and both are out (R8.30).
const BOTH_OUT_ROUNDS: [(&[Buy], &[Buy]); 14] = [
    (
        &[],
        &[(UnitKind::Sniper, 430, 40), (UnitKind::Chaff, 330, 40)],
    ),
    (&[], &[(UnitKind::Chaff, 330, 90)]),
    (&[], &[]),
    (&[], &[]),
    (&[], &[]),
    (&[], &[]),
    (&[], &[]),
    (&[], &[(UnitKind::Skirmisher, 330, 140)]),
    (&[], &[]),
    (&[], &[]),
    (
        &[
            (UnitKind::Shield, 870, 40),
            (UnitKind::Shield, 870, 90),
            (UnitKind::Skirmisher, 570, 40),
        ],
        &[],
    ),
    (
        &[
            (UnitKind::Shield, 870, 140),
            (UnitKind::Chaff, 370, 90),
            (UnitKind::Chaff, 870, 190),
        ],
        &[],
    ),
    (
        &[
            (UnitKind::Skirmisher, 770, 60),
            (UnitKind::Skirmisher, 870, 240),
        ],
        &[],
    ),
    (
        &[
            (UnitKind::Shield, 870, 290),
            (UnitKind::Shield, 870, 340),
            (UnitKind::Shield, 870, 390),
        ],
        &[
            (UnitKind::Sentinel, 430, 90),
            (UnitKind::Sentinel, 430, 190),
        ],
    ),
];

/// The match file of [`BOTH_OUT_ROUNDS`], every battle worked out with
/// `sim`'s own functions, recorded as a draw "both out".
fn both_out_file() -> MatchFile {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let mut next_counter = [1_u32; 2];
    let mut rounds = Vec::new();
    for (round, buys) in (1..).zip(BOTH_OUT_ROUNDS) {
        begin_round(&mut state);
        let mut plans = [RoundPlan::default(), RoundPlan::default()];
        for (slot, slot_buys) in [(0_u8, buys.0), (1_u8, buys.1)] {
            let counter = &mut next_counter[usize::from(slot)];
            for &(kind, dx, dy) in slot_buys {
                plans[usize::from(slot)].packs.push(common::pack(
                    slot,
                    kind,
                    *counter,
                    common::in_zone(slot, dx, dy),
                ));
                *counter += sim::data::pack(kind).size;
            }
            apply_plan(&mut state, Slot(slot), &plans[usize::from(slot)])
                .expect("the plan is valid");
        }
        let fought = fight(battle_with(
            &state,
            round,
            0,
            &[nonce(0, round), nonce(1, round)],
        ));
        apply_round_result(&mut state, &fought.result);
        rounds.push(FileRound {
            round,
            plans: vec![
                file_plan(0, round, &plans[0]),
                file_plan(1, round, &plans[1]),
            ],
            pairs: Vec::new(),
            attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
            out_at_build: Vec::new(),
        });
        if round == 13 {
            assert_eq!(life_points(&state), vec![2, 31]);
        }
        if round < 14 {
            assert_eq!(
                match_decision(&state),
                MatchDecision::Undecided,
                "round {round}"
            );
        } else {
            assert_eq!(
                fought.result.outcome,
                RoundOutcome::Timeout,
                "{:?} {:?}",
                fought.result,
                life_points(&state)
            );
            assert!(life_points(&state).iter().all(|lp| *lp <= 0));
            assert_eq!(match_decision(&state), MatchDecision::Draw);
        }
    }
    let mut file = duel_file(rounds);
    file.outcome = MatchOutcome::Draw;
    file.winner_team = NOBODY;
    file.reason = FileEndReason::BothOut;
    // Section 16.9: `out_at_end` lists both players, as the match writes it.
    file.out_at_end = vec![0, 1];
    file
}

/// Starts `mech-harness ARGS` without waiting for it, so that several replays
/// run side by side.
fn start(args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_mech-harness"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mech-harness runs")
}

fn finish(child: Child) -> Output {
    child.wait_with_output().expect("mech-harness finishes")
}

/// R8.30: "If no team has one (only possible after a round that timed out),
/// the match is a draw with no winner"; field 9 of section 13.3 names that
/// reason 4, "both out", and keeps 1, "life points", for a win. `verify`
/// accepts the draw with reason 4, and reports a difference when the same
/// draw is recorded as decided on life points: the replayed life points
/// decide no win.
#[test]
fn section_13_5_a_draw_with_both_players_out_verifies_only_as_both_out() {
    let file = both_out_file();
    let both_out = write_match_file("verify-both-out", &file);
    let mut as_life_points = file;
    as_life_points.reason = FileEndReason::LifePoints;
    let on_life_points = write_match_file("verify-both-out-as-lp", &as_life_points);
    let verify_both_out = start(&["verify", &both_out]);
    let run_both_out = start(&["run", &both_out]);
    let verify_on_life_points = start(&["verify", &on_life_points]);

    let verified = finish(verify_both_out);
    let run = finish(run_both_out);
    let refused = finish(verify_on_life_points);

    let stdout = String::from_utf8_lossy(&verified.stdout);
    assert_eq!(
        verified.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&verified.stderr)
    );
    assert!(stdout.ends_with("end draw - both_out\n"), "{stdout}");
    assert_eq!(stdout, String::from_utf8_lossy(&run.stdout));

    assert_eq!(refused.status.code(), Some(1));
    assert!(!refused.stderr.is_empty());
    let refused_stdout = String::from_utf8_lossy(&refused.stdout);
    assert!(
        refused_stdout.ends_with("end draw - lp\n"),
        "{refused_stdout}"
    );
}
