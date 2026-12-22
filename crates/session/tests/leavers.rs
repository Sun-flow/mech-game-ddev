//! The match file of a match in which a person leaves mid-round and the
//! match goes on (SPECS.md section 16.9, A134): each round's `pairs`, each
//! attempt's `out` and `out_at_end`, as sessions on the in-memory transport
//! write them through the public interface.

mod api {
    pub use session::*;
}
mod support;

use protocol::event::EventKind;
use protocol::match_file::{
    AttemptStatus, FileEndReason, FilePair, MatchOutcome, decode_match_file, encode_match_file,
};

use protocol::message::MatchSettings;
use support::Table;
use support::leavers::{
    NO_PLAN, free_for_all_with_a_leaver, live_end, round_robin_with_an_offender,
    round_robin_with_leavers, statuses,
};

/// The pairs of every `pairings` event the client wrote, in order, as the
/// match file holds a round's pairs.
fn pairings_on(table: &Table, client: usize) -> Vec<Vec<FilePair>> {
    table.clients[client]
        .events
        .iter()
        .filter_map(|event| match &event.kind {
            EventKind::Pairings { boards } => {
                Some(boards.iter().map(|pair| FilePair::from(*pair)).collect())
            }
            _ => None,
        })
        .collect()
}

/// Section 16.9: "Each attempt gains `out` ...: the players who were out
/// when that attempt's battle was created (R8.14) ...; a player who went
/// out ... during attempt 0's battle ... is in the `out` of the attempts
/// created after that", in a free-for-all too; `pairs` "is empty outside a
/// round robin"; `out_at_end` holds "the players who were out when the
/// match ended".
#[test]
fn section_16_9_a_free_for_all_records_who_was_out_at_each_attempt() {
    let table = free_for_all_with_a_leaver();
    let live = live_end(&table);
    let file = &live.file;
    assert_eq!(
        statuses(file),
        [
            vec![AttemptStatus::NotVerified, AttemptStatus::Verified],
            vec![AttemptStatus::Verified],
        ]
    );
    let out: Vec<Vec<&[u8]>> = file
        .rounds
        .iter()
        .map(|round| {
            round
                .attempts
                .iter()
                .map(|attempt| attempt.out.as_slice())
                .collect()
        })
        .collect();
    // Slot 1 surrendered during attempt 0's battle of round 1.
    let nobody: &[u8] = &[];
    assert_eq!(out, [vec![nobody, &[1]], vec![&[1]]]);
    // R20.4, section 16.9: `out_at_build` holds who was out when the
    // round's build phase started, for whom no offer is worked out: nobody
    // in round 1, slot 1 in round 2.
    let at_build: Vec<&[u8]> = file
        .rounds
        .iter()
        .map(|round| round.out_at_build.as_slice())
        .collect();
    assert_eq!(at_build, [nobody, &[1]]);
    assert!(file.rounds.iter().all(|round| round.pairs.is_empty()));
    assert_eq!(live.points, [200, 0, 0, 0]);
    assert_eq!(file.outcome, MatchOutcome::Won);
    assert_eq!(file.reason, FileEndReason::Surrender);
    assert_eq!(file.out_at_end, [1, 2, 3]);
    assert_eq!(file.out_at_end, live.out);
    // Every client wrote the same inputs.
    for client in &table.clients {
        let theirs = client.files.last().expect("a file at Game over");
        assert_eq!(theirs.rounds.len(), file.rounds.len());
        for (their_round, round) in theirs.rounds.iter().zip(&file.rounds) {
            assert_eq!(their_round.pairs, round.pairs);
            let their_out: Vec<&Vec<u8>> = their_round.attempts.iter().map(|a| &a.out).collect();
            let our_out: Vec<&Vec<u8>> = round.attempts.iter().map(|a| &a.out).collect();
            assert_eq!(their_out, our_out);
            assert_eq!(their_round.out_at_build, round.out_at_build);
        }
        assert_eq!(theirs.out_at_end, file.out_at_end);
    }
    assert_eq!(
        decode_match_file(&encode_match_file(file)).as_ref(),
        Ok(file)
    );
}

/// Section 16.9: "Each round gains `pairs` ...: the round's pairs as its
/// `pairings` event has them (R16.4, R16.5)", which "stand for the whole
/// round" (R16.6) when a player goes out after they were worked out; and
/// each attempt's `out` holds who was out when its boards were created.
#[test]
fn section_16_9_a_round_robin_records_each_rounds_pairs_and_who_was_out() {
    let table = round_robin_with_leavers();
    let live = live_end(&table);
    let file = &live.file;
    assert_eq!(statuses(file), vec![vec![AttemptStatus::Verified]; 4]);

    // The file holds the rounds that were revealed: 1 to 4. Build 5 was
    // paired too, and the match ended in it.
    let said = pairings_on(&table, 0);
    assert_eq!(said.len(), 5);
    let held: Vec<&Vec<FilePair>> = file.rounds.iter().map(|round| &round.pairs).collect();
    assert_eq!(held, said.iter().take(4).collect::<Vec<_>>());
    // Round 2 was paired with slot 5 in the match: on a board, as itself.
    assert!(
        file.rounds[1]
            .pairs
            .iter()
            .any(|pair| pair.seat0 == 5 || (pair.seat1 == 5 && !pair.copy))
    );
    assert_eq!(file.rounds[1].pairs.len(), 4);
    assert!(file.rounds[1].pairs.iter().all(|pair| !pair.copy));

    let out: Vec<&[u8]> = file
        .rounds
        .iter()
        .map(|round| round.attempts[0].out.as_slice())
        .collect();
    // Slot 5 went out in Build 2; slot 2 during the battle of round 3.
    let nobody: &[u8] = &[];
    assert_eq!(out, [nobody, &[5], &[5], &[2, 5]]);
    assert_eq!(file.outcome, MatchOutcome::Won);
    assert_eq!(file.winner_team, 0);
    assert_eq!(file.out_at_end, [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(file.out_at_end, live.out);
    for client in &table.clients {
        let theirs = client.files.last().expect("a file at Game over");
        let their_pairs: Vec<&Vec<FilePair>> = theirs.rounds.iter().map(|r| &r.pairs).collect();
        assert_eq!(their_pairs, held);
        assert_eq!(theirs.out_at_end, file.out_at_end);
    }
    assert_eq!(
        decode_match_file(&encode_match_file(file)).as_ref(),
        Ok(file)
    );
}

/// A duel's file holds no pairs and nobody out at an attempt, and the
/// player who surrendered at the end.
#[test]
fn section_16_9_a_duel_records_no_pairs_and_who_was_out_at_the_end() {
    let mut table = Table::duel(
        0xA136,
        support::fixed_delay(0),
        protocol::message::MatchSettings {
            walls: 0,
            draft_ban: false,
            ..MatchSettings::online_start()
        },
    );
    table.buy(0, sim::UnitKind::Sniper, 100, 40);
    table.lock_in_all();
    table.until_results_final(400_000);
    table.continue_all();
    table.ok(1, session::Command::Surrender);
    table.until(support::FRAME_MS, 5_000, "game over", |table| {
        (0..2).all(|client| table.end(client).is_some())
    });
    table.step(support::FRAME_MS);
    let file = table.clients[0].files.last().expect("a file").clone();
    assert_eq!(file.rounds.len(), 1);
    assert!(file.rounds[0].pairs.is_empty());
    assert!(file.rounds[0].attempts[0].out.is_empty());
    assert_eq!(file.out_at_end, [1]);
    assert_eq!(decode_match_file(&encode_match_file(&file)), Ok(file));
}

/// Section 16.9: "Outside a round robin the re-run ... puts out the players
/// of that attempt's `out` in the file" before it creates the attempt's
/// battle. Attempt 1 of round 1 of the free-for-all was created without
/// slot 1's Sniper: its re-run reproduces the final digest the file holds.
/// With `out` emptied by hand the Sniper is back, and it does not.
#[test]
fn section_16_9_the_rerun_of_a_free_for_all_puts_out_the_attempts_out() {
    use protocol::report::ReportDigest;
    use session::ReportRequest;
    use session::report::rerun;
    use sim::Slot;

    let file = live_end(&free_for_all_with_a_leaver()).file;
    let attempt = file.rounds[0].attempts[1].clone();
    assert_eq!(attempt.status, AttemptStatus::Verified);
    let request = |match_file| ReportRequest {
        match_file,
        round: 1,
        attempt: 1,
        board: 0,
        pairs: Vec::new(),
        out: Vec::new(),
        player: Slot(0),
        digests: vec![ReportDigest {
            player: Slot(0),
            tick: attempt.final_tick,
            last: true,
            digest: attempt.digest,
        }],
        corrupt_tick: None,
    };
    let report = rerun(&request(file.clone()));
    assert!(report.self_consistent);
    assert!(!report.window.is_empty());

    let mut nobody_out = file;
    nobody_out.rounds[0].attempts[1].out.clear();
    assert!(!rerun(&request(nobody_out)).self_consistent);
}

/// R7.11 with three or more players (A176): "the plans that passed stay
/// applied and the round goes on without the players who forfeited ..., and
/// the round counts like any other". Section 13.3: a round "that was fought
/// without the player of an invalid plan has its attempts like any other",
/// with the plan "as it was revealed, valid or not"; R16.6: "the pairs
/// stand for the whole round".
#[test]
fn r7_11_a_round_robin_records_the_round_fought_without_the_player_of_an_invalid_plan() {
    let table = round_robin_with_an_offender();
    let live = live_end(&table);
    let file = &live.file;
    assert_eq!(statuses(file), vec![vec![AttemptStatus::Verified]; 2]);

    // Round 1 holds all eight plans, the invalid one as it was revealed,
    // and its four pairs, slot 7's among them, as itself.
    let round_1 = &file.rounds[0];
    assert_eq!(round_1.plans.len(), 8);
    assert_eq!(round_1.plans[7].slot, 7);
    assert_eq!(round_1.plans[7].plan, NO_PLAN);
    assert_eq!(round_1.pairs.len(), 4);
    assert!(round_1.pairs.iter().all(|pair| !pair.copy));
    assert!(round_1.pairs.iter().any(|pair| pair.seat1 == 7));
    // Slot 7 was out when the round's boards were created.
    assert_eq!(round_1.attempts[0].out, [7]);
    // Round 2 is paired among the seven who are left: one fights a copy.
    let round_2 = &file.rounds[1];
    assert_eq!(round_2.plans.len(), 7);
    assert_eq!(round_2.pairs.len(), 4);
    assert_eq!(round_2.pairs.iter().filter(|pair| pair.copy).count(), 1);
    assert!(
        round_2
            .pairs
            .iter()
            .all(|pair| pair.seat0 != 7 && pair.seat1 != 7)
    );

    // One forfeit is written in the whole match: the invalid plan's.
    let forfeits: Vec<&EventKind> = table.clients[0]
        .events
        .iter()
        .map(|event| &event.kind)
        .filter(|kind| kind.name() == "forfeit")
        .collect();
    assert_eq!(forfeits.len(), 1, "{forfeits:?}");
    assert_eq!(file.outcome, MatchOutcome::Won);
    assert_eq!(file.winner_team, 0);
    assert_eq!(file.out_at_end, [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(file.out_at_end, live.out);
    for client in &table.clients {
        let theirs = client.files.last().expect("a file at Game over");
        assert_eq!(theirs.rounds, file.rounds);
        assert_eq!(theirs.out_at_end, file.out_at_end);
    }
    assert_eq!(
        decode_match_file(&encode_match_file(file)).as_ref(),
        Ok(file)
    );
}
