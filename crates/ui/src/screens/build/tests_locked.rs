//! Package 54's tests of the Build screen: the screen after Lock in
//! (SPECS.md section 10.5, "Locked in"; UI21, AC106) and the timer alert
//! (section 10.1, "The timer alert"; UI24, AC112). The module is a child of
//! `tests.rs` and uses its driver and helpers.

use super::*;
use crate::base::theme::{COLOURS, colour};

/// A harness whose plan holds one Chaff pack and is locked in.
fn locked() -> Harness<'static, Driver> {
    locked_with(|_| {})
}

/// The same, after `setup`.
fn locked_with(setup: impl FnOnce(&mut Driver)) -> Harness<'static, Driver> {
    started(|driver| {
        driver.place(UnitKind::Chaff, 100, 300, false);
        driver.stage = BuildStage::LockedIn;
        setup(driver);
    })
}

/// Whether the shop's stat block is showing.
fn stat_block_shown(harness: &Harness<'_, Driver>) -> bool {
    let block = egui::Id::unique("build_shop_stat_block");
    harness.ctx.memory(|memory| {
        memory
            .areas()
            .visible_last_frame(&egui::LayerId::new(egui::Order::Tooltip, block))
    })
}

/// The opacity the last frame painted `words` at, wherever it painted
/// them.
fn opacities(harness: &Harness<'_, Driver>, words: &str) -> Vec<f32> {
    painted_texts(harness)
        .into_iter()
        .filter(|text| text.words == words)
        .map(|text| text.opacity)
        .collect()
}

/// The opacity the last frame painted the shop item named `words` at: the
/// texts left of the arena view, since a pack's label on the field is its
/// name alone (A196) and is never faded.
fn shop_opacities(harness: &Harness<'_, Driver>, words: &str) -> Vec<f32> {
    let field_left = harness.state().out.arena_view.x;
    painted_texts(harness)
        .into_iter()
        .filter(|text| text.words == words && text.rect.center().x < field_left)
        .map(|text| text.opacity)
        .collect()
}

// ---------------------------------------------------------------------------
// After Lock in (section 10.5, "Locked in"; UI21).
// ---------------------------------------------------------------------------

/// AC106, its first half: after Lock in the Build screen still shows the
/// shop's stat block for a hovered item, the info box of a selected pack
/// with its tiles' cards and the gains of a level, and the range circles
/// of a hovered pack. The same holds in the wait for plans.
#[test]
fn ac106_after_lock_in_the_screen_still_shows_what_it_showed() {
    for stage in [BuildStage::LockedIn, BuildStage::WaitingForPlans] {
        let mut harness = locked_with(|driver| {
            strikers_xp(driver, 1_560);
            driver.stage = stage;
        });
        // The shop, with every item, and its stat block.
        for name in ["Shop", "Chaff", "Strikers", "Artillery"] {
            assert!(shows(&harness, name), "{name}");
        }
        assert!(!stat_block_shown(&harness));
        let item = harness.get_by_label("Strikers").rect().center();
        hover(&mut harness, item);
        assert!(stat_block_shown(&harness), "{stage:?}");

        // A pack is selected by a click, and its info box read.
        let strikers = harness.state().match_state.players[0].packs[0].centre;
        let at = on_screen(
            &harness,
            crate::base::pieces::world_units(strikers.x),
            crate::base::pieces::world_units(strikers.y),
        );
        click_at(&mut harness, at, PointerButton::Primary, false);
        assert_eq!(selection(&harness), vec![STRIKERS], "{stage:?}");
        for words in ["Lv 1", "XP 1,560 / 1,440", "Techs", "Last round"] {
            assert!(shows(&harness, words), "{words}");
        }
        // A tile's card, with its cost and effect and no second reason.
        assert!(!card_shown(&harness));
        let range = tile(&harness, "Range II").rect().center();
        hover(&mut harness, range);
        assert!(card_shown(&harness), "{stage:?}");
        assert!(shows(&harness, "400 gold"));
        assert!(shows(&harness, "Attack range +20."));
        assert_eq!(harness.state().screen.notice, None);
        // The gains of a level while Level up is hovered.
        assert!(!shows(&harness, "+600"));
        let level_up = tile(&harness, "Level up · 200").rect().center();
        hover(&mut harness, level_up);
        for gain in ["+600", "+210", "+131.25"] {
            assert!(shows(&harness, gain), "{gain}, {stage:?}");
        }
        // The range circles of the selected and of the hovered pack.
        let artillery = on_screen(&harness, 700.0, 500.0);
        hover(&mut harness, artillery);
        assert_eq!(
            harness.state().out.world.ranges,
            vec![
                (STRIKERS, Fx::from_int(200), Fx::ZERO),
                (id(1, 1), Fx::from_int(400), Fx::from_int(150)),
            ],
            "{stage:?}"
        );
        // Nothing of it was an edit.
        assert!(harness.state().commands.is_empty(), "{stage:?}");
    }
}

/// AC106, its second half: after Lock in a click on a shop item, a tile,
/// Level up, Undo, Rotate or Sell changes neither the plan nor the gold and
/// shows "Locked in" in place of the hint line, with the warning sign.
#[test]
fn ac106_a_click_on_a_control_that_edits_changes_nothing_and_says_locked_in() {
    for control in [
        "Chaff",
        "Strikers",
        "Range II",
        "Armour Pierce",
        "Level up · 200",
        "Undo",
        "Rotate",
        "Refund",
        "Sell 1 / 1",
        "Sell · 200",
    ] {
        let mut harness = locked_with(|driver| {
            strikers_xp(driver, 1_560);
            driver.screen.selection = vec![STRIKERS];
        });
        let plan = harness.state().draft.plan().clone();
        let gold = |harness: &Harness<'_, Driver>| {
            let driver = harness.state();
            session::draft::gold_left(&driver.match_state, Slot(0), driver.draft.plan())
        };
        let before = gold(&harness);
        assert!(!shows_warning(&harness, "Locked in"), "{control}");
        assert!(harness.query_by_label_contains("Wheel: zoom").is_some());
        let at = harness
            .get_by_role_and_label(egui::accesskit::Role::Button, control)
            .rect()
            .center();
        click_at(&mut harness, at, PointerButton::Primary, false);
        assert!(harness.state().commands.is_empty(), "{control}");
        assert_eq!(harness.state().draft.plan(), &plan, "{control}");
        assert_eq!(gold(&harness), before, "{control}");
        assert!(shows_warning(&harness, "Locked in"), "{control}");
        assert!(
            harness.query_by_label_contains("Wheel: zoom").is_none(),
            "{control}"
        );
        // For 5 seconds; then the hint line is back.
        harness.state_mut().fixture.now_ms += NOTICE_MS - 1;
        harness.run_ok();
        assert!(shows_warning(&harness, "Locked in"), "{control}");
        harness.state_mut().fixture.now_ms += 1;
        harness.run_ok();
        assert!(!shows_warning(&harness, "Locked in"), "{control}");
        assert!(harness.query_by_label_contains("Wheel: zoom").is_some());
    }
}

/// Section 10.5, "Locked in": a control that edits keeps its stop, so the
/// keyboard focus that stands on Rotate when the plan is locked in stays on
/// it.
#[test]
fn section_10_5_focus_on_a_toolbar_button_survives_lock_in() {
    let mut harness = started(|_| {});
    let at = harness
        .get_by_role_and_label(egui::accesskit::Role::Button, "Chaff")
        .rect()
        .center();
    click_at(&mut harness, at, PointerButton::Primary, false);
    assert_eq!(harness.state().screen.selection, vec![PackId(7)]);
    let mut steps = 0;
    while focused_label(&harness).as_deref() != Some("Rotate") {
        key(&mut harness, Modifiers::NONE, Key::Tab);
        steps += 1;
        assert!(steps < 40, "Rotate is a stop while planning");
    }
    harness.state_mut().stage = BuildStage::LockedIn;
    harness.run_ok();
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Rotate"));
    // Enter on it, with a pack of this round selected, turns nothing.
    let plan = harness.state().draft.plan().clone();
    let sent = harness.state().commands.len();
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().draft.plan(), &plan);
    assert_eq!(harness.state().commands.len(), sent);
    assert!(shows_warning(&harness, "Locked in"));
}

/// Section 10.5, "Locked in", "Controls that edit": each keeps its stop in
/// the Tab order and can be focused, Undo with nothing to undo and Rotate
/// and Refund with no pack of this round selected too (P54.5); Lock in is
/// disabled, so it is no stop. Enter on one changes nothing and says
/// "Locked in".
#[test]
fn section_10_5_locked_in_the_controls_keep_their_stops() {
    // Nothing bought, nothing selected: while planning Undo, Rotate and
    // Refund are disabled and no stops.
    let mut harness = started(|driver| driver.stage = BuildStage::LockedIn);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    let stops = tab_cycle(&mut harness).expect("a full cycle");
    let labels: Vec<_> = stops.iter().map(|stop| stop.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Field",
            "Sell 1 / 1",
            "Undo",
            "Grid",
            "Rotate",
            "Refund",
            "Units",
            "Chaff"
        ]
    );
    for name in ["Undo", "Rotate", "Refund"] {
        while focused_label(&harness).as_deref() != Some(name) {
            key(&mut harness, Modifiers::NONE, Key::Tab);
        }
        key(&mut harness, Modifiers::NONE, Key::Enter);
        assert!(harness.state().commands.is_empty(), "{name}");
        assert!(shows_warning(&harness, "Locked in"), "{name}");
        assert_eq!(focused_label(&harness).as_deref(), Some(name));
        harness.state_mut().fixture.now_ms += NOTICE_MS;
        harness.run_ok();
        assert!(!shows_warning(&harness, "Locked in"), "{name}");
    }
    // The shop is still one stop whose items the arrow keys reach, and
    // Enter on one buys nothing.
    while focused_label(&harness).as_deref() != Some("Chaff") {
        key(&mut harness, Modifiers::NONE, Key::Tab);
    }
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused_label(&harness).as_deref(), Some("Skirmishers"));
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(harness.state().commands.is_empty());
    assert!(harness.state().draft.plan().packs.is_empty());
    assert!(shows_warning(&harness, "Locked in"));
    // The focused item shows its stat block, as while planning.
    assert!(stat_block_shown(&harness));

    // With a pack selected the info box is a stop after the field, at
    // Level up, and its tiles are reached by the arrow keys.
    let mut harness = locked_with(|driver| driver.screen.selection = vec![STRIKERS]);
    key(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Sell 1 / 1"));
    key(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Level up · 200"));
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(shows_warning(&harness, "Locked in"));
    key(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Sell · 200"));
    key(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Range II"));
    assert!(card_shown(&harness));
    harness.state_mut().fixture.now_ms += NOTICE_MS;
    harness.run_ok();
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(shows_warning(&harness, "Locked in"));
    assert!(harness.state().commands.is_empty());
    key(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Undo"));
}

/// Section 10.5, "Locked in": a control that edits is drawn as a control
/// that cannot be used (section 10.1: whole, at 50% opacity) and keeps its
/// place and its tooltip; Grid, which edits nothing, is drawn as before.
#[test]
fn section_10_5_locked_in_the_controls_are_faded_in_their_places() {
    let names = ["Undo", "Grid", "Rotate", "Refund", "Chaff", "Strikers"];
    let places = |harness: &Harness<'_, Driver>| {
        names.map(|name| {
            harness
                .get_by_role_and_label(egui::accesskit::Role::Button, name)
                .rect()
        })
    };
    let planning = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let mut harness = locked();
    assert_eq!(places(&harness), places(&planning));
    for name in ["Undo", "Rotate", "Refund"] {
        assert_eq!(opacities(&harness, name), [0.5], "{name}");
    }
    for name in ["Chaff", "Strikers", "Artillery"] {
        assert_eq!(shop_opacities(&harness, name), [0.5], "{name}");
    }
    assert_eq!(opacities(&harness, "Grid"), [1.0]);
    assert_eq!(shop_opacities(&planning, "Chaff"), [1.0]);
    // A tile that could buy a level and Level up are faded too; the box's
    // own texts are not.
    let mut harness_box = locked_with(|driver| driver.screen.selection = vec![STRIKERS]);
    assert_eq!(opacities(&harness_box, "Level up · 200"), [0.5]);
    assert_eq!(opacities(&harness_box, "Techs"), [1.0]);
    // The cost in the corner of the Armour tile: 400 gold for a second
    // tech, faded with its tile.
    let armour = tile(&harness_box, "Armour I").rect();
    let in_tile: Vec<f32> = painted_texts(&harness_box)
        .into_iter()
        .filter(|text| armour.expand(1.0).contains_rect(text.rect))
        .map(|text| text.opacity)
        .collect();
    assert!(!in_tile.is_empty());
    assert!(in_tile.iter().all(|&opacity| opacity == 0.5), "{in_tile:?}");
    harness_box.run_ok();

    // The tooltip names the key, as while planning.
    let rotate = harness.get_by_label("Rotate").rect().center();
    hover(&mut harness, rotate);
    harness.run_ok();
    assert!(
        harness.query_by_label_contains("Rotate (R)").is_some(),
        "the tooltip"
    );
}

/// Section 10.5, "Locked in": Lock in reads "Locked in" and is disabled;
/// the button is as wide as the longer of its two texts needs, so it and
/// the hint line keep their places.
#[test]
fn section_10_5_lock_in_reads_locked_in_and_keeps_its_place() {
    let mut harness = started(|_| {});
    let lock = |harness: &Harness<'_, Driver>, name: &str| {
        let node = harness.get_by_role_and_label(egui::accesskit::Role::Button, name);
        (node.rect(), node.accesskit_node().is_disabled())
    };
    let (before, disabled) = lock(&harness, "Lock in");
    assert!(!disabled);
    let sell = harness.get_by_label("Sell").rect();
    act(&mut harness, &[Action::BuildLockIn]);
    harness.run_ok();
    assert!(harness.query_by_label("Lock in").is_none());
    let (after, disabled) = lock(&harness, "Locked in");
    assert!(disabled);
    assert_eq!(after, before);
    assert_eq!(harness.get_by_label("Sell").rect(), sell);
    // A click on it does nothing and says nothing.
    click_at(&mut harness, after.center(), PointerButton::Primary, false);
    assert_eq!(harness.state().commands, vec![Command::LockIn]);
    assert_eq!(harness.state().screen.notice, None);
}

/// Section 10.5, "Locked in" (P54.1): a tile that buys nothing while
/// planning either, one of a tech with no further level or of another
/// player's pack, is drawn as while planning, and a click on it shows
/// nothing; its card still opens.
#[test]
fn p54_1_a_tile_that_buys_nothing_is_as_while_planning() {
    // Range at its third level: nothing more to buy.
    let mut harness = locked_with(|driver| {
        range_levels(driver, 3);
        driver.screen.selection = vec![STRIKERS];
    });
    let range = tile(&harness, "Range III").rect();
    let level: Vec<_> = painted_texts(&harness)
        .into_iter()
        .filter(|text| range.expand(1.0).contains_rect(text.rect))
        .collect();
    assert!(level.iter().any(|text| text.words == "III"), "{level:?}");
    assert!(level.iter().all(|text| text.opacity == 1.0), "{level:?}");
    click_at(&mut harness, range.center(), PointerButton::Primary, false);
    assert_eq!(harness.state().screen.notice, None);
    assert!(card_shown(&harness));
    assert!(shows(&harness, "Owned"));

    // Halcyon's Artillery, with the Armour they own.
    let mut harness = locked_with(|driver| driver.screen.selection = vec![id(1, 1)]);
    let armour = tile(&harness, "Armour I").rect();
    let painted: Vec<_> = painted_texts(&harness)
        .into_iter()
        .filter(|text| armour.expand(1.0).contains_rect(text.rect))
        .collect();
    assert!(!painted.is_empty());
    assert!(
        painted.iter().all(|text| text.opacity == 1.0),
        "{painted:?}"
    );
    click_at(&mut harness, armour.center(), PointerButton::Primary, false);
    assert_eq!(harness.state().screen.notice, None);
    assert!(harness.state().commands.is_empty());
}

/// Section 10.5, the info box's first line and its list for several packs
/// (A196): the round a pack was bought is written nowhere in the box, for
/// an own pack, another player's, a pack of this round and several packs.
#[test]
fn a196_the_info_box_writes_no_round() {
    for chosen in [
        vec![STRIKERS],
        vec![id(1, 1)],
        vec![FIRST_NEW],
        vec![STRIKERS, RANGERS, FIRST_NEW],
    ] {
        let harness = started(|driver| {
            driver.edit(buy(UnitKind::Chaff));
            driver.screen.selection = chosen.clone();
        });
        let cover = harness.state().out.arena_covers[0];
        let box_rect = egui::Rect::from_min_size(
            egui::pos2(cover.x, cover.y),
            egui::vec2(cover.width, cover.height),
        );
        let words = painted_in(&harness, box_rect);
        assert!(!words.is_empty());
        assert!(
            words.iter().all(|text| !text.contains("· R")),
            "{chosen:?}: {words:?}"
        );
    }
    // The text table holds no round mark for the box.
    assert!(
        texts::ALL
            .iter()
            .all(|text| text.key != "build.box.bought_in")
    );
}

// ---------------------------------------------------------------------------
// The timer alert (section 10.1; UI24).
// ---------------------------------------------------------------------------

/// The words of the alert.
const ALERT: &str = "Time is running out";

/// A harness whose build timer has `ms` left, after `setup`.
fn timed(ms: u32, setup: impl FnOnce(&mut Driver)) -> Harness<'static, Driver> {
    started(|driver| {
        driver.timer_left_ms = Some(ms);
        setup(driver);
    })
}

/// The arena view of the last frame, in points.
fn arena(harness: &Harness<'_, Driver>) -> egui::Rect {
    let view = harness.state().out.arena_view;
    egui::Rect::from_min_size(
        egui::pos2(view.x, view.y),
        egui::vec2(view.width, view.height),
    )
}

/// What the last frame painted of the alert: its words, and its time, the
/// larger of the two places `time` is painted (the other is the top bar's).
fn alert(harness: &Harness<'_, Driver>, time: &str) -> Option<(PaintedAlert, egui::Rect)> {
    let painted = painted_texts(harness);
    let words = painted.iter().find(|text| text.words == ALERT)?;
    let view = arena(harness);
    let time = painted
        .iter()
        .filter(|text| text.words == time && view.contains_rect(text.rect))
        .max_by(|a, b| a.rect.height().total_cmp(&b.rect.height()))?;
    Some((
        PaintedAlert {
            words: words.rect,
            time: time.rect,
            colour: words.colour,
        },
        view,
    ))
}

/// The alert as painted.
struct PaintedAlert {
    words: egui::Rect,
    time: egui::Rect,
    colour: egui::Color32,
}

/// AC112: with a build timer running, the top bar's warning and, with
/// Timer alert on, the alert show from 0:15 to 0:00 and not before.
#[test]
fn ac112_the_warning_and_the_alert_show_from_0_15() {
    for (ms, time) in [(41_000, "0:41"), (15_001, "0:16")] {
        let harness = timed(ms, |_| {});
        assert!(alert(&harness, time).is_none(), "{ms} ms");
        assert!(!shows_warning(&harness, time), "{ms} ms");
        assert!(warning_signs(&harness).is_empty(), "{ms} ms");
    }
    for (ms, time) in [
        (15_000, "0:15"),
        (12_500, "0:13"),
        (11_800, "0:12"),
        (11_000, "0:11"),
        (1, "0:01"),
        (0, "0:00"),
    ] {
        let harness = timed(ms, |_| {});
        // The top bar's time, with its sign, and the alert's words, with
        // theirs, in the warning colour.
        assert!(shows_warning(&harness, time), "{ms} ms");
        assert!(shows_warning(&harness, ALERT), "{ms} ms");
        assert_eq!(warning_signs(&harness).len(), 2, "{ms} ms");
        let (painted, _) = alert(&harness, time).expect("the alert");
        assert_eq!(painted.colour, colour(COLOURS.warning));
    }
    // A phase with no time limit shows neither.
    let harness = started(|driver| driver.timer_left_ms = None);
    assert!(
        !painted_texts(&harness)
            .iter()
            .any(|text| text.words == ALERT)
    );
    assert!(warning_signs(&harness).is_empty());
}

/// AC112: the alert stands in the upper middle of the arena view until the
/// timer shows 0:12, with the time at 64 points under the words, and in the
/// upper right corner from half a second later, with the time at 28 points
/// beside the words; between the two it is on its way. With reduced motion
/// it is in the corner at once.
#[test]
fn ac112_the_alert_stands_in_the_middle_then_in_the_corner() {
    for (ms, time) in [(15_000, "0:15"), (13_200, "0:14"), (12_001, "0:13")] {
        let harness = timed(ms, |_| {});
        let (painted, view) = alert(&harness, time).expect("the alert");
        // The sign and the words on one line, centred: the sign's 22
        // points and a gap stand left of the words.
        let sign = warning_signs(&harness)
            .into_iter()
            .find(|sign| view.contains_rect(*sign))
            .expect("the alert's sign");
        let middle = (sign.left() + painted.words.right()) / 2.0;
        assert!((middle - view.center().x).abs() <= 2.0, "{ms} ms");
        let top = view.top() + view.height() / 4.0;
        assert!((sign.top().min(painted.words.top()) - top).abs() <= 3.0);
        // The time is centred under them, at 64 points.
        assert!((painted.time.center().x - view.center().x).abs() <= 2.0);
        assert!(painted.time.top() >= painted.words.bottom() - 2.0);
        // 64 points: the ink of its digits is about 46 points high.
        assert!(painted.time.height() > 42.0, "{:?}", painted.time);
    }
    for (ms, time) in [(11_500, "0:12"), (11_000, "0:11"), (3_000, "0:03")] {
        let harness = timed(ms, |_| {});
        let (painted, view) = alert(&harness, time).expect("the alert");
        // One line: the words, then the time at 28 points, whose backing
        // (12 points beyond them) is 10 points from the view's top and
        // right edges.
        // The rectangles are the ink's, a little inside the text's own: a
        // last digit 1 leaves 5 points free at its right.
        let right = view.right() - 22.0;
        assert!((right - 8.0..=right).contains(&painted.time.right()));
        let top = view.top() + 22.0;
        assert!((top..=top + 12.0).contains(&painted.time.top()), "{ms}");
        assert!(painted.time.height() > 16.0 && painted.time.height() < 26.0);
        assert!(painted.words.right() < painted.time.left());
        assert!(painted.words.center().y > painted.time.top());
        assert!(painted.words.center().y < painted.time.bottom());
        assert!(painted.words.height() < painted.time.height());
    }
    // On its way: between the two places and sizes.
    let harness = timed(11_750, |_| {});
    let (painted, view) = alert(&harness, "0:12").expect("the alert");
    assert!(painted.time.center().x > view.center().x + 50.0);
    assert!(painted.time.right() < view.right() - 30.0);
    assert!(painted.time.height() > 26.0 && painted.time.height() < 42.0);
    // Reduced motion: in the corner from the first moment.
    let harness = timed(15_000, |driver| {
        driver.fixture.settings.interface.reduced_motion = true;
    });
    let (painted, view) = alert(&harness, "0:15").expect("the alert");
    let right = view.right() - 22.0;
    assert!((right - 8.0..=right).contains(&painted.time.right()));
    assert!(painted.time.height() < 26.0);
}

/// AC112: the alert is not shown after Lock in, in the wait for plans, or
/// with the setting off; the top bar's warning shows all the same.
#[test]
fn ac112_no_alert_after_lock_in_or_with_the_setting_off() {
    /// Why no alert shows.
    #[derive(Clone, Copy, Debug)]
    enum Without {
        SettingOff,
        LockedIn,
        WaitingForPlans,
    }
    for why in [
        Without::SettingOff,
        Without::LockedIn,
        Without::WaitingForPlans,
    ] {
        for (ms, time) in [(14_000, "0:14"), (5_000, "0:05")] {
            let harness = timed(ms, |driver| match why {
                Without::SettingOff => driver.fixture.settings.interface.timer_alert = false,
                Without::LockedIn => driver.stage = BuildStage::LockedIn,
                Without::WaitingForPlans => driver.stage = BuildStage::WaitingForPlans,
            });
            let painted = painted_texts(&harness);
            assert!(
                !painted.iter().any(|text| text.words == ALERT),
                "{why:?}, {ms} ms"
            );
            assert!(shows_warning(&harness, time), "{why:?}, {ms} ms");
            assert_eq!(warning_signs(&harness).len(), 1, "{why:?}, {ms} ms");
        }
    }
    // Locking in takes it away at once.
    let mut harness = timed(14_000, |_| {});
    assert!(alert(&harness, "0:14").is_some());
    act(&mut harness, &[Action::BuildLockIn]);
    harness.run_ok();
    assert!(alert(&harness, "0:14").is_none());
}

/// AC112: the alert takes no pointer: a click at its place reaches the
/// field, and does there what it does with the setting off. It is under
/// the info box, which is drawn after it.
#[test]
fn ac112_a_click_at_the_alert_s_place_reaches_the_field() {
    let after_click = |on: bool| {
        let mut harness = timed(14_000, |driver| {
            driver.fixture.settings.interface.timer_alert = on;
            driver.screen.selection = vec![id(1, 1)];
        });
        // The middle of the alert's backing: between its words and time.
        let view = arena(&harness);
        let at = egui::pos2(view.center().x, view.top() + view.height() / 4.0 + 30.0);
        if on {
            let (painted, _) = alert(&harness, "0:14").expect("the alert");
            assert!(painted.words.union(painted.time).expand(12.0).contains(at));
        }
        hover(&mut harness, at);
        let hovered = harness.state().out.world.ranges.clone();
        click_at(&mut harness, at, PointerButton::Primary, false);
        (
            selection(&harness),
            hovered,
            harness.state().commands.clone(),
        )
    };
    let (selected, hovered, commands) = after_click(true);
    assert_eq!((selected.clone(), hovered, commands), after_click(false));
    // The click was the field's: it cleared the selection or made a new
    // one, and the Artillery selected before is no longer the selection.
    assert_ne!(selected, vec![id(1, 1)]);

    // In the corner the alert is painted before the info box, which is in
    // the opposite corner; neither covers the other.
    let harness = timed(5_000, |driver| driver.screen.selection = vec![STRIKERS]);
    let (painted, _) = alert(&harness, "0:05").expect("the alert");
    let cover = harness.state().out.arena_covers[0];
    assert!(painted.time.bottom() < cover.y);
}
