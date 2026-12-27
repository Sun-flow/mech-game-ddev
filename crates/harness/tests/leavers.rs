//! `run` and `verify` on the match file of a match in which a person left
//! mid-round and the match went on (SPECS.md section 16.9, A134): "A replay
//! of a match file ... uses what the file records, so that it matches the
//! live match also when a player went out mid-round."
//!
//! The matches are played here by sessions on the in-memory transport, with
//! the table of `session`'s own tests (A144); the file is the one client 0
//! wrote at Game over.

mod api {
    pub use session::*;
}
mod common;
#[path = "../../session/tests/support/mod.rs"]
mod support;

use common::{harness, lines_of, side_by_side, stdout_of, verify, write_match_file};
use protocol::hash::to_hex;
use protocol::match_file::{FileEndReason, NOBODY, OutReason};
use protocol::plan::decode_round_plan;

use protocol::MatchFile;
use support::Table;
use support::leavers::{
    LiveEnd, OwnerLeaves, card_only_the_right_offer_allows, free_for_all_whose_only_owner_leaves,
    free_for_all_with_a_leaver, free_for_all_with_a_leaver_and, live_offer, nonce_bit_that_matters,
    out_on, round_robin_with_an_offender, round_robin_with_leavers, round_robin_with_leavers_and,
    take_card_and_spend_all, turn_nonce_bit,
};

/// The live end of the match `name`: `leaver-ffa`, a free-for-all with a
/// round fought again, `leaver-rr`, a round robin with a bye, or
/// `offender-rr`, a round robin with a plan that is not valid.
fn live_end(name: &str) -> LiveEnd {
    let table = match name {
        "leaver-ffa" => free_for_all_with_a_leaver(),
        "leaver-rr" => round_robin_with_leavers(),
        "offender-rr" => round_robin_with_an_offender(),
        other => panic!("no match {other}"),
    };
    support::leavers::live_end(&table)
}

/// Sections 13.5 and 16.9: what `verify`, `run` and `xp` make of the
/// free-for-all with a leaver, played once (A262).
#[test]
fn section_16_9_a_free_for_all_with_a_leaver_is_replayed_as_it_was_played() {
    let live = live_end("leaver-ffa");
    side_by_side(&[
        ("verify and the live points", &|| {
            a_free_for_all_with_a_leaver_verifies_and_gives_the_live_points(&live);
        }),
        ("xp and a player who is out", &|| {
            xp_lists_the_packs_of_a_player_who_is_out(&live);
        }),
    ]);
}

/// Section 16.9: what `verify` and `run` make of the round robin with
/// leavers, played once, and of its file changed by hand (A262).
#[test]
fn section_16_9_a_round_robin_with_leavers_is_replayed_as_it_was_played() {
    let live = live_end("leaver-rr");
    side_by_side(&[
        ("verify and the live life points", &|| {
            a_round_robin_with_leavers_verifies_and_gives_the_live_life_points(&live);
        }),
        ("a file decided on life points", &|| {
            verify_judges_life_points_with_the_players_out_at_the_end(&live);
        }),
        ("a round without pairs", &|| {
            a_round_robin_round_without_pairs_cannot_be_replayed(&live);
        }),
    ]);
}

/// Section 16.9: "Before a replay creates an attempt's battle ..., it puts
/// out every player of that attempt's `out` who is not out yet". Slot 1
/// surrendered during attempt 0 of round 1, which was then fought again
/// without their Sniper: `verify` finds no difference, and the points `run`
/// prints are those of the match (R16.3).
fn a_free_for_all_with_a_leaver_verifies_and_gives_the_live_points(live: &LiveEnd) {
    let path = write_match_file("leaver-ffa.mgm", &live.file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);

    let results = lines_of(&printed, "result");
    // Round 1 twice, round 2 once: `result ROUND ATTEMPT OUTCOME WINNER
    // POINTS...`.
    let heads: Vec<&[&str]> = results.iter().map(|words| &words[1..3]).collect();
    assert_eq!(heads, [["1", "0"], ["1", "1"], ["2", "0"]]);
    let points_after = |words: &Vec<&str>| -> Vec<u32> {
        words[5..]
            .iter()
            .map(|points| points.parse().expect("a number"))
            .collect()
    };
    // The attempt that was not verified gave no points.
    assert_eq!(points_after(&results[0]), [0, 0, 0, 0]);
    assert_eq!(points_after(&results[1]), [100, 0, 0, 0]);
    assert_eq!(points_after(&results[2]), live.points);
    assert_eq!(printed.lines().last(), Some("end win 0 surrender"));
}

/// Section 13.5, `xp`: "Every player's packs are listed, also those of a
/// player who is out." Slot 1 of the free-for-all above placed its packs in
/// round 1 and surrendered during that round's first attempt: the lines of
/// round 1, fought again without them, and of round 2 still hold each of
/// their packs, at level 1 with the experience they had, none.
fn xp_lists_the_packs_of_a_player_who_is_out(live: &LiveEnd) {
    assert!(live.out.contains(&1), "slot 1 is out");
    let path = write_match_file("leaver-ffa-xp.mgm", &live.file);
    let text = stdout_of(&["xp", &path]);
    let lines = lines_of(&text, "xp");
    let placed: Vec<String> = live.file.rounds[0]
        .plans
        .iter()
        .filter(|plan| plan.slot == 1)
        .flat_map(|plan| decode_round_plan(&plan.plan).expect("a plan").packs)
        .map(|pack| pack.first_unit_id.0.to_string())
        .collect();
    assert!(!placed.is_empty(), "slot 1 placed a pack before it left");
    for round in ["1", "2"] {
        let of_slot_1: Vec<&Vec<&str>> = lines
            .iter()
            .filter(|line| line[1] == round && line[2] == "1")
            .collect();
        let packs: Vec<&str> = of_slot_1.iter().map(|line| line[3]).collect();
        assert_eq!(packs, placed, "round {round}");
        for line in of_slot_1 {
            // LEVEL and XP: out before a round counted, it earned nothing.
            assert_eq!(line[5..7], ["1", "0"], "{line:?}");
        }
    }
    // Round 1 is listed once, though it was fought twice: only its second
    // attempt counted.
    let rounds: Vec<&str> = lines.iter().map(|line| line[1]).collect();
    let mut once = rounds.clone();
    once.dedup();
    assert_eq!(once, ["1", "2"]);
}

/// Section 16.9: "A round robin's pairs are those of the round's `pairs`; a
/// replay works none out." Slot 5 went out in Build 2 after the pairs were
/// worked out, and slot 2 during the battle of round 3: `verify` finds no
/// difference, the `pairs` lines are the file's, every `round` line is the
/// file's attempt, and the last one holds the life points of the match.
fn a_round_robin_with_leavers_verifies_and_gives_the_live_life_points(live: &LiveEnd) {
    let file = &live.file;
    let path = write_match_file("leaver-rr.mgm", file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);

    let expected_pairs: Vec<Vec<String>> = file
        .rounds
        .iter()
        .flat_map(|round| {
            round.pairs.iter().map(|pair| {
                vec![
                    "pairs".to_string(),
                    round.round.to_string(),
                    pair.board.to_string(),
                    pair.seat0.to_string(),
                    pair.seat1.to_string(),
                    if pair.copy { "copy" } else { "pair" }.to_string(),
                ]
            })
        })
        .collect();
    assert_eq!(lines_of(&printed, "pairs"), expected_pairs);

    let rounds = lines_of(&printed, "round");
    assert_eq!(rounds.len(), file.rounds.len());
    for (words, round) in rounds.iter().zip(&file.rounds) {
        let attempt = &round.attempts[0];
        assert_eq!(
            words[1..5],
            [
                round.round.to_string(),
                "0".to_string(),
                attempt.final_tick.to_string(),
                to_hex(&attempt.digest.0),
            ]
        );
    }
    let last: Vec<i32> = rounds.last().expect("a round")[5..]
        .iter()
        .map(|lp| lp.parse().expect("a number"))
        .collect();
    assert_eq!(last, live.life_points);
    assert_eq!(printed.lines().last(), Some("end win 0 surrender"));
}

/// Section 16.9: "Where the file's reason is `lp`, the replayed life points
/// are judged with the players of `out_at_end` out." The file of the round
/// robin above is changed by hand to say what a match says in which the
/// last players left were put out by the last round's life points: reason
/// `lp`, nobody named. With `out_at_end` as the match wrote it, only slot 0
/// is left and `verify` agrees; without the players who surrendered, the
/// replayed life points leave several teams in and decide nothing, and the
/// players the replay has out (slots 2 and 5) are missing from the file.
fn verify_judges_life_points_with_the_players_out_at_the_end(live: &LiveEnd) {
    let mut file = live.file.clone();
    file.reason = FileEndReason::LifePoints;
    file.out_slot = NOBODY;
    file.out_reason = OutReason::None;
    let path = write_match_file("leaver-rr-lp.mgm", &file);
    let (status, _, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));

    file.out_at_end.clear();
    let path = write_match_file("leaver-rr-lp-nobody-out.mgm", &file);
    let (status, _, errors) = verify(&path);
    assert_eq!(status, Some(1));
    assert_eq!(
        errors,
        "difference: the replay has slot 2 out at the end, but the file's out_at_end does not list it\n\
         difference: the replay has slot 5 out at the end, but the file's out_at_end does not list it\n\
         difference: the file says the match was decided on life points, but the replayed life points give no decision\n"
    );
}

/// Section 16.9: "A file whose round of a round robin has an attempt and
/// no pairs cannot be replayed to the end (13.3)": `run` prints the lines
/// of the rounds before it, then the sentence, and exits with status 1.
fn a_round_robin_round_without_pairs_cannot_be_replayed(live: &LiveEnd) {
    let mut file = live.file.clone();
    let whole = stdout_of(&["run", &write_match_file("leaver-rr-whole.mgm", &file)]);
    file.rounds[1].pairs.clear();
    let path = write_match_file("leaver-rr-no-pairs.mgm", &file);
    let output = harness(&["run", &path]);
    assert_eq!(output.status.code(), Some(1));
    let printed = String::from_utf8(output.stdout).expect("text");
    let round_1: String = whole
        .lines()
        .take_while(|line| line.split(' ').nth(1) == Some("1"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(!round_1.is_empty());
    assert_eq!(printed, round_1);
    assert_eq!(
        String::from_utf8(output.stderr).expect("text"),
        format!("{}\n", common::CANNOT_READ)
    );
}

/// Section 13.5 and 16.9 (A176): "A round with a plan that is not valid has
/// its `forfeit` and `pairs` lines, and then the attempts the file holds
/// for it, fought without that player (R7.11)." The player in slot 7
/// revealed a plan that does not decode in round 1 of a round robin, and
/// the round was fought by the seven who were left: `verify` finds no
/// difference, and the life points `run` prints are those of the match.
#[test]
fn r7_11_a_round_robin_fought_without_the_player_of_an_invalid_plan_verifies() {
    let live = live_end("offender-rr");
    let file = &live.file;
    let path = write_match_file("offender-rr.mgm", file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);

    assert_eq!(
        lines_of(&printed, "forfeit"),
        [["forfeit", "1", "7", "invalid_plan"]]
    );
    // The forfeit comes before the round's pairs and its battles.
    let order: Vec<&str> = printed
        .lines()
        .filter_map(|line| line.split(' ').next())
        .filter(|word| ["forfeit", "pairs", "round"].contains(word))
        .collect();
    assert_eq!(
        order[..6],
        ["forfeit", "pairs", "pairs", "pairs", "pairs", "round"]
    );
    let rounds = lines_of(&printed, "round");
    assert_eq!(rounds.len(), 2);
    for (words, round) in rounds.iter().zip(&file.rounds) {
        let attempt = &round.attempts[0];
        assert_eq!(
            words[1..5],
            [
                round.round.to_string(),
                "0".to_string(),
                attempt.final_tick.to_string(),
                to_hex(&attempt.digest.0),
            ]
        );
    }
    let last: Vec<i32> = rounds.last().expect("a round")[5..]
        .iter()
        .map(|lp| lp.parse().expect("a number"))
        .collect();
    assert_eq!(last, live.life_points);
    assert_eq!(printed.lines().last(), Some("end win 0 surrender"));
}

// ---------------------------------------------------------------------------
// R20.4 and section 16.9: the offer this replay works out for itself.
// ---------------------------------------------------------------------------

/// In Build 2 of a free-for-all, slot 0 takes a card that only the offer
/// of the match lets them pay for, and spends all its gold
/// ([`card_only_the_right_offer_allows`]); nothing in a later build
/// phase.
fn take_a_card_in_build_2(
    table: &mut Table,
    out_at_build: &[u8],
    tampered_out: &[u8],
    tamper: impl Fn(&mut MatchFile),
) {
    if live_offer(table).round != 2 {
        return;
    }
    let take = card_only_the_right_offer_allows(table, 0, out_at_build, tampered_out, tamper)
        .expect("a card the other offer does not allow at its position");
    take_card_and_spend_all(table, 0, take);
}

/// `verify` finds nothing different in `file`, and `run` prints no
/// `forfeit` line for it: the replay's own offers paid for every plan.
fn verifies_with_no_forfeit(name: &str, file: &MatchFile) {
    let path = write_match_file(name, file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert!(lines_of(&printed, "forfeit").is_empty(), "{printed}");
}

/// `run` on `file` prints that the player of `slot`, and nobody else,
/// forfeits in round 2: the replay worked another offer out, which does not
/// allow their plan.
fn forfeits_in_round_2(name: &str, file: &MatchFile, slot: &str) {
    let path = write_match_file(name, file);
    let printed = stdout_of(&["run", &path]);
    let forfeits = lines_of(&printed, "forfeit");
    assert_eq!(
        forfeits,
        [["forfeit", "2", slot, "invalid_plan"]],
        "{printed}"
    );
}

/// R20.4: "the round seed of round n - 1 ...: that of its last attempt".
/// Round 1 of the free-for-all was fought twice. In Build 2 slot 0 takes a
/// card and spends all its gold on a plan that only the offer of the match
/// pays for: the replay works that offer out and `verify` finds nothing.
/// The same file without round 1's second attempt gives the replay another
/// offer, and slot 0 forfeits.
#[test]
fn r20_4_the_replay_draws_the_offer_from_the_seed_of_the_last_attempt() {
    let first_attempt_only = |file: &mut MatchFile| file.rounds[0].attempts.truncate(1);
    let table = free_for_all_with_a_leaver_and(
        &|table| {
            card_only_the_right_offer_allows(table, 0, &[1], &[1], first_attempt_only).is_some()
        },
        &mut |table| take_a_card_in_build_2(table, &[1], &[1], first_attempt_only),
    );
    let file = support::leavers::live_end(&table).file;
    assert_eq!(file.rounds[0].attempts.len(), 2);
    verifies_with_no_forfeit("offer-last-attempt.mgm", &file);

    let mut tampered = file;
    first_attempt_only(&mut tampered);
    forfeits_in_round_2("offer-first-attempt.mgm", &tampered, "0");
}

/// Section 16.9: "Before a replay works a round's offer out ..., it puts
/// out every player of that round's `out_at_build` who is not out yet."
/// Slot 1, the only player who has placed a pack, was out when Build 2
/// started, so no template was in the pool. Slot 0's plan is paid for only
/// by the offer of the match: `verify` finds nothing. The same file without
/// round 2's `out_at_build` gives the replay another offer, and slot 0
/// forfeits.
#[test]
fn section_16_9_the_replay_works_the_offer_out_without_the_players_of_out_at_build() {
    let nothing = |_: &mut MatchFile| {};
    let table = free_for_all_whose_only_owner_leaves(
        OwnerLeaves::BeforeBuild2,
        &|table| card_only_the_right_offer_allows(table, 0, &[1], &[], nothing).is_some(),
        &mut |table| take_a_card_in_build_2(table, &[1], &[], nothing),
    );
    let file = support::leavers::live_end(&table).file;
    assert_eq!(file.rounds[1].out_at_build, [1]);
    verifies_with_no_forfeit("offer-out-at-build.mgm", &file);

    let mut tampered = file;
    tampered.rounds[1].out_at_build.clear();
    forfeits_in_round_2("offer-nobody-out-at-build.mgm", &tampered, "0");
}

/// Section 16.9: a replay puts a player without a plan out "after the
/// round's offer is worked out, unless the round's `out_at_build` names
/// them". Slot 1, the only player who has placed a pack, surrendered during
/// Build 2, after its offer was worked out with their kind open to the
/// templates. Slot 0's plan is paid for only by that offer: `verify` finds
/// nothing. The same file with slot 1 in round 2's `out_at_build` gives the
/// replay another offer, and slot 0 forfeits.
#[test]
fn section_16_9_the_replay_works_the_offer_out_before_it_puts_out_a_player_without_a_plan() {
    let nothing = |_: &mut MatchFile| {};
    let table = free_for_all_whose_only_owner_leaves(
        OwnerLeaves::DuringBuild2,
        &|table| card_only_the_right_offer_allows(table, 0, &[], &[1], nothing).is_some(),
        &mut |table| take_a_card_in_build_2(table, &[], &[1], nothing),
    );
    let file = support::leavers::live_end(&table).file;
    assert!(file.rounds[1].out_at_build.is_empty());
    assert!(file.rounds[1].plans.iter().all(|plan| plan.slot != 1));
    verifies_with_no_forfeit("offer-out-during-build.mgm", &file);

    let mut tampered = file;
    tampered.rounds[1].out_at_build = vec![1];
    forfeits_in_round_2("offer-out-before-build.mgm", &tampered, "0");
}

/// R20.4: "In a round robin, where each board has a seed of its own
/// (R16.6), it is the value R7.9's formula gives over every player whose
/// plan was applied". In Build 2 of the round robin slot 7 takes a card
/// and spends all its gold on a plan that only the offer of the match
/// allows: the replay works that offer out and `verify` finds nothing.
/// With another nonce in round 1 the replay's offer of round 2 is another,
/// and slot 7 forfeits there.
#[test]
fn r20_4_the_replay_draws_a_round_robins_offer_from_the_seed_over_every_plan() {
    // The bit of slot 3's nonce that is turned.
    let mut turned = 0;
    let table = round_robin_with_leavers_and(&mut |table| {
        // Slot 7 buys nothing else in Build 2.
        if live_offer(table).round == 2 {
            let out = out_on(table, 0);
            let (bit, take) = nonce_bit_that_matters(table, 7, &out, 3, 32);
            turned = bit;
            take_card_and_spend_all(table, 7, take);
        }
    });
    let file = support::leavers::live_end(&table).file;
    verifies_with_no_forfeit("offer-rr.mgm", &file);

    // Rounds 1 and 2 of the file, with the other nonce in round 1.
    let mut tampered = file;
    tampered.rounds.truncate(2);
    let round_2 = tampered.rounds.pop().expect("round 2");
    turn_nonce_bit(&mut tampered, 3, turned);
    tampered.rounds.push(round_2);
    forfeits_in_round_2("offer-rr-another-nonce.mgm", &tampered, "7");
}
