//! The Sandbox (SPECS.md section 13.7): a debug screen reached from an
//! extra button on the main menu. It is in English only and has no part of
//! the text table. What its buttons ask goes out as
//! `AppRequest::Debug(DebugRequest::Sandbox(..))`.
//!
//! Owned by package 31, which fills in this file: the fields of [`State`]
//! and the body of [`show`].

#![expect(
    unused_variables,
    reason = "the body is a placeholder until package 31 fills it"
)]

use crate::base::context::ScreenContext;

/// What the screen keeps from one frame to the next: the two sides' counts
/// and techs, the seed, the wall layout and the speed.
#[derive(Debug, Default)]
pub struct State {
    _private: (),
}

/// Shows the screen for one frame.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {}
