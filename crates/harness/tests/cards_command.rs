//! `mech-harness cards` (SPECS.md section 13.5): the offers of a match, held
//! against the match `play` writes for the same seed; and the cards of the
//! AI players in the files `play` writes, which `verify` replays (R20.31).

mod common;

use common::{first_that_gives, fresh_path, harness, played_on, stdout_of, usage_of, verify};
use protocol::MatchFile;
use protocol::match_file::decode_match_file;
use protocol::plan::decode_round_plan;
use sim::data::{CardCategory, CardCost, card_row, pack};
use sim::{Card, RoundPlan, UnitKind};

/// The file of the match `cards --seed SEED --rounds ROUNDS` prints the
/// offers of: `play` with two `medium` builders.
fn played(name: &str, seed: u64, rounds: u32) -> MatchFile {
    let out = fresh_path(name);
    let (seed, rounds) = (seed.to_string(), rounds.to_string());
    let printed = stdout_of(&[
        "play",
        "--seed",
        &seed,
        "--rounds",
        &rounds,
        "--builder",
        "medium",
        "--builder",
        "medium",
        "--out",
        &out,
    ]);
    assert_eq!(printed, "");
    decode_match_file(&std::fs::read(&out).expect("a file")).expect("a match file")
}

fn cards(seed: u64, rounds: u32) -> String {
    let (seed, rounds) = (seed.to_string(), rounds.to_string());
    stdout_of(&["cards", "--seed", &seed, "--rounds", &rounds])
}

fn card_named(name: &str) -> Card {
    Card::ALL
        .into_iter()
        .find(|card| card.identifier() == name)
        .unwrap_or_else(|| panic!("no card {name}"))
}

fn kind_named(name: &str) -> UnitKind {
    UnitKind::ALL
        .into_iter()
        .find(|kind| kind.name().to_lowercase() == name)
        .unwrap_or_else(|| panic!("no kind {name}"))
}

/// The plans of `file`, each with its round and its slot.
fn plans(file: &MatchFile) -> Vec<(u32, u8, RoundPlan)> {
    file.rounds
        .iter()
        .flat_map(|round| {
            round.plans.iter().map(|revealed| {
                let plan = decode_round_plan(&revealed.plan).expect("a plan");
                (round.round, revealed.slot, plan)
            })
        })
        .collect()
}

/// Section 13.5: "For each round from 2 on, and each card of its offer in
/// order, it prints one line `offer ROUND POSITION CARD KIND COST`".
#[test]
fn section_13_5_cards_prints_four_cards_a_round_from_round_2_on() {
    let text = cards(1, 5);
    let offers = common::lines_of(&text, "offer");
    let positions: Vec<(&str, &str)> = offers.iter().map(|words| (words[1], words[2])).collect();
    let expected: Vec<(String, String)> = (2..=5)
        .flat_map(|round| (1..=4).map(move |place| (round.to_string(), place.to_string())))
        .collect();
    let expected: Vec<(&str, &str)> = expected
        .iter()
        .map(|(round, place)| (round.as_str(), place.as_str()))
        .collect();
    assert_eq!(positions, expected, "{text}");
    for words in &offers {
        assert_eq!(words.len(), 6, "{words:?}");
        let row = card_row(card_named(words[3]));
        let round: u32 = words[1].parse().expect("a round");
        assert!(row.first_round <= round, "{words:?}");
        assert_eq!(words[4] == "-", !row.is_template(), "{words:?}");
        if row.is_template() {
            kind_named(words[4]);
        }
        let cost = match row.cost {
            CardCost::Gold(gold) => gold.to_string(),
            CardCost::PerPackOfKind { .. } => "-".to_string(),
        };
        assert_eq!(words[5], cost, "{words:?}");
    }
    // A match of one round has no offer.
    assert_eq!(cards(1, 1), "");
}

/// Section 13.5: the offers are those of the match `play` plays with that
/// seed, and "a match decided sooner prints the rounds it had". Every plan
/// of the match that takes a card chose what the card printed at that place
/// asks for, and has drops exactly when that card drops something.
#[test]
fn section_13_5_cards_prints_the_offers_of_the_match_play_plays() {
    let text = cards(1, 100);
    let file = played("cards-decided", 1, 100);
    let offers = common::lines_of(&text, "offer");
    let last: usize = offers.last().expect("an offer")[1]
        .parse()
        .expect("a round");
    assert_eq!(last, file.rounds.len());
    assert!(last < 100, "the match is decided sooner");

    let mut taken = 0;
    for (round, slot, plan) in plans(&file) {
        if plan.card == 0 {
            assert_eq!(plan.drops, vec![]);
            continue;
        }
        let (round, position) = (round.to_string(), plan.card.to_string());
        let words = offers
            .iter()
            .find(|words| words[1] == round && words[2] == position)
            .unwrap_or_else(|| panic!("round {round}: no card {position}"));
        let row = card_row(card_named(words[3]));
        let chose = |value: u8| value != RoundPlan::default().card_kind;
        let drops = row.category == CardCategory::UnitDrop;
        assert_eq!(
            (chose(plan.card_kind), !plan.drops.is_empty()),
            (row.asks.kind, drops),
            "round {round} slot {slot}: {words:?}"
        );
        taken += 1;
    }
    assert!(taken > 0, "no card was taken");
}

/// Section 13.5: the line of a Wild Drop (R20.15) "is followed by one line
/// `wild ROUND SLOT KIND` for each player who is not out, in slot order",
/// and no other card's is. In two rounds of a duel nobody goes out.
#[test]
fn section_13_5_cards_prints_the_kinds_of_a_wild_drop() {
    let text = first_that_gives(SEED_WITH_A_WILD_DROP, "a Wild Drop", |seed| {
        Some(cards(seed, 3)).filter(|text| text.contains(" wild_drop "))
    });
    let lines: Vec<Vec<&str>> = text.lines().map(|line| line.split(' ').collect()).collect();
    let mut wild_drops = 0;
    for (index, words) in lines.iter().enumerate() {
        if words[0] != "offer" {
            continue;
        }
        let after: Vec<&Vec<&str>> = lines[index + 1..]
            .iter()
            .take_while(|next| next[0] == "wild")
            .collect();
        if words[3] != "wild_drop" {
            assert!(after.is_empty(), "{text}");
            continue;
        }
        wild_drops += 1;
        let slots: Vec<&str> = after.iter().map(|next| next[2]).collect();
        assert_eq!(slots, ["0", "1"], "{text}");
        for next in after {
            assert_eq!((next.len(), next[1]), (4, words[1]), "{text}");
            assert_eq!(pack(kind_named(next[3])).tier, 2, "{text}");
        }
    }
    assert!(wild_drops > 0, "{text}");
}

/// A seed whose match offers a Wild Drop in its first three rounds.
const SEED_WITH_A_WILD_DROP: u64 = 1;

/// Section 13.5 and R20.31: the AI players of `play` take cards in every
/// layout, and `verify`, which makes each AI's plan again from the replayed
/// match, finds nothing different.
#[test]
fn r20_31_the_ais_of_play_take_cards_and_their_file_verifies_in_every_layout() {
    for (layout, seats) in [("duel", 2), ("ffa-4", 4), ("rr-8", 8)] {
        let wanted = format!("one of {seats} seats that takes a card");
        let path = first_that_gives(5, &wanted, |seed| {
            let (path, file) = played_on(&format!("cards-{layout}"), layout, seed, 3);
            let takes_one = plans(&file).iter().any(|(_, _, plan)| plan.card != 0);
            takes_one.then_some(path)
        });
        let (status, _, errors) = verify(&path);
        assert_eq!((status, errors.as_str()), (Some(0), ""), "{layout}");
    }
}

/// Section 13.5: "N is at least 1 ... the options come in either order, each
/// once" (section 13.1: status 2 after the usage text), and "its output is
/// the same on every run".
#[test]
fn section_13_1_cards_with_arguments_it_does_not_understand_gives_status_2() {
    let cases: [&[&str]; 9] = [
        &["cards"],
        &["cards", "--seed", "1"],
        &["cards", "--rounds", "2"],
        &["cards", "--seed", "1", "--rounds", "0"],
        &["cards", "--seed", "x", "--rounds", "2"],
        &["cards", "--seed", "1", "--rounds"],
        &["cards", "--seed", "1", "--rounds", "2", "--seed", "1"],
        &["cards", "--seed", "1", "--rounds", "2", "--rounds", "2"],
        &["cards", "--seed", "1", "--rounds", "2", "--out", "x"],
    ];
    for args in cases {
        let usage = usage_of(args);
        assert!(
            usage.contains("mech-harness cards --seed S --rounds N"),
            "{usage}"
        );
    }
    let either = harness(&["cards", "--rounds", "3", "--seed", "1"]);
    assert_eq!(either.status.code(), Some(0));
    assert_eq!(String::from_utf8(either.stdout).expect("text"), cards(1, 3));
}
