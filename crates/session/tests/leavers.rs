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
use sim::Card;
use sim::data::card_row;
use sim::rules::Offer;
use support::Table;
use support::leavers::{
    LiveOffer, NO_PLAN, OwnerLeaves, free_for_all_whose_only_owner_leaves,
    free_for_all_with_a_leaver, free_for_all_with_a_leaver_and, live_end, live_offer,
    round_robin_with_an_offender, round_robin_with_leavers, round_robin_with_leavers_and, statuses,
    stepped_offers,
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

// ---------------------------------------------------------------------------
// R20.4 and section 16.9: the offer of a round, live and replayed.
// ---------------------------------------------------------------------------

/// The offer of `round` among those the clients held or a stepper worked
/// out.
fn offer_of(offers: &[(u32, Option<Offer>)], round: u32) -> &Option<Offer> {
    &offers
        .iter()
        .find(|(theirs, _)| *theirs == round)
        .unwrap_or_else(|| panic!("no offer of round {round}"))
        .1
}

/// What the clients held at each build phase of a match, as (round, the one
/// offer every client still in held): the clients must agree.
fn agreed(seen: &[LiveOffer]) -> Vec<(u32, Option<Offer>)> {
    seen.iter()
        .map(|build| {
            let offer = build.of_all();
            let cards = offer.as_ref().map_or(0, |offer| offer.cards.len());
            assert_eq!(cards, 4, "round {}: an offer of four", build.round);
            (build.round, offer)
        })
        .collect()
}

/// Whether the offer holds a template card (R20.5): one drawn with a kind.
fn holds_a_template(offer: &Option<Offer>) -> bool {
    offer.as_ref().is_some_and(|offer| {
        offer
            .cards
            .iter()
            .any(|offered| card_row(offered.card).is_template())
    })
}

/// R20.4, section 13.3: "the round seed of round n - 1 ...: that of its
/// last attempt", and the offer is worked out without the players who were
/// out when the build phase started. Round 1 of this free-for-all was
/// fought twice and slot 1 went out during it: every client still in holds
/// the same offer in Build 2 and in Build 3, and the stepper works round
/// 2's out again from the file. A file that has lost round 1's second
/// attempt gives another offer: the seed is the last attempt's.
#[test]
fn r20_4_the_offer_after_a_round_fought_twice_is_the_same_live_and_replayed() {
    let mut seen = Vec::new();
    let table =
        free_for_all_with_a_leaver_and(&|_| true, &mut |table| seen.push(live_offer(table)));
    let file = live_end(&table).file;
    let rounds: Vec<(u32, &[u8], usize)> = seen
        .iter()
        .map(|build| (build.round, build.out.as_slice(), build.held.len()))
        .collect();
    let slot_1: &[u8] = &[1];
    assert_eq!(rounds, [(2, slot_1, 3), (3, slot_1, 3)]);
    let live = agreed(&seen);

    assert_eq!(file.rounds[0].attempts.len(), 2);
    assert_eq!(file.rounds[1].out_at_build, [1]);
    let stepped = stepped_offers(&file);
    assert_eq!(stepped.len(), 2);
    assert_eq!(offer_of(&stepped, 1), &None, "R20.2: no offer in round 1");
    assert_eq!(offer_of(&stepped, 2), offer_of(&live, 2));

    // The seed of round 1's first attempt gives another offer.
    let mut one_attempt = file.clone();
    one_attempt.rounds[0].attempts.truncate(1);
    assert_ne!(
        offer_of(&stepped_offers(&one_attempt), 2),
        offer_of(&live, 2)
    );
}

/// R20.4 in a round robin: "where each board has a seed of its own (R16.6),
/// it is the value R7.9's formula gives over every player whose plan was
/// applied". Players go out in Build 2 and during round 3: in every build
/// phase from the second, every client still in holds the same offer, and
/// the stepper works the offers of rounds 2 to 4 out again from the file.
#[test]
fn r20_4_the_offers_of_a_round_robin_with_leavers_are_the_same_live_and_replayed() {
    let mut seen = Vec::new();
    let table = round_robin_with_leavers_and(&mut |table| seen.push(live_offer(table)));
    let file = live_end(&table).file;
    let rounds: Vec<(u32, &[u8], usize)> = seen
        .iter()
        .map(|build| (build.round, build.out.as_slice(), build.held.len()))
        .collect();
    let nobody: &[u8] = &[];
    assert_eq!(
        rounds,
        [
            (2, nobody, 8),
            (3, &[5], 7),
            (4, &[2, 5], 6),
            (5, &[2, 5], 6)
        ]
    );
    let live = agreed(&seen);

    let at_build: Vec<&[u8]> = file
        .rounds
        .iter()
        .map(|round| round.out_at_build.as_slice())
        .collect();
    assert_eq!(at_build, [nobody, nobody, &[5], &[2, 5]]);
    let stepped = stepped_offers(&file);
    assert_eq!(stepped.len(), 4);
    for round in 2..=4 {
        assert_eq!(
            offer_of(&stepped, round),
            offer_of(&live, round),
            "round {round}"
        );
    }
    // No two rounds were offered the same four.
    for round in 2..=4 {
        assert_ne!(offer_of(&live, round), offer_of(&live, round + 1));
    }
}

/// R20.4 and section 16.9: "The offer is worked out once, when the build
/// phase starts, and stands for the round whoever goes out during it"; a
/// replay puts a player without a plan out "after the round's offer is
/// worked out, unless the round's `out_at_build` names them". Slot 1, the
/// only player who has placed a pack, surrenders during Build 2: the offer
/// was worked out with their Sniper's kind open to the templates, and the
/// stepper works the same offer out. A file that says they were out when
/// the build phase started gives another.
#[test]
fn r20_4_an_offer_stands_when_the_only_owner_of_a_kind_leaves_during_the_build_phase() {
    let mut seen = Vec::new();
    let table =
        free_for_all_whose_only_owner_leaves(OwnerLeaves::DuringBuild2, &|_| true, &mut |table| {
            seen.push(live_offer(table));
        });
    let file = live_end(&table).file;
    let rounds: Vec<(u32, &[u8], usize)> = seen
        .iter()
        .map(|build| (build.round, build.out.as_slice(), build.held.len()))
        .collect();
    let (nobody, slot_1): (&[u8], &[u8]) = (&[], &[1]);
    assert_eq!(rounds, [(2, nobody, 4), (3, slot_1, 3)]);
    let live = agreed(&seen);

    // Slot 1 has no plan in round 2 and was not out when it started.
    let round_2 = &file.rounds[1];
    assert!(round_2.out_at_build.is_empty());
    assert!(round_2.plans.iter().all(|plan| plan.slot != 1));
    assert_eq!(round_2.attempts[0].out, [1]);
    let stepped = stepped_offers(&file);
    assert_eq!(offer_of(&stepped, 2), offer_of(&live, 2));

    // Worked out without slot 1, no kind is open and no template is in the
    // pool: another offer.
    let mut out_before = file.clone();
    out_before.rounds[1].out_at_build = vec![1];
    let without = stepped_offers(&out_before);
    assert!(!holds_a_template(offer_of(&without, 2)));
    assert_ne!(offer_of(&without, 2), offer_of(&live, 2));
}

/// R20.4 and section 16.9: `out_at_build` holds "the players who were out
/// when the round's build phase started, which is when its offer is worked
/// out". Slot 1, the only player who has placed a ranged kind, surrenders
/// during the battle of round 1: Build 2's offer is worked out without
/// them, so with no kind open to Extended, and the stepper works the same
/// offer out. A file without round 2's `out_at_build` gives another.
#[test]
fn r20_4_an_offer_is_worked_out_without_the_only_owner_of_a_kind_who_was_out_before_it() {
    let mut seen = Vec::new();
    let table =
        free_for_all_whose_only_owner_leaves(OwnerLeaves::BeforeBuild2, &|_| true, &mut |table| {
            seen.push(live_offer(table));
        });
    let file = live_end(&table).file;
    let rounds: Vec<(u32, &[u8], usize)> = seen
        .iter()
        .map(|build| (build.round, build.out.as_slice(), build.held.len()))
        .collect();
    let slot_1: &[u8] = &[1];
    assert_eq!(rounds, [(2, slot_1, 3), (3, slot_1, 3)]);
    let live = agreed(&seen);
    let extended_in = |offer: &Option<Offer>| {
        offer.as_ref().is_some_and(|offer| {
            offer
                .cards
                .iter()
                .any(|offered| offered.card == Card::Extended)
        })
    };
    assert!(!extended_in(offer_of(&live, 2)));

    let round_2 = &file.rounds[1];
    assert_eq!(round_2.out_at_build, [1]);
    assert!(round_2.plans.iter().all(|plan| plan.slot != 1));
    let stepped = stepped_offers(&file);
    assert_eq!(offer_of(&stepped, 2), offer_of(&live, 2));

    // Worked out with slot 1 still in, their Skirmishers' kind is open to
    // Extended, which is then in the pool: another offer.
    let mut in_at_build = file.clone();
    in_at_build.rounds[1].out_at_build.clear();
    assert_ne!(
        offer_of(&stepped_offers(&in_at_build), 2),
        offer_of(&live, 2)
    );
}
