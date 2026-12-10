//! The two scenarios of section 9.3, built exactly as written there:
//! `duel-2000` and `ffa-5000`.

use super::Scenario;
use super::armies::{add_unit, finish, kind_of_unit, own_every_tech_of, point};
use crate::data::{LayoutId, UnitKind, WallLayoutId, layout};
use crate::num::{Fx, Slot, UnitId, Vec2};
use crate::rules::new_match;
use crate::state::create_battle;

/// The name of the duel benchmark.
pub(super) const DUEL_2000: &str = "duel-2000";
/// The name of the eight-player benchmark.
pub(super) const FFA_5000: &str = "ffa-5000";

/// Both benchmarks run this many ticks, or until the battle ends.
const TICKS: u32 = 900;
/// Both use round seed 1.
const ROUND_SEED: u64 = 1;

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

/// Section 9.3, `duel-2000`: the `duel` layout with wall layout 2; each
/// player has 1,000 units in 64-unit columns, slot 1 the mirror image of
/// slot 0; both own every tech of every kind.
pub(super) fn duel_2000() -> Scenario {
    let mut match_state = new_match(LayoutId::Duel, WallLayoutId(2));
    for slot in [Slot(0), Slot(1)] {
        for kind in UnitKind::ALL {
            own_every_tech_of(&mut match_state, slot, kind);
        }
    }
    let mut state = create_battle(&match_state, ROUND_SEED);
    for slot in [Slot(0), Slot(1)] {
        for p in 0u32..1_000 {
            let Some(kind) = kind_of_unit(&DUEL_2000_ARMY, p) else {
                continue;
            };
            // p < 1,000, so these are small whole numbers.
            let column = (p / 64) as i32;
            let row = (p % 64) as i32;
            let x = if slot == Slot(0) {
                36 + 24 * column
            } else {
                924 - 24 * column
            };
            let pos = point(x, 84 + 24 * row);
            add_unit(&mut state, UnitId::from_parts(slot, p + 1), kind, pos);
        }
    }
    finish(&mut state);
    Scenario {
        name: DUEL_2000,
        ticks: TICKS,
        state,
    }
}

/// Section 9.3, `ffa-5000`: the `test-8` layout without walls; each of the
/// eight players has 625 units in rows of 25 in its deploy zone; no techs.
pub(super) fn ffa_5000() -> Scenario {
    let match_state = new_match(LayoutId::Test8, WallLayoutId::NONE);
    let mut state = create_battle(&match_state, ROUND_SEED);
    for seat in layout(LayoutId::Test8).seats {
        let lowest = seat.deploy_zone.min;
        for p in 0u32..625 {
            let Some(kind) = kind_of_unit(&FFA_5000_ARMY, p) else {
                continue;
            };
            let pos = Vec2 {
                x: lowest.x + Fx::from_int(18 + 16 * (p % 25) as i32),
                y: lowest.y + Fx::from_int(48 + 16 * (p / 25) as i32),
            };
            add_unit(&mut state, UnitId::from_parts(seat.slot, p + 1), kind, pos);
        }
    }
    finish(&mut state);
    Scenario {
        name: FFA_5000,
        ticks: TICKS,
        state,
    }
}
