//! A side of a balance battle: its packs and techs, and where its packs
//! stand. The battle is created exactly as a match creates one (R8.14),
//! from a match state that holds both sides.

use sim::data::{layout, pack, techs_for};
use sim::rules::{MatchState, OwnedTech, PlacedPack, PlannedPack, check_placement, new_match};
use sim::state::create_battle;
use sim::{BattleState, Fx, LayoutId, Rng, Slot, Tech, UnitId, UnitKind, Vec2, WallLayoutId};

/// One side's army: packs of each kind, and the techs it owns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Side {
    /// Pack counts, in the order given.
    pub packs: Vec<(UnitKind, u32)>,
    /// Kinds placed in another line than [`line_of`] gives them.
    pub lines: Vec<(UnitKind, usize)>,
    /// Owned techs, in the order given; a tech the kind cannot have is
    /// dropped when the battle is built.
    pub techs: Vec<(UnitKind, Tech)>,
}

impl Side {
    /// `count` packs of `kind`, no techs.
    pub fn mono(kind: UnitKind, count: u32) -> Side {
        Side {
            packs: vec![(kind, count)],
            ..Side::default()
        }
    }

    /// The gold the side costs: its packs, and its techs at the price of
    /// section 12.4 (200 + 200 for each tech already owned for that kind).
    pub fn cost(&self) -> u32 {
        let packs: u32 = self
            .packs
            .iter()
            .map(|&(kind, count)| pack(kind).cost * count)
            .sum();
        let mut techs = 0;
        for (index, &(kind, _)) in self.techs.iter().enumerate() {
            let earlier = self.techs[..index]
                .iter()
                .filter(|&&(other, _)| other == kind)
                .count();
            techs += 200 + 200 * u32::try_from(earlier).unwrap_or(0);
        }
        packs + techs
    }

    /// A short label: `3xStriker+range_boost`.
    pub fn label(&self) -> String {
        let mut parts: Vec<String> = self
            .packs
            .iter()
            .filter(|(_, count)| *count > 0)
            .map(|&(kind, count)| format!("{count}x{}", kind_name(kind)))
            .collect();
        parts.extend(
            self.techs
                .iter()
                .map(|&(kind, tech)| format!("{}:{}", kind_name(kind), tech_name(tech))),
        );
        parts.join("+")
    }
}

impl Side {
    /// The line the side places `kind` in.
    pub fn line(&self, kind: UnitKind) -> usize {
        self.lines
            .iter()
            .find(|&&(k, _)| k == kind)
            .map_or_else(|| line_of(kind), |&(_, line)| line.min(2))
    }
}

/// The name of `kind`, as section 12.1 writes it.
pub fn kind_name(kind: UnitKind) -> &'static str {
    UnitKind::NAMES[kind as usize]
}

/// The identifier of `tech`, as section 12.3 writes it.
pub fn tech_name(tech: Tech) -> &'static str {
    Tech::IDENTIFIERS[tech as usize - 1]
}

/// The kind named `name` (case ignored).
pub fn kind_named(name: &str) -> Option<UnitKind> {
    UnitKind::ALL
        .into_iter()
        .find(|&kind| kind_name(kind).eq_ignore_ascii_case(name))
}

/// The tech whose identifier is `name`.
pub fn tech_named(name: &str) -> Option<Tech> {
    Tech::ALL.into_iter().find(|&tech| tech_name(tech) == name)
}

/// Which line of the formation a kind stands in: 0 is the front.
///
/// Melee kinds, the armoured Dragoon and the fast Scout stand in front;
/// the middle-range shooters and the Shield, whose barrier covers them,
/// behind them; the long-range kinds at the back.
pub fn line_of(kind: UnitKind) -> usize {
    match kind {
        UnitKind::Sentinel
        | UnitKind::Bruiser
        | UnitKind::Berserker
        | UnitKind::Chaff
        | UnitKind::Dragoon
        | UnitKind::Scout => 0,
        // The Seeder stands in the middle line with the Striker (section
        // 17.11).
        UnitKind::Striker
        | UnitKind::Skirmisher
        | UnitKind::Interceptor
        | UnitKind::Shield
        | UnitKind::Seeder => 1,
        // The Echo stands in the back line with the Ranger (section 17.11).
        UnitKind::Ranger | UnitKind::Artillery | UnitKind::Sniper | UnitKind::Echo => 2,
    }
}

/// The battle's layout: the two sides of a duel.
const LAYOUT: LayoutId = LayoutId::Duel;

/// The round the packs carry.
const ROUND: u32 = 1;

/// The x of the middle line of the duel arena, between the two zones.
const MIDDLE_X: i32 = 720;

/// The least distance from the middle line to the front edge of each line,
/// front line first: the front lines start 160 apart, and a long-range
/// army stands back even when it has no front line.
const LINE_DEPTHS: [i32; 3] = [80, 160, 260];

/// The gap between two lines, and between two packs of a line.
const GAP: i32 = 10;

/// The y of the middle of the arena, where each line is centred.
const MIDDLE_Y: i32 = 1_260;

/// How far, at most, a line's centre is moved along y by the seed.
const JITTER_Y: u64 = 40;

/// The longest a line may be along y before the next packs start a new
/// line behind it.
const LONGEST_LINE: i32 = 1_560;

/// The match state with both sides placed in formation, and the battle
/// created from it with `seed` as round seed.
///
/// `a` is in slot `a_slot` (0 or 1) and `b` in the other. Each pack is
/// rotated, so that its long side runs along the front. Each line is filled
/// from the middle outwards, alternating sides, its centre moved by up to
/// 40 by the seed. A pack that cannot be placed (a wall) is moved back in
/// steps of 10; one that still finds no place is left out. Each line's
/// front edge is at least its depth of [`LINE_DEPTHS`] from the middle line,
/// and behind the line before it.
pub fn build_battle(a: &Side, b: &Side, a_slot: u8, walls: u8, seed: u64) -> BattleState {
    let wall_layout = if layout(LAYOUT).allows_walls(WallLayoutId(walls)) {
        WallLayoutId(walls)
    } else {
        WallLayoutId::NONE
    };
    let mut state = new_match(LAYOUT, wall_layout);
    state.round = ROUND;
    let mut rng = Rng::from_seed(seed);
    let sides = if a_slot == 0 { [a, b] } else { [b, a] };
    for (index, side) in sides.into_iter().enumerate() {
        let slot = Slot(u8::try_from(index).unwrap_or(0));
        let planned = place_side(&state, slot, side, &mut rng);
        let techs = owned_techs(side);
        if let Some(player) = state.player_mut(slot) {
            let mut counter = player.next_unit_counter;
            player.packs = planned
                .iter()
                .filter_map(|planned| {
                    let kind = UnitKind::from_number(planned.kind)?;
                    counter += pack(kind).size;
                    Some(PlacedPack {
                        kind,
                        centre: planned.centre,
                        rotated: planned.rotated,
                        first_unit_id: planned.first_unit_id,
                        round: ROUND,
                        level: 1,
                        xp: 0,
                    })
                })
                .collect();
            player.next_unit_counter = counter;
            player.techs = techs;
        }
    }
    create_battle(&state, seed)
}

/// The side's techs that its kinds can have, in the order given.
fn owned_techs(side: &Side) -> Vec<OwnedTech> {
    side.techs
        .iter()
        .filter(|&&(kind, tech)| techs_for(kind).contains(&tech))
        .map(|&(kind, tech)| OwnedTech { kind, tech })
        .collect()
}

/// The packs of one side, placed line by line.
fn place_side(state: &MatchState, slot: Slot, side: &Side, rng: &mut Rng) -> Vec<PlannedPack> {
    let mut planned: Vec<PlannedPack> = Vec::new();
    let mut counter = state.player(slot).map_or(1, |p| p.next_unit_counter);
    // Depth of the front edge of the next row, from the middle line.
    let mut depth = 0;
    for (line, &least) in LINE_DEPTHS.iter().enumerate() {
        let kinds: Vec<UnitKind> = side
            .packs
            .iter()
            .filter(|&&(kind, _)| side.line(kind) == line)
            .flat_map(|&(kind, count)| std::iter::repeat_n(kind, count as usize))
            .collect();
        if kinds.is_empty() {
            continue;
        }
        depth = depth.max(least);
        let jitter = i32::try_from(rng.next_u64() % (2 * JITTER_Y + 1)).unwrap_or(0)
            - i32::try_from(JITTER_Y).unwrap_or(0);
        for row in split_rows(&kinds) {
            let row_depth = row.iter().map(|&kind| along_x(kind)).max().unwrap_or(0);
            for (kind, y) in row_positions(&row, MIDDLE_Y + jitter) {
                // The pack's centre, `depth` + half its depth from the middle.
                let behind = depth + along_x(kind) / 2;
                let Some((centre, id)) =
                    find_place(state, slot, &planned, kind, behind, y, counter)
                else {
                    continue;
                };
                planned.push(PlannedPack {
                    kind: kind as u8,
                    centre,
                    rotated: true,
                    first_unit_id: id,
                });
                counter += pack(kind).size;
            }
            depth += row_depth + GAP;
        }
    }
    planned
}

/// The kinds of one line split into rows no longer than [`LONGEST_LINE`].
fn split_rows(kinds: &[UnitKind]) -> Vec<Vec<UnitKind>> {
    let mut rows: Vec<Vec<UnitKind>> = vec![Vec::new()];
    let mut length = 0;
    for &kind in kinds {
        let extent = along_y(kind) + GAP;
        if length + extent > LONGEST_LINE && !rows.last().is_none_or(Vec::is_empty) {
            rows.push(Vec::new());
            length = 0;
        }
        length += extent;
        if let Some(row) = rows.last_mut() {
            row.push(kind);
        }
    }
    rows
}

/// The y of each pack's centre in a row centred on `centre_y`: the first
/// pack in the middle, then one on each side in turn.
fn row_positions(row: &[UnitKind], centre_y: i32) -> Vec<(UnitKind, i32)> {
    let mut low = centre_y; // lowest y taken so far
    let mut high = centre_y; // highest y taken so far
    let mut out = Vec::with_capacity(row.len());
    for (index, &kind) in row.iter().enumerate() {
        let extent = along_y(kind);
        let y = if index == 0 {
            low = centre_y - extent / 2;
            high = low + extent;
            centre_y
        } else if index % 2 == 1 {
            let y = high + GAP + extent / 2;
            high += GAP + extent;
            y
        } else {
            let y = low - GAP - extent / 2;
            low -= GAP + extent;
            y
        };
        out.push((kind, y));
    }
    out
}

/// A valid centre for a pack of `kind` `behind` from the middle line at
/// `y`, moved back in steps of 10 until valid, ten tries at most; with the
/// ID of its first unit.
fn find_place(
    state: &MatchState,
    slot: Slot,
    planned: &[PlannedPack],
    kind: UnitKind,
    behind: i32,
    y: i32,
    counter: u32,
) -> Option<(Vec2, UnitId)> {
    for step in 0..10 {
        let back = behind + step * 10;
        let x = if slot.0 == 0 {
            MIDDLE_X - back
        } else {
            MIDDLE_X + back
        };
        let centre = Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        };
        if check_placement(state, slot, planned, kind, centre, true).is_ok() {
            return Some((centre, UnitId::from_parts(slot, counter)));
        }
    }
    None
}

/// A rotated pack's extent along x (towards the enemy), rounded up.
fn along_x(kind: UnitKind) -> i32 {
    whole_up(pack(kind).height)
}

/// A rotated pack's extent along y (along the front), rounded up.
fn along_y(kind: UnitKind) -> i32 {
    whole_up(pack(kind).width)
}

/// `value` rounded up to a whole number.
fn whole_up(value: Fx) -> i32 {
    let one = Fx::ONE.raw();
    value.raw().div_euclid(one) + i32::from(value.raw().rem_euclid(one) != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_counts_packs_and_rising_tech_prices() {
        let side = Side {
            packs: vec![(UnitKind::Striker, 3), (UnitKind::Artillery, 1)],
            techs: vec![
                (UnitKind::Striker, Tech::RangeBoost),
                (UnitKind::Striker, Tech::RapidFire),
                (UnitKind::Artillery, Tech::BlastRadius),
            ],
            ..Side::default()
        };
        assert_eq!(side.cost(), 600 + 300 + 200 + 400 + 200);
    }

    #[test]
    fn every_pack_of_a_large_army_is_placed() {
        let a = Side::mono(UnitKind::Chaff, 12);
        let b = Side::mono(UnitKind::Dragoon, 6);
        let battle = build_battle(&a, &b, 0, 0, 1);
        let count = |slot: u8| battle.units.iter().filter(|u| u.owner.0 == slot).count();
        assert_eq!(count(0), 12 * 18);
        assert_eq!(count(1), 6 * 4);
    }

    #[test]
    fn names_round_trip() {
        for kind in UnitKind::ALL {
            assert_eq!(kind_named(kind_name(kind)), Some(kind));
        }
        for tech in Tech::ALL {
            assert_eq!(tech_named(tech_name(tech)), Some(tech));
        }
    }
}
