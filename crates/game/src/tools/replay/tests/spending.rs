//! SPECS.md section 13.3 with section 10.7, "Spent this round" (R18.13): a
//! replay's Result screen shows each player's spending of the round as the
//! live match's does, worked out with the same function of `session`.

use session::Command;
use session::view::{PhaseView, PlayerRoundStatistics, RoundSpending, RoundStatistics};

use super::{in_match, phase, played_to_the_end, watch_battle};
use crate::tools::replay::Replay;

/// The "Spent" lines on the replay's Result screen.
fn spent_on_screen(replay: &Replay) -> Vec<RoundSpending> {
    let view = replay.view().expect("not broken");
    let PhaseView::Result(result) = &in_match(&view).phase else {
        panic!("the Result screen");
    };
    result.spent.to_vec()
}

/// What the plans of the round of `now` cost each player: the live match's
/// spending up to that round less its spending up to the round `before`,
/// subtracted here by hand.
fn added(before: Option<&RoundStatistics>, now: &RoundStatistics) -> Vec<RoundSpending> {
    now.players
        .iter()
        .map(|point| {
            let was = before.and_then(|entry| entry.of(point.slot));
            let was = |gold: fn(&PlayerRoundStatistics) -> u32| was.map_or(0, gold);
            RoundSpending {
                slot: point.slot,
                // Not the army value, which a card's drop raises without gold.
                units: point.unit_gold - was(|was| was.unit_gold),
                techs: point.tech_gold - was(|was| was.tech_gold),
                levels: point.level_gold - was(|was| was.level_gold),
                cards: point.card_gold - was(|was| was.card_gold),
                from_cards: point.gold_from_cards - was(|was| was.gold_from_cards),
            }
        })
        .collect()
}

/// R18.13 in a replay: each round's "Spent" lines are those of the live
/// match, whose Game over statistics hold every player's spending up to
/// each round (section 10.8); both players of this match are in to the end,
/// so each has a line every round.
#[test]
fn section_13_3_a_replay_shows_what_each_player_spent_in_the_round() {
    let (file, live) = played_to_the_end(5);
    assert!(live.len() >= 2, "a match of two rounds or more");
    let mut replay = Replay::start(file, None);
    let mut on_techs_or_levels = 0;
    for (index, entry) in live.iter().enumerate() {
        watch_battle(&mut replay);
        let before = index.checked_sub(1).and_then(|index| live.get(index));
        let expected = added(before, entry);
        assert_eq!(spent_on_screen(&replay), expected, "round {}", entry.round);
        on_techs_or_levels += expected
            .iter()
            .map(|spent| spent.techs + spent.levels)
            .sum::<u32>();
        replay.command(&Command::Continue);
    }
    assert_eq!(phase(&replay), "game over");
    // The comparison is not one of units alone.
    assert!(on_techs_or_levels > 0);
}
