//! Tests of the Draft/ban screen against SPECS.md section 10.4 (with 10.1,
//! 11 and R8.29).

use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use session::Command;
use session::view::{BanStage, BanView, Banner, OnlineView, PhaseView, RevealedBan};
use sim::Slot;
use sim::data::{UnitKind, packs};

use super::*;
use crate::base::access::harness::{
    Fixture, SampleMatch, arrow_walk_across, at_top_centre, check_screen, click, commands,
    driven_harness, focused_label, painted_texts, press, shows, shows_part, shows_warning, stops,
    warning_signs,
};

// ---------------------------------------------------------------------------
// The screen's views.
// ---------------------------------------------------------------------------

fn ban<'a>(picks: &'a [UnitKind], stage: BanStage<'a>) -> PhaseView<'a> {
    PhaseView::Ban(BanView {
        timer_left_ms: Some(18_000),
        picks,
        stage,
    })
}

fn ban_with_timer<'a>(picks: &'a [UnitKind], stage: BanStage<'a>, ms: u32) -> PhaseView<'a> {
    PhaseView::Ban(BanView {
        timer_left_ms: Some(ms),
        picks,
        stage,
    })
}

const BERSERKER_PICKED: [UnitKind; 1] = [UnitKind::Berserker];
const TWO_PICKED: [UnitKind; 2] = [UnitKind::Berserker, UnitKind::Sniper];

// ---------------------------------------------------------------------------
// Texts and data.
// ---------------------------------------------------------------------------

/// The texts name the bans per player of the match's settings (R8.29,
/// A142): M stands for it.
#[test]
fn r8_29_the_texts_name_the_number_of_bans_of_the_match() {
    assert_eq!(fill(&HEADING, &[("M", "3")]), "Choose up to 3 kinds to ban");
    assert_eq!(fill(&BAN_LIMIT, &[("M", "1")]), "You can ban 1");
    assert_eq!(
        fill(&YOUR_BANS, &[(NUMBER, "0"), ("M", "2")]),
        "Your bans: 0 / 2"
    );
}

/// Section 10.4: the role is put together from data: category, melee or
/// projectile, splash, barrier, and "shoots down rockets" for the
/// Interceptor. Expected values from the table of section 12.1 and R8.33.
#[test]
fn section_10_4_the_role_is_put_together_from_data() {
    assert_eq!(role(UnitKind::Berserker), "Swarm, melee");
    assert_eq!(role(UnitKind::Striker), "Ranged, bullet");
    assert_eq!(role(UnitKind::Ranger), "Ranged, laser");
    assert_eq!(role(UnitKind::Artillery), "Ranged, rocket, splash");
    assert_eq!(role(UnitKind::Sentinel), "Frontline, melee, splash");
    assert_eq!(role(UnitKind::Dragoon), "Frontline, bullet");
    assert_eq!(role(UnitKind::Shield), "Support, melee, barrier");
    assert_eq!(
        role(UnitKind::Interceptor),
        "Support, bullet, shoots down rockets"
    );
    assert_eq!(role(UnitKind::Chaff), "Swarm, melee");
    // A159: the Seeder's projectile is the canister, and its splash radius
    // is its ground's.
    assert_eq!(role(UnitKind::Seeder), "Support, canister, splash");
    assert_eq!(role(UnitKind::Sniper), "Ranged, instant");
    assert_eq!(role(UnitKind::Echo), "Ranged, pulse, splash");
    // R21.12: it attacks nothing.
    assert_eq!(role(UnitKind::Summoner), "Support, summons");
}

/// Section 10.4: the detail line holds the role, HP, damage, range, attacks
/// per second, pack size and cost (sections 12.1 and 12.2).
#[test]
fn section_10_4_the_detail_line() {
    assert_eq!(
        detail(UnitKind::Berserker),
        "Swarm, melee   ·   HP 1,000   ·   Damage 135   ·   Range 60   ·   \
         0.75 attacks per second   ·   Pack of 3   ·   200 gold"
    );
    assert!(detail(UnitKind::Ranger).contains("0.375 attacks per second"));
    assert!(detail(UnitKind::Sentinel).contains("HP 2,200"));
    assert!(detail(UnitKind::Sentinel).contains("0.4 attacks per second"));
    assert!(detail(UnitKind::Chaff).contains("Pack of 18   ·   100 gold"));
}

/// Section 10.4 (R21.12): the Summoner has a dash for its damage and, where
/// its attacks per second would stand, what it does.
#[test]
fn r21_12_the_summoners_detail_line() {
    assert_eq!(
        detail(UnitKind::Summoner),
        "Support, summons   ·   HP 1,200   ·   Damage -   ·   Range 200   ·   \
         Summons 4 Thralls every 10 s   ·   Pack of 1   ·   300 gold"
    );
}

/// Section 10.4 (A159): a kind whose damage is 0, the Seeder and the
/// Summoner, shows a dash, "-", where its damage would stand, as in the
/// info box; every other kind's damage is its number.
#[test]
fn a159_a_damage_of_0_is_a_dash_in_the_detail_line() {
    assert_eq!(
        detail(UnitKind::Seeder),
        "Support, canister, splash   ·   HP 900   ·   Damage -   ·   Range 220   ·   \
         0.125 attacks per second   ·   Pack of 2   ·   200 gold"
    );
    assert!(TEXT.contains(&DETAIL_NO_DAMAGE));
    for kind in card_kinds() {
        let dash = detail(kind).contains("Damage -");
        let none = matches!(kind, UnitKind::Seeder | UnitKind::Summoner);
        assert_eq!(dash, none, "{}", kind.name());
        assert!(!detail(kind).contains("Damage 0"), "{}", kind.name());
    }
}

/// Every kind has a name of its own.
#[test]
fn every_kind_is_named() {
    let names: Vec<&str> = UnitKind::ALL.iter().map(|kind| kind_name(*kind)).collect();
    assert_eq!(names[UnitKind::Striker as usize], "Striker");
    assert_eq!(names[UnitKind::Interceptor as usize], "Interceptor");
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), UnitKind::COUNT);
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// R11.8: the screen passes the checks in each of its stages.
#[test]
fn r11_8_the_screen_passes_the_checks() {
    let sample = SampleMatch::new();
    let revealed = [
        RevealedBan {
            slot: Slot(0),
            kind: UnitKind::Berserker,
        },
        RevealedBan {
            slot: Slot(1),
            kind: UnitKind::Artillery,
        },
    ];
    for phase in [
        ban(&[], BanStage::Choosing),
        ban(&BERSERKER_PICKED, BanStage::Choosing),
        ban(&TWO_PICKED, BanStage::Confirmed),
        ban(&BERSERKER_PICKED, BanStage::Revealed(&revealed)),
        // The timer's warning (section 10.1, "Times"; Q300).
        ban_with_timer(&[], BanStage::Choosing, 5_000),
    ] {
        let view = sample.view(phase, OnlineView::default());
        check_screen(&view, State::default, show);
    }
}

/// Section 10.4 (AC145): 16 cards in the order of section 12.2; the cards are one
/// stop, then Confirm bans; focus starts on the first card (section 10.1).
#[test]
fn section_10_4_sixteen_cards_in_order_as_one_stop() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&[], BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(focused_label(&harness).as_deref(), Some("Chaff, Tier 1"));
    assert_eq!(card_kinds().len(), 16);
    assert!(shows(&harness, "Echo, Tier 2"));
    assert!(shows(&harness, "Seeder, Tier 2"));
    assert!(shows(&harness, "Summoner, Tier 3"));
    for row in card_kinds().map(pack) {
        let label = format!("{}, Tier {}", kind_name(row.kind), row.tier);
        assert!(shows(&harness, &label), "no card `{label}`");
    }
    assert_eq!(stops(&mut harness), ["Chaff, Tier 1", "Confirm bans"]);
    assert!(shows(&harness, "Choose up to 2 kinds to ban"));
    assert!(shows(&harness, "0:18"), "the timer");
    assert!(shows(&harness, "Your bans: 0 / 2"));
}

/// Section 10.4, Controls: the arrow keys move between cards, in the order
/// of section 12.2 with Left and Right, by rows with Up and Down; the detail
/// line follows the focused card.
#[test]
fn section_10_4_the_arrow_keys_move_between_cards() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&[], BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows_part(&harness, "Pack of 18"), "Chaff's detail line");
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Skirmisher, Tier 1")
    );
    assert!(
        shows_part(&harness, "Pack of 12"),
        "Skirmisher's detail line"
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(focused_label(&harness).as_deref(), Some("Chaff, Tier 1"));
    // Down: from the row of tier 1 to the row of tier 2, and back up.
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    let below = focused_label(&harness).expect("a card has focus");
    assert!(below.ends_with("Tier 2"), "{below}");
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(focused_label(&harness).as_deref(), Some("Chaff, Tier 1"));
    // Right from the last card of the order stays on it.
    for _ in 0..20 {
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Summoner, Tier 3"));
}

/// R11.8 (b) with section 10.1: Left and Right reach every card, in the
/// order of section 12.2, and stop at the first and the last; a banned card
/// is reached like any other.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_card() {
    let sample = SampleMatch::new();
    let view = sample.view(
        ban(&BERSERKER_PICKED, BanStage::Choosing),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let cards = arrow_walk_across(&mut harness).expect("a sound group");
    let expected: Vec<String> = card_kinds()
        .map(pack)
        .iter()
        .map(|row| format!("{}, ", kind_name(row.kind)))
        .collect();
    assert_eq!(cards.len(), expected.len(), "{cards:?}");
    for (card, name) in cards.iter().zip(&expected) {
        assert!(card.starts_with(name.as_str()), "{card} for {name}");
    }
}

/// The fills of every card drawn in the last frame: rectangles of a card's
/// size, as painted.
fn card_fills<S>(harness: &Harness<'_, S>) -> Vec<egui::Color32> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Color32>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            egui::Shape::Rect(rect)
                if (rect.rect.size() - CARD_SIZE).length() < 0.01
                    && rect.fill != egui::Color32::TRANSPARENT =>
            {
                out.push(rect.fill);
            }
            _ => {}
        }
    }
    let mut fills = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut fills);
    }
    fills
}

/// Section 10.1, "Disabled controls": once the bans are confirmed the cards
/// lock, so they are drawn whole at 50% opacity, as a disabled control is;
/// while choosing they are drawn at full opacity (R32-b).
#[test]
fn section_10_1_locked_cards_are_drawn_at_half_opacity() {
    let sample = SampleMatch::new();
    for (stage, alpha) in [(BanStage::Choosing, 255), (BanStage::Confirmed, 128)] {
        let view = sample.view(ban(&TWO_PICKED, stage), OnlineView::default());
        let harness = driven_harness(&view, Fixture::default(), show);
        let fills = card_fills(&harness);
        assert_eq!(fills.len(), UnitKind::COUNT, "{stage:?}: {fills:?}");
        for fill in fills {
            assert!(
                fill.a().abs_diff(alpha) <= 1,
                "{stage:?}: a card filled {fill:?}"
            );
        }
    }
}

/// Section 10.4, Controls: Space or Enter toggles a ban.
#[test]
fn section_10_4_space_or_enter_toggles_a_ban() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&[], BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Space);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        commands(&harness),
        [
            Command::ToggleBan(UnitKind::Chaff),
            Command::ToggleBan(UnitKind::Skirmisher)
        ]
    );
}

/// Section 10.4, Choosing: a banned card carries a cross and the word
/// BANNED; a third pick is refused with "You can ban 2", and nothing is
/// sent; taking back a pick is always possible.
#[test]
fn section_10_4_a_third_pick_is_refused() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&TWO_PICKED, BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Berserker, BANNED"));
    assert!(shows(&harness, "Sniper, BANNED"));
    assert!(shows(&harness, "Your bans: 2 / 2"));
    click(&mut harness, "Striker, Tier 2");
    assert!(commands(&harness).is_empty());
    assert!(shows(&harness, "You can ban 2"));
    click(&mut harness, "Sniper, BANNED");
    assert_eq!(commands(&harness), [Command::ToggleBan(UnitKind::Sniper)]);
    assert!(
        !shows(&harness, "You can ban 2"),
        "an accepted toggle clears it"
    );
}

/// Section 10.4, Controls: Enter on Confirm bans confirms.
#[test]
fn section_10_4_confirm_bans() {
    let sample = SampleMatch::new();
    let view = sample.view(
        ban(&BERSERKER_PICKED, BanStage::Choosing),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Confirm bans"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(commands(&harness), [Command::ConfirmBans]);
}

/// Section 10.4, Confirmed: the cards lock and Confirm bans with them; the
/// banner reads "Waiting for the other player" (section 10.1).
#[test]
fn section_10_4_confirmed_locks_the_cards() {
    let sample = SampleMatch::new();
    let online = OnlineView {
        banner: Some(Banner::WaitingForOthers),
        ..OnlineView::default()
    };
    let view = sample.view(ban(&BERSERKER_PICKED, BanStage::Confirmed), online);
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(stops(&mut harness).is_empty(), "nothing can be changed");
    assert!(shows(&harness, "Waiting for the other player"));
    assert!(shows(&harness, "Berserker, BANNED"));
    click(&mut harness, "Chaff, Tier 1");
    assert!(commands(&harness).is_empty());
}

/// Section 10.4 and 10.1 (Q194): Draft/ban has no match top bar, so no LP
/// strip; the banner keeps its place at the top centre of the screen.
#[test]
fn q194_no_top_bar_and_the_banner_at_the_top_centre() {
    let sample = SampleMatch::new();
    let online = OnlineView {
        banner: Some(Banner::Disconnected { slot: Slot(1) }),
        ..OnlineView::default()
    };
    let view = sample.view(ban(&BERSERKER_PICKED, BanStage::Choosing), online);
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "2,602 LP"), "no LP strip");
    assert!(!shows(&harness, "2,868 LP"), "no LP strip");
    at_top_centre(&harness, "Halcyon disconnected");
    let heading = harness.get_by_label("Choose up to 2 kinds to ban").rect();
    let banner = harness.get_by_label("Halcyon disconnected").rect();
    assert!(banner.bottom() <= heading.top(), "above the heading");
}

/// Section 10.4, Revealed: every player's bans on the cards, each with the
/// banning player's swatch and name (section 10.1: a team is a swatch and a
/// name).
#[test]
fn section_10_4_revealed_shows_who_banned_what() {
    let sample = SampleMatch::new();
    let revealed = [
        RevealedBan {
            slot: Slot(0),
            kind: UnitKind::Berserker,
        },
        RevealedBan {
            slot: Slot(1),
            kind: UnitKind::Artillery,
        },
        RevealedBan {
            slot: Slot(1),
            kind: UnitKind::Berserker,
        },
    ];
    // The vote has banned both named kinds (R16.10): the match state holds
    // them once they are revealed.
    let mut sample = sample;
    sample.state.banned = vec![UnitKind::Berserker, UnitKind::Artillery];
    let view = sample.view(
        ban(&BERSERKER_PICKED, BanStage::Revealed(&revealed)),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Berserker, BANNED"));
    assert!(shows(&harness, "Artillery, BANNED"));
    assert!(shows(&harness, "Striker, Tier 2"));
    // The names under the cards: Kestrel once, Halcyon twice; there is no
    // LP strip (Q194).
    assert_eq!(harness.query_all_by_label("Kestrel").count(), 1);
    assert_eq!(harness.query_all_by_label("Halcyon").count(), 2);
}

/// R16.10 with section 10.4: with more players than the vote bans kinds
/// for, the reveal marks banned only what the vote banned (the match
/// state's `banned`), and still names who named every kind.
#[test]
fn r16_10_the_reveal_marks_only_the_kinds_the_vote_banned() {
    let mut sample = SampleMatch::new();
    sample.state.banned = vec![UnitKind::Berserker];
    let revealed = [
        RevealedBan {
            slot: Slot(0),
            kind: UnitKind::Berserker,
        },
        RevealedBan {
            slot: Slot(1),
            kind: UnitKind::Artillery,
        },
    ];
    let view = sample.view(
        ban(&BERSERKER_PICKED, BanStage::Revealed(&revealed)),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Berserker, BANNED"));
    assert!(!shows(&harness, "Artillery, BANNED"));
    assert!(shows(&harness, "Artillery, Tier 3"));
    assert_eq!(harness.query_all_by_label("Halcyon").count(), 1);
}

/// The screen draws nothing when the view is not in the Ban phase.
#[test]
fn nothing_outside_the_ban_phase() {
    let view = session::view::View {
        place: session::view::Place::Menu,
        online: OnlineView::default(),
    };
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "Confirm bans"));
}

/// Section 10.4 with 10.1, "Times" (Q300, A198): the ban timer warns for
/// its last 15 seconds, from the moment it shows 0:15 until it shows 0:00:
/// the time in the warning colour with the warning sign beside it. At 0:16,
/// a part second over 15 s included, it is drawn as before, in the accent
/// colour. The setting "Timer alert" is off here, so the timer's sign is
/// the only one.
#[test]
fn q300_the_ban_timer_warns_in_its_last_15_seconds() {
    let sample = SampleMatch::new();
    let accent = colour(COLOURS.accent);
    let without_alert = || {
        let mut fixture = Fixture::default();
        fixture.settings.interface.timer_alert = false;
        fixture
    };
    for (ms, time) in [(16_000, "0:16"), (15_001, "0:16")] {
        let view = sample.view(
            ban_with_timer(&[], BanStage::Choosing, ms),
            OnlineView::default(),
        );
        let harness = driven_harness(&view, without_alert(), show);
        assert!(shows(&harness, time), "{ms} ms");
        assert!(!shows_warning(&harness, time), "{ms} ms");
        assert!(warning_signs(&harness).is_empty(), "{ms} ms");
        let painted = painted_texts(&harness);
        let timer = painted.iter().find(|text| text.words == time);
        assert_eq!(timer.map(|text| text.colour), Some(accent), "{ms} ms");
    }
    for (ms, time) in [(15_000, "0:15"), (9_001, "0:10"), (1, "0:01"), (0, "0:00")] {
        let view = sample.view(
            ban_with_timer(&[], BanStage::Choosing, ms),
            OnlineView::default(),
        );
        let harness = driven_harness(&view, without_alert(), show);
        assert!(shows(&harness, time), "{ms} ms");
        assert!(shows_warning(&harness, time), "{ms} ms");
        assert_eq!(warning_signs(&harness).len(), 1, "{ms} ms");
        // The sign and the time stay centred under the heading.
        let heading = harness.get_by_label("Choose up to 2 kinds to ban").rect();
        let sign = warning_signs(&harness)[0];
        let painted = painted_texts(&harness);
        let timer = painted
            .iter()
            .find(|text| text.words == time)
            .expect("the time");
        let middle = (sign.left() + timer.rect.right()) / 2.0;
        assert!((middle - heading.center().x).abs() < 2.0, "{ms} ms");
    }
}

/// Section 10.1, "The timer alert" (UI24, AC112), on Draft/ban: with the
/// setting on, the alert shows over the cards for the ban timer's last 15
/// seconds, in the upper middle while more than 12 seconds are left and in
/// the upper right corner after the move; not before 0:15, not with the
/// setting off, not once the bans are confirmed or revealed, and at once in
/// the corner with reduced motion.
#[test]
fn ac112_the_timer_alert_over_the_cards() {
    const ALERT: &str = "Time is running out";
    let sample = SampleMatch::new();
    let words_of = |harness: &Harness<'_, _>| {
        painted_texts(harness)
            .into_iter()
            .find(|text| text.words == ALERT)
            .map(|text| text.rect)
    };
    let shown = |stage: BanStage<'_>, ms: u32, fixture: Fixture| {
        let view = sample.view(ban_with_timer(&[], stage, ms), OnlineView::default());
        let harness = driven_harness(&view, fixture, show);
        let heading = harness.get_by_label("Choose up to 2 kinds to ban").rect();
        (words_of(&harness), warning_signs(&harness).len(), heading)
    };
    let (words, signs, _) = shown(BanStage::Choosing, 15_001, Fixture::default());
    assert_eq!((words, signs), (None, 0));

    // In the middle: centred across the cards, as the heading is, with the
    // sign left of the words.
    for ms in [15_000, 12_001] {
        let (words, signs, heading) = shown(BanStage::Choosing, ms, Fixture::default());
        let words = words.expect("the alert");
        assert_eq!(signs, 2, "the timer's sign and the alert's");
        // The sign, 22 points, and a gap of 8 stand left of the words.
        assert!((words.center().x - 15.0 - heading.center().x).abs() <= 2.0);
    }
    // In the corner: right of the middle, near the top.
    for ms in [11_500, 4_000, 0] {
        let (words, signs, heading) = shown(BanStage::Choosing, ms, Fixture::default());
        let words = words.expect("the alert");
        assert_eq!(signs, 2);
        assert!(words.left() > heading.right(), "{ms} ms");
    }
    let mut reduced = Fixture::default();
    reduced.settings.interface.reduced_motion = true;
    let (words, _, heading) = shown(BanStage::Choosing, 15_000, reduced);
    assert!(words.expect("the alert").left() > heading.right());

    let mut off = Fixture::default();
    off.settings.interface.timer_alert = false;
    let (words, signs, _) = shown(BanStage::Choosing, 5_000, off);
    assert_eq!((words, signs), (None, 1), "the timer's own warning stays");
    let (words, signs, _) = shown(BanStage::Confirmed, 5_000, Fixture::default());
    assert_eq!((words, signs), (None, 1));
    let revealed = BanStage::Revealed(&[]);
    let (words, _, _) = shown(revealed, 5_000, Fixture::default());
    assert_eq!(words, None);
}

/// Section 10.1, "The timer alert": it takes no pointer, so a click at its
/// place reaches the card under it.
#[test]
fn ac112_a_click_at_the_alert_s_place_reaches_the_cards() {
    let sample = SampleMatch::new();
    let view = sample.view(
        ban_with_timer(&[], BanStage::Choosing, 14_000),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let painted = painted_texts(&harness);
    let words = painted
        .iter()
        .find(|text| text.words == "Time is running out")
        .expect("the alert")
        .rect;
    // The time left, at 64 points, under the words.
    let time = painted
        .iter()
        .filter(|text| text.words == "0:14" && text.rect.top() > words.top())
        .map(|text| text.rect)
        .max_by(|a, b| a.height().total_cmp(&b.height()))
        .expect("the alert's time");
    let alert = words.union(time);
    let (kind, at) = packs()
        .iter()
        .find_map(|row| {
            let label = format!("{}, Tier {}", kind_name(row.kind), row.tier);
            let card = harness.query_by_label(&label)?.rect();
            let shared = card.intersect(alert);
            shared.is_positive().then(|| (row.kind, shared.center()))
        })
        .expect("a card under the alert");
    harness.event(egui::Event::PointerMoved(at));
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run_ok();
    assert_eq!(commands(&harness), [Command::ToggleBan(kind)]);
}

/// Section 10.4, "Layout" (A238): the cards of each tier are centred in the
/// window under the tier's name, a tier that does not fit in one line goes
/// on in the next, centred too, all of it in the middle of the window's
/// height, and Confirm bans is at the right of the
/// block, whose left holds the count.
#[test]
fn section_10_4_the_rows_are_centred_under_their_tiers() {
    for (width, lines, timed) in [
        (1280.0, vec![4, 9, 3], true),
        (1280.0, vec![4, 9, 3], false),
        (860.0, vec![4, 6, 3, 3], true),
    ] {
        let sample = SampleMatch::new();
        let phase = PhaseView::Ban(BanView {
            timer_left_ms: timed.then_some(18_000),
            picks: &[],
            stage: BanStage::Choosing,
        });
        let view = sample.view(phase, OnlineView::default());
        let mut harness = driven_harness(&view, Fixture::default(), show);
        harness.set_size(egui::vec2(width, 900.0));
        harness.run_ok();
        let cards = harness.state().state.state.card_rects.clone();
        assert_eq!(cards.len(), UnitKind::COUNT);
        let mut rows: Vec<Vec<egui::Rect>> = Vec::new();
        for card in cards {
            assert_eq!(card.size(), CARD_SIZE);
            match rows.last_mut() {
                Some(row) if row[0].top() == card.top() => row.push(card),
                _ => rows.push(vec![card]),
            }
        }
        assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(), lines);
        for row in &rows {
            let middle = (row[0].left() + row[row.len() - 1].right()) / 2.0;
            assert!((middle - width / 2.0).abs() <= 1.0, "{middle} of {width}");
        }
        let widest = rows.iter().map(|row| row[row.len() - 1].right());
        let right = widest.fold(0.0, f32::max);
        let count = harness.get_by_label("Your bans: 0 / 2").rect();
        let confirm = harness.get_by_label("Confirm bans").rect();
        assert!(count.right() < confirm.left(), "{width}");
        let heading = harness.get_by_label("Choose up to 2 kinds to ban").rect();
        let (above, below) = (heading.top(), 900.0 - confirm.bottom());
        // In the narrow window the detail line takes a second line, which the
        // height leaves out, so that the cards do not move when it does.
        let second_line = if width < 1000.0 { 18.0 } else { 0.0 };
        assert!(
            (above - below).abs() <= 2.0 + second_line,
            "{above} above, {below} below"
        );
        assert!(confirm.right() >= right - 1.0, "{width}");
        for tier in ["Tier 1", "Tier 2", "Tier 3"] {
            let name = harness.get_by_label(tier).rect();
            assert!((name.center().x - width / 2.0).abs() <= 1.0, "{tier}");
        }
    }
}
