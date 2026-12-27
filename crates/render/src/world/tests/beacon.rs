//! A player's beacon as the world's drawing shows it (SPECS.md section
//! 20.10, "Moves and beacons"; R20.25, P71.13).

use sim::{PlannedBeacon, RoundPlan};

use super::*;
use crate::frame::{BeaconPreview, PlanningColours, PlanningScene};
use crate::look::Rgb;

const COLOURS: PlanningColours = PlanningColours {
    movable: Rgb::hex(0x7BD88F),
    invalid: Rgb::hex(0xFF8A80),
    selection: Rgb::hex(0xFFD23F),
};

/// From (200, 700) straight to (500, 700) and then to (500, 300).
fn beacon() -> PlannedBeacon {
    PlannedBeacon {
        centre: at(200.0, 700.0),
        bend: at(500.0, 700.0),
        end: at(500.0, 300.0),
    }
}

/// The Build screen of a player without packs, with `held` in the draft and
/// `drawn` being drawn.
fn planning(held: Option<PlannedBeacon>, drawn: Option<BeaconPreview>) -> DrawList {
    let mut state = sim::MatchState {
        layout: LayoutId::Duel,
        wall_layout: WallLayoutId::NONE,
        banned: Vec::new(),
        round: 2,
        players: Vec::new(),
        pack_totals: Vec::new(),
        rules: sim::MatchRules::standard(),
        offer: None,
    };
    state.players.clear();
    let draft = RoundPlan {
        beacon: held.into_iter().collect(),
        ..RoundPlan::default()
    };
    let (camera, settings) = (identity_camera(), settings());
    paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(Scene::Planning(PlanningScene {
            match_state: &state,
            owner: Slot(0),
            draft: &draft,
            owner_after: state.player(Slot(0)),
            first_targets: &[],
            draft_movable: true,
            selection: &[],
            ranges: &[],
            board: None,
            drag: None,
            beacon: drawn,
            grid: false,
            colours: COLOURS,
        }))),
    ))
}

/// How many see-through triangles in `colour` cover `p`.
fn layers(list: &DrawList, p: [f32; 2], colour: Rgb) -> usize {
    all_triangles(list)
        .filter(|(triangle, paint)| paint.a < 255 && paint.rgb() == colour && covers(*triangle, p))
        .count()
}

/// The colour painted last at `p`, when it is opaque.
fn solid(list: &DrawList, p: [f32; 2]) -> Option<Rgb> {
    let (_, paint) = triangles(list)
        .filter(|(triangle, _)| covers(*triangle, p))
        .last()?;
    (paint.a == 255).then(|| paint.rgb())
}

/// "a see-through band as wide as the circle [...] in the owner's colour";
/// "the line itself ends in one arrowhead".
#[test]
fn section_20_10_the_band_and_the_line_of_a_beacon_in_the_draft() {
    let own = entry_colour(1);
    let list = planning(Some(beacon()), None);
    // Beside the line, within 80 of it, and not beyond.
    assert!(layers(&list, [350.0, 630.0], own) >= 1);
    assert_eq!(layers(&list, [350.0, 610.0], own), 0);
    assert!(layers(&list, [570.0, 400.0], own) >= 1);
    // In the circles at the start and the bend: the band alone.
    assert_eq!(layers(&list, [203.0, 741.0], own), 1);
    assert_eq!(layers(&list, [533.0, 733.0], own), 1);
    // The line and the arrowhead at its end.
    assert_eq!(solid(&list, [353.0, 700.4]), Some(own));
    assert_eq!(solid(&list, [500.4, 353.0]), Some(own));
    assert_eq!(solid(&list, [500.4, 288.0]), Some(own));
    assert_ne!(solid(&list, [500.4, 270.0]), Some(own));
}

/// "chevrons [...] point along each leg the way the units go": along the
/// first leg, which goes to the right, a chevron's arms lie further left
/// the further they are from the line.
#[test]
fn section_20_10_the_chevrons_point_the_way_the_units_go() {
    let own = entry_colour(1);
    let list = planning(Some(beacon()), None);
    let starts = |y: f32| {
        let on = |x: f32| layers(&list, [x, y], own) == 2;
        (3200..4000)
            .map(|x| x as f32 / 10.0)
            .find(|&x| !on(x - 0.1) && on(x))
            .expect("a chevron begins")
    };
    let period = |from: f32, to: f32| (from - to).rem_euclid(26.0);
    // Twenty units aside is ten back.
    for side in [-1.0, 1.0] {
        let back = period(starts(700.0 + side * 10.0), starts(700.0 + side * 30.0));
        assert!((back - 10.0).abs() < 0.5, "{back}");
    }
}

/// P71.13: "the leg that is not set yet is dashed; where it cannot be, it
/// is in the warning colour".
#[test]
fn section_20_10_the_leg_that_follows_the_pointer() {
    let drawn = |valid| BeaconPreview {
        centre: at(200.0, 700.0),
        bend: Some(at(500.0, 700.0)),
        end: None,
        valid,
    };
    let own = entry_colour(1);
    let on_line = |list: &DrawList, colour: Rgb| {
        (300..400)
            .filter(|&x| solid(list, [x as f32 + 0.5, 700.4]) == Some(colour))
            .count()
    };
    let list = planning(None, Some(drawn(true)));
    let dashes = on_line(&list, own);
    assert!((40..80).contains(&dashes), "{dashes}");
    let list = planning(None, Some(drawn(false)));
    assert_eq!(on_line(&list, own), 0);
    assert!(on_line(&list, COLOURS.invalid) > 40);
    // The part that is set keeps the player's colour.
    assert_eq!(solid(&list, [200.0, 620.0]), Some(own));
}

/// The band "is drawn where the arena is, and nowhere outside it".
#[test]
fn section_20_10_the_band_ends_at_the_arenas_edge() {
    let near_edge = PlannedBeacon {
        centre: at(30.0, 700.0),
        bend: at(30.0, 500.0),
        end: at(30.0, 300.0),
    };
    let (camera, settings) = (camera([400.0, 500.0], 1_000.0, 0.0), settings());
    let mut state = battle(vec![unit(id(0, 1), UnitKind::Ranger, [600.0, 600.0])]);
    state.players[0].beacon = Some(near_edge);
    let scene = battle_scene(&state, &[], 0.0, &[]);
    let list = paint_once(&input(&camera, &settings, Some(duel_world(scene))));
    let own = entry_colour(1);
    // The arena's edge is at x 100 of the picture.
    assert_eq!(layers(&list, [102.0, 500.0], own), 1);
    assert_eq!(layers(&list, [98.0, 500.0], own), 0);
}

/// "In battle every beacon's band stays for the whole battle, fainter, with
/// arrowheads along its middle in place of the line and the chevrons, in the
/// owner's colour, on the lowest layer of the field".
#[test]
fn section_20_10_the_band_in_battle_is_under_everything() {
    let mut state = battle(vec![unit(id(0, 1), UnitKind::Sentinel, [350.0, 700.0])]);
    state.players[1].beacon = Some(beacon());
    let (camera, settings) = (identity_camera(), settings());
    let scene = battle_scene(&state, &[], 0.0, &[]);
    let list = paint_once(&input(&camera, &settings, Some(duel_world(scene))));
    let theirs = entry_colour(2);
    // One layer beside the middle, no chevrons, and no solid line.
    for x in 300..340 {
        assert_eq!(layers(&list, [x as f32, 640.0], theirs), 1, "{x}");
    }
    let faint = |list: &DrawList| {
        all_triangles(list)
            .filter(|(triangle, paint)| paint.a < 255 && covers(*triangle, [330.0, 640.0]))
            .map(|(_, paint)| paint.a)
            .max()
    };
    assert!(faint(&list) < faint(&planning(Some(beacon()), None)));
    // The band is painted before the unit that stands on it.
    let painted: Vec<Rgba> = triangles(&list).map(|(_, paint)| paint).collect();
    let last_band = painted
        .iter()
        .rposition(|paint| paint.a < 255 && paint.rgb() == theirs);
    let first_unit = painted
        .iter()
        .position(|paint| paint.rgb() == entry_colour(1));
    assert!(last_band.expect("a band") < first_unit.expect("a unit"));
}
