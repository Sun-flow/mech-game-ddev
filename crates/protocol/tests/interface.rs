//! The numbers and the shape of the interface of `protocol`, fixed against
//! SPECS.md sections 7.2 and 13.3. These tests call no placeholder.

use protocol::envelope::{
    APPLICATION_PROTOCOL, CloseCode, FROM_HOST, FROM_NOBODY, HEADER_LEN, MAGIC, MAX_MESSAGE_LEN,
    MAX_PAYLOAD_LEN, MAX_VERSION_BYTES, PROTOCOL_VERSION,
};
use protocol::match_file::{
    AttemptStatus, FileEndReason, MATCH_FILE_TYPE, MAX_MATCH_FILE_PAYLOAD_LEN, MatchFile,
    MatchOutcome, NOBODY, OutReason,
};
use protocol::message::{
    AiLevel, BattleSpeed, Chat, Commit, Continue, Digest, Gone, GoneReason, Hello, Leave, Lobby,
    MessageType, Phase, PhaseKind, Ping, Pong, Refuse, RefuseReason, Rematch, Reveal, SeatKind,
    SetColour, SetName, SetReady, SetShare, Speed, Start, Surrender, WALLS_OFF, WALLS_RANDOM,
    Welcome,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

#[test]
fn r7_2_envelope_constants() {
    assert_eq!(MAGIC, *b"MGD1");
    assert_eq!(MAGIC, [0x4D, 0x47, 0x44, 0x31]);
    assert_eq!(PROTOCOL_VERSION, 8);
    assert_eq!(HEADER_LEN, 12);
    assert_eq!(MAX_PAYLOAD_LEN, 65_536);
    // Section 5.2: whole messages are byte strings up to 65,548 bytes.
    assert_eq!(MAX_MESSAGE_LEN, 65_548);
    assert_eq!(APPLICATION_PROTOCOL, b"mgd/1");
    assert_eq!(MAX_VERSION_BYTES, 32);
    assert_eq!(FROM_NOBODY, 255);
    assert_eq!(FROM_HOST, 0);
}

#[test]
fn message_types_are_numbered_as_in_section_7_2() {
    let table = [
        (MessageType::Hello, 1),
        (MessageType::Welcome, 2),
        (MessageType::Refuse, 3),
        (MessageType::Lobby, 4),
        (MessageType::SetColour, 5),
        (MessageType::SetReady, 6),
        (MessageType::Start, 7),
        (MessageType::Phase, 8),
        (MessageType::Commit, 9),
        (MessageType::Reveal, 10),
        (MessageType::Digest, 11),
        (MessageType::Continue, 12),
        (MessageType::Surrender, 13),
        (MessageType::Chat, 14),
        (MessageType::Rematch, 15),
        (MessageType::Leave, 16),
        (MessageType::Gone, 17),
        (MessageType::Ping, 18),
        (MessageType::Pong, 19),
        (MessageType::Speed, 20),
        (MessageType::SetName, 21),
        (MessageType::SetShare, 22),
    ];
    assert_eq!(table.len(), 22);
    for (message_type, number) in table {
        assert_eq!(message_type as u8, number, "{message_type:?}");
    }
}

#[test]
fn field_choices_are_numbered_as_in_section_7_2() {
    assert_eq!(RefuseReason::VersionDiffers as u8, 1);
    assert_eq!(RefuseReason::MatchFull as u8, 2);
    assert_eq!(RefuseReason::AlreadyStarted as u8, 3);
    assert_eq!(RefuseReason::LobbyClosed as u8, 4);

    assert_eq!(SeatKind::Person as u8, 0);
    assert_eq!(SeatKind::Ai as u8, 1);
    assert_eq!(SeatKind::Empty as u8, 2);

    assert_eq!(AiLevel::Random as u8, 0);
    assert_eq!(AiLevel::Easy as u8, 1);
    assert_eq!(AiLevel::Medium as u8, 2);
    assert_eq!(AiLevel::Hard as u8, 3);

    assert_eq!(PhaseKind::Ban as u8, 1);
    assert_eq!(PhaseKind::Build as u8, 2);
    assert_eq!(PhaseKind::Replay as u8, 3);

    assert_eq!(GoneReason::Left as u8, 1);
    assert_eq!(GoneReason::ConnectionLost as u8, 2);
    assert_eq!(GoneReason::Overdue as u8, 3);
    assert_eq!(GoneReason::ProtocolError as u8, 4);

    assert_eq!(BattleSpeed::X1 as u8, 1);
    assert_eq!(BattleSpeed::X2 as u8, 2);
    assert_eq!(BattleSpeed::X4 as u8, 4);

    assert_eq!(WALLS_OFF, 0);
    assert_eq!(WALLS_RANDOM, 6);
}

#[test]
fn r7_3_close_codes() {
    assert_eq!(CloseCode::Normal as u8, 0);
    assert_eq!(CloseCode::ProtocolError as u8, 1);
    assert_eq!(CloseCode::Version as u8, 2);
}

#[test]
fn match_file_numbers_are_those_of_section_13_3() {
    assert_eq!(MATCH_FILE_TYPE, 100);
    assert_eq!(MAX_MATCH_FILE_PAYLOAD_LEN, 16 * 1024 * 1024);
    assert_eq!(NOBODY, 255);

    assert_eq!(AttemptStatus::Verified as u8, 1);
    assert_eq!(AttemptStatus::NotVerified as u8, 2);
    assert_eq!(AttemptStatus::NotConfirmed as u8, 3);
    assert_eq!(AttemptStatus::NotFinished as u8, 4);

    assert_eq!(MatchOutcome::NotFinished as u8, 0);
    assert_eq!(MatchOutcome::Won as u8, 1);
    assert_eq!(MatchOutcome::Draw as u8, 2);
    assert_eq!(MatchOutcome::NotVerified as u8, 3);

    assert_eq!(FileEndReason::None as u8, 0);
    assert_eq!(FileEndReason::LifePoints as u8, 1);
    assert_eq!(FileEndReason::Surrender as u8, 2);
    assert_eq!(FileEndReason::Forfeit as u8, 3);
    assert_eq!(FileEndReason::BothOut as u8, 4);
    assert_eq!(FileEndReason::BothInvalid as u8, 5);

    assert_eq!(OutReason::None as u8, 0);
    assert_eq!(OutReason::Left as u8, 1);
    assert_eq!(OutReason::ConnectionLost as u8, 2);
    assert_eq!(OutReason::Overdue as u8, 3);
    assert_eq!(OutReason::ProtocolError as u8, 4);
    assert_eq!(OutReason::InvalidPlan as u8, 5);
}

fn encodes_and_decodes<T: Serialize + DeserializeOwned>() {}

/// R7.2: every payload is a serde encoding of its struct; the match file's
/// payload too (section 13.3). The JSON form of events and reports belongs
/// to `gamelog` (sections 13.2 and 13.4). This test is the list of those
/// promises; it passes by compiling.
#[test]
fn every_payload_type_has_its_encoding() {
    encodes_and_decodes::<Hello>();
    encodes_and_decodes::<Welcome>();
    encodes_and_decodes::<Refuse>();
    encodes_and_decodes::<Lobby>();
    encodes_and_decodes::<SetColour>();
    encodes_and_decodes::<SetReady>();
    encodes_and_decodes::<Start>();
    encodes_and_decodes::<Phase>();
    encodes_and_decodes::<Commit>();
    encodes_and_decodes::<Reveal>();
    encodes_and_decodes::<Digest>();
    encodes_and_decodes::<Continue>();
    encodes_and_decodes::<Surrender>();
    encodes_and_decodes::<Chat>();
    encodes_and_decodes::<Rematch>();
    encodes_and_decodes::<Leave>();
    encodes_and_decodes::<Gone>();
    encodes_and_decodes::<Ping>();
    encodes_and_decodes::<Pong>();
    encodes_and_decodes::<Speed>();
    encodes_and_decodes::<SetName>();
    encodes_and_decodes::<SetShare>();
    encodes_and_decodes::<MatchFile>();
}

/// R7.3: the close codes and their numbers; an unknown number is no code.
#[test]
fn close_codes_have_the_numbers_of_the_spec() {
    assert_eq!(CloseCode::Normal.number(), 0);
    assert_eq!(CloseCode::ProtocolError.number(), 1);
    assert_eq!(CloseCode::Version.number(), 2);
    for code in [
        CloseCode::Normal,
        CloseCode::ProtocolError,
        CloseCode::Version,
    ] {
        assert_eq!(CloseCode::from_number(code.number()), Some(code));
    }
    assert_eq!(CloseCode::from_number(3), None);
}
