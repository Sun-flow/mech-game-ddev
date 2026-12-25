//! The ban vote (SPECS.md rule R16.10): which kinds a match bans, from the
//! pick lists its players revealed (R8.29).
//!
//! A pure function of the match ID and the lists, so that every client, a
//! replay and the re-run of a mismatch report reach the same banned set.

use protocol::MatchId;
use protocol::hash::ban_order_seed;
use sim::data::rule_constants;
use sim::{Rng, UnitKind};

/// The Fisher-Yates shuffle of R16.4 and R16.10: "from the last place down
/// to place 1, drawing `next value % (i + 1)` for place i (no value is
/// drawn for place 0)", the item at place i changing places with the one at
/// the place drawn.
///
/// Place 0 could only change places with itself. That no value is drawn
/// for it matters in R16.4, where the same generator goes on to the next
/// shuffle and to the copy's draw (R16.5).
pub(crate) fn shuffle<T>(rng: &mut Rng, items: &mut [T]) {
    for place in (1..items.len()).rev() {
        let places = u64::try_from(place).map_or(u64::MAX, |place| place.saturating_add(1));
        let drawn = usize::try_from(rng.next_u64() % places).unwrap_or(0);
        items.swap(place, drawn);
    }
}

/// R16.10: the order that settles a tie of the vote: the 16 kinds of
/// section 12.1 that can be bought, shuffled by a generator seeded from the
/// match. The Thrall, which cannot be banned, is not among them (R21.13).
fn tie_order(match_id: &MatchId) -> [UnitKind; UnitKind::COUNT] {
    let mut kinds = UnitKind::ALL;
    let mut rng = Rng::from_seed(ban_order_seed(match_id));
    shuffle(&mut rng, &mut kinds);
    kinds
}

/// R16.10: the kinds a match bans, in the order of the vote.
///
/// `lists` holds one pick list per player whose list is valid (R8.29); a
/// list that broke the rules is not among them, its player having forfeited
/// (R7.11). "Count, for each kind, the players who named it. Order the named
/// kinds by that count, highest first; kinds with the same count are put in
/// the order of a shuffle seeded from the match ... The first 4 kinds of
/// that order, or all of them if fewer are named, are banned."
///
/// In a duel at most 4 kinds can be named, so every named kind is banned:
/// the union of the lists, as R8.29 had it before.
pub fn ban_vote(match_id: &MatchId, lists: &[Vec<UnitKind>]) -> Vec<UnitKind> {
    let most = usize::try_from(rule_constants().most_kinds_banned).unwrap_or(usize::MAX);
    vote_up_to(match_id, lists, most)
}

/// R16.10 with A142: the kinds a match of `seats` seats bans. "In a duel
/// the vote is not held: every named kind is banned, as before, up to 6
/// with 3 bans per player"; with more seats, [`ban_vote`].
pub fn match_bans(match_id: &MatchId, lists: &[Vec<UnitKind>], seats: usize) -> Vec<UnitKind> {
    if seats <= 2 {
        vote_up_to(match_id, lists, usize::MAX)
    } else {
        ban_vote(match_id, lists)
    }
}

/// The vote of R16.10, banning at most `most` kinds.
fn vote_up_to(match_id: &MatchId, lists: &[Vec<UnitKind>], most: usize) -> Vec<UnitKind> {
    // The named kinds in the tie order, each with the players who named it.
    let mut named: Vec<(UnitKind, usize)> = tie_order(match_id)
        .into_iter()
        .map(|kind| {
            let players = lists.iter().filter(|list| list.contains(&kind)).count();
            (kind, players)
        })
        .filter(|(_, players)| *players > 0)
        .collect();
    // A stable sort: kinds with the same count keep the tie order.
    named.sort_by_key(|(_, players)| std::cmp::Reverse(*players));
    named.into_iter().take(most).map(|(kind, _)| kind).collect()
}

#[cfg(test)]
mod tests {
    use protocol::MatchId;
    use protocol::hash::ban_order_seed;
    use sim::data::rule_constants;
    use sim::{Rng, UnitKind};

    use super::{ban_vote, shuffle, tie_order};

    const MATCH: MatchId = MatchId([0x39; 16]);

    /// The shuffle of R16.10, written out from the rule for the 16 places of
    /// the kinds that can be bought: for place 15 down to place 1, the value
    /// drawn `% (place + 1)` names the place it changes with.
    fn shuffled_by_the_rule(match_id: &MatchId) -> Vec<UnitKind> {
        let mut rng = Rng::from_seed(ban_order_seed(match_id));
        let mut kinds = UnitKind::ALL.to_vec();
        let mut place = 15;
        while place >= 1 {
            let drawn = (rng.next_u64() % (place as u64 + 1)) as usize;
            let (at_place, at_drawn) = (kinds[place], kinds[drawn]);
            kinds[place] = at_drawn;
            kinds[drawn] = at_place;
            place -= 1;
        }
        kinds
    }

    /// Where `kind` stands in the tie order of `match_id`.
    fn tie_place(match_id: &MatchId, kind: UnitKind) -> usize {
        shuffled_by_the_rule(match_id)
            .iter()
            .position(|held| *held == kind)
            .expect("every kind is in the shuffle")
    }

    #[test]
    fn section_12_4_most_kinds_banned_in_a_match_is_4() {
        assert_eq!(rule_constants().most_kinds_banned, 4);
    }

    #[test]
    fn r16_10_the_shuffle_draws_from_the_last_place_down() {
        // With a generator of known values (R6.24, seed 1): place 3 draws
        // 0xCFC5D07F6F03C29B % 4 = 3, place 2 draws 0xBF424132963FE08D % 3,
        // place 1 draws 0x19A37D5757AAF520 % 2 = 0.
        let second = usize::try_from(0xBF42_4132_963F_E08D_u64 % 3).expect("below 3");
        let mut expected = ['a', 'b', 'c', 'd'];
        expected.swap(3, 3);
        expected.swap(2, second);
        expected.swap(1, 0);
        let mut items = ['a', 'b', 'c', 'd'];
        shuffle(&mut Rng::from_seed(1), &mut items);
        assert_eq!(items, expected);
    }

    #[test]
    fn r16_10_the_tie_order_is_the_16_kinds_shuffled_from_the_match() {
        for id in [[0; 16], [0x39; 16], [0xFF; 16]] {
            let match_id = MatchId(id);
            let order = tie_order(&match_id);
            assert_eq!(order.to_vec(), shuffled_by_the_rule(&match_id));
            // A shuffle: every kind once.
            let mut sorted = order.to_vec();
            sorted.sort();
            assert_eq!(sorted, UnitKind::ALL.to_vec());
            assert_eq!(sorted.len(), 16);
            // The Thrall cannot be banned, so it is in no order (R21.13).
            assert!(!sorted.contains(&UnitKind::Thrall));
        }
        // "Seeded from the match": another match, another order.
        assert_ne!(tie_order(&MatchId([0; 16])), tie_order(&MatchId([1; 16])));
    }

    #[test]
    fn r16_10_no_named_kind_bans_nothing() {
        assert_eq!(ban_vote(&MATCH, &[]), Vec::new());
        assert_eq!(ban_vote(&MATCH, &[Vec::new(), Vec::new()]), Vec::new());
    }

    /// "In a duel at most 4 kinds can be named, so every named kind is
    /// banned, as before": the union of the two lists (R8.29).
    #[test]
    fn r16_10_in_a_duel_every_named_kind_is_banned() {
        let lists = [
            vec![UnitKind::Chaff, UnitKind::Striker],
            vec![UnitKind::Sniper, UnitKind::Dragoon],
        ];
        let mut banned = ban_vote(&MATCH, &lists);
        banned.sort();
        let mut union = vec![
            UnitKind::Chaff,
            UnitKind::Striker,
            UnitKind::Sniper,
            UnitKind::Dragoon,
        ];
        union.sort();
        assert_eq!(banned, union);

        // A kind both named is banned once.
        let lists = [
            vec![UnitKind::Chaff, UnitKind::Striker],
            vec![UnitKind::Striker],
        ];
        let mut banned = ban_vote(&MATCH, &lists);
        banned.sort();
        let mut union = vec![UnitKind::Chaff, UnitKind::Striker];
        union.sort();
        assert_eq!(banned, union);
    }

    #[test]
    fn r16_10_fewer_than_4_named_kinds_are_all_banned() {
        let lists = [
            vec![UnitKind::Scout],
            vec![UnitKind::Scout, UnitKind::Shield],
            Vec::new(),
            vec![UnitKind::Ranger],
        ];
        let banned = ban_vote(&MATCH, &lists);
        assert_eq!(banned.len(), 3);
        // "Highest first".
        assert_eq!(banned.first(), Some(&UnitKind::Scout));
    }

    /// "Order the named kinds by that count, highest first ... The first 4
    /// kinds of that order ... are banned."
    #[test]
    fn r16_10_the_4_kinds_most_players_named_are_banned() {
        // Sniper 4, Chaff 3, Striker 2, Dragoon 2, Scout 1, Shield 1,
        // Ranger 1, Bruiser 1: eight players, each naming two.
        let lists = [
            vec![UnitKind::Sniper, UnitKind::Chaff],
            vec![UnitKind::Sniper, UnitKind::Chaff],
            vec![UnitKind::Sniper, UnitKind::Chaff],
            vec![UnitKind::Sniper, UnitKind::Striker],
            vec![UnitKind::Striker, UnitKind::Dragoon],
            vec![UnitKind::Dragoon, UnitKind::Scout],
            vec![UnitKind::Shield, UnitKind::Ranger],
            vec![UnitKind::Bruiser],
        ];
        let banned = ban_vote(&MATCH, &lists);
        assert_eq!(banned.len(), 4);
        assert_eq!(banned[..2], [UnitKind::Sniper, UnitKind::Chaff]);
        // Striker and Dragoon share a count: the shuffle orders them.
        let mut tied = [UnitKind::Striker, UnitKind::Dragoon];
        tied.sort_by_key(|kind| tie_place(&MATCH, *kind));
        assert_eq!(banned[2..], tied[..]);
    }

    /// "Kinds with the same count are put in the order of a shuffle seeded
    /// from the match."
    #[test]
    fn r16_10_a_tie_for_the_last_places_is_settled_by_the_shuffle() {
        // Four players name eight different kinds, each once: the four
        // that come first in the shuffle are banned.
        let lists = [
            vec![UnitKind::Sentinel, UnitKind::Bruiser],
            vec![UnitKind::Striker, UnitKind::Ranger],
            vec![UnitKind::Chaff, UnitKind::Scout],
            vec![UnitKind::Sniper, UnitKind::Shield],
        ];
        for id in [[0; 16], [1; 16], [0x39; 16], [0xA7; 16]] {
            let match_id = MatchId(id);
            let named: Vec<UnitKind> = shuffled_by_the_rule(&match_id)
                .into_iter()
                .filter(|kind| lists.iter().any(|list| list.contains(kind)))
                .collect();
            assert_eq!(ban_vote(&match_id, &lists), named[..4], "{id:?}");
        }
        // One kind named twice goes before the tie.
        let mut lists = lists.to_vec();
        lists[3] = vec![UnitKind::Sniper, UnitKind::Sentinel];
        let banned = ban_vote(&MATCH, &lists);
        assert_eq!(banned.first(), Some(&UnitKind::Sentinel));
        let named: Vec<UnitKind> = shuffled_by_the_rule(&MATCH)
            .into_iter()
            .filter(|kind| *kind != UnitKind::Sentinel)
            .filter(|kind| lists.iter().any(|list| list.contains(kind)))
            .collect();
        assert_eq!(banned[1..], named[..3]);
    }

    /// The vote does not depend on the order the lists come in: it counts
    /// players.
    #[test]
    fn r16_10_the_vote_counts_players_whatever_their_order() {
        let lists = vec![
            vec![UnitKind::Sentinel, UnitKind::Bruiser],
            vec![UnitKind::Striker, UnitKind::Sentinel],
            vec![UnitKind::Chaff, UnitKind::Scout],
            vec![UnitKind::Sniper, UnitKind::Shield],
        ];
        let mut turned = lists.clone();
        turned.reverse();
        for list in &mut turned {
            list.reverse();
        }
        assert_eq!(ban_vote(&MATCH, &lists), ban_vote(&MATCH, &turned));
    }
}
