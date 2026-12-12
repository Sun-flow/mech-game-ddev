//! Placings (SPECS.md rule R16.11): every player's place at the end of a
//! match, from what the match holds about each player.
//!
//! A pure function, so that the match flow of every layout feeds it the
//! same way: the free-for-all its points (R16.3), the round robin and the
//! duel the round each player went out in (R8.30).

use protocol::event::Placing;
use protocol::match_file::{FilePlacing, OutReason};
use sim::{LayoutId, Slot, TeamId};

/// How a player went out of a match (R8.30), as Game over names it (section
/// 16.7): "0 LP in round n", "surrendered in round n", "forfeited in round
/// n".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum OutHow {
    /// On life points, after a round that counted.
    LifePoints,
    /// By surrendering (R7.21).
    Surrender,
    /// By forfeiting, for this reason (section 4.1).
    Forfeit(OutReason),
}

/// When and how a player went out.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct WentOut {
    /// The round: n for a player "out after round n (on LP, R8.30) or
    /// during round n (surrender, forfeit)". The ban phase is round 0.
    pub(crate) round: u32,
    /// How.
    pub(crate) how: OutHow,
}

/// Which rule of R16.11 places the players of a match.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum PlacingRule {
    /// The free-for-all: "by points at the end, most first, whoever was
    /// out".
    Points,
    /// The round robin: "by when they went out, later better". The duel
    /// and the test layout, which keep life points too, use it as well: the
    /// winner is first and the other player second, and a draw shares first
    /// place.
    WhenOut,
}

impl PlacingRule {
    /// The rule of a match on `layout`.
    pub(crate) fn of(layout: LayoutId) -> PlacingRule {
        match layout {
            LayoutId::Ffa4 => PlacingRule::Points,
            LayoutId::Duel | LayoutId::Test8 | LayoutId::Rr8 => PlacingRule::WhenOut,
        }
    }
}

/// What the placings need to know about one player at the end of a match.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Standing {
    /// The player's slot.
    pub(crate) slot: Slot,
    /// The player's team.
    pub(crate) team: TeamId,
    /// The player's points at the end (R16.3); 0 outside a free-for-all.
    pub(crate) points: u32,
    /// The round the player went out in; `None` for a player still in the
    /// match at its end.
    pub(crate) out_round: Option<u32>,
}

/// What a player is ranked by: a higher key is a better place, equal keys
/// share one.
fn key(rule: PlacingRule, winner_team: Option<TeamId>, standing: &Standing) -> (u8, u32) {
    let won = winner_team == Some(standing.team);
    match rule {
        // "Equal points share a place, except that the winner is always
        // alone in first place."
        PlacingRule::Points => (u8::from(won), standing.points),
        // "The winning team's players are first. The others are placed by
        // when they went out, later better." A player who never went out
        // stands above everyone who did; without a winner (a match that
        // could not be verified) such players share the first place.
        PlacingRule::WhenOut => match standing.out_round {
            _ if won => (2, 0),
            None => (1, 0),
            Some(round) => (0, round),
        },
    }
}

/// R16.11: every player's place, "from 1 to the number of seats", in place
/// order, players who share a place in slot order.
///
/// "Players who share a place are followed by the place after them skipped
/// as many times as they are minus one": a player's place is 1 plus the
/// number of players placed above them.
///
/// - [`PlacingRule::Points`]: by points, most first, whoever was out; equal
///   points share a place; the players of `winner_team` are first, alone.
///   Without a winner (a draw, R16.3) the players with the most points
///   share first place.
/// - [`PlacingRule::WhenOut`]: the players of `winner_team` are first; the
///   others by the round they went out in, later better, the same round
///   sharing a place. "A draw shares first place between the players who
///   went out last."
pub(crate) fn placings(
    rule: PlacingRule,
    winner_team: Option<TeamId>,
    standings: &[Standing],
) -> Vec<Placing> {
    let mut placed: Vec<Placing> = standings
        .iter()
        .map(|standing| {
            let own = key(rule, winner_team, standing);
            let above = standings
                .iter()
                .filter(|other| key(rule, winner_team, other) > own)
                .count();
            Placing {
                player: standing.slot,
                place: u8::try_from(above.saturating_add(1)).unwrap_or(u8::MAX),
            }
        })
        .collect();
    placed.sort_by_key(|placing| (placing.place, placing.player));
    placed
}

/// The placings as the match file holds them (section 16.7): "the same
/// list" as `match_ended`.
pub(crate) fn file_placings(placings: &[Placing]) -> Vec<FilePlacing> {
    placings
        .iter()
        .map(|placing| FilePlacing {
            player: placing.player.0,
            place: placing.place,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use protocol::event::Placing;
    use sim::{LayoutId, Slot, TeamId};

    use super::{PlacingRule, Standing, placings};

    /// A free-for-all player: every player is a team of their own.
    fn scored(slot: u8, points: u32, out_round: Option<u32>) -> Standing {
        Standing {
            slot: Slot(slot),
            team: TeamId(slot),
            points,
            out_round,
        }
    }

    /// A player of a match with life points.
    fn lasted(slot: u8, out_round: Option<u32>) -> Standing {
        scored(slot, 0, out_round)
    }

    /// (player, place) pairs, as the list is read.
    fn pairs(placings: &[Placing]) -> Vec<(u8, u8)> {
        placings
            .iter()
            .map(|placing| (placing.player.0, placing.place))
            .collect()
    }

    #[test]
    fn r16_11_the_free_for_all_places_by_points_and_the_others_by_when_out() {
        assert_eq!(PlacingRule::of(LayoutId::Ffa4), PlacingRule::Points);
        assert_eq!(PlacingRule::of(LayoutId::Rr8), PlacingRule::WhenOut);
        assert_eq!(PlacingRule::of(LayoutId::Duel), PlacingRule::WhenOut);
    }

    /// "By points at the end, most first."
    #[test]
    fn r16_11_free_for_all_by_points_most_first() {
        let standings = [
            scored(0, 1_200, None),
            scored(1, 3_100, None),
            scored(2, 400, None),
            scored(3, 2_900, None),
        ];
        let placed = placings(PlacingRule::Points, Some(TeamId(1)), &standings);
        assert_eq!(pairs(&placed), [(1, 1), (3, 2), (0, 3), (2, 4)]);
    }

    /// "Whoever was out": a player who surrendered keeps their points and
    /// is placed by them.
    #[test]
    fn r16_11_free_for_all_places_a_player_who_is_out_by_their_points() {
        let standings = [
            scored(0, 3_000, None),
            scored(1, 2_000, Some(2)),
            scored(2, 500, None),
            scored(3, 1_000, Some(1)),
        ];
        let placed = placings(PlacingRule::Points, Some(TeamId(0)), &standings);
        assert_eq!(pairs(&placed), [(0, 1), (1, 2), (3, 3), (2, 4)]);
    }

    /// "Equal points share a place", and "players who share a place are
    /// followed by the place after them skipped as many times as they are
    /// minus one".
    #[test]
    fn r16_11_equal_points_share_a_place_and_the_next_places_are_skipped() {
        let standings = [
            scored(0, 800, None),
            scored(1, 3_200, None),
            scored(2, 800, None),
            scored(3, 100, None),
        ];
        let placed = placings(PlacingRule::Points, Some(TeamId(1)), &standings);
        assert_eq!(pairs(&placed), [(1, 1), (0, 2), (2, 2), (3, 4)]);

        let standings = [
            scored(0, 800, None),
            scored(1, 3_200, None),
            scored(2, 800, None),
            scored(3, 800, None),
        ];
        let placed = placings(PlacingRule::Points, Some(TeamId(1)), &standings);
        assert_eq!(pairs(&placed), [(1, 1), (0, 2), (2, 2), (3, 2)]);
    }

    /// "Except that the winner is always alone in first place": the last
    /// player left wins (R16.3), whatever the points of those who went out.
    #[test]
    fn r16_11_the_winner_of_a_free_for_all_is_alone_in_first_place() {
        // The others surrendered; one has as many points as the winner,
        // one has more.
        let standings = [
            scored(0, 1_000, Some(3)),
            scored(1, 1_000, None),
            scored(2, 1_500, Some(4)),
            scored(3, 0, Some(4)),
        ];
        let placed = placings(PlacingRule::Points, Some(TeamId(1)), &standings);
        assert_eq!(pairs(&placed), [(1, 1), (2, 2), (0, 3), (3, 4)]);

        let standings = [
            scored(0, 1_000, Some(3)),
            scored(1, 1_000, None),
            scored(2, 1_000, Some(4)),
            scored(3, 1_000, Some(4)),
        ];
        let placed = placings(PlacingRule::Points, Some(TeamId(1)), &standings);
        assert_eq!(pairs(&placed), [(1, 1), (0, 2), (2, 2), (3, 2)]);
    }

    /// R16.3: "if two or more share the most, the match is a draw with no
    /// winner": by the general rule they share first place.
    #[test]
    fn r16_11_a_drawn_free_for_all_shares_first_place_between_the_most_points() {
        let standings = [
            scored(0, 3_050, None),
            scored(1, 2_000, None),
            scored(2, 3_050, None),
            scored(3, 100, None),
        ];
        let placed = placings(PlacingRule::Points, None, &standings);
        assert_eq!(pairs(&placed), [(0, 1), (2, 1), (1, 3), (3, 4)]);
    }

    /// "The winning team's players are first. The others are placed by when
    /// they went out, later better ... Players who went out in the same
    /// round share a place."
    #[test]
    fn r16_11_round_robin_by_when_they_went_out_later_better() {
        let standings = [
            lasted(0, Some(5)),
            lasted(1, Some(9)),
            lasted(2, None),
            lasted(3, Some(5)),
            lasted(4, Some(7)),
            lasted(5, Some(2)),
            lasted(6, Some(7)),
            lasted(7, Some(7)),
        ];
        let placed = placings(PlacingRule::WhenOut, Some(TeamId(2)), &standings);
        assert_eq!(
            pairs(&placed),
            [
                (2, 1),
                (1, 2),
                (4, 3),
                (6, 3),
                (7, 3),
                (0, 6),
                (3, 6),
                (5, 8)
            ]
        );
    }

    /// "A player out after round n (on LP, R8.30) or during round n
    /// (surrender, forfeit) is placed above everyone out earlier": only the
    /// round counts, not how.
    #[test]
    fn r16_11_out_on_life_points_and_by_surrender_in_one_round_share_a_place() {
        // Slot 1 reached 0 LP after round 4; slot 3 surrendered during it.
        let standings = [
            lasted(0, None),
            lasted(1, Some(4)),
            lasted(2, Some(3)),
            lasted(3, Some(4)),
        ];
        let placed = placings(PlacingRule::WhenOut, Some(TeamId(0)), &standings);
        assert_eq!(pairs(&placed), [(0, 1), (1, 2), (3, 2), (2, 4)]);
    }

    /// "A draw shares first place between the players who went out last."
    #[test]
    fn r16_11_a_drawn_round_robin_shares_first_place_between_the_last_out() {
        let standings = [
            lasted(0, Some(6)),
            lasted(1, Some(2)),
            lasted(2, Some(6)),
            lasted(3, Some(4)),
        ];
        let placed = placings(PlacingRule::WhenOut, None, &standings);
        assert_eq!(pairs(&placed), [(0, 1), (2, 1), (3, 3), (1, 4)]);
    }

    /// The duel by the general rule: the winner first, the other second; a
    /// draw (both out after the same round, or both plans invalid) shared.
    #[test]
    fn r16_11_a_duel_places_the_winner_first_and_shares_a_draw() {
        let won = placings(
            PlacingRule::WhenOut,
            Some(TeamId(1)),
            &[lasted(0, Some(3)), lasted(1, None)],
        );
        assert_eq!(pairs(&won), [(1, 1), (0, 2)]);
        let draw = placings(
            PlacingRule::WhenOut,
            None,
            &[lasted(0, Some(3)), lasted(1, Some(3))],
        );
        assert_eq!(pairs(&draw), [(0, 1), (1, 1)]);
    }

    /// A reading: a match that could not be verified has no winner and puts
    /// nobody out, so the players still in it share the first place, above
    /// everyone who went out before.
    #[test]
    fn r16_11_without_a_winner_the_players_still_in_share_first_place() {
        let duel = placings(
            PlacingRule::WhenOut,
            None,
            &[lasted(0, None), lasted(1, None)],
        );
        assert_eq!(pairs(&duel), [(0, 1), (1, 1)]);
        let more = placings(
            PlacingRule::WhenOut,
            None,
            &[lasted(0, None), lasted(1, Some(2)), lasted(2, None)],
        );
        assert_eq!(pairs(&more), [(0, 1), (2, 1), (1, 3)]);
    }

    /// "Every player gets a place from 1 to the number of seats."
    #[test]
    fn r16_11_every_player_gets_a_place_from_1_to_the_number_of_seats() {
        for rule in [PlacingRule::Points, PlacingRule::WhenOut] {
            for winner in [None, Some(TeamId(3))] {
                let standings: Vec<Standing> = (0..8)
                    .map(|slot| scored(slot, u32::from(slot % 3) * 100, Some(u32::from(slot % 4))))
                    .collect();
                let placed = placings(rule, winner, &standings);
                assert_eq!(placed.len(), 8);
                let mut players: Vec<u8> = placed.iter().map(|p| p.player.0).collect();
                players.sort_unstable();
                assert_eq!(players, (0..8).collect::<Vec<u8>>());
                assert!(placed.iter().all(|p| (1..=8).contains(&p.place)));
                // Someone is first.
                assert_eq!(placed.first().map(|p| p.place), Some(1));
            }
        }
    }
}
