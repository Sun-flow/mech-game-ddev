//! Builders and runners shared by the whole-battle tests of this folder.
//! Each test file uses a part of them.

#![allow(dead_code)]

use sim::data::LayoutId;
use sim::field::build_fields;
use sim::num::{Fx, PackId, Slot, UnitId, Vec2};
use sim::rules::{OwnedTech, new_match};
use sim::state::{BattleStatus, TickFrame, create_battle, step, write_state_bytes};
use sim::{BattleEvent, BattleState, Tech, Unit, UnitKind, WallLayoutId};

/// The point (`x`, `y`) in whole arena units.
pub fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// One unit to place: its slot, kind and position. Each slot's units get
/// the counters 1, 2, ... in the order given, and each is its own pack.
pub struct Placed {
    pub slot: u8,
    pub kind: UnitKind,
    pub at: Vec2,
}

pub fn placed(slot: u8, kind: UnitKind, x: i32, y: i32) -> Placed {
    Placed {
        slot,
        kind,
        at: point(x, y),
    }
}

/// A battle on `layout` with `walls`, in which the player in slot s owns the
/// techs `techs[s]` (in that order) and the units are those of `units`,
/// created as R8.14 creates them, with round seed `seed`.
pub fn battle(
    layout: LayoutId,
    walls: WallLayoutId,
    techs: &[&[(UnitKind, Tech)]],
    units: &[Placed],
    seed: u64,
) -> BattleState {
    let mut match_state = new_match(layout, walls);
    for (player, owned) in match_state.players.iter_mut().zip(techs) {
        player.techs = owned
            .iter()
            .map(|&(kind, tech)| OwnedTech { kind, tech })
            .collect();
    }
    let mut state = create_battle(&match_state, seed);
    let mut counters = [0u32; Slot::COUNT];
    for unit in units {
        counters[usize::from(unit.slot)] += 1;
        let id = UnitId::from_parts(Slot(unit.slot), counters[usize::from(unit.slot)]);
        let owner = state
            .player(Slot(unit.slot))
            .expect("a player of the battle");
        let stats = owner.stats[unit.kind as usize];
        let new = Unit {
            id,
            owner: owner.slot,
            team: owner.team,
            kind: unit.kind,
            pack_id: PackId(id.0),
            alive: true,
            pos: unit.at,
            start_pos: unit.at,
            hp: stats.max_hp,
            barrier_hp: stats.barrier_hp,
            target: UnitId::NONE,
            cooldown: Fx::ZERO,
            slow_ticks: 0,
            still_ticks: 0,
            anchor: unit.at,
            expendable_stacks: 0,
            expendable_ticks: 0,
            charge_used: false,
            damage_dealt: 0,
            damage_soaked: 0,
            kills: 0,
        };
        state.units.push(new);
    }
    state.units.sort_by_key(|unit| unit.id);
    build_fields(&mut state);
    state
}

/// A duel without walls.
pub fn duel(techs: &[&[(UnitKind, Tech)]], units: &[Placed], seed: u64) -> BattleState {
    battle(LayoutId::Duel, WallLayoutId::NONE, techs, units, seed)
}

/// The canonical bytes of a state (R6.26): what its digest is taken of.
pub fn bytes(state: &BattleState) -> Vec<u8> {
    let mut out = Vec::new();
    write_state_bytes(state, &mut out);
    out
}

/// What one run of a battle saw.
pub struct Run {
    /// The canonical bytes of the state at tick 0 and after every tick.
    pub states: Vec<Vec<u8>>,
    /// The events of every tick, with the tick they happened in.
    pub events: Vec<(u32, BattleEvent)>,
    /// The final state.
    pub last: BattleState,
    /// Whether the battle was over when the run stopped.
    pub over: bool,
}

/// Runs `state` for at most `ticks` ticks or until it is over, keeping the
/// bytes of every state and every event.
pub fn run(mut state: BattleState, ticks: u32) -> Run {
    let mut frame = TickFrame::default();
    let mut states = vec![bytes(&state)];
    let mut events = Vec::new();
    let mut over = false;
    while state.tick < ticks {
        let tick = state.tick;
        let status = step(&mut state, &mut frame);
        states.push(bytes(&state));
        events.extend(frame.events.iter().map(|event| (tick, *event)));
        if status == BattleStatus::Over {
            over = true;
            break;
        }
    }
    Run {
        states,
        events,
        last: state,
        over,
    }
}
