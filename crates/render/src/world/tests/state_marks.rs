//! Sections 10.6, 12.9 and 21.6 (UI29, AC138): the marks of an intangible,
//! a reviving, a shrouded, a bulked-up and a hasted unit.

use settings::HealthBars;
use sim::{Fx, UnitKind};

use super::*;
use crate::look::{proportions, world_colours};

const CENTRE: [f32; 2] = [500.0, 500.0];

/// `kind` of slot 0 at (500, 500), facing +x at an enemy far to the right,
/// with `change` made to it.
fn one(kind: UnitKind, change: impl Fn(&mut Unit)) -> BattleState {
    let mut first = unit(id(0, 1), kind, CENTRE);
    first.target = id(1, 1);
    change(&mut first);
    battle(vec![first, unit(id(1, 1), UnitKind::Chaff, [900.0, 500.0])])
}

/// One frame of `state` at `now_ms`.
fn frame(state: &BattleState, settings: &InterfaceSettings, now_ms: u64) -> DrawList {
    let camera = identity_camera();
    let world = duel_world(battle_scene(state, &[], 0.0, &[]));
    let mut frame = input(&camera, settings, Some(world));
    frame.now_ms = now_ms;
    paint_once(&frame)
}

fn with_bars(health_bars: HealthBars) -> InterfaceSettings {
    InterfaceSettings {
        health_bars,
        ..settings()
    }
}

fn no_bars(state: &BattleState) -> DrawList {
    frame(state, &with_bars(HealthBars::Never), 0)
}

fn from_centre(corners: &[[f32; 2]]) -> (f32, f32) {
    let far = corners.iter().map(|&p| distance(p, CENTRE));
    far.fold((f32::MAX, 0.0), |(low, high), d| (low.min(d), high.max(d)))
}

/// Section 12.9: "An intangible unit (R21.1) is drawn as its outline only:
/// every edge of its shape as a dashed line in its team's colour, 1.5 pixels
/// wide, with no fill, no pattern and no level outline."
#[test]
fn section_12_9_an_intangible_unit_is_a_dashed_outline_without_a_fill() {
    let colour = entry_colour(1);
    let whole = no_bars(&one(UnitKind::Berserker, |_| {}));
    assert_eq!(top_rgb_at(&whole, CENTRE), Some(colour));

    let faded = no_bars(&one(UnitKind::Berserker, |unit| {
        unit.intangible_ticks = 60;
        unit.level = 3;
    }));
    assert_eq!(top_at(&faded, CENTRE), None, "no fill");
    assert!(!painted(&faded, world_colours().level_gold));
    // The star's edge: corners at 15 and at 7.5, each line 0.75 to a side.
    let (low, high) = from_centre(&corners_of(&faded, colour));
    assert!(low > 6.0 && high < 16.0, "{low} to {high}");
    // Dashed: 3 of every 5 pixels of the edge are drawn. The star's ten
    // edges are each sqrt(15^2 + 7.5^2 - 2 x 15 x 7.5 x cos 36) long.
    let edge = (225.0 + 56.25 - 225.0 * 36f32.to_radians().cos()).sqrt();
    let drawn = area_of(&faded, colour) / 1.5;
    assert!(close(drawn, 10.0 * edge * 0.6, 1.0), "{drawn}");

    // A hatched team's pattern is gone with the fill.
    let mut other = one(UnitKind::Chaff, |_| {});
    let mut enemy = unit(id(1, 1), UnitKind::Berserker, [700.0, 500.0]);
    enemy.intangible_ticks = 1;
    other.units[1] = enemy;
    let list = no_bars(&other);
    assert!(painted(&list, entry_colour(2)));
    assert!(!painted(&list, ink()));
}

/// Section 12.9: every kind can be drawn so, as Cross-Training may give the
/// tech to any of them, inside its own circle but for half the line.
#[test]
fn section_12_9_every_kind_has_an_outline() {
    for kind in UnitKind::ALL {
        // Without the Shield's barrier, whose ring is far outside.
        let list = no_bars(&one(kind, |unit| {
            unit.intangible_ticks = 1;
            unit.barrier_hp = Fx::ZERO;
        }));
        let corners = corners_of(&list, entry_colour(1));
        assert!(!corners.is_empty(), "{kind:?}");
        let (_, high) = from_centre(&corners);
        let radius = crate::look::look(kind).radius;
        assert!(
            high > radius - 2.0 && high < radius + 1.0,
            "{kind:?}: {high}"
        );
    }
}

/// Section 12.9: an intangible unit's "health bar is hollow: the bar's
/// outline with nothing inside but a line a pixel wide where its HP ends";
/// a reviving unit is drawn "with its health bar filling: the bar's outline,
/// and its HP in the light marks colour as it rises, over nothing". The
/// Berserker's bar is 30 wide and 3.75 high, its bottom at y 477.5.
#[test]
fn section_12_9_the_bar_is_hollow_while_intangible_and_fills_while_reviving() {
    let light = world_colours().light;
    let half = |unit: &mut Unit| unit.hp = unit.hp.div_int(2);
    let bars = with_bars(HealthBars::Always);
    let inside = |x: f32| [485.0 + x, 475.6];

    let plain = frame(&one(UnitKind::Berserker, half), &bars, 0);
    assert_eq!(top_rgb_at(&plain, inside(5.0)), Some(light));
    assert_eq!(top_rgb_at(&plain, inside(25.0)), Some(ink()));

    let state = one(UnitKind::Berserker, |unit| {
        half(unit);
        unit.intangible_ticks = 30;
    });
    let hollow = frame(&state, &bars, 0);
    assert_eq!(top_at(&hollow, inside(5.0)), None);
    assert_eq!(top_rgb_at(&hollow, inside(14.5)), Some(light), "HP's end");
    assert_eq!(top_at(&hollow, inside(25.0)), None);
    assert_eq!(top_rgb_at(&hollow, inside(-0.5)), Some(light), "outline");
    assert_eq!(top_rgb_at(&hollow, inside(30.5)), Some(light), "outline");

    let state = one(UnitKind::Berserker, |unit| {
        unit.hp = unit.hp.div_int(5);
        unit.revive_ticks = 20;
    });
    let filling = frame(&state, &bars, 0);
    assert_eq!(top_at(&filling, CENTRE), None, "an outline only");
    assert_eq!(top_rgb_at(&filling, inside(1.0)), Some(light));
    assert_eq!(top_rgb_at(&filling, inside(5.5)), Some(light));
    assert_eq!(top_at(&filling, inside(6.5)), None);

    // At 0 HP, as it falls, the bar is empty.
    let state = one(UnitKind::Berserker, |unit| {
        unit.hp = Fx::ZERO;
        unit.revive_ticks = 60;
    });
    assert_eq!(top_at(&frame(&state, &bars, 0), inside(1.0)), None);
}

/// Section 12.9: a reviving unit "has no ring of a frozen unit, unless its
/// `frozen_ticks` is above 0 too".
#[test]
fn section_12_9_a_reviving_unit_has_no_frozen_ring_of_its_own() {
    let light = world_colours().light;
    let reviving = no_bars(&one(UnitKind::Berserker, |unit| unit.revive_ticks = 60));
    assert!(!painted(&reviving, light));
    let both = no_bars(&one(UnitKind::Berserker, |unit| {
        unit.revive_ticks = 60;
        unit.frozen_ticks = 10;
    }));
    assert!(painted(&both, light));
}

/// Section 12.9: "A shrouded unit has a dotted ring just outside its own
/// shape, at 3/2 of its radius, in its team's colour": 12 for a Scout.
#[test]
fn section_12_9_a_shrouded_scout_has_a_dotted_ring() {
    assert_eq!(proportions().state_outline, 1.5);
    let colour = entry_colour(1);
    let area = |list: &DrawList| area_of(list, colour);
    let plain = no_bars(&one(UnitKind::Scout, |unit| unit.elusive = 6));
    let (_, high) = from_centre(&corners_of(&plain, colour));
    assert!(high < 8.1, "stacks alone draw nothing: {high}");

    let list = no_bars(&one(UnitKind::Scout, |unit| unit.shrouded = true));
    let ring: Vec<_> = corners_of(&list, colour)
        .into_iter()
        .filter(|&p| distance(p, CENTRE) > 8.1)
        .collect();
    let (low, high) = from_centre(&ring);
    assert!(low > 11.2 && high < 12.8, "{low} to {high}");
    // Dots of 1.5 in every 4.5 pixels: a third of the ring.
    let ring_area = std::f32::consts::TAU * 12.0 * 1.5;
    let share = (area(&list) - area(&plain)) / ring_area;
    assert!(close(share, 1.0 / 3.0, 0.03), "{share}");
}

/// Section 12.9: "A bulked-up unit has a second outline of its own shape
/// just outside its own, 3/2 as large, in its team's colour: for a Bruiser
/// a second hexagon", clear of a ruby level outline.
#[test]
fn section_12_9_a_bulked_up_bruiser_has_a_second_hexagon() {
    let colour = entry_colour(1);
    let list = no_bars(&one(UnitKind::Bruiser, |unit| {
        unit.bulk_ticks = 1;
        unit.level = 4;
    }));
    // The hexagon's corners at 22.5, the first at the front, and its sides
    // 22.5 cos 30 from the centre.
    let side = 22.5 * 30f32.to_radians().cos();
    for k in 0..6 {
        let at = |radius: f32, turns: f32| {
            let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
            [CENTRE[0] + radius * cos, CENTRE[1] + radius * sin]
        };
        let (corner, middle) = (k as f32 / 6.0, (k as f32 + 0.5) / 6.0);
        assert_eq!(top_rgb_at(&list, at(22.3, corner)), Some(colour), "{k}");
        assert_eq!(top_rgb_at(&list, at(side, middle)), Some(colour), "{k}");
        // Not a circle: beyond its sides nothing is drawn, and between it
        // and the unit there is the level outline or nothing.
        assert_eq!(top_at(&list, at(21.5, middle)), None, "{k}");
        assert_ne!(top_rgb_at(&list, at(side - 1.0, middle)), Some(colour));
    }
    let plain = no_bars(&one(UnitKind::Bruiser, |unit| unit.bulk_used = true));
    let (_, high) = from_centre(&corners_of(&plain, colour));
    assert!(high < 15.1, "{high}");
}

/// Section 12.9: "A unit with haste shows two small open chevrons behind it,
/// one after the other, pointing the way it faces, in the light marks
/// colour; they drift back from it, and with reduced motion they stand
/// still." The Berserker faces +x, so they are to its left, the first tip 19
/// from its centre, as 5/4 of 15 is less than 4 pixels outside it.
#[test]
fn section_12_9_haste_shows_two_chevrons_behind_the_unit() {
    let light = world_colours().light;
    let state = one(UnitKind::Berserker, |unit| unit.haste_ticks = 180);
    let bars = with_bars(HealthBars::Never);
    let chevrons = |list: &DrawList| corners_of(list, light);
    let first = chevrons(&frame(&state, &bars, 0));
    // Two chevrons of two lines of two triangles.
    assert_eq!(first.len(), 2 * 2 * 2 * 3);
    for &[x, y] in &first {
        assert!(x < 500.0 - 18.0 && x > 500.0 - 33.0, "{x}");
        assert!(close(y, 500.0, 7.0), "{y}");
    }
    // Pointing the way it faces: the tip, on the axis, is the nearest.
    let nearest = first.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
    let tip = first.iter().find(|p| p[0] == nearest).expect("a corner");
    assert!(close(tip[1], 500.0, 1.0), "{tip:?}");

    // They drift back, and start again.
    let later = chevrons(&frame(&state, &bars, 200));
    assert!(middle(&later) < middle(&first) - 2.0);
    let again = chevrons(&frame(&state, &bars, 400));
    assert!(close(middle(&again), middle(&first), 0.01));

    let still = InterfaceSettings {
        reduced_motion: true,
        ..bars
    };
    let one_time = chevrons(&frame(&state, &still, 0));
    assert_eq!(one_time.len(), first.len());
    assert_eq!(one_time, chevrons(&frame(&state, &still, 200)));

    let used = one(UnitKind::Berserker, |unit| unit.undying_used = true);
    assert!(!painted(&frame(&used, &bars, 0), light));
}

fn middle(corners: &[[f32; 2]]) -> f32 {
    corners.iter().map(|p| p[0]).sum::<f32>() / corners.len() as f32
}

/// Section 12.9: the ring and the second outline "are never less than 4
/// pixels outside the shape". At 0.2 pixels per unit a Scout is drawn 3
/// pixels in radius, so its ring is at 7.
#[test]
fn section_12_9_far_out_the_ring_keeps_4_pixels_from_the_unit() {
    let camera = camera(CENTRE, 5_000.0, 0.0);
    let settings = with_bars(HealthBars::Never);
    let state = one(UnitKind::Scout, |unit| unit.shrouded = true);
    let world = duel_world(battle_scene(&state, &[], 0.0, &[]));
    let list = paint_once(&input(&camera, &settings, Some(world)));
    let (_, high) = from_centre(&corners_of(&list, entry_colour(1)));
    assert!(close(high, 7.75, 0.1), "{high}");
}
