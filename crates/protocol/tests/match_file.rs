//! The match file (section 13.3): its bytes, its round trip, its limits and
//! the rules its field 9 states. Expected bytes are written out by hand.

use proptest::prelude::*;
use protocol::envelope::{DecodeError, Header, encode_header};
use protocol::hash::{MatchId, Nonce, StateDigest};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, FileSeat,
    MAX_MATCH_FILE_PAYLOAD_LEN, MatchFile, MatchOutcome, NOBODY, OutReason, decode_match_file,
    encode_match_file,
};
use protocol::message::{AiBuilder, MatchSettings, SeatKind};

fn file_header(version: u16, message_type: u8, payload_len: usize) -> Vec<u8> {
    encode_header(Header {
        version,
        message_type,
        payload_len: u32::try_from(payload_len).unwrap(),
    })
    .to_vec()
}

fn sample_file() -> MatchFile {
    MatchFile {
        game_version: "0.2.0".to_string(),
        match_id: MatchId([0x42; 16]),
        layout: 0,
        settings: MatchSettings {
            walls: 6,
            draft_ban: true,
            ai_builder: AiBuilder::CounterPicking,
        },
        walls_in_use: 3,
        seats: vec![
            FileSeat {
                slot: 0,
                team: 0,
                kind: SeatKind::Person,
                colour: 1,
                builder: AiBuilder::Random,
            },
            FileSeat {
                slot: 1,
                team: 1,
                kind: SeatKind::Ai,
                colour: 2,
                builder: AiBuilder::CounterPicking,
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
                attempts: vec![
                    FileAttempt {
                        attempt: 0,
                        final_tick: 1_234,
                        digest: StateDigest([5; 16]),
                        status: AttemptStatus::NotVerified,
                    },
                    FileAttempt {
                        attempt: 1,
                        final_tick: 1_234,
                        digest: StateDigest([6; 16]),
                        status: AttemptStatus::Verified,
                    },
                ],
            },
            FileRound {
                round: 2,
                plans: vec![FilePlan {
                    slot: 1,
                    nonce: Nonce([7; 32]),
                    plan: vec![9, 9, 9],
                }],
                attempts: vec![],
            },
        ],
        outcome: MatchOutcome::Won,
        winner_team: 1,
        reason: FileEndReason::Forfeit,
        out_slot: 0,
        out_reason: OutReason::InvalidPlan,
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
            ai_builder: AiBuilder::Random,
        },
        walls_in_use: 0,
        seats: vec![],
        bans: vec![],
        rounds: vec![],
        outcome: MatchOutcome::NotFinished,
        winner_team: NOBODY,
        reason: FileEndReason::None,
        out_slot: NOBODY,
        out_reason: OutReason::None,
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

#[test]
fn section_13_3_minimal_file_bytes() {
    let mut payload = vec![1, b'v'];
    payload.extend_from_slice(&[0xEE; 16]);
    payload.extend_from_slice(&[
        1,   // layout
        0,   // walls
        0,   // draft_ban
        0,   // ai_builder
        0,   // walls_in_use
        0,   // seats
        0,   // bans
        0,   // rounds
        0,   // outcome
        255, // winner_team
        0,   // reason
        255, // out_slot
        0,   // out_reason
    ]);
    let mut expected = file_header(1, 100, payload.len());
    expected.extend_from_slice(&payload);
    assert_eq!(
        &expected[0..12],
        &[
            0x4D, 0x47, 0x44, 0x31, 0x01, 0x00, 100, 0x00, 31, 0x00, 0x00, 0x00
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
        builder: AiBuilder::CounterPicking,
    }];
    file.rounds = vec![FileRound {
        round: 130,
        plans: vec![FilePlan {
            slot: 1,
            nonce: Nonce([0xAA; 32]),
            plan: vec![0, 0],
        }],
        attempts: vec![FileAttempt {
            attempt: 0,
            final_tick: 2_700,
            digest: StateDigest([0xBB; 16]),
            status: AttemptStatus::NotConfirmed,
        }],
    }];
    let mut payload = vec![1, b'v'];
    payload.extend_from_slice(&[0xEE; 16]);
    payload.extend_from_slice(&[1, 0, 0, 0, 0]);
    // seats: one seat of slot, team, kind, colour, builder.
    payload.extend_from_slice(&[1, 1, 1, 1, 4, 1]);
    // bans: none.
    payload.push(0);
    // rounds: one; round 130 = 82 01; one plan.
    payload.extend_from_slice(&[1, 0x82, 0x01, 1, 1]);
    payload.extend_from_slice(&[0xAA; 32]);
    payload.extend_from_slice(&[2, 0, 0]);
    // one attempt: attempt 0, final_tick 2,700 = 8C 15, digest, status 3.
    payload.extend_from_slice(&[1, 0, 0x8C, 0x15]);
    payload.extend_from_slice(&[0xBB; 16]);
    payload.push(3);
    payload.extend_from_slice(&[0, 255, 0, 255, 0]);
    let mut expected = file_header(1, 100, payload.len());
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
    let mut over = file_header(1, 100, MAX_MATCH_FILE_PAYLOAD_LEN + 1);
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
        attempts: vec![],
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
    let mut padded = file_header(1, 100, payload.len());
    padded.extend_from_slice(&payload);
    assert_eq!(decode_match_file(&padded), Err(DecodeError::Leftover));
}

#[test]
fn section_13_3_payload_that_does_not_decode() {
    // game_version that is not UTF-8.
    let payload = [2, 0xC3, 0x28];
    let mut bytes = file_header(1, 100, payload.len());
    bytes.extend_from_slice(&payload);
    assert_eq!(decode_match_file(&bytes), Err(DecodeError::Payload));
}

#[test]
fn section_13_3_choice_numbers_out_of_range() {
    let good = encode_match_file(&minimal_file());
    let last = good.len() - 1;
    // out_reason 6.
    let mut bad = good.clone();
    bad[last] = 6;
    assert_eq!(decode_match_file(&bad), Err(DecodeError::OutOfRange));
    // reason 6.
    let mut bad = good.clone();
    bad[last - 2] = 6;
    assert_eq!(decode_match_file(&bad), Err(DecodeError::OutOfRange));
    // outcome 4.
    let mut bad = good;
    bad[last - 4] = 4;
    assert_eq!(decode_match_file(&bad), Err(DecodeError::OutOfRange));
}

#[test]
fn section_13_3_settings_and_walls_ranges() {
    let mut file = minimal_file();
    file.settings.walls = 7;
    assert_out_of_range(&file);

    let mut file = minimal_file();
    file.walls_in_use = 6;
    assert_out_of_range(&file);

    // R16.1: a duel has no walls or one of its own wall layouts in use, 1
    // to 5; 6 is "random", never in use, and 7 and 8 belong to `ffa-4`.
    for walls in 0..=9 {
        let mut file = minimal_file();
        file.layout = 0;
        file.walls_in_use = walls;
        if walls <= 5 {
            assert_round_trips(&file);
        } else {
            assert_out_of_range(&file);
        }
    }
    // `test-8` allows no walls.
    for walls in 1..=9 {
        let mut file = minimal_file();
        file.walls_in_use = walls;
        assert_out_of_range(&file);
    }

    let mut file = minimal_file();
    file.layout = 2;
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
    let mut file = sample_file();
    file.seats[0].builder = AiBuilder::CounterPicking;
    assert_out_of_range(&file);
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

proptest! {
    /// CQ9: a match file comes from disk; random bytes never make a panic.
    #[test]
    fn random_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..600)) {
        let _ = decode_match_file(&bytes);
    }

    #[test]
    fn random_payloads_never_panic(payload in proptest::collection::vec(any::<u8>(), 0..600)) {
        let mut bytes = file_header(1, 100, payload.len());
        bytes.extend_from_slice(&payload);
        if let Ok(file) = decode_match_file(&bytes) {
            prop_assert_eq!(decode_match_file(&encode_match_file(&file)), Ok(file));
        }
    }

    /// Flipping any one byte of a valid file never makes a panic.
    #[test]
    fn corrupted_files_never_panic(position in 0_usize..400, value: u8) {
        let mut bytes = encode_match_file(&sample_file());
        let index = position % bytes.len();
        bytes[index] = value;
        let _ = decode_match_file(&bytes);
    }
}
