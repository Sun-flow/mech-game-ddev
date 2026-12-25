//! Every hash of the protocol (R6.27, R7.8 to R7.10, R8.31, section 13.4)
//! and the hexadecimal forms (sections 6.7 and 13.2).
//!
//! The expected values are BLAKE3 of the byte strings each rule lists,
//! concatenated by hand here in the rule's order (section 7.4: plain
//! concatenation, plain hashing mode, ASCII labels without a terminator).

use proptest::prelude::*;
use protocol::hash::{
    Commitment, DIGEST_EVERY_TICKS, MatchId, Nonce, StateDigest, ai_nonce, ai_seed, ban_order_seed,
    board_seed, card_offer_seed, digest_due, entity_hash, from_hex, pairs_seed, plan_commitment,
    random_wall_layout, round_digest, round_seed, state_digest, to_hex, walls_in_use,
    wild_drop_seed,
};
use protocol::message::PhaseKind;
use sim::{LayoutId, WallLayoutId};

fn blake3_of(parts: &[&[u8]]) -> [u8; 32] {
    let mut all = Vec::new();
    for part in parts {
        all.extend_from_slice(part);
    }
    *blake3::hash(&all).as_bytes()
}

fn first_8_as_u64(hash: [u8; 32]) -> u64 {
    u64::from_le_bytes([
        hash[0], hash[1], hash[2], hash[3], hash[4], hash[5], hash[6], hash[7],
    ])
}

fn sample_match_id() -> MatchId {
    MatchId([
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE,
        0xFF,
    ])
}

#[test]
fn blake3_is_the_plain_hashing_mode() {
    // The published BLAKE3 hash of the empty input.
    assert_eq!(
        to_hex(blake3::hash(b"").as_bytes()),
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
}

#[test]
fn r6_27_state_digest_is_the_first_16_bytes() {
    let canonical = b"mgd/state/1\x00\x00\x00\x00some state";
    let hash = blake3_of(&[canonical]);
    let mut expected = [0_u8; 16];
    expected.copy_from_slice(&hash[..16]);
    assert_eq!(state_digest(canonical), StateDigest(expected));
    assert_eq!(
        state_digest(b""),
        StateDigest([
            0xaf, 0x13, 0x49, 0xb9, 0xf5, 0xf9, 0xa1, 0xa6, 0xa0, 0x40, 0x4d, 0xea, 0x36, 0xdc,
            0xc9, 0x49
        ])
    );
}

#[test]
fn r6_28_a_digest_is_due_at_tick_0_every_30th_tick_and_of_the_final_state() {
    assert_eq!(DIGEST_EVERY_TICKS, 30);
    for tick in 0..=5_400 {
        assert_eq!(digest_due(tick, false), tick % 30 == 0, "tick {tick}");
        assert!(digest_due(tick, true), "the final state at tick {tick}");
    }
}

#[test]
fn r6_27_digest_is_32_lower_case_hexadecimal_digits() {
    let digest = StateDigest([
        0x9f, 0x3a, 0xc2, 0xe1, 0x00, 0x01, 0xAB, 0xCD, 0xEF, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60,
        0x7F,
    ]);
    assert_eq!(to_hex(&digest.0), "9f3ac2e10001abcdef1020304050607f");
}

#[test]
fn r6_27_result_code_is_the_first_8_digits_in_two_groups() {
    let digest = StateDigest([
        0x9f, 0x3a, 0xc2, 0xe1, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF,
    ]);
    assert_eq!(digest.result_code(), "9f3a-c2e1");
    assert_eq!(StateDigest([0; 16]).result_code(), "0000-0000");
    assert_eq!(StateDigest([0xAB; 16]).result_code(), "abab-abab");
}

#[test]
fn section_13_2_commitment_is_64_digits() {
    assert_eq!(to_hex(&Commitment([0x0F; 32]).0), "0f".repeat(32));
    assert_eq!(to_hex(&[]), "");
}

#[test]
fn from_hex_reads_digit_pairs_in_either_case() {
    assert_eq!(from_hex(""), Some(vec![]));
    assert_eq!(from_hex("00ff7a"), Some(vec![0x00, 0xFF, 0x7A]));
    assert_eq!(from_hex("00FF7A"), Some(vec![0x00, 0xFF, 0x7A]));
    assert_eq!(from_hex("abc"), None);
    assert_eq!(from_hex("zz"), None);
    assert_eq!(from_hex("0g"), None);
    assert_eq!(from_hex(" 00"), None);
    assert_eq!(from_hex("é0"), None);
    assert_eq!(from_hex("+1"), None);
}

#[test]
fn section_13_4_entity_hash_is_the_first_8_bytes() {
    let canonical = [1_u8, 2, 3, 4, 5];
    let hash = blake3_of(&[&canonical]);
    let mut expected = [0_u8; 8];
    expected.copy_from_slice(&hash[..8]);
    assert_eq!(entity_hash(&canonical), expected);
}

#[test]
fn r7_8_commitment_hashes_the_listed_fields_in_order() {
    let match_id = sample_match_id();
    let nonce = Nonce([0x5A; 32]);
    let plan = [2_u8, 0, 0];
    let expected = blake3_of(&[
        b"mgd/plan/1",
        &match_id.0,
        &0x0102_0304_u32.to_le_bytes(),
        &[0],
        &[2],
        &[1],
        &nonce.0,
        &plan,
    ]);
    assert_eq!(
        plan_commitment(
            &match_id,
            0x0102_0304,
            0,
            PhaseKind::Build,
            1,
            &nonce,
            &plan
        ),
        Commitment(expected)
    );

    let ban = blake3_of(&[
        b"mgd/plan/1",
        &match_id.0,
        &[0, 0, 0, 0],
        &[0],
        &[1],
        &[0],
        &nonce.0,
        &[0],
    ]);
    assert_eq!(
        plan_commitment(&match_id, 0, 0, PhaseKind::Ban, 0, &nonce, &[0]),
        Commitment(ban)
    );
}

#[test]
fn r7_8_every_input_changes_the_commitment() {
    let match_id = sample_match_id();
    let nonce = Nonce([1; 32]);
    let base = plan_commitment(&match_id, 1, 0, PhaseKind::Build, 0, &nonce, &[0, 0]);
    let changed = [
        plan_commitment(
            &MatchId([9; 16]),
            1,
            0,
            PhaseKind::Build,
            0,
            &nonce,
            &[0, 0],
        ),
        plan_commitment(&match_id, 2, 0, PhaseKind::Build, 0, &nonce, &[0, 0]),
        plan_commitment(&match_id, 1, 1, PhaseKind::Build, 0, &nonce, &[0, 0]),
        plan_commitment(&match_id, 1, 0, PhaseKind::Ban, 0, &nonce, &[0, 0]),
        plan_commitment(&match_id, 1, 0, PhaseKind::Build, 1, &nonce, &[0, 0]),
        plan_commitment(
            &match_id,
            1,
            0,
            PhaseKind::Build,
            0,
            &Nonce([2; 32]),
            &[0, 0],
        ),
        plan_commitment(&match_id, 1, 0, PhaseKind::Build, 0, &nonce, &[0, 1]),
    ];
    for commitment in changed {
        assert_ne!(commitment, base);
    }
}

#[test]
fn r7_9_round_seed_hashes_match_round_attempt_and_nonces_in_order() {
    let match_id = sample_match_id();
    let first = Nonce([0x01; 32]);
    let second = Nonce([0x02; 32]);
    let expected = first_8_as_u64(blake3_of(&[
        b"mgd/seed/1",
        &match_id.0,
        &7_u32.to_le_bytes(),
        &[0],
        &first.0,
        &second.0,
    ]));
    assert_eq!(round_seed(&match_id, 7, 0, &[first, second]), expected);
    assert_ne!(round_seed(&match_id, 7, 0, &[second, first]), expected);

    // A replay differs because the attempt is part of the seed.
    let replay = first_8_as_u64(blake3_of(&[
        b"mgd/seed/1",
        &match_id.0,
        &7_u32.to_le_bytes(),
        &[1],
        &first.0,
        &second.0,
    ]));
    assert_eq!(round_seed(&match_id, 7, 1, &[first, second]), replay);
    assert_ne!(replay, expected);

    // Only the nonces of players whose plans were applied: possibly one.
    let alone = first_8_as_u64(blake3_of(&[
        b"mgd/seed/1",
        &match_id.0,
        &7_u32.to_le_bytes(),
        &[0],
        &second.0,
    ]));
    assert_eq!(round_seed(&match_id, 7, 0, &[second]), alone);
}

#[test]
fn r7_10_random_wall_layout_is_1_plus_v_mod_5() {
    for seed_byte in 0..20_u8 {
        let match_id = MatchId([seed_byte; 16]);
        let v = first_8_as_u64(blake3_of(&[b"mgd/walls/1", &match_id.0]));
        let expected = 1 + u8::try_from(v % 5).unwrap();
        assert_eq!(
            random_wall_layout(LayoutId::Duel, &match_id),
            WallLayoutId(expected)
        );
    }
}

#[test]
fn r7_10_walls_in_use_for_each_setting() {
    let match_id = sample_match_id();
    let duel = LayoutId::Duel;
    assert_eq!(walls_in_use(duel, 0, &match_id), WallLayoutId::NONE);
    for layout in 1..=5 {
        assert_eq!(walls_in_use(duel, layout, &match_id), WallLayoutId(layout));
    }
    assert_eq!(
        walls_in_use(duel, 6, &match_id),
        random_wall_layout(duel, &match_id)
    );
}

/// R16.1: "With random, the match uses the item v % k of the layout's
/// allowed wall layouts in ascending number, k being their count and v the
/// value of R7.10".
#[test]
fn r16_1_random_wall_layout_is_item_v_mod_k_of_the_layouts_wall_layouts() {
    let mut seen_of_ffa_4 = [false; 2];
    for seed_byte in 0..20_u8 {
        let match_id = MatchId([seed_byte; 16]);
        let v = first_8_as_u64(blake3_of(&[b"mgd/walls/1", &match_id.0]));
        // `ffa-4` allows 7 and 8: k = 2.
        let item = usize::try_from(v % 2).unwrap();
        seen_of_ffa_4[item] = true;
        assert_eq!(
            random_wall_layout(LayoutId::Ffa4, &match_id),
            WallLayoutId([7, 8][item])
        );
        // `rr-8` allows the duel's five: the same layout as a duel's.
        assert_eq!(
            random_wall_layout(LayoutId::Rr8, &match_id),
            WallLayoutId(1 + u8::try_from(v % 5).unwrap())
        );
        // `test-8` allows none.
        assert_eq!(
            random_wall_layout(LayoutId::Test8, &match_id),
            WallLayoutId::NONE
        );
    }
    assert_eq!(seen_of_ffa_4, [true; 2], "both items are drawn");
}

/// R16.1: "The `walls` setting of the lobby takes 0 (off), a wall layout the
/// chosen layout allows, or 6 (random)"; "A `walls` value the layout does not
/// allow, which no lobby produces, gives no walls."
#[test]
fn r16_1_walls_in_use_for_each_setting_of_each_layout() {
    let match_id = sample_match_id();
    let allowed: [(LayoutId, &[u8]); 4] = [
        (LayoutId::Duel, &[1, 2, 3, 4, 5]),
        (LayoutId::Test8, &[]),
        (LayoutId::Ffa4, &[7, 8]),
        (LayoutId::Rr8, &[1, 2, 3, 4, 5]),
    ];
    for (layout, numbers) in allowed {
        for setting in 0..=u8::MAX {
            let expected = if setting == 6 {
                random_wall_layout(layout, &match_id)
            } else if numbers.contains(&setting) {
                WallLayoutId(setting)
            } else {
                WallLayoutId::NONE
            };
            assert_eq!(
                walls_in_use(layout, setting, &match_id),
                expected,
                "{layout:?}, walls {setting}"
            );
        }
    }
}

#[test]
fn r8_31_ai_seed_hashes_match_round_and_slot() {
    let match_id = sample_match_id();
    let expected = first_8_as_u64(blake3_of(&[
        b"mgd/ai/1",
        &match_id.0,
        &300_u32.to_le_bytes(),
        &[1],
    ]));
    assert_eq!(ai_seed(&match_id, 300, 1), expected);
    assert_ne!(ai_seed(&match_id, 300, 0), expected);
    assert_ne!(ai_seed(&match_id, 301, 1), expected);
}

/// R16.9: "An AI's nonce for a round is BLAKE3(`mgd/ainonce/1`, `match_id`,
/// `round` as `u32` little-endian, `attempt` as one byte, the AI's slot as
/// one byte), its 32 bytes."
#[test]
fn r16_9_ai_nonce_hashes_match_round_attempt_and_slot() {
    let match_id = sample_match_id();
    let expected = Nonce(blake3_of(&[
        b"mgd/ainonce/1",
        &match_id.0,
        &300_u32.to_le_bytes(),
        &[1],
        &[3],
    ]));
    assert_eq!(ai_nonce(&match_id, 300, 1, 3), expected);
    // Every input counts, and attempt and slot are not interchangeable.
    assert_ne!(ai_nonce(&match_id, 301, 1, 3), expected);
    assert_ne!(ai_nonce(&match_id, 300, 0, 3), expected);
    assert_ne!(ai_nonce(&match_id, 300, 1, 2), expected);
    assert_ne!(ai_nonce(&match_id, 300, 3, 1), expected);
    assert_ne!(ai_nonce(&MatchId([7; 16]), 300, 1, 3), expected);
    // It is no other hash of the protocol with the same inputs.
    assert_ne!(
        first_8_as_u64(ai_nonce(&match_id, 300, 0, 1).0),
        ai_seed(&match_id, 300, 1)
    );
}

/// R16.10: the shuffle that orders kinds with the same count is seeded with
/// "the first 8 bytes of BLAKE3(`mgd/bans/1`, `match_id`)", read as a
/// little-endian `u64` like every seed of the protocol (R7.9, R8.31).
#[test]
fn r16_10_ban_order_seed_hashes_the_match() {
    let match_id = sample_match_id();
    let expected = first_8_as_u64(blake3_of(&[b"mgd/bans/1", &match_id.0]));
    assert_eq!(ban_order_seed(&match_id), expected);
    assert_ne!(ban_order_seed(&MatchId([7; 16])), expected);
}

/// R20.4: the offer's generator is seeded with "the first 8 bytes, as a
/// little-endian `u64`, of BLAKE3(`mgd/cards/1`, `match_id`, `round` as
/// `u32` little-endian, the round seed of the round before as `u64`
/// little-endian)"; R20.15: Wild Drop's with "the player's slot as one more
/// byte at the end".
#[test]
fn r20_4_card_offer_seed_hashes_match_round_and_the_seed_of_the_round_before() {
    let match_id = sample_match_id();
    let before = 0x0807_0605_0403_0201_u64;
    let inputs: [&[u8]; 4] = [
        b"mgd/cards/1",
        &match_id.0,
        &[0x2C, 0x01, 0x00, 0x00],
        &[1, 2, 3, 4, 5, 6, 7, 8],
    ];
    let expected = first_8_as_u64(blake3_of(&inputs));
    assert_eq!(card_offer_seed(&match_id, 300, before), expected);
    assert_ne!(card_offer_seed(&match_id, 301, before), expected);
    assert_ne!(card_offer_seed(&match_id, 300, before + 1), expected);
    assert_ne!(card_offer_seed(&MatchId([7; 16]), 300, before), expected);

    let with_slot: [&[u8]; 5] = [inputs[0], inputs[1], inputs[2], inputs[3], &[5]];
    let wild = first_8_as_u64(blake3_of(&with_slot));
    assert_eq!(wild_drop_seed(&match_id, 300, before, 5), wild);
    assert_ne!(wild_drop_seed(&match_id, 300, before, 4), wild);
    assert_ne!(wild, expected);
}

/// R16.4: "Seed a xoshiro256++ generator (R6.23) with the first 8 bytes, as
/// a little-endian `u64`, of BLAKE3(`mgd/pairs/1`, `match_id`, `round` as
/// `u32` little-endian)."
#[test]
fn r16_4_pairs_seed_hashes_match_and_round() {
    let match_id = sample_match_id();
    let expected = first_8_as_u64(blake3_of(&[
        b"mgd/pairs/1",
        &match_id.0,
        &[0x2C, 0x01, 0x00, 0x00],
    ]));
    assert_eq!(pairs_seed(&match_id, 300), expected);
    assert_ne!(pairs_seed(&match_id, 301), expected);
    assert_ne!(pairs_seed(&MatchId([7; 16]), 300), expected);
    // It is no other seed of the protocol with the same inputs.
    assert_ne!(
        pairs_seed(&match_id, 300),
        round_seed(&match_id, 300, 0, &[])
    );
    assert_ne!(pairs_seed(&match_id, 300), ban_order_seed(&match_id));
}

/// R16.6: "Each battle has its own seed: the first 8 bytes, as a
/// little-endian `u64`, of BLAKE3(`mgd/board/1`, `match_id`, `round` as `u32`
/// little-endian, `attempt` as one byte, the board number as one byte, the N
/// of the pair's two players in slot order, or for a copy the N of the real
/// player and then that of the copied player)"; "a player with no plan
/// applied this round adds no N".
#[test]
fn r16_6_board_seed_hashes_match_round_attempt_board_and_the_nonces_in_order() {
    let match_id = sample_match_id();
    let (first, second) = (Nonce([0xA1; 32]), Nonce([0xB2; 32]));
    let expected = first_8_as_u64(blake3_of(&[
        b"mgd/board/1",
        &match_id.0,
        &7_u32.to_le_bytes(),
        &[1],
        &[3],
        &[0xA1; 32],
        &[0xB2; 32],
    ]));
    assert_eq!(board_seed(&match_id, 7, 1, 3, &[first, second]), expected);
    // Every input counts: the round, the attempt, the board, each nonce and
    // their order.
    assert_ne!(board_seed(&match_id, 8, 1, 3, &[first, second]), expected);
    assert_ne!(board_seed(&match_id, 7, 0, 3, &[first, second]), expected);
    assert_ne!(board_seed(&match_id, 7, 1, 4, &[first, second]), expected);
    assert_ne!(board_seed(&match_id, 7, 3, 1, &[first, second]), expected);
    assert_ne!(board_seed(&match_id, 7, 1, 3, &[second, first]), expected);
    assert_ne!(board_seed(&match_id, 7, 1, 3, &[first]), expected);
    assert_ne!(
        board_seed(&MatchId([7; 16]), 7, 1, 3, &[first, second]),
        expected
    );
    // One nonce, or none, for players with no plan applied this round.
    assert_eq!(
        board_seed(&match_id, 7, 0, 2, &[first]),
        first_8_as_u64(blake3_of(&[
            b"mgd/board/1",
            &match_id.0,
            &7_u32.to_le_bytes(),
            &[0],
            &[2],
            &[0xA1; 32],
        ]))
    );
    assert_eq!(
        board_seed(&match_id, 7, 0, 2, &[]),
        first_8_as_u64(blake3_of(&[
            b"mgd/board/1",
            &match_id.0,
            &7_u32.to_le_bytes(),
            &[0],
            &[2],
        ]))
    );
    // It is not the round seed of the same nonces (R7.9).
    assert_ne!(
        board_seed(&match_id, 7, 1, 3, &[first, second]),
        round_seed(&match_id, 7, 1, &[first, second])
    );
}

/// Section 16.9: an attempt of a round robin holds, as `digest`, "the first
/// 16 bytes of BLAKE3(`mgd/round/1`, every board's final digest in board
/// order, 16 bytes each)".
#[test]
fn section_16_9_round_digest_hashes_the_boards_final_digests_in_board_order() {
    let boards = [
        StateDigest([0x11; 16]),
        StateDigest([0x22; 16]),
        StateDigest([0x33; 16]),
    ];
    let hash = blake3_of(&[b"mgd/round/1", &[0x11; 16], &[0x22; 16], &[0x33; 16]]);
    assert_eq!(round_digest(&boards).0[..], hash[..16]);
    // The order of the boards counts, and so does each board.
    let swapped = [boards[1], boards[0], boards[2]];
    assert_ne!(round_digest(&swapped), round_digest(&boards));
    assert_ne!(round_digest(&boards[..2]), round_digest(&boards));
    // One board's digest is not passed through unchanged.
    assert_ne!(round_digest(&boards[..1]), boards[0]);
}

proptest! {
    #[test]
    fn hex_round_trips(bytes in proptest::collection::vec(any::<u8>(), 0..64)) {
        let text = to_hex(&bytes);
        prop_assert_eq!(text.len(), bytes.len() * 2);
        prop_assert!(text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
        prop_assert_eq!(from_hex(&text), Some(bytes));
    }

    /// `from_hex` reads text from files; it never panics.
    #[test]
    fn random_text_never_panics_from_hex(text in "\\PC{0,40}") {
        let _ = from_hex(&text);
    }

    #[test]
    fn random_wall_layout_is_always_1_to_5(id: [u8; 16]) {
        let layout = random_wall_layout(LayoutId::Duel, &MatchId(id));
        prop_assert!((1..=5).contains(&layout.0));
        let layout = random_wall_layout(LayoutId::Ffa4, &MatchId(id));
        prop_assert!((7..=8).contains(&layout.0));
    }

    #[test]
    fn result_code_is_the_digest_hex_cut(digest: [u8; 16]) {
        let hex = to_hex(&digest);
        let code = StateDigest(digest).result_code();
        prop_assert_eq!(code, format!("{}-{}", &hex[0..4], &hex[4..8]));
    }
}
