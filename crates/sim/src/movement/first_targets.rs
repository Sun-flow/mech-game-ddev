//! First targets (SPECS.md rule R17.16, in section 8.3): the target every
//! unit takes in the first tick of the battle a match state would give,
//! worked out without fighting it. The Build screen faces each planned unit
//! towards its first target and draws focus lines from them (sections 10.5
//! and 12.9).

use super::choose_targets;
use crate::num::{PackId, UnitId};
use crate::rules::MatchState;
use crate::state::{TickFrame, create_battle, fields_step};

/// One unit's first target.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FirstTarget {
    /// The unit.
    pub unit: UnitId,
    /// Its pack.
    pub pack: PackId,
    /// The unit it targets after step 2 of the first tick; `UnitId(0)` when
    /// it has none.
    pub target: UnitId,
}

/// R17.16: for every unit of the battle that R8.14 creates from
/// `match_state`, in ascending unit ID, the target it holds after step 2 of
/// the first tick (R8.3). The battle is not advanced: steps 1 and 2 of the
/// tick run on a battle of its own, and nothing after them. Neither step
/// draws a random number, so the round seed does not matter, and none is
/// taken.
pub fn first_targets(match_state: &MatchState) -> Vec<FirstTarget> {
    let mut state = create_battle(match_state, 0);
    let mut frame = TickFrame::default();
    // As in `step_with`: step 1, the grid of the positions at the start of
    // the tick, step 2.
    fields_step(&mut state);
    frame.grid.rebuild(&state);
    choose_targets(&mut state, &mut frame);
    state
        .units
        .iter()
        .map(|unit| FirstTarget {
            unit: unit.id,
            pack: unit.pack_id,
            target: unit.target,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{LayoutId, UnitKind, WallLayoutId};
    use crate::num::{Slot, TeamId};
    use crate::rules::{MatchRules, PlacedPack, PlayerState};
    use crate::state::{TickFrame, create_battle, step};
    use crate::testing::{SLOT_1, point};

    fn placed(kind: UnitKind, x: i32, y: i32, first_unit_id: u32) -> PlacedPack {
        PlacedPack {
            kind,
            centre: point(x, y),
            rotated: false,
            first_unit_id: UnitId(first_unit_id),
            round: 1,
        }
    }

    fn player(slot: u8, packs: Vec<PlacedPack>) -> PlayerState {
        PlayerState {
            slot: Slot(slot),
            team: TeamId(slot),
            lp: 3_000,
            gold: 0,
            out: false,
            packs,
            techs: Vec::new(),
            next_unit_counter: 1,
        }
    }

    fn duel(wall_layout: u8, players: Vec<PlayerState>) -> MatchState {
        MatchState {
            layout: LayoutId::Duel,
            wall_layout: WallLayoutId(wall_layout),
            banned: Vec::new(),
            round: 2,
            players,
            pack_totals: Vec::new(),
            rules: MatchRules::standard(),
        }
    }

    /// Two armies of several kinds, near and far, on both sides.
    fn armies(wall_layout: u8) -> MatchState {
        duel(
            wall_layout,
            vec![
                player(
                    0,
                    vec![
                        placed(UnitKind::Striker, 400, 600, 1),
                        placed(UnitKind::Sentinel, 900, 500, 4),
                        placed(UnitKind::Artillery, 700, 250, 6),
                        placed(UnitKind::Chaff, 200, 700, 8),
                    ],
                ),
                player(
                    1,
                    vec![
                        placed(UnitKind::Ranger, 500, 1900, SLOT_1 | 1),
                        placed(UnitKind::Bruiser, 1000, 1800, SLOT_1 | 4),
                        placed(UnitKind::Scout, 300, 1700, SLOT_1 | 6),
                    ],
                ),
            ],
        )
    }

    /// The targets the battle's units hold after its first tick.
    fn after_first_tick(match_state: &MatchState) -> Vec<(UnitId, UnitId)> {
        let mut state = create_battle(match_state, 0x5eed);
        let mut frame = TickFrame::default();
        step(&mut state, &mut frame);
        state
            .units
            .iter()
            .map(|unit| (unit.id, unit.target))
            .collect()
    }

    fn pairs(targets: &[FirstTarget]) -> Vec<(UnitId, UnitId)> {
        targets
            .iter()
            .map(|first| (first.unit, first.target))
            .collect()
    }

    #[test]
    fn ac94_first_targets_are_the_targets_after_the_first_tick() {
        for wall_layout in [0, 1, 2] {
            let state = armies(wall_layout);
            let first = first_targets(&state);
            assert_eq!(
                pairs(&first),
                after_first_tick(&state),
                "walls {wall_layout}"
            );
            assert!(
                first.iter().all(|each| each.target != UnitId(0)),
                "with an enemy on the field every unit has a target"
            );
        }
    }

    #[test]
    fn r17_16_every_unit_is_listed_by_id_with_its_pack() {
        let state = armies(0);
        let first = first_targets(&state);
        let battle = create_battle(&state, 0);
        assert_eq!(first.len(), battle.units.len());
        for (each, unit) in first.iter().zip(&battle.units) {
            assert_eq!((each.unit, each.pack), (unit.id, unit.pack_id));
        }
        assert!(first.windows(2).all(|pair| pair[0].unit < pair[1].unit));
    }

    #[test]
    fn r17_16_targets_are_enemies() {
        let state = armies(1);
        let battle = create_battle(&state, 0);
        for each in first_targets(&state) {
            let unit = battle.unit(each.unit).map(|unit| unit.team);
            let target = battle.unit(each.target).map(|unit| unit.team);
            assert!(target.is_some() && target != unit, "{each:?}");
        }
    }

    #[test]
    fn r17_16_with_no_enemy_on_the_field_no_unit_has_a_target() {
        // Round 1: the local player's draft is alone on the field.
        let state = duel(0, vec![player(0, armies(0).players[0].packs.clone())]);
        let first = first_targets(&state);
        assert!(!first.is_empty());
        assert!(first.iter().all(|each| each.target == UnitId(0)));
    }

    #[test]
    fn r17_16_the_seed_does_not_matter() {
        // Neither step draws from the generator: the battle the function
        // does not fight would give the same targets with any seed.
        let state = armies(2);
        for seed in [0, 1, u64::MAX] {
            let mut battle = create_battle(&state, seed);
            let mut frame = TickFrame::default();
            step(&mut battle, &mut frame);
            let targets: Vec<(UnitId, UnitId)> = battle
                .units
                .iter()
                .map(|unit| (unit.id, unit.target))
                .collect();
            assert_eq!(targets, pairs(&first_targets(&state)), "seed {seed}");
        }
    }

    #[test]
    fn r17_16_a_player_who_is_out_has_no_units() {
        let mut state = armies(0);
        state.players[1].out = true;
        let first = first_targets(&state);
        assert!(first.iter().all(|each| each.unit.0 & SLOT_1 == 0));
        assert!(first.iter().all(|each| each.target == UnitId(0)));
    }
}
