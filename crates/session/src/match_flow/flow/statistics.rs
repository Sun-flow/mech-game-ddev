//! What the charts of the result screens show: "Damage this round" (UI10,
//! SPECS.md section 10.7) and the match statistics (UI11, section 10.8).
//!
//! Both are worked out from data every client holds: the final state of a
//! battle, and the match state the plans were applied to. The two functions
//! are public so that a replay in the game works its charts out with the
//! same code as a match (section 13.3, Q223).

use sim::rules::{army_value, tech_cost};
use sim::{BattleState, MatchState, PackId, PlayerState};

use crate::view::{DamageRow, PackDamage, PlayerRoundStatistics, RoundStatistics};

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
            let mut units = battle.units.iter().filter(|unit| unit.pack_id == pack);
            let Some(first) = units.next() else {
                continue;
            };
            let part = PackDamage {
                pack,
                damage_dealt: units.fold(first.damage_dealt, |sum, unit| {
                    sum.saturating_add(unit.damage_dealt)
                }),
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
/// gold spent on techs so far, from the match state the round's plans were
/// applied to. The damage is added when the round counts.
pub fn at_battle_start(state: &MatchState, round: u32) -> RoundStatistics {
    RoundStatistics {
        round,
        players: state
            .players
            .iter()
            .map(|player| PlayerRoundStatistics {
                slot: player.slot,
                army_value: army_value(player),
                tech_gold: tech_gold(player),
            })
            .collect(),
        damage: None,
    }
}

/// "The gold the player has spent on techs" (section 10.8): the cost of
/// each tech owned as it was when bought, 200 more for every tech the
/// player already had for that kind (R8.22, step 4).
fn tech_gold(player: &PlayerState) -> u32 {
    let mut spent = 0u32;
    for (index, owned) in player.techs.iter().enumerate() {
        let earlier = player.techs[..index]
            .iter()
            .filter(|other| other.kind == owned.kind)
            .count();
        spent = spent.saturating_add(tech_cost(u32::try_from(earlier).unwrap_or(u32::MAX)));
    }
    spent
}

#[cfg(test)]
mod tests {
    use sim::rules::{OwnedTech, PlayerState, tech_cost};
    use sim::{PackId, Slot, TeamId, UnitId, UnitKind};

    use super::{rank, tech_gold};
    use crate::view::{DamageRow, PackDamage};

    /// A row of one pack that dealt `damage`.
    fn row(slot: u8, kind: UnitKind, damage: i64) -> DamageRow {
        DamageRow {
            owner: Slot(slot),
            kind,
            packs: vec![PackDamage {
                pack: PackId(UnitId::from_parts(Slot(slot), 1).0),
                damage_dealt: damage,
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

    /// R8.22, step 4: a tech costs "200 + 200 x (techs the player already
    /// owns for that kind)": the first tech of each kind costs the same, and
    /// only a second one for the same kind costs more.
    #[test]
    fn ui11_tech_gold_counts_each_tech_at_the_cost_it_had() {
        let sniper = sim::data::techs_for(UnitKind::Sniper);
        let striker = sim::data::techs_for(UnitKind::Striker);
        let mut player = PlayerState {
            slot: Slot(0),
            team: TeamId(0),
            lp: 0,
            gold: 0,
            out: false,
            packs: Vec::new(),
            techs: Vec::new(),
            next_unit_counter: 1,
        };
        assert_eq!(tech_gold(&player), 0);
        let mut own = |kind, tech| {
            player.techs.push(OwnedTech { kind, tech });
            tech_gold(&player)
        };
        assert_eq!(own(UnitKind::Sniper, sniper[0]), tech_cost(0));
        assert_eq!(own(UnitKind::Striker, striker[0]), 2 * tech_cost(0));
        assert_eq!(
            own(UnitKind::Sniper, sniper[1]),
            2 * tech_cost(0) + tech_cost(1)
        );
        assert!(tech_cost(1) > tech_cost(0));
    }
}
