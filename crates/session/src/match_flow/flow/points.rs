//! Points in a free-for-all (SPECS.md rule R16.3): "surviving units give
//! points to their owner, totaling at 3000. The first player to reach 3000
//! wins the game."
//!
//! A free-for-all has no life points: after each round that counts, every
//! player who was in the battle gains the unit values of their own units
//! alive in the final state, and the match is decided once a player has
//! 3,000 points or more. Both follow from data every client holds, the
//! final state of the battle and the points so far, and the two pure
//! functions are public so that a replay works them out with the same code
//! as a match (section 13.3).

use protocol::event::PointsChange;
use sim::data::pack;
use sim::rules::MatchDecision;
use sim::{BattleState, LayoutId, Slot, TeamId, Unit, UnitKind};

use super::game::Player;

/// R16.3: whether a match on `layout` is played for points, with no life
/// points: the free-for-all.
///
/// The one place that says so. The match flow, the stepper of
/// [`crate::replay`] and the placings ask it, and the view hands it on as
/// [`crate::view::scores_points`], which the screens ask of a match and of
/// a lobby's settings.
pub fn scores_points(layout: LayoutId) -> bool {
    match layout {
        LayoutId::Ffa4 => true,
        LayoutId::Duel | LayoutId::Test8 | LayoutId::Rr8 => false,
    }
}

/// What one player gains from one battle (R16.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PointsGain {
    /// The player.
    pub player: Slot,
    /// The points gained: zero or more.
    pub points: u32,
}

/// R16.3: what "every player who was in the battle gains" from a battle
/// that is over, in slot order, zero included: "the sum of the unit values
/// (section 12.2) of their own units alive in the final state, units
/// spawned by Scavenge counting as Chaff, whether one team, none or several
/// were left".
pub fn points_gained(battle: &BattleState) -> Vec<PointsGain> {
    battle
        .players
        .iter()
        .map(|player| PointsGain {
            player: player.slot,
            points: battle
                .units
                .iter()
                .filter(|unit| unit.alive && unit.owner == player.slot)
                .map(unit_value)
                .fold(0, u32::saturating_add),
        })
        .collect()
}

/// Section 12.2: the unit value of a unit; one spawned by Scavenge counts as
/// Chaff (R16.3, as in R8.16).
fn unit_value(unit: &Unit) -> u32 {
    let counted_as = if unit.id.is_spawned() {
        UnitKind::Chaff
    } else {
        unit.kind
    };
    pack(counted_as).unit_value
}

/// R16.3: where a free-for-all stands after a round that counted, from
/// every player's team and points, whoever is out: "if any player has 3,000
/// points or more, the player with the most points wins the match; if two
/// or more share the most, the match is a draw with no winner". Otherwise
/// the match goes on.
pub fn points_decision(points: &[(TeamId, u32)], points_to_win: u32) -> MatchDecision {
    let Some(most) = points.iter().map(|(_, points)| *points).max() else {
        return MatchDecision::Undecided;
    };
    if most < points_to_win {
        return MatchDecision::Undecided;
    }
    let mut leaders = points
        .iter()
        .filter(|(_, points)| *points == most)
        .map(|(team, _)| *team);
    match (leaders.next(), leaders.next()) {
        (Some(team), None) => MatchDecision::Won(team),
        _ => MatchDecision::Draw,
    }
}

/// Section 16.9: every player's points as they stand, for a `round_result`
/// in which nothing was gained: one item per player of the match, in slot
/// order, `after` equal to `before`.
pub(super) fn unchanged(players: &[Player]) -> Vec<PointsChange> {
    players
        .iter()
        .map(|player| PointsChange {
            player: player.slot,
            before: player.points,
            after: player.points,
        })
        .collect()
}

/// R16.3, for a round that counts (R7.12): every player who was in `battle`
/// gains its points. Answers every player's points before and after, in
/// slot order (section 16.9).
///
/// A player who surrendered or forfeited while the battle ran was in it, so
/// they gain like the others: the points then do not depend on when the
/// message reached this client.
pub(super) fn count_round(players: &mut [Player], battle: &BattleState) -> Vec<PointsChange> {
    let mut changes = unchanged(players);
    for gain in points_gained(battle) {
        let Some(player) = players.iter_mut().find(|player| player.slot == gain.player) else {
            continue;
        };
        player.points = player.points.saturating_add(gain.points);
        if let Some(change) = changes
            .iter_mut()
            .find(|change| change.player == gain.player)
        {
            change.after = player.points;
        }
    }
    changes
}

/// R16.3: where the match stands on the points of `players`, with the
/// match's points to win (section 4.4).
pub(super) fn decision(players: &[Player], points_to_win: u32) -> MatchDecision {
    let points: Vec<(TeamId, u32)> = players
        .iter()
        .map(|player| (player.team, player.points))
        .collect();
    points_decision(&points, points_to_win)
}

#[cfg(test)]
mod tests;
