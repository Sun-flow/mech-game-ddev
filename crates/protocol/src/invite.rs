//! The invite code (SPECS.md rule R7.5).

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
        f.write_str(match self {
            InviteError::Prefix => "the invite does not start with MG1",
            InviteError::Encoding => "the invite is not base32",
            InviteError::TooShort => "the invite holds fewer than 32 bytes",
            InviteError::RelayTooLong => "the invite's relay address is over 255 bytes",
            InviteError::RelayNotText => "the invite's relay address is not UTF-8",
        })
    }
}

impl std::error::Error for InviteError {}

/// R7.5: the invite text: `MG1` followed by the base32 encoding (RFC 4648
/// alphabet in lower case, no padding) of the endpoint ID and then, if there
/// is one, the relay address as UTF-8. Without a relay it is 55 characters.
pub fn encode_invite(invite: &Invite) -> String {
    let mut bytes = invite.endpoint_id.to_vec();
    if let Some(relay) = &invite.relay {
        bytes.extend_from_slice(relay.as_bytes());
    }
    format!("{INVITE_PREFIX}{}", encode_base32(&bytes))
}

/// R7.5: reads a pasted invite. Every white-space character is removed
/// first, wherever it is, and the whole text is read without regard to case.
///
/// An empty relay address is read as none: its bytes are the same.
pub fn parse_invite(text: &str) -> Result<Invite, InviteError> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let lower_case = compact.to_ascii_lowercase();
    let body = lower_case
        .strip_prefix(&INVITE_PREFIX.to_ascii_lowercase())
        .ok_or(InviteError::Prefix)?;
    let bytes = decode_base32(body).ok_or(InviteError::Encoding)?;
    let (endpoint_id, relay_bytes) = bytes
        .split_first_chunk::<32>()
        .ok_or(InviteError::TooShort)?;
    Ok(Invite {
        endpoint_id: *endpoint_id,
        relay: read_relay(relay_bytes)?,
    })
}

/// The relay address that follows the endpoint ID, if there is one.
fn read_relay(bytes: &[u8]) -> Result<Option<String>, InviteError> {
    if bytes.is_empty() {
        return Ok(None);
    }
    if bytes.len() > MAX_RELAY_BYTES {
        return Err(InviteError::RelayTooLong);
    }
    String::from_utf8(bytes.to_vec())
        .map(Some)
        .map_err(|_| InviteError::RelayNotText)
}

/// RFC 4648's base32 alphabet in lower case.
const BASE32_ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

/// The character for a 5-bit value.
fn base32_char(value: u32) -> char {
    BASE32_ALPHABET
        .get(usize::try_from(value & 0x1F).unwrap_or(0))
        .map_or('a', |&byte| char::from(byte))
}

/// The 5-bit value of a lower-case base32 character.
fn base32_value(character: u8) -> Option<u32> {
    let position = BASE32_ALPHABET.iter().position(|&c| c == character)?;
    u32::try_from(position).ok()
}

/// Base32 without padding: each group of 5 bits becomes a character, and the
/// last group is filled up with zero bits.
fn encode_base32(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(5) * 8);
    let mut buffer: u32 = 0;
    let mut bit_count: u32 = 0;
    for &byte in bytes {
        buffer = (buffer << 8) | u32::from(byte);
        bit_count += 8;
        while bit_count >= 5 {
            bit_count -= 5;
            text.push(base32_char(buffer >> bit_count));
        }
        buffer &= (1 << bit_count) - 1;
    }
    if bit_count > 0 {
        text.push(base32_char(buffer << (5 - bit_count)));
    }
    text
}

/// Reads base32 without padding. A length that no byte string encodes to (1,
/// 3 or 6 characters past a group of 8), a character outside the alphabet,
/// or unused final bits that are not zero make it `None`.
fn decode_base32(text: &str) -> Option<Vec<u8>> {
    if matches!(text.len() % 8, 1 | 3 | 6) {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() * 5 / 8);
    let mut buffer: u32 = 0;
    let mut bit_count: u32 = 0;
    for character in text.bytes() {
        buffer = (buffer << 5) | base32_value(character)?;
        bit_count += 5;
        if bit_count >= 8 {
            bit_count -= 8;
            bytes.push(u8::try_from(buffer >> bit_count).ok()?);
            buffer &= (1 << bit_count) - 1;
        }
    }
    if buffer != 0 {
        return None;
    }
    Some(bytes)
}
