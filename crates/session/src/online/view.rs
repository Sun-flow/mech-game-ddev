//! The online part of the view (SPECS.md sections 7.3, 7.5, 7.6, 10.1 and
//! 10.11).
//!
//! Owned by package 23, which fills in the body in this file.

#![expect(
    unused_variables,
    reason = "the body is a placeholder until package 23 fills it"
)]

use crate::session::Session;
use crate::view::OnlineView;

/// What only an online session shows: hosting and joining in progress, the
/// invite, chat, the banner, the sync line and the connections. Called by
/// every [`Session::view`].
///
/// Empty until package 23 fills it: without a network session it is the
/// default, in which nothing is shown.
pub(crate) fn view(session: &Session) -> OnlineView<'_> {
    OnlineView::default()
}
