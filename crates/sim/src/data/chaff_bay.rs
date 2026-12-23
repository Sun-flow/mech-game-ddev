//! Chaff Bay spawn offsets (SPECS.md section 12.7).

use crate::num::{Fx, Vec2};

/// The places of the Chaff Bay table of section 12.7.
pub(crate) const CHAFF_BAY_PLACES: u16 = 20;

/// The offset from the Sentinel's position for the `i`-th new Chaff of
/// R8.10, `i` counted from 1: offset number ((i - 1) mod 20) + 1 of the
/// table, so the 21st Chaff starts where the first did.
pub(crate) fn chaff_bay_offset(i: u32) -> Vec2 {
    let places = u32::from(CHAFF_BAY_PLACES);
    OFFSETS[(i.saturating_sub(1) % places) as usize]
}

const fn offset(x_raw: i32, y_raw: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_raw(x_raw),
        y: Fx::from_raw(y_raw),
    }
}

// A ring of 8 at distance 10, then a ring of 12 at distance 20, each ordered
// so that the first few lie on opposite sides. 463,410 is raw 10 / √2 and
// 1,135,117 is raw 20 x √3 / 2.
static OFFSETS: [Vec2; CHAFF_BAY_PLACES as usize] = [
    offset(655_360, 0),
    offset(-655_360, 0),
    offset(0, 655_360),
    offset(0, -655_360),
    offset(463_410, 463_410),
    offset(-463_410, -463_410),
    offset(-463_410, 463_410),
    offset(463_410, -463_410),
    offset(1_310_720, 0),
    offset(-1_310_720, 0),
    offset(0, 1_310_720),
    offset(0, -1_310_720),
    offset(1_135_117, 655_360),
    offset(-1_135_117, -655_360),
    offset(-655_360, 1_135_117),
    offset(655_360, -1_135_117),
    offset(655_360, 1_135_117),
    offset(-655_360, -1_135_117),
    offset(-1_135_117, 655_360),
    offset(1_135_117, -655_360),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The table of section 12.7, typed again, row by row: numbers 1 to 5,
    /// 6 to 10, 11 to 15, 16 to 20 are its four columns.
    #[rustfmt::skip]
    const SECTION_12_7: [(i32, i32); 20] = [
        (655_360, 0), (-655_360, 0), (0, 655_360), (0, -655_360), (463_410, 463_410),
        (-463_410, -463_410), (-463_410, 463_410), (463_410, -463_410), (1_310_720, 0), (-1_310_720, 0),
        (0, 1_310_720), (0, -1_310_720), (1_135_117, 655_360), (-1_135_117, -655_360), (-655_360, 1_135_117),
        (655_360, -1_135_117), (655_360, 1_135_117), (-655_360, -1_135_117), (-1_135_117, 655_360), (1_135_117, -655_360),
    ];

    #[test]
    fn the_twenty_offsets_are_those_of_section_12_7() {
        for (i, (x, y)) in (1u32..).zip(SECTION_12_7) {
            assert_eq!(chaff_bay_offset(i), offset(x, y), "offset {i}");
        }
    }

    #[test]
    fn the_21st_chaff_starts_on_the_first_offset_again() {
        for i in 1..=20 {
            assert_eq!(chaff_bay_offset(i + 20), chaff_bay_offset(i), "{i}");
            assert_eq!(chaff_bay_offset(i + 40), chaff_bay_offset(i), "{i}");
        }
    }

    /// A ring of 8 at distance 10 and a ring of 12 at distance 20: each
    /// offset's squared length, in raw units, is within the rounding of its
    /// two raw coordinates of the ring's, and no two offsets are the same.
    #[test]
    fn the_offsets_are_a_ring_of_8_at_10_and_a_ring_of_12_at_20() {
        for (i, (x, y)) in (1u32..).zip(SECTION_12_7) {
            let radius: i64 = if i <= 8 { 10 * 65_536 } else { 20 * 65_536 };
            let squared = i64::from(x) * i64::from(x) + i64::from(y) * i64::from(y);
            // One raw unit of error in each coordinate moves the square by
            // at most about 4 x radius.
            assert!(
                (squared - radius * radius).abs() <= 4 * radius,
                "offset {i}"
            );
        }
        for (i, a) in SECTION_12_7.iter().enumerate() {
            assert!(!SECTION_12_7[..i].contains(a), "offset {}", i + 1);
        }
    }
}
