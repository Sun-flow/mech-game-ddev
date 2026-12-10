//! Scavenge spawn offsets (SPECS.md section 12.7).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 4 fills them"
)]

use crate::num::Vec2;

/// The offsets from the victim's position for the `n` new Chaff of R8.10, in
/// spawn order. `n` is the tier of the victim's kind, 1 to 3; any other `n`
/// gives an empty list.
pub fn scavenge_offsets(n: u32) -> &'static [Vec2] {
    todo!()
}
