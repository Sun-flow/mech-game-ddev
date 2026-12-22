//! The gold cards give after a battle (SPECS.md R20.11), in a live match, in
//! its replay and in the re-run of a mismatch report: a later plan may spend
//! it, so all three must count it alike (section 16.9).

mod api {
    pub use session::*;
}
mod support;

use session::ReportRequest;
use session::report::rerun;
use sim::{MatchState, Slot};

use support::Table;
use support::gold_cards::{LAST_ROUND, duel_with_gold_cards};
use support::leavers::next_build;

/// The match state of client `client`, in a build phase.
fn live(table: &Table, client: usize) -> MatchState {
    table.in_match(client, |view| view.state.clone())
}

/// R20.11 in the match of [`duel_with_gold_cards`]. Both clients and the
/// stepper hold the same match state at the start of every build phase.
///
/// The gold by hand, from the 300 of round 1 and 400, 600, 800, 1,000 and
/// 1,200 for rounds 2 to 6 (R8.20), with 50 for a round's skipped card:
///
/// | Round | Slot 0 | Slot 1 |
/// | --- | --- | --- |
/// | 1 | 300 - 200 = 100 | 300 - 100 = 200 |
/// | 2 | 500 + 50 - 200 = 350 | 600 + 50 - 100 = 550 |
/// | 3 | 950 - 200 (the card) - 200 = 550, then 30 for three Snipers | 1,150 - 100 (the card) - 100 = 950, then 50 |
/// | 4 | 1,380 + 50 - 200 = 1,230, then 40 for four | 1,800 + 50 - 100 = 1,750, then 50 |
/// | 5 | 2,270 + 50 - 200 = 2,120, then 40 | 2,800 + 50 - 2,800 = 50, then 50 |
#[test]
fn r20_11_the_gold_after_a_battle_is_the_same_live_replayed_and_run_again() {
    let mut gold = Vec::new();
    let table = duel_with_gold_cards(|table| {
        let state = live(table, 0);
        assert_eq!(live(table, 1), state, "round {}", state.round);
        let file = table.clients[0].files.last().expect("a file");
        assert_eq!(next_build(file, &[]), state, "round {}", state.round);
        gold.push((state.players[0].gold, state.players[1].gold));
    });
    assert_eq!(
        gold,
        [
            (500, 600),
            (950, 1_150),
            (1_380, 1_800),
            (2_270, 2_800),
            (3_360, 1_300)
        ]
    );

    // Slot 1's plan of the last round spends the consolation of two rounds,
    // so the re-run can create its battle only with that gold: it has a
    // window.
    let file = table.clients[0].files.last().expect("a file").clone();
    let report = rerun(&ReportRequest {
        match_file: file,
        round: LAST_ROUND,
        attempt: 0,
        board: 0,
        pairs: Vec::new(),
        out: Vec::new(),
        player: Slot(0),
        digests: Vec::new(),
        corrupt_tick: None,
    });
    assert!(!report.window.is_empty());
}
