//! First targets (SPECS.md rule R17.16, in section 8.3): the target every
//! unit takes in the first tick of the battle a match state would give,
//! worked out without fighting it. The Build screen faces each planned unit
//! towards its first target and draws focus lines from them (sections 10.5
//! and 12.9).

use super::choose_targets;
use crate::field::build_fields;
use crate::num::{PackId, Slot, UnitId, Vec2};
use crate::rules::MatchState;
use crate::state::{
    BattleState, TickFrame, create_battle, create_battle_without_fields, fields_step,
};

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
    targets_after_step_2(create_battle(match_state, 0))
}

/// R17.16 in a round robin: the first targets on the board that R16.6
/// creates from `match_state`, which holds the pair's two players (or the
/// player and the copy, as a player who is not out): the battle of R8.14
/// with every unit of `seat_1`, the player in board seat 1, turned a half
/// turn about the arena's centre, and the fields built from where the units
/// then stand.
pub fn first_targets_on_board(match_state: &MatchState, seat_1: Slot) -> Vec<FirstTarget> {
    let mut state = create_battle_without_fields(match_state, 0);
    let (width, height) = (state.arena_width, state.arena_height);
    for unit in &mut state.units {
        if unit.owner == seat_1 {
            unit.pos = Vec2 {
                x: width - unit.pos.x,
                y: height - unit.pos.y,
            };
            unit.start_pos = unit.pos;
            unit.anchor = unit.pos;
        }
    }
    build_fields(&mut state);
    targets_after_step_2(state)
}

/// The targets the units of `state`, a battle at tick 0, hold after steps 1
/// and 2 of its first tick.
fn targets_after_step_2(mut state: BattleState) -> Vec<FirstTarget> {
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
    use crate::num::{Slot, TeamId, Vec2};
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
            level: 1,
            xp: 0,
            paid: crate::data::pack(kind).cost,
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
            cards: Vec::new(),
            bulk_count: 0,
            beacon: None,
            spent: crate::rules::GoldSpent::default(),
            gold_from_cards: 0,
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
            offer: None,
        }
    }

    /// Two armies of several kinds, near and far, on both sides, none in the
    /// blocked cells of wall layouts 1 and 2.
    fn armies(wall_layout: u8) -> MatchState {
        duel(
            wall_layout,
            vec![
                player(
                    0,
                    vec![
                        placed(UnitKind::Striker, 555, 835, 1),
                        placed(UnitKind::Sentinel, 1250, 695, 4),
                        placed(UnitKind::Artillery, 970, 345, 6),
                        placed(UnitKind::Chaff, 280, 970, 8),
                    ],
                ),
                player(
                    1,
                    vec![
                        placed(UnitKind::Ranger, 695, 2640, SLOT_1 | 1),
                        placed(UnitKind::Bruiser, 1390, 2500, SLOT_1 | 4),
                        placed(UnitKind::Scout, 415, 2360, SLOT_1 | 6),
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
    fn ac94_first_targets_in_a_free_for_all() {
        let mut state = armies(0);
        state.layout = LayoutId::Ffa4;
        for (slot, x, y) in [(2u8, 2_400, 2_300), (3, 2_500, 500)] {
            let id = (u32::from(slot) << 24) | 1;
            state
                .players
                .push(player(slot, vec![placed(UnitKind::Dragoon, x, y, id)]));
        }
        let first = first_targets(&state);
        assert_eq!(pairs(&first), after_first_tick(&state));
        assert!(first.iter().any(|each| each.unit.0 >> 24 == 3));
    }

    #[test]
    fn r17_16_on_a_board_seat_1_is_turned_unit_by_unit() {
        // The board as R16.6 creates it: both players plan in seat 0's
        // place, and seat 1's units are turned.
        let mut state = armies(1);
        state.players[1].packs = vec![
            placed(UnitKind::Ranger, 300, 800, SLOT_1 | 1),
            placed(UnitKind::Bruiser, 600, 1_500, SLOT_1 | 4),
        ];
        let mut board = create_battle(&state, 7);
        let (width, height) = (board.arena_width, board.arena_height);
        for unit in &mut board.units {
            if unit.owner == Slot(1) {
                unit.pos = Vec2 {
                    x: width - unit.pos.x,
                    y: height - unit.pos.y,
                };
                unit.start_pos = unit.pos;
                unit.anchor = unit.pos;
            }
        }
        crate::field::build_fields(&mut board);
        let mut frame = TickFrame::default();
        step(&mut board, &mut frame);
        let fought: Vec<(UnitId, UnitId)> = board
            .units
            .iter()
            .map(|unit| (unit.id, unit.target))
            .collect();
        let first = first_targets_on_board(&state, Slot(1));
        assert_eq!(pairs(&first), fought);
        assert!(first.iter().all(|each| each.target != UnitId(0)));
        assert_ne!(
            pairs(&first),
            pairs(&first_targets(&state)),
            "the turn matters"
        );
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
