//! The state of the network side of a session (SPECS.md section 7).
//!
//! Owned by package 23, which chooses the private fields of [`Online`].

/// What the network side keeps: the hosting or joining in progress, the
/// connections and whose they are, what is kept until it is due (R7.19),
/// the digests received, each player's waiting allowance, chat and mutes.
/// Its default is a session with no network: nothing hosted, nothing joined.
#[derive(Debug, Default)]
pub(crate) struct Online {
    /// The layout the next lobby this client hosts is opened on, when a test
    /// chose one: the first milestone offers the duel only (section 7.12).
    pub(super) host_layout: Option<sim::LayoutId>,
}

#[cfg(test)]
impl Online {
    /// Section 7.12: the next lobby this client hosts is opened on `layout`.
    /// For the tests that need the test layout `test-8`, which no lobby
    /// offers.
    pub(crate) fn host_on_layout(&mut self, layout: sim::LayoutId) {
        self.host_layout = Some(layout);
    }
}
