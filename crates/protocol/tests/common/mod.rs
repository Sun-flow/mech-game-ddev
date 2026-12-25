//! What the tests of the messages and of the match file both start from.

use protocol::envelope::{Header, encode_header};

/// The settings of section 4.4 an online lobby starts at, after `walls`,
/// and `draft_ban`, in postcard (A142): build timer 60, last
/// player timer off, 3,000 LP, 3,000 points (each `u16` 3,000 as B8 17), 2
/// bans, 200 gold (C8 01), 3 packs, 180 s (B4 01), 100 starting gold (R17.13), and
/// the reinforcement cards on with card ruleset 0 (R20.1).
pub const STARTING_SETTINGS_BYTES: [u8; 15] = [
    60, 0, 0xB8, 0x17, 0xB8, 0x17, 2, 0xC8, 0x01, 3, 0xB4, 0x01, 100, 1, 0,
];

/// The 12 header bytes of a message or a match file whose payload is
/// `payload_len` bytes long.
pub fn header_bytes(version: u16, message_type: u8, payload_len: usize) -> Vec<u8> {
    encode_header(Header {
        version,
        message_type,
        payload_len: u32::try_from(payload_len).unwrap(),
    })
    .to_vec()
}
