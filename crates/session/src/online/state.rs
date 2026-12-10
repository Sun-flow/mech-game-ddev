//! The state of the network side of a session (SPECS.md section 7).
//!
//! Owned by package 23, which chooses the private fields of [`Online`].

/// What the network side keeps: the hosting or joining in progress, the
/// connections and whose they are, what is kept until it is due (R7.19),
/// the digests received, each player's waiting allowance, chat and mutes.
/// Its default is a session with no network: nothing hosted, nothing joined.
#[derive(Debug, Default)]
pub(crate) struct Online {
    _private: (),
}
