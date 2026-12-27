//! Builders, runners and checks shared by the whole-battle and scenario
//! tests of this folder. Each test file uses a part of them.

#![allow(dead_code)]

use sim::data::{Card, LayoutId};
use sim::field::{build_fields, cell_of, field_size, is_blocked};
use sim::num::{Fx, PackId, Slot, TeamId, UnitId, Vec2};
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
        let stats = &owner.stats[unit.kind as usize];
        let new = Unit::at_full_strength(
            id,
            owner.slot,
            owner.team,
            unit.kind,
            PackId(id.0),
            unit.at,
            stats,
        );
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

/// The kind of unit p of an army given as (kind, count) in order.
pub fn kind_of_unit(army: &[(UnitKind, u32)], p: u32) -> UnitKind {
    let mut first = 0;
    for &(kind, count) in army {
        if p < first + count {
            return kind;
        }
        first += count;
    }
    panic!("unit {p} is past the army");
}

/// R8.14: what the state of the scenario `name` holds at tick 0.
pub fn assert_starts_as_a_battle(name: &str, state: &BattleState) {
    assert_eq!(state.tick, 0, "{name}");
    assert_eq!(state.next_projectile_id, 1, "{name}");
    assert_eq!(state.spawn_count, [0; Slot::COUNT], "{name}");
    assert!(state.projectiles.is_empty(), "{name}");
    assert!(!state.units.is_empty(), "{name} has no units");
    assert!(
        state.units.windows(2).all(|pair| pair[0].id < pair[1].id),
        "{name}: the units are not in ascending ID order, each once"
    );

    // One field per team that has a player, in ascending team order.
    let mut teams: Vec<TeamId> = state.players.iter().map(|p| p.team).collect();
    teams.sort_unstable();
    teams.dedup();
    let field_teams: Vec<TeamId> = state.fields.iter().map(|f| f.team).collect();
    assert_eq!(field_teams, teams, "{name}: the fields");
    let size = field_size(state.arena_width, state.arena_height);
    for field in &state.fields {
        assert_eq!(
            field.cells.read().len(),
            (size.cols * size.rows) as usize,
            "{name}: the cells of team {:?}",
            field.team
        );
    }

    assert!(
        state.players.windows(2).all(|p| p[0].slot < p[1].slot),
        "{name}: the players are not in slot order"
    );
    for unit in &state.units {
        let owner = state
            .player(unit.owner)
            .unwrap_or_else(|| panic!("{name}: unit {:?} has no owner", unit.id));
        // Its stats at its level (R17.7).
        let stats = state.stats_of(unit);
        assert_eq!(unit.id.owner(), unit.owner, "{name}");
        assert!(!unit.id.is_spawned(), "{name}");
        assert_eq!(unit.team, owner.team, "{name}");
        assert!(unit.alive, "{name}");
        assert_eq!(unit.hp, stats.max_hp, "{name}");
        assert_eq!(unit.barrier_hp, stats.barrier_hp, "{name}");
        assert_eq!(unit.start_pos, unit.pos, "{name}");
        assert_eq!(unit.anchor, unit.pos, "{name}");
        assert_eq!(unit.target, UnitId::NONE, "{name}");
        assert_eq!(unit.cooldown, Fx::ZERO, "{name}");
        assert_eq!(
            (unit.slow_ticks, unit.still_ticks, unit.expendable_ticks),
            (0, 0, 0)
        );
        assert_eq!(unit.expendable_stacks, 0, "{name}");
        assert!(!unit.charge_used, "{name}");
        assert!(!unit.attacked, "{name}");
        assert_eq!(unit.unhit_ticks, 0, "{name}");
        let shield = if owner.holds_card(Card::DeploymentShields) {
            stats.max_hp.ratio(3, 20)
        } else {
            Fx::ZERO
        };
        assert_eq!(unit.shield_hp, shield, "{name}");
        assert_eq!(
            (unit.damage_dealt, unit.damage_soaked, unit.kills),
            (0, 0, 0)
        );
    }
}

/// Section 9.3: "no scenario puts a unit in a blocked cell (R8.2)"; nor
/// outside the arena.
pub fn assert_no_unit_is_blocked_or_outside(name: &str, state: &BattleState) {
    let size = field_size(state.arena_width, state.arena_height);
    for unit in &state.units {
        assert!(
            !is_blocked(&state.walls, cell_of(size, unit.pos)),
            "{name}: unit {:?} stands in a blocked cell at {:?}",
            unit.id,
            unit.pos
        );
        assert!(
            unit.pos.x > Fx::ZERO
                && unit.pos.y > Fx::ZERO
                && unit.pos.x < state.arena_width
                && unit.pos.y < state.arena_height,
            "{name}: unit {:?} stands outside the arena",
            unit.id
        );
    }
}
