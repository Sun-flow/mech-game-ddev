//! What the charts of the result screens show: "Damage this round" (UI10,
//! SPECS.md section 10.7) and the match statistics (UI11, section 10.8).
//!
//! All are worked out from data every client holds: the final state of a
//! battle, and the match state the plans were applied to. The three
//! functions are public so that a replay in the game works its charts and
//! its "Spent" lines out with the same code as a match (section 13.3, Q223).
//!
//! Spending (R18.12, R18.13) is read from the match state, which adds
//! up what each plan spent when it is applied (R8.22): what was bought and
//! refunded in a build phase is in no plan and so "counts nowhere", and "the
//! gold a sell returns is no spending and takes none away".

use sim::rules::army_value;
use sim::{BattleState, MatchState, PackId};

use crate::view::{DamageRow, PackDamage, PlayerRoundStatistics, RoundSpending, RoundStatistics};

/// Section 10.7: the rows of "Damage this round" for the battle that ended
/// in `battle`, fought with the packs of `state`: "One row for each unit kind
/// each player fielded in the battle", also when it dealt no damage, with
/// one segment per pack of that kind in purchase order; "ranked by the
/// damage that kind dealt in the round, highest first (on a tie the lower
/// slot first, then the order of section 12.1)".
///
/// A pack was fielded when the battle holds a unit of it. A unit's damage
/// counts towards its `pack_id`, which for a spawned unit is "the pack of
/// the Chaff that spawned" it (Scavenge) or "of the Sentinel that left" it
/// (Chaff Bay; section 8.8).
pub fn damage_rows(state: &MatchState, battle: &BattleState) -> Vec<DamageRow> {
    let mut rows: Vec<DamageRow> = Vec::new();
    for player in &state.players {
        // The placed packs are in purchase order, so each row's segments
        // are too.
        for placed in &player.packs {
            let pack = PackId(placed.first_unit_id.0);
            let Some(part) = pack_damage(battle, pack) else {
                continue;
            };
            let row = rows
                .iter_mut()
                .find(|row| row.owner == player.slot && row.kind == placed.kind);
            match row {
                Some(row) => row.packs.push(part),
                None => rows.push(DamageRow {
                    owner: player.slot,
                    kind: placed.kind,
                    packs: vec![part],
                }),
            }
        }
    }
    rank(&mut rows);
    rows
}

/// Section 10.6 (UI16) and 10.7: the damage dealt and soaked and the kills
/// of the pack `pack` in `battle` so far, summed over its units, dead or
/// alive, and those a Scavenge or a Chaff Bay spawned for it. `None` for a
/// pack the battle holds no unit of. The one sum of them: the Battle
/// screen's unit card and the damage chart both read it.
pub fn pack_damage(battle: &BattleState, pack: PackId) -> Option<PackDamage> {
    let mut part: Option<PackDamage> = None;
    for unit in battle.units.iter().filter(|unit| unit.pack_id == pack) {
        let part = part.get_or_insert(PackDamage {
            pack,
            damage_dealt: 0,
            damage_soaked: 0,
            kills: 0,
        });
        part.damage_dealt = part.damage_dealt.saturating_add(unit.damage_dealt);
        part.damage_soaked = part.damage_soaked.saturating_add(unit.damage_soaked);
        part.kills = part.kills.saturating_add(unit.kills);
    }
    part
}

/// Section 10.7: the order of the rows: the highest damage first; "on a tie
/// the lower slot first, then the order of section 12.1".
fn rank(rows: &mut [DamageRow]) {
    rows.sort_by(|a, b| {
        b.total()
            .cmp(&a.total())
            .then(a.owner.0.cmp(&b.owner.0))
            .then((a.kind as u8).cmp(&(b.kind as u8)))
    });
}

/// Section 10.8: the entry of `round` in the match statistics as it stands
/// when the round's battle starts: every player's army value (R8.26) and the
/// gold spent on packs, on techs, on pack levels and on cards so far (R18.12),
/// with what skips and cards gave (section 20.10), from the match state the
/// round's plans were applied to. The damage is added when the
/// round counts.
pub fn at_battle_start(state: &MatchState, round: u32) -> RoundStatistics {
    RoundStatistics {
        round,
        players: state
            .players
            .iter()
            .map(|player| PlayerRoundStatistics {
                slot: player.slot,
                army_value: army_value(player),
                unit_gold: player.spent.units,
                tech_gold: player.spent.techs,
                level_gold: player.spent.levels,
                card_gold: player.spent.cards,
                gold_from_cards: player.gold_from_cards,
            })
            .collect(),
        damage: None,
    }
}

/// "Spent this round" (R18.13, section 10.7): what the plan of the latest
/// round of `statistics` cost each player who planned in it, in slot order:
/// that round's entry less the entry of the round before it, or all of it
/// in the first round. `state` is the match state as it stood when that
/// round's battle started: "A player who was out when the battle started
/// made no plan and has no such line."
///
/// A round's plans are applied once, before its first battle, and a round
/// that is replayed keeps its one entry (section 10.8), so a player's
/// numbers are the same on every attempt. Who has a line can differ: a
/// player who leaves between an attempt that was not verified and its
/// replay is out when the second battle starts, and has no line there.
pub fn round_spending(state: &MatchState, statistics: &[RoundStatistics]) -> Vec<RoundSpending> {
    let Some((now, earlier)) = statistics.split_last() else {
        return Vec::new();
    };
    let before = earlier.last();
    now.players
        .iter()
        .filter(|point| {
            state
                .players
                .iter()
                .any(|player| player.slot == point.slot && !player.out)
        })
        .map(|point| {
            let was = before.and_then(|entry| entry.of(point.slot));
            let since = |gold: fn(&PlayerRoundStatistics) -> u32| {
                gold(point).saturating_sub(was.map_or(0, gold))
            };
            RoundSpending {
                slot: point.slot,
                units: since(|point| point.unit_gold),
                techs: since(|point| point.tech_gold),
                levels: since(|point| point.level_gold),
                cards: since(|point| point.card_gold),
                from_cards: since(|point| point.gold_from_cards),
            }
        })
        .collect()
}

#[cfg(test)]
mod spending_tests;

#[cfg(test)]
mod tests {
    use sim::{PackId, Slot, UnitId, UnitKind};

    use super::rank;
    use crate::view::{DamageRow, PackDamage};

    /// A row of one pack that dealt `damage`.
    fn row(slot: u8, kind: UnitKind, damage: i64) -> DamageRow {
        DamageRow {
            owner: Slot(slot),
            kind,
            packs: vec![PackDamage {
                pack: PackId(UnitId::from_parts(Slot(slot), 1).0),
                damage_dealt: damage,
                damage_soaked: 0,
                kills: 0,
            }],
        }
    }

    /// Section 10.7: "ranked by the damage that kind dealt in the round,
    /// highest first (on a tie the lower slot first, then the order of
    /// section 12.1)". Striker is kind 0, Ranger kind 2, Sniper kind 7.
    #[test]
    fn ui10_rows_are_ranked_by_damage_then_slot_then_kind() {
        let mut rows = vec![
            row(1, UnitKind::Sniper, 50),
            row(1, UnitKind::Striker, 50),
            row(0, UnitKind::Sniper, 50),
            row(0, UnitKind::Ranger, 50),
            row(1, UnitKind::Ranger, 900),
            row(0, UnitKind::Striker, 0),
        ];
        rank(&mut rows);
        let order: Vec<(u8, UnitKind, i64)> = rows
            .iter()
            .map(|row| (row.owner.0, row.kind, row.total()))
            .collect();
        assert_eq!(
            order,
            [
                (1, UnitKind::Ranger, 900),
                (0, UnitKind::Ranger, 50),
                (0, UnitKind::Sniper, 50),
                (1, UnitKind::Striker, 50),
                (1, UnitKind::Sniper, 50),
                (0, UnitKind::Striker, 0),
            ]
        );
    }
}
