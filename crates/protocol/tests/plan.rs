//! The bytes of a round plan and of a ban list (section 7.2, R8.21, R7.11).
//! Expected bytes are worked out by hand from the field encodings of
//! section 7.2.

use proptest::prelude::*;
use protocol::plan::{
    PlanDecodeError, decode_ban_list, decode_round_plan, encode_ban_list, encode_round_plan,
};
use sim::{
    Fx, PlannedBeacon, PlannedDrop, PlannedMove, PlannedPack, PlannedTech, RoundPlan, UnitId, Vec2,
};

/// R20.8: the fields the cards add to a plan, for a plan that takes no
/// card: `card` 0, `card_kind` 255, `card_tech` 255, `card_pack` 0, and
/// `drops`, `moves`, `sells` and `beacon` empty.
const NO_CARD_FIELDS: [u8; 8] = [0, 255, 255, 0, 0, 0, 0, 0];

/// "An empty plan is 11 bytes" (section 7.2).
const EMPTY_PLAN: [u8; 11] = [0, 0, 0, 0, 255, 255, 0, 0, 0, 0, 0];

fn pack(kind: u8, x: i32, y: i32, rotated: bool, first_unit_id: u32) -> PlannedPack {
    PlannedPack {
        kind,
        centre: Vec2 {
            x: Fx::from_raw(x),
            y: Fx::from_raw(y),
        },
        rotated,
        first_unit_id: UnitId(first_unit_id),
    }
}

#[test]
fn empty_plan_is_11_bytes() {
    // Protocol version 7 (R20.8): `packs`, `techs`, `levels`; `card` 0,
    // `card_kind` and `card_tech` 255, `card_pack` 0; then `drops`, `moves`,
    // `sells` and `beacon`, all empty.
    let plan = RoundPlan::default();
    assert_eq!(encode_round_plan(&plan), EMPTY_PLAN.to_vec());
    assert_eq!(decode_round_plan(&EMPTY_PLAN), Ok(plan));
    // A plan of version 6, three empty lists, does not decode.
    assert_eq!(decode_round_plan(&[0, 0, 0]), Err(PlanDecodeError::Decode));
}

/// R20.8: every field the cards add, byte by byte.
#[test]
fn r20_8_the_card_fields_follow_the_levels_field_by_field() {
    let point = |x: i32, y: i32| Vec2 {
        x: Fx::from_raw(x),
        y: Fx::from_raw(y),
    };
    let plan = RoundPlan {
        card: 3,
        card_kind: 13,
        card_tech: 32,
        card_pack: UnitId(0x0100_0001),
        drops: vec![PlannedDrop {
            pack: pack(4, -65_536, 300, true, 0x0100_0002),
            level: 2,
        }],
        moves: vec![PlannedMove {
            first_unit_id: UnitId(5),
            centre: point(300, -65_536),
            rotated: true,
        }],
        sells: vec![UnitId(0x0100_0001), UnitId(6)],
        beacon: vec![PlannedBeacon {
            centre: point(1, 2),
            bend: point(3, 4),
            end: point(-1, -2),
        }],
        ..RoundPlan::default()
    };
    let expected = vec![
        // packs, techs, levels: none.
        0, 0, 0, //
        // card 3; card_kind 13; card_tech 32; card_pack 0x0100_0001.
        3, 13, 32, 0x81, 0x80, 0x80, 0x08, //
        // drops: count 1; a pack as in R8.21, then its level 2.
        1, 4, 0xFF, 0xFF, 0x07, 0xD8, 0x04, 1, 0x82, 0x80, 0x80, 0x08, 2, //
        // moves: count 1; first_unit_id 5; x 300; y -65,536; rotated.
        1, 5, 0xD8, 0x04, 0xFF, 0xFF, 0x07, 1, //
        // sells: count 2.
        2, 0x81, 0x80, 0x80, 0x08, 6, //
        // beacon: count 1; three points, zigzagged: 1, 2; 3, 4; -1, -2.
        1, 2, 4, 6, 8, 1, 3,
    ];
    assert_eq!(encode_round_plan(&plan), expected);
    assert_eq!(decode_round_plan(&expected), Ok(plan));
    // Decoding does not judge them: a second beacon and a card 200 decode,
    // and `sim::rules::validate_plan` rejects them.
    let odd = RoundPlan {
        card: 200,
        beacon: vec![
            PlannedBeacon {
                centre: point(0, 0),
                bend: point(0, 0),
                end: point(0, 0),
            };
            2
        ],
        ..RoundPlan::default()
    };
    assert_eq!(decode_round_plan(&encode_round_plan(&odd)), Ok(odd));
}

#[test]
fn r17_10_the_levels_follow_the_techs_as_a_list_of_u32() {
    let plan = RoundPlan {
        packs: Vec::new(),
        techs: vec![PlannedTech { kind: 4, tech: 7 }],
        levels: vec![UnitId(0x0100_0001), UnitId(5), UnitId(0x0100_0001)],
        ..RoundPlan::default()
    };
    // packs: count 0. techs: count 1; kind 4; tech 7. levels: count 3;
    // 0x0100_0001 = 81 80 80 08; 5; and the first pack again.
    let expected = [
        &[
            0, 1, 4, 7, 3, 0x81, 0x80, 0x80, 0x08, 5, 0x81, 0x80, 0x80, 0x08,
        ][..],
        &NO_CARD_FIELDS,
    ]
    .concat();
    assert_eq!(encode_round_plan(&plan), expected);
    assert_eq!(decode_round_plan(&expected), Ok(plan));
    // A level over 32 bits does not decode.
    assert_eq!(
        decode_round_plan(
            &[
                &[0, 0, 1, 0xFF, 0xFF, 0xFF, 0xFF, 0x1F][..],
                &NO_CARD_FIELDS
            ]
            .concat()
        ),
        Err(PlanDecodeError::Decode)
    );
    // Nor a list cut short.
    assert_eq!(
        decode_round_plan(&[0, 0, 2, 5]),
        Err(PlanDecodeError::Decode)
    );
}

#[test]
fn plan_bytes_follow_r8_21_field_by_field() {
    let plan = RoundPlan {
        packs: vec![pack(4, -65_536, 300, true, 0x0100_0001)],
        techs: vec![PlannedTech { kind: 4, tech: 7 }],
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    // packs: count 1; kind 4; x raw -65,536 zigzags to 131,071 = FF FF 07;
    // y raw 300 zigzags to 600 = D8 04; rotated 1; first_unit_id
    // 0x0100_0001 = 81 80 80 08. techs: count 1; kind 4; tech 7. levels:
    // count 0.
    // count 0. Then the fields of R20.8, taking no card.
    let expected = [
        &[
            1, 4, 0xFF, 0xFF, 0x07, 0xD8, 0x04, 1, 0x81, 0x80, 0x80, 0x08, 1, 4, 7, 0,
        ][..],
        &NO_CARD_FIELDS,
    ]
    .concat();
    assert_eq!(encode_round_plan(&plan), expected);
    assert_eq!(decode_round_plan(&expected), Ok(plan));
}

#[test]
fn plan_with_several_packs_and_techs_round_trips() {
    let plan = RoundPlan {
        packs: vec![
            pack(0, 0, 0, false, 1),
            pack(13, i32::MIN, i32::MAX, true, u32::MAX),
            pack(255, -1, 1, false, 0x0700_0010),
        ],
        techs: vec![
            PlannedTech { kind: 0, tech: 1 },
            // The Echo with Aftershock: the last kind and the last tech.
            PlannedTech { kind: 13, tech: 32 },
            PlannedTech {
                kind: 200,
                tech: 255,
            },
        ],
        levels: vec![UnitId(0), UnitId(u32::MAX), UnitId(0x0700_0010)],
        ..RoundPlan::default()
    };
    assert_eq!(decode_round_plan(&encode_round_plan(&plan)), Ok(plan));
}

/// Kinds and techs are not judged here: an unknown kind still decodes, and
/// `sim::rules::validate_plan` rejects it.
#[test]
fn plan_decoding_does_not_judge_kinds() {
    // Kind 16 is the Thrall, which no plan may name (R8.22, R21.13), and
    // 200 is no kind: both decode, and `sim` refuses them.
    for kind in [16, 200] {
        // packs: count 1; the kind; x 0; y 0; rotated 0; first_unit_id 1.
        // techs: count 0. levels: count 0. No card.
        let bytes = [&[1, kind, 0, 0, 0, 1, 0, 0][..], &NO_CARD_FIELDS].concat();
        assert_eq!(
            decode_round_plan(&bytes),
            Ok(RoundPlan {
                packs: vec![pack(kind, 0, 0, false, 1)],
                techs: vec![],
                levels: Vec::new(),
                ..RoundPlan::default()
            })
        );
        assert_eq!(sim::UnitKind::from_number(kind), None);
    }
}

/// Section 7.2: a `kind` is 0 to 15 and a `tech` 1 to 52, each one byte: the
/// Summoner, kind 15, with its techs 48 and 52, travels as every other
/// purchase does, and so does a ban of it.
#[test]
fn the_summoners_numbers_travel_as_one_byte_each() {
    let summoner = sim::UnitKind::Summoner as u8;
    let ranged_spawns = sim::Tech::RangedSpawns as u8;
    let soul_link = sim::Tech::SoulLink as u8;
    assert_eq!((summoner, ranged_spawns, soul_link), (15, 48, 52));
    let plan = RoundPlan {
        packs: vec![pack(summoner, 0, 0, false, 1)],
        techs: vec![
            PlannedTech {
                kind: summoner,
                tech: ranged_spawns,
            },
            PlannedTech {
                kind: summoner,
                tech: soul_link,
            },
        ],
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    // packs: count 1; kind 15; x 0; y 0; rotated 0; first_unit_id 1.
    // techs: count 2; kind 15, tech 48; kind 15, tech 52. levels: count 0.
    // No card.
    let expected = [
        &[1, 15, 0, 0, 0, 1, 2, 15, 48, 15, 52, 0][..],
        &NO_CARD_FIELDS,
    ]
    .concat();
    assert_eq!(encode_round_plan(&plan), expected);
    assert_eq!(decode_round_plan(&expected), Ok(plan));

    assert_eq!(encode_ban_list(&[summoner]), vec![1, 15]);
    assert_eq!(decode_ban_list(&[1, 15]), Ok(vec![15]));
}

#[test]
fn r7_11_plan_bytes_left_over_are_leftover() {
    assert_eq!(
        decode_round_plan(&[&EMPTY_PLAN[..], &[0]].concat()),
        Err(PlanDecodeError::Leftover)
    );
    let mut bytes = encode_round_plan(&RoundPlan {
        packs: vec![pack(1, 2, 3, false, 4)],
        techs: vec![],
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    bytes.push(9);
    assert_eq!(decode_round_plan(&bytes), Err(PlanDecodeError::Leftover));
}

#[test]
fn r7_11_plan_bytes_that_do_not_decode() {
    let cases: Vec<Vec<u8>> = vec![
        vec![],
        vec![0],
        vec![0, 0],
        // One pack announced, none there.
        vec![1],
        // A pack cut short.
        vec![1, 4, 0, 0],
        // rotated is 2.
        vec![1, 4, 0, 0, 2, 1, 0, 0, 0],
        // A pack count that never ends.
        vec![
            0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        ],
        // A huge pack count.
        vec![0xFF, 0xFF, 0xFF, 0xFF, 0x0F],
        // x over 32 bits.
        vec![1, 4, 0xFF, 0xFF, 0xFF, 0xFF, 0x1F, 0, 0, 1, 0, 0, 0],
    ];
    for bytes in cases {
        assert_eq!(
            decode_round_plan(&bytes),
            Err(PlanDecodeError::Decode),
            "{bytes:?}"
        );
    }
}

#[test]
fn ban_list_bytes_are_a_list_of_kind_numbers() {
    assert_eq!(encode_ban_list(&[]), vec![0]);
    assert_eq!(encode_ban_list(&[3, 11]), vec![2, 3, 11]);
    assert_eq!(decode_ban_list(&[2, 3, 11]), Ok(vec![3, 11]));
    assert_eq!(decode_ban_list(&[0]), Ok(vec![]));
    // Not judged here: R8.29's checks are `sim`'s.
    assert_eq!(decode_ban_list(&[3, 5, 5, 200]), Ok(vec![5, 5, 200]));
}

#[test]
fn ban_list_errors() {
    assert_eq!(decode_ban_list(&[]), Err(PlanDecodeError::Decode));
    assert_eq!(decode_ban_list(&[2, 3]), Err(PlanDecodeError::Decode));
    assert_eq!(
        decode_ban_list(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]),
        Err(PlanDecodeError::Decode)
    );
    assert_eq!(decode_ban_list(&[1, 3, 0]), Err(PlanDecodeError::Leftover));
}

#[test]
fn plan_decode_errors_display_as_text() {
    assert!(!PlanDecodeError::Decode.to_string().is_empty());
    assert_ne!(
        PlanDecodeError::Decode.to_string(),
        PlanDecodeError::Leftover.to_string()
    );
}

fn any_pack() -> impl Strategy<Value = PlannedPack> {
    (
        any::<u8>(),
        any::<i32>(),
        any::<i32>(),
        any::<bool>(),
        any::<u32>(),
    )
        .prop_map(|(kind, x, y, rotated, id)| pack(kind, x, y, rotated, id))
}

fn any_tech() -> impl Strategy<Value = PlannedTech> {
    (any::<u8>(), any::<u8>()).prop_map(|(kind, tech)| PlannedTech { kind, tech })
}

proptest! {
    #[test]
    fn any_plan_round_trips(
        packs in proptest::collection::vec(any_pack(), 0..6),
        techs in proptest::collection::vec(any_tech(), 0..6),
        levels in proptest::collection::vec(any::<u32>(), 0..6),
        card in any::<(u8, u8, u8, u32)>(),
        drops in proptest::collection::vec((any_pack(), any::<u8>()), 0..4),
        moves in proptest::collection::vec(any_pack(), 0..4),
        sells in proptest::collection::vec(any::<u32>(), 0..4),
        beacon in proptest::collection::vec(any::<[i32; 6]>(), 0..3),
    ) {
        let point = |x: i32, y: i32| Vec2 { x: Fx::from_raw(x), y: Fx::from_raw(y) };
        let levels = levels.into_iter().map(UnitId).collect();
        let moves = moves
            .into_iter()
            .map(|pack| PlannedMove {
                first_unit_id: pack.first_unit_id,
                centre: pack.centre,
                rotated: pack.rotated,
            })
            .collect();
        let beacon = beacon
            .into_iter()
            .map(|p| PlannedBeacon {
                centre: point(p[0], p[1]),
                bend: point(p[2], p[3]),
                end: point(p[4], p[5]),
            })
            .collect();
        let plan = RoundPlan {
            packs,
            techs,
            levels,
            card: card.0,
            card_kind: card.1,
            card_tech: card.2,
            card_pack: UnitId(card.3),
            drops: drops
                .into_iter()
                .map(|(pack, level)| PlannedDrop { pack, level })
                .collect(),
            moves,
            sells: sells.into_iter().map(UnitId).collect(),
            beacon,
        };
        prop_assert_eq!(decode_round_plan(&encode_round_plan(&plan)), Ok(plan));
    }

    #[test]
    fn any_ban_list_round_trips(kinds in proptest::collection::vec(any::<u8>(), 0..20)) {
        prop_assert_eq!(decode_ban_list(&encode_ban_list(&kinds)), Ok(kinds));
    }

    /// CQ9: plan bytes come from the network; they never make a panic.
    #[test]
    fn random_plan_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..200)) {
        if let Ok(plan) = decode_round_plan(&bytes) {
            prop_assert_eq!(decode_round_plan(&encode_round_plan(&plan)), Ok(plan));
        }
        if let Ok(kinds) = decode_ban_list(&bytes) {
            prop_assert_eq!(decode_ban_list(&encode_ban_list(&kinds)), Ok(kinds));
        }
    }
}
