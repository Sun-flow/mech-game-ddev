//! The envelope of every message, decoding errors and close codes (SPECS.md
//! rules R7.2 and R7.3).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 5 fills them"
)]

use std::fmt;

/// R7.2: the first four bytes of every message and of a match file:
/// `4D 47 44 31`.
pub const MAGIC: [u8; 4] = [0x4D, 0x47, 0x44, 0x31];

/// R7.2: the protocol version of the first milestone. A change to any
/// message, field or order is a new protocol version (NE5).
pub const PROTOCOL_VERSION: u16 = 1;

/// R7.2: the length of the header.
pub const HEADER_LEN: usize = 12;

/// R7.2: the longest payload of a message.
pub const MAX_PAYLOAD_LEN: usize = 65_536;

/// Section 5.2: the longest whole message, header included: 65,548 bytes.
pub const MAX_MESSAGE_LEN: usize = HEADER_LEN + MAX_PAYLOAD_LEN;

/// Section 7.1: the application protocol name of a connection. It does not
/// change with the protocol version.
pub const APPLICATION_PROTOCOL: &[u8] = b"mgd/1";

/// Section 7.2: the longest `game_version` or `host_version`, in bytes. A
/// longer one is a protocol error.
pub const MAX_VERSION_BYTES: usize = 32;

/// R7.4: the `from` of `Hello`, sent before a slot exists.
pub const FROM_NOBODY: u8 = 255;

/// R7.4: the `from` of the host's own messages: the host is slot 0.
pub const FROM_HOST: u8 = 0;

/// R7.2: the 12 header bytes, without the four fixed bytes and the zero
/// byte: the protocol version as `u16` little-endian, the message type as one
/// byte, the payload length as `u32` little-endian.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Header {
    /// The protocol version.
    pub version: u16,
    /// The message type; 100 marks a match file (section 13.3).
    pub message_type: u8,
    /// The length of the payload that follows.
    pub payload_len: u32,
}

/// R7.3: why bytes are not a message this client can read.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DecodeError {
    /// Fewer bytes than the header, or than the header says.
    Truncated,
    /// A wrong first four bytes.
    Magic,
    /// A different protocol version; the close code is 2, "version".
    Version {
        /// The version found.
        found: u16,
    },
    /// A reserved byte that is not zero.
    Reserved,
    /// An unknown message type.
    UnknownType {
        /// The type found.
        found: u8,
    },
    /// A payload length over the limit.
    TooLong,
    /// A payload that does not decode.
    Payload,
    /// Bytes left over after decoding.
    Leftover,
    /// A value outside the range its field allows.
    OutOfRange,
}

/// R7.3: the code a connection is closed with.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum CloseCode {
    /// Code 0: a normal close.
    Normal = 0,
    /// Code 1: "protocol error".
    ProtocolError = 1,
    /// Code 2: "version": the two sides differ in protocol version.
    Version = 2,
}

impl CloseCode {
    /// The code's number. Written by package 1, because the in-memory
    /// transport needs it before the rest of this crate is filled in.
    pub fn number(self) -> u32 {
        self as u32
    }

    /// The code with this number, or `None` for a number this version does
    /// not know.
    pub fn from_number(n: u32) -> Option<CloseCode> {
        match n {
            0 => Some(CloseCode::Normal),
            1 => Some(CloseCode::ProtocolError),
            2 => Some(CloseCode::Version),
            _ => None,
        }
    }
}

impl DecodeError {
    /// R7.3: the code the receiver closes the connection with: 2 for a
    /// version difference, otherwise 1.
    pub fn close_code(&self) -> CloseCode {
        todo!()
    }

    /// The fixed phrase that names the failed check in a `protocol_error`
    /// event (section 13.2). It never holds the message's contents.
    pub fn detail(&self) -> &'static str {
        todo!()
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for DecodeError {}

/// R7.2: the 12 header bytes for `header`.
pub fn encode_header(header: Header) -> [u8; HEADER_LEN] {
    todo!()
}

/// R7.2: reads 12 header bytes. It checks the four fixed bytes and the zero
/// byte only; the caller judges the version, the type and the length, which
/// differ between a message and a match file. A transport reading a stream
/// takes 12 bytes, calls this, then takes the payload.
pub fn decode_header(bytes: &[u8; HEADER_LEN]) -> Result<Header, DecodeError> {
    todo!()
}
