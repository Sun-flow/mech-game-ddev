//! The fault-injection hook (SPECS.md section 13.7): "adds 1 raw unit to the
//! HP of the lowest-ID living unit ... applied when the state's tick count
//! becomes TICK ... if no unit is alive then, nothing happens."

use session::match_flow::corrupt_if_due;
use sim::data::layout;
use sim::rules::{apply_plan, begin_round, new_match};
use sim::state::create_battle;
use sim::{
    BattleState, Fx, LayoutId, PlannedPack, RoundPlan, Slot, UnitId, UnitKind, Vec2, WallLayoutId,
};

/// A plan of one pack of `kind` for the player in `slot`, with its centre
/// 200 in from the top-left corner of that player's deploy zone, which is
/// read from the layout data (section 12.5).
fn one_pack(slot: u8, kind: UnitKind) -> RoundPlan {
    let corner = layout(LayoutId::Duel).seats[usize::from(slot)]
        .deploy_zone
        .min;
    RoundPlan {
        packs: vec![PlannedPack {
            kind: kind as u8,
            centre: Vec2 {
                x: corner.x + Fx::from_int(200),
                y: corner.y + Fx::from_int(200),
            },
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(slot), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// A battle at tick 0 of a duel without walls: one pack of Strikers (3 units,
/// IDs 0x00000001 to 0x00000003) for player 0 and one Sniper (ID 0x01000001)
/// for player 1.
fn battle() -> BattleState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    apply_plan(&mut state, Slot(0), &one_pack(0, UnitKind::Striker))
        .expect("a valid plan for player 0");
    apply_plan(&mut state, Slot(1), &one_pack(1, UnitKind::Sniper))
        .expect("a valid plan for player 1");
    create_battle(&state, 7)
}

/// The hook at the tick it is set for: the lowest-ID living unit gains raw 1
/// HP, and nothing else in the state changes.
#[test]
fn section_13_7_the_lowest_id_living_unit_gains_one_raw_hp() {
    let clean = battle();
    assert_eq!(clean.units.len(), 4);
    assert_eq!(clean.units[0].id, UnitId::from_parts(Slot(0), 1));

    let mut corrupted = clean.clone();
    corrupt_if_due(&mut corrupted, 0);

    let mut expected = clean.clone();
    expected.units[0].hp = Fx::from_raw(clean.units[0].hp.raw() + 1);
    assert_eq!(corrupted, expected);
    assert_ne!(corrupted, clean);
}

/// "Applied when the state's tick count becomes TICK": at any other tick
/// the hook does nothing.
#[test]
fn section_13_7_the_hook_does_nothing_at_another_tick() {
    let clean = battle();
    for other_tick in [1, 2, 30, 5_400, u32::MAX] {
        let mut state = clean.clone();
        corrupt_if_due(&mut state, other_tick);
        assert_eq!(state, clean, "tick 0 is not tick {other_tick}");
    }

    let mut later = clean.clone();
    later.tick = 30;
    let at_thirty = later.clone();
    corrupt_if_due(&mut later, 0);
    assert_eq!(later, at_thirty, "tick 30 is not tick 0");
    corrupt_if_due(&mut later, 30);
    assert_eq!(later.units[0].hp.raw(), at_thirty.units[0].hp.raw() + 1);
}

/// "The lowest-ID living unit": dead units are passed over.
#[test]
fn section_13_7_dead_units_are_passed_over() {
    let mut clean = battle();
    clean.units[0].alive = false;
    clean.units[0].hp = Fx::ZERO;
    clean.units[1].alive = false;
    clean.units[1].hp = Fx::ZERO;

    let mut corrupted = clean.clone();
    corrupt_if_due(&mut corrupted, 0);

    let mut expected = clean.clone();
    expected.units[2].hp = Fx::from_raw(clean.units[2].hp.raw() + 1);
    assert_eq!(corrupted, expected);
}

/// "If no unit is alive then, nothing happens": with every unit dead, and
/// with no unit at all.
#[test]
fn section_13_7_nothing_happens_when_no_unit_is_alive() {
    let mut all_dead = battle();
    for unit in &mut all_dead.units {
        unit.alive = false;
        unit.hp = Fx::ZERO;
    }
    let before = all_dead.clone();
    corrupt_if_due(&mut all_dead, 0);
    assert_eq!(all_dead, before);

    let mut empty = create_battle(&new_match(LayoutId::Duel, WallLayoutId::NONE), 7);
    assert!(empty.units.is_empty());
    let before = empty.clone();
    corrupt_if_due(&mut empty, 0);
    assert_eq!(empty, before);
}

/// The hook is applied once per call: calling it changes exactly one unit by
/// exactly one raw unit, which is what makes two clients' digests differ
/// (HR3, LG3).
#[test]
fn section_13_7_one_call_changes_one_unit_by_one() {
    let clean = battle();
    let mut corrupted = clean.clone();
    corrupt_if_due(&mut corrupted, 0);
    let changed: Vec<_> = clean
        .units
        .iter()
        .zip(&corrupted.units)
        .filter(|(before, after)| before != after)
        .collect();
    assert_eq!(changed.len(), 1);
    let (before, after) = changed[0];
    assert_eq!(after.hp.raw() - before.hp.raw(), 1);
}
