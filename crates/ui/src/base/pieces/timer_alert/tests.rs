//! The timer alert's rules that need no screen (SPECS.md section 10.1,
//! "The timer alert"; AC112). What the Build and Draft/ban screens draw
//! with it is in their own tests.

use egui::{Rect, pos2, vec2};

use super::*;

/// The alert shows from the moment the timer shows 0:15 until it shows
/// 0:00, and not before; never with the setting off, for a player who has
/// locked in or confirmed, or in a phase without a time limit.
#[test]
fn ac112_the_alert_shows_for_the_last_15_seconds() {
    assert!(!timer_alert_shows(Some(60_000), true, true));
    assert!(!timer_alert_shows(Some(15_001), true, true), "shows 0:16");
    for ms in [15_000, 14_001, 12_000, 11_500, 1, 0] {
        assert!(timer_alert_shows(Some(ms), true, true), "{ms} ms");
        assert!(!timer_alert_shows(Some(ms), false, true), "{ms} ms, off");
        assert!(!timer_alert_shows(Some(ms), true, false), "{ms} ms, done");
    }
    assert!(!timer_alert_shows(None, true, true));
}

/// The alert is in the middle for its first 3 seconds, while the timer
/// shows 0:15 to 0:13; then it moves over half a second, slow at both
/// ends, and is in the corner from 11.5 seconds until the timer ends. With
/// reduced motion it is in the corner at once.
#[test]
fn ac112_three_seconds_in_the_middle_then_half_a_second_to_the_corner() {
    for ms in [15_000, 14_000, 13_000, 12_001, 12_000] {
        assert_eq!(alert_progress(ms, false), 0.0, "{ms} ms");
        assert_eq!(alert_progress(ms, true), 1.0, "{ms} ms, reduced motion");
    }
    assert_eq!(alert_progress(11_750, false), 0.5);
    let mut before = 0.0;
    for ms in (11_500..12_000).rev().step_by(50) {
        let now = alert_progress(ms, false);
        assert!(now > before && now <= 1.0, "{ms} ms: {before} then {now}");
        before = now;
    }
    // Eased: a tenth of the time moves it less than a tenth of the way.
    assert!(alert_progress(11_950, false) < 0.1);
    assert!(alert_progress(11_550, false) > 0.9);
    for ms in [11_500, 11_499, 5_000, 0] {
        assert_eq!(alert_progress(ms, false), 1.0, "{ms} ms");
    }
    assert_eq!(ALERT_MIDDLE_UNTIL_MS, 12_000);
    assert_eq!(ALERT_MOVE_MS, 500);
}

/// The two places: in the middle the sign and the words are centred with
/// their top a quarter of the view's height below its top edge, the time
/// centred under them, and the backing reaches 12 points beyond them; in
/// the corner they are one line, the sign, the words, then the time, and
/// the backing's top and right edges are 10 points from the view's.
#[test]
fn section_10_1_the_alert_s_two_places() {
    let view = Rect::from_min_size(pos2(280.0, 40.0), vec2(1_000.0, 640.0));
    let sizes = Sizes {
        sign: 22.0,
        words: vec2(180.0, 26.0),
        time: vec2(120.0, 70.0),
    };
    let middle = in_middle(view, sizes);
    let top = view.top() + 160.0;
    assert_eq!(middle.sign.y, top + 13.0);
    assert_eq!(middle.words.y, top + 13.0);
    // The line of the sign and the words is centred across the view.
    let line_left = middle.sign.x - 11.0;
    let line_right = middle.words.x + 90.0;
    assert_eq!((line_left + line_right) / 2.0, view.center().x);
    assert_eq!(middle.time.x, view.center().x);
    assert!(middle.time.y - 35.0 >= top + 26.0, "the time is under them");
    assert_eq!(middle.backing.top(), top - 12.0);
    assert_eq!(middle.backing.left(), line_left - 12.0);
    assert_eq!(middle.backing.right(), line_right + 12.0);
    assert_eq!(middle.backing.bottom(), middle.time.y + 35.0 + 12.0);

    let sizes = Sizes {
        sign: 16.0,
        words: vec2(130.0, 20.0),
        time: vec2(56.0, 32.0),
    };
    let corner = in_corner(view, sizes);
    assert_eq!(corner.backing.top(), view.top() + 10.0);
    assert_eq!(corner.backing.right(), view.right() - 10.0);
    assert_eq!(corner.backing.height(), 32.0 + 24.0);
    assert_eq!(corner.time.x + 28.0, corner.backing.right() - 12.0);
    assert_eq!(corner.sign.x - 8.0, corner.backing.left() + 12.0);
    assert!(corner.sign.x < corner.words.x && corner.words.x < corner.time.x);
    assert!(corner.words.x + 65.0 <= corner.time.x - 28.0, "no overlap");
    assert_eq!(corner.sign.y, corner.words.y);
    assert_eq!(corner.sign.y, corner.time.y);
}
