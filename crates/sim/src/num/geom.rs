//! Points, rectangles, distances and steps (SPECS.md rules R6.12 to R6.14).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 3 fills them"
)]

use std::ops::{Add, Sub};

use super::Fx;

/// A point or a vector in arena units. x grows to the right and y grows
/// downward (section 12.5). Directions are vectors; there are no angles
/// (R6.15).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Vec2 {
    /// The x coordinate.
    pub x: Fx,
    /// The y coordinate.
    pub y: Fx,
}

impl Vec2 {
    /// The origin, and the zero vector.
    pub const ZERO: Vec2 = Vec2 {
        x: Fx::ZERO,
        y: Fx::ZERO,
    };
}

/// Add each coordinate (R6.8).
impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        todo!()
    }
}

/// Subtract each coordinate (R6.8).
impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Vec2 {
        todo!()
    }
}

/// An axis-aligned rectangle given by its corner with the smallest
/// coordinates and its corner with the largest. Plain data: the rules that
/// test rectangles live with the packages whose sections define them
/// ([`crate::field`] for points and segments, [`crate::rules`] for overlap).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rect {
    /// The corner with the smallest x and y: the left and top edges.
    pub min: Vec2,
    /// The corner with the largest x and y: the right and bottom edges.
    pub max: Vec2,
}

/// R6.12: the squared distance between `p` and `q`: dx x dx + dy x dy on the
/// raw differences, in `i64`.
pub fn dist_sq(p: Vec2, q: Vec2) -> i64 {
    todo!()
}

/// R6.12: "within distance `r`": `dist_sq(p, q) <= (raw r) x (raw r)`.
pub fn within(p: Vec2, q: Vec2, r: Fx) -> bool {
    todo!()
}

/// R6.12: "closer than `r`": `dist_sq(p, q) < (raw r) x (raw r)`.
pub fn closer_than(p: Vec2, q: Vec2, r: Fx) -> bool {
    todo!()
}

/// R6.13: the length of the vector (`dx`, `dy`): the integer square root,
/// rounded down, of dx x dx + dy x dy on raw values in `i64`.
pub fn len(dx: Fx, dy: Fx) -> Fx {
    todo!()
}

/// The integer square root of `n`, rounded down, as R6.13 uses it. `n` is
/// zero or positive.
pub fn isqrt(n: i64) -> i64 {
    todo!()
}

/// R6.14: the step of length `s` from `p` towards `q`. With (dx, dy) = q - p
/// and l = `len(dx, dy)`: (0, 0) if l = 0, otherwise (dx x s / l, dy x s / l),
/// each computed in `i64` on raw values and truncated towards zero. The
/// result is the step, not the new position.
pub fn step_towards(p: Vec2, q: Vec2, s: Fx) -> Vec2 {
    todo!()
}
