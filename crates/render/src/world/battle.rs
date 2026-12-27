//! The battle (sections 6.8, 10.6 and 12.9): units between ticks, turned
//! to their facing, health bars, barrier rings, projectiles, and the splash
//! rings, death marks and hit flashes that the clock times.

use settings::{HealthBars, InterfaceSettings};
use sim::{BattleState, DelayedBlast, Fx, Ground, Projectile, ProjectileKind, Unit, UnitId};

use super::canvas::{Canvas, Dash, Rgba, add, direction, fx, point, sub};
use super::memory::{MarkKind, Memory};
use super::planning::{paint_min_range, paint_range_circles};
use super::state_marks::{paint_intangible, paint_state_marks};
use super::unit_look::{UnitAt, UnitLooks, paint_level_outline, paint_unit, team_paint};
use crate::frame::{BattleScene, World};
use crate::look::{Rgb, Triangle, look, proportions, world_colours};

/// A barrier's ring, in logical pixels, as in the mockups: its width and
/// its dashes.
const BARRIER_WIDTH: f32 = 1.5;
const BARRIER_DASH: Dash = Dash { on: 3.0, off: 5.0 };
/// The arc of a barrier's HP: how far outside the ring it runs and its
/// width, in logical pixels.
const BARRIER_ARC_GAP: f32 = 5.0;
const BARRIER_ARC_WIDTH: f32 = 3.0;
/// A splash ring's width, in logical pixels.
const SPLASH_WIDTH: f32 = 1.5;
/// The width of a pulse's ring and of a delayed blast's thin ring, in
/// logical pixels.
const THIN_RING_WIDTH: f32 = 1.0;
/// The outline of a lying ground and the ring round a frozen unit, in
/// logical pixels.
const GROUND_OUTLINE: f32 = 1.5;
const FROZEN_RING_WIDTH: f32 = 1.5;
/// The marks inside a lying ground, in logical pixels: the diagonal lines of
/// a burning one are this wide and this far apart, the dots of a freezing
/// one this far across and this far apart; both stop this far inside the
/// outline, and a line shorter than twice `GROUND_LINE_MIN` is left out.
const GROUND_LINE_WIDTH: f32 = 1.5;
const GROUND_LINE_SPACING: f32 = 12.0;
const GROUND_LINE_MIN: f32 = 3.0;
const GROUND_DOT: f32 = 2.0;
const GROUND_DOT_SPACING: f32 = 10.0;
const GROUND_MARK_INSET: f32 = 2.0;
/// How see-through a ground's marks are, so what stands on it stays clear.
const GROUND_MARK_OPACITY: f32 = 0.6;
/// "Its lines drift slowly across it": logical pixels per second.
const GROUND_DRIFT_PER_S: f32 = 6.0;
/// The zigzag edge of an acid ground, in logical pixels: its inner corners
/// are this far inside the ground's radius, or a quarter of the radius where
/// that is less, and a tooth is about this wide along the edge; a small
/// ground has at least this many teeth.
const ACID_TOOTH_DEPTH: f32 = 5.0;
const ACID_TOOTH_WIDTH: f32 = 8.0;
const ACID_TEETH_MIN: f32 = 8.0;
/// The zigzag under the health bar of a unit on acid: how wide it is, in
/// heights of the bar, and how thick, in logical pixels.
const ACID_MARK_WIDTH: f32 = 4.0;
const ACID_MARK_THICKNESS: f32 = 1.5;
/// A death mark's lines are a quarter of the unit's radius wide, and never
/// less than this, in logical pixels.
const DEATH_MIN_WIDTH: f32 = 1.5;
/// The width of a health bar's outline, in logical pixels.
const BAR_OUTLINE: f32 = 1.0;
/// Below half HP the outline is notched at a third and two thirds of the
/// bar; a notch is a ninth of the bar wide and never less than this, in
/// logical pixels.
const NOTCH_MIN: f32 = 2.0;

/// A living unit as it is drawn this frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct DrawnUnit<'a> {
    /// The unit.
    pub unit: &'a Unit,
    /// Where it is drawn: between its last two tick positions (section 6.8).
    pub centre: [f32; 2],
    /// The way it faces, of length 1 (section 12.9).
    pub facing: [f32; 2],
}

/// Finds the drawn unit with `id` among `units`, which are in ID order.
pub(super) fn find<'a, 'b>(units: &'b [DrawnUnit<'a>], id: UnitId) -> Option<&'b DrawnUnit<'a>> {
    units
        .binary_search_by_key(&id, |drawn| drawn.unit.id)
        .ok()
        .map(|index| &units[index])
}

/// Section 6.8: where each living unit is drawn, blended between its
/// position one tick before the state and its position now by the
/// fraction of a tick that has passed, in floats; and section 12.9: the way
/// it faces: its target, else the way it moved, else the way it last faced,
/// else the centre of the arena.
pub(super) fn place_units<'a>(
    scene: &BattleScene<'a>,
    memory: &mut Memory,
    arena_centre: [f32; 2],
) -> Vec<DrawnUnit<'a>> {
    let fraction = scene.tick_fraction.clamp(0.0, 1.0);
    let mut units: Vec<DrawnUnit<'a>> = Vec::new();
    let mut moves = Vec::new();
    for unit in scene.state.units.iter().filter(|unit| unit.alive) {
        let now = point(unit.pos);
        let before = scene
            .previous_positions
            .binary_search_by_key(&unit.id, |(id, _)| *id)
            .ok()
            .map(|index| point(scene.previous_positions[index].1));
        let centre = before.map_or(now, |before| {
            add(before, sub(now, before).map(|d| d * fraction))
        });
        units.push(DrawnUnit {
            unit,
            centre,
            facing: [1.0, 0.0],
        });
        moves.push(before.and_then(|before| direction(before, now)));
    }
    let targets: Vec<Option<[f32; 2]>> = units
        .iter()
        .map(|drawn| {
            let target = find(&units, drawn.unit.target)?;
            direction(drawn.centre, target.centre)
        })
        .collect();
    for ((drawn, target), moved) in units.iter_mut().zip(targets).zip(moves) {
        let first = direction(drawn.centre, arena_centre).unwrap_or([1.0, 0.0]);
        drawn.facing = memory.facing(drawn.unit.id, target.or(moved), first);
    }
    memory.keep_facings(|id| find(&units, id).is_some());
    units
}

/// Draws the battle's units and what goes with them.
pub(super) fn paint(
    canvas: &mut Canvas,
    looks: &mut UnitLooks,
    memory: &Memory,
    world: &World<'_>,
    scene: &BattleScene<'_>,
    units: &[DrawnUnit<'_>],
    settings: &InterfaceSettings,
) {
    let motion = !settings.reduced_motion;
    if motion {
        paint_marks(canvas, memory, MarkKind::Death);
    }
    for ground in scene.state.grounds.iter().filter(|ground| ground.lies()) {
        paint_lying_ground(canvas, world, ground, memory.now_ms(), motion);
    }
    for drawn in units {
        if let Some(state) = state_of(scene, drawn.unit) {
            paint_barrier_ring(canvas, world, drawn, state.barrier_radius_of(drawn.unit));
        }
    }
    // Section 12.9 (A188): every level outline lies under every unit, so
    // that in a close formation no outline covers a neighbour. An
    // intangible unit has none: it is its outline only.
    for drawn in units.iter().filter(|drawn| !drawn.unit.is_intangible()) {
        let unit = UnitAt {
            kind: drawn.unit.kind,
            centre: drawn.centre,
            facing: drawn.facing,
        };
        paint_level_outline(canvas, looks, &unit, drawn.unit.level);
    }
    for drawn in units {
        let mut paint = team_paint(&world.team_entries, drawn.unit.owner, 1.0);
        let unit = UnitAt {
            kind: drawn.unit.kind,
            centre: drawn.centre,
            facing: drawn.facing,
        };
        if drawn.unit.is_intangible() {
            paint_intangible(canvas, looks, &unit, paint.fill);
            continue;
        }
        if motion && memory.is_flashing(drawn.unit.id) {
            paint.fill = Rgba::opaque(lightened(paint.fill.rgb()));
        }
        paint_unit(canvas, looks, settings.team_patterns, &unit, &paint);
    }
    // A reviving unit is frozen too, but has its own look (section 12.9).
    for drawn in units.iter().filter(|drawn| drawn.unit.frozen_ticks > 0) {
        paint_frozen_ring(canvas, drawn);
    }
    for drawn in units {
        let team = team_paint(&world.team_entries, drawn.unit.owner, 1.0).fill;
        paint_state_marks(canvas, looks, drawn, team, motion.then(|| memory.now_ms()));
    }
    for projectile in &scene.state.projectiles {
        paint_projectile(canvas, world, projectile, scene.tick_fraction);
    }
    for ground in scene.state.grounds.iter().filter(|ground| !ground.lies()) {
        paint_canister(canvas, world, scene, units, ground);
    }
    for blast in &scene.state.delayed_blasts {
        paint_delayed_blast(canvas, world, blast, motion);
    }
    paint_shots(canvas, world, memory, motion);
    if motion {
        paint_marks(canvas, memory, MarkKind::Splash);
    }
    for drawn in scene.carded_units.iter().filter_map(|&id| find(units, id)) {
        let Some(state) = state_of(scene, drawn.unit) else {
            continue;
        };
        let centre = canvas.to_screen(drawn.centre);
        let min_radius = fx(state.min_range_of(drawn.unit)) * canvas.pixels_per_unit();
        paint_min_range(canvas, &[(centre, min_radius)]);
        let radius = fx(state.attack_range_of(drawn.unit)) * canvas.pixels_per_unit();
        paint_range_circles(canvas, &[(centre, radius)]);
    }
    for drawn in units {
        if let Some(state) = state_of(scene, drawn.unit) {
            let unit = drawn.unit;
            if unit.has_barrier() {
                let (radius, whole) = (state.barrier_radius_of(unit), state.barrier_hp_of(unit));
                paint_barrier_arc(canvas, drawn, radius, whole);
            }
            let max_hp = state.max_hp_of(unit);
            if shows_health_bar(settings.health_bars, unit, max_hp) {
                paint_health_bar(canvas, drawn, max_hp);
            }
        }
    }
}

/// The battle state to ask for a stat of `unit` (one getter per stat, as
/// every rule reads them); `None` if its owner is not a player of the
/// battle, which R8.14 does not make and the getters do not allow.
pub(super) fn state_of<'a>(scene: &BattleScene<'a>, unit: &Unit) -> Option<&'a BattleState> {
    let state = scene.state;
    state.player(unit.owner).map(|_| state)
}

/// Section 10.6: "a unit's fill lightens": halfway to white.
fn lightened(colour: Rgb) -> Rgb {
    let half_way = |channel: u8| ((u16::from(channel) + 255) / 2) as u8;
    Rgb {
        r: half_way(colour.r),
        g: half_way(colour.g),
        b: half_way(colour.b),
    }
}

/// The marks of `kind` still drawn: a splash ring at the splash radius, a
/// death mark as an X of the unit's size (section 12.9).
fn paint_marks(canvas: &mut Canvas, memory: &Memory, kind: MarkKind) {
    let scale = canvas.pixels_per_unit();
    for mark in memory.marks().iter().filter(|mark| mark.kind == kind) {
        let centre = canvas.to_screen(mark.centre);
        let radius = mark.radius * scale;
        if !canvas.is_visible(centre, radius) {
            continue;
        }
        match kind {
            MarkKind::Splash => {
                let width = canvas.px(SPLASH_WIDTH);
                canvas.ring(centre, radius, width, Rgba::opaque(world_colours().light));
            }
            MarkKind::Death => {
                let width = (radius / 4.0).max(canvas.px(DEATH_MIN_WIDTH));
                let colour = Rgba::opaque(world_colours().death_mark);
                canvas.cross(centre, radius, width, colour);
            }
        }
    }
}

/// Section 12.9: each instant shot still drawn, as a line 2 pixels wide from
/// the shooter to where the shot ended, in the shooter's team colour, fading
/// out over its 150 ms; with reduced motion (`motion` false) it is drawn for
/// the same time without fading.
fn paint_shots(canvas: &mut Canvas, world: &World<'_>, memory: &Memory, motion: bool) {
    let width = canvas.px(proportions().shot_line_px);
    for shot in memory.shots() {
        let opacity = if motion {
            shot.left_at(memory.now_ms())
        } else {
            1.0
        };
        let colour = team_paint(&world.team_entries, shot.owner, opacity).fill;
        let (from, to) = (canvas.to_screen(shot.from), canvas.to_screen(shot.to));
        canvas.line(from, to, width, colour);
    }
}

/// Section 12.9: a delayed blast (R8.8) "shows a thin ring at its splash
/// radius that closes to its centre over the second it waits, its radius
/// being the splash radius x `ticks_left` / 30 (with reduced motion: a still
/// ring at the splash radius)", in the colour of the team that made it.
fn paint_delayed_blast(canvas: &mut Canvas, world: &World<'_>, blast: &DelayedBlast, motion: bool) {
    let whole = f32::from(sim::data::rule_constants().aftershock_ticks);
    let left = if motion && whole > 0.0 {
        (f32::from(blast.ticks_left) / whole).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let radius = fx(blast.splash_radius) * left * canvas.pixels_per_unit();
    let centre = canvas.to_screen(point(blast.pos));
    if radius <= 0.0 || !canvas.is_visible(centre, radius) {
        return;
    }
    let colour = team_paint(&world.team_entries, blast.attacker.owner(), 1.0).fill;
    let width = canvas.px(THIN_RING_WIDTH);
    canvas.ring(centre, radius, width, colour);
}

/// Section 12.9: "A canister in flight (a ground whose `delay` is above 0;
/// R17.18) is a square 4 across, never smaller than 3 pixels, that travels
/// from the Seeder to the ground's `pos` over its `delay`: it is drawn at
/// the point `delay` x the Seeder's projectile speed per tick from `pos`
/// towards the Seeder, and no nearer the Seeder than the Seeder itself", in
/// its team's colour. Like a projectile it is drawn between ticks (section
/// 6.8): a tick's flight behind that point, blended forward by the fraction
/// of a tick. A Seeder that has died is where it died; without the Seeder
/// in the state the canister is drawn at `pos`.
fn paint_canister(
    canvas: &mut Canvas,
    world: &World<'_>,
    scene: &BattleScene<'_>,
    units: &[DrawnUnit<'_>],
    ground: &Ground,
) {
    let p = proportions();
    let state = scene.state;
    let lands = point(ground.pos);
    let seeder = state
        .units
        .binary_search_by_key(&ground.attacker, |unit| unit.id)
        .ok()
        .map(|index| &state.units[index]);
    let centre = seeder
        .and_then(|seeder| {
            let stands = find(units, seeder.id).map_or(point(seeder.pos), |drawn| drawn.centre);
            let towards = direction(lands, stands)?;
            let speed = fx(state_of(scene, seeder)?.projectile_speed_per_tick_of(seeder));
            let ticks = f32::from(ground.delay) + 1.0 - scene.tick_fraction.clamp(0.0, 1.0);
            let [dx, dy] = sub(stands, lands);
            let away = (ticks * speed).min(dx.hypot(dy));
            Some(add(lands, towards.map(|d| d * away)))
        })
        .unwrap_or(lands);
    let [x, y] = canvas.to_screen(centre);
    let across = (p.canister_size * canvas.pixels_per_unit()).max(p.canister_min_px);
    if !canvas.is_visible([x, y], across) {
        return;
    }
    let colour = team_paint(&world.team_entries, ground.attacker.owner(), 1.0).fill;
    let half = across / 2.0;
    canvas.screen_rect(x - half, y - half, x + half, y + half, colour);
}

/// Section 12.9: "A ground that lies is a disc at its `radius` outlined in
/// its team's colour: a plain outline when it only slows, crossed by
/// diagonal lines when it burns, dotted when it freezes, both when both, so
/// the kinds of ground do not rely on colour; its lines drift slowly across
/// it, and with reduced motion they do not move." An acid ground has a
/// zigzag for its outline (R21.17).
fn paint_lying_ground(
    canvas: &mut Canvas,
    world: &World<'_>,
    ground: &Ground,
    now_ms: u64,
    motion: bool,
) {
    let radius = fx(ground.radius) * canvas.pixels_per_unit();
    let centre = canvas.to_screen(point(ground.pos));
    if radius <= 0.0 || !canvas.is_visible(centre, radius) {
        return;
    }
    let owner = ground.attacker.owner();
    let outline = team_paint(&world.team_entries, owner, 1.0).fill;
    if ground.acid {
        paint_acid_edge(canvas, centre, radius, outline);
        return;
    }
    canvas.ring(centre, radius, canvas.px(GROUND_OUTLINE), outline);
    let marks = team_paint(&world.team_entries, owner, GROUND_MARK_OPACITY).fill;
    let inside = radius - canvas.exact_px(GROUND_MARK_INSET);
    // How far the marks have drifted, in logical pixels: the time is taken
    // within a whole number of both spacings, so the float stays exact.
    let drift = |spacing: f32| {
        if !motion {
            return 0.0;
        }
        let period_ms = (1_000.0 * spacing / GROUND_DRIFT_PER_S) as u64;
        let within = (now_ms % period_ms.max(1)) as f32;
        within * GROUND_DRIFT_PER_S / 1_000.0
    };
    let line_drift = canvas.exact_px(drift(GROUND_LINE_SPACING));
    let dot_drift = canvas.exact_px(drift(GROUND_DOT_SPACING));
    if ground.burns {
        let spacing = canvas.exact_px(GROUND_LINE_SPACING);
        let (width, least) = (
            canvas.px(GROUND_LINE_WIDTH),
            canvas.exact_px(GROUND_LINE_MIN),
        );
        let offset = line_drift;
        // Lines at 45 degrees on the screen, each cut to the disc: line k is
        // `across` from the centre, measured at right angles to it.
        let diagonal = std::f32::consts::FRAC_1_SQRT_2;
        let first = (-(inside + offset) / spacing).ceil() as i32;
        let mut k = first;
        loop {
            let across = k as f32 * spacing + offset;
            if across >= inside {
                break;
            }
            let half = (inside * inside - across * across).max(0.0).sqrt();
            if half >= least {
                let middle = add(centre, [across * diagonal, across * diagonal]);
                let along = [half * diagonal, -half * diagonal];
                canvas.line(sub(middle, along), add(middle, along), width, marks);
            }
            k += 1;
        }
    }
    if ground.freezes {
        let spacing = canvas.exact_px(GROUND_DOT_SPACING);
        let half = canvas.px(GROUND_DOT) / 2.0;
        let offset = dot_drift;
        let reach = inside - half * std::f32::consts::SQRT_2;
        let rows = (reach / spacing).floor() as i32;
        let first = (-(reach + offset) / spacing).ceil() as i32;
        let last = ((reach - offset) / spacing).floor() as i32;
        for row in -rows..=rows {
            let dy = row as f32 * spacing;
            for column in first..=last {
                let dx = column as f32 * spacing + offset;
                if dx.hypot(dy) <= reach {
                    let [x, y] = add(centre, [dx, dy]);
                    canvas.screen_rect(x - half, y - half, x + half, y + half, marks);
                }
            }
        }
    }
}

/// Section 12.9: the outline of an acid ground: "a closed line of straight
/// strokes that goes in and out between the circle of its `radius` and one 5
/// pixels inside it, or a quarter of the radius inside it where that is
/// less, each tooth about 8 pixels wide along the circle and never fewer
/// than 8 teeth"; in physical pixels.
fn paint_acid_edge(canvas: &mut Canvas, centre: [f32; 2], radius: f32, colour: Rgba) {
    let width = canvas.px(GROUND_OUTLINE);
    // The line's own width stays inside the radius.
    let outer = radius - width / 2.0;
    let inner = outer - canvas.exact_px(ACID_TOOTH_DEPTH).min(radius / 4.0);
    let around = std::f32::consts::TAU * radius;
    let teeth = (around / canvas.exact_px(ACID_TOOTH_WIDTH))
        .round()
        .max(ACID_TEETH_MIN) as u32;
    let corner = |index: u32| {
        let turn = std::f32::consts::PI * index as f32 / teeth as f32;
        let reach = if index.is_multiple_of(2) {
            outer
        } else {
            inner
        };
        add(centre, [reach * turn.cos(), reach * turn.sin()])
    };
    for index in 0..2 * teeth {
        canvas.line(corner(index), corner(index + 1), width, colour);
    }
}

/// Section 12.9: "A frozen unit (`frozen_ticks` above 0) is drawn with a
/// ring around it, at 5/4 of its radius, in the light marks colour."
fn paint_frozen_ring(canvas: &mut Canvas, drawn: &DrawnUnit<'_>) {
    let radius =
        proportions().frozen_ring * look(drawn.unit.kind).radius * canvas.pixels_per_unit();
    let centre = canvas.to_screen(drawn.centre);
    if !canvas.is_visible(centre, radius) {
        return;
    }
    let width = canvas.px(FROZEN_RING_WIDTH);
    canvas.ring(centre, radius, width, Rgba::opaque(world_colours().light));
}

/// Section 10.6: a barrier is "a ring at their radius", here dashed in the
/// team's colour as in the mockups.
fn paint_barrier_ring(
    canvas: &mut Canvas,
    world: &World<'_>,
    drawn: &DrawnUnit<'_>,
    barrier_radius: Fx,
) {
    let radius = fx(barrier_radius) * canvas.pixels_per_unit();
    if !drawn.unit.has_barrier() || radius <= 0.0 {
        return;
    }
    let centre = canvas.to_screen(drawn.centre);
    if !canvas.is_visible(centre, radius) {
        return;
    }
    let colour = team_paint(&world.team_entries, drawn.unit.owner, 1.0).fill;
    let dash = canvas.dash(BARRIER_DASH);
    let width = canvas.px(BARRIER_WIDTH);
    canvas.dashed_ring(centre, radius, width, dash, colour);
}

/// Section 10.6: "with a second arc showing remaining barrier HP": from the
/// top of the ring, clockwise, as far round as the share of the barrier HP
/// the unit started with.
fn paint_barrier_arc(
    canvas: &mut Canvas,
    drawn: &DrawnUnit<'_>,
    barrier_radius: Fx,
    whole_barrier_hp: Fx,
) {
    let radius = fx(barrier_radius) * canvas.pixels_per_unit();
    if !drawn.unit.has_barrier() || radius <= 0.0 {
        return;
    }
    let centre = canvas.to_screen(drawn.centre);
    let share = share_of(fx(drawn.unit.barrier_hp), fx(whole_barrier_hp));
    let radius = radius + canvas.exact_px(BARRIER_ARC_GAP);
    let width = canvas.px(BARRIER_ARC_WIDTH);
    if canvas.is_visible(centre, radius) {
        canvas.arc(
            centre,
            radius,
            width,
            0.0,
            share,
            Rgba::opaque(world_colours().light),
        );
    }
}

/// `part` of `whole`, from 0 to 1; all of it when there is no whole.
fn share_of(part: f32, whole: f32) -> f32 {
    if whole > 0.0 {
        (part / whole).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Sections 12.9 and 12.11, Health bars: "never, impaired, always". An
/// impaired unit has lost HP, or is poisoned, burning, frozen or on acid
/// (A169).
fn shows_health_bar(setting: HealthBars, unit: &Unit, max_hp: Fx) -> bool {
    match setting {
        HealthBars::Always => true,
        HealthBars::Impaired => {
            unit.hp < max_hp
                || unit.poison_stacks > 0
                || unit.burn_ticks > 0
                || unit.frozen_ticks > 0
                || unit.is_on_acid()
        }
        HealthBars::Never => false,
    }
}

/// Sections 10.6 and 12.9: the health bar, 2 r wide and r / 4 high (never
/// less than 3 pixels), r / 2 above the shape, upright on the screen. Its
/// length shows HP: light on the ink of the pattern. Its outline, a pixel
/// outside it, is whole at half HP and above, and notched below. A poisoned
/// unit's mark stands at its left end and a burning unit's at its right,
/// and the zigzag of a unit on acid under it.
/// An intangible unit's bar is hollow: nothing is inside it but a line
/// where the HP ends; a reviving unit's fills over nothing as its HP rises.
fn paint_health_bar(canvas: &mut Canvas, drawn: &DrawnUnit<'_>, max_hp: Fx) {
    let p = proportions();
    let radius = look(drawn.unit.kind).radius * canvas.pixels_per_unit();
    let [x, y] = canvas.to_screen(drawn.centre);
    let (width, height) = (
        p.health_bar_width * radius,
        (p.health_bar_height * radius).max(p.health_bar_min_px),
    );
    let bottom = y - radius - p.health_bar_gap * radius;
    let (left, right, top) = (x - width / 2.0, x + width / 2.0, bottom - height);
    if !canvas.is_visible([x, (top + bottom) / 2.0], width) {
        return;
    }
    let share = share_of(fx(drawn.unit.hp), fx(max_hp));
    let light = Rgba::opaque(world_colours().light);
    let line = canvas.px(BAR_OUTLINE);
    let hp_end = left + width * share;
    if !drawn.unit.is_intangible() {
        let ink = Rgba::opaque(world_colours().pattern_ink);
        canvas.screen_rect(left, top, right, bottom, ink);
    }
    let hp_start = if drawn.unit.is_intangible() && !drawn.unit.is_reviving() {
        (hp_end - line).max(left)
    } else {
        left
    };
    canvas.screen_rect(hp_start, top, hp_end, bottom, light);

    canvas.screen_rect(left - line, top - line, left, bottom + line, light);
    canvas.screen_rect(right, top - line, right + line, bottom + line, light);
    let notches = if share < 0.5 {
        let notch = (width / 9.0).max(canvas.px(NOTCH_MIN));
        vec![
            left + width / 3.0 - notch / 2.0,
            left + 2.0 * width / 3.0 - notch / 2.0,
        ]
        .into_iter()
        .map(|start| (start, start + notch))
        .collect()
    } else {
        Vec::new()
    };
    for (from, to) in pieces_between(left, right, &notches) {
        canvas.screen_rect(from, top - line, to, top, light);
        canvas.screen_rect(from, bottom, to, bottom + line, light);
    }

    // Section 12.9: the marks are twice the bar's height each way, just
    // outside the outline at their end, their middle at the bar's
    // mid-height. Two shapes on two sides: neither relies on colour.
    let size = p.status_mark * height;
    let middle = (top + bottom) / 2.0;
    if drawn.unit.poison_stacks > 0 {
        let mark = poison_mark([left - line - size / 2.0, middle], size);
        canvas.triangle(mark, light);
    }
    if drawn.unit.burn_ticks > 0 {
        let mark = burn_mark([right + line + size / 2.0, middle], size);
        canvas.triangles(&mark, light);
    }
    if drawn.unit.is_on_acid() {
        // "Its top a pixel under the bar's outline and its middle under the
        // bar's": four strokes, down, up, down and up.
        let stroke = ACID_MARK_WIDTH * height / 4.0;
        let highest = bottom + 2.0 * line;
        let corner = |index: u8| {
            let low = if index % 2 == 1 { height } else { 0.0 };
            [x + stroke * (f32::from(index) - 2.0), highest + low]
        };
        for index in 0..4 {
            let thickness = canvas.px(ACID_MARK_THICKNESS);
            canvas.line(corner(index), corner(index + 1), thickness, light);
        }
    }
}

/// Section 12.9: the poison mark, a filled triangle pointing down, `size`
/// wide and high about `centre`, in physical pixels.
fn poison_mark(centre: [f32; 2], size: f32) -> Triangle {
    let [x, y] = centre;
    let half = size / 2.0;
    [[x - half, y - half], [x + half, y - half], [x, y + half]]
}

/// Section 12.9: the burn mark, a filled chevron pointing up: a triangle
/// `size` wide and high about `centre` whose base is notched to its centre.
fn burn_mark(centre: [f32; 2], size: f32) -> [Triangle; 2] {
    let [x, y] = centre;
    let half = size / 2.0;
    let tip = [x, y - half];
    [
        [tip, [x - half, y + half], centre],
        [tip, centre, [x + half, y + half]],
    ]
}

/// The stretches from `from` to `to` that are left when `gaps`, in order
/// and inside it, are cut out.
fn pieces_between(from: f32, to: f32, gaps: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut pieces = Vec::new();
    let mut start = from;
    for &(gap_start, gap_end) in gaps {
        pieces.push((start, gap_start));
        start = gap_end;
    }
    pieces.push((start, to));
    pieces
}

/// Section 12.9: a projectile in its team's colour (section 12.6), never
/// smaller than 2 pixels: a bullet is a dot, a laser a line along its
/// direction, a rocket a diamond along it; and a pulse is a ring, never
/// smaller than 3 pixels. Like a unit it is drawn between
/// ticks (section 6.8): its step behind its position, blended forward by
/// the fraction of a tick.
fn paint_projectile(
    canvas: &mut Canvas,
    world: &World<'_>,
    projectile: &Projectile,
    fraction: f32,
) {
    let p = proportions();
    let step = point(projectile.step);
    let behind = 1.0 - fraction.clamp(0.0, 1.0);
    let centre = canvas.to_screen(sub(point(projectile.pos), step.map(|d| d * behind)));
    let scale = canvas.pixels_per_unit();
    let at_least = |world_units: f32| (world_units * scale).max(p.projectile_min_px);
    let colour = team_paint(&world.team_entries, projectile.attacker.owner(), 1.0).fill;
    let along = direction([0.0, 0.0], canvas.transform().direction(step)).unwrap_or_else(|| {
        let x = canvas.transform().direction([1.0, 0.0]);
        [x[0] / scale, x[1] / scale]
    });
    let reach = at_least(
        p.laser_length
            .max(p.rocket_length)
            .max(2.0 * p.bullet_radius)
            .max(2.0 * p.pulse_radius),
    )
    .max(p.pulse_min_px);
    if !canvas.is_visible(centre, reach) {
        return;
    }
    let ahead = |length: f32| [along[0] * length, along[1] * length];
    match projectile.kind {
        ProjectileKind::Bullet => {
            canvas.disc(centre, at_least(2.0 * p.bullet_radius) / 2.0, colour);
        }
        ProjectileKind::Laser => {
            let half = ahead(at_least(p.laser_length) / 2.0);
            let width = at_least(p.laser_width);
            canvas.line(sub(centre, half), add(centre, half), width, colour);
        }
        // No projectile of the state is instant (R8.11): its shot is a line
        // of `paint_shots`.
        ProjectileKind::InstantShot => {}
        // Nor is any a canister (R17.18): it is a ground with a delay, drawn
        // by `paint_canister`.
        ProjectileKind::Canister => {}
        // "summon" is no projectile of the state (R21.12).
        ProjectileKind::Summon => {}
        ProjectileKind::Pulse => {
            // A ring whose outer edge is at its radius; like the others it
            // has a least size, 3 pixels across.
            let radius = (2.0 * p.pulse_radius * scale).max(p.pulse_min_px) / 2.0;
            let width = canvas.px(THIN_RING_WIDTH).min(radius);
            canvas.ring(centre, radius - width / 2.0, width, colour);
        }
        ProjectileKind::Rocket => {
            let half_length = ahead(at_least(p.rocket_length) / 2.0);
            let half_width = at_least(p.rocket_width) / 2.0;
            let side = [-along[1] * half_width, along[0] * half_width];
            canvas.quad(
                [
                    add(centre, half_length),
                    add(centre, side),
                    sub(centre, half_length),
                    sub(centre, side),
                ],
                colour,
            );
        }
    }
}
