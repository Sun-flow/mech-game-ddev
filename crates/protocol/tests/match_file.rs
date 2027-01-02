//! The match file (section 13.3): its bytes, its round trip, its limits and
//! the rules its field 9 states. Expected bytes are written out by hand.

mod common;

use common::{STARTING_SETTINGS_BYTES, header_bytes};
use proptest::prelude::*;
use protocol::envelope::DecodeError;
use protocol::hash::{MatchId, Nonce, StateDigest};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePair, FilePlacing, FilePlan, FileRound,
    FileSeat, MAX_MATCH_FILE_PAYLOAD_LEN, MatchFile, MatchOutcome, NOBODY, OutReason,
    decode_match_file, encode_match_file, read_game_version,
};
use protocol::message::{AiLevel, MatchSettings, SeatKind};
use protocol::situation::FileSituation;
use sim::rules::situation::{Situation, StartingOffer};
use sim::{Card, Fx, GoldSpent, Offer, OfferedCard, Slot, Tech, UnitKind, Vec2};

fn sample_file() -> MatchFile {
    MatchFile {
        game_version: "0.2.0".to_string(),
        match_id: MatchId([0x42; 16]),
        layout: 0,
        settings: MatchSettings {
            walls: 6,
            draft_ban: true,
            ..MatchSettings::online_start()
        },
        walls_in_use: 3,
        seats: vec![
            FileSeat {
                slot: 0,
                team: 0,
                kind: SeatKind::Person,
                colour: 1,
                builder: AiLevel::Random,
                name: "Kestrel".to_string(),
            },
            FileSeat {
                slot: 1,
                team: 1,
                kind: SeatKind::Ai,
                colour: 2,
                builder: AiLevel::Hard,
                name: "Bastion".to_string(),
            },
        ],
        bans: vec![
            FilePlan {
                slot: 0,
                nonce: Nonce([1; 32]),
                plan: vec![1, 5],
            },
            FilePlan {
                slot: 1,
                nonce: Nonce([2; 32]),
                plan: vec![0],
            },
        ],
        rounds: vec![
            FileRound {
                round: 1,
                plans: vec![
                    FilePlan {
                        slot: 0,
                        nonce: Nonce([3; 32]),
                        plan: vec![0, 0],
                    },
                    FilePlan {
                        slot: 1,
                        nonce: Nonce([4; 32]),
                        plan: vec![0, 0],
                    },
                ],
                pairs: Vec::new(),
                attempts: vec![
                    FileAttempt {
                        attempt: 0,
                        final_tick: 1_234,
                        digest: StateDigest([5; 16]),
                        status: AttemptStatus::NotVerified,
                        out: Vec::new(),
                    },
                    FileAttempt {
                        attempt: 1,
                        final_tick: 1_234,
                        digest: StateDigest([6; 16]),
                        status: AttemptStatus::Verified,
                        out: Vec::new(),
                    },
                ],
                out_at_build: Vec::new(),
            },
            FileRound {
                round: 2,
                plans: vec![FilePlan {
                    slot: 1,
                    nonce: Nonce([7; 32]),
                    plan: vec![9, 9, 9],
                }],
                pairs: Vec::new(),
                attempts: vec![],
                out_at_build: Vec::new(),
            },
        ],
        placings: Vec::new(),
        outcome: MatchOutcome::Won,
        winner_team: 1,
        reason: FileEndReason::Forfeit,
        out_slot: 0,
        out_reason: OutReason::InvalidPlan,
        out_at_end: Vec::new(),
        started: 0,
        situation: None,
    }
}

fn minimal_file() -> MatchFile {
    MatchFile {
        game_version: "v".to_string(),
        match_id: MatchId([0xEE; 16]),
        layout: 1,
        settings: MatchSettings {
            walls: 0,
            draft_ban: false,
            ..MatchSettings::online_start()
        },
        walls_in_use: 0,
        seats: vec![],
        bans: vec![],
        rounds: vec![],
        placings: Vec::new(),
        outcome: MatchOutcome::NotFinished,
        winner_team: NOBODY,
        reason: FileEndReason::None,
        out_slot: NOBODY,
        out_reason: OutReason::None,
        out_at_end: Vec::new(),
        started: 0,
        situation: None,
    }
}

fn assert_out_of_range(file: &MatchFile) {
    assert_eq!(
        decode_match_file(&encode_match_file(file)),
        Err(DecodeError::OutOfRange),
        "{file:?}"
    );
}

fn assert_round_trips(file: &MatchFile) {
    assert_eq!(
        decode_match_file(&encode_match_file(file)),
        Ok(file.clone()),
        "{file:?}"
    );
}

#[test]
fn section_13_3_match_file_round_trips() {
    assert_round_trips(&sample_file());
    assert_round_trips(&minimal_file());
}

/// R22.8: the start of every match file, which the upload service reads
/// and nothing else does by position: the 12 header bytes (the four fixed
/// bytes, the protocol version, type 100, a zero byte, the payload's
/// length), then the game version as a length byte and its characters, the
/// 16 bytes of the match ID and the layout's byte. A change here needs the
/// same change in `server/src/worker.js`.
#[test]
fn r22_8_the_start_the_upload_service_reads() {
    for file in [sample_file(), minimal_file()] {
        let bytes = encode_match_file(&file);
        assert_eq!(&bytes[0..4], &[0x4D, 0x47, 0x44, 0x31]);
        assert_eq!(
            u16::from_le_bytes([bytes[4], bytes[5]]),
            protocol::envelope::PROTOCOL_VERSION
        );
        assert_eq!(bytes[6], 100);
        assert_eq!(bytes[7], 0);
        let length = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        assert_eq!(length as usize, bytes.len() - 12);
        let version = file.game_version.as_bytes();
        assert!(version.len() <= 32, "one length byte");
        assert_eq!(usize::from(bytes[12]), version.len());
        let id_at = 13 + version.len();
        assert_eq!(&bytes[13..id_at], version);
        assert_eq!(&bytes[id_at..id_at + 16], &file.match_id.0);
        assert_eq!(bytes[id_at + 16], file.layout);
        // The copy a player shares (R22.4) starts the same way, but for
        // its length, which the clock time and the names no longer add
        // to.
        let copy = encode_match_file(&file.shared_copy(&[]));
        assert_eq!(&copy[..8], &bytes[..8]);
        assert_eq!(&copy[12..id_at + 17], &bytes[12..id_at + 17]);
    }
}

#[test]
fn section_13_3_minimal_file_bytes() {
    let mut payload = vec![1, b'v'];
    payload.extend_from_slice(&[0xEE; 16]);
    payload.extend_from_slice(&[
        1, // layout
        0, // walls
        0, // draft_ban
        60, 0, 0xB8, 0x17, 0xB8, 0x17, 2, 0xC8, 0x01, 3, 0xB4,
        0x01, // the settings of section 4.4
        100,  // starting_gold (R17.13)
        1,    // cards (R20.1)
        0,    // card_ruleset, the last of them
        0,    // walls_in_use
        0,    // seats
        0,    // bans
        0,    // rounds
        0,    // outcome
        0,    // placings
        255,  // winner_team
        0,    // reason
        255,  // out_slot
        0,    // out_reason
        0,    // out_at_end
        0,    // started
        0,    // situation: none (A266)
    ]);
    let mut expected = header_bytes(8, 100, payload.len());
    expected.extend_from_slice(&payload);
    assert_eq!(
        &expected[0..12],
        &[
            0x4D, 0x47, 0x44, 0x31, 0x08, 0x00, 100, 0x00, 49, 0x00, 0x00, 0x00
        ]
    );
    assert_eq!(encode_match_file(&minimal_file()), expected);
    assert_eq!(decode_match_file(&expected), Ok(minimal_file()));
}

#[test]
fn section_13_3_seat_plan_round_and_attempt_bytes() {
    let mut file = minimal_file();
    file.seats = vec![FileSeat {
        slot: 1,
        team: 1,
        kind: SeatKind::Ai,
        colour: 4,
        builder: AiLevel::Easy,
        name: "Ké".to_string(),
    }];
    file.rounds = vec![FileRound {
        round: 130,
        plans: vec![FilePlan {
            slot: 1,
            nonce: Nonce([0xAA; 32]),
            plan: vec![0, 0],
        }],
        pairs: Vec::new(),
        attempts: vec![FileAttempt {
            attempt: 0,
            final_tick: 5_400,
            digest: StateDigest([0xBB; 16]),
            status: AttemptStatus::NotConfirmed,
            out: vec![1],
        }],
        out_at_build: Vec::new(),
    }];
    file.started = 1_766_293_200_000;
    let mut payload = vec![1, b'v'];
    payload.extend_from_slice(&[0xEE; 16]);
    payload.extend_from_slice(&[1, 0, 0]);
    payload.extend_from_slice(&STARTING_SETTINGS_BYTES);
    payload.push(0);
    // seats: one seat of slot, team, kind, colour, builder, name ("Ké" is
    // three bytes of UTF-8).
    payload.extend_from_slice(&[1, 1, 1, 1, 4, 1, 3, b'K', 0xC3, 0xA9]);
    // bans: none.
    payload.push(0);
    // rounds: one; round 130 = 82 01; one plan.
    payload.extend_from_slice(&[1, 0x82, 0x01, 1, 1]);
    payload.extend_from_slice(&[0xAA; 32]);
    payload.extend_from_slice(&[2, 0, 0]);
    // pairs: none (section 16.9).
    payload.push(0);
    // one attempt: attempt 0, final_tick 5,400 = 98 2A, digest, status 3,
    // and its `out`: one slot, 1.
    payload.extend_from_slice(&[1, 0, 0x98, 0x2A]);
    payload.extend_from_slice(&[0xBB; 16]);
    payload.extend_from_slice(&[3, 1, 1]);
    // out_at_build: none (R20.4).
    payload.push(0);
    // outcome, placings (none), winner_team, reason, out_slot, out_reason,
    // out_at_end (none), started 1,766,293,200,000 ms (A236).
    payload.extend_from_slice(&[0, 0, 255, 0, 255, 0, 0]);
    payload.extend_from_slice(&[0x80, 0xB9, 0x9D, 0xFA, 0xB3, 0x33]);
    // situation: none (A266).
    payload.push(0);
    let mut expected = header_bytes(8, 100, payload.len());
    expected.extend_from_slice(&payload);
    assert_eq!(encode_match_file(&file), expected);
    assert_eq!(decode_match_file(&expected), Ok(file));
}

#[test]
fn section_13_3_wrong_type_or_version_or_header() {
    let bytes = encode_match_file(&minimal_file());

    let mut as_message = bytes.clone();
    as_message[6] = 3;
    assert_eq!(
        decode_match_file(&as_message),
        Err(DecodeError::UnknownType { found: 3 })
    );

    let mut other_version = bytes.clone();
    other_version[4] = 2;
    assert_eq!(
        decode_match_file(&other_version),
        Err(DecodeError::Version { found: 2 })
    );

    let mut bad_magic = bytes.clone();
    bad_magic[3] = 0x32;
    assert_eq!(decode_match_file(&bad_magic), Err(DecodeError::Magic));

    let mut reserved = bytes;
    reserved[7] = 1;
    assert_eq!(decode_match_file(&reserved), Err(DecodeError::Reserved));
}

#[test]
fn section_13_3_payload_up_to_16_mib() {
    let mut over = header_bytes(8, 100, MAX_MATCH_FILE_PAYLOAD_LEN + 1);
    over.push(0);
    assert_eq!(decode_match_file(&over), Err(DecodeError::TooLong));

    // A file with a payload of exactly 16 MiB is read: one round with one
    // plan whose bytes fill the rest.
    let mut file = minimal_file();
    file.rounds = vec![FileRound {
        round: 1,
        plans: vec![FilePlan {
            slot: 0,
            nonce: Nonce([0; 32]),
            plan: vec![],
        }],
        pairs: Vec::new(),
        attempts: vec![],
        out_at_build: Vec::new(),
    }];
    let base = encode_match_file(&file).len() - 12;
    // The plan's length grows from one byte (0) to four bytes for a length
    // of 2^21 or more.
    let plan_len = MAX_MATCH_FILE_PAYLOAD_LEN - (base - 1) - 4;
    file.rounds[0].plans[0].plan = vec![7; plan_len];
    let bytes = encode_match_file(&file);
    assert_eq!(bytes.len() - 12, MAX_MATCH_FILE_PAYLOAD_LEN);
    assert_eq!(decode_match_file(&bytes), Ok(file));
}

#[test]
fn section_13_3_truncated_and_left_over() {
    let bytes = encode_match_file(&sample_file());
    for len in 0..bytes.len() {
        assert!(decode_match_file(&bytes[..len]).is_err(), "{len}");
    }
    assert_eq!(
        decode_match_file(&bytes[..bytes.len() - 1]),
        Err(DecodeError::Truncated)
    );
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!(decode_match_file(&longer), Err(DecodeError::Leftover));

    // A payload with a byte past its last field, and a header that counts it.
    let mut payload = bytes[12..].to_vec();
    payload.push(0);
    let mut padded = header_bytes(8, 100, payload.len());
    padded.extend_from_slice(&payload);
    assert_eq!(decode_match_file(&padded), Err(DecodeError::Leftover));
}

#[test]
fn section_13_3_payload_that_does_not_decode() {
    // game_version that is not UTF-8.
    let payload = [2, 0xC3, 0x28];
    let mut bytes = header_bytes(8, 100, payload.len());
    bytes.extend_from_slice(&payload);
    assert_eq!(decode_match_file(&bytes), Err(DecodeError::Payload));
}

#[test]
fn section_13_3_choice_numbers_out_of_range() {
    let good = encode_match_file(&minimal_file());
    // The file's last byte is `situation` no (A266), the ones before it
    // `started` 0 (A236) and the length of `out_at_end` (section 16.9);
    // `out_reason` comes before them.
    let last = good.len() - 4;
    // out_reason 6.
    let mut bad = good.clone();
    bad[last] = 6;
    assert_eq!(decode_match_file(&bad), Err(DecodeError::OutOfRange));
    // reason 6.
    let mut bad = good.clone();
    bad[last - 2] = 6;
    assert_eq!(decode_match_file(&bad), Err(DecodeError::OutOfRange));
    // outcome 4 (the placings list lies between it and winner_team).
    let mut bad = good;
    bad[last - 5] = 4;
    assert_eq!(decode_match_file(&bad), Err(DecodeError::OutOfRange));
}

/// Sections 13.3, 16.5 and 16.7: the `walls` setting and `walls_in_use`
/// take 0 to 8; the layout is 0 to 3.
#[test]
fn section_13_3_settings_and_walls_ranges() {
    for walls in 0..=8 {
        let mut file = minimal_file();
        file.settings.walls = walls;
        // 6, the setting "random", is never a layout in use (R16.1).
        file.walls_in_use = if walls == 6 { 0 } else { walls };
        assert_round_trips(&file);
    }

    let mut file = minimal_file();
    file.walls_in_use = 6;
    assert_out_of_range(&file);

    let mut file = minimal_file();
    file.settings.walls = 9;
    assert_out_of_range(&file);

    let mut file = minimal_file();
    file.walls_in_use = 9;
    assert_out_of_range(&file);

    for layout in 0..=3 {
        let mut file = minimal_file();
        file.layout = layout;
        assert_round_trips(&file);
    }
    let mut file = minimal_file();
    file.layout = 4;
    assert_out_of_range(&file);
}

/// Section 16.5: a match file of protocol version 1, from the first
/// milestone, is refused as another version.
#[test]
fn section_16_5_a_version_1_match_file_is_another_version() {
    let mut bytes = encode_match_file(&minimal_file());
    assert_eq!(&bytes[4..6], &[0x08, 0x00]);
    bytes[4] = 1;
    assert_eq!(
        decode_match_file(&bytes),
        Err(DecodeError::Version { found: 1 })
    );
}

fn four_seats() -> Vec<FileSeat> {
    (0..4)
        .map(|slot| FileSeat {
            slot,
            team: slot,
            kind: SeatKind::Person,
            colour: slot + 1,
            builder: AiLevel::Random,
            name: String::new(),
        })
        .collect()
}

fn placings(pairs: &[(u8, u8)]) -> Vec<FilePlacing> {
    pairs
        .iter()
        .map(|&(player, place)| FilePlacing { player, place })
        .collect()
}

/// Section 16.7: the placings follow `outcome` as a list of `player` and
/// `place`, each one byte.
#[test]
fn section_16_7_placings_bytes_follow_the_outcome() {
    let mut file = minimal_file();
    file.layout = 2;
    file.seats = four_seats();
    file.outcome = MatchOutcome::Won;
    file.winner_team = 2;
    file.reason = FileEndReason::Forfeit;
    file.out_slot = 3;
    file.out_reason = OutReason::Left;
    file.placings = placings(&[(2, 1), (0, 2), (1, 2), (3, 4)]);
    file.out_at_end = vec![3];
    let mut payload = vec![1, b'v'];
    payload.extend_from_slice(&[0xEE; 16]);
    payload.extend_from_slice(&[2, 0, 0]);
    payload.extend_from_slice(&STARTING_SETTINGS_BYTES);
    payload.push(0);
    payload.push(4);
    for slot in 0..4 {
        // slot, team, kind, colour, builder, and an empty name.
        payload.extend_from_slice(&[slot, slot, 0, slot + 1, 0, 0]);
    }
    // bans and rounds: none.
    payload.extend_from_slice(&[0, 0]);
    // outcome 1; four placings; winner_team, reason, out_slot, out_reason.
    payload.extend_from_slice(&[1, 4, 2, 1, 0, 2, 1, 2, 3, 4]);
    payload.extend_from_slice(&[2, 3, 3, 1]);
    // out_at_end: one slot, 3 (section 16.9).
    payload.extend_from_slice(&[1, 3]);
    // started: not known (A236), and no situation (A266).
    payload.extend_from_slice(&[0, 0]);
    let mut expected = header_bytes(8, 100, payload.len());
    expected.extend_from_slice(&payload);
    assert_eq!(encode_match_file(&file), expected);
    assert_eq!(decode_match_file(&expected), Ok(file));
}

/// Section 16.7 and R16.11: a placing names a slot 0 to 7 and a place from 1
/// to the number of seats.
#[test]
fn section_16_7_placings_ranges() {
    let mut file = minimal_file();
    file.seats = four_seats();
    file.placings = placings(&[(0, 1), (1, 1), (2, 3), (3, 4)]);
    assert_round_trips(&file);

    for bad in [[(0, 0)], [(0, 5)], [(8, 1)], [(255, 2)]] {
        let mut file = minimal_file();
        file.seats = four_seats();
        file.placings = placings(&bad);
        assert_out_of_range(&file);
    }

    // With no seats there is no place to have.
    let mut file = minimal_file();
    file.placings = placings(&[(0, 1)]);
    assert_out_of_range(&file);
}

#[test]
fn section_13_3_seats() {
    // No empty seats in a match file.
    let mut file = sample_file();
    file.seats[1].kind = SeatKind::Empty;
    assert_out_of_range(&file);

    // Colour 1 to 8.
    let mut file = sample_file();
    file.seats[0].colour = 0;
    assert_out_of_range(&file);
    let mut file = sample_file();
    file.seats[0].colour = 9;
    assert_out_of_range(&file);

    // Slot and team 0 to 7.
    let mut file = sample_file();
    file.seats[1].slot = 8;
    assert_out_of_range(&file);
    let mut file = sample_file();
    file.seats[1].team = 8;
    assert_out_of_range(&file);

    // A person's builder is 0.
    for level in [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard] {
        let mut file = sample_file();
        file.seats[0].builder = level;
        assert_out_of_range(&file);
    }

    // R19.3: an AI seat's builder is 0 to 3, "0 written only by the
    // harness"; "reading refuses 4 and above".
    for level in [
        AiLevel::Random,
        AiLevel::Easy,
        AiLevel::Medium,
        AiLevel::Hard,
    ] {
        let mut file = sample_file();
        file.seats[1].builder = level;
        assert_round_trips(&file);
    }
    let good = encode_match_file(&sample_file());
    // The second seat's `builder` is the byte before its name's length, 7,
    // and "Bastion".
    let at = good
        .windows(8)
        .position(|window| window == b"\x07Bastion")
        .expect("the AI seat's name")
        - 1;
    assert_eq!(good[at], 3);
    for bad_level in [4, 5, 255] {
        let mut bad = good.clone();
        bad[at] = bad_level;
        assert!(decode_match_file(&bad).is_err(), "builder {bad_level}");
    }

    // A name of at most 24 characters (A133); empty is allowed.
    let mut file = sample_file();
    file.seats[0].name = "é".repeat(24);
    assert_round_trips(&file);
    file.seats[0].name = "é".repeat(25);
    assert_out_of_range(&file);
    let mut file = sample_file();
    file.seats[1].name = String::new();
    assert_round_trips(&file);
}

#[test]
fn a133_without_names_empties_every_seat_name_and_nothing_else() {
    let file = sample_file();
    let copy = file.clone().without_names();
    assert!(copy.seats.iter().all(|seat| seat.name.is_empty()));
    let mut expected = file;
    for seat in &mut expected.seats {
        seat.name = String::new();
    }
    assert_eq!(copy, expected);
}

/// R22.4 (A269, A273, A274): the copy a player shares keeps the names of
/// the seats it is given, the sender's own and those of the players who
/// agreed, and the AI seats' names, empties every other person's, and has
/// no clock time; it is the file otherwise.
#[test]
fn r22_4_the_shared_copy_keeps_the_names_of_the_named_seats_alone() {
    let mut file = sample_file();
    file.started = 1_798_797_000_000;
    let seat = |slot: u8, kind: SeatKind, name: &str| FileSeat {
        slot,
        team: slot,
        kind,
        colour: slot + 1,
        builder: AiLevel::Random,
        name: name.to_string(),
    };
    file.seats = vec![
        seat(0, SeatKind::Person, "Kestrel"),
        seat(1, SeatKind::Person, "Halcyon"),
        seat(2, SeatKind::Ai, "Vector"),
        seat(3, SeatKind::Person, "Marlow"),
    ];
    let names = |named: &[u8]| -> Vec<String> {
        let copy = file.shared_copy(named);
        assert_eq!(copy.started, 0);
        let mut expected = file.clone();
        expected.started = 0;
        for (seat, copied) in expected.seats.iter_mut().zip(&copy.seats) {
            seat.name.clone_from(&copied.name);
        }
        assert_eq!(copy, expected, "nothing else changes");
        copy.seats.into_iter().map(|seat| seat.name).collect()
    };
    assert_eq!(names(&[0]), ["Kestrel", "", "Vector", ""]);
    assert_eq!(names(&[1]), ["", "Halcyon", "Vector", ""]);
    // The sender and a player who agreed; in any order.
    assert_eq!(names(&[3, 0]), ["Kestrel", "", "Vector", "Marlow"]);
    assert_eq!(
        names(&[0, 1, 3]),
        ["Kestrel", "Halcyon", "Vector", "Marlow"]
    );
    // An AI seat's slot, a slot that is not there, and no seat known: no
    // person's name stays, and the AI's does.
    assert_eq!(names(&[2]), ["", "", "Vector", ""]);
    assert_eq!(names(&[7]), ["", "", "Vector", ""]);
    assert_eq!(names(&[]), ["", "", "Vector", ""]);
}

#[test]
fn section_10_16_read_game_version_reads_field_1_alone() {
    // A whole file of this protocol version.
    let bytes = encode_match_file(&sample_file());
    assert_eq!(read_game_version(&bytes), Some("0.2.0".to_string()));

    // A file of another protocol version, whose other fields do not decode.
    let mut payload = vec![5];
    payload.extend_from_slice(b"0.1.0");
    payload.extend_from_slice(&[0xFF; 7]);
    let mut bytes = header_bytes(1, 100, payload.len());
    bytes.extend_from_slice(&payload);
    assert_eq!(
        decode_match_file(&bytes),
        Err(DecodeError::Version { found: 1 })
    );
    assert_eq!(read_game_version(&bytes), Some("0.1.0".to_string()));

    // Not a match file, a short file, or a text that is not a game version.
    let mut bytes = header_bytes(8, 1, payload.len());
    bytes.extend_from_slice(&payload);
    assert_eq!(read_game_version(&bytes), None);
    assert_eq!(read_game_version(&[0x4D, 0x47]), None);
    let mut bytes = header_bytes(8, 100, 3);
    bytes.extend_from_slice(&[2, 0xC3, 0xA9]);
    assert_eq!(read_game_version(&bytes), None);
}

#[test]
fn section_13_3_bans_and_plans_are_in_slot_order() {
    let mut file = sample_file();
    file.bans.swap(0, 1);
    assert_out_of_range(&file);

    let mut file = sample_file();
    file.rounds[0].plans.swap(0, 1);
    assert_out_of_range(&file);

    let mut file = sample_file();
    file.rounds[0].plans[1].slot = 0;
    assert_out_of_range(&file);

    let mut file = sample_file();
    file.bans[1].slot = 8;
    assert_out_of_range(&file);
}

#[test]
fn section_13_3_attempts() {
    let mut file = sample_file();
    file.rounds[0].attempts[1].attempt = 2;
    assert_out_of_range(&file);

    // Status 4 has 16 zero bytes as its digest.
    let mut file = sample_file();
    file.rounds[0].attempts[1].status = AttemptStatus::NotFinished;
    assert_out_of_range(&file);
    file.rounds[0].attempts[1].digest = StateDigest([0; 16]);
    assert_round_trips(&file);
}

#[test]
fn section_13_3_outcome_rules() {
    // With outcome 0 or 3, winner_team is 255 and reason is 0.
    for outcome in [MatchOutcome::NotFinished, MatchOutcome::NotVerified] {
        let mut file = minimal_file();
        file.outcome = outcome;
        assert_round_trips(&file);

        let mut file = minimal_file();
        file.outcome = outcome;
        file.winner_team = 0;
        assert_out_of_range(&file);

        let mut file = minimal_file();
        file.outcome = outcome;
        file.reason = FileEndReason::LifePoints;
        assert_out_of_range(&file);
    }

    // With reason 5, out_slot is 255 and out_reason 0.
    let mut file = minimal_file();
    file.outcome = MatchOutcome::Draw;
    file.reason = FileEndReason::BothInvalid;
    assert_round_trips(&file);
    file.out_slot = 0;
    assert_out_of_range(&file);
    let mut file = minimal_file();
    file.outcome = MatchOutcome::Draw;
    file.reason = FileEndReason::BothInvalid;
    file.out_reason = OutReason::InvalidPlan;
    assert_out_of_range(&file);

    // winner_team and out_slot are a team or slot 0 to 7, or 255.
    let mut file = sample_file();
    file.winner_team = 8;
    assert_out_of_range(&file);
    let mut file = sample_file();
    file.out_slot = 8;
    assert_out_of_range(&file);
}

/// A file of a round robin (layout 3) with one round: two pairs, the second
/// against a copy, and one attempt with slots 2 and 5 out.
fn round_robin_file() -> MatchFile {
    let mut file = minimal_file();
    file.layout = 3;
    file.rounds = vec![FileRound {
        round: 4,
        plans: Vec::new(),
        pairs: vec![
            FilePair {
                board: 1,
                seat0: 0,
                seat1: 7,
                copy: false,
            },
            FilePair {
                board: 2,
                seat0: 3,
                seat1: 0,
                copy: true,
            },
        ],
        attempts: vec![FileAttempt {
            attempt: 0,
            final_tick: 9,
            digest: StateDigest([0xCC; 16]),
            status: AttemptStatus::Verified,
            out: vec![2, 5],
        }],
        out_at_build: vec![6],
    }];
    file.outcome = MatchOutcome::Won;
    file.winner_team = 0;
    file.reason = FileEndReason::Surrender;
    file.out_slot = 7;
    file.out_at_end = vec![2, 3, 5, 7];
    file
}

/// Section 16.9: a round's `pairs` follow its `plans` as a list of `board`,
/// `seat0`, `seat1`, `copy`, each one byte; an attempt's `out` follows its
/// `status`, a round's `out_at_build` follows its `attempts` (R20.4) and
/// `out_at_end` follows `out_reason`, each a list of slots.
#[test]
fn section_16_9_pairs_and_out_bytes() {
    let file = round_robin_file();
    let mut payload = vec![1, b'v'];
    payload.extend_from_slice(&[0xEE; 16]);
    // layout 3, settings, walls_in_use, no seats, no bans.
    payload.extend_from_slice(&[3, 0, 0]);
    payload.extend_from_slice(&STARTING_SETTINGS_BYTES);
    payload.extend_from_slice(&[0, 0, 0]);
    // rounds: one; round 4; no plans; two pairs.
    payload.extend_from_slice(&[1, 4, 0, 2]);
    payload.extend_from_slice(&[1, 0, 7, 0]);
    payload.extend_from_slice(&[2, 3, 0, 1]);
    // one attempt: attempt 0, final_tick 9, digest, status 1, out 2 and 5.
    payload.extend_from_slice(&[1, 0, 9]);
    payload.extend_from_slice(&[0xCC; 16]);
    payload.extend_from_slice(&[1, 2, 2, 5]);
    // out_at_build: one slot, 6 (R20.4).
    payload.extend_from_slice(&[1, 6]);
    // outcome 1, no placings, winner_team 0, reason 2, out_slot 7,
    // out_reason 0, out_at_end of four slots.
    payload.extend_from_slice(&[1, 0, 0, 2, 7, 0]);
    payload.extend_from_slice(&[4, 2, 3, 5, 7]);
    // started: not known (A236), and no situation (A266).
    payload.extend_from_slice(&[0, 0]);
    let mut expected = header_bytes(8, 100, payload.len());
    expected.extend_from_slice(&payload);
    assert_eq!(encode_match_file(&file), expected);
    assert_eq!(decode_match_file(&expected), Ok(file));
}

/// Section 16.9: "Reading a match file also refuses: `pairs` that is not
/// empty outside a round robin; more than 4 pairs; a `board` that is not
/// its place in the list, counted from 1; a seat that is not a slot 0 to 7;
/// a pair whose two seats are the same slot".
#[test]
fn section_16_9_pairs_ranges() {
    assert_round_trips(&round_robin_file());
    let pair = |board, seat0, seat1| FilePair {
        board,
        seat0,
        seat1,
        copy: false,
    };

    // Pairs only in a round robin: not in a duel, the test layout or a
    // free-for-all.
    for layout in [0, 1, 2] {
        let mut file = round_robin_file();
        file.layout = layout;
        assert_out_of_range(&file);
        file.rounds[0].pairs.clear();
        assert_round_trips(&file);
    }

    // At most 4 pairs.
    let mut file = round_robin_file();
    file.rounds[0].pairs = vec![pair(1, 0, 1), pair(2, 2, 3), pair(3, 4, 5), pair(4, 6, 7)];
    assert_round_trips(&file);
    file.rounds[0].pairs.push(pair(5, 0, 2));
    assert_out_of_range(&file);

    // A board is its place in the list, counted from 1.
    for boards in [[0, 1], [2, 1], [1, 1], [1, 3], [2, 3]] {
        let mut file = round_robin_file();
        file.rounds[0].pairs = vec![pair(boards[0], 0, 1), pair(boards[1], 2, 3)];
        assert_out_of_range(&file);
    }

    // A seat is a slot 0 to 7, and the two seats differ.
    for (seat0, seat1) in [(8, 0), (0, 8), (255, 0), (4, 4)] {
        let mut file = round_robin_file();
        file.rounds[0].pairs = vec![pair(1, seat0, seat1)];
        assert_out_of_range(&file);
    }
    let mut file = round_robin_file();
    file.rounds[0].pairs = vec![pair(1, 7, 0)];
    assert_round_trips(&file);
}

/// Section 16.9: "an `out` or `out_at_end` that is not slots 0 to 7 in
/// ascending order, each at most once" is refused; they are held in every
/// mode.
#[test]
fn section_16_9_out_ranges() {
    for bad in [vec![8], vec![1, 0], vec![3, 3], vec![0, 255], vec![0, 2, 1]] {
        let mut file = sample_file();
        file.rounds[0].attempts[1].out.clone_from(&bad);
        assert_out_of_range(&file);
        let mut file = sample_file();
        file.out_at_end = bad;
        assert_out_of_range(&file);
    }
    let mut file = sample_file();
    file.rounds[0].attempts[0].out = vec![1];
    file.rounds[0].attempts[1].out = (0..8).collect();
    file.out_at_end = vec![0, 7];
    assert_round_trips(&file);
}

/// R20.4: a round's `out_at_build` is read like every list of slots: 0 to
/// 7 in ascending order, each at most once.
#[test]
fn r20_4_out_at_build_is_slots_in_ascending_order() {
    for bad in [vec![8], vec![3, 3], vec![5, 2]] {
        let mut file = sample_file();
        file.rounds[0].out_at_build = bad;
        assert_out_of_range(&file);
    }
    let mut file = sample_file();
    file.rounds[0].out_at_build = (0..8).collect();
    assert_round_trips(&file);
}

/// R20.1: a match file whose settings have a card ruleset other than 0 is
/// refused, and the two card settings round-trip.
#[test]
fn r20_1_the_card_settings_are_in_the_file_and_ruleset_0_is_the_only_one() {
    let mut file = minimal_file();
    file.settings.cards = false;
    assert_round_trips(&file);
    for ruleset in [1, 2, 255] {
        let mut file = minimal_file();
        file.settings.card_ruleset = ruleset;
        assert_out_of_range(&file);
    }
}

/// The minimal file, started from `situation`.
fn file_from(situation: &Situation) -> MatchFile {
    MatchFile {
        layout: 0,
        situation: Some(FileSituation::from(situation)),
        rounds: Vec::new(),
        bans: Vec::new(),
        ..minimal_file()
    }
}

/// Field 11: every field of a situation is read back as it was written.
#[test]
fn a266_a_situation_round_trips() {
    let mut situation = Situation::new(sim::LayoutId::Duel, &minimal_file().settings.rules(), 3);
    situation.banned = vec![UnitKind::Scout];
    situation.seed_before = u64::MAX;
    situation.offer = StartingOffer::Given(Offer {
        cards: vec![
            OfferedCard {
                card: Card::Elite,
                kind: Some(UnitKind::Sniper),
            },
            OfferedCard {
                card: Card::WildDrop,
                kind: None,
            },
        ],
        wild_kinds: vec![(Slot(0), UnitKind::Shield), (Slot(1), UnitKind::Dragoon)],
    });
    let player = &mut situation.players[1];
    player.lp = -5;
    player.gold = 1_000_000;
    player.bulk_count = 2;
    player.gold_from_cards = 50;
    player.spent = GoldSpent {
        units: 1,
        techs: 2,
        levels: 3,
        cards: 4,
    };
    let centre = Vec2 {
        x: Fx::from_int(900),
        y: Fx::from_int(700),
    };
    player.place(UnitKind::Shield, 300, centre);
    player.packs[0].rotated = true;
    player.packs[0].xp = 7;
    player.own(UnitKind::Chaff, Tech::Scavenge);
    player.hold(Card::Elite, Some(UnitKind::Shield), None);
    player.cards[0].used = true;
    let file = file_from(&situation);
    assert_round_trips(&file);
    let read = file.situation.as_ref().and_then(FileSituation::read);
    assert_eq!(read, Some(situation.clone()));

    for offer in [StartingOffer::Drawn, StartingOffer::None] {
        situation.offer = offer;
        let file = file_from(&situation);
        assert_round_trips(&file);
        let read = file.situation.as_ref().and_then(FileSituation::read);
        assert_eq!(read, Some(situation.clone()));
    }
}

/// Section 13.3: "A situation that section 13.11 refuses makes the file one
/// that cannot be read", and with one "`bans` is empty and `rounds` begins
/// with the situation's round".
#[test]
fn a266_a_file_with_a_situation_no_match_starts_from_is_refused() {
    let situation = Situation::new(sim::LayoutId::Duel, &minimal_file().settings.rules(), 3);
    let file = file_from(&situation);
    assert_round_trips(&file);

    let mut refused = situation.clone();
    refused.players.pop();
    assert_out_of_range(&file_from(&refused));

    let mut banned = file.clone();
    banned.bans = sample_file().bans;
    assert!(!banned.bans.is_empty());
    assert_out_of_range(&banned);

    let mut earlier = file;
    earlier.rounds = vec![FileRound {
        round: 2,
        plans: Vec::new(),
        pairs: Vec::new(),
        attempts: Vec::new(),
        out_at_build: Vec::new(),
    }];
    assert_out_of_range(&earlier);
    earlier.rounds[0].round = 3;
    assert_round_trips(&earlier);
}

proptest! {
    /// CQ9: a match file comes from disk; random bytes never make a panic.
    #[test]
    fn random_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..600)) {
        let _ = decode_match_file(&bytes);
    }

    #[test]
    fn random_payloads_never_panic(payload in proptest::collection::vec(any::<u8>(), 0..600)) {
        let mut bytes = header_bytes(8, 100, payload.len());
        bytes.extend_from_slice(&payload);
        if let Ok(file) = decode_match_file(&bytes) {
            prop_assert_eq!(decode_match_file(&encode_match_file(&file)), Ok(file));
        }
    }

    /// Flipping any one byte of a valid file never makes a panic.
    /// The Replays screen reads field 1 of any file; it never panics.
    #[test]
    fn reading_the_version_of_random_bytes_never_panics(
        bytes in proptest::collection::vec(any::<u8>(), 0..600),
    ) {
        let _ = read_game_version(&bytes);
    }

    #[test]
    fn corrupted_files_never_panic(position in 0_usize..400, value: u8) {
        let mut bytes = encode_match_file(&sample_file());
        let index = position % bytes.len();
        bytes[index] = value;
        let _ = decode_match_file(&bytes);
    }
}
