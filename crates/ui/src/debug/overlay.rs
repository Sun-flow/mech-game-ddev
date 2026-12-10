//! The debug overlay (SPECS.md section 13.7, `debug.overlay`): tick time,
//! unit and projectile counts, the current tick, the last digest, frame
//! time, the connection path and the round trip of the last `Ping`.
//!
//! Owned by package 31, which fills in this file and chooses the fields of
//! [`State`].

#![expect(
    unused_variables,
    reason = "the body is a placeholder until package 31 fills it"
)]

use crate::base::context::ScreenContext;

/// What it keeps from one frame to the next.
#[derive(Debug, Default)]
pub struct State {
    _private: (),
}

/// Shows it for one frame, when it is open.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {}
