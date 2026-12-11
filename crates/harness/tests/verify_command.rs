//! `mech-harness verify FILE` (SPECS.md section 13.5): "the same, comparing
//! each attempt's final tick and final digest against those recorded in the
//! file (attempts with `status` 4 are not compared), each AI seat's plans
//! against the builder's, and, where the file says the match was decided on
//! life points, that the replayed life points decide it the same way; exits
//! with status 1 on any difference."

mod common;

use ai::LastRound;
use common::{
    battle_of, battle_with, duel_file, fight, file_plan, harness, life_points, nonce, people,
    round_1_plan, state_after_round_1_plans, write_match_file,
};
use protocol::StateDigest;
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, MatchFile, MatchOutcome,
};
use protocol::message::{AiBuilder, SeatKind};
use protocol::plan::encode_round_plan;
use sim::rules::{MatchState, apply_plan, apply_round_result, begin_round, new_match};
use sim::{LayoutId, Slot, WallLayoutId};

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
        attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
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
    };
    let verified = verify("verify-status-4", &file);
    assert_eq!(verified.status, Some(0), "{}", verified.stderr);
}

/// A duel of a person in slot 0 and an AI seat in slot 1 whose builder is
/// `builder`, round 1, with the AI's plan as `ai_plan` says.
fn ai_file(builder: AiBuilder, ai_plan: impl FnOnce(&MatchState) -> Vec<u8>) -> MatchFile {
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
        attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
    }]);
    file.seats = people();
    file.seats[1].kind = SeatKind::Ai;
    file.seats[1].builder = builder;
    file.settings.ai_builder = builder;
    file
}

/// The plan the builder makes for slot 1 in round 1 (R8.31).
fn builders_plan(state: &MatchState, builder: AiBuilder) -> Vec<u8> {
    encode_round_plan(&ai::plan_round(
        state,
        &common::MATCH,
        Slot(1),
        builder,
        &LastRound::default(),
    ))
}

/// Section 13.3: "a replay also produces them again from R8.31, with the
/// seat's `builder`, and compares".
#[test]
fn section_13_5_an_ai_seat_whose_plan_is_its_builders_verifies() {
    for builder in [AiBuilder::Random, AiBuilder::CounterPicking] {
        let file = ai_file(builder, |state| builders_plan(state, builder));
        let verified = verify("verify-ai-plan", &file);
        assert_eq!(verified.status, Some(0), "{builder:?}: {}", verified.stderr);
    }
}

/// An AI seat whose plan is valid but not its builder's is a difference.
#[test]
fn section_13_5_an_ai_seat_with_another_plan_fails_with_status_1() {
    let file = ai_file(AiBuilder::Random, |_| {
        encode_round_plan(&sim::RoundPlan {
            packs: vec![common::pack(
                1,
                sim::UnitKind::Sniper,
                1,
                common::in_zone(1, 100, 100),
            )],
            techs: Vec::new(),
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
            attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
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
    let verified = verify("verify-lp-true", &file);
    assert_eq!(verified.status, Some(0), "{}", verified.stderr);

    file.winner_team = 1 - winner.0;
    assert_eq!(verify("verify-lp-wrong-team", &file).status, Some(1));
}
