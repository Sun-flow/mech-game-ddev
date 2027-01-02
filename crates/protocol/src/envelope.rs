//! The envelope of every message, decoding errors and close codes (SPECS.md
//! rules R7.2 and R7.3).

use std::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// R7.2: the first four bytes of every message and of a match file:
/// `4D 47 44 31`.
pub const MAGIC: [u8; 4] = [0x4D, 0x47, 0x44, 0x31];

/// R7.2: the protocol version: 8 since the lobby's sharing agreement
/// (`shares` and `SetShare`, R22.12), 7 since the reinforcement cards, 6
/// since each AI seat carries its level (R19.3), 5 since `SetName`, 1 in the
/// first milestone. A change to any message, field or order is a new
/// protocol version (NE5); clients of different versions refuse each other
/// (section 7.3).
pub const PROTOCOL_VERSION: u16 = 8;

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
    /// The code's number.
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
        match self {
            DecodeError::Version { .. } => CloseCode::Version,
            _ => CloseCode::ProtocolError,
        }
    }

    /// The fixed phrase that names the failed check in a `protocol_error`
    /// event (section 13.2). It never holds the message's contents.
    pub fn detail(&self) -> &'static str {
        match self {
            DecodeError::Truncated => "fewer bytes than the header says",
            DecodeError::Magic => "wrong first four bytes",
            DecodeError::Version { .. } => "different protocol version",
            DecodeError::Reserved => "reserved byte not zero",
            DecodeError::UnknownType { .. } => "unknown message type",
            DecodeError::TooLong => "payload length over the limit",
            DecodeError::Payload => "payload does not decode",
            DecodeError::Leftover => "bytes left over after decoding",
            DecodeError::OutOfRange => "value outside the range of its field",
        }
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.detail())
    }
}

impl std::error::Error for DecodeError {}

/// R7.2: the 12 header bytes for `header`.
pub fn encode_header(header: Header) -> [u8; HEADER_LEN] {
    let [m0, m1, m2, m3] = MAGIC;
    let [v0, v1] = header.version.to_le_bytes();
    let [n0, n1, n2, n3] = header.payload_len.to_le_bytes();
    [
        m0,
        m1,
        m2,
        m3,
        v0,
        v1,
        header.message_type,
        0,
        n0,
        n1,
        n2,
        n3,
    ]
}

/// R7.2: reads 12 header bytes. It checks the four fixed bytes and the zero
/// byte only; the caller judges the version, the type and the length, which
/// differ between a message and a match file. A transport reading a stream
/// takes 12 bytes, calls this, then takes the payload.
pub fn decode_header(bytes: &[u8; HEADER_LEN]) -> Result<Header, DecodeError> {
    let [
        m0,
        m1,
        m2,
        m3,
        v0,
        v1,
        message_type,
        reserved,
        n0,
        n1,
        n2,
        n3,
    ] = *bytes;
    if [m0, m1, m2, m3] != MAGIC {
        return Err(DecodeError::Magic);
    }
    if reserved != 0 {
        return Err(DecodeError::Reserved);
    }
    Ok(Header {
        version: u16::from_le_bytes([v0, v1]),
        message_type,
        payload_len: u32::from_le_bytes([n0, n1, n2, n3]),
    })
}

/// The header and the bytes after it, from bytes that hold a whole message
/// or match file. Only the fixed bytes and the zero byte are checked.
pub(crate) fn split_header(bytes: &[u8]) -> Result<(Header, &[u8]), DecodeError> {
    let (header_bytes, rest) = bytes
        .split_first_chunk::<HEADER_LEN>()
        .ok_or(DecodeError::Truncated)?;
    Ok((decode_header(header_bytes)?, rest))
}

/// [`split_header`] for bytes this client reads in full: a header of a
/// different protocol version is [`DecodeError::Version`]. Both a message
/// and a match file start this way.
pub(crate) fn split_own_header(bytes: &[u8]) -> Result<(Header, &[u8]), DecodeError> {
    let (header, rest) = split_header(bytes)?;
    if header.version != PROTOCOL_VERSION {
        return Err(DecodeError::Version {
            found: header.version,
        });
    }
    Ok((header, rest))
}

/// The payload that follows a header: exactly as long as the header says,
/// and no longer than `max_len`.
pub(crate) fn take_payload(
    header: Header,
    rest: &[u8],
    max_len: usize,
) -> Result<&[u8], DecodeError> {
    let payload_len = usize::try_from(header.payload_len).map_err(|_| DecodeError::TooLong)?;
    if payload_len > max_len {
        return Err(DecodeError::TooLong);
    }
    match rest.len().cmp(&payload_len) {
        std::cmp::Ordering::Less => Err(DecodeError::Truncated),
        std::cmp::Ordering::Greater => Err(DecodeError::Leftover),
        std::cmp::Ordering::Equal => Ok(rest),
    }
}

/// Reads a postcard payload that must hold exactly one `T`. A number that
/// a field's choices do not allow is reported by the field's deserializer as
/// a custom error, which becomes [`DecodeError::OutOfRange`].
pub(crate) fn decode_postcard<T: DeserializeOwned>(payload: &[u8]) -> Result<T, DecodeError> {
    let (value, leftover) =
        postcard::take_from_bytes::<T>(payload).map_err(|error| match error {
            postcard::Error::SerdeDeCustom => DecodeError::OutOfRange,
            _ => DecodeError::Payload,
        })?;
    if leftover.is_empty() {
        Ok(value)
    } else {
        Err(DecodeError::Leftover)
    }
}

/// The postcard bytes of `value`.
pub(crate) fn encode_postcard<T: Serialize>(value: &T) -> Vec<u8> {
    // Writing into a growable vector fails only for a sequence of unknown
    // length or a serializer's custom error; no type of this crate has
    // either, so the empty fallback is never taken.
    postcard::to_allocvec(value).unwrap_or_default()
}

/// The 12 header bytes for `message_type` and [`PROTOCOL_VERSION`],
/// followed by the postcard bytes of `payload`.
pub(crate) fn encode_with_header<T: Serialize>(message_type: u8, payload: &T) -> Vec<u8> {
    let payload_bytes = encode_postcard(payload);
    let header = Header {
        version: PROTOCOL_VERSION,
        message_type,
        payload_len: u32::try_from(payload_bytes.len()).unwrap_or(u32::MAX),
    };
    let mut bytes = Vec::with_capacity(HEADER_LEN + payload_bytes.len());
    bytes.extend_from_slice(&encode_header(header));
    bytes.extend_from_slice(&payload_bytes);
    bytes
}
