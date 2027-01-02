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
    decode_postcard, encode_with_header, split_header, split_own_header, take_payload,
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

/// Declares the twenty messages from one list of `Name = type number`
/// (section 7.2): [`MessageType`], [`Message`] with a variant for the struct
/// of each name, and every function that goes through all of them.
macro_rules! messages {
    ($($name:ident = $number:literal,)+) => {
        wire_enum! {
            /// The message type: the third field of the envelope (R7.2) and the
            /// "Type" column of section 7.2.
            MessageType {
                $(#[doc = concat!("Type ", $number, ".")] $name = $number,)+
            }
        }

        /// Any one of the twenty messages.
        #[derive(Clone, PartialEq, Eq, Hash, Debug)]
        pub enum Message {
            $(#[doc = concat!("Type ", $number, ".")] $name($name),)+
        }

        impl Message {
            /// The message's type.
            pub fn message_type(&self) -> MessageType {
                match self {
                    $(Message::$name(_) => MessageType::$name,)+
                }
            }

            /// R7.4: the message's `from`: the sender's slot, or 255 in `Hello`.
            pub fn sender(&self) -> u8 {
                match self {
                    $(Message::$name(m) => m.from,)+
                }
            }
        }

        /// R7.2: the whole message as it travels: the 12 header bytes, then the
        /// payload.
        pub fn encode_message(message: &Message) -> Vec<u8> {
            let message_type = message.message_type().number();
            match message {
                $(Message::$name(m) => encode_with_header(message_type, m),)+
            }
        }

        /// The postcard payload of a message of type `message_type`.
        fn decode_payload(
            message_type: MessageType,
            payload: &[u8],
        ) -> Result<Message, DecodeError> {
            Ok(match message_type {
                $(MessageType::$name => Message::$name(decode_postcard(payload)?),)+
            })
        }
    };
}

messages! {
    Hello = 1,
    Welcome = 2,
    Refuse = 3,
    Lobby = 4,
    SetColour = 5,
    SetReady = 6,
    Start = 7,
    Phase = 8,
    Commit = 9,
    Reveal = 10,
    Digest = 11,
    Continue = 12,
    Surrender = 13,
    Chat = 14,
    Rematch = 15,
    Leave = 16,
    Gone = 17,
    Ping = 18,
    Pong = 19,
    Speed = 20,
    SetName = 21,
    SetShare = 22,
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
    /// R19.1: the level an AI seat plays at, by the numbers a level is
    /// stored with: the `level` of a seat in `Lobby` (R19.3) and the
    /// `builder` of a seat in a match file (section 13.3). Number 4 is
    /// reserved for a level above Hard and is refused wherever it is read.
    AiLevel {
        /// 0: the random builder, for tests and the harness only; no lobby
        /// offers it. It is also what the seat of a person and an empty
        /// seat carry.
        Random = 0,
        /// 1: Easy.
        Easy = 1,
        /// 2: Medium.
        Medium = 2,
        /// 3: Hard.
        Hard = 3,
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
pub(crate) const MAX_WALLS_SETTING: u8 = 8;

/// The highest `board` of a `Digest`: 0 in the duel and the free-for-all,
/// 1 to 4 in a round robin (section 16.5). Whether the round has that board
/// is left to the receiver's match state.
pub const MAX_BOARD: u8 = 4;

/// Section 4.4: the build timer's values in seconds, in the order the lobby
/// offers them; 0 is No limit.
pub const BUILD_TIMERS_S: [u16; 6] = [30, 60, 90, 120, 180, BUILD_TIMER_NO_LIMIT];

/// Section 4.4: the build timer No limit.
pub const BUILD_TIMER_NO_LIMIT: u16 = 0;

/// Section 4.4: the starting life points the lobby offers by name: Short,
/// Standard and Long. Custom is any value from 1 to
/// [`MAX_STARTING_LP`].
pub const STARTING_LP_CHOICES: [u16; 3] = [1_500, 3_000, 5_000];

/// Section 4.4: the most starting life points, with Custom.
pub const MAX_STARTING_LP: u16 = 10_000;

/// Section 4.4: the points that win a free-for-all.
pub const POINTS_TO_WIN_CHOICES: [u16; 3] = [2_000, 3_000, 5_000];

/// Section 4.4: the bans per player.
pub const BANS_PER_PLAYER_CHOICES: [u8; 3] = [1, 2, 3];

/// Section 4.4: the gold per round, granted times the round number.
pub const GOLD_PER_ROUND_CHOICES: [u16; 3] = [150, 200, 300];

/// Section 4.4: the starting gold (R17.13).
pub const STARTING_GOLD_CHOICES: [u16; 3] = [0, 100, 200];

/// Section 4.4: the packs per round.
pub const PACKS_PER_ROUND_CHOICES: [u8; 4] = [2, 3, 4, 5];

/// Section 4.4: the longest battle in seconds.
pub const LONGEST_BATTLE_CHOICES_S: [u16; 3] = [180, 240, 360];

/// R20.4: the `card_ruleset` of the random draw, "0 for this draw and any
/// other value is a protocol error" until another way of drawing is built.
pub const CARD_RULESET_RANDOM: u8 = 0;

/// Section 4.4: the time the last player to lock in has left, with the last
/// player timer on (R4.2), in milliseconds.
pub const LAST_PLAYER_TIMER_MS: u32 = 60_000;

/// The match settings of the lobby, owned by the host (section 4.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MatchSettings {
    /// 0 off, 1 to 5, 7 or 8 that wall layout of sections 12.5 and 16.1, 6
    /// random (R16.1).
    pub walls: u8,
    /// Whether there is a ban phase before round 1.
    pub draft_ban: bool,
    /// The build timer in seconds, one of [`BUILD_TIMERS_S`]; 0 is No
    /// limit (R4.1).
    pub build_timer_s: u16,
    /// Whether the last player to lock in has at most 60 s left (R4.2).
    pub last_player_timer: bool,
    /// Starting life points, 1 to 10,000 (R8.20).
    pub starting_lp: u16,
    /// Points that win a free-for-all, one of [`POINTS_TO_WIN_CHOICES`]
    /// (R16.3).
    pub points_to_win: u16,
    /// Bans per player, 1 to 3 (R8.29).
    pub bans_per_player: u8,
    /// Gold per round, one of [`GOLD_PER_ROUND_CHOICES`] (R8.20).
    pub gold_per_round: u16,
    /// Packs per round, 2 to 5 (R8.22).
    pub packs_per_round: u8,
    /// The longest battle in seconds, one of [`LONGEST_BATTLE_CHOICES_S`]
    /// (R8.15).
    pub longest_battle_s: u16,
    /// Gold each player starts the match with, one of
    /// [`STARTING_GOLD_CHOICES`] (R17.13).
    pub starting_gold: u16,
    /// Whether reinforcement cards are on (R20.1).
    pub cards: bool,
    /// The way an offer is drawn (R20.4): [`CARD_RULESET_RANDOM`], the
    /// only one there is; any other value is a protocol error.
    pub card_ruleset: u8,
}

impl MatchSettings {
    /// Section 4.4: the settings an online lobby starts at. The numbers are
    /// those of section 12.4, which a test compares with `sim`'s table.
    pub const fn online_start() -> MatchSettings {
        MatchSettings {
            walls: WALLS_OFF,
            draft_ban: false,
            build_timer_s: 60,
            last_player_timer: false,
            starting_lp: 3_000,
            points_to_win: 3_000,
            bans_per_player: 2,
            gold_per_round: 200,
            packs_per_round: 3,
            longest_battle_s: 180,
            starting_gold: 100,
            cards: true,
            card_ruleset: CARD_RULESET_RANDOM,
        }
    }

    /// Section 4.4: the settings a lobby against the AI starts at: those of
    /// an online lobby, with the build timer at No limit (A126).
    pub const fn against_ai_start() -> MatchSettings {
        let mut settings = MatchSettings::online_start();
        settings.build_timer_s = BUILD_TIMER_NO_LIMIT;
        settings
    }

    /// R4.3: the numbers the simulation reads from these settings.
    pub fn rules(&self) -> sim::MatchRules {
        let ticks_per_second = sim::data::rule_constants().ticks_per_second;
        sim::MatchRules {
            starting_life_points: i32::from(self.starting_lp),
            gold_per_round: u32::from(self.gold_per_round),
            packs_per_round: u32::from(self.packs_per_round),
            bans_per_player: u32::from(self.bans_per_player),
            longest_battle_ticks: u32::from(self.longest_battle_s).saturating_mul(ticks_per_second),
            points_to_win: u32::from(self.points_to_win),
            starting_gold: u32::from(self.starting_gold),
            cards: self.cards,
        }
    }

    /// R4.1: the build phase's time in milliseconds, `None` with No limit.
    pub fn build_timer_ms(&self) -> Option<u32> {
        (self.build_timer_s != BUILD_TIMER_NO_LIMIT).then(|| u32::from(self.build_timer_s) * 1_000)
    }

    /// Section 4.4: whether every setting of section 4.4 holds one of its
    /// values (a value outside its list is a protocol error, section 7.2).
    /// The walls setting is checked apart (R16.1).
    pub fn is_valid(&self) -> bool {
        BUILD_TIMERS_S.contains(&self.build_timer_s)
            && (1..=MAX_STARTING_LP).contains(&self.starting_lp)
            && POINTS_TO_WIN_CHOICES.contains(&self.points_to_win)
            && BANS_PER_PLAYER_CHOICES.contains(&self.bans_per_player)
            && GOLD_PER_ROUND_CHOICES.contains(&self.gold_per_round)
            && PACKS_PER_ROUND_CHOICES.contains(&self.packs_per_round)
            && LONGEST_BATTLE_CHOICES_S.contains(&self.longest_battle_s)
            && STARTING_GOLD_CHOICES.contains(&self.starting_gold)
            && self.card_ruleset == CARD_RULESET_RANDOM
    }
}

/// One seat of the lobby.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Seat {
    /// The seat's slot.
    pub slot: u8,
    /// A person, the AI, or empty.
    pub kind: SeatKind,
    /// R19.3: the level of an AI seat, Easy, Medium or Hard on the wire;
    /// [`AiLevel::Random`] (0) for a person or an empty seat.
    pub level: AiLevel,
    /// The display name; empty for an empty seat.
    pub name: String,
    /// The entry number 1 to 8 of section 12.6; 0 for an empty seat.
    pub colour: u8,
    /// Whether the seat is ready.
    pub ready: bool,
    /// R22.12: whether the seat's player shares their matches, as their game
    /// last said; no for an AI's seat and an empty one.
    pub shares: bool,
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
    /// R22.12: whether the joiner shares their matches.
    pub shares: bool,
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

/// Type 21, client to host (A190): the sender's new display name, in the
/// lobby.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct SetName {
    /// The sender's slot.
    pub from: u8,
    /// The display name, at most 24 characters.
    pub name: String,
}

/// Type 22 (R22.12, A274): whether the sender shares their matches. Client
/// to host in the lobby, where the host gives the sender's seat the value and
/// says `Lobby`; relayed from `Start`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct SetShare {
    /// The sender's slot.
    pub from: u8,
    /// Whether the sender's Share matches setting is on.
    pub shares: bool,
}

/// Section 7.2: the longest display name, in characters.
pub const MAX_NAME_CHARS: usize = 24;

/// Section 7.2: the longest chat text, in characters.
pub const MAX_CHAT_CHARS: usize = 200;

/// Section 12.6: the highest colour entry; the entries are numbered from 1.
pub const MAX_COLOUR: u8 = 8;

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
    let (header, rest) = split_own_header(bytes)?;
    let message_type =
        MessageType::from_number(header.message_type).ok_or(DecodeError::UnknownType {
            found: header.message_type,
        })?;
    let payload = take_payload(header, rest, MAX_PAYLOAD_LEN)?;
    let message = decode_payload(message_type, payload)?;
    check_ranges(&message)?;
    Ok(message)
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

/// Whether `n` is the number of a layout of sections 12.5 and 16.1: 0, 2 or
/// 3, and 1 (`test-8`), which only tests use and the lobby never offers
/// (section 16.5).
pub(crate) fn is_layout(n: u8) -> bool {
    n == LayoutId::Duel as u8
        || n == LayoutId::Test8 as u8
        || n == LayoutId::Ffa4 as u8
        || n == LayoutId::Rr8 as u8
}

/// Whether `n` is a `walls` setting: 0 off, 1 to 5, 7 or 8 a wall layout, 6
/// random (section 16.5).
pub(crate) fn is_walls_setting(n: u8) -> bool {
    n <= MAX_WALLS_SETTING
}

/// Whether `text` is a game version: ASCII, at most 32 bytes (section 7.2).
pub(crate) fn is_game_version(text: &str) -> bool {
    text.len() <= MAX_VERSION_BYTES && text.is_ascii()
}

/// Whether `text` has at most `limit` characters (Unicode scalar values,
/// section 7.2).
fn has_at_most_chars(text: &str, limit: usize) -> bool {
    text.chars().nth(limit).is_none()
}

/// Whether `text` is a display name: at most 24 characters (R7.3).
pub(crate) fn is_name(text: &str) -> bool {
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
        Message::SetName(m) => require(is_slot(m.from) && is_name(&m.name)),
        other => require(is_slot(other.sender())),
    }
}

/// The ranges of the `Lobby` fields, which `Welcome` and `Start` carry too.
fn check_lobby(lobby: &LobbyState) -> Result<(), DecodeError> {
    require(is_layout(lobby.layout) && is_walls_setting(lobby.settings.walls))?;
    require(lobby.settings.is_valid())?;
    require(lobby.seats.len() <= Slot::COUNT)?;
    for (index, seat) in lobby.seats.iter().enumerate() {
        require(usize::from(seat.slot) == index)?;
        check_seat(seat)?;
    }
    Ok(())
}

/// An empty seat has no name and colour 0; any other seat has a colour 1 to
/// 8 and a name of at most 24 characters. R19.3: an AI seat has a level 1
/// to 3, and any other seat 0. R22.12: only a person's seat shares.
fn check_seat(seat: &Seat) -> Result<(), DecodeError> {
    require((seat.kind == SeatKind::Ai) != (seat.level == AiLevel::Random))?;
    require(seat.kind == SeatKind::Person || !seat.shares)?;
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
