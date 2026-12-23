//! Budget 9 of SPECS.md section 9.3: "Any single message: 64 KiB (R7.2) ...
//! the decoder's limit; a round plan that buys no pack level is under 700
//! bytes with the five packs a host can allow and three drops, plus 16 for
//! each further pack or drop and 5 for each level bought".
//!
//! The largest round plan the rules allow is built here from the data
//! tables, accepted by the plan validation of R8.22, and encoded as section
//! 7.2 says. Without a pack level nothing longer is legal: a plan holds at
//! most 3 packs (R8.20), each tech at most its levels per kind it applies
//! to (R8.22 step 4), and one card with what it asks for (R8.22 step 0). A
//! plan's `levels` (R8.21) have no highest count, each adding at most 5
//! bytes, so the plan measured here buys none (Q371, open).
//!
//! The plan's `drops`, `moves`, `sells` and `beacon` (R20.8) are rejected
//! until the packages that build them, so a second test measures them as
//! bytes only: three drops, three moves, three sells and a beacon at their
//! longest.

use protocol::Nonce;
use protocol::envelope::MAX_MESSAGE_LEN;
use protocol::message::{Message, PhaseKind, Reveal, encode_message};
use protocol::plan::{decode_round_plan, encode_round_plan};
use sim::data::{layout, pack, rule_constants, techs_for};
use sim::rules::{MatchRules, new_match_with, validate_plan};
use sim::{
    Card, Fx, LayoutId, Offer, OfferedCard, PlacedPack, PlanFault, PlannedBeacon, PlannedDrop,
    PlannedMove, PlannedPack, PlannedTech, RoundPlan, Slot, Tech, TechFault, UnitId, UnitKind,
    Vec2, WallLayoutId,
};

/// Section 9.3, budget 9: "a round plan that buys no pack level is under
/// 700 bytes with the five packs a host can allow and three drops".
const PLAN_LIMIT: usize = 700;

/// Section 9.3, budget 9: "the fields of R20.8 add 7 bytes for the card and
/// its choices, 1 + 3 x 17 for three drops, 1 + 3 x 15 for three moves,
/// 1 + 3 x 4 for three sells and 1 + 30 for a beacon, 149 in all".
const CARD_FIELDS: usize = 7 + (1 + 3 * 17) + (1 + 3 * 15) + (1 + 3 * 4) + (1 + 30);

/// R6.19: the highest counter a unit of a bought pack may have.
const LAST_COUNTER: u32 = 0x7F_FFFF;

/// Every pair of a kind and a tech that applies to it (section 12.3), as a
/// plan names them: once for each level the tech has (R8.1), all of a
/// tech's levels together.
fn every_level_of_every_tech_of_every_kind() -> Vec<PlannedTech> {
    let mut all = Vec::new();
    for kind in UnitKind::ALL {
        for number in 1..=u8::try_from(Tech::COUNT).unwrap() {
            let tech = Tech::from_number(number).expect("the tech numbers run from 1 to 52");
            if techs_for(kind).contains(&tech) {
                for _ in 0..tech.levels() {
                    all.push(PlannedTech {
                        kind: kind as u8,
                        tech: number,
                    });
                }
            }
        }
    }
    all
}

/// The largest plan the rules allow, for the player of slot 1 of a duel, and
/// the match state that accepts it: as many packs as a round allows when the
/// host allows `packs_per_round` (section 4.4: 3 to start, 5 at most), in the
/// corner of the arena furthest from its origin, with the highest unit IDs
/// there are; every level of every tech of every kind; and a card that
/// asks for a pack (Drill, the only card of the offer), whose ID is as long
/// as the others. The player has saved the gold for it.
fn largest_plan(packs_per_round: u32) -> (sim::MatchState, Slot, RoundPlan) {
    let slot = Slot(1);
    let kind = UnitKind::Chaff;
    let row = pack(kind);
    let zone = layout(LayoutId::Duel).seats[1].deploy_zone;
    let first_counter = LAST_COUNTER + 1 - packs_per_round * row.size;
    // The pack of an earlier round the card names, in the zone's near
    // corner.
    let drilled = UnitId((u32::from(slot.0) << 24) | (first_counter - row.size));

    let rules = MatchRules {
        packs_per_round,
        ..MatchRules::standard()
    };
    let mut state = new_match_with(LayoutId::Duel, WallLayoutId::NONE, rules);
    state.round = 2;
    state.offer = Some(Offer {
        cards: vec![OfferedCard {
            card: Card::Drill,
            kind: None,
        }],
        wild_kinds: Vec::new(),
    });
    let player = state.player_mut(slot).expect("a duel has slot 1");
    player.gold = 1_000_000;
    player.next_unit_counter = first_counter;
    player.packs.push(PlacedPack::new(
        kind,
        Vec2 {
            x: zone.min.x + row.width.div_int(2) + Fx::from_int(1),
            y: zone.min.y + row.height.div_int(2) + Fx::from_int(1),
        },
        false,
        drilled,
        1,
    ));

    // The packs stand one above the other against the zone's far corner,
    // a whole arena unit apart.
    let step = row.height + Fx::from_int(1);
    let mut centre = Vec2 {
        x: zone.max.x - row.width.div_int(2) - Fx::from_int(1),
        y: zone.max.y - row.height.div_int(2) - Fx::from_int(1),
    };
    let mut packs = Vec::new();
    for n in 0..packs_per_round {
        packs.push(PlannedPack {
            kind: kind as u8,
            centre,
            rotated: false,
            first_unit_id: UnitId((u32::from(slot.0) << 24) | (first_counter + n * row.size)),
        });
        centre.y -= step;
    }
    let plan = RoundPlan {
        packs,
        techs: every_level_of_every_tech_of_every_kind(),
        levels: Vec::new(),
        card: 1,
        card_pack: drilled,
        ..RoundPlan::default()
    };
    (state, slot, plan)
}

/// The far corner of everything a coordinate can be: 5 bytes on the wire.
const FAR: Vec2 = Vec2 {
    x: Fx::from_raw(i32::MIN),
    y: Fx::from_raw(i32::MAX),
};

/// The highest unit ID there is (R6.19): slot 7 and the last counter.
const LAST_ID: UnitId = UnitId((7 << 24) | LAST_COUNTER);

/// Section 9.3, budget 9 (R20.8): the fields the cards add to a plan are at
/// most 149 bytes with three drops, three moves, three sells and a beacon,
/// and an empty plan is 11 bytes.
#[test]
fn budget_9_the_card_fields_of_a_plan_add_at_most_149_bytes() {
    assert_eq!(CARD_FIELDS, 149);
    let empty = encode_round_plan(&RoundPlan::default());
    assert_eq!(empty.len(), 11);

    let drop = PlannedDrop {
        pack: PlannedPack {
            kind: 255,
            centre: FAR,
            rotated: true,
            first_unit_id: LAST_ID,
        },
        level: 255,
    };
    let moved = PlannedMove {
        first_unit_id: LAST_ID,
        centre: FAR,
        rotated: true,
    };
    let plan = RoundPlan {
        card: 255,
        card_kind: 254,
        card_tech: 254,
        card_pack: LAST_ID,
        drops: vec![drop; 3],
        moves: vec![moved; 3],
        sells: vec![LAST_ID; 3],
        beacon: vec![PlannedBeacon {
            centre: FAR,
            bend: FAR,
            end: FAR,
        }],
        ..RoundPlan::default()
    };
    let bytes = encode_round_plan(&plan);
    assert_eq!(decode_round_plan(&bytes), Ok(plan));
    // The three lists of R8.21 are a count byte each; the rest is what the
    // cards add, each entry at its longest.
    assert_eq!(bytes.len(), 3 + CARD_FIELDS);
}

#[test]
fn budget_9_the_largest_round_plan_the_rules_allow_is_under_700_bytes() {
    let (state, slot, plan) = largest_plan(rule_constants().packs_per_round);
    assert_eq!(plan.packs.len(), 3, "R8.20: at most 3 packs per round");
    assert!(
        validate_plan(&state, slot, &plan).is_ok(),
        "the plan is legal: {:?}",
        validate_plan(&state, slot, &plan)
    );

    // 103 pairs of a kind and a tech, 58 of them with three levels: the 219
    // purchases of section 9.3, the Summoner's eight techs among them.
    assert_eq!(plan.techs.len(), 103 + 2 * 58);
    assert_eq!(plan.techs.len(), 219);

    // Nothing can be added to it: a fourth pack and one more level of a tech
    // are both refused, and the plan already holds every level of every tech
    // of every kind.
    let mut one_pack_more = plan.clone();
    let mut fourth = plan.packs[2];
    fourth.centre.y -= Fx::from_int(200);
    fourth.first_unit_id = UnitId(1 << 24 | 1);
    one_pack_more.packs.insert(0, fourth);
    assert_eq!(
        validate_plan(&state, slot, &one_pack_more).map_err(|error| error.fault),
        Err(PlanFault::PackCount)
    );
    let mut one_tech_more = plan.clone();
    one_tech_more.techs.push(plan.techs[0]);
    assert_eq!(
        validate_plan(&state, slot, &one_tech_more).map_err(|error| error.fault),
        Err(PlanFault::Tech(TechFault::AlreadyOwned))
    );

    let bytes = encode_round_plan(&plan);
    assert_eq!(decode_round_plan(&bytes), Ok(plan.clone()));
    println!(
        "budget 9: the largest legal round plan ({} packs, {} techs) is {} bytes",
        plan.packs.len(),
        plan.techs.len(),
        bytes.len()
    );
    assert!(
        bytes.len() < PLAN_LIMIT,
        "budget 9: the largest legal round plan is {} bytes; it must be under {PLAN_LIMIT}",
        bytes.len()
    );

    // Whatever the positions and IDs, no plan of that many entries is
    // longer than this: a count of one byte for the packs and of two for
    // the techs, which are 128 or more; a pack of a kind byte, two
    // coordinates of at most 5 bytes each, a yes/no byte and an ID of at
    // most 4 bytes (R6.19: the slot, at most 7, is its top 8 bits, so an ID
    // is below 2^27 and its varint has no fifth byte); a tech of two bytes;
    // a count of one byte for the levels, of which there are none; and the
    // fields of R20.8 at their longest.
    assert!(UnitId((7 << 24) | 0xFF_FFFF).0 < 1 << 28);
    let longest =
        1 + plan.packs.len() * (1 + 5 + 5 + 1 + 4) + 2 + plan.techs.len() * 2 + 1 + CARD_FIELDS;
    assert!(bytes.len() <= longest);
    assert!(
        longest < PLAN_LIMIT,
        "budget 9: a plan of {} packs and {} techs can be {longest} bytes",
        plan.packs.len(),
        plan.techs.len()
    );

    // Section 9.3: with the five packs a host can allow (section 4.4), the
    // largest plan is built, accepted and encoded as well. No plan of five
    // packs and 219 techs is longer than 5 x 16 + 219 x 2 + 4 = 522 bytes,
    // the three counts and the count of its `levels` included, before the
    // fields of R20.8, whose 149 bytes make it at most 671.
    let (state, slot, five) = largest_plan(5);
    assert_eq!((five.packs.len(), five.techs.len()), (5, 219));
    assert!(
        validate_plan(&state, slot, &five).is_ok(),
        "the plan of five packs is legal: {:?}",
        validate_plan(&state, slot, &five)
    );
    let mut sixth_pack = five.clone();
    let mut sixth = five.packs[4];
    sixth.centre.y -= Fx::from_int(200);
    sixth.first_unit_id = UnitId(1 << 24 | 1);
    sixth_pack.packs.insert(0, sixth);
    assert_eq!(
        validate_plan(&state, slot, &sixth_pack).map_err(|error| error.fault),
        Err(PlanFault::PackCount)
    );
    let five_bytes = encode_round_plan(&five);
    assert_eq!(decode_round_plan(&five_bytes), Ok(five.clone()));
    println!(
        "budget 9: the largest legal round plan with five packs allowed is {} bytes",
        five_bytes.len()
    );
    let without_card_fields = 1 + 5 * (1 + 5 + 5 + 1 + 4) + 2 + five.techs.len() * 2 + 1;
    assert_eq!(without_card_fields, 522);
    let with_five_packs = without_card_fields + CARD_FIELDS;
    assert_eq!(with_five_packs, 671);
    assert!(five_bytes.len() <= with_five_packs);
    // This one is 528 bytes: 517 for its packs and techs, and 11 for the
    // card, its pack's ID and the four empty lists; two packs of 15 bytes
    // more than the plan of three above.
    assert_eq!(five_bytes.len(), 517 + 11);
    assert_eq!(five_bytes.len(), bytes.len() + 2 * 15);
    assert!(five_bytes.len() < PLAN_LIMIT);
    assert!(with_five_packs < PLAN_LIMIT);

    // The message that carries it (section 7.2) is far inside the decoder's
    // limit.
    let reveal = encode_message(&Message::Reveal(Reveal {
        from: slot.0,
        round: u32::MAX,
        attempt: 0,
        phase: PhaseKind::Build,
        nonce: Nonce([0xFF; 32]),
        plan: bytes,
    }));
    println!(
        "budget 9: the Reveal that carries it is {} bytes of at most {MAX_MESSAGE_LEN}",
        reveal.len()
    );
    assert!(reveal.len() <= MAX_MESSAGE_LEN);
}
