//! Scavenge spawn offsets (SPECS.md section 12.7).

use crate::num::{Fx, Vec2};

/// The offsets from the victim's position for the `n` new Chaff of R8.10, in
/// spawn order. `n` is the tier of the victim's kind, 1 to 3; any other `n`
/// gives an empty list.
pub(crate) fn scavenge_offsets(n: u32) -> &'static [Vec2] {
    match n {
        1 => &ONE,
        2 => &TWO,
        3 => &THREE,
        _ => &[],
    }
}

const fn offset(x_raw: i32, y_raw: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_raw(x_raw),
        y: Fx::from_raw(y_raw),
    }
}

// Points at distance 10 at 0, 120 and 240 degrees; 567,558 is raw 10 x 0.8660254.
static ONE: [Vec2; 1] = [offset(655_360, 0)];
static TWO: [Vec2; 2] = [offset(655_360, 0), offset(-655_360, 0)];
static THREE: [Vec2; 3] = [
    offset(655_360, 0),
    offset(-327_680, 567_558),
    offset(-327_680, -567_558),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn offset(x: i32, y: i32) -> Vec2 {
        Vec2 {
            x: Fx::from_raw(x),
            y: Fx::from_raw(y),
        }
    }

    #[test]
    fn one_chaff_spawns_at_zero_degrees() {
        assert_eq!(scavenge_offsets(1), [offset(655_360, 0)]);
    }

    #[test]
    fn two_chaff_spawn_at_zero_and_one_hundred_eighty_degrees() {
        assert_eq!(
            scavenge_offsets(2),
            [offset(655_360, 0), offset(-655_360, 0)]
        );
    }

    #[test]
    fn three_chaff_spawn_at_zero_120_and_240_degrees() {
        assert_eq!(
            scavenge_offsets(3),
            [
                offset(655_360, 0),
                offset(-327_680, 567_558),
                offset(-327_680, -567_558),
            ]
        );
    }

    #[test]
    fn other_counts_give_an_empty_list() {
        assert!(scavenge_offsets(0).is_empty());
        assert!(scavenge_offsets(4).is_empty());
        assert!(scavenge_offsets(u32::MAX).is_empty());
    }
}
