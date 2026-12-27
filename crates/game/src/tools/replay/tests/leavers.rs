//! A replay in the game of a match in which a person left mid-round and
//! the match went on (SPECS.md section 16.9, A134): "A replay of a match
//! file ... uses what the file records, so that it matches the live match
//! also when a player went out mid-round."
//!
//! The matches are played by sessions on the in-memory transport, with the
//! table of `session`'s own tests; the file is the one client 0 wrote at
//! Game over.

mod api {
    pub use session::*;
}
#[path = "../../../../../session/tests/support/mod.rs"]
mod support;

use protocol::MatchFile;
use session::Command;
use session::view::PhaseView;

use self::support::leavers::{
    LiveEnd, free_for_all_with_a_leaver, live_end, round_robin_with_leavers,
};
use super::{Answer, Replay, battle_on_screen, in_match, phase, watch_battle};

/// What Game over of a replay shows, in the shape of [`LiveEnd`].
struct Shown {
    life_points: Vec<i32>,
    points: Vec<u32>,
    out: Vec<u8>,
    placings: Vec<(u8, u8)>,
}

/// Watches the replay of `live`'s file to Game over, checking on the way
/// that every round shows the attempt the file says counted, with the
/// file's final digest (DV4).
fn watched(live: &LiveEnd) -> Shown {
    let file = &live.file;
    let mut replay = Replay::start(file.clone(), None);
    for file_round in &file.rounds {
        let attempt = file_round.attempts.last().expect("an attempt");
        let (round, shown_attempt, _) = battle_on_screen(&replay);
        assert_eq!((round, shown_attempt), (file_round.round, attempt.attempt));
        watch_battle(&mut replay);
        assert_eq!(phase(&replay), "result");
        {
            let view = replay.view().expect("not broken");
            let check = in_match(&view).last_round.expect("the round's status");
            assert_eq!(check.digest, attempt.digest, "round {round}");
        }
        assert_eq!(replay.command(&Command::Continue), Answer::Stays);
    }
    assert_eq!(phase(&replay), "game over");
    let view = replay.view().expect("not broken");
    let shown = in_match(&view);
    let PhaseView::GameOver(over) = &shown.phase else {
        panic!("Game over");
    };
    let mut players: Vec<_> = shown.state.players.iter().collect();
    players.sort_by_key(|player| player.slot);
    Shown {
        life_points: players.iter().map(|player| player.lp).collect(),
        points: shown.players.iter().map(|player| player.points).collect(),
        out: players
            .iter()
            .filter(|player| player.out)
            .map(|player| player.slot.0)
            .collect(),
        placings: over
            .placings
            .iter()
            .map(|placing| (placing.player.0, placing.place))
            .collect(),
    }
}

/// Section 16.9, a free-for-all: slot 1 surrendered during attempt 0 of
/// round 1, which was fought again without their Sniper. The replay shows
/// attempt 1 as the match fought it, and at Game over the points, the
/// players who are out and the placings of the match.
#[test]
fn section_16_9_a_replay_of_a_free_for_all_with_a_leaver_matches_the_match() {
    let live = live_end(&free_for_all_with_a_leaver());
    let shown = watched(&live);
    assert_eq!(shown.points, live.points);
    assert_eq!(shown.points, [200, 0, 0, 0]);
    assert_eq!(shown.out, live.out);
    assert_eq!(shown.placings, live.placings);
}

/// Section 16.9, a round robin: slot 5 went out in Build 2 after the pairs
/// were worked out, and slot 2 during the battle of round 3. The replay
/// fights the file's pairs, and at Game over shows the life points, the
/// players who are out and the placings of the match.
#[test]
fn section_16_9_a_replay_of_a_round_robin_with_leavers_matches_the_match() {
    let live = live_end(&round_robin_with_leavers());
    let shown = watched(&live);
    assert_eq!(shown.life_points, live.life_points);
    assert_eq!(shown.out, live.out);
    assert_eq!(shown.placings, live.placings);
    // The same match, whose file lost the pairs of a round (A262).
    a_round_robin_round_without_pairs_breaks_the_replay(live.file);
}

/// Section 16.9: "A file whose round of a round robin has an attempt and
/// no pairs cannot be replayed to the end": the replay shows the rounds
/// before it and is then broken (13.3).
fn a_round_robin_round_without_pairs_breaks_the_replay(mut file: MatchFile) {
    file.rounds[1].pairs.clear();
    let mut replay = Replay::start(file, None);
    assert!(!replay.is_broken());
    assert_eq!(battle_on_screen(&replay).0, 1);
    watch_battle(&mut replay);
    replay.command(&Command::Continue);
    assert!(replay.is_broken());
}
