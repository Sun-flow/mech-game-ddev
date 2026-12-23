//! The benchmark scenarios, built exactly as written: `duel-2000` and
//! `ffa-5000` of section 9.3, and `ffa4-3000` and `rr8-4000`, which section
//! 16.9 adds for the second milestone, and `summoners-200` of section 9.3
//! (AC144).

use super::Scenario;
use super::armies::{FIFTEEN_KINDS, add_army, finish, own_every_tech_of, point};
use crate::data::{LayoutId, UnitKind, WallLayoutId, layout};
use crate::num::{Fx, Slot, Vec2};
use crate::rules::new_match;
use crate::state::{BattleState, create_battle};

/// The name of the duel benchmark.
pub(super) const DUEL_2000: &str = "duel-2000";
/// The name of the eight-player benchmark.
pub(super) const FFA_5000: &str = "ffa-5000";

/// The name of the free-for-all benchmark of the second milestone.
pub(super) const FFA4_3000: &str = "ffa4-3000";
/// The name of the round-robin benchmark of the second milestone.
pub(super) const RR8_4000: &str = "rr8-4000";

/// The name of the Summoner's benchmark (section 9.3, AC144).
pub(super) const SUMMONERS_200: &str = "summoners-200";
/// Each player of `summoners-200` has this many Summoners.
const SUMMONERS_200_ARMY: [(UnitKind, u32); 1] = [(UnitKind::Summoner, 100)];

/// Every benchmark runs this many ticks, or until the battle ends.
const TICKS: u32 = 900;
/// Every benchmark uses round seed 1.
const ROUND_SEED: u64 = 1;

/// `rr8-4000` has this many boards.
const RR8_4000_BOARDS: u8 = 4;
/// Each player of `rr8-4000` has the first this many places of `duel-2000`.
const RR8_4000_UNITS: u32 = 500;

/// `ffa-5000` and `ffa4-3000`: units stand this far apart in a row, and rows
/// this far apart.
const FFA_SPACING: i32 = 16;
/// The first unit of a row stands this far from the row's end.
const FFA_ROW_MARGIN: i32 = 18;
/// The first row stands this far from the edge of the zone.
const FFA_EDGE_MARGIN: i32 = 48;

/// Each player's 1,000 units in `duel-2000`, in order.
const DUEL_2000_ARMY: [(UnitKind, u32); 13] = [
    (UnitKind::Chaff, 400),
    (UnitKind::Skirmisher, 150),
    (UnitKind::Scout, 100),
    (UnitKind::Striker, 60),
    (UnitKind::Ranger, 60),
    (UnitKind::Bruiser, 50),
    (UnitKind::Sentinel, 40),
    (UnitKind::Dragoon, 40),
    (UnitKind::Berserker, 40),
    (UnitKind::Interceptor, 20),
    (UnitKind::Artillery, 20),
    (UnitKind::Shield, 10),
    (UnitKind::Sniper, 10),
];

/// Each player's 625 units in `ffa-5000`, in order.
const FFA_5000_ARMY: [(UnitKind, u32); 13] = [
    (UnitKind::Chaff, 254),
    (UnitKind::Skirmisher, 93),
    (UnitKind::Scout, 62),
    (UnitKind::Striker, 37),
    (UnitKind::Ranger, 37),
    (UnitKind::Bruiser, 31),
    (UnitKind::Sentinel, 25),
    (UnitKind::Dragoon, 25),
    (UnitKind::Berserker, 25),
    (UnitKind::Interceptor, 12),
    (UnitKind::Artillery, 12),
    (UnitKind::Shield, 6),
    (UnitKind::Sniper, 6),
];

/// A benchmark scenario of `state`, whose units are all in: the units are
/// put in order and the fields built ([`finish`]), and it runs [`TICKS`].
fn benchmark(name: &'static str, mut state: BattleState) -> Scenario {
    finish(&mut state);
    Scenario {
        name,
        ticks: TICKS,
        state,
    }
}

/// Section 9.3, `duel-2000`: the `duel` layout with wall layout 2; each
/// player has 1,000 units in 64-unit columns, slot 1 the mirror image of
/// slot 0; both own every tech of every kind.
pub(super) fn duel_2000() -> Scenario {
    let pair = [Slot(0), Slot(1)];
    benchmark(
        DUEL_2000,
        battle_in_duel_columns(LayoutId::Duel, pair, 1_000),
    )
}

/// The battle of `duel-2000` and of each board of `rr8-4000`: the two
/// players of `pair` alone (R16.6) on `layout`, whose arena is the duel's,
/// with wall layout 2 and round seed 1; both own every tech of every kind
/// but the Summoner (section 21.12),
/// and each has the first `count` units of the army of `duel-2000`, the
/// first of the pair standing as slot 0 of `duel-2000` and the second as
/// its slot 1.
fn battle_in_duel_columns(layout: LayoutId, pair: [Slot; 2], count: u32) -> BattleState {
    let mut match_state = new_match(layout, WallLayoutId(2));
    match_state
        .players
        .retain(|player| pair.contains(&player.slot));
    for slot in pair {
        for kind in FIFTEEN_KINDS {
            own_every_tech_of(&mut match_state, slot, kind);
        }
    }
    let mut state = create_battle(&match_state, ROUND_SEED);
    add_duel_columns(&mut state, pair[0], false, count);
    add_duel_columns(&mut state, pair[1], true, count);
    state
}

/// Section 9.3, `duel-2000`: the first `count` units of the army, for the
/// player in `slot`, in 64-unit columns from the back edge of the duel's
/// slot 0, or `mirrored` as its slot 1 stands.
fn add_duel_columns(state: &mut BattleState, slot: Slot, mirrored: bool, count: u32) {
    add_columns_of(state, slot, mirrored, &DUEL_2000_ARMY, count);
}

/// Section 9.3: the first `count` units of `army` in the places of
/// `duel-2000`, as [`add_duel_columns`] has them.
fn add_columns_of(
    state: &mut BattleState,
    slot: Slot,
    mirrored: bool,
    army: &[(UnitKind, u32)],
    count: u32,
) {
    add_army(state, slot, army, count, |p| {
        // p is at most 1,000, so these are small whole numbers.
        let column = (p / 64) as i32;
        let row = (p % 64) as i32;
        let x = if mirrored {
            1404 - 24 * column
        } else {
            36 + 24 * column
        };
        point(x, 84 + 24 * row)
    });
}

/// Section 9.3, `summoners-200` (AC144): the `duel` layout with wall layout
/// 2 and round seed 1; each player has 100 Summoners and nothing else, in
/// the first 100 places of `duel-2000`, slot 1 the mirror image of slot 0;
/// both own every tech of every kind, the Summoner's among them.
pub(super) fn summoners_200() -> Scenario {
    let mut match_state = new_match(LayoutId::Duel, WallLayoutId(2));
    for slot in [Slot(0), Slot(1)] {
        for kind in UnitKind::ALL {
            own_every_tech_of(&mut match_state, slot, kind);
        }
    }
    let mut state = create_battle(&match_state, ROUND_SEED);
    for (slot, mirrored) in [(Slot(0), false), (Slot(1), true)] {
        add_columns_of(&mut state, slot, mirrored, &SUMMONERS_200_ARMY, 100);
    }
    benchmark(SUMMONERS_200, state)
}

/// Where unit `p` (from 0) stands in the pattern of `ffa-5000`, in a zone
/// whose corner of lowest x and y is `lowest`, in rows of `in_a_row` along
/// x: 18 + 16 x (p % `in_a_row`) along the row, 48 + 16 x (p / `in_a_row`)
/// from the zone's edge.
fn ffa_place(lowest: Vec2, p: u32, in_a_row: u32) -> Vec2 {
    // p is under 1,000, so these are small whole numbers.
    Vec2 {
        x: lowest.x + Fx::from_int(FFA_ROW_MARGIN + FFA_SPACING * (p % in_a_row) as i32),
        y: lowest.y + Fx::from_int(FFA_EDGE_MARGIN + FFA_SPACING * (p / in_a_row) as i32),
    }
}

/// Section 9.3, `ffa-5000`: the `test-8` layout without walls; each of the
/// eight players has 625 units in rows of 25 in its deploy zone; no techs.
pub(super) fn ffa_5000() -> Scenario {
    let match_state = new_match(LayoutId::Test8, WallLayoutId::NONE);
    let mut state = create_battle(&match_state, ROUND_SEED);
    for seat in layout(LayoutId::Test8).seats {
        let lowest = seat.deploy_zone.min;
        add_army(&mut state, seat.slot, &FFA_5000_ARMY, 625, |p| {
            ffa_place(lowest, p, 25)
        });
    }
    benchmark(FFA_5000, state)
}

/// Section 16.9: the army of `ffa-5000` "scaled by 6/5 (every count
/// multiplied by 6 and divided by 5, rounded down, the remainder added to
/// Chaff)": 750 units.
fn ffa4_3000_army() -> [(UnitKind, u32); 13] {
    let scale = |count: u32| count * 6 / 5;
    let total = scale(FFA_5000_ARMY.iter().map(|&(_, count)| count).sum());
    let mut army = FFA_5000_ARMY.map(|(kind, count)| (kind, scale(count)));
    let scaled: u32 = army.iter().map(|&(_, count)| count).sum();
    for (kind, count) in &mut army {
        if *kind == UnitKind::Chaff {
            *count += total - scaled;
        }
    }
    army
}

/// The point `p` of `ffa-4` turned `turns` quarter turns about the arena's
/// centre, (1,440, 1,440): the turn that takes each seat's zone to the next
/// slot's (section 16.1).
fn quarter_turns(p: Vec2, turns: u8) -> Vec2 {
    let side = layout(LayoutId::Ffa4).arena_width;
    (0..turns).fold(p, |p, _| Vec2 {
        x: side - p.y,
        y: p.x,
    })
}

/// Section 16.9, `ffa4-3000`: the `ffa-4` layout without walls; each of the
/// four players has 750 units, the army of `ffa-5000` scaled by 6/5, in rows
/// from the inner edge of its deploy zone in the pattern of `ffa-5000`; no
/// techs.
///
/// The pattern, for slot 0, whose inner edge is the zone's lowest y: unit p
/// stands 18 + 16 x (p % 100) along the zone from its lowest x and 48 + 16 x
/// (p / 100) from the inner edge. A row holds 100 units as a row of `ffa-5000`
/// holds 25: as many as leave at least 18 at its far end too. Every other seat is
/// slot 0 turned by quarter turns (section 16.1), and so are its units, so
/// that every player has the same battle before them.
pub(super) fn ffa4_3000() -> Scenario {
    let army = ffa4_3000_army();
    let units: u32 = army.iter().map(|&(_, count)| count).sum();
    let seats = layout(LayoutId::Ffa4).seats;
    let match_state = new_match(LayoutId::Ffa4, WallLayoutId::NONE);
    let mut state = create_battle(&match_state, ROUND_SEED);
    if let Some(first_seat) = seats.first() {
        let zone = first_seat.deploy_zone;
        // A zone's length is never below zero, so the whole number at or
        // below it (R6.30) is the one the division by hand gave.
        let length = (zone.max.x - zone.min.x).floor();
        // 100 in a zone 1,620 long, as 25 in the 420 of `ffa-5000`.
        let in_a_row = ((length - 2 * FFA_ROW_MARGIN) / FFA_SPACING + 1).max(1) as u32;
        for (seat, turns) in seats.iter().zip(0u8..) {
            add_army(&mut state, seat.slot, &army, units, |p| {
                quarter_turns(ffa_place(zone.min, p, in_a_row), turns)
            });
        }
    }
    benchmark(FFA4_3000, state)
}

/// Section 16.9, `rr8-4000`: four boards of the duel arena with wall layout
/// 2, in board order; each holds two players with the first 500 places of
/// the army of `duel-2000`, standing as in `duel-2000`.
///
/// Board b (from 1) holds slots 2b - 2 and 2b - 1, the lower slot in board
/// seat 0 (R16.4), which stands as slot 0 of `duel-2000`, and the other as
/// its slot 1. As in `duel-2000`, both own every tech of every kind and the
/// round seed is 1. Each board is a battle of its pair's two players only
/// (R16.6).
pub(super) fn rr8_4000() -> Vec<Scenario> {
    (0..RR8_4000_BOARDS)
        .map(|board| {
            let pair = [Slot(2 * board), Slot(2 * board + 1)];
            let state = battle_in_duel_columns(LayoutId::Rr8, pair, RR8_4000_UNITS);
            benchmark(RR8_4000, state)
        })
        .collect()
}
