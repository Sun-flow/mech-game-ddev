//! Creating a battle (SPECS.md rules R8.14 and R8.23).

use super::{
    BattleCard, BattlePlayer, BattleState, LevelledStats, Unit, player_effective_stats,
    tech_levels, techs_of_kind,
};
use crate::data::{Card, Tech, UnitKind, layout, pack, rule_constants, wall_layout};
use crate::field::build_fields;
use crate::num::{Fx, PackId, Rng, Slot, UnitId, Vec2, within};
use crate::rules::{MatchState, PlacedPack, PlannedBeacon, PlayerState};

/// R8.14: creates the battle state from the match state (the layout, the
/// wall layout in use, and the slot, team, placed packs from every round so
/// far, techs and held cards of every player who is not out) and the round
/// seed. Every placed pack's units are created at the positions of R8.23 with
/// the IDs of R8.22; the unit list is sorted by ID; the generator is seeded
/// (R6.23); every team's distance field is built; `tick` is 0.
///
/// A player who is out has no units in the battle and is not one of its
/// players (Q77): the battle is the one the match would give without them.
/// So the battle's player list can skip slots; [`BattleState::player`] finds
/// a player by slot.
pub fn create_battle(match_state: &MatchState, round_seed: u64) -> BattleState {
    let mut state = create_battle_without_fields(match_state, round_seed);
    build_fields(&mut state);
    state
}

/// [`create_battle`] before its last step: the battle of R8.14 with no
/// distance field yet. For a caller that moves the units before the battle
/// starts, as a round robin's board does (R16.6): it calls
/// [`build_fields`] itself once they stand where they will, and the fields
/// are then worked out once, not twice.
pub fn create_battle_without_fields(match_state: &MatchState, round_seed: u64) -> BattleState {
    let layout = layout(match_state.layout);
    let walls =
        wall_layout(match_state.wall_layout).map_or_else(Vec::new, |row| row.walls.to_vec());

    // "For each player" is ascending slot (R6.5). A player who is out takes
    // no part in the battle.
    let mut match_players: Vec<&PlayerState> = match_state
        .players
        .iter()
        .filter(|player| !player.out)
        .collect();
    match_players.sort_by_key(|player| player.slot);
    let fielded = levels_of(match_players.iter().flat_map(|player| &player.packs));
    let players: Vec<BattlePlayer> = match_players
        .iter()
        .map(|player| battle_player(player, &fielded))
        .collect();

    let mut units = Vec::new();
    for (player, in_battle) in match_players.iter().zip(&players) {
        for placed in &player.packs {
            create_pack_units(in_battle, placed, &mut units);
        }
    }
    units.sort_by_key(|unit| unit.id);

    BattleState {
        tick: 0,
        rng: Rng::from_seed(round_seed),
        next_projectile_id: 1,
        spawn_count: [0; Slot::COUNT],
        arena_width: layout.arena_width,
        arena_height: layout.arena_height,
        walls,
        players,
        units,
        projectiles: Vec::new(),
        delayed_blasts: Vec::new(),
        grounds: Vec::new(),
        fields: Vec::new(),
        spawns: [0; Slot::COUNT],
        longest_battle_ticks: match_state.rules.longest_battle_ticks,
    }
}

/// The header's item for one player: the effective stats of each kind (R8.1),
/// from the techs the player owns for it and the cards held (R20.19), and its
/// tech levels; and, outside the header, the stats of each kind and level
/// above 1 that the player's packs have (R17.7). A Thrall has a row for every
/// level a Summoner of the player has (R21.13). A player with Necromancy can
/// be given a copy of any unit of the battle at that unit's level (R21.16),
/// so has a row for each of `fielded`, the kinds and levels of every player.
/// The cards held close the header's item.
fn battle_player(player: &PlayerState, fielded: &[(UnitKind, u8)]) -> BattlePlayer {
    let copies = player
        .techs
        .iter()
        .any(|owned| (owned.kind, owned.tech) == (UnitKind::Summoner, Tech::Necromancy));
    let levels = if copies {
        fielded.to_vec()
    } else {
        levels_of(&player.packs)
    };
    BattlePlayer {
        slot: player.slot,
        team: player.team,
        stats: UnitKind::EVERY.map(|kind| player_effective_stats(player, kind, 1)),
        techs: UnitKind::ALL.map(|kind| tech_levels(&techs_of_kind(&player.techs, kind))),
        levelled: levels
            .into_iter()
            .map(|(kind, level)| LevelledStats {
                kind,
                level,
                stats: player_effective_stats(player, kind, level),
            })
            .collect(),
        cards: player
            .cards
            .iter()
            .map(|held| BattleCard {
                card: held.card,
                kind: held.kind,
                tech: held.tech,
            })
            .collect(),
        beacon: player.beacon,
        salvage: 0,
    }
}

/// The kinds and levels above 1 of the units of `packs`, and of the Thralls
/// their Summoners summon (R21.13), each once, in ascending order of kind,
/// then level.
fn levels_of<'a>(packs: impl IntoIterator<Item = &'a PlacedPack>) -> Vec<(UnitKind, u8)> {
    let mut levels: Vec<(UnitKind, u8)> = Vec::new();
    for placed in packs {
        let level = unit_level(placed.level);
        if level > 1 {
            levels.push((placed.kind, level));
            if placed.kind == UnitKind::Summoner {
                levels.push((UnitKind::Thrall, level));
            }
        }
    }
    levels.sort_by_key(|&(kind, level)| (kind as u8, level));
    levels.dedup();
    levels
}

/// R8.14 with R20.25: "a unit that starts the battle within 80 of the
/// centre of its player's beacon follows it": `route_left`, 2 for a
/// follower and 0 for any other unit, and `route_offset`, a follower's
/// position less that centre.
fn route_from(beacon: Option<&PlannedBeacon>, pos: Vec2) -> (u8, Vec2) {
    match beacon {
        Some(beacon) if follows_beacon(beacon, pos) => (2, pos - beacon.centre),
        _ => (0, Vec2::ZERO),
    }
}

/// R20.25: whether a unit that starts the battle at `pos` follows its
/// player's `beacon`: it starts within the radius of the beacon's centre.
pub fn follows_beacon(beacon: &PlannedBeacon, pos: Vec2) -> bool {
    within(beacon.centre, pos, rule_constants().beacon_radius)
}

/// R17.7: the level of the units of a pack at `level`: the pack's level,
/// which the unit's `u8` holds up to 255. Whoever shows a pack's stats
/// before its battle asks here too.
pub fn unit_level(level: u32) -> u8 {
    u8::try_from(level).unwrap_or(u8::MAX).max(1)
}

/// R8.14: appends the units of one placed pack of `owner` to `units`, at full
/// strength: full HP, their barrier HP, `start_pos` and `anchor` at their
/// position, the pack's level (R17.7), the shield of Deployment Shields if
/// `owner` holds the card (R20.21), its place on its player's beacon
/// ([`route_from`]), and zero in every other field.
fn create_pack_units(owner: &BattlePlayer, placed: &PlacedPack, units: &mut Vec<Unit>) {
    let level = unit_level(placed.level);
    let stats = owner.stats_at(placed.kind, level);
    let shield_hp = if owner.holds_card(Card::DeploymentShields) {
        stats.max_hp.scaled(rule_constants().shield_share)
    } else {
        Fx::ZERO
    };
    let positions = pack_unit_positions(placed.kind, placed.centre, placed.rotated);
    // Unit number n of the pack has the ID `first_unit_id + n` (R8.22), which
    // a valid plan keeps inside the owner's counter range.
    for (n, pos) in (0u32..).zip(positions) {
        let (route_left, route_offset) = route_from(owner.beacon.as_ref(), pos);
        units.push(Unit {
            level,
            shield_hp,
            route_left,
            route_offset,
            ..Unit::at_full_strength(
                UnitId(placed.first_unit_id.0.wrapping_add(n)),
                owner.slot,
                owner.team,
                placed.kind,
                PackId(placed.first_unit_id.0),
                pos,
                stats,
            )
        });
    }
}

/// R8.23: where the units of a pack of `kind` stand, for a pack centred on
/// `centre`, in unit order: item n is unit number n of the pack (row r,
/// column c, n = r x columns + c), which gets the ID `first_unit_id + n`.
pub fn pack_unit_positions(kind: UnitKind, centre: Vec2, rotated: bool) -> Vec<Vec2> {
    let row = pack(kind);
    let (rows, columns) = row.grid(rotated);
    // (i - (count - 1) / 2) x spacing, as the exact fraction
    // spacing x (2 i - (count - 1)) / 2. Every spacing is a multiple of 2.5,
    // so the halves are exact in `Fx`.
    let offset = |i: u32, count: u32| {
        let twice = 2 * i64::from(i) - (i64::from(count) - 1);
        // R6.10 takes a fraction that is zero or positive.
        let distance = row.spacing.ratio(twice.abs(), 2);
        if twice < 0 { -distance } else { distance }
    };
    let mut positions = Vec::with_capacity(row.size as usize);
    for r in 0..rows {
        for c in 0..columns {
            positions.push(Vec2 {
                x: centre.x + offset(c, columns),
                y: centre.y + offset(r, rows),
            });
        }
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Card, LayoutId, Tech, Wall, WallLayoutId, pack, unit_stats};
    use crate::field::field_size;
    use crate::num::{Fx, PackId, Rng, Slot, TeamId, UnitId};
    use crate::rules::{HeldCard, OwnedTech, PlacedPack, PlayerState};
    use crate::state::{effective_stats, tech_levels};
    use crate::testing::{SLOT_1, point};

    fn placed(kind: UnitKind, centre: Vec2, rotated: bool, first_unit_id: u32) -> PlacedPack {
        PlacedPack {
            kind,
            centre,
            rotated,
            first_unit_id: UnitId(first_unit_id),
            round: 1,
            level: 1,
            xp: 0,
            paid: crate::data::pack(kind).cost,
        }
    }

    fn match_player(slot: u8, packs: Vec<PlacedPack>, techs: Vec<OwnedTech>) -> PlayerState {
        PlayerState {
            slot: Slot(slot),
            team: TeamId(slot),
            lp: 3_000,
            gold: 0,
            out: false,
            packs,
            techs,
            next_unit_counter: 1,
            cards: Vec::new(),
            bulk_count: 0,
            beacon: None,
            spent: crate::rules::GoldSpent::default(),
            gold_from_cards: 0,
        }
    }

    fn duel_match(wall_layout: u8, players: Vec<PlayerState>) -> MatchState {
        MatchState {
            layout: LayoutId::Duel,
            wall_layout: WallLayoutId(wall_layout),
            banned: Vec::new(),
            round: 1,
            players,
            pack_totals: Vec::new(),
            rules: crate::rules::MatchRules::standard(),
            offer: None,
        }
    }

    /// Player 0: Strikers with Hardened Frame and Armour Pierce, and a
    /// Sentinels pack bought first but with the higher ID order kept.
    /// Player 1: Shields, and Chaff with Scavenge.
    fn two_armies() -> MatchState {
        duel_match(
            1,
            vec![
                match_player(
                    0,
                    vec![
                        placed(UnitKind::Sentinel, point(300, 200), false, 1),
                        placed(UnitKind::Striker, point(400, 480), true, 3),
                    ],
                    vec![
                        OwnedTech {
                            kind: UnitKind::Striker,
                            tech: Tech::HardenedFrame,
                        },
                        OwnedTech {
                            kind: UnitKind::Sentinel,
                            tech: Tech::Barrier,
                        },
                        OwnedTech {
                            kind: UnitKind::Striker,
                            tech: Tech::ArmourPierce,
                        },
                    ],
                ),
                match_player(
                    1,
                    vec![
                        placed(UnitKind::Shield, point(1_360, 300), false, SLOT_1 | 1),
                        placed(UnitKind::Chaff, point(1_260, 600), false, SLOT_1 | 3),
                    ],
                    vec![OwnedTech {
                        kind: UnitKind::Chaff,
                        tech: Tech::Scavenge,
                    }],
                ),
            ],
        )
    }

    #[test]
    fn worked_example_13_pack_positions() {
        assert_eq!(
            pack_unit_positions(UnitKind::Striker, point(400, 480), false),
            [point(375, 480), point(400, 480), point(425, 480)]
        );
        assert_eq!(
            pack_unit_positions(UnitKind::Striker, point(400, 480), true),
            [point(400, 455), point(400, 480), point(400, 505)]
        );
    }

    #[test]
    fn r8_23_units_are_numbered_row_by_row() {
        // Scouts: 2 rows, 3 columns, spacing 20.
        assert_eq!(
            pack_unit_positions(UnitKind::Scout, point(300, 200), false),
            [
                point(280, 190),
                point(300, 190),
                point(320, 190),
                point(280, 210),
                point(300, 210),
                point(320, 210),
            ]
        );
        // Rotated: 3 rows, 2 columns.
        assert_eq!(
            pack_unit_positions(UnitKind::Scout, point(300, 200), true),
            [
                point(290, 180),
                point(310, 180),
                point(290, 200),
                point(310, 200),
                point(290, 220),
                point(310, 220),
            ]
        );
    }

    #[test]
    fn r8_23_half_spacings_are_exact() {
        // Chaff: 3 rows, 6 columns, spacing 12.5. The first unit stands 2.5
        // spacings left of the centre and one spacing above it.
        let positions = pack_unit_positions(UnitKind::Chaff, point(500, 400), false);
        assert_eq!(positions.len(), 18);
        let quarter = |n: i32| Fx::from_raw(n * 65_536 / 4);
        assert_eq!(
            positions[0],
            Vec2 {
                x: quarter(4 * 500 - 125),
                y: quarter(4 * 400 - 50),
            }
        );
        assert_eq!(
            positions[17],
            Vec2 {
                x: quarter(4 * 500 + 125),
                y: quarter(4 * 400 + 50),
            }
        );
        // A single Sniper stands on the centre.
        assert_eq!(
            pack_unit_positions(UnitKind::Sniper, point(77, 33), true),
            [point(77, 33)]
        );
    }

    #[test]
    fn r8_23_every_pack_has_its_size_and_fits_its_box() {
        for kind in UnitKind::ALL {
            let row = pack(kind);
            let radius = unit_stats(kind).radius;
            let half = |length: Fx| length.ratio(1, 2);
            for rotated in [false, true] {
                let (width, height) = if rotated {
                    (row.height, row.width)
                } else {
                    (row.width, row.height)
                };
                let positions = pack_unit_positions(kind, point(800, 500), rotated);
                assert_eq!(positions.len(), row.size as usize, "{kind:?}");
                let xs = positions.iter().map(|p| p.x);
                let ys = positions.iter().map(|p| p.y);
                // The outermost units touch the box of section 12.2 exactly.
                assert_eq!(
                    xs.clone().min().unwrap() - radius,
                    Fx::from_int(800) - half(width)
                );
                assert_eq!(xs.max().unwrap() + radius, Fx::from_int(800) + half(width));
                assert_eq!(
                    ys.clone().min().unwrap() - radius,
                    Fx::from_int(500) - half(height)
                );
                assert_eq!(ys.max().unwrap() + radius, Fx::from_int(500) + half(height));
            }
        }
    }

    #[test]
    fn r8_14_the_header_comes_from_the_match_and_the_seed() {
        let state = create_battle(&two_armies(), 1);
        assert_eq!(state.tick, 0);
        assert_eq!(state.rng, Rng::from_seed(1));
        assert_eq!(
            state.rng.s,
            [
                0x910A_2DEC_8902_5CC1,
                0xBEEB_8DA1_658E_EC67,
                0xF893_A2EE_FB32_555E,
                0x71C1_8690_EE42_C90B,
            ]
        );
        assert_eq!(state.next_projectile_id, 1);
        assert_eq!(state.spawn_count, [0; 8]);
        assert_eq!(state.arena_width, Fx::from_int(2_000));
        assert_eq!(state.arena_height, Fx::from_int(3_500));
        // Wall layout 1, "Centre block".
        assert_eq!(
            state.walls,
            [Wall {
                centre: point(1_000, 1_750),
                half_width: Fx::from_int(85),
                half_height: Fx::from_int(165),
            }]
        );
        assert!(state.projectiles.is_empty());
        assert_ne!(create_battle(&two_armies(), 2).rng, state.rng);
    }

    #[test]
    fn r20_19_each_player_carries_the_cards_held_in_the_order_taken() {
        let held = |card, kind, tech, round| HeldCard {
            card,
            kind,
            tech,
            round,
            used: false,
        };
        let mut armies = two_armies();
        // A card with no effect in battle is carried too, and a repeatable
        // one once for each time it was taken.
        armies.players[1].cards = vec![
            held(Card::ExtraDeployment, None, None, 3),
            held(Card::Improved, Some(UnitKind::Ranger), None, 4),
            held(
                Card::CrossTraining,
                Some(UnitKind::Chaff),
                Some(Tech::Overdrive),
                5,
            ),
            held(Card::ExtraDeployment, None, None, 6),
        ];

        let state = create_battle(&armies, 1);

        let carried = |card, kind, tech| BattleCard { card, kind, tech };
        assert!(state.players[0].cards.is_empty());
        assert_eq!(
            state.players[1].cards,
            [
                carried(Card::ExtraDeployment, None, None),
                carried(Card::Improved, Some(UnitKind::Ranger), None),
                carried(
                    Card::CrossTraining,
                    Some(UnitKind::Chaff),
                    Some(Tech::Overdrive)
                ),
                carried(Card::ExtraDeployment, None, None),
            ]
        );
        assert!(state.holds_card(Slot(1), Card::Improved));
        assert!(!state.holds_card(Slot(0), Card::Improved));
        assert!(!state.holds_card(Slot(1), Card::Reinforced));
        assert!(!state.holds_card(Slot(4), Card::Improved));
    }

    #[test]
    fn r8_14_without_a_wall_layout_there_are_no_walls() {
        let state = create_battle(&duel_match(0, vec![]), 9);
        assert!(state.walls.is_empty());
        let two_pillars = create_battle(&duel_match(2, vec![]), 9);
        assert_eq!(two_pillars.walls.len(), 2);
        assert_eq!(two_pillars.walls[0].centre, point(1_000, 1_050));
        assert_eq!(two_pillars.walls[1].centre, point(1_000, 2_450));
    }

    #[test]
    fn r8_14_each_player_carries_the_stats_and_techs_of_every_kind() {
        let state = create_battle(&two_armies(), 1);
        assert_eq!(state.players.len(), 2);
        let (p0, p1) = (&state.players[0], &state.players[1]);
        assert_eq!((p0.slot, p0.team), (Slot(0), TeamId(0)));
        assert_eq!((p1.slot, p1.team), (Slot(1), TeamId(1)));

        let striker_techs = [Tech::HardenedFrame, Tech::ArmourPierce];
        for kind in UnitKind::ALL {
            let i = kind as usize;
            let techs_0: &[Tech] = match kind {
                UnitKind::Striker => &striker_techs,
                UnitKind::Sentinel => &[Tech::Barrier],
                _ => &[],
            };
            let techs_1: &[Tech] = match kind {
                UnitKind::Chaff => &[Tech::Scavenge],
                _ => &[],
            };
            assert_eq!(p0.stats[i], effective_stats(kind, techs_0));
            assert_eq!(p0.techs[i], tech_levels(techs_0));
            assert_eq!(p1.stats[i], effective_stats(kind, techs_1));
            assert_eq!(p1.techs[i], tech_levels(techs_1));
        }
        assert_eq!(
            p0.stats[UnitKind::Striker as usize].max_hp,
            Fx::from_int(720)
        );
        let mut striker_levels = [0; Tech::COUNT];
        striker_levels[3] = 1;
        striker_levels[19] = 1;
        assert_eq!(p0.techs[UnitKind::Striker as usize].0, striker_levels);
    }

    #[test]
    fn r8_14_a_tech_owned_at_a_level_is_in_the_stats_and_the_tech_levels() {
        // Hardened Frame at level 3 with Range between its purchases, and a
        // Ranger tech bought among them.
        let mut state = two_armies();
        state.players[0].techs = [
            (UnitKind::Striker, Tech::HardenedFrame),
            (UnitKind::Striker, Tech::RangeBoost),
            (UnitKind::Ranger, Tech::HardenedFrame),
            (UnitKind::Striker, Tech::HardenedFrame),
            (UnitKind::Striker, Tech::HardenedFrame),
        ]
        .map(|(kind, tech)| OwnedTech { kind, tech })
        .to_vec();
        let battle = create_battle(&state, 1);
        let player = &battle.players[0];
        let striker = UnitKind::Striker as usize;
        let ranger = UnitKind::Ranger as usize;

        let mut levels = [0; Tech::COUNT];
        levels[0] = 1;
        levels[3] = 3;
        assert_eq!(player.techs[striker].0, levels);
        assert_eq!(player.techs[striker].level(Tech::HardenedFrame), 3);
        assert_eq!(player.techs[ranger].level(Tech::HardenedFrame), 1);
        // 600 x 6/5 x 11/10 x 11/10, each truncated (R6.10).
        assert_eq!(player.stats[striker].max_hp.raw(), 57_094_963);
        assert_eq!(player.stats[striker].attack_range, Fx::from_int(200));
        // Every Striker starts at that HP.
        for unit in battle.units.iter().filter(|unit| unit.owner == Slot(0)) {
            if unit.kind == UnitKind::Striker {
                assert_eq!(unit.hp.raw(), 57_094_963);
            }
        }
        assert!(
            battle
                .units
                .iter()
                .any(|unit| unit.owner == Slot(0) && unit.kind == UnitKind::Striker)
        );
    }

    #[test]
    fn r8_14_every_packs_units_are_created_in_id_order() {
        let state = create_battle(&two_armies(), 1);
        let ids: Vec<u32> = state.units.iter().map(|unit| unit.id.0).collect();
        let mut expected: Vec<u32> = (1..=5).collect();
        expected.extend((1..=20).map(|counter| SLOT_1 | counter));
        assert_eq!(ids, expected);

        // Sentinels: 1 row, 2 columns, spacing 50, with Barrier.
        let sentinel = &state.units[1];
        assert_eq!(sentinel.id, UnitId(2));
        assert_eq!(sentinel.owner, Slot(0));
        assert_eq!(sentinel.team, TeamId(0));
        assert_eq!(sentinel.kind, UnitKind::Sentinel);
        assert_eq!(sentinel.pack_id, PackId(1));
        assert!(sentinel.alive);
        assert_eq!(sentinel.pos, point(325, 200));
        assert_eq!(sentinel.start_pos, point(325, 200));
        assert_eq!(sentinel.anchor, point(325, 200));
        assert_eq!(sentinel.hp, Fx::from_int(2_200));
        assert_eq!(sentinel.barrier_hp, Fx::from_int(1_500));

        // Strikers, rotated, with Hardened Frame: the third unit.
        let striker = &state.units[4];
        assert_eq!(striker.id, UnitId(5));
        assert_eq!(striker.kind, UnitKind::Striker);
        assert_eq!(striker.pack_id, PackId(3));
        assert_eq!(striker.pos, point(400, 505));
        assert_eq!(striker.hp, Fx::from_int(720));
        assert_eq!(striker.barrier_hp, Fx::ZERO);

        // Shields have a barrier from the start.
        let shield = &state.units[5];
        assert_eq!(shield.id, UnitId(SLOT_1 | 1));
        assert_eq!((shield.owner, shield.team), (Slot(1), TeamId(1)));
        assert_eq!(shield.pack_id, PackId(SLOT_1 | 1));
        assert_eq!(shield.barrier_hp, Fx::from_int(3_500));
        assert_eq!(shield.hp, Fx::from_int(1_300));

        // The last Chaff of 18.
        let chaff = state.units.last().unwrap();
        assert_eq!(chaff.id, UnitId(SLOT_1 | 20));
        assert_eq!(chaff.kind, UnitKind::Chaff);
        assert_eq!(chaff.pack_id, PackId(SLOT_1 | 3));

        // Every other field is zero.
        for unit in &state.units {
            assert!(unit.alive);
            assert_eq!(unit.start_pos, unit.pos);
            assert_eq!(unit.anchor, unit.pos);
            assert_eq!(unit.target, UnitId::NONE);
            assert_eq!(unit.cooldown, Fx::ZERO);
            assert_eq!((unit.slow_ticks, unit.still_ticks), (0, 0));
            assert_eq!((unit.expendable_stacks, unit.expendable_ticks), (0, 0));
            assert!(!unit.charge_used);
            assert_eq!(
                (unit.damage_dealt, unit.damage_soaked, unit.kills),
                (0, 0, 0)
            );
        }
    }

    #[test]
    fn r8_14_the_unit_list_is_sorted_whatever_order_the_match_lists_things_in() {
        let mut jumbled = two_armies();
        jumbled.players.reverse();
        for player in &mut jumbled.players {
            player.packs.reverse();
        }
        assert_eq!(create_battle(&jumbled, 1), create_battle(&two_armies(), 1));
    }

    #[test]
    fn r8_14_every_teams_field_is_built() {
        let state = create_battle(&two_armies(), 1);
        let size = field_size(state.arena_width, state.arena_height);
        assert_eq!((size.cols, size.rows), (200, 350));
        assert_eq!(state.fields.len(), 2);
        assert_eq!(state.fields[0].team, TeamId(0));
        assert_eq!(state.fields[1].team, TeamId(1));
        for field in &state.fields {
            assert_eq!(field.cells.read().len(), 200 * 350);
        }
        // Team 0's sources are team 1's units: the Shield at (1,341.25, 300)
        // stands in column 134, row 30.
        let cell = state.fields[0].cells.read()[30 * 200 + 134];
        assert_eq!((cell.dist, cell.label), (0, UnitId(SLOT_1 | 1)));
        // Team 1's sources are team 0's units: the Sentinel at (275, 200)
        // stands in column 27, row 20.
        let cell = state.fields[1].cells.read()[20 * 200 + 27];
        assert_eq!((cell.dist, cell.label), (0, UnitId(1)));
        // The fields are exactly what a rebuild from the same positions gives.
        let mut rebuilt = state.clone();
        crate::field::build_fields(&mut rebuilt);
        assert_eq!(rebuilt, state);
    }

    #[test]
    fn r8_14_a_match_with_no_packs_gives_a_battle_with_no_units() {
        let state = create_battle(
            &duel_match(
                0,
                vec![
                    match_player(0, vec![], vec![]),
                    match_player(1, vec![], vec![]),
                ],
            ),
            7,
        );
        assert!(state.units.is_empty());
        assert_eq!(state.players.len(), 2);
        assert_eq!(state.fields.len(), 2);
    }

    #[test]
    fn r8_14_the_test_layout_seats_eight_players() {
        let players = (0..8)
            .map(|slot| {
                let x = 420 * i32::from(slot % 4) + 210;
                let y = 480 * i32::from(slot / 4) + 240;
                let first = u32::from(slot) << 24 | 1;
                match_player(
                    slot,
                    vec![placed(UnitKind::Sniper, point(x, y), false, first)],
                    vec![],
                )
            })
            .collect();
        let state = create_battle(
            &MatchState {
                layout: LayoutId::Test8,
                wall_layout: WallLayoutId::NONE,
                banned: Vec::new(),
                round: 1,
                players,
                pack_totals: Vec::new(),
                rules: crate::rules::MatchRules::standard(),
                offer: None,
            },
            3,
        );
        assert_eq!(state.players.len(), 8);
        assert_eq!(state.units.len(), 8);
        assert_eq!(state.fields.len(), 8);
        for (slot, unit) in (0u8..).zip(&state.units) {
            assert_eq!(unit.owner, Slot(slot));
            assert_eq!(unit.team, TeamId(slot));
            assert_eq!(state.fields[usize::from(slot)].team, TeamId(slot));
        }
    }

    /// A match on the test layout with one Sniper pack and one tech for each
    /// of the given slots; every player is a team of their own.
    fn sniper_match(slots: &[u8]) -> MatchState {
        let players = slots
            .iter()
            .map(|&slot| {
                let x = 420 * i32::from(slot % 4) + 210;
                let y = 480 * i32::from(slot / 4) + 240;
                let first = u32::from(slot) << 24 | 1;
                match_player(
                    slot,
                    vec![placed(UnitKind::Sniper, point(x, y), false, first)],
                    vec![OwnedTech {
                        kind: UnitKind::Sniper,
                        tech: Tech::HardenedFrame,
                    }],
                )
            })
            .collect();
        MatchState {
            layout: LayoutId::Test8,
            wall_layout: WallLayoutId::NONE,
            banned: Vec::new(),
            round: 3,
            players,
            pack_totals: Vec::new(),
            rules: crate::rules::MatchRules::standard(),
            offer: None,
        }
    }

    /// R8.14 (Q77): the battle is created from the players who are not out.
    /// A player who is out has no units in it and is not one of its players.
    #[test]
    fn r8_14_a_player_who_is_out_has_no_units_in_the_battle() {
        let mut state = sniper_match(&[0, 1, 2]);
        state.players[1].out = true;
        let battle = create_battle(&state, 5);

        let owners: Vec<Slot> = battle.units.iter().map(|unit| unit.owner).collect();
        assert_eq!(owners, [Slot(0), Slot(2)]);
        let ids: Vec<u32> = battle.units.iter().map(|unit| unit.id.0).collect();
        assert_eq!(ids, [1, 2 << 24 | 1]);

        let slots: Vec<Slot> = battle.players.iter().map(|player| player.slot).collect();
        assert_eq!(slots, [Slot(0), Slot(2)]);
        assert!(battle.player(Slot(0)).is_some());
        assert!(battle.player(Slot(1)).is_none());
        assert_eq!(
            battle.player(Slot(2)).map(|player| player.team),
            Some(TeamId(2))
        );
        // Every unit still finds its owner's stats.
        for unit in &battle.units {
            assert_eq!(
                battle.stats_of(unit),
                effective_stats(UnitKind::Sniper, &[Tech::HardenedFrame])
            );
        }

        // Only the teams of the players who are not out get a field.
        let teams: Vec<TeamId> = battle.fields.iter().map(|field| field.team).collect();
        assert_eq!(teams, [TeamId(0), TeamId(2)]);
        assert_eq!(battle.spawn_count, [0; 8]);
    }

    /// The battle is the one the same match gives without that player:
    /// nothing of a player who is out reaches the battle state or its digest.
    #[test]
    fn r8_14_a_player_who_is_out_changes_nothing_in_the_battle() {
        let mut with_out = sniper_match(&[0, 1, 2, 5]);
        with_out.players[1].out = true;
        with_out.players[3].out = true;
        let without = sniper_match(&[0, 2]);
        let battle = create_battle(&with_out, 11);
        assert_eq!(battle, create_battle(&without, 11));
        assert_eq!(battle.units.len(), 2);

        // Whatever order the match lists its players in.
        with_out.players.reverse();
        assert_eq!(create_battle(&with_out, 11), battle);
    }

    /// In a duel this never arises in play, because the match ends when a
    /// player is out; the rule holds there all the same.
    #[test]
    fn r8_14_a_duel_player_marked_out_has_no_units() {
        let mut state = two_armies();
        state.players[1].out = true;
        let battle = create_battle(&state, 1);
        assert_eq!(battle.units.len(), 5);
        assert!(battle.units.iter().all(|unit| unit.owner == Slot(0)));
        assert_eq!(battle.players.len(), 1);
        assert_eq!(battle.players[0].slot, Slot(0));
        assert_eq!(battle.fields.len(), 1);
        assert_eq!(battle.fields[0].team, TeamId(0));

        // The units that are there are the ones the whole match gives.
        let whole = create_battle(&two_armies(), 1);
        assert_eq!(battle.units, whole.units[..5]);
        assert_eq!(battle.players[0], whole.players[0]);
    }

    /// A team whose other player is still in the match keeps its field and
    /// that player's units.
    #[test]
    fn r8_14_a_team_fights_on_with_the_players_who_are_not_out() {
        let mut state = sniper_match(&[0, 1, 2, 3]);
        for (player, team) in state.players.iter_mut().zip([0, 0, 1, 1]) {
            player.team = TeamId(team);
        }
        state.players[0].out = true;
        let battle = create_battle(&state, 2);
        let owners: Vec<(Slot, TeamId)> = battle
            .units
            .iter()
            .map(|unit| (unit.owner, unit.team))
            .collect();
        assert_eq!(
            owners,
            [
                (Slot(1), TeamId(0)),
                (Slot(2), TeamId(1)),
                (Slot(3), TeamId(1))
            ]
        );
        let slots: Vec<Slot> = battle.players.iter().map(|player| player.slot).collect();
        assert_eq!(slots, [Slot(1), Slot(2), Slot(3)]);
        let teams: Vec<TeamId> = battle.fields.iter().map(|field| field.team).collect();
        assert_eq!(teams, [TeamId(0), TeamId(1)]);
    }

    #[test]
    fn r8_14_when_every_player_is_out_the_battle_is_empty() {
        let mut state = sniper_match(&[0, 1, 2]);
        for player in &mut state.players {
            player.out = true;
        }
        let battle = create_battle(&state, 4);
        assert!(battle.units.is_empty());
        assert!(battle.players.is_empty());
        assert!(battle.fields.is_empty());
    }

    /// A battle without the player of a middle slot runs: its ticks find
    /// every unit's owner by slot, not by place in the list.
    #[test]
    fn r8_14_a_battle_without_a_player_who_is_out_runs() {
        use crate::state::{TickFrame, step};

        let mut state = sniper_match(&[0, 1, 2]);
        state.players[1].out = true;
        let mut battle = create_battle(&state, 5);
        let mut same = create_battle(&sniper_match(&[0, 2]), 5);
        let mut frame = TickFrame::default();
        let mut same_frame = TickFrame::default();
        for _ in 0..60 {
            let status = step(&mut battle, &mut frame);
            assert_eq!(status, step(&mut same, &mut same_frame));
        }
        assert_eq!(battle, same);
        assert_eq!(battle.tick, 60);
    }

    #[test]
    fn r17_7_a_units_level_is_its_packs_level_and_its_stats_are_that_levels() {
        let sentinels = PlacedPack {
            level: 2,
            xp: 40,
            ..placed(UnitKind::Sentinel, point(300, 200), false, 1)
        };
        let old_strikers = PlacedPack {
            level: 3,
            ..placed(UnitKind::Striker, point(300, 400), false, 3)
        };
        let new_strikers = placed(UnitKind::Striker, point(300, 600), false, 6);
        let techs = vec![
            OwnedTech {
                kind: UnitKind::Sentinel,
                tech: Tech::ArmourBoost,
            },
            OwnedTech {
                kind: UnitKind::Striker,
                tech: Tech::HardenedFrame,
            },
        ];
        let state = duel_match(
            0,
            vec![
                match_player(0, vec![sentinels, old_strikers, new_strikers], techs),
                match_player(
                    1,
                    vec![placed(
                        UnitKind::Sentinel,
                        point(1_200, 200),
                        false,
                        SLOT_1 | 1,
                    )],
                    Vec::new(),
                ),
            ],
        );
        let battle = create_battle(&state, 1);
        let fx = Fx::from_int;

        // The header keeps the stats at level 1.
        let header = &battle.players[0];
        assert_eq!(
            header.stats[UnitKind::Sentinel as usize],
            effective_stats(UnitKind::Sentinel, &[Tech::ArmourBoost])
        );
        assert_eq!(header.stats[UnitKind::Sentinel as usize].max_hp, fx(2_200));
        // One row per kind and level above 1, by kind, then level.
        let rows: Vec<(UnitKind, u8)> = header
            .levelled
            .iter()
            .map(|row| (row.kind, row.level))
            .collect();
        assert_eq!(rows, vec![(UnitKind::Striker, 3), (UnitKind::Sentinel, 2)]);
        assert!(battle.players[1].levelled.is_empty());

        for id in [1, 2] {
            let sentinel = battle.unit(UnitId(id)).unwrap();
            assert_eq!(sentinel.level, 2);
            assert_eq!(sentinel.hp, fx(4_400));
            let stats = battle.stats_of(sentinel);
            assert_eq!(
                (stats.max_hp, stats.damage, stats.armour),
                (fx(4_400), fx(170), fx(150))
            );
            assert_eq!((sentinel.xp_earned, sentinel.damagers.len()), (0, 0));
        }
        for id in [3, 4, 5] {
            let striker = battle.unit(UnitId(id)).unwrap();
            assert_eq!(striker.level, 3);
            // 600 x 3 x 6/5.
            assert_eq!(striker.hp, fx(2_160));
            assert_eq!(battle.damage_of(striker), fx(630));
        }
        for id in [6, 7, 8] {
            let striker = battle.unit(UnitId(id)).unwrap();
            assert_eq!(striker.level, 1);
            assert_eq!(striker.hp, fx(720));
            assert_eq!(battle.damage_of(striker), fx(210));
        }
        // The other player's Sentinels of the same kind stay at level 1.
        let theirs = battle.unit(UnitId(SLOT_1 | 1)).unwrap();
        assert_eq!((theirs.level, theirs.hp), (1, fx(2_200)));
        assert_eq!(battle.armour_stat_of(theirs), fx(60));
    }
}
