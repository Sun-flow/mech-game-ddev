//! The invite code (SPECS.md rule R7.5).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 5 fills them"
)]

use std::fmt;

/// R7.5: the text every invite starts with.
pub const INVITE_PREFIX: &str = "MG1";

/// R7.5: the longest relay address in an invite, in bytes.
pub const MAX_RELAY_BYTES: usize = 255;

/// R7.5: the contents of an invite: what a joiner needs to reach the host.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Invite {
    /// The host's 32-byte endpoint ID.
    pub endpoint_id: [u8; 32],
    /// The host's own relay, as a URL with its scheme, only if the host uses
    /// one; `None` means the network library's public relays.
    pub relay: Option<String>,
}

/// R7.5: why a text is not a valid invite. The player sees one message for
/// all of them (section 7.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum InviteError {
    /// It does not start with `MG1`.
    Prefix,
    /// What follows is not base32.
    Encoding,
    /// It holds fewer than 32 bytes.
    TooShort,
    /// The bytes after the endpoint ID are more than 255.
    RelayTooLong,
    /// The bytes after the endpoint ID are not UTF-8.
    RelayNotText,
}

impl fmt::Display for InviteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for InviteError {}

/// R7.5: the invite text: `MG1` followed by the base32 encoding (RFC 4648
/// alphabet in lower case, no padding) of the endpoint ID and then, if there
/// is one, the relay address as UTF-8. Without a relay it is 55 characters.
pub fn encode_invite(invite: &Invite) -> String {
    todo!()
}

/// R7.5: reads a pasted invite. Every white-space character is removed
/// first, wherever it is, and the whole text is read without regard to case.
pub fn parse_invite(text: &str) -> Result<Invite, InviteError> {
    todo!()
}
