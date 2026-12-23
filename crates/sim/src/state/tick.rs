//! The tick procedure (SPECS.md section 6.6).
//!
//! [`step`] is the whole procedure: it calls one function per step, and each
//! of those lives in the module of its part of the tick (section 15.6).

use super::{BattleEvent, BattleState, TeamsLeft, UniformGrid};
use crate::data::rule_constants;
use crate::field::rebuild_field;
use crate::num::{Fx, UnitId};
use crate::{attack, movement, projectile, summon};

/// Whether the battle goes on after a tick.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BattleStatus {
    /// The battle is not over; the next tick may run.
    Running,
    /// The battle is over (R8.15). No further tick is run.
    Over,
}

/// A part of the tick, as the hook of [`step_with`] names it (section 6.6):
/// the nine steps and the two rebuilds of the uniform grid, in the order
/// they run.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TickPart {
    /// Step 1, with the emptying of the tick's working memory before it.
    Fields,
    /// The rebuild of the uniform grid before step 2 (R8.4).
    GridBeforeTargets,
    /// Step 2.
    Targets,
    /// Step 3.
    Movement,
    /// The rebuild of the uniform grid after step 3.
    GridAfterMovement,
    /// Step 4.
    Timers,
    /// Step 5.
    Interception,
    /// Step 6.
    Attacks,
    /// Step 7.
    Projectiles,
    /// Step 8.
    KillEffects,
    /// Step 9.
    End,
}

impl TickPart {
    /// Every part, in the order the tick runs them.
    pub const ALL: [TickPart; 11] = [
        TickPart::Fields,
        TickPart::GridBeforeTargets,
        TickPart::Targets,
        TickPart::Movement,
        TickPart::GridAfterMovement,
        TickPart::Timers,
        TickPart::Interception,
        TickPart::Attacks,
        TickPart::Projectiles,
        TickPart::KillEffects,
        TickPart::End,
    ];
}

/// One entry of a tick's death list (R8.12), which step 8 processes in the
/// order the deaths happened (R8.10).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Death {
    /// The unit that died.
    pub victim: UnitId,
    /// The unit credited with the kill.
    pub killer: UnitId,
    /// Whether Death Throes killed it: such a death starts no Death Throes
    /// of its own and no Scavenge (R8.10).
    pub by_death_throes: bool,
    /// Whether it is a fall under Undying (R21.6): the victim is alive and
    /// reviving, and step 8 handles the entry as a death all the same.
    pub fall: bool,
    /// The victim's maximum HP when it was killed or felled, with the count
    /// of Soul Link before it left it (R8.10): Chaff Bay and Healing Spawns
    /// read it.
    pub max_hp: Fx,
}

/// The working memory of one tick: what its steps hand to each other and to
/// the caller. None of it is part of the state or its digest, and nothing in
/// it carries over from one tick to the next: [`step`] resets it first. One
/// value is reused for every tick of a battle so its buffers are not
/// allocated again.
#[derive(Clone, Debug, Default)]
pub struct TickFrame {
    /// R6.6: the presentation events of this tick, in the order they
    /// happened. The caller reads them after [`step`] returns.
    pub events: Vec<BattleEvent>,
    /// R8.12: this tick's death list, in the order the deaths happened.
    /// Steps 4 to 8 append to it; step 8 processes it (R8.10).
    pub deaths: Vec<Death>,
    /// R8.7: the Interceptors that shot down a rocket in step 5 of this
    /// tick, in ascending ID order. Step 6 reads it (R8.11).
    pub intercepted: Vec<UnitId>,
    /// R8.4: the uniform grid. [`step`] rebuilds it before step 2, from the
    /// positions at the start of the tick, and again after step 3, from the
    /// positions after the move.
    pub grid: UniformGrid,
    /// R17.19: for each unit, by its place in the unit list, what the
    /// grounds it stands on do to it in step 4 of this tick; empty when no
    /// ground lies. Step 4 fills it before its first unit.
    pub(crate) on_ground: Vec<crate::ground::OnGround>,
    /// R20.30: for each unit, by its place in the unit list, whether an
    /// enemy's Static Barrier slows it in step 4 of this tick; empty when
    /// none does. Step 4 fills it before its first unit.
    pub(crate) in_static_barrier: Vec<bool>,
    /// R21.5: the pending counters, pairs (Berserker, attacker) in the
    /// order the Berserkers were struck. Steps 5, 6 and 7 each go through
    /// the list at their end and empty it.
    pub(crate) counters: Vec<(UnitId, UnitId)>,
    /// R21.14: the Summoners that Necromancy copied in step 8 of this tick;
    /// their timers are first lowered in the next one.
    pub(crate) copied_summoners: Vec<UnitId>,
}

impl TickFrame {
    /// Empties the event list, the death list and the interception marks,
    /// keeping their memory for reuse.
    pub(crate) fn reset(&mut self) {
        self.events.clear();
        self.deaths.clear();
        self.intercepted.clear();
        self.on_ground.clear();
        self.in_static_barrier.clear();
        self.counters.clear();
        self.copied_summoners.clear();
    }
}

/// Section 6.6: advances the battle by one tick and says whether it is over.
/// The tick's presentation events are in `frame.events` afterwards (R6.6).
///
/// Let T be `state.tick` when it is called. The steps run in this order, and
/// this function is the only place that fixes it. A unit that dies in steps 5
/// to 8 has `alive = false` from that moment.
///
/// It is [`step_with`] with a hook that does nothing, which the compiler
/// removes: there is one procedure.
pub fn step(state: &mut BattleState, frame: &mut TickFrame) -> BattleStatus {
    step_with(state, frame, |_| {})
}

/// Section 6.6, the hook: [`step`], calling `after` with the name of each
/// part of the tick when that part has finished, eleven times in the order
/// of [`TickPart::ALL`]. `after` gets the name and nothing else: it cannot
/// read or change the state, and `sim` reads no clock for it (R6.2). A tool
/// that wants to know where a tick's time goes reads its own clock there.
pub fn step_with(
    state: &mut BattleState,
    frame: &mut TickFrame,
    mut after: impl FnMut(TickPart),
) -> BattleStatus {
    frame.reset();

    // 1. Fields.
    fields_step(state);
    after(TickPart::Fields);

    // Steps 2 and 3 read the positions as they are at the start of the tick.
    frame.grid.rebuild(state);
    after(TickPart::GridBeforeTargets);
    // 2. Targets.
    movement::choose_targets(state, frame);
    after(TickPart::Targets);
    // 3. Movement.
    movement::move_units(state, frame);
    after(TickPart::Movement);

    // Steps 5 to 8 read the positions after the move.
    frame.grid.rebuild(state);
    after(TickPart::GridAfterMovement);
    // 4. Timers.
    attack::count_down_timers(state, frame);
    after(TickPart::Timers);
    // 5. Interception.
    attack::intercept_rockets(state, frame);
    after(TickPart::Interception);
    // 6. Attacks.
    attack::make_attacks(state, frame);
    after(TickPart::Attacks);
    // 7. Projectiles.
    projectile::fly_projectiles(state, frame);
    after(TickPart::Projectiles);
    // 8. Kill effects.
    projectile::process_kill_effects(state, frame);
    // At the end of step 8, after every kill effect (R21.14).
    summon::summon_thralls(state, frame);
    after(TickPart::KillEffects);

    // 9. End.
    let status = end_step(state);
    after(TickPart::End);
    status
}

/// Step 1, fields: for each team, if `T % 6 == team % 6`, rebuild that team's
/// distance field ([`crate::field::rebuild_field`], R8.2).
pub(crate) fn fields_step(state: &mut BattleState) {
    let refresh = rule_constants().field_refresh_ticks;
    // "For each team" is ascending team ID (R6.5), the order of the list.
    for position in 0..state.fields.len() {
        let team = state.fields[position].team;
        if state.tick % refresh == u32::from(team.0) % refresh {
            rebuild_field(state, team);
        }
    }
}

/// Step 9, end: `state.tick` becomes T + 1, and the battle is over if R8.15
/// says so: at most one team has a living unit and neither a projectile nor a
/// delayed blast exists, or `tick` is 2,700. This is the only place the end is tested, so every battle
/// runs at least one tick.
pub(crate) fn end_step(state: &mut BattleState) -> BattleStatus {
    state.tick = state.tick.saturating_add(1);
    let out_of_time = state.tick >= state.longest_battle_ticks;
    let nothing_pending = state.projectiles.is_empty() && state.delayed_blasts.is_empty();
    let fought_out = nothing_pending && state.living_teams() != TeamsLeft::Several;
    if out_of_time || fought_out {
        BattleStatus::Over
    } else {
        BattleStatus::Running
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{ProjectileKind, UnitKind};
    use crate::field::build_fields;
    use crate::num::{Fx, ProjectileId, TeamId, Vec2};
    use crate::state::{DelayedBlast, Projectile, Unit};
    use crate::testing::{SLOT_1, battle_of, point, unit_on_team};

    fn projectile() -> Projectile {
        Projectile {
            id: ProjectileId(1),
            team: TeamId(0),
            attacker: UnitId(1),
            kind: ProjectileKind::Bullet,
            pos: point(500, 500),
            step: Vec2::ZERO,
            travel_left: Fx::from_int(100),
            damage: Fx::from_int(10),
            splash_radius: Fx::ZERO,
            armour_pierce: false,
            slows: false,
            pierce_left: 0,
            tested: Vec::new(),
            poisons: false,
            burns: false,
            missed: false,
        }
    }

    fn two_sides() -> Vec<Unit> {
        vec![
            unit_on_team(1, 0, UnitKind::Striker, point(200, 480)),
            unit_on_team(2, 0, UnitKind::Striker, point(200, 520)),
            unit_on_team(SLOT_1 | 1, 1, UnitKind::Striker, point(900, 480)),
        ]
    }

    fn one_side() -> Vec<Unit> {
        let mut units = two_sides();
        units.truncate(2);
        units
    }

    fn duel(units: Vec<Unit>) -> BattleState {
        let mut state = battle_of(&[0, 1], Vec::new(), units);
        build_fields(&mut state);
        state
    }

    #[test]
    fn section_6_6_a_battle_with_no_units_ends_after_one_tick() {
        let mut state = duel(Vec::new());
        let mut frame = TickFrame::default();
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Over);
        assert_eq!(state.tick, 1);
        assert!(frame.events.is_empty());
    }

    #[test]
    fn section_6_6_a_battle_with_one_side_ends_after_one_tick() {
        let mut state = duel(vec![unit_on_team(1, 0, UnitKind::Striker, point(200, 480))]);
        let mut frame = TickFrame::default();
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Over);
        assert_eq!(state.tick, 1);
    }

    #[test]
    fn section_6_6_a_unit_that_dies_of_poison_in_step_4_does_not_attack_and_step_8_handles_its_death()
     {
        use crate::data::Tech;
        use crate::state::BattleEvent;
        use crate::testing::{give_techs, of, whole};

        // A Berserker of player 1 with 1 HP left and a stack of poison due
        // this tick, 40 from a Striker it would hit; its owner has Death
        // Throes. The Ranger whose shot poisoned it stands far away.
        let berserker = SLOT_1 | 1;
        let mut state = duel(vec![
            unit_on_team(1, 0, UnitKind::Striker, point(400, 480)),
            unit_on_team(2, 0, UnitKind::Ranger, point(400, 1_400)),
            Unit {
                hp: whole(1),
                poison_stacks: 1,
                poison_ticks: 1,
                poison_by: UnitId(2),
                ..unit_on_team(berserker, 1, UnitKind::Berserker, point(440, 480))
            },
        ]);
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
        let mut frame = TickFrame::default();

        assert_eq!(step(&mut state, &mut frame), BattleStatus::Over);

        // Step 4: 1,000 x 1 / 100 = 10 is more than it had.
        assert!(!of(&state, berserker).alive);
        assert_eq!(of(&state, berserker).poison_stacks, 0);
        assert_eq!(of(&state, 2).kills, 1);
        assert_eq!(of(&state, 2).damage_dealt, crate::testing::raw_of(1));
        // Step 6: dead, it did not attack, and the Striker had no living
        // target. Step 8: its Death Throes took 250 from the Striker.
        assert!(!frame.events.iter().any(|event| matches!(
            event,
            BattleEvent::Attacked { .. } | BattleEvent::ProjectileCreated { .. }
        )));
        assert_eq!(of(&state, 1).hp, whole(600 - 250));
        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(berserker),
                killer: UnitId(2),
                by_death_throes: false,
                fall: false,
                max_hp: Fx::from_int(1000),
            }]
        );
    }

    #[test]
    fn step_9_the_tick_counter_goes_up_by_one() {
        let mut state = duel(two_sides());
        assert_eq!(end_step(&mut state), BattleStatus::Running);
        assert_eq!(state.tick, 1);
        assert_eq!(end_step(&mut state), BattleStatus::Running);
        assert_eq!(state.tick, 2);
    }

    #[test]
    fn r8_15_the_battle_is_over_when_at_most_one_team_has_a_living_unit() {
        // Two teams alive: it goes on.
        let mut state = duel(two_sides());
        assert_eq!(end_step(&mut state), BattleStatus::Running);

        // The only unit of team 1 is dead: over. Dead units stay in the list.
        state.units[2].alive = false;
        assert_eq!(end_step(&mut state), BattleStatus::Over);

        // Nobody alive: over.
        state.units[0].alive = false;
        state.units[1].alive = false;
        assert_eq!(end_step(&mut state), BattleStatus::Over);

        // Two units of one team are one team.
        let mut state = duel(two_sides());
        state.units[2].alive = false;
        assert_eq!(end_step(&mut state), BattleStatus::Over);
        // Teams are compared, not owners: two players on one team.
        let mut allies = duel(two_sides());
        allies.units[2].team = TeamId(0);
        assert_eq!(end_step(&mut allies), BattleStatus::Over);
    }

    #[test]
    fn r8_15_a_projectile_in_flight_keeps_the_battle_going() {
        let mut state = duel(two_sides());
        state.units[2].alive = false;
        state.projectiles.push(projectile());
        assert_eq!(end_step(&mut state), BattleStatus::Running);
        state.units[0].alive = false;
        state.units[1].alive = false;
        assert_eq!(end_step(&mut state), BattleStatus::Running);
        state.projectiles.clear();
        assert_eq!(end_step(&mut state), BattleStatus::Over);
    }

    #[test]
    fn r8_15_a_delayed_blast_keeps_the_battle_going() {
        let mut state = duel(one_side());
        state.delayed_blasts.push(DelayedBlast {
            team: TeamId(0),
            attacker: UnitId(1),
            pos: point(500, 500),
            ticks_left: 3,
            damage: Fx::from_int(80),
            splash_radius: Fx::from_int(15),
            slows: false,
        });
        assert_eq!(end_step(&mut state), BattleStatus::Running);
        // Nobody alive at all: the blast still waits.
        state.units[0].alive = false;
        state.units[1].alive = false;
        assert_eq!(end_step(&mut state), BattleStatus::Running);
        state.delayed_blasts.clear();
        assert_eq!(end_step(&mut state), BattleStatus::Over);
    }

    #[test]
    fn r8_15_a_battle_fought_out_goes_on_until_its_last_delayed_blast_has_gone_off() {
        // One side only, and a blast with 3 ticks to wait: the battle runs
        // three more ticks, and the blast goes off in the last of them.
        let mut state = duel(one_side());
        state.delayed_blasts.push(DelayedBlast {
            team: TeamId(1),
            attacker: UnitId(SLOT_1 | 1),
            pos: point(200, 480),
            ticks_left: 3,
            damage: Fx::from_int(80),
            splash_radius: Fx::from_int(15),
            slows: false,
        });
        let mut frame = TickFrame::default();
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
        assert_eq!(state.delayed_blasts[0].ticks_left, 1);
        assert_eq!(state.units[0].hp, Fx::from_int(600));
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Over);
        assert!(state.delayed_blasts.is_empty());
        assert_eq!(state.units[0].hp, Fx::from_int(520));
        assert_eq!(state.tick, 3);
    }

    #[test]
    fn r8_15_the_battle_is_over_at_tick_2700_whoever_is_alive() {
        let mut state = duel(two_sides());
        state.projectiles.push(projectile());
        state.tick = 2_698;
        assert_eq!(end_step(&mut state), BattleStatus::Running);
        assert_eq!(state.tick, 2_699);
        assert_eq!(end_step(&mut state), BattleStatus::Over);
        assert_eq!(state.tick, 2_700);
    }

    #[test]
    fn r8_15_two_sides_that_never_fight_it_out_stop_at_2700_ticks() {
        // Step 9 alone, so the test does not depend on what steps 2 to 8 do
        // to the units.
        let mut state = duel(two_sides());
        let mut ticks = 0;
        while end_step(&mut state) == BattleStatus::Running {
            ticks += 1;
            assert!(ticks < 5_000);
        }
        assert_eq!(state.tick, 2_700);
        assert_eq!(ticks, 2_699);
    }

    /// The field of `team` as a build from the present positions gives it.
    fn fresh_field(state: &BattleState, team: u8) -> Vec<crate::state::FieldCell> {
        let mut copy = state.clone();
        build_fields(&mut copy);
        copy.fields
            .iter()
            .find(|field| field.team == TeamId(team))
            .unwrap()
            .cells
            .clone()
    }

    #[test]
    fn step_1_a_teams_field_is_rebuilt_when_the_tick_matches_its_team_number() {
        let mut state = duel(two_sides());
        let old = [state.fields[0].cells.clone(), state.fields[1].cells.clone()];
        // Everyone moves, so both fields are out of date.
        state.units[0].pos = point(300, 100);
        state.units[1].pos = point(300, 800);
        state.units[2].pos = point(700, 700);
        let new = [fresh_field(&state, 0), fresh_field(&state, 1)];
        assert_ne!(old[0], new[0]);
        assert_ne!(old[1], new[1]);

        // T % 6 == 0: team 0 only.
        let mut at_0 = state.clone();
        at_0.tick = 0;
        fields_step(&mut at_0);
        assert_eq!(at_0.fields[0].cells, new[0]);
        assert_eq!(at_0.fields[1].cells, old[1]);

        // T % 6 == 1: team 1 only.
        for tick in [1, 7, 2_695] {
            let mut at_1 = state.clone();
            at_1.tick = tick;
            fields_step(&mut at_1);
            assert_eq!(at_1.fields[0].cells, old[0]);
            assert_eq!(at_1.fields[1].cells, new[1]);
        }

        // Any other tick: neither.
        for tick in [2, 3, 4, 5, 8, 11] {
            let mut other = state.clone();
            other.tick = tick;
            fields_step(&mut other);
            assert_eq!(other.fields[0].cells, old[0]);
            assert_eq!(other.fields[1].cells, old[1]);
        }
        // The step changes nothing but the fields.
        let mut at_6 = state.clone();
        at_6.tick = 6;
        fields_step(&mut at_6);
        assert_eq!(at_6.fields[0].cells, new[0]);
        at_6.fields = state.fields.clone();
        at_6.tick = state.tick;
        assert_eq!(at_6, state);
    }

    #[test]
    fn step_1_teams_6_and_7_share_the_ticks_of_teams_0_and_1() {
        let units: Vec<Unit> = (0u8..8)
            .map(|slot| {
                let id = u32::from(slot) << 24 | 1;
                unit_on_team(
                    id,
                    slot,
                    UnitKind::Sniper,
                    point(100 + 100 * i32::from(slot), 480),
                )
            })
            .collect();
        let mut state = battle_of(&[0, 1, 2, 3, 4, 5, 6, 7], Vec::new(), units);
        build_fields(&mut state);
        let old: Vec<_> = state.fields.iter().map(|f| f.cells.clone()).collect();
        for unit in &mut state.units {
            unit.pos.y = Fx::from_int(200);
        }
        let new: Vec<_> = (0u8..8).map(|team| fresh_field(&state, team)).collect();

        for tick in 0u32..12 {
            let mut ticked = state.clone();
            ticked.tick = tick;
            fields_step(&mut ticked);
            for team in 0u32..8 {
                let i = team as usize;
                let rebuilt = tick % 6 == team % 6;
                let expected = if rebuilt { &new[i] } else { &old[i] };
                assert_eq!(
                    &ticked.fields[i].cells, expected,
                    "tick {tick}, team {team}"
                );
            }
        }
    }

    #[test]
    fn the_frame_is_reset_at_the_start_of_every_tick() {
        let mut frame = TickFrame::default();
        frame
            .events
            .push(BattleEvent::BarrierBroken { unit: UnitId(1) });
        frame.deaths.push(Death {
            victim: UnitId(1),
            killer: UnitId(2),
            by_death_throes: false,
            fall: false,
            max_hp: Fx::ZERO,
        });
        frame.intercepted.push(UnitId(3));
        frame.reset();
        assert!(frame.events.is_empty());
        assert!(frame.deaths.is_empty());
        assert!(frame.intercepted.is_empty());

        frame
            .events
            .push(BattleEvent::BarrierBroken { unit: UnitId(1) });
        frame.deaths.push(Death {
            victim: UnitId(1),
            killer: UnitId(2),
            by_death_throes: true,
            fall: false,
            max_hp: Fx::ZERO,
        });
        frame.intercepted.push(UnitId(3));
        // One side only: nothing the other steps do can add an event.
        let mut state = duel(one_side());
        step(&mut state, &mut frame);
        assert!(frame.events.is_empty());
        assert!(frame.deaths.is_empty());
        assert!(frame.intercepted.is_empty());
    }

    #[test]
    fn the_tick_leaves_the_grid_built_from_the_units_positions() {
        // One side only: with no enemy, no rule moves a unit.
        let mut state = duel(one_side());
        let mut frame = TickFrame::default();
        step(&mut state, &mut frame);
        let mut out = Vec::new();
        frame
            .grid
            .units_within(&state, point(200, 500), Fx::from_int(30), &mut out);
        assert_eq!(out, [0, 1]);
    }

    #[test]
    fn section_6_6_the_hook_is_called_once_for_each_part_in_the_ticks_order() {
        let mut state = duel(two_sides());
        let mut frame = TickFrame::default();
        for _ in 0..3 {
            let mut called = Vec::new();
            step_with(&mut state, &mut frame, |part| called.push(part));
            assert_eq!(called, TickPart::ALL);
        }
        // Also in the tick that ends the battle.
        let mut state = duel(one_side());
        let mut called = Vec::new();
        let status = step_with(&mut state, &mut frame, |part| called.push(part));
        assert_eq!(status, BattleStatus::Over);
        assert_eq!(called, TickPart::ALL);
    }

    #[test]
    fn section_6_6_step_and_the_hooked_step_give_the_same_state_and_events() {
        // A scenario with every kind and every tech, so every step has work.
        let scenario = crate::scenario::build("duel-2000").unwrap();
        let mut plain = scenario.state.clone();
        let mut hooked = scenario.state;
        let mut plain_frame = TickFrame::default();
        let mut hooked_frame = TickFrame::default();
        let mut calls = 0usize;
        let mut events = 0usize;
        for tick in 0..120 {
            let plain_status = step(&mut plain, &mut plain_frame);
            let hooked_status = step_with(&mut hooked, &mut hooked_frame, |_| calls += 1);
            assert_eq!(plain_status, hooked_status, "tick {tick}");
            assert_eq!(plain_frame.events, hooked_frame.events, "tick {tick}");
            assert_eq!(plain_frame.deaths, hooked_frame.deaths, "tick {tick}");
            assert_eq!(plain_frame.intercepted, hooked_frame.intercepted);
            assert_eq!(plain, hooked, "tick {tick}");
            events += plain_frame.events.len();
        }
        assert_eq!(calls, 120 * TickPart::ALL.len());
        assert!(events > 0, "the scenario fights within 120 ticks");
    }

    #[test]
    fn the_same_state_and_seed_give_the_same_bytes_tick_after_tick() {
        let run = || {
            let mut state = duel(two_sides());
            let mut frame = TickFrame::default();
            let mut bytes = Vec::new();
            for _ in 0..40 {
                step(&mut state, &mut frame);
            }
            crate::state::write_state_bytes(&state, &mut bytes);
            (state, bytes)
        };
        let (a, a_bytes) = run();
        let (b, b_bytes) = run();
        assert_eq!(a, b);
        assert_eq!(a_bytes, b_bytes);
        assert_eq!(a.tick, 40);
    }
}
