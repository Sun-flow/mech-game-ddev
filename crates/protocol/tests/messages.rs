//! The twenty messages of section 7.2: their bytes, their round trip, and
//! every failure of R7.3. Expected bytes are written out by hand from the
//! field encodings of section 7.2.

mod common;

use common::{STARTING_SETTINGS_BYTES, header_bytes};
use proptest::prelude::*;
use protocol::envelope::{
    DecodeError, HEADER_LEN, Header, MAX_PAYLOAD_LEN, MAX_VERSION_BYTES, encode_header,
};
use protocol::hash::{Commitment, MatchId, Nonce, StateDigest};
use protocol::message::{
    AiLevel, BattleSpeed, Chat, Commit, Continue, Digest, ForeignRefuse, Gone, GoneReason, Hello,
    Leave, Lobby, LobbyState, MatchSettings, Message, MessageType, Phase, PhaseKind, Ping, Pong,
    Refuse, RefuseReason, Rematch, Reveal, Seat, SeatKind, SetColour, SetName, SetReady, SetShare,
    Speed, Start, Surrender, Welcome, decode_foreign_refuse, decode_message, encode_message,
};

/// A whole message of protocol version 8 with a hand-written payload.
fn raw_message(message_type: u8, payload: &[u8]) -> Vec<u8> {
    let mut bytes = header_bytes(8, message_type, payload.len());
    bytes.extend_from_slice(payload);
    bytes
}

fn two_seat_lobby() -> LobbyState {
    LobbyState {
        layout: 0,
        settings: MatchSettings {
            walls: 6,
            draft_ban: true,
            ..MatchSettings::online_start()
        },
        seats: vec![
            Seat {
                slot: 0,
                kind: SeatKind::Person,
                level: AiLevel::Random,
                name: "Player 1".to_string(),
                colour: 3,
                ready: true,
                shares: true,
            },
            Seat {
                slot: 1,
                kind: SeatKind::Empty,
                level: AiLevel::Random,
                name: String::new(),
                colour: 0,
                ready: false,
                shares: false,
            },
        ],
    }
}

/// One message of each of the types, in type order.
fn one_of_each() -> Vec<Message> {
    vec![
        Message::Hello(Hello {
            from: 255,
            game_version: "0.2.0".to_string(),
            name: "NAME".to_string(),
            shares: false,
        }),
        Message::Welcome(Welcome {
            from: 0,
            your_slot: 1,
            lobby: two_seat_lobby(),
        }),
        Message::Refuse(Refuse {
            from: 0,
            reason: RefuseReason::MatchFull,
            host_version: "0.2.0".to_string(),
        }),
        Message::Lobby(Lobby {
            from: 0,
            lobby: two_seat_lobby(),
        }),
        Message::SetColour(SetColour { from: 1, colour: 8 }),
        Message::SetReady(SetReady {
            from: 1,
            ready: true,
        }),
        Message::Start(Start {
            from: 0,
            match_id: MatchId([0xA5; 16]),
            lobby: two_seat_lobby(),
        }),
        Message::Phase(Phase {
            from: 0,
            round: 3,
            attempt: 1,
            phase: PhaseKind::Replay,
        }),
        Message::Commit(Commit {
            from: 1,
            round: 0,
            attempt: 0,
            phase: PhaseKind::Ban,
            commitment: Commitment([0x11; 32]),
        }),
        Message::Reveal(Reveal {
            from: 1,
            round: 2,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce: Nonce([0x22; 32]),
            plan: vec![1, 2, 3, 0, 255],
        }),
        Message::Digest(Digest {
            from: 0,
            round: 2,
            attempt: 0,
            board: 4,
            tick: 5_400,
            last: true,
            digest: StateDigest([0x33; 16]),
        }),
        Message::Continue(Continue {
            from: 1,
            round: 2,
            attempt: 1,
        }),
        Message::Surrender(Surrender { from: 1 }),
        Message::Chat(Chat {
            from: 0,
            text: "gg, é ✓".to_string(),
        }),
        Message::Rematch(Rematch {
            from: 1,
            wanted: false,
        }),
        Message::Leave(Leave { from: 1 }),
        Message::Gone(Gone {
            from: 0,
            slot: 1,
            reason: GoneReason::Overdue,
        }),
        Message::Ping(Ping {
            from: 1,
            n: u32::MAX,
        }),
        Message::Pong(Pong { from: 0, n: 0 }),
        Message::Speed(Speed {
            from: 1,
            speed: BattleSpeed::X4,
        }),
        Message::SetName(SetName {
            from: 1,
            name: "NAME".to_string(),
        }),
        Message::SetShare(SetShare {
            from: 1,
            shares: true,
        }),
    ]
}

// ---------------------------------------------------------------------------
// Round trips and types

#[test]
fn section_13_8_every_message_round_trips() {
    let messages = one_of_each();
    assert_eq!(messages.len(), 22);
    for message in messages {
        let bytes = encode_message(&message);
        assert_eq!(decode_message(&bytes), Ok(message.clone()), "{message:?}");
    }
}

#[test]
fn message_types_and_header_types_agree() {
    for (index, message) in one_of_each().into_iter().enumerate() {
        let number = u8::try_from(index + 1).unwrap();
        assert_eq!(message.message_type().number(), number);
        assert_eq!(
            MessageType::from_number(number),
            Some(message.message_type())
        );
        let bytes = encode_message(&message);
        assert_eq!(bytes[6], number, "{message:?}");
        assert_eq!(&bytes[0..6], &[0x4D, 0x47, 0x44, 0x31, 0x08, 0x00]);
        assert_eq!(bytes[7], 0);
        let payload_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        assert_eq!(payload_len as usize, bytes.len() - HEADER_LEN);
    }
}

#[test]
fn message_type_numbers_outside_1_to_22_are_none() {
    assert_eq!(MessageType::from_number(0), None);
    assert_eq!(MessageType::from_number(23), None);
    assert_eq!(MessageType::from_number(100), None);
    assert_eq!(MessageType::from_number(255), None);
    for n in 1..=22 {
        assert_eq!(
            MessageType::from_number(n).map(MessageType::number),
            Some(n)
        );
    }
}

#[test]
fn field_choice_numbers_convert_both_ways() {
    assert_eq!(
        RefuseReason::from_number(4),
        Some(RefuseReason::LobbyClosed)
    );
    assert_eq!(RefuseReason::from_number(0), None);
    assert_eq!(RefuseReason::from_number(5), None);
    assert_eq!(SeatKind::from_number(2), Some(SeatKind::Empty));
    assert_eq!(SeatKind::from_number(3), None);
    // R19.1: 0 the random builder, 1 Easy, 2 Medium, 3 Hard; 4 is reserved
    // and refused.
    assert_eq!(AiLevel::from_number(0), Some(AiLevel::Random));
    assert_eq!(AiLevel::from_number(1), Some(AiLevel::Easy));
    assert_eq!(AiLevel::from_number(2), Some(AiLevel::Medium));
    assert_eq!(AiLevel::from_number(3), Some(AiLevel::Hard));
    assert_eq!(AiLevel::from_number(4), None);
    assert_eq!(AiLevel::from_number(255), None);
    assert_eq!(AiLevel::Hard.number(), 3);
    assert_eq!(PhaseKind::from_number(3), Some(PhaseKind::Replay));
    assert_eq!(PhaseKind::from_number(0), None);
    assert_eq!(GoneReason::from_number(4), Some(GoneReason::ProtocolError));
    assert_eq!(GoneReason::from_number(5), None);
    assert_eq!(BattleSpeed::from_number(2), Some(BattleSpeed::X2));
    assert_eq!(BattleSpeed::from_number(3), None);
    assert_eq!(BattleSpeed::X4.number(), 4);
}

#[test]
fn r7_4_sender_is_the_from_field() {
    let senders: Vec<u8> = one_of_each().iter().map(Message::sender).collect();
    assert_eq!(
        senders,
        vec![
            255, 0, 0, 0, 1, 1, 0, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 0, 1, 1, 1
        ]
    );
}

// ---------------------------------------------------------------------------
// Exact bytes

#[test]
fn ping_bytes() {
    // from 1; n 300 as a variable-length integer: AC 02.
    let bytes = encode_message(&Message::Ping(Ping { from: 1, n: 300 }));
    assert_eq!(
        bytes,
        vec![
            0x4D, 0x47, 0x44, 0x31, 0x08, 0x00, 18, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0xAC, 0x02
        ]
    );
}

#[test]
fn hello_bytes() {
    let bytes = encode_message(&Message::Hello(Hello {
        from: 255,
        game_version: "0.2.0".to_string(),
        name: "NAME".to_string(),
        shares: true,
    }));
    // R22.12: `shares` after the name.
    let payload = [
        0xFF, 5, b'0', b'.', b'2', b'.', b'0', 4, b'N', b'A', b'M', b'E', 1,
    ];
    assert_eq!(bytes, raw_message(1, &payload));
}

#[test]
fn lobby_bytes() {
    let bytes = encode_message(&Message::Lobby(Lobby {
        from: 0,
        lobby: two_seat_lobby(),
    }));
    // R19.3: no `ai_builder` after `draft_ban`, and each seat's `level`
    // after its `kind`. R22.12: each seat's `shares` after its `ready`.
    let mut payload = vec![0, 0, 6, 1];
    payload.extend_from_slice(&STARTING_SETTINGS_BYTES);
    payload.extend_from_slice(&[2, 0, 0, 0, 8]);
    payload.extend_from_slice(b"Player 1");
    payload.extend_from_slice(&[3, 1, 1, 1, 2, 0, 0, 0, 0, 0]);
    assert_eq!(bytes, raw_message(4, &payload));
}

#[test]
fn start_bytes_put_the_match_id_before_the_lobby() {
    let bytes = encode_message(&Message::Start(Start {
        from: 0,
        match_id: MatchId([0xA5; 16]),
        lobby: two_seat_lobby(),
    }));
    let mut payload = vec![0];
    payload.extend_from_slice(&[0xA5; 16]);
    payload.extend_from_slice(&[0, 6, 1]);
    payload.extend_from_slice(&STARTING_SETTINGS_BYTES);
    payload.extend_from_slice(&[2, 0, 0, 0, 8]);
    payload.extend_from_slice(b"Player 1");
    payload.extend_from_slice(&[3, 1, 1, 1, 2, 0, 0, 0, 0, 0]);
    assert_eq!(bytes, raw_message(7, &payload));
}

#[test]
fn commit_bytes_hold_the_commitment_without_a_length() {
    let bytes = encode_message(&Message::Commit(Commit {
        from: 0,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        commitment: Commitment([7; 32]),
    }));
    let mut payload = vec![0, 1, 0, 2];
    payload.extend_from_slice(&[7; 32]);
    assert_eq!(bytes, raw_message(9, &payload));
}

#[test]
fn reveal_bytes_hold_the_plan_as_a_byte_string() {
    let bytes = encode_message(&Message::Reveal(Reveal {
        from: 1,
        round: 200,
        attempt: 0,
        phase: PhaseKind::Build,
        nonce: Nonce([9; 32]),
        plan: vec![0xDE, 0xAD],
    }));
    // round 200 as a variable-length integer: C8 01.
    let mut payload = vec![1, 0xC8, 0x01, 0, 2];
    payload.extend_from_slice(&[9; 32]);
    payload.extend_from_slice(&[2, 0xDE, 0xAD]);
    assert_eq!(bytes, raw_message(10, &payload));
}

#[test]
fn digest_bytes() {
    let bytes = encode_message(&Message::Digest(Digest {
        from: 1,
        round: 1,
        attempt: 0,
        board: 3,
        tick: 5_400,
        last: true,
        digest: StateDigest([0xCD; 16]),
    }));
    // board 3 after attempt (section 16.5); tick 5,400 = 0x1518: 98 2A.
    let mut payload = vec![1, 1, 0, 3, 0x98, 0x2A, 1];
    payload.extend_from_slice(&[0xCD; 16]);
    assert_eq!(bytes, raw_message(11, &payload));
}

#[test]
fn small_message_bytes() {
    let cases: Vec<(Message, u8, Vec<u8>)> = vec![
        (
            Message::Refuse(Refuse {
                from: 0,
                reason: RefuseReason::VersionDiffers,
                host_version: "1".to_string(),
            }),
            3,
            vec![0, 1, 1, b'1'],
        ),
        (
            Message::Welcome(Welcome {
                from: 0,
                your_slot: 1,
                lobby: LobbyState {
                    layout: 0,
                    settings: MatchSettings {
                        walls: 0,
                        draft_ban: false,
                        ..MatchSettings::online_start()
                    },
                    seats: vec![],
                },
            }),
            2,
            [&[0, 1, 0, 0, 0][..], &STARTING_SETTINGS_BYTES, &[0]].concat(),
        ),
        (
            Message::SetColour(SetColour { from: 1, colour: 5 }),
            5,
            vec![1, 5],
        ),
        (
            Message::SetReady(SetReady {
                from: 1,
                ready: false,
            }),
            6,
            vec![1, 0],
        ),
        (
            Message::Phase(Phase {
                from: 0,
                round: 0,
                attempt: 0,
                phase: PhaseKind::Ban,
            }),
            8,
            vec![0, 0, 0, 1],
        ),
        (
            Message::Continue(Continue {
                from: 1,
                round: 128,
                attempt: 1,
            }),
            12,
            vec![1, 0x80, 0x01, 1],
        ),
        (Message::Surrender(Surrender { from: 1 }), 13, vec![1]),
        (
            Message::Chat(Chat {
                from: 0,
                text: "é".to_string(),
            }),
            14,
            vec![0, 2, 0xC3, 0xA9],
        ),
        (
            Message::Rematch(Rematch {
                from: 0,
                wanted: true,
            }),
            15,
            vec![0, 1],
        ),
        (Message::Leave(Leave { from: 1 }), 16, vec![1]),
        (
            Message::Gone(Gone {
                from: 0,
                slot: 1,
                reason: GoneReason::Left,
            }),
            17,
            vec![0, 1, 1],
        ),
        (Message::Pong(Pong { from: 0, n: 127 }), 19, vec![0, 127]),
        (
            Message::Speed(Speed {
                from: 1,
                speed: BattleSpeed::X2,
            }),
            20,
            vec![1, 2],
        ),
    ];
    for (message, message_type, payload) in cases {
        assert_eq!(
            encode_message(&message),
            raw_message(message_type, &payload),
            "{message:?}"
        );
        assert_eq!(
            decode_message(&raw_message(message_type, &payload)),
            Ok(message)
        );
    }
}

// ---------------------------------------------------------------------------
// R7.3: bad input

#[test]
fn r7_3_fewer_bytes_than_the_header_is_truncated() {
    for len in 0..HEADER_LEN {
        let bytes = vec![0x4D; len];
        assert_eq!(decode_message(&bytes), Err(DecodeError::Truncated), "{len}");
    }
}

#[test]
fn r7_3_fewer_bytes_than_the_header_says_is_truncated() {
    let mut bytes = header_bytes(8, 18, 3);
    bytes.extend_from_slice(&[1, 0xAC]);
    assert_eq!(decode_message(&bytes), Err(DecodeError::Truncated));
}

#[test]
fn r7_3_every_prefix_of_every_message_is_an_error() {
    for message in one_of_each() {
        let bytes = encode_message(&message);
        for len in 0..bytes.len() {
            assert!(decode_message(&bytes[..len]).is_err(), "{message:?} {len}");
        }
    }
}

#[test]
fn r7_3_wrong_magic() {
    let mut bytes = raw_message(18, &[1, 0]);
    bytes[0] = b'X';
    assert_eq!(decode_message(&bytes), Err(DecodeError::Magic));
}

#[test]
fn r7_3_different_protocol_version_has_close_code_2() {
    for version in [0_u16, 1, 2, 3, 0x0400, u16::MAX] {
        let mut bytes = header_bytes(version, 18, 2);
        bytes.extend_from_slice(&[1, 0]);
        let error = decode_message(&bytes);
        assert_eq!(error, Err(DecodeError::Version { found: version }));
        assert_eq!(error.unwrap_err().close_code().number(), 2);
    }
}

#[test]
fn r7_3_reserved_byte_not_zero() {
    let mut bytes = raw_message(18, &[1, 0]);
    bytes[7] = 0x80;
    assert_eq!(decode_message(&bytes), Err(DecodeError::Reserved));
}

#[test]
fn r7_3_unknown_type() {
    for message_type in [0_u8, 23, 99, 100, 255] {
        assert_eq!(
            decode_message(&raw_message(message_type, &[1])),
            Err(DecodeError::UnknownType {
                found: message_type
            })
        );
    }
}

#[test]
fn r7_3_length_over_the_limit() {
    let mut bytes = header_bytes(8, 14, MAX_PAYLOAD_LEN + 1);
    bytes.extend_from_slice(&[0, 0]);
    assert_eq!(decode_message(&bytes), Err(DecodeError::TooLong));

    let huge = encode_header(Header {
        version: 8,
        message_type: 14,
        payload_len: u32::MAX,
    });
    assert_eq!(decode_message(&huge), Err(DecodeError::TooLong));
}

#[test]
fn r7_2_payload_of_exactly_the_limit_is_read() {
    // A Reveal whose payload is exactly 65,536 bytes.
    // from, round, attempt, phase: 4 bytes; nonce 32; plan length 3 bytes
    // (65,497 = 0xFFD9: D9 FF 03); then 65,497 plan bytes.
    let plan_len = MAX_PAYLOAD_LEN - 4 - 32 - 3;
    assert_eq!(plan_len, 65_497);
    let mut payload = vec![0, 1, 0, 2];
    payload.extend_from_slice(&[0; 32]);
    payload.extend_from_slice(&[0xD9, 0xFF, 0x03]);
    payload.extend(std::iter::repeat_n(0xAB, plan_len));
    assert_eq!(payload.len(), MAX_PAYLOAD_LEN);
    let decoded = decode_message(&raw_message(10, &payload)).unwrap();
    let Message::Reveal(reveal) = decoded else {
        panic!("not a Reveal");
    };
    assert_eq!(reveal.plan.len(), plan_len);
}

#[test]
fn r7_3_more_bytes_than_the_header_says_are_left_over() {
    let mut bytes = raw_message(18, &[1, 0]);
    bytes.push(0);
    assert_eq!(decode_message(&bytes), Err(DecodeError::Leftover));
}

#[test]
fn r7_3_payload_bytes_left_over_after_decoding() {
    // A Ping payload with one byte too many.
    assert_eq!(
        decode_message(&raw_message(18, &[1, 0, 0])),
        Err(DecodeError::Leftover)
    );
    // Surrender and Leave have only `from`.
    assert_eq!(
        decode_message(&raw_message(13, &[1, 1])),
        Err(DecodeError::Leftover)
    );
    assert_eq!(
        decode_message(&raw_message(16, &[1, 0])),
        Err(DecodeError::Leftover)
    );
}

#[test]
fn r7_3_payload_that_does_not_decode() {
    let cases: Vec<(u8, Vec<u8>)> = vec![
        // An empty payload.
        (18, vec![]),
        // A Ping without its n.
        (18, vec![1]),
        // A yes/no that is 2.
        (6, vec![1, 2]),
        // A variable-length integer that never ends.
        (18, vec![1, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
        // A u32 over its width: 2^32 as five bytes.
        (18, vec![1, 0x80, 0x80, 0x80, 0x80, 0x10]),
        // Text that is not UTF-8.
        (14, vec![0, 2, 0xC3, 0x28]),
        // Text longer than the payload.
        (14, vec![0, 50, b'a']),
        // A plan whose length says more than there is.
        (10, {
            let mut payload = vec![0, 1, 0, 2];
            payload.extend_from_slice(&[0; 32]);
            payload.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]);
            payload
        }),
        // A seat list that says more seats than there are.
        (4, vec![0, 0, 0, 0, 0, 200]),
    ];
    for (message_type, payload) in cases {
        assert_eq!(
            decode_message(&raw_message(message_type, &payload)),
            Err(DecodeError::Payload),
            "type {message_type} {payload:?}"
        );
    }
}

fn assert_out_of_range(message: &Message) {
    assert_eq!(
        decode_message(&encode_message(message)),
        Err(DecodeError::OutOfRange),
        "{message:?}"
    );
}

#[test]
fn r7_3_choice_numbers_the_field_does_not_allow() {
    let cases: Vec<(u8, Vec<u8>)> = vec![
        // Refuse reason 0 and 5.
        (3, vec![0, 0, 0]),
        (3, vec![0, 5, 0]),
        // Phase 0 and 4.
        (8, vec![0, 1, 0, 0]),
        (8, vec![0, 1, 0, 4]),
        // Gone reason 0 and 5.
        (17, vec![0, 1, 0]),
        (17, vec![0, 1, 5]),
        // Speed 0, 3 and 8.
        (20, vec![1, 0]),
        (20, vec![1, 3]),
        (20, vec![1, 8]),
        // A lobby whose seat kind is 3.
        (
            4,
            [
                &[0, 0, 0, 0][..],
                &STARTING_SETTINGS_BYTES,
                &[1, 0, 3, 0, 0, 0, 0],
            ]
            .concat(),
        ),
        // R19.3: a lobby whose AI seat has the reserved level 4, and one
        // with level 9.
        (
            4,
            [
                &[0, 0, 0, 0][..],
                &STARTING_SETTINGS_BYTES,
                &[1, 0, 1, 4, 1, b'A', 1, 1],
            ]
            .concat(),
        ),
        (
            4,
            [
                &[0, 0, 0, 0][..],
                &STARTING_SETTINGS_BYTES,
                &[1, 0, 1, 9, 1, b'A', 1, 1],
            ]
            .concat(),
        ),
    ];
    for (message_type, payload) in cases {
        assert_eq!(
            decode_message(&raw_message(message_type, &payload)),
            Err(DecodeError::OutOfRange),
            "type {message_type} {payload:?}"
        );
    }
}

#[test]
fn r7_3_commit_and_reveal_never_carry_phase_3() {
    assert_out_of_range(&Message::Commit(Commit {
        from: 1,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Replay,
        commitment: Commitment([0; 32]),
    }));
    assert_out_of_range(&Message::Reveal(Reveal {
        from: 1,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Replay,
        nonce: Nonce([0; 32]),
        plan: vec![],
    }));
}

#[test]
fn r7_4_from_is_255_in_hello_and_a_slot_0_to_7_elsewhere() {
    for from in [0_u8, 7, 8, 254] {
        assert_out_of_range(&Message::Hello(Hello {
            from,
            game_version: "0.2.0".to_string(),
            name: "NAME".to_string(),
            shares: false,
        }));
    }
    for from in [8_u8, 100, 255] {
        assert_out_of_range(&Message::Ping(Ping { from, n: 0 }));
        assert_out_of_range(&Message::Surrender(Surrender { from }));
        assert_out_of_range(&Message::Lobby(Lobby {
            from,
            lobby: two_seat_lobby(),
        }));
    }
    let seven = Message::Ping(Ping { from: 7, n: 0 });
    assert_eq!(decode_message(&encode_message(&seven)), Ok(seven));
}

#[test]
fn slot_fields_are_0_to_7() {
    assert_out_of_range(&Message::Welcome(Welcome {
        from: 0,
        your_slot: 8,
        lobby: two_seat_lobby(),
    }));
    assert_out_of_range(&Message::Gone(Gone {
        from: 0,
        slot: 8,
        reason: GoneReason::Left,
    }));
    let gone = Message::Gone(Gone {
        from: 0,
        slot: 7,
        reason: GoneReason::Left,
    });
    assert_eq!(decode_message(&encode_message(&gone)), Ok(gone));
}

#[test]
fn set_colour_is_1_to_8() {
    assert_out_of_range(&Message::SetColour(SetColour { from: 1, colour: 0 }));
    assert_out_of_range(&Message::SetColour(SetColour { from: 1, colour: 9 }));
    for colour in 1..=8 {
        let message = Message::SetColour(SetColour { from: 1, colour });
        assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }
}

fn lobby_message(lobby: LobbyState) -> Message {
    Message::Lobby(Lobby { from: 0, lobby })
}

/// Section 16.5: `walls` takes 0 to 8: off, wall layouts 1 to 5, random,
/// and wall layouts 7 and 8 of `ffa-4`.
#[test]
fn section_16_5_lobby_walls_setting_is_0_to_8() {
    for walls in 0..=8 {
        let mut lobby = two_seat_lobby();
        lobby.settings.walls = walls;
        let message = lobby_message(lobby);
        assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }
    for walls in [9, 100, 255] {
        let mut lobby = two_seat_lobby();
        lobby.settings.walls = walls;
        assert_out_of_range(&lobby_message(lobby));
    }
}

/// Section 16.5: `layout` takes 0, 2 or 3, and 1 (`test-8`) for tests.
#[test]
fn section_16_5_lobby_layout_is_a_layout_of_sections_12_5_and_16_1() {
    for layout in 0..=3 {
        let mut lobby = two_seat_lobby();
        lobby.layout = layout;
        let message = lobby_message(lobby);
        assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }
    for layout in [4, 100, 255] {
        let mut lobby = two_seat_lobby();
        lobby.layout = layout;
        assert_out_of_range(&lobby_message(lobby));
    }
}

/// The same ranges hold in `Welcome` and `Start`, which carry the lobby.
#[test]
fn section_16_5_the_new_ranges_hold_in_welcome_and_start_too() {
    let mut lobby = two_seat_lobby();
    lobby.layout = 3;
    lobby.settings.walls = 8;
    assert_round_trips(&Message::Welcome(Welcome {
        from: 0,
        your_slot: 1,
        lobby: lobby.clone(),
    }));
    assert_round_trips(&Message::Start(Start {
        from: 0,
        match_id: MatchId([0; 16]),
        lobby: lobby.clone(),
    }));
    lobby.settings.walls = 9;
    assert_out_of_range(&Message::Start(Start {
        from: 0,
        match_id: MatchId([0; 16]),
        lobby,
    }));
}

fn digest_on_board(board: u8) -> Message {
    Message::Digest(Digest {
        from: 2,
        round: 4,
        attempt: 1,
        board,
        tick: 30,
        last: false,
        digest: StateDigest([0x5A; 16]),
    })
}

/// Section 16.5: `board` is 0 in the duel and the free-for-all, 1 to 4 in a
/// round robin; anything higher no round has.
#[test]
fn section_16_5_digest_board_is_0_to_4() {
    for board in 0..=4 {
        assert_round_trips(&digest_on_board(board));
    }
    for board in [5, 8, 255] {
        assert_out_of_range(&digest_on_board(board));
    }
}

/// Section 4.4 (A142, A151, A190, R19.3, R20.1, R22.12): protocol version 8; a
/// client of version 7, 6, 5, 4, 3, 2 or 1 is refused with close code 2,
/// whatever its message.
#[test]
fn section_4_4_protocol_version_8_refuses_versions_7_to_1() {
    assert_eq!(protocol::envelope::PROTOCOL_VERSION, 8);
    for message in one_of_each() {
        let mut bytes = encode_message(&message);
        assert_eq!(&bytes[4..6], &[0x08, 0x00], "{message:?}");
        for older in [7, 6, 5, 4, 3, 2, 1] {
            bytes[4] = older;
            let error = decode_message(&bytes);
            let found = u16::from(older);
            assert_eq!(error, Err(DecodeError::Version { found }), "{message:?}");
            assert_eq!(error.unwrap_err().close_code().number(), 2);
        }
    }
}

/// R19.3: "1 to 3 for an AI seat, 0 for a person or an empty seat; any
/// other value, 4 included, is a protocol error", in every message that
/// carries the seats.
#[test]
fn r19_3_a_seats_level_is_1_to_3_for_an_ai_and_0_for_any_other_seat() {
    let with_seat_1 = |kind: SeatKind, level: AiLevel| {
        let mut lobby = two_seat_lobby();
        lobby.seats[1] = Seat {
            slot: 1,
            kind,
            level,
            name: if kind == SeatKind::Empty { "" } else { "Anvil" }.to_string(),
            colour: if kind == SeatKind::Empty { 0 } else { 4 },
            ready: kind == SeatKind::Ai,
            shares: false,
        };
        lobby
    };
    let in_each = |lobby: LobbyState| {
        [
            lobby_message(lobby.clone()),
            Message::Welcome(Welcome {
                from: 0,
                your_slot: 1,
                lobby: lobby.clone(),
            }),
            Message::Start(Start {
                from: 0,
                match_id: MatchId([0; 16]),
                lobby,
            }),
        ]
    };
    for level in [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard] {
        for message in in_each(with_seat_1(SeatKind::Ai, level)) {
            assert_round_trips(&message);
        }
        for kind in [SeatKind::Person, SeatKind::Empty] {
            for message in in_each(with_seat_1(kind, level)) {
                assert_out_of_range(&message);
            }
        }
    }
    // The random builder is offered by no lobby.
    for message in in_each(with_seat_1(SeatKind::Ai, AiLevel::Random)) {
        assert_out_of_range(&message);
    }
    for kind in [SeatKind::Person, SeatKind::Empty] {
        for message in in_each(with_seat_1(kind, AiLevel::Random)) {
            assert_round_trips(&message);
        }
    }
}

#[test]
fn lobby_seat_colour_is_1_to_8_and_0_for_an_empty_seat() {
    let mut lobby = two_seat_lobby();
    lobby.seats[0].colour = 0;
    assert_out_of_range(&lobby_message(lobby));

    let mut lobby = two_seat_lobby();
    lobby.seats[0].colour = 9;
    assert_out_of_range(&lobby_message(lobby));

    let mut lobby = two_seat_lobby();
    lobby.seats[1].colour = 2;
    assert_out_of_range(&lobby_message(lobby));

    let mut lobby = two_seat_lobby();
    lobby.seats[1].kind = SeatKind::Ai;
    lobby.seats[1].level = AiLevel::Medium;
    lobby.seats[1].name = "AI".to_string();
    lobby.seats[1].colour = 8;
    let message = lobby_message(lobby);
    assert_eq!(decode_message(&encode_message(&message)), Ok(message));
}

#[test]
fn lobby_empty_seat_has_an_empty_name() {
    let mut lobby = two_seat_lobby();
    lobby.seats[1].name = "NAME".to_string();
    assert_out_of_range(&lobby_message(lobby));
}

#[test]
fn lobby_seats_are_in_slot_order_one_per_slot() {
    let mut lobby = two_seat_lobby();
    lobby.seats[1].slot = 0;
    assert_out_of_range(&lobby_message(lobby));

    let mut lobby = two_seat_lobby();
    lobby.seats.swap(0, 1);
    assert_out_of_range(&lobby_message(lobby));

    let mut lobby = two_seat_lobby();
    lobby.seats[1].slot = 2;
    assert_out_of_range(&lobby_message(lobby));

    // Nine seats cannot all have a slot 0 to 7.
    let mut lobby = two_seat_lobby();
    lobby.seats = (0..9)
        .map(|slot| Seat {
            slot,
            kind: SeatKind::Empty,
            level: AiLevel::Random,
            name: String::new(),
            colour: 0,
            ready: false,
            shares: false,
        })
        .collect();
    assert_out_of_range(&lobby_message(lobby.clone()));
    lobby.seats.truncate(8);
    let message = lobby_message(lobby);
    assert_eq!(decode_message(&encode_message(&message)), Ok(message));
}

#[test]
fn the_lobby_checks_hold_in_welcome_and_start_too() {
    let mut lobby = two_seat_lobby();
    lobby.seats[0].colour = 9;
    assert_out_of_range(&Message::Welcome(Welcome {
        from: 0,
        your_slot: 1,
        lobby: lobby.clone(),
    }));
    assert_out_of_range(&Message::Start(Start {
        from: 0,
        match_id: MatchId([0; 16]),
        lobby,
    }));
}

#[test]
fn section_7_2_versions_are_ascii_and_at_most_32_bytes() {
    let longest = "v".repeat(MAX_VERSION_BYTES);
    let hello = Message::Hello(Hello {
        from: 255,
        game_version: longest.clone(),
        name: "NAME".to_string(),
        shares: false,
    });
    assert_eq!(decode_message(&encode_message(&hello)), Ok(hello));
    let refuse = Message::Refuse(Refuse {
        from: 0,
        reason: RefuseReason::VersionDiffers,
        host_version: longest,
    });
    assert_eq!(decode_message(&encode_message(&refuse)), Ok(refuse));

    let too_long = "v".repeat(MAX_VERSION_BYTES + 1);
    assert_out_of_range(&Message::Hello(Hello {
        from: 255,
        game_version: too_long.clone(),
        name: "NAME".to_string(),
        shares: false,
    }));
    assert_out_of_range(&Message::Refuse(Refuse {
        from: 0,
        reason: RefuseReason::VersionDiffers,
        host_version: too_long,
    }));
    assert_out_of_range(&Message::Hello(Hello {
        from: 255,
        game_version: "0.2.0-é".to_string(),
        name: "NAME".to_string(),
        shares: false,
    }));
}

fn hello_named(name: String) -> Message {
    Message::Hello(Hello {
        from: 255,
        game_version: "0.2.0".to_string(),
        name,
        shares: false,
    })
}

fn assert_round_trips(message: &Message) {
    assert_eq!(
        decode_message(&encode_message(message)).as_ref(),
        Ok(message),
        "{message:?}"
    );
}

/// R7.3 (Q74): a `name` of more than 24 characters is a value outside its
/// field's range. Characters are Unicode scalar values, not bytes; nothing
/// is cut.
#[test]
fn r7_3_a_name_over_24_characters_is_refused() {
    // Exactly 24 characters, whatever their size in bytes, is in range and
    // arrives whole.
    let exactly: String = "ab✓".repeat(8);
    assert_eq!(exactly.chars().count(), 24);
    assert_eq!(exactly.len(), 40);
    assert_round_trips(&hello_named(exactly));
    assert_round_trips(&hello_named("é".repeat(24)));
    assert_round_trips(&hello_named("🙂".repeat(24)));
    assert_round_trips(&hello_named("a".repeat(24)));
    assert_round_trips(&hello_named(String::new()));

    // One more is refused, in one-byte and in multi-byte characters alike.
    assert_out_of_range(&hello_named("a".repeat(25)));
    assert_out_of_range(&hello_named("é".repeat(25)));
    assert_out_of_range(&hello_named(format!("{}✓", "a".repeat(24))));
    assert_out_of_range(&hello_named("é".repeat(30)));
}

/// Section 7.2 (R22.12, A274): `SetShare` travels as `from`, then yes or no.
#[test]
fn section_7_2_set_share_carries_yes_or_no() {
    let said = |shares: bool| Message::SetShare(SetShare { from: 2, shares });
    assert_eq!(encode_message(&said(true)), raw_message(22, &[2, 1]));
    assert_eq!(encode_message(&said(false)), raw_message(22, &[2, 0]));
    assert_round_trips(&said(true));
    assert_round_trips(&said(false));
    assert_out_of_range(&Message::SetShare(SetShare {
        from: 8,
        shares: true,
    }));
    // Yes and no are the only values.
    assert!(decode_message(&raw_message(22, &[2, 2])).is_err());
}

/// R22.12: a person's seat says whether its player shares; an AI's seat and
/// an empty one never do.
#[test]
fn r22_12_only_a_persons_seat_shares() {
    let mut lobby = two_seat_lobby();
    assert!(lobby.seats[0].shares);
    assert_round_trips(&lobby_message(lobby.clone()));
    lobby.seats[0].shares = false;
    assert_round_trips(&lobby_message(lobby.clone()));

    let mut empty = lobby.clone();
    empty.seats[1].shares = true;
    assert_out_of_range(&lobby_message(empty));

    let mut ai = lobby;
    ai.seats[1] = Seat {
        slot: 1,
        kind: SeatKind::Ai,
        level: AiLevel::Medium,
        name: "Ada".to_string(),
        colour: 2,
        ready: true,
        shares: false,
    };
    assert_round_trips(&lobby_message(ai.clone()));
    ai.seats[1].shares = true;
    assert_out_of_range(&lobby_message(ai));
}

/// Section 7.2 (A190): `SetName` carries a name under the same limit, and
/// travels as `from`, then the text.
#[test]
fn section_7_2_set_name_carries_a_name_of_at_most_24_characters() {
    let named = |name: String| Message::SetName(SetName { from: 1, name });
    assert_eq!(
        encode_message(&named("Wren".to_string()))[12..],
        [1, 4, b'W', b'r', b'e', b'n']
    );
    assert_round_trips(&named(String::new()));
    assert_round_trips(&named("é".repeat(24)));
    assert_out_of_range(&named("a".repeat(25)));
    assert_out_of_range(&Message::SetName(SetName {
        from: 8,
        name: "Wren".to_string(),
    }));
}

/// The seats of `Lobby`, `Welcome` and `Start` carry names under the same
/// limit.
#[test]
fn r7_3_seat_names_over_24_characters_are_refused() {
    let lobby_with = |name: String| {
        let mut lobby = two_seat_lobby();
        lobby.seats[0].name = name;
        lobby
    };
    let in_each = |lobby: LobbyState| {
        [
            lobby_message(lobby.clone()),
            Message::Welcome(Welcome {
                from: 0,
                your_slot: 1,
                lobby: lobby.clone(),
            }),
            Message::Start(Start {
                from: 0,
                match_id: MatchId([0; 16]),
                lobby,
            }),
        ]
    };
    for name in ["x".repeat(24), "✓".repeat(24)] {
        for message in in_each(lobby_with(name.clone())) {
            assert_round_trips(&message);
        }
    }
    for name in ["x".repeat(25), "✓".repeat(25), "x".repeat(40)] {
        for message in in_each(lobby_with(name.clone())) {
            assert_out_of_range(&message);
        }
    }

    // Every seat is checked, not only the first.
    let mut lobby = two_seat_lobby();
    lobby.seats[1] = Seat {
        slot: 1,
        kind: SeatKind::Ai,
        level: AiLevel::Medium,
        name: "y".repeat(25),
        colour: 4,
        ready: true,
        shares: false,
    };
    for message in in_each(lobby) {
        assert_out_of_range(&message);
    }
}

/// R7.3 and R7.15 (Q74): a `Chat` text of more than 200 characters is a
/// value outside its field's range; nothing is cut.
#[test]
fn r7_3_chat_over_200_characters_is_refused() {
    let chat = |text: String| Message::Chat(Chat { from: 1, text });
    let exactly = "✓".repeat(200);
    assert_eq!(exactly.len(), 600);
    assert_round_trips(&chat(exactly));
    assert_round_trips(&chat("a".repeat(200)));
    assert_round_trips(&chat(String::new()));

    assert_out_of_range(&chat("a".repeat(201)));
    assert_out_of_range(&chat("✓".repeat(201)));
    assert_out_of_range(&chat(format!("{}é", "a".repeat(200))));
    assert_out_of_range(&chat("✓".repeat(250)));
}

// ---------------------------------------------------------------------------
// Section 7.3: a Refuse of another protocol version

fn foreign_refuse_bytes(version: u16, reason: u8, host_version: &str) -> Vec<u8> {
    let mut payload = vec![0, reason, u8::try_from(host_version.len()).unwrap()];
    payload.extend_from_slice(host_version.as_bytes());
    let mut bytes = header_bytes(version, 3, payload.len());
    bytes.extend_from_slice(&payload);
    bytes
}

#[test]
fn section_7_3_refuse_of_another_version_is_read() {
    // Section 16.5: a host of version 1, the first milestone's.
    assert_eq!(
        decode_foreign_refuse(&foreign_refuse_bytes(1, 1, "0.2.0")),
        Some(ForeignRefuse {
            protocol_version: 1,
            reason: 1,
            host_version: "0.2.0".to_string(),
        })
    );
    // A reason this version does not know stays a number.
    assert_eq!(
        decode_foreign_refuse(&foreign_refuse_bytes(9, 9, "1.0.0")),
        Some(ForeignRefuse {
            protocol_version: 9,
            reason: 9,
            host_version: "1.0.0".to_string(),
        })
    );
}

#[test]
fn section_7_3_the_same_message_is_a_version_error_to_decode_message() {
    assert_eq!(
        decode_message(&foreign_refuse_bytes(1, 1, "0.2.0")),
        Err(DecodeError::Version { found: 1 })
    );
}

#[test]
fn section_7_3_foreign_refuse_is_none_for_anything_else() {
    // This client's own version.
    assert_eq!(
        decode_foreign_refuse(&foreign_refuse_bytes(8, 1, "0.3.0")),
        None
    );
    // Another type.
    let mut ping = header_bytes(1, 18, 2);
    ping.extend_from_slice(&[0, 0]);
    assert_eq!(decode_foreign_refuse(&ping), None);
    // Broken bytes.
    let mut bad_magic = foreign_refuse_bytes(1, 1, "0.2.0");
    bad_magic[1] = 0;
    assert_eq!(decode_foreign_refuse(&bad_magic), None);
    let whole = foreign_refuse_bytes(1, 1, "0.2.0");
    for len in 0..whole.len() {
        assert_eq!(decode_foreign_refuse(&whole[..len]), None, "{len}");
    }
    let mut longer = whole.clone();
    longer.push(0);
    assert_eq!(decode_foreign_refuse(&longer), None);
    // A host_version over 32 bytes.
    assert_eq!(
        decode_foreign_refuse(&foreign_refuse_bytes(1, 1, &"9".repeat(33))),
        None
    );
}

// ---------------------------------------------------------------------------
// Random bytes (R7.3, CQ9)

fn any_payload_message() -> impl Strategy<Value = Vec<u8>> {
    (
        prop_oneof![1_u8..=20, Just(0_u8), Just(100_u8), any::<u8>()],
        proptest::collection::vec(any::<u8>(), 0..300),
    )
        .prop_map(|(message_type, payload)| raw_message(message_type, &payload))
}

proptest! {
    #[test]
    fn random_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..600)) {
        let _ = decode_message(&bytes);
        let _ = decode_foreign_refuse(&bytes);
    }

    /// Random payloads behind a valid header reach every payload decoder.
    #[test]
    fn random_payloads_never_panic(bytes in any_payload_message()) {
        if let Ok(message) = decode_message(&bytes) {
            // Whatever decodes encodes again to a message that decodes to
            // the same value.
            prop_assert_eq!(decode_message(&encode_message(&message)), Ok(message));
        }
    }

    #[test]
    fn random_foreign_payloads_never_panic(
        version in prop_oneof![1_u16..4, 5_u16..],
        payload in proptest::collection::vec(any::<u8>(), 0..80),
    ) {
        let mut bytes = header_bytes(version, 3, payload.len());
        bytes.extend_from_slice(&payload);
        let _ = decode_foreign_refuse(&bytes);
    }

    #[test]
    fn ping_round_trips(from in 0_u8..8, n: u32) {
        let message = Message::Ping(Ping { from, n });
        prop_assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }

    #[test]
    fn digest_round_trips(
        from in 0_u8..8,
        round: u32,
        attempt: u8,
        board in 0_u8..=4,
        tick: u32,
        last: bool,
        digest: [u8; 16],
    ) {
        let message = Message::Digest(Digest {
            from, round, attempt, board, tick, last, digest: StateDigest(digest),
        });
        prop_assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }

    #[test]
    fn reveal_round_trips(
        from in 0_u8..8,
        round: u32,
        nonce: [u8; 32],
        plan in proptest::collection::vec(any::<u8>(), 0..2_000),
    ) {
        let message = Message::Reveal(Reveal {
            from, round, attempt: 0, phase: PhaseKind::Build, nonce: Nonce(nonce), plan,
        });
        prop_assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }

    #[test]
    fn chat_round_trips(from in 0_u8..8, text in "\\PC{0,200}") {
        let message = Message::Chat(Chat { from, text });
        prop_assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }

    /// R7.3 (Q74): a chat text decodes exactly when it has at most 200
    /// characters, and then arrives whole.
    #[test]
    fn chat_decodes_exactly_when_at_most_200_characters(
        from in 0_u8..8,
        text in "\\PC{0,260}",
    ) {
        let in_range = text.chars().count() <= 200;
        let message = Message::Chat(Chat { from, text });
        let decoded = decode_message(&encode_message(&message));
        if in_range {
            prop_assert_eq!(decoded, Ok(message));
        } else {
            prop_assert_eq!(decoded, Err(DecodeError::OutOfRange));
        }
    }

    /// R7.3 (Q74): a `Hello` decodes exactly when its name has at most 24
    /// characters, and then the name arrives whole.
    #[test]
    fn hello_decodes_exactly_when_the_name_has_at_most_24_characters(name in "\\PC{0,40}") {
        let in_range = name.chars().count() <= 24;
        let message = hello_named(name);
        let decoded = decode_message(&encode_message(&message));
        if in_range {
            prop_assert_eq!(decoded, Ok(message));
        } else {
            prop_assert_eq!(decoded, Err(DecodeError::OutOfRange));
        }
    }

    /// The same for a seat's name in `Lobby`.
    #[test]
    fn lobby_decodes_exactly_when_seat_names_have_at_most_24_characters(name in "\\PC{0,40}") {
        let in_range = name.chars().count() <= 24;
        let mut lobby = two_seat_lobby();
        lobby.seats[0].name = name;
        let message = lobby_message(lobby);
        let decoded = decode_message(&encode_message(&message));
        if in_range {
            prop_assert_eq!(decoded, Ok(message));
        } else {
            prop_assert_eq!(decoded, Err(DecodeError::OutOfRange));
        }
    }
}

/// Section 4.4 (A142): a `Lobby` whose settings of section 4.4 hold a value
/// outside their lists is a protocol error; every value of the lists is
/// read.
#[test]
fn section_4_4_settings_outside_their_lists_are_out_of_range() {
    let with = |change: &dyn Fn(&mut MatchSettings)| {
        let mut lobby = two_seat_lobby();
        change(&mut lobby.settings);
        lobby_message(lobby)
    };
    let outside: [&dyn Fn(&mut MatchSettings); 16] = [
        &|s| s.starting_gold = 50,
        &|s| s.starting_gold = 150,
        &|s| s.starting_gold = 300,
        &|s| s.build_timer_s = 45,
        &|s| s.build_timer_s = 300,
        &|s| s.starting_lp = 0,
        &|s| s.starting_lp = 10_001,
        &|s| s.points_to_win = 4_000,
        &|s| s.bans_per_player = 0,
        &|s| s.bans_per_player = 4,
        &|s| s.gold_per_round = 250,
        &|s| s.packs_per_round = 1,
        &|s| s.packs_per_round = 6,
        &|s| s.longest_battle_s = 120,
        &|s| s.longest_battle_s = 480,
        &|s| s.gold_per_round = 0,
    ];
    for change in outside {
        assert_out_of_range(&with(change));
    }
    let inside: [&dyn Fn(&mut MatchSettings); 12] = [
        &|s| s.starting_gold = 0,
        &|s| s.starting_gold = 100,
        &|s| s.starting_gold = 200,
        &|s| s.build_timer_s = 0,
        &|s| s.build_timer_s = 180,
        &|s| s.last_player_timer = true,
        &|s| s.starting_lp = 1,
        &|s| s.starting_lp = 7_777,
        &|s| s.starting_lp = 10_000,
        &|s| s.points_to_win = 5_000,
        &|s| {
            *s = MatchSettings {
                bans_per_player: 3,
                gold_per_round: 300,
                packs_per_round: 5,
                longest_battle_s: 360,
                ..*s
            }
        },
        &|s| *s = MatchSettings::against_ai_start(),
    ];
    for change in inside {
        let message = with(change);
        assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    }
}

/// R20.1: the cards are on where a lobby starts, the match reads the
/// host's choice, and "`card_ruleset` ... is 0 in this milestone ... any
/// other value is a protocol error" in every message that carries the
/// settings.
#[test]
fn r20_1_the_cards_setting_travels_and_a_card_ruleset_other_than_0_is_refused() {
    let start = MatchSettings::online_start();
    assert!(start.cards);
    assert!(MatchSettings::against_ai_start().cards);
    assert_eq!(start.card_ruleset, 0);
    assert!(start.rules().cards);
    let off = MatchSettings {
        cards: false,
        ..start
    };
    assert!(!off.rules().cards);
    assert!(off.is_valid());

    let lobby_with = |settings: MatchSettings| LobbyState {
        settings,
        ..two_seat_lobby()
    };
    let message = Message::Lobby(Lobby {
        from: 0,
        lobby: lobby_with(off),
    });
    assert_eq!(decode_message(&encode_message(&message)), Ok(message));
    for card_ruleset in [1, 2, 255] {
        let settings = MatchSettings {
            card_ruleset,
            ..start
        };
        assert!(!settings.is_valid());
        assert_out_of_range(&Message::Lobby(Lobby {
            from: 0,
            lobby: lobby_with(settings),
        }));
        assert_out_of_range(&Message::Start(Start {
            from: 0,
            match_id: MatchId([1; 16]),
            lobby: lobby_with(settings),
        }));
    }
}

/// Section 4.4: the numbers a lobby starts at are those of section 12.4,
/// as `sim` holds them (R4.3).
#[test]
fn section_4_4_the_starting_settings_are_section_12_4s_numbers() {
    let start = MatchSettings::online_start();
    assert_eq!(start.rules(), sim::MatchRules::standard());
    assert_eq!(start.build_timer_ms(), Some(60_000));
    assert_eq!(MatchSettings::against_ai_start().build_timer_ms(), None);
    assert_eq!(
        MatchSettings {
            longest_battle_s: 360,
            ..start
        }
        .rules()
        .longest_battle_ticks,
        10_800
    );
    // R17.13: Starting gold starts at 100 online and against the AI, and
    // the match reads the host's value.
    assert_eq!(start.starting_gold, 100);
    assert_eq!(MatchSettings::against_ai_start().starting_gold, 100);
    for starting_gold in [0_u16, 100, 200] {
        let rules = MatchSettings {
            starting_gold,
            ..start
        }
        .rules();
        assert_eq!(rules.starting_gold, u32::from(starting_gold));
    }
}
