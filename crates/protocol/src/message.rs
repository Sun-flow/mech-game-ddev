//! The twenty messages (SPECS.md section 7.2).
//!
//! Each message is a struct with exactly the fields of the table of section
//! 7.2, in that order, starting with `from` (R7.4); its payload is the
//! postcard encoding of that struct. A field that names one of a few choices
//! is an enum that travels as its number in one `u8`; plain numbers stay
//! numbers. [`decode_message`] has checked every range, so a decoded message
//! holds no value its field does not allow (R7.3).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sim::{LayoutId, Slot};

use crate::envelope::{
    DecodeError, FROM_NOBODY, MAX_PAYLOAD_LEN, MAX_VERSION_BYTES, PROTOCOL_VERSION,
    decode_postcard, encode_with_header, split_header, take_payload,
};
use crate::hash::{Commitment, MatchId, Nonce, StateDigest};

/// Declares an enum that travels as its number in one `u8` (section 7.2). A
/// number outside the listed ones does not decode (R7.3).
macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $number:literal,)+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u8)]
        pub enum $name {
            $($(#[$variant_meta])* $variant = $number,)+
        }

        impl $name {
            /// The value with this number, or `None` when the field does not
            /// allow the number.
            pub fn from_number(n: u8) -> Option<$name> {
                match n {
                    $($number => Some($name::$variant),)+
                    _ => None,
                }
            }

            /// The number the field carries.
            pub fn number(self) -> u8 {
                self as u8
            }
        }

        /// Written as its number in one `u8`.
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_u8(self.number())
            }
        }

        /// Read from one `u8`; a number the field does not allow is an error.
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let n = u8::deserialize(deserializer)?;
                $name::from_number(n).ok_or_else(|| {
                    <D::Error as serde::de::Error>::invalid_value(
                        serde::de::Unexpected::Unsigned(u64::from(n)),
                        &concat!("a number of ", stringify!($name)),
                    )
                })
            }
        }
    };
}
pub(crate) use wire_enum;

wire_enum! {
    /// The message type: the third field of the envelope (R7.2) and the
    /// "Type" column of section 7.2.
    MessageType {
        /// Type 1.
        Hello = 1,
        /// Type 2.
        Welcome = 2,
        /// Type 3.
        Refuse = 3,
        /// Type 4.
        Lobby = 4,
        /// Type 5.
        SetColour = 5,
        /// Type 6.
        SetReady = 6,
        /// Type 7.
        Start = 7,
        /// Type 8.
        Phase = 8,
        /// Type 9.
        Commit = 9,
        /// Type 10.
        Reveal = 10,
        /// Type 11.
        Digest = 11,
        /// Type 12.
        Continue = 12,
        /// Type 13.
        Surrender = 13,
        /// Type 14.
        Chat = 14,
        /// Type 15.
        Rematch = 15,
        /// Type 16.
        Leave = 16,
        /// Type 17.
        Gone = 17,
        /// Type 18.
        Ping = 18,
        /// Type 19.
        Pong = 19,
        /// Type 20.
        Speed = 20,
    }
}

wire_enum! {
    /// The `reason` of `Refuse`.
    RefuseReason {
        /// 1: the version differs.
        VersionDiffers = 1,
        /// 2: the match is full.
        MatchFull = 2,
        /// 3: the match has already started.
        AlreadyStarted = 3,
        /// 4: the lobby is closed.
        LobbyClosed = 4,
    }
}

wire_enum! {
    /// The `kind` of a seat.
    SeatKind {
        /// 0: a person.
        Person = 0,
        /// 1: the AI.
        Ai = 1,
        /// 2: empty. Never in a match file.
        Empty = 2,
    }
}

wire_enum! {
    /// The `ai_builder` setting, and the `builder` of a seat in a match file
    /// (section 8.12).
    AiBuilder {
        /// 0: the random builder.
        Random = 0,
        /// 1: the counter-picking builder.
        CounterPicking = 1,
    }
}

wire_enum! {
    /// The `phase` of `Phase`, `Commit` and `Reveal`.
    PhaseKind {
        /// 1: the ban phase.
        Ban = 1,
        /// 2: a build phase.
        Build = 2,
        /// 3: replay the battle. Only in `Phase`, never in `Commit` or
        /// `Reveal`.
        Replay = 3,
    }
}

wire_enum! {
    /// The `reason` of `Gone`.
    GoneReason {
        /// 1: the player left.
        Left = 1,
        /// 2: the connection was lost.
        ConnectionLost = 2,
        /// 3: the waiting allowance ran out.
        Overdue = 3,
        /// 4: a protocol error.
        ProtocolError = 4,
    }
}

wire_enum! {
    /// The `speed` of `Speed`: a battle speed (R7.18).
    BattleSpeed {
        /// 1x.
        X1 = 1,
        /// 2x.
        X2 = 2,
        /// 4x.
        X4 = 4,
    }
}

/// The `walls` setting: no walls.
pub const WALLS_OFF: u8 = 0;

/// The `walls` setting: a random wall layout (R7.10, R16.1). 1 to 5, 7 and
/// 8 are the wall layouts of sections 12.5 and 16.1.
pub const WALLS_RANDOM: u8 = 6;

/// The highest `walls` setting a `Lobby` may carry: wall layout 8 (section
/// 16.5). Which settings a layout allows is R16.1's rule, not a range of the
/// message.
pub const MAX_WALLS_SETTING: u8 = 8;

/// The highest `board` of a `Digest`: 0 in the duel and the free-for-all,
/// 1 to 4 in a round robin (section 16.5). Whether the round has that board
/// is left to the receiver's match state.
pub const MAX_BOARD: u8 = 4;

/// The match settings of the lobby, owned by the host.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MatchSettings {
    /// 0 off, 1 to 5, 7 or 8 that wall layout of sections 12.5 and 16.1, 6
    /// random (R16.1).
    pub walls: u8,
    /// Whether there is a ban phase before round 1.
    pub draft_ban: bool,
    /// The builder of an AI seat.
    pub ai_builder: AiBuilder,
}

/// One seat of the lobby.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Seat {
    /// The seat's slot.
    pub slot: u8,
    /// A person, the AI, or empty.
    pub kind: SeatKind,
    /// The display name; empty for an empty seat.
    pub name: String,
    /// The entry number 1 to 8 of section 12.6; 0 for an empty seat.
    pub colour: u8,
    /// Whether the seat is ready.
    pub ready: bool,
}

/// The fields of `Lobby`, which `Welcome` and `Start` also carry.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct LobbyState {
    /// The layout's number (section 12.5).
    pub layout: u8,
    /// The match settings.
    pub settings: MatchSettings,
    /// One item per seat of the layout, in slot order.
    pub seats: Vec<Seat>,
}

/// Type 1, joiner to host.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Hello {
    /// 255: no slot exists yet.
    pub from: u8,
    /// The joiner's game version, ASCII, at most 32 bytes.
    pub game_version: String,
    /// The display name, at most 24 characters.
    pub name: String,
}

/// Type 2, host to joiner.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Welcome {
    /// The sender's slot.
    pub from: u8,
    /// The slot the joiner gets.
    pub your_slot: u8,
    /// The lobby as it stands.
    pub lobby: LobbyState,
}

/// Type 3, host to joiner. Its layout never changes (section 7.2).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Refuse {
    /// The sender's slot.
    pub from: u8,
    /// Why the joiner is refused.
    pub reason: RefuseReason,
    /// The host's game version.
    pub host_version: String,
}

/// Type 4, host to all.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Lobby {
    /// The sender's slot.
    pub from: u8,
    /// The lobby as it stands.
    pub lobby: LobbyState,
}

/// Type 5, client to host.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct SetColour {
    /// The sender's slot.
    pub from: u8,
    /// The entry number, 1 to 8.
    pub colour: u8,
}

/// Type 6, client to host.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct SetReady {
    /// The sender's slot.
    pub from: u8,
    /// Ready or not.
    pub ready: bool,
}

/// Type 7, host to all.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Start {
    /// The sender's slot.
    pub from: u8,
    /// The fresh match ID.
    pub match_id: MatchId,
    /// The lobby as it stands.
    pub lobby: LobbyState,
}

/// Type 8, host to all.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Phase {
    /// The sender's slot.
    pub from: u8,
    /// The round; 0 for the ban phase.
    pub round: u32,
    /// The attempt: 0, or 1 for a replay.
    pub attempt: u8,
    /// The phase that starts.
    pub phase: PhaseKind,
}

/// Type 9, relayed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Commit {
    /// The sender's slot.
    pub from: u8,
    /// The round; 0 for the ban phase.
    pub round: u32,
    /// The attempt; always 0.
    pub attempt: u8,
    /// Ban or build, never replay.
    pub phase: PhaseKind,
    /// The commitment to the plan (R7.8).
    pub commitment: Commitment,
}

/// Type 10, relayed.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Reveal {
    /// The sender's slot.
    pub from: u8,
    /// The round; 0 for the ban phase.
    pub round: u32,
    /// The attempt; always 0.
    pub attempt: u8,
    /// Ban or build, never replay.
    pub phase: PhaseKind,
    /// The nonce of the commitment.
    pub nonce: Nonce,
    /// The plan's bytes ([`crate::plan`]).
    pub plan: Vec<u8>,
}

/// Type 11, relayed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Digest {
    /// The sender's slot.
    pub from: u8,
    /// The round.
    pub round: u32,
    /// The attempt.
    pub attempt: u8,
    /// The board: 0 in the duel and the free-for-all, 1 to 4 in a round
    /// robin (section 16.5).
    pub board: u8,
    /// The tick the digest is of.
    pub tick: u32,
    /// Whether this is the digest of the final state.
    pub last: bool,
    /// The digest (R6.27).
    pub digest: StateDigest,
}

/// Type 12, relayed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Continue {
    /// The sender's slot.
    pub from: u8,
    /// The round.
    pub round: u32,
    /// The attempt.
    pub attempt: u8,
}

/// Type 13, client to host, then host to all, the sender included.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Surrender {
    /// The slot of the player who surrenders.
    pub from: u8,
}

/// Type 14, relayed.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Chat {
    /// The sender's slot.
    pub from: u8,
    /// The text, at most 200 characters.
    pub text: String,
}

/// Type 15, relayed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Rematch {
    /// The sender's slot.
    pub from: u8,
    /// Whether the player wants a rematch.
    pub wanted: bool,
}

/// Type 16, client to host.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Leave {
    /// The sender's slot.
    pub from: u8,
}

/// Type 17, host to all, the named player included.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Gone {
    /// The sender's slot.
    pub from: u8,
    /// The player who is gone.
    pub slot: u8,
    /// Why.
    pub reason: GoneReason,
}

/// Type 18, client to host and host to client.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Ping {
    /// The sender's slot.
    pub from: u8,
    /// A counter that goes up from 0.
    pub n: u32,
}

/// Type 19, the reply to a `Ping`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Pong {
    /// The sender's slot.
    pub from: u8,
    /// The value of the `Ping` it answers.
    pub n: u32,
}

/// Type 20, relayed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Speed {
    /// The sender's slot.
    pub from: u8,
    /// The battle speed the player chose.
    pub speed: BattleSpeed,
}

/// Any one of the twenty messages.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Message {
    /// Type 1.
    Hello(Hello),
    /// Type 2.
    Welcome(Welcome),
    /// Type 3.
    Refuse(Refuse),
    /// Type 4.
    Lobby(Lobby),
    /// Type 5.
    SetColour(SetColour),
    /// Type 6.
    SetReady(SetReady),
    /// Type 7.
    Start(Start),
    /// Type 8.
    Phase(Phase),
    /// Type 9.
    Commit(Commit),
    /// Type 10.
    Reveal(Reveal),
    /// Type 11.
    Digest(Digest),
    /// Type 12.
    Continue(Continue),
    /// Type 13.
    Surrender(Surrender),
    /// Type 14.
    Chat(Chat),
    /// Type 15.
    Rematch(Rematch),
    /// Type 16.
    Leave(Leave),
    /// Type 17.
    Gone(Gone),
    /// Type 18.
    Ping(Ping),
    /// Type 19.
    Pong(Pong),
    /// Type 20.
    Speed(Speed),
}

/// Section 7.2: the longest display name, in characters.
const MAX_NAME_CHARS: usize = 24;

/// Section 7.2: the longest chat text, in characters.
const MAX_CHAT_CHARS: usize = 200;

/// Section 12.6: the highest colour entry.
const MAX_COLOUR: u8 = 8;

impl Message {
    /// The message's type.
    pub fn message_type(&self) -> MessageType {
        match self {
            Message::Hello(_) => MessageType::Hello,
            Message::Welcome(_) => MessageType::Welcome,
            Message::Refuse(_) => MessageType::Refuse,
            Message::Lobby(_) => MessageType::Lobby,
            Message::SetColour(_) => MessageType::SetColour,
            Message::SetReady(_) => MessageType::SetReady,
            Message::Start(_) => MessageType::Start,
            Message::Phase(_) => MessageType::Phase,
            Message::Commit(_) => MessageType::Commit,
            Message::Reveal(_) => MessageType::Reveal,
            Message::Digest(_) => MessageType::Digest,
            Message::Continue(_) => MessageType::Continue,
            Message::Surrender(_) => MessageType::Surrender,
            Message::Chat(_) => MessageType::Chat,
            Message::Rematch(_) => MessageType::Rematch,
            Message::Leave(_) => MessageType::Leave,
            Message::Gone(_) => MessageType::Gone,
            Message::Ping(_) => MessageType::Ping,
            Message::Pong(_) => MessageType::Pong,
            Message::Speed(_) => MessageType::Speed,
        }
    }

    /// R7.4: the message's `from`: the sender's slot, or 255 in `Hello`.
    pub fn sender(&self) -> u8 {
        match self {
            Message::Hello(m) => m.from,
            Message::Welcome(m) => m.from,
            Message::Refuse(m) => m.from,
            Message::Lobby(m) => m.from,
            Message::SetColour(m) => m.from,
            Message::SetReady(m) => m.from,
            Message::Start(m) => m.from,
            Message::Phase(m) => m.from,
            Message::Commit(m) => m.from,
            Message::Reveal(m) => m.from,
            Message::Digest(m) => m.from,
            Message::Continue(m) => m.from,
            Message::Surrender(m) => m.from,
            Message::Chat(m) => m.from,
            Message::Rematch(m) => m.from,
            Message::Leave(m) => m.from,
            Message::Gone(m) => m.from,
            Message::Ping(m) => m.from,
            Message::Pong(m) => m.from,
            Message::Speed(m) => m.from,
        }
    }
}

/// A `Refuse` read from a message of another protocol version (section 7.3).
/// The layout of `Refuse` never changes, but a newer version may give a
/// reason this one does not know, so the reason stays a number.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ForeignRefuse {
    /// The version in the envelope.
    pub protocol_version: u16,
    /// The reason's number.
    pub reason: u8,
    /// The host's game version.
    pub host_version: String,
}

/// R7.2: the whole message as it travels: the 12 header bytes, then the
/// payload.
pub fn encode_message(message: &Message) -> Vec<u8> {
    let message_type = message.message_type().number();
    match message {
        Message::Hello(m) => encode_with_header(message_type, m),
        Message::Welcome(m) => encode_with_header(message_type, m),
        Message::Refuse(m) => encode_with_header(message_type, m),
        Message::Lobby(m) => encode_with_header(message_type, m),
        Message::SetColour(m) => encode_with_header(message_type, m),
        Message::SetReady(m) => encode_with_header(message_type, m),
        Message::Start(m) => encode_with_header(message_type, m),
        Message::Phase(m) => encode_with_header(message_type, m),
        Message::Commit(m) => encode_with_header(message_type, m),
        Message::Reveal(m) => encode_with_header(message_type, m),
        Message::Digest(m) => encode_with_header(message_type, m),
        Message::Continue(m) => encode_with_header(message_type, m),
        Message::Surrender(m) => encode_with_header(message_type, m),
        Message::Chat(m) => encode_with_header(message_type, m),
        Message::Rematch(m) => encode_with_header(message_type, m),
        Message::Leave(m) => encode_with_header(message_type, m),
        Message::Gone(m) => encode_with_header(message_type, m),
        Message::Ping(m) => encode_with_header(message_type, m),
        Message::Pong(m) => encode_with_header(message_type, m),
        Message::Speed(m) => encode_with_header(message_type, m),
    }
}

/// R7.2 and R7.3: reads one whole message, as a transport delivers it. Every
/// failure of R7.3 is an error: a wrong first four bytes, a different
/// protocol version, a reserved byte that is not zero, an unknown type, a
/// length over the limit or one that differs from the bytes given, a payload
/// that does not decode, bytes left over, or a value outside the range its
/// field allows. It never panics (CQ9).
///
/// A `name` of more than 24 characters and a chat `text` of more than 200
/// are values outside their fields' ranges (Q74): the message is refused,
/// and no text is ever cut.
pub fn decode_message(bytes: &[u8]) -> Result<Message, DecodeError> {
    let (header, rest) = split_header(bytes)?;
    if header.version != PROTOCOL_VERSION {
        return Err(DecodeError::Version {
            found: header.version,
        });
    }
    let message_type =
        MessageType::from_number(header.message_type).ok_or(DecodeError::UnknownType {
            found: header.message_type,
        })?;
    let payload = take_payload(header, rest, MAX_PAYLOAD_LEN)?;
    let message = decode_payload(message_type, payload)?;
    check_ranges(&message)?;
    Ok(message)
}

/// The postcard payload of a message of type `message_type`.
fn decode_payload(message_type: MessageType, payload: &[u8]) -> Result<Message, DecodeError> {
    Ok(match message_type {
        MessageType::Hello => Message::Hello(decode_postcard(payload)?),
        MessageType::Welcome => Message::Welcome(decode_postcard(payload)?),
        MessageType::Refuse => Message::Refuse(decode_postcard(payload)?),
        MessageType::Lobby => Message::Lobby(decode_postcard(payload)?),
        MessageType::SetColour => Message::SetColour(decode_postcard(payload)?),
        MessageType::SetReady => Message::SetReady(decode_postcard(payload)?),
        MessageType::Start => Message::Start(decode_postcard(payload)?),
        MessageType::Phase => Message::Phase(decode_postcard(payload)?),
        MessageType::Commit => Message::Commit(decode_postcard(payload)?),
        MessageType::Reveal => Message::Reveal(decode_postcard(payload)?),
        MessageType::Digest => Message::Digest(decode_postcard(payload)?),
        MessageType::Continue => Message::Continue(decode_postcard(payload)?),
        MessageType::Surrender => Message::Surrender(decode_postcard(payload)?),
        MessageType::Chat => Message::Chat(decode_postcard(payload)?),
        MessageType::Rematch => Message::Rematch(decode_postcard(payload)?),
        MessageType::Leave => Message::Leave(decode_postcard(payload)?),
        MessageType::Gone => Message::Gone(decode_postcard(payload)?),
        MessageType::Ping => Message::Ping(decode_postcard(payload)?),
        MessageType::Pong => Message::Pong(decode_postcard(payload)?),
        MessageType::Speed => Message::Speed(decode_postcard(payload)?),
    })
}

/// `Ok` when `condition` holds, otherwise [`DecodeError::OutOfRange`].
pub(crate) fn require(condition: bool) -> Result<(), DecodeError> {
    if condition {
        Ok(())
    } else {
        Err(DecodeError::OutOfRange)
    }
}

/// Whether `n` is a slot, 0 to 7 (R6.17).
pub(crate) fn is_slot(n: u8) -> bool {
    usize::from(n) < Slot::COUNT
}

/// Whether `n` is a colour entry, 1 to 8 (section 12.6).
pub(crate) fn is_colour(n: u8) -> bool {
    (1..=MAX_COLOUR).contains(&n)
}

/// Section 16.1: the number of layout `ffa-4`.
const LAYOUT_FFA_4: u8 = 2;

/// Section 16.1: the number of layout `rr-8`.
const LAYOUT_RR_8: u8 = 3;

/// Whether `n` is the number of a layout of sections 12.5 and 16.1: 0, 2 or
/// 3, and 1 (`test-8`), which only tests use and the lobby never offers
/// (section 16.5).
pub(crate) fn is_layout(n: u8) -> bool {
    n == LayoutId::Duel as u8 || n == LayoutId::Test8 as u8 || n == LAYOUT_FFA_4 || n == LAYOUT_RR_8
}

/// Whether `n` is a `walls` setting: 0 off, 1 to 5, 7 or 8 a wall layout, 6
/// random (section 16.5).
pub(crate) fn is_walls_setting(n: u8) -> bool {
    n <= MAX_WALLS_SETTING
}

/// Whether `text` is a game version: ASCII, at most 32 bytes (section 7.2).
fn is_game_version(text: &str) -> bool {
    text.len() <= MAX_VERSION_BYTES && text.is_ascii()
}

/// Whether `text` has at most `limit` characters (Unicode scalar values,
/// section 7.2).
fn has_at_most_chars(text: &str, limit: usize) -> bool {
    text.chars().nth(limit).is_none()
}

/// Whether `text` is a display name: at most 24 characters (R7.3).
fn is_name(text: &str) -> bool {
    has_at_most_chars(text, MAX_NAME_CHARS)
}

/// Whether `text` is a chat text: at most 200 characters (R7.3, R7.15).
fn is_chat_text(text: &str) -> bool {
    has_at_most_chars(text, MAX_CHAT_CHARS)
}

/// R7.3: every field that allows only some values holds one of them. The
/// choices that travel as a number were checked as they were read; this
/// checks the rest.
fn check_ranges(message: &Message) -> Result<(), DecodeError> {
    match message {
        Message::Hello(m) => {
            require(m.from == FROM_NOBODY)?;
            require(is_game_version(&m.game_version) && is_name(&m.name))
        }
        Message::Welcome(m) => {
            require(is_slot(m.from) && is_slot(m.your_slot))?;
            check_lobby(&m.lobby)
        }
        Message::Refuse(m) => require(is_slot(m.from) && is_game_version(&m.host_version)),
        Message::Lobby(m) => {
            require(is_slot(m.from))?;
            check_lobby(&m.lobby)
        }
        Message::SetColour(m) => require(is_slot(m.from) && is_colour(m.colour)),
        Message::Start(m) => {
            require(is_slot(m.from))?;
            check_lobby(&m.lobby)
        }
        Message::Commit(m) => require(is_slot(m.from) && m.phase != PhaseKind::Replay),
        Message::Reveal(m) => require(is_slot(m.from) && m.phase != PhaseKind::Replay),
        Message::Digest(m) => require(is_slot(m.from) && m.board <= MAX_BOARD),
        Message::Gone(m) => require(is_slot(m.from) && is_slot(m.slot)),
        Message::Chat(m) => require(is_slot(m.from) && is_chat_text(&m.text)),
        other => require(is_slot(other.sender())),
    }
}

/// The ranges of the `Lobby` fields, which `Welcome` and `Start` carry too.
fn check_lobby(lobby: &LobbyState) -> Result<(), DecodeError> {
    require(is_layout(lobby.layout) && is_walls_setting(lobby.settings.walls))?;
    require(lobby.seats.len() <= Slot::COUNT)?;
    for (index, seat) in lobby.seats.iter().enumerate() {
        require(usize::from(seat.slot) == index)?;
        check_seat(seat)?;
    }
    Ok(())
}

/// An empty seat has no name and colour 0; any other seat has a colour 1 to
/// 8 and a name of at most 24 characters.
fn check_seat(seat: &Seat) -> Result<(), DecodeError> {
    if seat.kind == SeatKind::Empty {
        require(seat.colour == 0 && seat.name.is_empty())
    } else {
        require(is_colour(seat.colour) && is_name(&seat.name))
    }
}

/// Section 7.3: reads a message of another protocol version as a `Refuse`,
/// if its type is 3. Returns `None` for any other type, for the version of
/// this client, and for bytes that are not such a message.
///
/// Its `host_version` follows the same rule as this version's: ASCII, at
/// most 32 bytes.
pub fn decode_foreign_refuse(bytes: &[u8]) -> Option<ForeignRefuse> {
    let (header, rest) = split_header(bytes).ok()?;
    if header.version == PROTOCOL_VERSION || header.message_type != MessageType::Refuse.number() {
        return None;
    }
    let payload = take_payload(header, rest, MAX_PAYLOAD_LEN).ok()?;
    let refuse: RawRefuse = decode_postcard(payload).ok()?;
    if !is_game_version(&refuse.host_version) {
        return None;
    }
    Some(ForeignRefuse {
        protocol_version: header.version,
        reason: refuse.reason,
        host_version: refuse.host_version,
    })
}

/// The layout of `Refuse`, which never changes, with the reason kept as a
/// number.
#[derive(Deserialize)]
struct RawRefuse {
    #[expect(
        dead_code,
        reason = "read to keep the layout; a foreign sender's slot is not used"
    )]
    from: u8,
    reason: u8,
    host_version: String,
}
