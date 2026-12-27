//! Tick step 7: projectiles in flight and barriers (SPECS.md rules R8.8 and
//! R8.9).

use super::delayed_blast::{count_down_delayed_blasts, leave_delayed_blast};
use super::status::roll_statuses;
use crate::attack::{
    Aimed, Area, Blow, Reached, deal_blow, deal_damage, dodges, give_variant_status,
    hit_enemies_around, make_counters, nearest_passing, roll_toxic_skin,
};
use crate::data::{Tech, rule_constants};
use crate::field::has_line_of_sight;
use crate::ground::leave_splash_ground;
use crate::num::{Fx, TeamId, UnitId, Vec2, dist_sq, len, raw_delta, step_towards, within};
use crate::state::{BattleEvent, BattleState, Projectile, TickFrame, UniformGrid, Unit};

/// What became of a projectile in one tick.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// It is still in flight.
    FliesOn,
    /// A wall, a barrier, a hit or the end of its flight removed it.
    Removed,
}

/// R8.8, "disc test and key": where a segment comes nearest to a disc's
/// centre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Approach {
    /// The point of the segment nearest to the centre.
    nearest: Vec2,
    /// The key that orders the units a segment touches: the smaller it is,
    /// the earlier the segment reaches the unit.
    key: i128,
}

/// One unit a projectile's segment touches (R8.8 step 3).
#[derive(Clone, Copy)]
struct Touched {
    /// The key of the disc test.
    key: i128,
    /// The unit's place in `state.units`; no unit is added during step 7.
    index: usize,
    /// c: the point of the segment nearest to the unit's centre.
    nearest: Vec2,
}

/// The lists step 7 fills again and again, kept for the whole step so that
/// their memory is reused from one projectile to the next.
#[derive(Default)]
struct Scratch {
    /// The living units near the segment of the projectile in hand: those
    /// whose hit disc it can touch.
    near: Vec<usize>,
    /// The living units whose barrier the segment can touch.
    shielding: Vec<usize>,
    /// The units its segment touches, in the order it reaches them.
    touched: Vec<Touched>,
    /// The living units inside a splash.
    in_splash: Vec<usize>,
}

/// Step 7, projectiles: every projectile, including those created in step 6,
/// moves and is tested against walls, barriers and units (R8.8, R8.9). Then
/// every delayed blast that existed before the step counts down, and goes
/// off at 0 (R8.8).
pub(crate) fn fly_projectiles(state: &mut BattleState, frame: &mut TickFrame) {
    // A blast created in this step is counted down from the next tick.
    let waiting = state.delayed_blasts.len();
    fly_every_projectile(state, frame);
    count_down_delayed_blasts(state, frame, waiting);
    // Then the grounds, those of this tick's step 6 included (R17.18).
    crate::ground::count_down_grounds(state);
    // Then the pending counters (R21.5).
    make_counters(state, frame);
}

/// Step 7 without the delayed blasts: the flight of every projectile.
fn fly_every_projectile(state: &mut BattleState, frame: &mut TickFrame) {
    if state.projectiles.is_empty() {
        return;
    }
    let reach = Reach::of(state);
    // The units that have a barrier now, in a grid of their own: a barrier
    // is far wider than a unit, and looking that far around every projectile
    // in the grid of all units would read a crowd to find a few. No barrier
    // appears or grows during the step, so no unit is missing from it. Its
    // positions are those of `frame.grid`: nothing moves or spawns between
    // the rebuild after step 3 and this step.
    let mut barriers = UniformGrid::default();
    if reach.barrier.is_some() {
        barriers.rebuild_with(state, Unit::has_barrier);
    }
    let mut scratch = Scratch::default();
    // The list is taken out of the state while its projectiles fly: nothing
    // in this step reads it there, and none is created. `retain_mut` visits
    // them in the list's order, ascending ID (R6.5), and keeps that order.
    let mut projectiles = std::mem::take(&mut state.projectiles);
    projectiles.retain_mut(|projectile| {
        fly(state, frame, &barriers, projectile, reach, &mut scratch) == Fate::FliesOn
    });
    state.projectiles = projectiles;
}

/// How far from a projectile's segment the centre of a unit it touches can
/// be in this step.
#[derive(Clone, Copy)]
struct Reach {
    /// The radius of the widest hit disc of any kind.
    body: Fx,
    /// The radius of the widest barrier a living unit has now, if any has
    /// one. Barriers only shrink or break during the step, so it stays an
    /// upper limit.
    barrier: Option<Fx>,
}

impl Reach {
    fn of(state: &BattleState) -> Reach {
        let body = state.widest_radius() + rule_constants().projectile_hit_margin;
        let barrier = state
            .units
            .iter()
            .filter(|unit| unit.has_barrier())
            .map(|unit| state.barrier_radius_of(unit))
            .max();
        Reach { body, barrier }
    }
}

/// R8.8, "each tick", for one projectile: the wall test, the barrier test,
/// the units its segment touches, and the move.
fn fly(
    state: &mut BattleState,
    frame: &mut TickFrame,
    barriers: &UniformGrid,
    projectile: &mut Projectile,
    reach: Reach,
    scratch: &mut Scratch,
) -> Fate {
    let Scratch {
        near,
        shielding,
        touched,
        in_splash,
    } = scratch;
    let a = projectile.pos;
    let speed = len(projectile.step.x, projectile.step.y);
    let distance = speed.min(projectile.travel_left);
    let b = if distance == speed {
        a + projectile.step
    } else {
        // The point at `distance` from a towards a + step (R6.14).
        a + step_towards(Vec2::ZERO, projectile.step, distance)
    };

    // 1. Wall: nothing is damaged.
    if !has_line_of_sight(&state.walls, a, b) {
        return Fate::Removed;
    }

    // Every unit whose barrier or hit disc the segment can touch has its
    // centre within the segment's length plus the widest such disc of a. One
    // arena unit more covers the rounding of the step's length and of the
    // nearest point. It only bounds the lookups: the disc test decides. Both
    // lists are made here, before anything is absorbed or hit.
    shielding.clear();
    if let Some(widest_barrier) = reach.barrier {
        barriers.units_within(state, a, speed + widest_barrier + Fx::ONE, shielding);
    }
    frame
        .grid
        .units_within(state, a, speed + reach.body + Fx::ONE, near);

    // 2. Barrier.
    if let Some((index, at)) =
        nearest_barrier_touched(state, projectile.team, a, b, shielding.iter().copied())
    {
        absorb(
            state,
            frame,
            projectile.attacker,
            projectile.damage,
            index,
            at,
        );
        return Fate::Removed;
    }

    // 3. Units, in the order the segment reaches them.
    collect_touched(state, projectile, a, b, near, touched);
    for unit in touched.iter() {
        if meet_unit(state, frame, projectile, unit, in_splash) == Fate::Removed {
            return Fate::Removed;
        }
    }

    // 4. Move on.
    projectile.pos = b;
    projectile.travel_left -= distance;
    if projectile.travel_left > Fx::ZERO {
        return Fate::FliesOn;
    }
    // Its flight is over: a splashing shot bursts where it ends, and nobody
    // dodges a burst.
    if projectile.splash_radius > Fx::ZERO {
        splash(state, frame, projectile, b, None, in_splash);
    }
    Fate::Removed
}

/// R8.8, "disc test and key": the point of the segment from `a` to `b`
/// nearest to `centre`, and its key.
fn approach(a: Vec2, b: Vec2, centre: Vec2) -> Approach {
    // The rule takes the dot products in `i64`, which holds them for every
    // coordinate the game reaches (R6.16). They are taken in `i128` here so
    // that no `Fx` values at all can overflow; wherever the `i64` value
    // exists, this is it.
    let (dx, dy) = raw_delta(a, b);
    let (wx, wy) = raw_delta(a, centre);
    let dd = dx * dx + dy * dy;
    let wd = wx * dx + wy * dy;
    if dd == 0 || wd <= 0 {
        return Approach { nearest: a, key: 0 };
    }
    if wd >= dd {
        return Approach {
            nearest: b,
            key: dd,
        };
    }
    // a + d x wd / dd, each coordinate truncated towards zero. The point lies
    // between a and b, so it fits an `Fx`.
    let along = |from: Fx, d: i128| {
        let raw = i128::from(from.raw()) + d * wd / dd;
        Fx::from_raw(i32::try_from(raw).unwrap_or(from.raw()))
    };
    Approach {
        nearest: Vec2 {
            x: along(a.x, dx),
            y: along(a.y, dy),
        },
        key: wd,
    }
}

/// R8.8, "disc test": whether the segment from `a` to `b` touches the disc
/// with `centre` and `radius`: its nearest point is within the radius of the
/// centre (R6.12). If it does, that point and the key.
fn touch(a: Vec2, b: Vec2, centre: Vec2, radius: Fx) -> Option<Approach> {
    let approach = approach(a, b, centre);
    within(approach.nearest, centre, radius).then_some(approach)
}

/// R8.8 step 2, and step 1 of an instant shot (R8.11): of the units of
/// `near` (places in `state.units`, in ascending ID order: the units that
/// may have a barrier in reach) that are enemies of `team` and have a
/// barrier whose disc the segment from `a` to `b` touches, the one nearest
/// to `a` (the lower ID on a tie): its place in `state.units`, and the point
/// of the segment nearest to it.
pub(crate) fn nearest_barrier_touched(
    state: &BattleState,
    team: TeamId,
    a: Vec2,
    b: Vec2,
    near: impl IntoIterator<Item = usize>,
) -> Option<(usize, Vec2)> {
    // `near` is in ascending ID order, so only a strictly nearer unit
    // replaces an earlier one.
    let shielded = near
        .into_iter()
        .map(|index| (index, &state.units[index]))
        .filter(|(_, unit)| unit.team != team && unit.has_barrier());
    nearest_passing(
        shielded,
        |(_, unit)| dist_sq(unit.pos, a),
        |(_, unit)| {
            let radius = state.barrier_radius_of(unit);
            touch(a, b, unit.pos, radius).map(|approach| approach.nearest)
        },
    )
    .map(|((index, _), at)| (index, at))
}

/// R8.9: the barrier of the unit at `index` absorbs, at `at`, a projectile
/// or an instant shot of `attacker` with the damage `damage`.
pub(crate) fn absorb(
    state: &mut BattleState,
    frame: &mut TickFrame,
    attacker: UnitId,
    damage: Fx,
    index: usize,
    at: Vec2,
) {
    let unit = &mut state.units[index];
    let barrier_unit = unit.id;
    // Armour does not apply, and the barrier stops at 0.
    let absorbed = damage.min(unit.barrier_hp);
    unit.barrier_hp -= absorbed;
    unit.damage_soaked = unit.damage_soaked.saturating_add(i64::from(absorbed.raw()));
    let broken = unit.barrier_hp <= Fx::ZERO;
    let reflects = state.unit_has_tech(&state.units[index], Tech::ReflectiveBarrier);

    frame.events.push(BattleEvent::BarrierHit {
        unit: barrier_unit,
        absorbed,
        pos: at,
    });
    if broken {
        frame
            .events
            .push(BattleEvent::BarrierBroken { unit: barrier_unit });
    }
    if reflects {
        // The attacker takes it only if alive, as R8.12 has it.
        let reflected = damage.scaled(rule_constants().reflective_barrier);
        deal_damage(
            state,
            frame,
            Blow::new(attacker, barrier_unit, reflected, true),
        );
    }
}

/// R8.8 step 3, the collection: fills `touched` with every living enemy unit
/// of `near` that is not intangible (R21.1), is not in the projectile's
/// `tested` list and whose hit disc
/// the segment touches, in ascending order of key, the lower ID first on a
/// tie.
fn collect_touched(
    state: &BattleState,
    projectile: &Projectile,
    a: Vec2,
    b: Vec2,
    near: &[usize],
    touched: &mut Vec<Touched>,
) {
    let margin = rule_constants().projectile_hit_margin;
    touched.clear();
    for &index in near {
        let unit = &state.units[index];
        if unit.team == projectile.team
            || unit.is_intangible()
            || projectile.tested.contains(&unit.id)
        {
            continue;
        }
        let radius = state.radius_of(unit) + margin;
        if let Some(approach) = touch(a, b, unit.pos, radius) {
            touched.push(Touched {
                key: approach.key,
                index,
                nearest: approach.nearest,
            });
        }
    }
    // Places in `state.units` ascend with the IDs.
    touched.sort_unstable_by_key(|unit| (unit.key, unit.index));
}

/// R8.8 step 3 for one unit the segment touches: the Scout's dodge, or the
/// hit with its splash, after which the projectile is used up unless it
/// pierces.
fn meet_unit(
    state: &mut BattleState,
    frame: &mut TickFrame,
    projectile: &mut Projectile,
    touched: &Touched,
    in_splash: &mut Vec<usize>,
) -> Fate {
    // The units were collected once, before any was handled (R8.8 step 3).
    // One that an earlier hit of this same tick has killed is still handled
    // as written: it rolls, or it is "hit", which removes no HP (R8.12) but
    // splashes and uses the projectile or its pierce up.
    let unit = &state.units[touched.index];
    let (victim, intangible) = (unit.id, unit.is_intangible());
    // But one that an earlier hit has made intangible is passed through:
    // nothing happens for it, and it is not added to `tested` (R21.1).
    if intangible {
        return Fate::FliesOn;
    }

    if dodges(state, frame, victim, Aimed::Projectile(projectile.id)) {
        projectile.tested.push(victim);
        return Fate::FliesOn;
    }

    let struck = strike(state, frame, blow_of(projectile, victim), projectile.slows);
    // Poison and Burn: the rolls of a hit, never of its splash (A152).
    roll_statuses(state, projectile, victim);
    // Toxic Skin's roll comes after the hit's own (R21.9).
    if struck {
        roll_toxic_skin(state, victim, projectile.attacker);
    }
    give_variant_status(state, projectile.attacker, victim, Reached::ByHit);
    if projectile.splash_radius > Fx::ZERO {
        // The unit that was hit is damaged once, not again by the splash.
        splash(
            state,
            frame,
            projectile,
            touched.nearest,
            Some(victim),
            in_splash,
        );
    }
    if projectile.pierce_left == 0 {
        // The unit is not added to `tested`: the list dies with the
        // projectile.
        return Fate::Removed;
    }
    // It passes through, keeping 7/10 of its damage each time (A147).
    projectile.pierce_left -= 1;
    projectile.damage = projectile
        .damage
        .scaled(rule_constants().pass_through_damage);
    projectile.tested.push(victim);
    Fate::FliesOn
}

/// The blow of a projectile on one unit: its damage from its attacker,
/// ignoring armour if the projectile pierces it. It strikes (R21.2).
fn blow_of(projectile: &Projectile, victim: UnitId) -> Blow {
    Blow::strike(
        victim,
        projectile.attacker,
        projectile.damage,
        projectile.armour_pierce,
    )
}

/// One unit takes a blow (R8.12) and, if `slows`, is slowed: also when
/// nothing was removed, but not if it died (R8.5), nor if the blow felled
/// it or made it intangible (R21.1). The hit and the splash of a projectile
/// and a delayed blast call it. The answer is whether the unit was struck
/// (R21.2): Toxic Skin's roll is then the caller's to make, after the
/// hit's own rolls (R21.9).
pub(super) fn strike(
    state: &mut BattleState,
    frame: &mut TickFrame,
    blow: Blow,
    slows: bool,
) -> bool {
    let dealt = deal_blow(state, frame, blow);
    if slows
        && let Some(unit) = state
            .unit_mut(blow.victim)
            .filter(|unit| unit.can_be_reached())
    {
        unit.slow_ticks = rule_constants().slow_ticks;
    }
    dealt.struck
}

/// The splash of a hit or of a burst: every living enemy within the
/// projectile's splash radius of `centre`, except `spared` (the unit the hit
/// has already damaged), takes its damage, in ID order. A pulse whose owner
/// has Aftershock leaves a delayed blast at `centre` (R8.8), and a pulse or
/// a shell whose owner holds its variant card a ground (R20.29, R20.30).
fn splash(
    state: &mut BattleState,
    frame: &mut TickFrame,
    projectile: &Projectile,
    centre: Vec2,
    spared: Option<UnitId>,
    in_splash: &mut Vec<usize>,
) {
    let area = Area {
        team: projectile.team,
        centre,
        radius: projectile.splash_radius,
    };
    hit_enemies_around(
        state,
        frame,
        area,
        spared,
        in_splash,
        |state, frame, victim| {
            if strike(state, frame, blow_of(projectile, victim), projectile.slows) {
                roll_toxic_skin(state, victim, projectile.attacker);
            }
            give_variant_status(state, projectile.attacker, victim, Reached::BySplash);
        },
    );
    // Aftershock: a pulse that lands its splash leaves a delayed blast there.
    leave_delayed_blast(state, projectile, centre);
    // Toxic Pulse and Incendiary Shells leave a ground there.
    leave_splash_ground(state, projectile, centre);
}

/// Builders only the tests of this folder need; the rest are in
/// [`crate::testing`].
#[cfg(test)]
pub(super) mod testing {
    use crate::data::{ProjectileKind, UnitKind, Wall};
    use crate::num::{Fx, ProjectileId, TeamId, UnitId, Vec2};
    use crate::state::{BattleEvent, BattleState, Projectile, Unit, effective_stats};

    /// [`crate::testing::unit`] with the barrier its kind starts with.
    pub(crate) fn unit(id: u32, kind: UnitKind, pos: Vec2) -> Unit {
        Unit {
            barrier_hp: effective_stats(kind, &[]).barrier_hp,
            ..crate::testing::unit(id, kind, pos)
        }
    }

    /// The same unit, dead: no HP and `alive` off, as R8.12 leaves it.
    pub(crate) fn dead(id: u32, kind: UnitKind, pos: Vec2) -> Unit {
        Unit {
            alive: false,
            hp: Fx::ZERO,
            ..unit(id, kind, pos)
        }
    }

    /// [`crate::testing::battle`] of `units` given in any order.
    pub(crate) fn battle(walls: Vec<Wall>, mut units: Vec<Unit>) -> BattleState {
        units.sort_by_key(|unit| unit.id);
        crate::testing::battle(walls, units)
    }

    /// A bullet of the unit `attacker` at `pos` that moves `step` a tick, may
    /// travel `travel` and does `damage`, with no splash and no techs.
    pub(crate) fn shot(
        id: u32,
        attacker: u32,
        pos: Vec2,
        step: Vec2,
        travel: i32,
        damage: i32,
    ) -> Projectile {
        let attacker = UnitId(attacker);
        Projectile {
            id: ProjectileId(id),
            team: TeamId(attacker.owner().0),
            attacker,
            kind: ProjectileKind::Bullet,
            pos,
            step,
            travel_left: Fx::from_int(travel),
            damage: Fx::from_int(damage),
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

    /// The `Hit` event of `removed` whole HP taken from `victim` by
    /// `attacker` at `pos`.
    pub(crate) fn hit(victim: u32, attacker: u32, removed: i32, pos: Vec2) -> BattleEvent {
        BattleEvent::Hit {
            victim: UnitId(victim),
            attacker: UnitId(attacker),
            removed: Fx::from_int(removed),
            pos,
        }
    }

    /// The `Died` event of `victim`, killed by `killer` at `pos`.
    pub(crate) fn died(victim: u32, killer: u32, pos: Vec2) -> BattleEvent {
        BattleEvent::Died {
            victim: UnitId(victim),
            killer: UnitId(killer),
            pos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{battle, dead, died, hit, shot, unit};
    use super::*;
    use crate::attack::create_projectile;
    use crate::data::{ProjectileKind, Tech, UnitKind};
    use crate::num::{ProjectileId, Rng, TeamId, UnitId};
    use crate::state::{BattleEvent, BattleStatus, Death, Unit, step};
    use crate::testing::{
        RAW_1, SLOT_1, frame_of, give_techs, of, point, raw_of, raw_point, wall, whole,
    };

    /// The unit of player 0 that fires, far from every scene.
    const GUN: u32 = 1;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    /// A Striker of player 0 at (100, 500), far from every scene, plus
    /// `more` units.
    fn scene(more: Vec<Unit>) -> BattleState {
        scene_with(UnitKind::Striker, more)
    }

    /// The same with a gun of `kind`.
    fn scene_with(kind: UnitKind, more: Vec<Unit>) -> BattleState {
        let mut units = vec![unit(GUN, kind, point(100, 500))];
        units.extend(more);
        battle(Vec::new(), units)
    }

    /// A bullet of 220 of the gun at (`x`, `y`) flying right at
    /// `speed` a tick, with far to travel.
    fn bullet(id: u32, x: i32, y: i32, speed: i32) -> Projectile {
        shot(id, GUN, point(x, y), point(speed, 0), 1_000, 220)
    }

    /// An Artillery shell without techs (450, splash 45) of the gun.
    fn shell(id: u32, x: i32, y: i32, speed: i32, travel: i32) -> Projectile {
        Projectile {
            kind: ProjectileKind::Rocket,
            splash_radius: whole(45),
            ..shot(id, GUN, point(x, y), point(speed, 0), travel, 450)
        }
    }

    fn run(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        fly_projectiles(state, &mut frame);
        frame
    }

    fn ids(state: &BattleState) -> Vec<u32> {
        state.projectiles.iter().map(|p| p.id.0).collect()
    }

    // ---- Flight ----

    #[test]
    fn example_9_a_bullet_that_meets_nothing_is_removed_on_its_25th_tick() {
        // A Striker fires at a target 150 away, which has since gone.
        let mut state = scene(Vec::new());
        let mut frame = frame_of(&state);
        create_projectile(
            &mut state,
            &mut frame,
            UnitId(GUN),
            point(250, 500),
            whole(220),
        );
        frame.events.clear();

        // 436,906 raw a tick; it may travel 165, which is 10,813,440 raw:
        // 24 whole steps and 327,696 more.
        for tick in 1..=24 {
            fly_projectiles(&mut state, &mut frame);
            assert_eq!(state.projectiles.len(), 1, "tick {tick}");
            let bullet = &state.projectiles[0];
            assert_eq!(
                bullet.pos,
                raw_point(100 * 65_536 + tick * 436_906, 500 * 65_536)
            );
            assert_eq!(bullet.travel_left.raw(), 10_813_440 - tick * 436_906);
            assert_eq!(bullet.step, raw_point(436_906, 0));
        }
        assert_eq!(state.projectiles[0].travel_left, Fx::from_raw(327_696));

        fly_projectiles(&mut state, &mut frame);

        assert!(state.projectiles.is_empty());
        assert!(frame.events.is_empty());
        assert!(frame.deaths.is_empty());
        // The ID is not given out again.
        assert_eq!(state.next_projectile_id, 2);
    }

    #[test]
    fn example_9_the_bullet_is_removed_after_165_and_no_further() {
        // A Chaff's hit disc is 5 + 3 wide. Standing at 273, 173 from the
        // gun's x = 100, it is touched exactly when the bullet has flown 165.
        let fire = |chaff_x: Fx| {
            let mut chaff = unit(FOE, UnitKind::Chaff, point(0, 500));
            chaff.pos.x = chaff_x;
            let mut state = scene(vec![chaff]);
            let mut frame = frame_of(&state);
            create_projectile(
                &mut state,
                &mut frame,
                UnitId(GUN),
                point(250, 500),
                whole(220),
            );
            for _ in 0..24 {
                fly_projectiles(&mut state, &mut frame);
            }
            assert!(of(&state, FOE).alive);
            assert_eq!(state.projectiles.len(), 1);
            fly_projectiles(&mut state, &mut frame);
            assert!(state.projectiles.is_empty());
            of(&state, FOE).alive
        };

        assert!(!fire(whole(273)));
        assert!(fire(whole(273) + RAW_1));
    }

    #[test]
    fn r8_8_the_last_tick_covers_only_the_travel_left_along_the_step() {
        // The step of a Striker's bullet fired at a point (30, 40) away:
        // (524,287, 699,050), of length 873,812 (rounded down). It may travel
        // 55, which is 3,604,480 raw: 4 whole steps and 109,232 more. The
        // last move is the step x 109,232 / 873,812, each part cut towards
        // zero: (65,539, 87,385).
        let mut state = scene(Vec::new());
        state.projectiles.push(shot(
            1,
            GUN,
            point(500, 500),
            raw_point(524_287, 699_050),
            55,
            220,
        ));
        let mut frame = frame_of(&state);

        for tick in 1..=4 {
            fly_projectiles(&mut state, &mut frame);
            let bullet = &state.projectiles[0];
            assert_eq!(
                bullet.pos,
                raw_point(500 * 65_536 + tick * 524_287, 500 * 65_536 + tick * 699_050)
            );
            assert_eq!(bullet.travel_left.raw(), 3_604_480 - tick * 873_812);
        }
        assert_eq!(state.projectiles[0].travel_left, Fx::from_raw(109_232));

        // A Sentinel (radius 20, so 23) that the last, short segment just
        // touches at its end, and that a whole step would have run through:
        // it stands 23 right of where the flight ends.
        let end = raw_point(
            500 * 65_536 + 4 * 524_287 + 65_539,
            500 * 65_536 + 4 * 699_050 + 87_385,
        );
        let mut at_end = state.clone();
        let mut sentinel = unit(FOE, UnitKind::Sentinel, end);
        sentinel.pos.x += whole(23);
        at_end.units.push(sentinel);
        let mut beyond = at_end.clone();
        beyond.units[1].pos.x += RAW_1;

        let frame = run(&mut at_end);
        assert!(at_end.projectiles.is_empty());
        assert_eq!(of(&at_end, FOE).hp, whole(2_200 - 160));
        assert_eq!(frame.events.len(), 1);

        let frame = run(&mut beyond);
        assert!(beyond.projectiles.is_empty());
        assert_eq!(of(&beyond, FOE).hp, whole(2_200));
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_8_a_projectile_is_not_held_inside_the_arena() {
        // The arena is 960 along x.
        let mut state = scene(Vec::new());
        state.projectiles.push(bullet(1, 950, 500, 20));
        state
            .projectiles
            .push(shot(2, GUN, point(5, 5), point(-20, -20), 1_000, 220));

        run(&mut state);

        assert_eq!(state.projectiles[0].pos, point(970, 500));
        assert_eq!(state.projectiles[1].pos, point(-15, -15));
        run(&mut state);
        assert_eq!(state.projectiles[0].pos, point(990, 500));
        assert_eq!(state.projectiles[1].pos, point(-35, -35));
    }

    #[test]
    fn r8_8_a_shot_that_may_travel_nothing_is_tested_where_it_stands_and_removed() {
        // Fired at the attacker's own position: it may travel 0.
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(506, 500))]);
        state.units[0].pos = point(500, 500);
        let mut frame = frame_of(&state);
        create_projectile(
            &mut state,
            &mut frame,
            UnitId(GUN),
            point(500, 500),
            whole(220),
        );
        assert_eq!(state.projectiles[0].travel_left, Fx::ZERO);

        fly_projectiles(&mut state, &mut frame);

        // The Chaff's hit disc (8) holds the point (500, 500).
        assert!(!of(&state, FOE).alive);
        assert!(state.projectiles.is_empty());

        // With nobody there it is removed all the same.
        let mut state = scene(Vec::new());
        let mut still = bullet(1, 500, 500, 20);
        still.travel_left = Fx::ZERO;
        state.projectiles.push(still);
        let frame = run(&mut state);
        assert!(state.projectiles.is_empty());
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r6_5_projectiles_fly_in_id_order_and_the_list_stays_in_id_order() {
        // Bullets 2 and 4 both reach the one Chaff (110 HP) this tick: 2
        // kills it and 4, finding nobody alive, flies on. 3 and 5 are
        // elsewhere.
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(610, 500))]);
        state.projectiles.push(bullet(2, 590, 500, 20));
        state.projectiles.push(bullet(3, 590, 700, 20));
        state.projectiles.push(bullet(4, 590, 502, 20));
        state.projectiles.push(bullet(5, 590, 800, 20));

        let frame = run(&mut state);

        assert_eq!(ids(&state), vec![3, 4, 5]);
        assert_eq!(state.projectiles[1].pos, point(610, 502));
        assert_eq!(
            frame.events,
            vec![
                hit(FOE, GUN, 110, point(610, 500)),
                died(FOE, GUN, point(610, 500)),
            ]
        );
    }

    #[test]
    fn step_7_changes_nothing_when_no_projectile_exists() {
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(610, 500))]);
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.events.is_empty());
    }

    // ---- Walls ----

    #[test]
    fn r8_8_a_wall_removes_a_projectile_and_nothing_is_damaged() {
        // The wall is x 590 to 610, y 450 to 550. A Chaff stands in front of
        // it and a Sentinel behind it; the segment from 560 to 620 touches
        // the Chaff, the wall and the Sentinel. The wall is tested first.
        let mut state = scene(vec![
            unit(FOE, UnitKind::Chaff, point(575, 500)),
            unit(FOE + 1, UnitKind::Sentinel, point(640, 500)),
        ]);
        state.walls.push(wall(point(600, 500), 10, 50));
        state.projectiles.push(bullet(1, 560, 500, 60));
        let units_before = state.units.clone();

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(state.units, units_before);
        assert!(frame.events.is_empty());
        assert!(frame.deaths.is_empty());
    }

    #[test]
    fn r8_8_a_projectile_flies_until_its_segment_touches_the_wall() {
        let mut state = scene(Vec::new());
        state.walls.push(wall(point(600, 500), 10, 50));
        state.projectiles.push(bullet(1, 540, 500, 20));

        // 540 to 560, then 560 to 580: clear of the wall grown by 3 (587).
        run(&mut state);
        run(&mut state);
        assert_eq!(state.projectiles[0].pos, point(580, 500));
        // 580 to 600 touches it.
        run(&mut state);
        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn r8_8_a_wall_is_grown_by_3_for_projectiles() {
        // The wall's top edge is y = 450, so grown by 3 it is 447.
        let pass = |y: Fx| {
            let mut state = scene(Vec::new());
            state.walls.push(wall(point(600, 500), 10, 50));
            let mut flying = bullet(1, 580, 0, 40);
            flying.pos.y = y;
            state.projectiles.push(flying);
            run(&mut state);
            !state.projectiles.is_empty()
        };

        assert!(!pass(whole(448)));
        assert!(!pass(whole(447)));
        assert!(pass(whole(447) - RAW_1));
        assert!(pass(whole(444)));
    }

    #[test]
    fn r8_8_a_shell_stopped_by_a_wall_does_not_burst() {
        // Its flight would end inside the wall, with a Chaff 10 away.
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![unit(FOE, UnitKind::Chaff, point(580, 510))],
        );
        state.walls.push(wall(point(600, 500), 10, 50));
        state.projectiles.push(shell(1, 570, 500, 20, 20));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).hp, whole(110));
        assert!(frame.events.is_empty());
    }

    // ---- Barriers ----

    /// A Shield of player 1 at (600, 500): barrier radius 80, 3,500 HP.
    fn shield() -> Unit {
        unit(FOE, UnitKind::Shield, point(600, 500))
    }

    #[test]
    fn r8_9_a_barrier_absorbs_a_projectile_whose_segment_touches_its_disc() {
        // The disc reaches x = 520. The segment 500 to 520 touches it there.
        let mut state = scene(vec![shield()]);
        state.projectiles.push(bullet(1, 500, 500, 20));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        let shield = of(&state, FOE);
        assert_eq!(shield.barrier_hp, whole(3_500 - 220));
        // The unit itself is unharmed, and what the barrier took counts as
        // soaked by it; nothing is added to the shooter's damage.
        assert_eq!(shield.hp, whole(1_300));
        assert_eq!(shield.damage_soaked, raw_of(220));
        assert_eq!(of(&state, GUN).damage_dealt, 0);
        assert_eq!(
            frame.events,
            vec![BattleEvent::BarrierHit {
                unit: UnitId(FOE),
                absorbed: whole(220),
                pos: point(520, 500),
            }]
        );
        assert!(frame.deaths.is_empty());
    }

    #[test]
    fn r8_9_a_segment_that_stops_short_of_the_disc_is_not_absorbed() {
        let mut state = scene(vec![shield()]);
        let mut flying = bullet(1, 500, 500, 20);
        flying.pos.x -= RAW_1;
        state.projectiles.push(flying);

        run(&mut state);
        assert_eq!(state.projectiles.len(), 1);
        assert_eq!(of(&state, FOE).barrier_hp, whole(3_500));

        run(&mut state);
        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).barrier_hp, whole(3_280));
    }

    #[test]
    fn r8_9_armour_does_not_apply_to_a_barrier() {
        // A Shield's armour is 40; a Chaff-sized shot of 30 still costs 30.
        let mut state = scene(vec![shield()]);
        state
            .projectiles
            .push(shot(1, GUN, point(500, 500), point(20, 0), 1_000, 30));

        run(&mut state);

        assert_eq!(of(&state, FOE).barrier_hp, whole(3_470));
        assert_eq!(of(&state, FOE).damage_soaked, raw_of(30));
    }

    #[test]
    fn r8_9_a_barrier_shields_the_units_inside_it_and_those_in_front_of_it() {
        // A Chaff inside the disc and one just outside it, both on the
        // bullet's path. The segment 495 to 525 touches the outer Chaff
        // first, but the barrier test comes before the units.
        let mut state = scene(vec![
            shield(),
            unit(FOE + 1, UnitKind::Chaff, point(505, 500)),
            unit(FOE + 2, UnitKind::Chaff, point(523, 500)),
        ]);
        state.projectiles.push(bullet(1, 495, 500, 30));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE + 1).hp, whole(110));
        assert_eq!(of(&state, FOE + 2).hp, whole(110));
        assert_eq!(of(&state, FOE).barrier_hp, whole(3_280));
        assert_eq!(frame.events.len(), 1);
    }

    #[test]
    fn r8_9_a_barrier_stops_at_0_and_then_absorbs_nothing_more() {
        let mut state = scene(vec![shield()]);
        state.units[1].barrier_hp = whole(100);
        state.projectiles.push(bullet(1, 500, 500, 20));
        state.projectiles.push(bullet(2, 500, 500, 20));

        let frame = run(&mut state);

        // Bullet 1 takes the last 100; bullet 2 finds no barrier and flies
        // on.
        let shield = of(&state, FOE);
        assert_eq!(shield.barrier_hp, Fx::ZERO);
        assert_eq!(shield.damage_soaked, raw_of(100));
        assert!(!shield.has_barrier());
        assert_eq!(ids(&state), vec![2]);
        assert_eq!(state.projectiles[0].pos, point(520, 500));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::BarrierHit {
                    unit: UnitId(FOE),
                    absorbed: whole(100),
                    pos: point(520, 500),
                },
                BattleEvent::BarrierBroken { unit: UnitId(FOE) },
            ]
        );

        // Later it reaches the Shield itself (radius 15 + 3 at 600): the
        // segments end at 540, 560, 580 and then 600.
        for _ in 0..3 {
            run(&mut state);
            assert_eq!(of(&state, FOE).hp, whole(1_300));
        }
        run(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(1_300 - 180));
        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn r8_9_a_barrier_that_takes_exactly_its_hp_is_broken() {
        let mut state = scene(vec![shield()]);
        state.units[1].barrier_hp = whole(220);
        state.projectiles.push(bullet(1, 500, 500, 20));

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).barrier_hp, Fx::ZERO);
        assert_eq!(
            frame.events[1],
            BattleEvent::BarrierBroken { unit: UnitId(FOE) }
        );
    }

    #[test]
    fn r8_9_only_an_enemys_living_barrier_absorbs() {
        // The gun's own team's Shield: the bullet passes through its disc.
        let mut own = scene(vec![unit(2, UnitKind::Shield, point(600, 500))]);
        own.projectiles.push(bullet(1, 500, 500, 20));
        run(&mut own);
        assert_eq!(ids(&own), vec![1]);
        assert_eq!(of(&own, 2).barrier_hp, whole(3_500));

        // A dead Shield has no barrier, whatever its barrier HP says.
        let mut gone = scene(vec![shield()]);
        gone.units[1].alive = false;
        gone.projectiles.push(bullet(1, 500, 500, 20));
        run(&mut gone);
        assert_eq!(ids(&gone), vec![1]);
        assert_eq!(of(&gone, FOE).barrier_hp, whole(3_500));
    }

    #[test]
    fn r8_9_of_two_barriers_touched_the_one_whose_unit_is_nearest_absorbs() {
        // From a = (500, 500): the first Shield is 100 away, the second
        // about 84.9; the segment to (520, 500) touches both discs. The
        // nearer one absorbs, though its ID is the higher.
        let mut state = scene(vec![
            shield(),
            unit(FOE + 1, UnitKind::Shield, point(560, 440)),
        ]);
        state.projectiles.push(bullet(1, 500, 500, 20));

        run(&mut state);

        assert_eq!(of(&state, FOE).barrier_hp, whole(3_500));
        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(3_280));
    }

    #[test]
    fn r6_5_of_two_barriers_equally_near_the_lower_id_absorbs() {
        let mut state = scene(vec![
            unit(FOE, UnitKind::Shield, point(560, 550)),
            unit(FOE + 1, UnitKind::Shield, point(560, 450)),
        ]);
        state.projectiles.push(bullet(1, 500, 500, 20));

        run(&mut state);

        assert_eq!(of(&state, FOE).barrier_hp, whole(3_280));
        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(3_500));
    }

    #[test]
    fn r8_9_a_projectile_fired_from_inside_an_enemy_barrier_is_absorbed_on_its_first_tick() {
        // The gun stands 50 from the Shield and fires away from it.
        let mut state = scene(vec![shield()]);
        state.units[0].pos = point(650, 500);
        let mut frame = frame_of(&state);
        create_projectile(
            &mut state,
            &mut frame,
            UnitId(GUN),
            point(850, 500),
            whole(220),
        );
        frame.events.clear();

        fly_projectiles(&mut state, &mut frame);

        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).barrier_hp, whole(3_280));
        assert_eq!(
            frame.events,
            vec![BattleEvent::BarrierHit {
                unit: UnitId(FOE),
                absorbed: whole(220),
                pos: point(650, 500),
            }]
        );
    }

    #[test]
    fn r8_9_the_barrier_radius_is_the_effective_one() {
        // With Expand Barrier the disc is 110 wide and reaches x = 490.
        let fly_to_490 = |bought: &[Tech]| {
            let mut state = scene(vec![shield()]);
            give_techs(&mut state, 1, UnitKind::Shield, bought);
            state.projectiles.push(bullet(1, 470, 500, 20));
            run(&mut state);
            of(&state, FOE).barrier_hp
        };

        assert_eq!(fly_to_490(&[]), whole(3_500));
        assert_eq!(fly_to_490(&[Tech::ExpandBarrier]), whole(3_280));
    }

    #[test]
    fn r8_9_a_sentinel_with_the_barrier_tech_has_a_barrier_of_radius_40() {
        let mut state = scene(vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::Barrier]);
        state.units[1].barrier_hp = whole(1_500);
        state.projectiles.push(bullet(1, 520, 500, 20));

        // 520 to 540: short of the disc, which reaches 560.
        run(&mut state);
        assert_eq!(of(&state, FOE).barrier_hp, whole(1_500));
        // 540 to 560: touches it.
        run(&mut state);
        assert_eq!(of(&state, FOE).barrier_hp, whole(1_280));
        assert_eq!(of(&state, FOE).hp, whole(2_200));
        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn r8_9_a_shell_absorbed_by_a_barrier_does_not_burst() {
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![shield(), unit(FOE + 1, UnitKind::Chaff, point(525, 510))],
        );
        state.projectiles.push(shell(1, 500, 500, 20, 20));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).barrier_hp, whole(3_050));
        assert_eq!(of(&state, FOE + 1).hp, whole(110));
        assert_eq!(frame.events.len(), 1);
    }

    #[test]
    fn r8_9_reflective_barrier_returns_3_20_of_the_damage_ignoring_armour() {
        // A Dragoon (900 HP, armour 35) fires 180: 27 comes back.
        let mut state = scene_with(UnitKind::Dragoon, vec![shield()]);
        give_techs(&mut state, 1, UnitKind::Shield, &[Tech::ReflectiveBarrier]);
        state
            .projectiles
            .push(shot(1, GUN, point(500, 500), point(20, 0), 1_000, 180));

        let frame = run(&mut state);

        let dragoon = of(&state, GUN);
        assert_eq!(dragoon.hp, whole(900 - 27));
        assert_eq!(dragoon.damage_soaked, raw_of(27));
        assert_eq!(dragoon.damage_dealt, 0);
        let shield = of(&state, FOE);
        assert_eq!(shield.barrier_hp, whole(3_500 - 180));
        assert_eq!(shield.damage_dealt, raw_of(27));
        assert_eq!(shield.damage_soaked, raw_of(180));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::BarrierHit {
                    unit: UnitId(FOE),
                    absorbed: whole(180),
                    pos: point(520, 500),
                },
                hit(GUN, FOE, 27, point(100, 500)),
            ]
        );
    }

    #[test]
    fn r6_10_the_reflected_damage_is_the_projectiles_damage_times_3_over_20_cut() {
        // A Ranger with High-Caliber deals 230, raw 15,073,280 (example
        // 6): x 3/20 is 2,260,992 exactly; a damage that does not divide,
        // raw 15,073,281, gives 2,260,992.15, cut to 2,260,992.
        let mut state = scene_with(UnitKind::Ranger, vec![shield()]);
        give_techs(&mut state, 1, UnitKind::Shield, &[Tech::ReflectiveBarrier]);
        let mut beam = bullet(1, 500, 500, 20);
        beam.damage = Fx::from_raw(15_073_281);
        state.projectiles.push(beam);

        run(&mut state);

        assert_eq!(of(&state, GUN).hp, whole(850) - Fx::from_raw(2_260_992));
    }

    #[test]
    fn r8_9_the_reflection_is_of_the_projectiles_damage_not_of_what_was_absorbed() {
        let mut state = scene(vec![shield()]);
        give_techs(&mut state, 1, UnitKind::Shield, &[Tech::ReflectiveBarrier]);
        state.units[1].barrier_hp = whole(100);
        state.projectiles.push(bullet(1, 500, 500, 20));

        let frame = run(&mut state);

        // 220 x 3/20 = 33, though the barrier had only 100 left.
        assert_eq!(of(&state, GUN).hp, whole(600 - 33));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::BarrierHit {
                    unit: UnitId(FOE),
                    absorbed: whole(100),
                    pos: point(520, 500),
                },
                BattleEvent::BarrierBroken { unit: UnitId(FOE) },
                hit(GUN, FOE, 33, point(100, 500)),
            ]
        );
    }

    #[test]
    fn r8_9_without_the_tech_or_with_a_dead_attacker_nothing_is_reflected() {
        let mut plain = scene(vec![shield()]);
        plain.projectiles.push(bullet(1, 500, 500, 20));
        let frame = run(&mut plain);
        assert_eq!(of(&plain, GUN).hp, whole(600));
        assert_eq!(frame.events.len(), 1);

        // The tech is the barrier unit's owner's, not the shooter's.
        let mut shooters = scene(vec![shield()]);
        give_techs(
            &mut shooters,
            0,
            UnitKind::Shield,
            &[Tech::ReflectiveBarrier],
        );
        shooters.projectiles.push(bullet(1, 500, 500, 20));
        run(&mut shooters);
        assert_eq!(of(&shooters, GUN).hp, whole(600));

        let mut gone = scene(vec![shield()]);
        give_techs(&mut gone, 1, UnitKind::Shield, &[Tech::ReflectiveBarrier]);
        gone.units[0].alive = false;
        gone.projectiles.push(bullet(1, 500, 500, 20));
        let before = of(&gone, GUN);
        let frame = run(&mut gone);
        assert_eq!(of(&gone, GUN), before);
        assert_eq!(of(&gone, FOE).damage_dealt, 0);
        assert_eq!(frame.events.len(), 1);
        assert!(frame.deaths.is_empty());
    }

    #[test]
    fn r8_9_a_reflection_can_kill_and_the_barrier_unit_gets_the_kill() {
        let mut state = scene(vec![shield()]);
        give_techs(&mut state, 1, UnitKind::Shield, &[Tech::ReflectiveBarrier]);
        state.units[0].hp = whole(20);
        state.projectiles.push(bullet(1, 500, 500, 20));

        let frame = run(&mut state);

        assert!(!of(&state, GUN).alive);
        assert_eq!(of(&state, FOE).kills, 1);
        assert_eq!(of(&state, FOE).damage_dealt, raw_of(20));
        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(GUN),
                killer: UnitId(FOE),
                fall: false,
                max_hp: Fx::from_int(600),
            }]
        );
    }

    // ---- Units ----

    #[test]
    fn r8_8_a_projectile_hits_an_enemy_unit_its_segment_touches_and_is_removed() {
        // A Striker's bullet (220) and a Sentinel (armour 60).
        let mut state = scene(vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        state.projectiles.push(bullet(1, 560, 500, 20));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        let sentinel = of(&state, FOE);
        assert_eq!(sentinel.hp, whole(2_040));
        assert_eq!(sentinel.damage_soaked, raw_of(160));
        assert_eq!(sentinel.slow_ticks, 0);
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(160));
        assert_eq!(frame.events, vec![hit(FOE, GUN, 160, point(600, 500))]);
        assert!(frame.deaths.is_empty());
    }

    #[test]
    fn r8_8_the_hit_disc_is_the_units_radius_plus_3() {
        // A Chaff (radius 5) at (600, 500); the bullet flies past it along
        // a line 8 below its centre, then along one raw 1 further.
        let pass = |kind: UnitKind, offset: Fx| {
            let mut state = scene(vec![unit(FOE, kind, point(600, 500))]);
            let mut flying = bullet(1, 590, 500, 20);
            flying.pos.y += offset;
            state.projectiles.push(flying);
            run(&mut state);
            !state.projectiles.is_empty()
        };

        assert!(!pass(UnitKind::Chaff, whole(8)));
        assert!(pass(UnitKind::Chaff, whole(8) + RAW_1));
        // A Sentinel's radius is 20.
        assert!(!pass(UnitKind::Sentinel, whole(23)));
        assert!(pass(UnitKind::Sentinel, whole(23) + RAW_1));
    }

    #[test]
    fn r8_8_a_projectile_hits_only_living_enemies() {
        // An ally of the gun and a dead enemy stand on the path.
        let mut state = scene(vec![
            unit(2, UnitKind::Chaff, point(600, 500)),
            dead(FOE, UnitKind::Chaff, point(605, 500)),
        ]);
        state.projectiles.push(bullet(1, 590, 500, 20));
        let units_before = state.units.clone();

        let frame = run(&mut state);

        assert_eq!(state.units, units_before);
        assert_eq!(state.projectiles[0].pos, point(610, 500));
        assert!(state.projectiles[0].tested.is_empty());
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_8_enemies_are_units_of_another_team_whoever_owns_them() {
        // Player 1's unit on the gun's team is not hit.
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(600, 500))]);
        state.units[1].team = TeamId(0);
        state.projectiles.push(bullet(1, 590, 500, 20));

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(110));
        assert_eq!(state.projectiles.len(), 1);

        // The projectile's team is what counts, not its attacker's now.
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(600, 500))]);
        let mut turned = bullet(1, 590, 500, 20);
        turned.team = TeamId(1);
        state.projectiles.push(turned);
        run(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(110));
    }

    #[test]
    fn r8_8_of_the_units_touched_the_one_the_segment_reaches_first_is_hit() {
        // The segment 590 to 650 touches both Chaff; the nearer one has the
        // higher ID.
        let mut state = scene(vec![
            unit(FOE, UnitKind::Chaff, point(640, 500)),
            unit(FOE + 1, UnitKind::Chaff, point(610, 500)),
        ]);
        state.projectiles.push(bullet(1, 590, 500, 60));

        let frame = run(&mut state);

        assert!(of(&state, FOE).alive);
        assert!(!of(&state, FOE + 1).alive);
        assert!(state.projectiles.is_empty());
        assert_eq!(frame.events.len(), 2);
    }

    #[test]
    fn r6_5_of_two_units_reached_together_the_lower_id_is_hit() {
        // Mirror images about the path: the same key.
        let mut state = scene(vec![
            unit(FOE, UnitKind::Chaff, point(620, 505)),
            unit(FOE + 1, UnitKind::Chaff, point(620, 495)),
        ]);
        state.projectiles.push(bullet(1, 590, 500, 60));

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert!(of(&state, FOE + 1).alive);

        // Both hold the start of the segment in their discs: key 0 for both.
        let mut state = scene(vec![
            unit(FOE, UnitKind::Chaff, point(588, 505)),
            unit(FOE + 1, UnitKind::Chaff, point(586, 500)),
        ]);
        state.projectiles.push(bullet(1, 590, 500, 60));
        run(&mut state);
        assert!(!of(&state, FOE).alive);
        assert!(of(&state, FOE + 1).alive);
    }

    #[test]
    fn r8_8_armour_pierce_ignores_armour() {
        // Example 1: a Sniper with Armour Pierce hits a Sentinel: 800.
        let mut state = scene_with(
            UnitKind::Sniper,
            vec![unit(FOE, UnitKind::Sentinel, point(600, 500))],
        );
        let mut beam = shot(1, GUN, point(560, 500), point(20, 0), 1_000, 800);
        beam.armour_pierce = true;
        state.projectiles.push(beam);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(1_400));
    }

    #[test]
    fn r8_8_the_dead_attacker_of_a_projectile_still_gets_the_credit() {
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(600, 500))]);
        state.units[0].alive = false;
        state.projectiles.push(bullet(1, 590, 500, 20));

        let frame = run(&mut state);

        let gun = of(&state, GUN);
        assert_eq!(gun.damage_dealt, raw_of(110));
        assert_eq!(gun.kills, 1);
        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(FOE),
                killer: UnitId(GUN),
                fall: false,
                max_hp: Fx::from_int(110),
            }]
        );
        assert_eq!(
            frame.events,
            vec![
                hit(FOE, GUN, 110, point(600, 500)),
                died(FOE, GUN, point(600, 500)),
            ]
        );
    }

    // ---- Slow Shells ----

    #[test]
    fn r8_5_a_slowing_projectile_slows_the_unit_it_hits_also_when_armour_leaves_only_1() {
        // 30 against a Sentinel's armour of 60 removes 1 (A127).
        let mut state = scene(vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        let mut slowing = shot(1, GUN, point(560, 500), point(20, 0), 1_000, 30);
        slowing.slows = true;
        state.projectiles.push(slowing);

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(2_199));
        assert_eq!(of(&state, FOE).slow_ticks, 60);
        assert_eq!(frame.events, vec![hit(FOE, GUN, 1, point(600, 500))]);
    }

    #[test]
    fn r8_5_slow_is_set_to_60_and_does_not_add_up() {
        for already in [20, 60] {
            let mut state = scene(vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
            state.units[1].slow_ticks = already;
            let mut slowing = bullet(1, 560, 500, 20);
            slowing.slows = true;
            state.projectiles.push(slowing);

            run(&mut state);

            assert_eq!(of(&state, FOE).slow_ticks, 60);
        }
    }

    #[test]
    fn r8_5_a_unit_the_projectile_kills_is_not_slowed() {
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(600, 500))]);
        let mut slowing = bullet(1, 590, 500, 20);
        slowing.slows = true;
        state.projectiles.push(slowing);

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, FOE).slow_ticks, 0);
    }

    // ---- Splash ----

    /// Example 10's scene: an Artillery's shell flies from (580, 500) to
    /// (600, 500) and there touches the Chaff at (605, 500), so the impact
    /// point is (600, 500). Five more enemy Chaff stand within 45 of it.
    fn six_chaff() -> BattleState {
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![
                unit(FOE, UnitKind::Chaff, point(645, 500)),
                unit(FOE + 1, UnitKind::Chaff, point(600, 455)),
                unit(FOE + 2, UnitKind::Chaff, point(605, 500)),
                unit(FOE + 3, UnitKind::Chaff, point(600, 545)),
                unit(FOE + 4, UnitKind::Chaff, point(630, 530)),
                unit(FOE + 5, UnitKind::Chaff, point(555, 500)),
            ],
        );
        state.projectiles.push(shell(1, 580, 500, 20, 1_000));
        state
    }

    #[test]
    fn example_10_a_shell_that_hits_a_chaff_kills_it_and_the_five_within_45() {
        let mut state = six_chaff();

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        for id in FOE..=FOE + 5 {
            let chaff = of(&state, id);
            assert!(!chaff.alive, "{id:#x}");
            assert_eq!(chaff.hp, Fx::ZERO);
            // Each took the shell once: all of its 110 HP, no more.
            assert_eq!(chaff.damage_soaked, raw_of(110));
        }
        let gun = of(&state, GUN);
        assert_eq!(gun.kills, 6);
        assert_eq!(gun.damage_dealt, raw_of(660));

        // The Chaff that was hit comes first, then the splash in ID order.
        let at = |id: u32| of(&state, id).pos;
        let mut expected = vec![
            hit(FOE + 2, GUN, 110, at(FOE + 2)),
            died(FOE + 2, GUN, at(FOE + 2)),
            BattleEvent::Splash {
                pos: point(600, 500),
                radius: whole(45),
            },
        ];
        for id in [FOE, FOE + 1, FOE + 3, FOE + 4, FOE + 5] {
            expected.push(hit(id, GUN, 110, at(id)));
            expected.push(died(id, GUN, at(id)));
        }
        assert_eq!(frame.events, expected);
        let order: Vec<u32> = frame.deaths.iter().map(|death| death.victim.0).collect();
        assert_eq!(
            order,
            vec![FOE + 2, FOE, FOE + 1, FOE + 3, FOE + 4, FOE + 5]
        );
        assert!(frame.deaths.iter().all(|death| death.killer == UnitId(GUN)));
    }

    #[test]
    fn example_10_all_six_take_450_and_the_one_hit_takes_it_once() {
        // The same scene with Sentinels in the Chaff's places would touch
        // the path, so here the six are given 1,000 HP instead: each loses
        // 450, the one that was hit too.
        let mut state = six_chaff();
        for chaff in &mut state.units[1..] {
            chaff.hp = whole(1_000);
        }

        let frame = run(&mut state);

        for id in FOE..=FOE + 5 {
            assert_eq!(of(&state, id).hp, whole(550), "{id:#x}");
        }
        let hits = frame
            .events
            .iter()
            .filter(|event| matches!(event, BattleEvent::Hit { .. }))
            .count();
        assert_eq!(hits, 6);
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(6 * 450));
    }

    #[test]
    fn r8_8_the_splash_reaches_45_from_the_impact_point_not_from_the_unit_hit() {
        // The impact point is (600, 500); the Chaff hit stands at (605,
        // 500). One Chaff is 45 from the point and 50 from the Chaff hit;
        // one is raw 1 beyond 45 from the point, though within 45 of the
        // Chaff hit.
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![
                unit(FOE, UnitKind::Chaff, point(605, 500)),
                unit(FOE + 1, UnitKind::Chaff, point(555, 500)),
                unit(FOE + 2, UnitKind::Chaff, point(645, 500)),
            ],
        );
        state.units[3].pos.x += RAW_1;
        state.projectiles.push(shell(1, 580, 500, 20, 1_000));

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert!(!of(&state, FOE + 1).alive);
        assert!(of(&state, FOE + 2).alive);
    }

    #[test]
    fn r8_8_the_splash_spares_allies_and_the_dead() {
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![
                unit(2, UnitKind::Chaff, point(600, 520)),
                unit(FOE, UnitKind::Chaff, point(605, 500)),
                dead(FOE + 1, UnitKind::Chaff, point(600, 480)),
            ],
        );
        state.projectiles.push(shell(1, 580, 500, 20, 1_000));
        let corpse = of(&state, FOE + 1);

        let frame = run(&mut state);

        assert_eq!(of(&state, 2).hp, whole(110));
        assert_eq!(of(&state, FOE + 1), corpse);
        assert_eq!(frame.deaths.len(), 1);
    }

    #[test]
    fn r8_8_armour_armour_pierce_and_slow_apply_to_the_splash_as_to_the_hit() {
        // A Chaff is hit; a Sentinel (armour 60) 30 from the impact point is
        // splashed.
        let splashed = |change: fn(&mut Projectile)| {
            let mut state = scene_with(
                UnitKind::Artillery,
                vec![
                    unit(FOE, UnitKind::Chaff, point(605, 500)),
                    unit(FOE + 1, UnitKind::Sentinel, point(600, 530)),
                ],
            );
            let mut flying = shell(1, 580, 500, 20, 1_000);
            change(&mut flying);
            state.projectiles.push(flying);
            run(&mut state);
            of(&state, FOE + 1)
        };

        let plain = splashed(|_| {});
        assert_eq!(plain.hp, whole(2_200 - 390));
        assert_eq!(plain.slow_ticks, 0);

        let pierced = splashed(|shell| shell.armour_pierce = true);
        assert_eq!(pierced.hp, whole(2_200 - 450));

        let slowed = splashed(|shell| shell.slows = true);
        assert_eq!(slowed.hp, whole(2_200 - 390));
        assert_eq!(slowed.slow_ticks, 60);
    }

    #[test]
    fn r8_8_a_shot_without_splash_damages_only_the_unit_it_hits() {
        let mut state = scene(vec![
            unit(FOE, UnitKind::Chaff, point(605, 500)),
            unit(FOE + 1, UnitKind::Chaff, point(600, 520)),
        ]);
        state.projectiles.push(bullet(1, 580, 500, 20));

        let frame = run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, FOE + 1).hp, whole(110));
        assert_eq!(frame.events.len(), 2);
    }

    // ---- The end of a flight ----

    /// A shell that ends its flight at (600, 500) having touched nobody: a
    /// Sentinel exactly 45 away, a Striker 40 away, and a Chaff raw 1 beyond
    /// 45.
    fn burst_scene() -> BattleState {
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![
                unit(2, UnitKind::Chaff, point(600, 510)),
                unit(FOE, UnitKind::Sentinel, point(645, 500)),
                unit(FOE + 1, UnitKind::Striker, point(600, 540)),
                unit(FOE + 2, UnitKind::Chaff, point(600, 455)),
            ],
        );
        state.units[4].pos.y -= RAW_1;
        state.projectiles.push(shell(1, 590, 500, 20, 10));
        state
    }

    #[test]
    fn example_10_a_shell_that_ends_its_flight_bursts_there() {
        let mut state = burst_scene();

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        // Every enemy within 45 of that point takes 450, less its armour.
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 390));
        assert_eq!(of(&state, FOE + 1).hp, whole(600 - 450));
        assert_eq!(of(&state, FOE + 2).hp, whole(110));
        assert_eq!(of(&state, 2).hp, whole(110));
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(840));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Splash {
                    pos: point(600, 500),
                    radius: whole(45),
                },
                hit(FOE, GUN, 390, point(645, 500)),
                hit(FOE + 1, GUN, 450, point(600, 540)),
            ]
        );
    }

    #[test]
    fn r8_8_armour_pierce_and_slow_apply_to_a_burst_as_to_a_hit() {
        let mut state = burst_scene();
        state.projectiles[0].armour_pierce = true;
        state.projectiles[0].slows = true;

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(2_200 - 450));
        assert_eq!(of(&state, FOE).slow_ticks, 60);
        assert_eq!(of(&state, FOE + 1).slow_ticks, 60);
        assert_eq!(of(&state, FOE + 2).slow_ticks, 0);
    }

    #[test]
    fn r8_8_a_burst_that_reaches_nobody_is_still_shown() {
        let mut state = scene_with(UnitKind::Artillery, Vec::new());
        state.projectiles.push(shell(1, 590, 500, 20, 10));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(
            frame.events,
            vec![BattleEvent::Splash {
                pos: point(600, 500),
                radius: whole(45),
            }]
        );
    }

    #[test]
    fn r8_8_a_shell_still_in_flight_does_not_burst() {
        // A Chaff 20 beside the path is never touched (its disc is 8).
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![unit(FOE, UnitKind::Chaff, point(600, 520))],
        );
        state.projectiles.push(shell(1, 590, 500, 20, 1_000));

        let frame = run(&mut state);

        assert_eq!(ids(&state), vec![1]);
        assert_eq!(of(&state, FOE).hp, whole(110));
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_8_a_shot_without_splash_that_hits_nothing_does_nothing() {
        let mut state = scene(vec![unit(FOE, UnitKind::Chaff, point(600, 520))]);
        let mut spent = bullet(1, 590, 500, 20);
        spent.travel_left = whole(10);
        state.projectiles.push(spent);
        let units_before = state.units.clone();

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(state.units, units_before);
        assert!(frame.events.is_empty());
    }

    // ---- Pierce ----

    #[test]
    fn example_11_a_rangers_shot_passes_through_one_unit_at_seven_tenths_and_stops() {
        // A Ranger (185) fires along a row of enemy Strikers (600 HP, no
        // armour) 50, 100 and 150 away.
        let (state, frame, ticks) = ranger_fires_along_a_row(&[], 3);

        // The first takes 185, the second 185 x 7/10 = 129.5 (raw
        // 8,486,912); the third is not touched.
        assert_eq!(of(&state, FOE).hp, whole(415));
        assert_eq!(
            of(&state, FOE + 1).hp,
            Fx::from_raw(600 * 65_536 - 8_486_912)
        );
        assert_eq!(of(&state, FOE + 2).hp, whole(600));
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(185) + 8_486_912);
        assert_eq!(
            frame.events,
            vec![
                hit(FOE, GUN, 185, point(150, 500)),
                BattleEvent::Hit {
                    victim: UnitId(FOE + 1),
                    attacker: UnitId(GUN),
                    removed: Fx::from_raw(8_486_912),
                    pos: point(200, 500),
                },
            ]
        );
        // The laser moves 8.33 a tick and the second Striker's disc starts
        // at 187, 87 from the gun: it is reached on the 11th tick, long
        // before the shot's 330 are flown.
        assert_eq!(ticks, 11);
    }

    #[test]
    fn example_11_with_pierce_it_passes_through_three_units_each_time_at_seven_tenths() {
        // Five Strikers 50 to 250 away. Each R6.10 ratio is truncated:
        // 185, 129.5, then raw 5,940,838 (about 90.65) and raw 4,158,586
        // (about 63.455); the fifth is not touched.
        let (state, frame, ticks) = ranger_fires_along_a_row(&[Tech::Pierce], 5);

        let removed = [12_124_160, 8_486_912, 5_940_838, 4_158_586];
        for (n, raw) in (0..).zip(removed) {
            assert_eq!(
                of(&state, FOE + n).hp,
                Fx::from_raw(600 * 65_536 - raw),
                "Striker {n}"
            );
        }
        assert_eq!(of(&state, FOE + 4).hp, whole(600));
        let total: i64 = removed.iter().map(|&raw| i64::from(raw)).sum();
        assert_eq!(of(&state, GUN).damage_dealt, total);
        assert_eq!(frame.events.len(), 4);
        // The fourth Striker's disc starts at 287, 187 from the gun: the
        // 23rd tick's segment reaches it.
        assert_eq!(ticks, 23);
    }

    /// A Ranger of player 0 (the gun, at (100, 500)) that owns `bought` fires
    /// its 185 at (400, 500) along a row of `count` enemy Strikers standing
    /// from 50 away, 50 apart; the shot flies until it is removed. The state,
    /// the events of the flight, and the ticks it flew.
    fn ranger_fires_along_a_row(bought: &[Tech], count: u32) -> (BattleState, TickFrame, u32) {
        let strikers = (0..count).map(|n| {
            let x = 150 + 50 * i32::try_from(n).unwrap();
            unit(FOE + n, UnitKind::Striker, point(x, 500))
        });
        let mut state = scene_with(UnitKind::Ranger, strikers.collect());
        give_techs(&mut state, 0, UnitKind::Ranger, bought);
        let mut frame = frame_of(&state);
        create_projectile(
            &mut state,
            &mut frame,
            UnitId(GUN),
            point(400, 500),
            whole(185),
        );
        let pass_through = if bought.contains(&Tech::Pierce) { 3 } else { 1 };
        assert_eq!(state.projectiles[0].pierce_left, pass_through);
        frame.events.clear();

        let mut ticks = 0;
        while !state.projectiles.is_empty() {
            fly_projectiles(&mut state, &mut frame);
            ticks += 1;
            assert!(ticks < 30);
        }
        (state, frame, ticks)
    }

    #[test]
    fn r8_8_a_unit_already_tested_is_not_hit_again_while_the_shot_is_inside_its_disc() {
        // A Sentinel's hit disc is 46 across and the piercing shot (170, so
        // 110 after its armour) moves 10 a tick: its segment touches the disc
        // for several ticks.
        let mut state = scene_with(
            UnitKind::Ranger,
            vec![unit(FOE, UnitKind::Sentinel, point(600, 500))],
        );
        let mut beam = shot(1, GUN, point(570, 500), point(10, 0), 1_000, 170);
        beam.pierce_left = 1;
        state.projectiles.push(beam);

        let frame = run(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 110));
        assert_eq!(state.projectiles[0].pierce_left, 0);
        assert_eq!(state.projectiles[0].tested, vec![UnitId(FOE)]);
        assert_eq!(state.projectiles[0].pos, point(580, 500));
        assert_eq!(frame.events.len(), 1);

        for _ in 0..6 {
            let frame = run(&mut state);
            assert!(frame.events.is_empty());
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 110));
        assert_eq!(state.projectiles[0].pos, point(640, 500));
    }

    #[test]
    fn r8_8_a_piercing_shot_can_hit_two_units_in_one_tick_and_no_third() {
        let mut state = scene_with(
            UnitKind::Ranger,
            vec![
                unit(FOE, UnitKind::Chaff, point(640, 500)),
                unit(FOE + 1, UnitKind::Chaff, point(620, 500)),
                unit(FOE + 2, UnitKind::Chaff, point(600, 500)),
            ],
        );
        let mut beam = shot(1, GUN, point(580, 500), point(80, 0), 1_000, 170);
        beam.pierce_left = 1;
        state.projectiles.push(beam);

        let frame = run(&mut state);

        // In the order the segment reaches them: the two nearest die.
        assert!(of(&state, FOE).alive);
        assert!(!of(&state, FOE + 1).alive);
        assert!(!of(&state, FOE + 2).alive);
        assert!(state.projectiles.is_empty());
        let order: Vec<u32> = frame.deaths.iter().map(|death| death.victim.0).collect();
        assert_eq!(order, vec![FOE + 2, FOE + 1]);
    }

    #[test]
    fn r8_8_a_unit_killed_before_its_turn_is_still_handled_and_uses_the_shot_up() {
        // No kind has both Pierce and splash, so no battle reaches this; the
        // text of step 3 is followed all the same. The three units are
        // collected once. The piercing, splashing shot hits the first Chaff,
        // whose splash kills the second before its turn. The second is then
        // handled as written: nothing is removed from it, it splashes at
        // (615, 500), where nobody alive is in reach, and the shot, with no
        // pierce left, is removed before it reaches the Striker.
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![
                unit(FOE, UnitKind::Chaff, point(600, 500)),
                unit(FOE + 1, UnitKind::Chaff, point(615, 500)),
                unit(FOE + 2, UnitKind::Striker, point(700, 500)),
            ],
        );
        let mut flying = shell(1, 580, 500, 120, 1_000);
        flying.pierce_left = 1;
        state.projectiles.push(flying);

        let frame = run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert!(!of(&state, FOE + 1).alive);
        assert_eq!(of(&state, FOE + 2).hp, whole(600));
        assert!(state.projectiles.is_empty());
        let splashes: Vec<Vec2> = frame
            .events
            .iter()
            .filter_map(|event| match event {
                BattleEvent::Splash { pos, .. } => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(splashes, vec![point(600, 500), point(615, 500)]);
    }

    #[test]
    fn r8_8_a_piercing_splash_shot_that_hits_and_then_ends_its_flight_still_bursts() {
        // Step 4 applies "if it still exists". The shell hits the Chaff at
        // the end of its 20 of travel and passes through, keeping 7/10 of
        // its damage; its splash (450 - 60) and then its burst (315 - 60),
        // both at (600, 500), damage the Sentinel 40 away, which the segment
        // itself does not touch.
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![
                unit(FOE, UnitKind::Chaff, point(600, 500)),
                unit(FOE + 1, UnitKind::Sentinel, point(600, 540)),
            ],
        );
        let mut flying = shell(1, 580, 500, 20, 20);
        flying.pierce_left = 1;
        state.projectiles.push(flying);

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, FOE + 1).hp, whole(2_200 - 390 - 255));
        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn r8_8_splash_ignores_tested_walls_and_barriers() {
        // The Sentinel is in `tested` (as after a dodge), stands behind a
        // wall and has a barrier of radius 40 that the segment at y = 500
        // does not touch (it reaches y = 504). The splash at (600, 500), 44
        // away, still takes 450 - 60 from it, and its barrier loses nothing.
        let mut state = scene_with(
            UnitKind::Artillery,
            vec![
                unit(FOE, UnitKind::Chaff, point(600, 500)),
                unit(FOE + 1, UnitKind::Sentinel, point(600, 544)),
            ],
        );
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::Barrier]);
        state.units[2].barrier_hp = whole(1_500);
        state.walls.push(wall(point(600, 520), 5, 2));
        let mut flying = shell(1, 580, 500, 20, 1_000);
        flying.tested.push(UnitId(FOE + 1));
        state.projectiles.push(flying);

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, FOE + 1).hp, whole(2_200 - 390));
        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(1_500));
        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn r8_8_a_wall_behind_a_barrier_on_the_same_segment_wins() {
        // Step 1 comes before step 2: the segment from 540 to 690 touches
        // the barrier (520 to 680) and then the wall (x 670 to 690). The
        // projectile is removed by the wall and the barrier loses nothing.
        let mut state = scene(vec![shield()]);
        state.walls.push(wall(point(680, 500), 10, 50));
        state.projectiles.push(bullet(1, 540, 500, 150));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).barrier_hp, whole(3_500));
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_9_a_sentinels_barrier_does_not_reflect_with_the_tech_bought_for_shields() {
        // A tech applies to the units of the kind it was bought for (12.3).
        let mut state = scene(vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::Barrier]);
        give_techs(&mut state, 1, UnitKind::Shield, &[Tech::ReflectiveBarrier]);
        state.units[1].barrier_hp = whole(1_500);
        state.projectiles.push(bullet(1, 545, 500, 20));

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).barrier_hp, whole(1_280));
        assert_eq!(of(&state, GUN).hp, whole(600));
        assert_eq!(frame.events.len(), 1);
    }

    #[test]
    fn r8_5_a_slowing_projectile_slows_an_unstoppable_berserker_too() {
        // R8.5 slows every unit the shell hits; R8.4 is where an Unstoppable
        // Berserker below half HP ignores the slow.
        let mut state = scene(vec![unit(FOE, UnitKind::Berserker, point(600, 500))]);
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::Unstoppable]);
        state.units[1].hp = whole(400);
        let mut slowing = shot(1, GUN, point(570, 500), point(20, 0), 1_000, 30);
        slowing.slows = true;
        state.projectiles.push(slowing);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(400 - 15));
        assert_eq!(of(&state, FOE).slow_ticks, 60);
    }

    // ---- Evasion ----

    /// A Scout of player 1 at (600, 500), whose owner has Evasion, and
    /// `shots` Skirmisher-sized bullets (25) that all reach it this tick.
    fn scout_under_fire(shots: u32) -> BattleState {
        let mut state = scene(vec![unit(FOE, UnitKind::Scout, point(600, 500))]);
        give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Evasion]);
        for id in 1..=shots {
            state
                .projectiles
                .push(shot(id, GUN, point(585, 500), point(10, 0), 1_000, 25));
        }
        state
    }

    #[test]
    fn example_12_with_seed_1_the_first_three_shots_are_hit_hit_dodged() {
        let mut state = scout_under_fire(3);
        assert_eq!(state.rng, Rng::from_seed(1));

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(340 - 50));
        assert_eq!(
            frame.events,
            vec![
                hit(FOE, GUN, 25, point(600, 500)),
                hit(FOE, GUN, 25, point(600, 500)),
                BattleEvent::Dodged {
                    unit: UnitId(FOE),
                    projectile: Some(ProjectileId(3)),
                },
            ]
        );
        // The dodged shot flies on; the other two are used up.
        assert_eq!(ids(&state), vec![3]);
        assert_eq!(state.projectiles[0].pos, point(595, 500));
        assert_eq!(state.projectiles[0].tested, vec![UnitId(FOE)]);
        // Three values were drawn, one a shot.
        let mut rng = Rng::from_seed(1);
        for _ in 0..3 {
            rng.next_u64();
        }
        assert_eq!(state.rng, rng);
    }

    #[test]
    fn r8_8_a_dodged_projectile_is_never_tested_against_that_unit_again() {
        let mut state = scout_under_fire(3);
        run(&mut state);
        let rng_after_three = state.rng;

        // Shot 3 is still inside the Scout's disc (8 + 3) for two ticks.
        for _ in 0..2 {
            let frame = run(&mut state);
            assert!(frame.events.is_empty());
        }

        assert_eq!(ids(&state), vec![3]);
        assert_eq!(state.projectiles[0].pos, point(615, 500));
        assert_eq!(of(&state, FOE).hp, whole(290));
        assert_eq!(state.rng, rng_after_three);
    }

    #[test]
    fn r8_8_a_dodged_projectile_goes_on_to_the_next_unit_and_keeps_its_pierce() {
        // The third value of seed 1 is the dodge: draw two first. The shot
        // then passes the Scout and hits the Chaff behind it in the same
        // tick.
        let mut state = scout_under_fire(0);
        state
            .units
            .push(unit(FOE + 1, UnitKind::Chaff, point(620, 500)));
        state.rng.next_u64();
        state.rng.next_u64();
        let mut beam = shot(1, GUN, point(585, 500), point(40, 0), 1_000, 25);
        beam.pierce_left = 1;
        state.projectiles.push(beam);

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(340));
        assert_eq!(of(&state, FOE + 1).hp, whole(85));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Dodged {
                    unit: UnitId(FOE),
                    projectile: Some(ProjectileId(1)),
                },
                hit(FOE + 1, GUN, 25, point(620, 500)),
            ]
        );
        // The dodge used no pierce and left the damage as it was: the Chaff
        // took the full 25, its hit used the one pass it had, and the shot
        // flies on with 25 x 7/10 = 17.5 (raw 1,146,880).
        assert_eq!(ids(&state), vec![1]);
        assert_eq!(state.projectiles[0].pierce_left, 0);
        assert_eq!(state.projectiles[0].damage, Fx::from_raw(1_146_880));
        assert_eq!(
            state.projectiles[0].tested,
            vec![UnitId(FOE), UnitId(FOE + 1)]
        );
    }

    #[test]
    fn r8_8_only_a_scout_whose_owner_has_evasion_rolls() {
        // A Scout without the tech: no value is drawn.
        let mut plain = scout_under_fire(1);
        give_techs(&mut plain, 1, UnitKind::Scout, &[]);
        run(&mut plain);
        assert_eq!(plain.rng, Rng::from_seed(1));
        assert_eq!(of(&plain, FOE).hp, whole(315));

        // The shooter's side having it means nothing.
        let mut shooters = scout_under_fire(1);
        give_techs(&mut shooters, 1, UnitKind::Scout, &[]);
        give_techs(&mut shooters, 0, UnitKind::Scout, &[Tech::Evasion]);
        run(&mut shooters);
        assert_eq!(shooters.rng, Rng::from_seed(1));

        // Another kind of the Scout's owner does not roll.
        let mut chaff = scout_under_fire(1);
        chaff.units[1].kind = UnitKind::Chaff;
        run(&mut chaff);
        assert_eq!(chaff.rng, Rng::from_seed(1));

        // A projectile that touches nobody draws nothing.
        let mut miss = scout_under_fire(0);
        miss.projectiles.push(bullet(1, 585, 700, 10));
        run(&mut miss);
        assert_eq!(miss.rng, Rng::from_seed(1));
    }

    #[test]
    fn r8_8_nobody_dodges_a_splash_or_a_burst() {
        // The third value of seed 1 would be a dodge.
        let mut splashed = scene_with(
            UnitKind::Artillery,
            vec![
                unit(FOE, UnitKind::Chaff, point(605, 500)),
                unit(FOE + 1, UnitKind::Scout, point(600, 530)),
            ],
        );
        give_techs(&mut splashed, 1, UnitKind::Scout, &[Tech::Evasion]);
        splashed.rng.next_u64();
        splashed.rng.next_u64();
        let rng = splashed.rng;
        splashed.projectiles.push(shell(1, 580, 500, 20, 1_000));
        run(&mut splashed);
        assert!(!of(&splashed, FOE + 1).alive);
        assert_eq!(splashed.rng, rng);

        let mut burst = scene_with(
            UnitKind::Artillery,
            vec![unit(FOE, UnitKind::Scout, point(600, 530))],
        );
        give_techs(&mut burst, 1, UnitKind::Scout, &[Tech::Evasion]);
        burst.rng.next_u64();
        burst.rng.next_u64();
        let rng = burst.rng;
        burst.projectiles.push(shell(1, 590, 500, 20, 10));
        run(&mut burst);
        assert!(!of(&burst, FOE).alive);
        assert_eq!(burst.rng, rng);
    }

    #[test]
    fn r21_8_a_shrouded_scout_dodges_one_shot_without_a_roll() {
        let mut state = scout_under_fire(2);
        give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Elusive]);
        let scout = state.unit_mut(UnitId(FOE)).unwrap();
        scout.shrouded = true;

        let frame = run(&mut state);

        // Shot 1 meets the shroud and flies on as it was; shot 2 meets a
        // Scout with no stack.
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Dodged {
                    unit: UnitId(FOE),
                    projectile: Some(ProjectileId(1)),
                },
                hit(FOE, GUN, 25, point(600, 500)),
            ]
        );
        assert_eq!(ids(&state), vec![1]);
        assert_eq!(state.projectiles[0].tested, vec![UnitId(FOE)]);
        assert_eq!(state.projectiles[0].damage, whole(25));
        assert!(!of(&state, FOE).shrouded);
        assert_eq!(state.rng, Rng::from_seed(1));
    }

    #[test]
    fn r21_8_a_shroud_dodges_no_splash_and_no_burst_and_is_kept() {
        // A shell that hits a Chaff beside the Scout, and one that bursts
        // beside it at the end of its flight.
        for (beside, left) in [(true, 1_000), (false, 10)] {
            let mut foes = vec![unit(FOE, UnitKind::Scout, point(600, 530))];
            foes[0].shrouded = true;
            foes[0].hp = whole(3_000);
            if beside {
                foes.push(unit(FOE + 1, UnitKind::Chaff, point(605, 500)));
            }
            let mut state = scene_with(UnitKind::Artillery, foes);
            give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Elusive]);
            state.projectiles.push(shell(1, 590, 500, 20, left));
            run(&mut state);
            assert!(of(&state, FOE).hp < whole(3_000), "damaged");
            assert!(of(&state, FOE).shrouded, "still shrouded");
        }
    }

    // ---- The disc test ----

    #[test]
    fn r8_8_the_disc_test_gives_the_nearest_point_and_the_key() {
        let a = raw_point(1_000, 2_000);
        let b = raw_point(1_010, 1_996);
        // d = (10, -4), so dd = 116.

        // The centre projects before a: the nearest point is a, the key 0.
        let behind = approach(a, b, raw_point(990, 2_000));
        assert_eq!(behind, Approach { nearest: a, key: 0 });
        // wd = 0 exactly: still a.
        let square_on = approach(a, b, raw_point(1_002, 2_005));
        assert_eq!(square_on, Approach { nearest: a, key: 0 });

        // It projects beyond b: the nearest point is b, the key dd.
        let beyond = approach(a, b, raw_point(1_030, 1_990));
        assert_eq!(
            beyond,
            Approach {
                nearest: b,
                key: 116
            }
        );
        // wd = dd exactly: w = (10, -4).
        assert_eq!(approach(a, b, b).key, 116);

        // Between: w = (5, 0), wd = 50; the point is a + (500 / 116, -200 /
        // 116), cut towards zero: (4, -1), not (4, -2).
        let between = approach(a, b, raw_point(1_005, 2_000));
        assert_eq!(
            between,
            Approach {
                nearest: raw_point(1_004, 1_999),
                key: 50
            }
        );

        // A segment of no length: the nearest point is a.
        let still = approach(a, a, raw_point(1_005, 2_000));
        assert_eq!(still, Approach { nearest: a, key: 0 });
    }

    #[test]
    fn r8_8_the_segment_touches_a_disc_whose_centre_is_within_its_radius_of_the_nearest_point() {
        let a = point(100, 100);
        let b = point(200, 100);
        // 30 above the middle of the segment.
        let centre = point(150, 70);

        assert!(touch(a, b, centre, whole(30)).is_some());
        assert!(touch(a, b, centre, whole(30) - RAW_1).is_none());
        // Beyond the end: the distance is taken from b. (230, 60) is 50 away.
        assert!(touch(a, b, point(230, 60), whole(50)).is_some());
        assert!(touch(a, b, point(230, 60), whole(50) - RAW_1).is_none());
        assert_eq!(
            touch(a, b, centre, whole(30)).map(|approach| approach.nearest),
            Some(point(150, 100))
        );
    }

    // ---- The whole tick ----

    #[test]
    fn step_7_a_projectile_created_in_step_6_flies_in_the_same_tick() {
        // Two Skirmishers 12 apart (no separation: their radii add to 10);
        // the first aims at the second. Its bullet covers 5.83 in its first
        // tick and the target's hit disc starts 4 away. No other kind's
        // bullet reaches a hit disc from outside its own body in one tick.
        let mut shooter = unit(GUN, UnitKind::Skirmisher, point(500, 500));
        shooter.target = UnitId(FOE);
        let mut state = battle(
            Vec::new(),
            vec![shooter, unit(FOE, UnitKind::Skirmisher, point(512, 500))],
        );
        crate::field::build_fields(&mut state);
        let mut frame = TickFrame::default();

        assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);

        assert_eq!(of(&state, FOE).hp, whole(60));
        assert!(
            state
                .projectiles
                .iter()
                .all(|projectile| projectile.attacker != UnitId(GUN))
        );
        assert!(frame.events.contains(&hit(FOE, GUN, 30, point(512, 500))));
    }

    // ---- The lookups reach as far as the discs do ----

    #[test]
    fn r8_9_a_barrier_is_touched_from_as_far_as_its_disc_reaches() {
        // A shot that covers 36 a tick, faster than any kind's: its segment
        // runs from (500, 500) to (536, 500). A barrier of radius 80 whose unit stands 80 beyond
        // the end, or 80 to the side of it, is touched at the end point; one
        // raw unit further it is not, and the shot flies on.
        let absorbed = |x: i32, y: i32, further: Vec2| {
            let mut far_shield = unit(FOE, UnitKind::Shield, point(x, y));
            far_shield.pos = far_shield.pos + further;
            // Units of both sides crowd the shot's start, off its line.
            let mut state = scene(vec![
                unit(2, UnitKind::Chaff, point(500, 470)),
                far_shield,
                unit(SLOT_1 | 2, UnitKind::Chaff, point(500, 530)),
            ]);
            state.projectiles.push(bullet(1, 500, 500, 36));
            let frame = run(&mut state);
            let hit_barrier = of(&state, FOE).barrier_hp == whole(3_500 - 220);
            assert_eq!(hit_barrier, state.projectiles.is_empty());
            assert_eq!(hit_barrier, !frame.events.is_empty());
            hit_barrier
        };
        let nothing = Vec2::ZERO;
        assert!(absorbed(616, 500, nothing));
        assert!(!absorbed(616, 500, raw_point(1, 0)));
        assert!(absorbed(536, 580, nothing));
        assert!(!absorbed(536, 580, raw_point(0, 1)));
        assert!(absorbed(536, 420, nothing));
        assert!(!absorbed(536, 420, raw_point(0, -1)));
        // Behind the start too.
        assert!(absorbed(420, 500, nothing));
        assert!(!absorbed(420, 500, raw_point(-1, 0)));
    }

    #[test]
    fn r8_8_a_unit_is_hit_from_as_far_as_its_hit_disc_reaches() {
        // The same segment, and a Sentinel: hit disc 20 + 3. A Shield of the
        // shooter's own side stands by, so a barrier exists and is no
        // enemy's.
        let hit = |x: i32, y: i32, further: Vec2| {
            let mut sentinel = unit(FOE, UnitKind::Sentinel, point(x, y));
            sentinel.pos = sentinel.pos + further;
            let mut state = scene(vec![unit(2, UnitKind::Shield, point(540, 560)), sentinel]);
            state.projectiles.push(bullet(1, 500, 500, 36));
            run(&mut state);
            let full = of(&state, FOE).hp == state.max_hp_of(&of(&state, FOE));
            assert_eq!(full, !state.projectiles.is_empty());
            assert_eq!(of(&state, 2).barrier_hp, whole(3_500));
            !full
        };
        let nothing = Vec2::ZERO;
        assert!(hit(559, 500, nothing));
        assert!(!hit(559, 500, raw_point(1, 0)));
        assert!(hit(536, 523, nothing));
        assert!(!hit(536, 523, raw_point(0, 1)));
        assert!(hit(477, 500, nothing));
        assert!(!hit(477, 500, raw_point(-1, 0)));
    }
}
