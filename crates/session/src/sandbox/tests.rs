//! Tests of the sandbox's board, edits, battle, tries and numbers, from
//! SPECS.md section 23: the acceptance criteria AC157 to AC159, AC162,
//! AC163, AC165, AC166, AC170 and AC171, as far as they can be held without
//! a screen, and the rules behind them.

use sim::data::{Card, Tech, UnitKind, card_row, layout, pack};
use sim::rules::situation::Situation;
use sim::state::create_battle;
use sim::{
    BeaconFault, Fx, LayoutId, MatchRules, OwnedTech, PlannedBeacon, UnitId, Vec2, WallLayoutId,
};

use super::board::{deploy_zone, half_turned};
use super::value::{alive_values, carries};
use super::{
    Applied, BeaconChange, Board, BoardCard, BoardFault, Change, Edit, EditRefusal, FightRefusal,
    HIGHEST_SEED, Measure, PackKey, Phase, Placement, RowKey, Sandbox, SandboxConfig, SideId,
    Speed, Split, TRIES_KEPT, TryResult, WhatChanged, acts_in_the_sandbox, side_value, value_rows,
};
use crate::RandomSource;
use crate::support::{Seeded, digest_of};

use SideId::{Enemy, Yours};

/// A sandbox of a new board.
fn sandbox() -> Sandbox {
    Sandbox::new(SandboxConfig {
        game_version: "0.0.0-test".to_string(),
        corrupt_tick: None,
    })
}

/// Makes `edit`, which the test expects to be made.
fn ok(sandbox: &mut Sandbox, edit: Edit) -> Applied {
    match sandbox.edit(&edit, &mut Seeded(7)) {
        Ok(applied) => applied,
        Err(refusal) => panic!("{edit:?} was refused: {refusal:?}"),
    }
}

/// The refusal of `edit`, which the test expects to be refused; the board
/// stays as it was.
fn refused(sandbox: &mut Sandbox, edit: Edit) -> EditRefusal {
    let before = sandbox.board().clone();
    match sandbox.edit(&edit, &mut Seeded(7)) {
        Ok(_) => panic!("{edit:?} was made"),
        Err(refusal) => {
            assert_eq!(sandbox.board(), &before, "a refused edit changes nothing");
            refusal
        }
    }
}

/// Adds a pack of `kind` at level 1 to `side`; returns its key.
fn add(sandbox: &mut Sandbox, side: SideId, kind: UnitKind) -> PackKey {
    let applied = ok(
        sandbox,
        Edit::AddPack {
            side,
            kind,
            level: 1,
        },
    );
    match applied.added.as_slice() {
        [key] => *key,
        other => panic!("one pack was added, not {other:?}"),
    }
}

/// Adds `tech`, or its next level, for `kind` on `side`.
fn tech(sandbox: &mut Sandbox, side: SideId, kind: UnitKind, tech: Tech) {
    ok(sandbox, Edit::AddTechLevel { side, kind, tech });
}

/// Adds `card`, which asks for nothing, to `side`.
fn card(sandbox: &mut Sandbox, side: SideId, card: Card) {
    let edit = Edit::AddCard {
        side,
        card,
        kind: None,
        tech: None,
    };
    ok(sandbox, edit);
}

/// Fights and skips to the end; the Result is open after it.
fn fight_to_the_end(sandbox: &mut Sandbox) {
    assert_eq!(sandbox.fight(), Ok(()));
    skip_to_the_end(sandbox);
}

/// Skips the running battle to its end.
fn skip_to_the_end(sandbox: &mut Sandbox) {
    while sandbox.skip_tick() {}
    assert_eq!(sandbox.phase(), Phase::Result);
}

/// The point (x, y) in whole world units.
fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// A sandbox with a small army on each side: Strikers against Chaff.
fn small_fight() -> Sandbox {
    let mut sandbox = sandbox();
    add(&mut sandbox, Yours, UnitKind::Striker);
    add(&mut sandbox, Enemy, UnitKind::Chaff);
    sandbox
}

/// The five wall layouts of a duel, and none.
fn every_walls() -> Vec<WallLayoutId> {
    let mut walls = vec![WallLayoutId::NONE];
    walls.extend_from_slice(layout(LayoutId::Duel).walls_allowed);
    walls
}

/// R23.1: "a new board has no packs, techs or cards, no walls, no beacon,
/// and seed 1", and it is a board.
#[test]
fn r23_1_a_new_board_is_empty_with_seed_1() {
    let board = Board::new();
    assert_eq!(board.seed, 1);
    assert_eq!(board.walls, WallLayoutId::NONE);
    for side in SideId::BOTH {
        let army = board.side(side);
        assert!(army.packs.is_empty() && army.techs.is_empty() && army.cards.is_empty());
        assert_eq!(army.beacon, None);
    }
    assert_eq!(board.check(), Ok(()));
    assert_eq!(layout(LayoutId::Duel).walls_allowed.len(), 5);
}

/// R23.7, "Add a pack": it stands at the free spot nearest the centre of
/// its side's deploy zone, turned as R8.25 says for that side's seat, and
/// the next one keeps the margin from it.
#[test]
fn r23_7_a_pack_is_added_at_the_free_spot_nearest_the_zones_centre() {
    let mut sandbox = sandbox();
    let first = add(&mut sandbox, Yours, UnitKind::Striker);
    let enemy = add(&mut sandbox, Enemy, UnitKind::Striker);
    let (side, placed) = sandbox
        .board()
        .pack(first)
        .expect("the pack is on the board");
    assert_eq!(side, Yours);
    assert_eq!(placed.centre, point(500, 1750));
    assert!(placed.rotated, "a duel's seats look along x (A90)");
    assert_eq!(placed.level, 1);
    let (side, placed) = sandbox
        .board()
        .pack(enemy)
        .expect("the pack is on the board");
    assert_eq!(side, Enemy);
    assert_eq!(placed.centre, point(1500, 1750));
    let second = add(&mut sandbox, Yours, UnitKind::Striker);
    let boxes: Vec<_> = [first, second]
        .into_iter()
        .filter_map(|key| sandbox.board().pack(key))
        .map(|(_, placed)| placed.pack_box())
        .collect();
    let apart = (boxes[0].min.x - boxes[1].max.x)
        .max(boxes[1].min.x - boxes[0].max.x)
        .max(boxes[0].min.y - boxes[1].max.y)
        .max(boxes[1].min.y - boxes[0].max.y);
    assert!(apart >= Fx::from_int(20), "the margin of Q322: {apart:?}");
}

/// R23.4: a board holds at most 2,000 units, a pack's level is 1 to 9, and
/// a side holds a card once, a template once for each kind.
#[test]
fn r23_4_the_limits_that_stay() {
    let mut sandbox = sandbox();
    // 111 packs of 18 Chaff are 1,998 units; one more is over.
    let size = pack(UnitKind::Chaff).size;
    let most = 2_000 / size;
    for at in 0..most {
        let side = if at % 2 == 0 { Yours } else { Enemy };
        add(&mut sandbox, side, UnitKind::Chaff);
    }
    assert_eq!(sandbox.board().units(), most * size);
    let over = Edit::AddPack {
        side: Yours,
        kind: UnitKind::Chaff,
        level: 1,
    };
    assert_eq!(refused(&mut sandbox, over), EditRefusal::TooManyUnits);
    // Mirroring the larger half would be over too.
    ok(&mut sandbox, Edit::ClearSide(Enemy));
    add(&mut sandbox, Enemy, UnitKind::Sentinel);
    let keys: Vec<PackKey> = sandbox
        .board()
        .side(Yours)
        .packs
        .iter()
        .map(|p| p.key)
        .collect();
    assert_eq!(
        refused(&mut sandbox, Edit::Duplicate(keys.clone())),
        EditRefusal::TooManyUnits
    );
    ok(&mut sandbox, Edit::SetLevel(keys.clone(), 9));
    assert!(
        sandbox
            .board()
            .side(Yours)
            .packs
            .iter()
            .all(|p| p.level == 9)
    );
    assert_eq!(
        refused(&mut sandbox, Edit::SetLevel(keys.clone(), 10)),
        EditRefusal::NotValid
    );
    assert_eq!(
        refused(&mut sandbox, Edit::SetLevel(keys, 0)),
        EditRefusal::NotValid
    );
    card(&mut sandbox, Yours, Card::LastStand);
    let again = Edit::AddCard {
        side: Yours,
        card: Card::LastStand,
        kind: None,
        tech: None,
    };
    assert_eq!(refused(&mut sandbox, again), EditRefusal::CardHeld);
    let reinforced = |kind| Edit::AddCard {
        side: Yours,
        card: Card::Reinforced,
        kind: Some(kind),
        tech: None,
    };
    ok(&mut sandbox, reinforced(UnitKind::Chaff));
    ok(&mut sandbox, reinforced(UnitKind::Ranger));
    assert_eq!(
        refused(&mut sandbox, reinforced(UnitKind::Chaff)),
        EditRefusal::CardHeld
    );
    let without_kind = Edit::AddCard {
        side: Yours,
        card: Card::Reinforced,
        kind: None,
        tech: None,
    };
    assert_eq!(refused(&mut sandbox, without_kind), EditRefusal::NotValid);
}

/// R23.4: "a kind owns only the techs section 12.3 lists for it and the
/// one Cross-Training gives it, each up to its highest level"; R23.7: a
/// level taken away is the last entry of that tech.
#[test]
fn r23_4_a_kind_owns_its_own_techs_up_to_their_highest_level() {
    let mut sandbox = sandbox();
    let (ranger, pierce, range) = (UnitKind::Ranger, Tech::Pierce, Tech::RangeBoost);
    tech(&mut sandbox, Yours, ranger, range);
    tech(&mut sandbox, Yours, ranger, pierce);
    tech(&mut sandbox, Yours, ranger, range);
    tech(&mut sandbox, Yours, ranger, range);
    let add = |tech| Edit::AddTechLevel {
        side: Yours,
        kind: ranger,
        tech,
    };
    assert_eq!(refused(&mut sandbox, add(range)), EditRefusal::NotValid);
    assert_eq!(refused(&mut sandbox, add(pierce)), EditRefusal::NotValid);
    assert_eq!(
        refused(&mut sandbox, add(Tech::Scavenge)),
        EditRefusal::NotValid
    );
    assert_eq!(sandbox.board().side(Yours).tech_level(ranger, range), 3);
    let remove_level = Edit::RemoveTechLevel {
        side: Yours,
        kind: ranger,
        tech: range,
    };
    ok(&mut sandbox, remove_level);
    let owned = |tech| OwnedTech { kind: ranger, tech };
    assert_eq!(
        sandbox.board().side(Yours).techs,
        [owned(range), owned(pierce), owned(range)]
    );
    let remove = Edit::RemoveTech {
        side: Yours,
        kind: ranger,
        tech: range,
    };
    ok(&mut sandbox, remove.clone());
    assert_eq!(sandbox.board().side(Yours).techs, [owned(pierce)]);
    assert_eq!(refused(&mut sandbox, remove), EditRefusal::NotValid);
    assert!(sandbox.board().side(Enemy).techs.is_empty());
}

/// R23.7: Duplicate, Place, Remove and Switch side, and R23.8: a move onto
/// a spot that is not valid changes nothing.
#[test]
fn r23_7_packs_are_duplicated_moved_removed_and_switched() {
    let mut sandbox = sandbox();
    let first = add(&mut sandbox, Yours, UnitKind::Ranger);
    ok(&mut sandbox, Edit::SetLevel(vec![first], 3));
    let copies = ok(&mut sandbox, Edit::Duplicate(vec![first])).added;
    let [copy] = copies.as_slice() else {
        panic!("one copy, not {copies:?}");
    };
    let (_, original) = sandbox.board().pack(first).expect("still there");
    let (side, copied) = sandbox.board().pack(*copy).expect("the copy");
    assert_eq!(side, Yours);
    assert_eq!(
        (copied.kind, copied.level, copied.rotated),
        (original.kind, 3, original.rotated)
    );
    assert_ne!(copied.centre, original.centre);
    // A move within the zone is made; one over the middle line is not.
    let to = |x, y| {
        Edit::Place(vec![Placement {
            pack: first,
            centre: point(x, y),
            rotated: false,
        }])
    };
    ok(&mut sandbox, to(300, 400));
    let (_, moved) = sandbox.board().pack(first).expect("still there");
    assert_eq!((moved.centre, moved.rotated), (point(300, 400), false));
    assert_eq!(refused(&mut sandbox, to(1000, 400)), EditRefusal::NotValid);
    assert_eq!(refused(&mut sandbox, to(1500, 400)), EditRefusal::NotValid);
    // Onto the copy: not valid either.
    let onto = sandbox.board().pack(*copy).expect("the copy").1.centre;
    let onto_copy = Edit::Place(vec![Placement {
        pack: first,
        centre: onto,
        rotated: false,
    }]);
    assert_eq!(refused(&mut sandbox, onto_copy), EditRefusal::NotValid);
    // Switch side: by the half turn, with its level and rotation.
    ok(&mut sandbox, Edit::SwitchSide(vec![first]));
    let (side, switched) = sandbox.board().pack(first).expect("still there");
    assert_eq!(side, Enemy);
    assert_eq!(switched.centre, point(1700, 3100));
    assert_eq!((switched.level, switched.rotated), (3, false));
    // A pack that cannot stand at its half-turned place takes the free
    // spot nearest it (P82.8).
    let blocker = add(&mut sandbox, Yours, UnitKind::Sentinel);
    let place = Edit::Place(vec![Placement {
        pack: blocker,
        centre: point(300, 400),
        rotated: false,
    }]);
    ok(&mut sandbox, place);
    ok(&mut sandbox, Edit::SwitchSide(vec![first]));
    let (side, back) = sandbox.board().pack(first).expect("still there");
    assert_eq!(side, Yours);
    assert_ne!(back.centre, point(300, 400));
    assert_eq!(sandbox.board().check(), Ok(()));
    // Remove takes the packs; a key that names none refuses the whole edit.
    assert_eq!(
        refused(&mut sandbox, Edit::Remove(vec![first, PackKey(999)])),
        EditRefusal::NotValid
    );
    ok(&mut sandbox, Edit::Remove(vec![first, *copy]));
    assert_eq!(sandbox.board().pack(first), None);
    assert_eq!(sandbox.board().side(Yours).packs.len(), 1);
}

/// R23.9: Undo takes back the latest edit and Redo makes it again; a new
/// edit empties what Redo holds; an edit that changes nothing is no step
/// (P82.7); both reach over battles.
#[test]
fn r23_9_undo_and_redo_reach_back_to_where_the_board_was_opened() {
    let mut sandbox = small_fight();
    let opened = Board::new();
    assert!(!sandbox.can_redo());
    let with_two = sandbox.board().clone();
    ok(&mut sandbox, Edit::SetSeed(5));
    let with_seed = sandbox.board().clone();
    // The same seed again: made, and no step.
    ok(&mut sandbox, Edit::SetSeed(5));
    fight_to_the_end(&mut sandbox);
    assert!(sandbox.undo());
    assert_eq!(sandbox.phase(), Phase::Setup);
    assert_eq!(sandbox.board(), &with_two);
    assert!(sandbox.redo());
    assert_eq!(sandbox.board(), &with_seed);
    assert!(!sandbox.redo());
    assert!(sandbox.undo() && sandbox.undo() && sandbox.undo());
    assert_eq!(sandbox.board(), &opened);
    assert!(!sandbox.undo(), "nothing before the board was opened");
    assert!(sandbox.redo());
    card(&mut sandbox, Yours, Card::LastStand);
    assert!(!sandbox.can_redo(), "a new edit empties what Redo holds");
    assert_eq!(sandbox.tries().len(), 1, "Undo removes no try");
}

/// One random edit, drawn from `random`, for the board of `sandbox`.
fn random_edit(sandbox: &Sandbox, random: &mut Seeded) -> Edit {
    let mut bytes = [0u8; 8];
    random.fill(&mut bytes);
    let pick = |n: usize, byte: u8| usize::from(byte) % n.max(1);
    let side = if bytes[1] % 2 == 0 { Yours } else { Enemy };
    let kind = UnitKind::ALL[pick(UnitKind::COUNT, bytes[2])];
    let a_tech = Tech::ALL[pick(Tech::COUNT, bytes[3])];
    let a_card = Card::ALL[pick(Card::COUNT, bytes[4])];
    let army = sandbox.board().side(side);
    let keys: Vec<PackKey> = army
        .packs
        .iter()
        .filter(|placed| placed.key.0 % 3 != u32::from(bytes[5] % 3))
        .map(|placed| placed.key)
        .collect();
    let zone = deploy_zone(side);
    let spot = point(
        zone.min.x.floor() + i32::from(bytes[6]) * 4,
        i32::from(bytes[7]) * 13 + 40,
    );
    match bytes[0] % 24 {
        0..=3 => Edit::AddPack {
            side,
            kind,
            level: bytes[3] % 11,
        },
        4 => Edit::Duplicate(keys),
        5 | 6 => Edit::Place(
            keys.first()
                .map(|&pack| Placement {
                    pack,
                    centre: spot,
                    rotated: bytes[3] % 2 == 0,
                })
                .into_iter()
                .collect(),
        ),
        7 => Edit::Remove(keys),
        8 => Edit::SetLevel(keys, bytes[3] % 11),
        9 | 10 => Edit::AddTechLevel {
            side,
            kind,
            tech: *sim::data::techs_for(kind)
                .get(pick(8, bytes[3]))
                .unwrap_or(&a_tech),
        },
        11 => Edit::RemoveTechLevel {
            side,
            kind,
            tech: a_tech,
        },
        12 => army
            .techs
            .first()
            .map_or(Edit::Arrange, |owned| Edit::RemoveTech {
                side,
                kind: owned.kind,
                tech: owned.tech,
            }),
        13 => Edit::SwitchSide(keys),
        14 | 15 => Edit::AddCard {
            side,
            card: if bytes[5] % 4 == 0 {
                Card::CommandBeacon
            } else {
                a_card
            },
            kind: (bytes[6] % 3 != 0).then_some(kind),
            tech: (bytes[7] % 2 == 0).then_some(Tech::ArmourBoost),
        },
        16 => army
            .cards
            .first()
            .map_or(Edit::SwapArmies, |held| Edit::DropCard {
                side,
                card: held.card,
                kind: held.kind,
            }),
        17 => Edit::DrawBeacon {
            side,
            beacon: PlannedBeacon {
                centre: spot,
                bend: point(i32::from(bytes[3]) * 7, i32::from(bytes[4]) * 13),
                end: point(i32::from(bytes[5]) * 7, i32::from(bytes[2]) * 13),
            },
        },
        18 => Edit::Mirror(side),
        19 => Edit::SwapArmies,
        20 => Edit::Arrange,
        21 => Edit::SetWalls(WallLayoutId(bytes[3] % 7)),
        22 => Edit::RandomSeed,
        _ => Edit::ClearSide(side),
    }
}

/// AC157: "each edit of R23.7, followed by Undo, gives back the board as
/// it was, and by Redo the board after it; a sequence of 200 random edits
/// never leaves a board that `sim` refuses as a situation or that breaks
/// R23.4."
#[test]
fn ac157_random_edits_leave_a_board_and_undo_retraces_them() {
    for seed in [1, 2, 3] {
        let mut random = Seeded(seed);
        let mut sandbox = sandbox();
        let mut made = 0;
        let mut sorts = std::collections::HashSet::new();
        for _ in 0..200 {
            let edit = random_edit(&sandbox, &mut random);
            let before = sandbox.board().clone();
            let result = sandbox.edit(&edit, &mut random);
            let after = sandbox.board().clone();
            assert_eq!(after.check(), Ok(()), "after {edit:?}");
            let state =
                after
                    .situation()
                    .start(LayoutId::Duel, after.walls, MatchRules::standard());
            assert!(state.is_ok(), "sim refuses the board after {edit:?}");
            if result.is_err() || after == before {
                assert_eq!(after, before, "a refused edit changes nothing: {edit:?}");
                continue;
            }
            made += 1;
            sorts.insert(std::mem::discriminant(&edit));
            assert!(sandbox.undo());
            assert_eq!(sandbox.board(), &before, "Undo after {edit:?}");
            assert!(sandbox.redo());
            assert_eq!(sandbox.board(), &after, "Redo after {edit:?}");
        }
        assert!(
            made >= 60,
            "only {made} of 200 edits were made with seed {seed}"
        );
        assert!(
            sorts.len() >= 12,
            "only {} sorts of edit were made",
            sorts.len()
        );
    }
}

/// An army that uses the whole depth of its zone, with a beacon.
fn spread_army(sandbox: &mut Sandbox, side: SideId) {
    for kind in [
        UnitKind::Sentinel,
        UnitKind::Chaff,
        UnitKind::Ranger,
        UnitKind::Artillery,
        UnitKind::Chaff,
        UnitKind::Striker,
    ] {
        add(sandbox, side, kind);
    }
    tech(sandbox, side, UnitKind::Ranger, Tech::Pierce);
    card(sandbox, side, Card::CommandBeacon);
}

/// AC158: "for every wall layout, a mirrored and a swapped army stand
/// validly (R23.6), and mirroring twice from the same side gives the same
/// board; a beacon goes with its army."
#[test]
fn ac158_mirrored_and_swapped_armies_stand_validly_on_every_wall_layout() {
    for walls in every_walls() {
        let mut sandbox = sandbox();
        spread_army(&mut sandbox, Yours);
        ok(&mut sandbox, Edit::SetWalls(walls));
        ok(&mut sandbox, Edit::Arrange);
        // A beacon from the first pack, where the walls allow one.
        let centre = sandbox.board().side(Yours).packs[0].centre;
        let beacon = PlannedBeacon {
            centre,
            bend: point(centre.x.floor(), 60),
            end: point(1900, 60),
        };
        let drawn = sandbox
            .edit(
                &Edit::DrawBeacon {
                    side: Yours,
                    beacon,
                },
                &mut Seeded(1),
            )
            .is_ok();
        let yours = sandbox.board().side(Yours).clone();
        ok(&mut sandbox, Edit::Mirror(Yours));
        let mirrored = sandbox.board().clone();
        assert_eq!(mirrored.check(), Ok(()), "walls {walls:?}");
        let enemy = mirrored.side(Enemy);
        assert_eq!(enemy.packs.len(), yours.packs.len());
        for (copy, original) in enemy.packs.iter().zip(&yours.packs) {
            assert_eq!(copy.centre, half_turned(original.centre));
            assert_eq!(
                (copy.kind, copy.level, copy.rotated),
                (original.kind, original.level, original.rotated)
            );
        }
        assert_eq!((&enemy.techs, &enemy.cards), (&yours.techs, &yours.cards));
        assert_eq!(enemy.beacon.is_some(), drawn, "a beacon goes with its army");
        if let (Some(copy), Some(original)) = (enemy.beacon, yours.beacon) {
            assert_eq!(copy.centre, half_turned(original.centre));
            assert_eq!(copy.bend, half_turned(original.bend));
            assert_eq!(copy.end, half_turned(original.end));
        }
        assert_eq!(mirrored.side(Yours), &yours, "the side mirrored stays");
        // Twice from the same side: the same board.
        sandbox
            .edit(&Edit::Mirror(Yours), &mut Seeded(1))
            .expect("mirroring again is made");
        assert!(sandbox.board().same_as(&mirrored), "walls {walls:?}");
        // Swapped: each army is where the other stood, by the half turn.
        ok(&mut sandbox, Edit::ClearSide(Enemy));
        add(&mut sandbox, Enemy, UnitKind::Bruiser);
        let before = sandbox.board().clone();
        ok(&mut sandbox, Edit::SwapArmies);
        let swapped = sandbox.board().clone();
        assert_eq!(swapped.check(), Ok(()), "walls {walls:?}");
        assert_eq!(
            swapped.side(Enemy).packs.len(),
            before.side(Yours).packs.len()
        );
        assert_eq!(swapped.side(Yours).packs.len(), 1);
        assert_eq!(swapped.side(Enemy).beacon.is_some(), drawn);
        assert_eq!(swapped.side(Enemy).techs, before.side(Yours).techs);
        ok(&mut sandbox, Edit::SwapArmies);
        assert_eq!(
            sandbox.board(),
            &before,
            "swapping twice gives the board back"
        );
    }
}

/// R23.10: "side 0 first, then side 1; a side's packs by kind in the order
/// of section 12.1 ... each is turned wide and stands with its centre at
/// its kind's row depth ... so frontline kinds stand in front, longer
/// ranges behind them, and the same armies are always arranged alike."
#[test]
fn r23_10_arrange_for_me_puts_frontline_kinds_in_front() {
    let mut sandbox = sandbox();
    for side in SideId::BOTH {
        for kind in [
            UnitKind::Artillery,
            UnitKind::Chaff,
            UnitKind::Ranger,
            UnitKind::Sentinel,
            UnitKind::Chaff,
        ] {
            add(&mut sandbox, side, kind);
        }
    }
    ok(&mut sandbox, Edit::Arrange);
    let arranged = sandbox.board().clone();
    assert_eq!(arranged.check(), Ok(()));
    // Depth is the distance from x = 1,000, the front edge of both zones.
    let depth_of = |side: SideId, kind: UnitKind| {
        let army = arranged.side(side);
        let placed = army.packs.iter().find(|placed| placed.kind == kind);
        let x = placed.expect("the kind is fielded").centre.x.floor();
        (x - 1000).abs()
    };
    for side in SideId::BOTH {
        // Section 12.15: Chaff at 40, a Sentinel at 110.
        assert_eq!(depth_of(side, UnitKind::Chaff), 40);
        assert_eq!(depth_of(side, UnitKind::Sentinel), 110);
        assert!(depth_of(side, UnitKind::Ranger) > depth_of(side, UnitKind::Sentinel));
        assert!(depth_of(side, UnitKind::Artillery) > depth_of(side, UnitKind::Ranger));
        // Wide: the longer side of the box lies along y, across the zone.
        for placed in &arranged.side(side).packs {
            let covered = placed.pack_box();
            let (across, deep) = (covered.max.y - covered.min.y, covered.max.x - covered.min.x);
            assert!(across >= deep, "{placed:?} is not wide");
        }
        // The first pack of a row stands at the middle of the zone across,
        // and the second beside it at the nearest whole position that
        // leaves 10 between them (R19.11).
        let chaff: Vec<_> = arranged
            .side(side)
            .packs
            .iter()
            .filter(|placed| placed.kind == UnitKind::Chaff)
            .map(|placed| placed.pack_box())
            .collect();
        assert_eq!(chaff[0].min.y + chaff[0].max.y, Fx::from_int(3500));
        let gap = chaff[0].min.y - chaff[1].max.y;
        assert!(Fx::from_int(10) <= gap && gap < Fx::from_int(11), "{gap:?}");
    }
    // The order the packs were added in is kept.
    let kinds = |board: &Board| -> Vec<UnitKind> {
        board
            .side(Yours)
            .packs
            .iter()
            .map(|placed| placed.kind)
            .collect()
    };
    assert_eq!(kinds(&arranged)[0], UnitKind::Artillery);
    // Arranged again, and from another starting place: the same board.
    ok(&mut sandbox, Edit::Arrange);
    assert_eq!(sandbox.board(), &arranged);
    let first = arranged.side(Yours).packs[0].key;
    let away = Edit::Place(vec![Placement {
        pack: first,
        centre: point(200, 3000),
        rotated: false,
    }]);
    ok(&mut sandbox, away);
    ok(&mut sandbox, Edit::Arrange);
    assert_eq!(sandbox.board(), &arranged);
}

/// R23.7, "Choose the walls": a pack in the way of the new walls moves to
/// the free spot nearest where it stood, and the board stays one.
#[test]
fn r23_7_new_walls_move_the_packs_in_their_way() {
    for walls in layout(LayoutId::Duel).walls_allowed {
        let blocked = super::board::blocked_rects(*walls);
        let mut sandbox = sandbox();
        // A pack on each wall that lies in a zone.
        let mut stood = Vec::new();
        for side in SideId::BOTH {
            let zone = deploy_zone(side);
            for wall in &blocked {
                let centre = point(
                    (wall.min.x.floor() + wall.max.x.floor()) / 2,
                    (wall.min.y.floor() + wall.max.y.floor()) / 2,
                );
                let inside = zone.min.x + Fx::from_int(100) < centre.x
                    && centre.x < zone.max.x - Fx::from_int(100);
                if !inside {
                    continue;
                }
                let key = add(&mut sandbox, side, UnitKind::Striker);
                let placed = Edit::Place(vec![Placement {
                    pack: key,
                    centre,
                    rotated: false,
                }]);
                if sandbox.edit(&placed, &mut Seeded(1)).is_ok() {
                    stood.push((key, centre));
                }
            }
        }
        ok(&mut sandbox, Edit::SetWalls(*walls));
        assert_eq!(sandbox.board().walls, *walls);
        assert_eq!(sandbox.board().check(), Ok(()));
        for (key, centre) in stood {
            let (_, placed) = sandbox.board().pack(key).expect("still there");
            assert_ne!(placed.centre, centre, "the pack on a wall moved");
        }
    }
    let mut sandbox = sandbox();
    assert_eq!(
        refused(&mut sandbox, Edit::SetWalls(WallLayoutId(6))),
        EditRefusal::NotValid
    );
}

/// AC159: "a board fought twice gives the same final digest; its battle is
/// the one `create_battle` gives for the same situation and seed; Fight
/// again raises the seed by 1, and the number before typed in again gives
/// the first battle again."
#[test]
fn ac159_the_same_board_and_seed_give_the_same_battle() {
    let mut sandbox = sandbox();
    // An Interceptor's misses and a Scout's dodges are drawn from the seed.
    for kind in [UnitKind::Interceptor, UnitKind::Scout, UnitKind::Striker] {
        add(&mut sandbox, Yours, kind);
    }
    for kind in [UnitKind::Artillery, UnitKind::Ranger, UnitKind::Chaff] {
        add(&mut sandbox, Enemy, kind);
    }
    tech(&mut sandbox, Yours, UnitKind::Scout, Tech::Elusive);
    ok(&mut sandbox, Edit::SetSeed(41));
    let board = sandbox.board().clone();
    // Its battle is `create_battle`'s, for the situation and the seed.
    let state = board
        .situation()
        .start(LayoutId::Duel, board.walls, MatchRules::standard())
        .expect("sim takes the board");
    assert_eq!(state.round, 1);
    assert!(state.banned.is_empty() && state.offer.is_none());
    assert!(state.players.iter().all(|player| player.gold == 0));
    let expected = create_battle(&state, 41);
    assert_eq!(sandbox.fight(), Ok(()));
    assert_eq!(sandbox.phase(), Phase::Battle);
    let fight = sandbox.battle().expect("the battle runs");
    assert_eq!(fight.state(), &expected);
    assert_eq!(fight.number(), 1);
    skip_to_the_end(&mut sandbox);
    let first = digest_of(sandbox.battle().expect("the Result keeps it").state());
    let first_tick = sandbox.tries()[0].end_tick;
    // Fought twice: the same final digest.
    fight_to_the_end(&mut sandbox);
    assert_eq!(digest_of(sandbox.battle().expect("kept").state()), first);
    assert_eq!(sandbox.board().seed, 41);
    // Fight again raises the seed by 1, as one edit.
    assert_eq!(sandbox.fight_again(), Ok(()));
    assert_eq!(sandbox.board().seed, 42);
    skip_to_the_end(&mut sandbox);
    let second = digest_of(sandbox.battle().expect("kept").state());
    assert_ne!(second, first, "another seed draws other chances");
    // The number before, typed in again, gives the first battle again.
    ok(&mut sandbox, Edit::SetSeed(41));
    fight_to_the_end(&mut sandbox);
    assert_eq!(digest_of(sandbox.battle().expect("kept").state()), first);
    assert_eq!(sandbox.tries()[3].end_tick, first_tick);
    assert_eq!(sandbox.tries()[3].result, sandbox.tries()[0].result);
    // Undo takes the seed back: 41, 42, 41 again.
    assert!(sandbox.undo());
    assert_eq!(sandbox.board().seed, 42);
    assert!(sandbox.undo());
    assert_eq!(sandbox.board().seed, 41);
    // After the highest the seed goes on from 1.
    ok(&mut sandbox, Edit::SetSeed(HIGHEST_SEED));
    assert_eq!(sandbox.fight_again(), Ok(()));
    assert_eq!(sandbox.board().seed, 1);
}

/// AC159: "the random seed button always gives another number from 1 to
/// 999,999,999, and Undo the one before"; R23.12: it is 1 plus the
/// remainder of 8 bytes of the random source, read as a little-endian
/// number, divided by 999,999,999.
#[test]
fn ac159_a_random_seed_is_another_number_in_range() {
    let mut sandbox = sandbox();
    let mut random = Seeded(99);
    let mut expected = Seeded(99);
    for _ in 0..50 {
        let before = sandbox.board().seed;
        let mut bytes = [0u8; 8];
        expected.fill(&mut bytes);
        let drawn = 1 + u64::from_le_bytes(bytes) % 999_999_999;
        sandbox
            .edit(&Edit::RandomSeed, &mut random)
            .expect("a random seed is always made");
        let seed = sandbox.board().seed;
        assert_eq!(u64::from(seed), drawn);
        assert!((1..=HIGHEST_SEED).contains(&seed));
        assert_ne!(seed, before);
        assert_eq!(sandbox.phase(), Phase::Setup, "it starts no fight");
        assert!(sandbox.undo());
        assert_eq!(sandbox.board().seed, before);
        assert!(sandbox.redo());
    }
    // A source that gives the board's own number is asked again: seven
    // zero bytes and a one read as 1, so 2, which the board has.
    struct Stuck(u32);
    impl RandomSource for Stuck {
        fn fill(&mut self, bytes: &mut [u8]) {
            bytes.fill(0);
            self.0 += 1;
            // The first draw gives seed 2, every later one seed 8.
            bytes[0] = if self.0 == 1 { 1 } else { 7 };
        }
    }
    ok(&mut sandbox, Edit::SetSeed(2));
    sandbox
        .edit(&Edit::RandomSeed, &mut Stuck(0))
        .expect("made");
    assert_eq!(sandbox.board().seed, 8);
    for seed in [0, HIGHEST_SEED + 1] {
        assert_eq!(
            refused(&mut sandbox, Edit::SetSeed(seed)),
            EditRefusal::NotValid
        );
    }
}

/// R23.12: "where a side has no pack there is no fight"; nothing about a
/// board changes while a battle runs (A280).
#[test]
fn r23_12_each_army_needs_a_pack_and_a_running_battle_allows_no_edit() {
    let mut sandbox = sandbox();
    assert_eq!(sandbox.fight(), Err(FightRefusal::NeedsPacks));
    add(&mut sandbox, Yours, UnitKind::Striker);
    assert_eq!(sandbox.fight_refusal(), Some(FightRefusal::NeedsPacks));
    assert_eq!(sandbox.fight_again(), Err(FightRefusal::NeedsPacks));
    assert_eq!(sandbox.board().seed, 1, "no fight, no new seed");
    add(&mut sandbox, Enemy, UnitKind::Chaff);
    assert_eq!(sandbox.fight_refusal(), None);
    assert_eq!(sandbox.fight(), Ok(()));
    assert_eq!(sandbox.fight(), Err(FightRefusal::InBattle));
    assert_eq!(
        refused(&mut sandbox, Edit::SetSeed(3)),
        EditRefusal::InBattle
    );
    assert!(!sandbox.undo() && !sandbox.can_undo());
    // "Back to setup", which ends the battle with no try.
    sandbox.back_to_setup();
    assert_eq!(sandbox.phase(), Phase::Setup);
    assert!(sandbox.tries().is_empty());
    assert!(sandbox.battle().is_none(), "no battle yet");
    assert!(sandbox.undo());
}

/// AC162: "the two armies of the example in section 23.4 have total values
/// 1,500 (units 900, techs 600) and 800, and the same alive values at tick
/// 0; the alive value is 1,366 with only the first Ranger in ID order
/// dead."
#[test]
fn ac162_the_example_of_section_23_4() {
    let mut sandbox = sandbox();
    add(&mut sandbox, Yours, UnitKind::Shield);
    for _ in 0..3 {
        add(&mut sandbox, Yours, UnitKind::Ranger);
    }
    tech(&mut sandbox, Yours, UnitKind::Ranger, Tech::Pierce);
    tech(&mut sandbox, Yours, UnitKind::Ranger, Tech::Entrench);
    for _ in 0..4 {
        add(&mut sandbox, Enemy, UnitKind::Chaff);
    }
    add(&mut sandbox, Enemy, UnitKind::Bruiser);
    add(&mut sandbox, Enemy, UnitKind::Sentinel);
    let board = sandbox.board().clone();
    let yours = side_value(board.side(Yours));
    assert_eq!(
        (yours.units, yours.levels, yours.techs, yours.cards),
        (900, 0, 600, 0)
    );
    assert_eq!(yours.total(), 1_500);
    assert_eq!(side_value(board.side(Enemy)).total(), 800);
    // What each unit carries.
    let state = board.match_state().expect("a board");
    let carried = carries(&board, &state);
    let of = |side: SideId, kind: UnitKind| -> Vec<u32> {
        carried
            .iter()
            .filter(|carry| carry.side == side && carry.kind == kind)
            .map(|carry| carry.total())
            .collect()
    };
    assert_eq!(of(Yours, UnitKind::Shield), [150, 150]);
    assert_eq!(
        of(Yours, UnitKind::Ranger),
        [134, 134, 132, 134, 134, 132, 134, 134, 132]
    );
    let chaff = of(Enemy, UnitKind::Chaff);
    assert_eq!(chaff.len(), 72);
    assert_eq!(chaff[..18], [[6; 10].as_slice(), &[5; 8]].concat());
    // The alive values at tick 0 are the total values.
    let mut battle = create_battle(&state, 1);
    assert_eq!(alive_values(&carried, &battle), [1_500, 800]);
    assert_eq!(sandbox.fight(), Ok(()));
    let fight = sandbox.battle().expect("the battle runs");
    assert_eq!(fight.alive(), [1_500, 800]);
    assert_eq!(fight.alive_at_start(), [1_500, 800]);
    // With only the first Ranger in ID order dead: 1,366.
    let first_ranger: UnitId = carried
        .iter()
        .find(|carry| carry.side == Yours && carry.kind == UnitKind::Ranger)
        .map(|carry| carry.unit)
        .expect("a Ranger");
    for unit in &mut battle.units {
        if unit.id == first_ranger {
            unit.alive = false;
        }
    }
    assert_eq!(alive_values(&carried, &battle), [1_366, 800]);
}

/// R23.14: the four parts, the cards' costs, Veteran's, and the splits by
/// unit type and by pack; no card changes a price.
#[test]
fn r23_14_the_total_value_and_its_splits() {
    let mut sandbox = sandbox();
    let first = add(&mut sandbox, Yours, UnitKind::Ranger);
    add(&mut sandbox, Yours, UnitKind::Ranger);
    add(&mut sandbox, Yours, UnitKind::Chaff);
    ok(&mut sandbox, Edit::SetLevel(vec![first], 3));
    tech(&mut sandbox, Yours, UnitKind::Ranger, Tech::Pierce);
    // A tech for a kind without a pack.
    tech(&mut sandbox, Yours, UnitKind::Striker, Tech::HighCaliber);
    tech(&mut sandbox, Yours, UnitKind::Striker, Tech::HighCaliber);
    let with_kind = |card, kind| Edit::AddCard {
        side: Yours,
        card,
        kind: Some(kind),
        tech: None,
    };
    // Veteran: three quarters of a Ranger pack's 200 for each of the two.
    ok(&mut sandbox, with_kind(Card::Veteran, UnitKind::Ranger));
    ok(&mut sandbox, with_kind(Card::Reinforced, UnitKind::Chaff));
    card(&mut sandbox, Yours, Card::LastStand);
    // Surplus Stock lowers a price in a match; here it does nothing.
    card(&mut sandbox, Yours, Card::SurplusStock);
    let board = sandbox.board().clone();
    let army = board.side(Yours);
    let cost = |card: Card| match card_row(card).cost {
        sim::data::CardCost::Gold(gold) => gold,
        sim::data::CardCost::PerPackOfKind { .. } => panic!("{card:?} has a fixed cost"),
    };
    let other_cards = cost(Card::LastStand) + cost(Card::SurplusStock);
    let parts = side_value(army);
    assert_eq!(parts.units, 200 + 200 + 100);
    assert_eq!(parts.levels, 400);
    assert_eq!(parts.techs, 200 + 200 + 400);
    assert_eq!(parts.cards, 300 + cost(Card::Reinforced) + other_cards);
    // By unit type: a kind without a pack has its row, and "Other cards".
    let rows = value_rows(&board, Split::UnitType);
    let of = |key: RowKey| {
        rows.iter()
            .find(|row| row.side == Yours && row.key == key)
            .map(|row| row.parts.total())
    };
    assert_eq!(
        of(RowKey::Kind(UnitKind::Ranger)),
        Some(400 + 400 + 200 + 300)
    );
    assert_eq!(
        of(RowKey::Kind(UnitKind::Chaff)),
        Some(100 + cost(Card::Reinforced))
    );
    assert_eq!(of(RowKey::Kind(UnitKind::Striker)), Some(600));
    assert_eq!(of(RowKey::OtherCards), Some(other_cards));
    let sum: u32 = rows.iter().map(|row| row.parts.total()).sum();
    assert_eq!(sum, parts.total());
    assert!(
        rows.windows(2)
            .all(|pair| pair[0].parts.total() >= pair[1].parts.total())
    );
    // By pack: "Rangers 1", "Rangers 2", a Chaff without a number, and
    // "Techs and cards".
    let rows = value_rows(&board, Split::Pack);
    let numbers: Vec<(UnitKind, Option<u32>, u32)> = rows
        .iter()
        .filter_map(|row| match row.key {
            RowKey::Pack { kind, number, .. } => Some((kind, number, row.parts.total())),
            _ => None,
        })
        .collect();
    assert_eq!(
        numbers,
        [
            (UnitKind::Ranger, Some(1), 600),
            (UnitKind::Ranger, Some(2), 200),
            (UnitKind::Chaff, None, 100),
        ]
    );
    let rest = rows.iter().find(|row| row.key == RowKey::TechsAndCards);
    assert_eq!(
        rest.map(|row| row.parts.total()),
        Some(parts.techs + parts.cards)
    );
    let sum: u32 = rows.iter().map(|row| row.parts.total()).sum();
    assert_eq!(sum, parts.total());
}

/// A board with spawned units, Thralls, copies, and techs of a kind
/// without a pack, on both sides.
fn busy_board() -> Sandbox {
    let mut sandbox = sandbox();
    for kind in [
        UnitKind::Chaff,
        UnitKind::Chaff,
        UnitKind::Sentinel,
        UnitKind::Summoner,
        UnitKind::Ranger,
    ] {
        add(&mut sandbox, Yours, kind);
    }
    tech(&mut sandbox, Yours, UnitKind::Chaff, Tech::Scavenge);
    tech(&mut sandbox, Yours, UnitKind::Sentinel, Tech::ChaffBay);
    tech(&mut sandbox, Yours, UnitKind::Summoner, Tech::Necromancy);
    tech(&mut sandbox, Yours, UnitKind::Striker, Tech::HighCaliber);
    card(&mut sandbox, Yours, Card::LastStand);
    let reinforced = Edit::AddCard {
        side: Yours,
        card: Card::Reinforced,
        kind: Some(UnitKind::Chaff),
        tech: None,
    };
    ok(&mut sandbox, reinforced);
    for kind in [
        UnitKind::Striker,
        UnitKind::Striker,
        UnitKind::Bruiser,
        UnitKind::Summoner,
        UnitKind::Chaff,
    ] {
        add(&mut sandbox, Enemy, kind);
    }
    let first = sandbox.board().side(Enemy).packs[0].key;
    ok(&mut sandbox, Edit::SetLevel(vec![first], 2));
    tech(&mut sandbox, Enemy, UnitKind::Striker, Tech::HighCaliber);
    card(&mut sandbox, Enemy, Card::Adrenaline);
    sandbox
}

/// AC163: "for any board that can be fought the alive value is the total
/// value at tick 0, never rises, and is 0 for a side with no living unit
/// it started with; the rows of each split add up to the side's total, for
/// value, alive value and each measure of damage, with spawned units,
/// Thralls, copies, and techs of a kind without a pack; the damage chart
/// shows each side's total."
#[test]
fn ac163_the_numbers_of_the_charts_add_up_through_a_battle() {
    let mut sandbox = busy_board();
    let totals = SideId::BOTH.map(|side| side_value(sandbox.board().side(side)).total());
    assert_eq!(sandbox.fight(), Ok(()));
    let mut before = totals;
    let mut spawned = false;
    let mut killed = false;
    loop {
        let fight = sandbox.battle().expect("a battle");
        let tick = fight.state().tick;
        let alive = fight.alive();
        if tick == 0 {
            assert_eq!(alive, totals, "the total value at tick 0");
        }
        for at in 0..2 {
            assert!(
                alive[at] <= before[at],
                "the alive value rose at tick {tick}"
            );
        }
        before = alive;
        if tick.is_multiple_of(20) || fight.is_over() {
            for split in [Split::UnitType, Split::Pack] {
                let rows = fight.alive_rows(split);
                for side in SideId::BOTH {
                    let own = rows.iter().filter(|row| row.side == side);
                    let (now, start) = own.fold((0, 0), |(now, start), row| {
                        assert!(row.alive <= row.start);
                        (now + row.alive, start + row.start)
                    });
                    assert_eq!(now, alive[side.index()], "{split:?} at tick {tick}");
                    assert_eq!(start, totals[side.index()], "{split:?} at the start");
                }
                assert!(rows.windows(2).all(|pair| pair[0].alive >= pair[1].alive));
                for measure in [Measure::Dealt, Measure::Soaked, Measure::Kills] {
                    let chart = fight.damage(measure, split);
                    for side in SideId::BOTH {
                        let own = chart.rows.iter().filter(|row| row.side == side);
                        let sum: i64 = own.map(|row| row.value).sum();
                        assert_eq!(sum, chart.totals[side.index()], "{measure:?} {split:?}");
                        // The total is that of every unit of the side,
                        // spawned ones included.
                        let units = fight.state().units.iter();
                        let all: i64 = units
                            .filter(|unit| unit.owner == side.slot())
                            .map(|unit| match measure {
                                Measure::Dealt => unit.damage_dealt,
                                Measure::Soaked => unit.damage_soaked,
                                Measure::Kills => i64::from(unit.kills),
                            })
                            .sum();
                        assert_eq!(sum, all, "{measure:?} {split:?} at tick {tick}");
                    }
                    assert!(chart.rows.iter().all(|row| row.share <= 100));
                    assert!(
                        chart
                            .rows
                            .windows(2)
                            .all(|pair| pair[0].value >= pair[1].value)
                    );
                }
            }
        }
        spawned |= fight.state().units.iter().any(|unit| unit.id.is_spawned());
        killed |= fight.state().units.iter().any(|unit| unit.kills > 0);
        if sandbox.phase() != Phase::Battle {
            break;
        }
        sandbox.skip_tick();
    }
    assert!(spawned && killed, "the battle spawned units and had kills");
    let fight = sandbox.battle().expect("the Result keeps it");
    // The line: tick 0, every 15th tick, and the last.
    let line = fight.alive_line();
    let end = fight.state().tick;
    assert_eq!(line[0].tick, 0);
    assert_eq!(line[0].alive, totals);
    assert_eq!(line.last().map(|point| point.tick), Some(end));
    assert_eq!(line.last().map(|point| point.alive), Some(fight.alive()));
    let expected: Vec<u32> = (0..=end)
        .filter(|tick| tick.is_multiple_of(15) || *tick == end)
        .collect();
    assert_eq!(
        line.iter().map(|point| point.tick).collect::<Vec<_>>(),
        expected
    );
    // A side with no living unit it started with has an alive value of 0.
    let latest = sandbox.tries().last().expect("a try");
    for side in SideId::BOTH {
        let started_and_lives = fight
            .state()
            .units
            .iter()
            .any(|unit| unit.alive && unit.owner == side.slot() && !unit.id.is_spawned());
        if !started_and_lives {
            assert_eq!(fight.alive()[side.index()], 0);
        }
        let kept = latest.sides[side.index()];
        assert_eq!(kept.alive_at_start, totals[side.index()]);
        assert_eq!(kept.alive_at_end, fight.alive()[side.index()]);
        assert_eq!(kept.units_at_start, sandbox.board().side(side).units());
        assert_eq!(kept.units_at_end, fight.units_alive()[side.index()]);
    }
    // The statistics of a pack, for the info box's "Last try".
    let chaff = sandbox.board().side(Yours).packs[0].key;
    let chart = fight.damage(Measure::Dealt, Split::Pack);
    let row = chart
        .rows
        .iter()
        .find(|row| matches!(row.key, RowKey::Pack { key, number: Some(1), .. } if key == chaff));
    let statistics = fight.pack_statistics(chaff).expect("the pack was in it");
    assert_eq!(row.map(|row| row.value), Some(statistics.damage_dealt));
    assert_eq!(fight.pack_statistics(PackKey(9_999)), None);
}

/// AC165: "Pause stops the ticks; One step runs exactly one; Start again
/// begins the same battle; each speed runs its number of ticks for a given
/// time; Skip to the end reaches the state that playing at 1x reaches."
#[test]
fn ac165_the_battles_pace() {
    let mut sandbox = sandbox();
    add(&mut sandbox, Yours, UnitKind::Sentinel);
    add(&mut sandbox, Enemy, UnitKind::Sentinel);
    let tick = |sandbox: &Sandbox| sandbox.battle().map(|fight| fight.state().tick);
    // Each speed: a second of real time in frames of 10 ms.
    for (speed, ticks) in [
        (Speed::Quarter, 7),
        (Speed::Half, 15),
        (Speed::One, 30),
        (Speed::Two, 60),
        (Speed::Four, 120),
        (Speed::Eight, 240),
    ] {
        assert_eq!(sandbox.fight(), Ok(()));
        sandbox.set_speed(speed);
        assert_eq!(sandbox.speed(), speed);
        // The first update only sets the clock (Q94).
        sandbox.update(5_000);
        assert_eq!(tick(&sandbox), Some(0));
        for frame in 1..=100 {
            sandbox.update(5_000 + frame * 10);
        }
        assert_eq!(tick(&sandbox), Some(ticks), "{speed:?}");
        sandbox.back_to_setup();
    }
    assert_eq!(sandbox.speed(), Speed::Eight, "the speed is kept");
    assert_eq!(Speed::Eight.faster(), Speed::Eight);
    assert_eq!(Speed::Quarter.slower(), Speed::Quarter);
    assert_eq!(Speed::One.faster(), Speed::Two);
    assert_eq!(Speed::One.slower(), Speed::Half);
    sandbox.set_speed(Speed::One);
    // A slow frame never causes a burst: at most 8 ticks.
    assert_eq!(sandbox.fight(), Ok(()));
    sandbox.update(0);
    sandbox.update(2_000);
    assert_eq!(tick(&sandbox), Some(8));
    // Pause stops the ticks, and no time is added while it lasts.
    sandbox.set_paused(true);
    assert!(sandbox.battle().is_some_and(|fight| fight.is_paused()));
    for frame in 1..=50 {
        sandbox.update(2_000 + frame * 100);
    }
    assert_eq!(tick(&sandbox), Some(8));
    // One step runs exactly one, and leaves the battle paused.
    assert!(sandbox.step());
    assert_eq!(tick(&sandbox), Some(9));
    sandbox.update(7_100);
    assert_eq!(tick(&sandbox), Some(9));
    sandbox.set_paused(false);
    sandbox.update(7_200);
    assert_eq!(tick(&sandbox), Some(12), "100 ms at 1x are 3 ticks");
    // One step from a running battle pauses it.
    assert!(sandbox.step());
    assert!(sandbox.battle().is_some_and(|fight| fight.is_paused()));
    // Start again begins the same battle from tick 0.
    let at_start = {
        let board = sandbox.board();
        create_battle(
            &board.match_state().expect("a board"),
            u64::from(board.seed),
        )
    };
    sandbox.start_again();
    let fight = sandbox.battle().expect("the battle runs");
    assert_eq!(fight.state(), &at_start);
    assert!(!fight.is_paused());
    assert_eq!(fight.number(), 1);
    assert!(sandbox.tries().is_empty());
    // Played at 1x to its end, in frames of 20 ms.
    let mut now = 10_000;
    sandbox.update(now);
    while sandbox.phase() == Phase::Battle {
        now += 20;
        sandbox.update(now);
    }
    let played = digest_of(sandbox.battle().expect("kept").state());
    let played_try = sandbox.tries()[0].clone();
    assert_eq!(played_try.number, 1);
    // Skipped to the end: the same state and the same try.
    assert_eq!(sandbox.fight(), Ok(()));
    skip_to_the_end(&mut sandbox);
    assert_eq!(digest_of(sandbox.battle().expect("kept").state()), played);
    let skipped_try = &sandbox.tries()[1];
    assert_eq!(skipped_try.number, 2);
    assert_eq!(
        (skipped_try.result, skipped_try.end_tick, skipped_try.sides),
        (played_try.result, played_try.end_tick, played_try.sides)
    );
    // Once it is over nothing runs.
    assert!(!sandbox.step() && !sandbox.skip_tick());
}

/// R23.13: what a try keeps, and how it ends by R8.16.
#[test]
fn r23_13_a_try_keeps_its_board_and_its_result() {
    let mut sandbox = sandbox();
    // Sentinels against a pack of Chaff: yours win.
    add(&mut sandbox, Yours, UnitKind::Sentinel);
    add(&mut sandbox, Enemy, UnitKind::Chaff);
    ok(&mut sandbox, Edit::SetSeed(12));
    fight_to_the_end(&mut sandbox);
    let kept = sandbox.tries()[0].clone();
    assert_eq!(kept.number, 1);
    assert_eq!(kept.version, "0.0.0-test");
    assert_eq!(&kept.board, sandbox.board());
    assert_eq!(kept.result, TryResult::Won(Yours));
    let fight = sandbox.battle().expect("the Result keeps the last state");
    assert_eq!(kept.end_tick, fight.state().tick);
    assert!(fight.is_over());
    assert_eq!(kept.sides[1].units_at_start, pack(UnitKind::Chaff).size);
    assert_eq!(kept.sides[1].units_at_end, 0);
    assert_eq!(kept.sides[1].alive_at_end, 0);
    assert_eq!(kept.sides[0].units_at_start, pack(UnitKind::Sentinel).size);
    assert!(kept.sides[0].units_at_end > 0);
    // Swapped, the enemy wins.
    ok(&mut sandbox, Edit::SwapArmies);
    fight_to_the_end(&mut sandbox);
    assert_eq!(sandbox.tries()[1].result, TryResult::Won(Enemy));
    // A pack that cannot reach or hurt the other: the time runs out after
    // 3:00, 5,400 ticks.
    let mut sandbox = Sandbox::new(SandboxConfig::default());
    add(&mut sandbox, Yours, UnitKind::Shield);
    add(&mut sandbox, Enemy, UnitKind::Shield);
    fight_to_the_end(&mut sandbox);
    let kept = &sandbox.tries()[0];
    if kept.result == TryResult::TimeRanOut {
        assert_eq!(kept.end_tick, 5_400);
        assert!(kept.sides.iter().all(|side| side.units_at_end > 0));
    }
}

/// AC166: "the tries table holds the 20 newest tries ... and opening a try
/// brings back its board and its seed; fighting it again gives its
/// result."
#[test]
fn ac166_a_board_keeps_its_20_newest_tries() {
    let mut sandbox = small_fight();
    ok(&mut sandbox, Edit::SetSeed(100));
    fight_to_the_end(&mut sandbox);
    assert_eq!(sandbox.what_changed(0), WhatChanged::FirstBoard);
    let first_board = sandbox.board().clone();
    let first = sandbox.tries()[0].clone();
    for _ in 0..4 {
        assert_eq!(sandbox.fight_again(), Ok(()));
        skip_to_the_end(&mut sandbox);
    }
    assert_eq!(sandbox.what_changed(4), WhatChanged::NewSeed);
    // The same seed once more: "Nothing".
    fight_to_the_end(&mut sandbox);
    assert_eq!(sandbox.what_changed(5), WhatChanged::Nothing);
    // Opening try 1 brings back its board and its seed, as one edit.
    add(&mut sandbox, Yours, UnitKind::Ranger);
    ok(&mut sandbox, Edit::OpenTry(1));
    assert!(sandbox.board().same_as(&first_board));
    assert_eq!(sandbox.board().seed, 100);
    assert_eq!(sandbox.tries().len(), 6, "opening a try removes none");
    assert_eq!(sandbox.phase(), Phase::Setup);
    // Fighting it again gives its result.
    fight_to_the_end(&mut sandbox);
    let again = sandbox.tries()[6].clone();
    assert_eq!(again.number, 7);
    assert_eq!(
        (again.result, again.end_tick, again.sides),
        (first.result, first.end_tick, first.sides)
    );
    // A pack added after the try was opened gets a key no pack has.
    let added = add(&mut sandbox, Yours, UnitKind::Ranger);
    assert_eq!(sandbox.board().check(), Ok(()));
    assert!(sandbox.undo());
    assert_eq!(sandbox.board().pack(added), None);
    assert_eq!(
        refused(&mut sandbox, Edit::OpenTry(99)),
        EditRefusal::NotValid
    );
    // 25 tries in all: the 20 newest are kept, and the numbers go on.
    while sandbox.tries().last().map(|last| last.number) != Some(25) {
        assert_eq!(sandbox.fight_again(), Ok(()));
        skip_to_the_end(&mut sandbox);
    }
    assert_eq!(sandbox.tries().len(), TRIES_KEPT);
    let numbers: Vec<u32> = sandbox.tries().iter().map(|kept| kept.number).collect();
    assert_eq!(numbers, (6..=25).collect::<Vec<u32>>());
    assert_eq!(sandbox.what_changed(0), WhatChanged::EarlierNotKept);
    assert_eq!(
        refused(&mut sandbox, Edit::OpenTry(1)),
        EditRefusal::NotValid
    );
    // A saved board opened again goes on counting from its tries.
    let config = SandboxConfig::default();
    let tries = sandbox.tries().to_vec();
    let mut opened = Sandbox::open(config, sandbox.board().clone(), tries).expect("a board");
    assert!(
        !opened.can_undo(),
        "Undo reaches back to where it was opened"
    );
    assert!(
        opened.battle().is_none(),
        "no battle yet since it was opened"
    );
    fight_to_the_end(&mut opened);
    assert_eq!(opened.tries().last().map(|last| last.number), Some(26));
    assert_eq!(opened.tries().len(), TRIES_KEPT);
    // A board that is none is not opened.
    let mut broken = sandbox.board().clone();
    broken.seed = 0;
    let fault = Sandbox::open(SandboxConfig::default(), broken, Vec::new()).map(|_| ());
    assert_eq!(fault, Err(BoardFault::Seed));
}

/// AC166: the tries table's "What changed" "follows section 23.6 for one
/// change of each sort".
#[test]
fn ac166_what_changed_names_one_change_of_each_sort() {
    let mut sandbox = small_fight();
    let ranger = add(&mut sandbox, Yours, UnitKind::Ranger);
    let second = add(&mut sandbox, Yours, UnitKind::Ranger);
    card(&mut sandbox, Yours, Card::CommandBeacon);
    fight_to_the_end(&mut sandbox);
    // Fights the board as it stands and gives what changed for its try.
    let changed = |sandbox: &mut Sandbox| -> Vec<Change> {
        fight_to_the_end(sandbox);
        match sandbox.what_changed(sandbox.tries().len() - 1) {
            WhatChanged::Changes(changes) => changes,
            other => panic!("changes, not {other:?}"),
        }
    };
    let (rangers, chaff) = (UnitKind::Ranger, UnitKind::Chaff);
    // Packs: "+1 Rangers", and for the enemy "-1 Chaff" with "+1 Bruisers".
    add(&mut sandbox, Yours, rangers);
    assert_eq!(
        changed(&mut sandbox),
        [Change::Packs {
            side: Yours,
            kind: rangers,
            by: 1
        }]
    );
    ok(&mut sandbox, Edit::ClearSide(Enemy));
    add(&mut sandbox, Enemy, UnitKind::Bruiser);
    assert_eq!(
        changed(&mut sandbox),
        [
            Change::Packs {
                side: Enemy,
                kind: UnitKind::Bruiser,
                by: 1
            },
            Change::Packs {
                side: Enemy,
                kind: chaff,
                by: -1
            },
        ]
    );
    // Levels: "Rangers: levels 1, 1, 2".
    ok(&mut sandbox, Edit::SetLevel(vec![second], 2));
    assert_eq!(
        changed(&mut sandbox),
        [Change::Levels {
            side: Yours,
            kind: rangers,
            levels: vec![1, 1, 2]
        }]
    );
    // Techs: a level reached going up, going down, and gone.
    let range = |level| Change::Tech {
        side: Yours,
        kind: rangers,
        tech: Tech::RangeBoost,
        level,
    };
    tech(&mut sandbox, Yours, rangers, Tech::RangeBoost);
    assert_eq!(changed(&mut sandbox), [range(1)]);
    tech(&mut sandbox, Yours, rangers, Tech::RangeBoost);
    tech(&mut sandbox, Yours, rangers, Tech::RangeBoost);
    assert_eq!(changed(&mut sandbox), [range(3)]);
    let one_less = Edit::RemoveTechLevel {
        side: Yours,
        kind: rangers,
        tech: Tech::RangeBoost,
    };
    ok(&mut sandbox, one_less);
    assert_eq!(changed(&mut sandbox), [range(2)]);
    let gone = Edit::RemoveTech {
        side: Yours,
        kind: rangers,
        tech: Tech::RangeBoost,
    };
    ok(&mut sandbox, gone);
    assert_eq!(changed(&mut sandbox), [range(0)]);
    // Cards: held and dropped, a template with its kind, Cross-Training
    // with its tech.
    card(&mut sandbox, Enemy, Card::LastStand);
    let last_stand = BoardCard {
        card: Card::LastStand,
        kind: None,
        tech: None,
    };
    assert_eq!(
        changed(&mut sandbox),
        [Change::Card {
            side: Enemy,
            card: last_stand,
            held: true
        }]
    );
    let drop = Edit::DropCard {
        side: Enemy,
        card: Card::LastStand,
        kind: None,
    };
    ok(&mut sandbox, drop);
    let cross = Edit::AddCard {
        side: Yours,
        card: Card::CrossTraining,
        kind: Some(chaff),
        tech: Some(Tech::ArmourBoost),
    };
    ok(&mut sandbox, cross);
    assert_eq!(
        changed(&mut sandbox),
        [
            Change::Card {
                side: Yours,
                card: BoardCard {
                    card: Card::CrossTraining,
                    kind: Some(chaff),
                    tech: Some(Tech::ArmourBoost)
                },
                held: true
            },
            Change::Card {
                side: Enemy,
                card: last_stand,
                held: false
            },
        ]
    );
    // The beacon: drawn, moved, removed.
    let centre = sandbox.board().pack(ranger).expect("there").1.centre;
    let beacon = |end_y| Edit::DrawBeacon {
        side: Yours,
        beacon: PlannedBeacon {
            centre,
            bend: point(900, 1750),
            end: point(1500, end_y),
        },
    };
    let beacon_change = |change| Change::Beacon {
        side: Yours,
        change,
    };
    ok(&mut sandbox, beacon(1750));
    assert_eq!(changed(&mut sandbox), [beacon_change(BeaconChange::Drawn)]);
    ok(&mut sandbox, beacon(1500));
    assert_eq!(changed(&mut sandbox), [beacon_change(BeaconChange::Moved)]);
    ok(&mut sandbox, Edit::RemoveBeacon(Yours));
    assert_eq!(
        changed(&mut sandbox),
        [beacon_change(BeaconChange::Removed)]
    );
    // Moved or turned: once for the kind, and the walls after the armies.
    let moved = Edit::Place(vec![Placement {
        pack: ranger,
        centre: point(200, 300),
        rotated: false,
    }]);
    ok(&mut sandbox, moved);
    let walls = layout(LayoutId::Duel).walls_allowed[0];
    ok(&mut sandbox, Edit::SetWalls(walls));
    let changes = changed(&mut sandbox);
    assert_eq!(
        changes.first(),
        Some(&Change::Moved {
            side: Yours,
            kind: rangers
        })
    );
    assert_eq!(changes.last(), Some(&Change::Walls(walls)));
    assert!(
        changes
            .iter()
            .all(|change| matches!(change, Change::Moved { .. } | Change::Walls(_))),
        "new walls may move packs and change nothing else: {changes:?}"
    );
}

/// A unit at the end of a battle: its ID, life, HP and place.
type UnitAtEnd = (UnitId, bool, Fx, Vec2);

/// How a battle of `sandbox` ends: its result, its last tick, and every
/// unit's ID, life, HP and place. The digest is not compared, as the state
/// names the cards a player holds.
fn outcome(sandbox: &mut Sandbox) -> (TryResult, u32, Vec<UnitAtEnd>) {
    fight_to_the_end(sandbox);
    let fight = sandbox.battle().expect("the Result keeps it");
    let latest = sandbox.tries().last().expect("a try");
    let units = fight.state().units.iter();
    let units = units
        .map(|unit| (unit.id, unit.alive, unit.hp, unit.pos))
        .collect();
    (latest.result, latest.end_tick, units)
}

/// AC170: "each of the 72 cards can be added to a side and dropped; a
/// battle with any of the 35 that R23.5 says do nothing has the same
/// result after the same number of ticks as without it".
#[test]
fn ac170_every_card_can_be_held_and_35_do_nothing() {
    let mut sandbox = sandbox();
    for kind in [UnitKind::Striker, UnitKind::Sentinel, UnitKind::Chaff] {
        add(&mut sandbox, Yours, kind);
    }
    for kind in [UnitKind::Ranger, UnitKind::Bruiser, UnitKind::Chaff] {
        add(&mut sandbox, Enemy, kind);
    }
    let without = outcome(&mut sandbox);
    let plain = sandbox.board().clone();
    let mut acting = 0;
    for held in Card::ALL {
        let row = card_row(held);
        // A template asks for its kind, Cross-Training for its kind and
        // its tech; no other card asks for anything.
        let kind = match row.open_to {
            Some(open_to) => UnitKind::ALL.into_iter().find(|&kind| open_to.holds(kind)),
            None if held == Card::CrossTraining => Some(UnitKind::Chaff),
            None => None,
        };
        let a_tech = (held == Card::CrossTraining).then_some(Tech::ArmourBoost);
        let add_it = Edit::AddCard {
            side: Yours,
            card: held,
            kind,
            tech: a_tech,
        };
        ok(&mut sandbox, add_it.clone());
        assert_eq!(
            sandbox.board().side(Yours).cards,
            [BoardCard {
                card: held,
                kind,
                tech: a_tech
            }]
        );
        assert_eq!(refused(&mut sandbox, add_it), EditRefusal::CardHeld);
        // It adds no pack, level or tech.
        let army = sandbox.board().side(Yours);
        assert_eq!(
            (&army.packs, &army.techs),
            (&plain.side(Yours).packs, &plain.side(Yours).techs)
        );
        if acts_in_the_sandbox(held) {
            acting += 1;
        } else {
            assert_eq!(outcome(&mut sandbox), without, "{held:?} does nothing");
        }
        let drop = Edit::DropCard {
            side: Yours,
            card: held,
            kind,
        };
        ok(&mut sandbox, drop.clone());
        assert!(sandbox.board().side(Yours).cards.is_empty());
        assert_eq!(refused(&mut sandbox, drop), EditRefusal::NotValid);
    }
    assert_eq!(acting, 37);
    // One that acts by being held changes the battle: Hardened Army.
    card(&mut sandbox, Yours, Card::HardenedArmy);
    assert_ne!(outcome(&mut sandbox), without);
}

/// AC170: "Cross-Training gives its kind its tech, and dropping it takes
/// the tech away"; R23.5: it takes only what R20.18 lets it.
#[test]
fn ac170_cross_training_gives_its_kind_its_tech() {
    let mut sandbox = sandbox();
    add(&mut sandbox, Yours, UnitKind::Chaff);
    add(&mut sandbox, Enemy, UnitKind::Chaff);
    let (chaff, armour) = (UnitKind::Chaff, Tech::ArmourBoost);
    let add_armour = Edit::AddTechLevel {
        side: Yours,
        kind: chaff,
        tech: armour,
    };
    assert_eq!(
        refused(&mut sandbox, add_armour.clone()),
        EditRefusal::NotValid
    );
    let cross = |kind, tech| Edit::AddCard {
        side: Yours,
        card: Card::CrossTraining,
        kind: Some(kind),
        tech: Some(tech),
    };
    // Not a tech the card opens, not Range for a melee kind, and not
    // without a tech.
    assert_eq!(
        refused(&mut sandbox, cross(chaff, Tech::Pierce)),
        EditRefusal::NotValid
    );
    assert_eq!(
        refused(&mut sandbox, cross(UnitKind::Sentinel, Tech::RangeBoost)),
        EditRefusal::NotValid
    );
    let no_tech = Edit::AddCard {
        side: Yours,
        card: Card::CrossTraining,
        kind: Some(chaff),
        tech: None,
    };
    assert_eq!(refused(&mut sandbox, no_tech), EditRefusal::NotValid);
    ok(&mut sandbox, cross(chaff, armour));
    assert!(
        sandbox.board().side(Yours).techs.is_empty(),
        "the tech is then added as any other"
    );
    let (another, its_tech) = UnitKind::ALL
        .into_iter()
        .filter(|&kind| kind != chaff)
        .flat_map(|kind| Tech::ALL.map(|tech| (kind, tech)))
        .find(|&(kind, tech)| sim::rules::can_be_cross_trained(kind, tech))
        .expect("Cross-Training is open to another kind");
    assert_eq!(
        refused(&mut sandbox, cross(another, its_tech)),
        EditRefusal::CardHeld
    );
    for _ in 0..3 {
        ok(&mut sandbox, add_armour.clone());
    }
    assert_eq!(sandbox.board().side(Yours).tech_level(chaff, armour), 3);
    // The enemy holds no Cross-Training, so its Chaff cannot own it.
    let enemy = Edit::AddTechLevel {
        side: Enemy,
        kind: chaff,
        tech: armour,
    };
    assert_eq!(refused(&mut sandbox, enemy), EditRefusal::NotValid);
    // The battle's Chaff have the armour.
    assert_eq!(sandbox.fight(), Ok(()));
    let state = sandbox.battle().expect("the battle runs").state();
    let armour_of = |slot: usize| state.players[slot].stats[chaff as usize].armour;
    assert!(armour_of(0) > armour_of(1));
    sandbox.back_to_setup();
    // It counts in the total value, with the kind's units (P82.10).
    let parts = side_value(sandbox.board().side(Yours));
    assert_eq!((parts.techs, parts.cards), (1_200, 200));
    let rows = value_rows(sandbox.board(), Split::UnitType);
    assert_eq!(rows[0].key, RowKey::Kind(chaff));
    assert_eq!(rows[0].parts.total(), 100 + 1_200 + 200);
    // Dropping it takes the tech away, every level, as one step.
    let drop = Edit::DropCard {
        side: Yours,
        card: Card::CrossTraining,
        kind: Some(chaff),
    };
    let held = sandbox.board().clone();
    ok(&mut sandbox, drop);
    assert!(sandbox.board().side(Yours).techs.is_empty());
    assert!(sandbox.undo());
    assert_eq!(sandbox.board(), &held);
}

/// AC171: "a beacon drawn on a board moves the units that start in its
/// circle as the same beacon in a match's plan does; it is saved, mirrored
/// and undone with the board, and goes when its card is dropped or a wall
/// chosen in its path."
#[test]
fn ac171_a_beacon_is_drawn_mirrored_undone_and_goes_with_its_card() {
    let mut sandbox = sandbox();
    let scouts = add(&mut sandbox, Yours, UnitKind::Scout);
    let rangers = add(&mut sandbox, Yours, UnitKind::Ranger);
    let far = Edit::Place(vec![Placement {
        pack: rangers,
        centre: point(200, 3000),
        rotated: false,
    }]);
    ok(&mut sandbox, far);
    add(&mut sandbox, Enemy, UnitKind::Sentinel);
    let centre = sandbox.board().pack(scouts).expect("there").1.centre;
    let beacon = PlannedBeacon {
        centre,
        bend: point(centre.x.floor(), 300),
        end: point(1800, 300),
    };
    let draw = Edit::DrawBeacon {
        side: Yours,
        beacon,
    };
    // It needs Mobile Beacon or Command Beacon held.
    assert_eq!(
        refused(&mut sandbox, draw.clone()),
        EditRefusal::Beacon(BeaconFault::NoCard)
    );
    card(&mut sandbox, Yours, Card::MobileBeacon);
    ok(&mut sandbox, draw.clone());
    assert_eq!(sandbox.board().side(Yours).beacon, Some(beacon));
    // Its centre lies in its side's deploy zone, its bend and end in the
    // arena.
    let with = |centre, end| Edit::DrawBeacon {
        side: Yours,
        beacon: PlannedBeacon {
            centre,
            bend: beacon.bend,
            end,
        },
    };
    assert_eq!(
        refused(&mut sandbox, with(point(1500, 1750), beacon.end)),
        EditRefusal::Beacon(BeaconFault::OutsideDeployZone)
    );
    assert_eq!(
        refused(&mut sandbox, with(centre, point(2100, 300))),
        EditRefusal::Beacon(BeaconFault::OutsideArena)
    );
    // In the battle the units that start in its circle follow it, as the
    // match state's beacon makes them (R8.14), and no others do.
    let state = sandbox.board().match_state().expect("a board");
    assert_eq!(state.players[0].beacon, Some(beacon));
    assert_eq!(state.players[1].beacon, None);
    assert_eq!(sandbox.fight(), Ok(()));
    let battle = sandbox.battle().expect("the battle runs").state().clone();
    assert_eq!(battle, create_battle(&state, 1));
    let mut followers = 0;
    for unit in &battle.units {
        let in_circle = unit.owner == Yours.slot() && sim::state::follows_beacon(&beacon, unit.pos);
        assert_eq!(unit.route_left == 2, in_circle, "{unit:?}");
        followers += u32::from(in_circle);
    }
    let yours = sandbox.board().side(Yours).units();
    assert!(
        0 < followers && followers < yours,
        "{followers} of {yours} follow"
    );
    sandbox.back_to_setup();
    // Mirrored with its army, and undone with the board.
    ok(&mut sandbox, Edit::Mirror(Yours));
    let mirrored = sandbox.board().side(Enemy).beacon.expect("mirrored");
    assert_eq!(mirrored.centre, half_turned(beacon.centre));
    assert_eq!(mirrored.end, half_turned(beacon.end));
    assert!(sandbox.undo());
    assert_eq!(sandbox.board().side(Enemy).beacon, None);
    ok(&mut sandbox, Edit::RemoveBeacon(Yours));
    assert!(sandbox.undo());
    assert_eq!(sandbox.board().side(Yours).beacon, Some(beacon));
    // A side with both cards has one beacon all the same, and it stays
    // until the last card that allows it is dropped.
    card(&mut sandbox, Yours, Card::CommandBeacon);
    let drop = |card| Edit::DropCard {
        side: Yours,
        card,
        kind: None,
    };
    ok(&mut sandbox, drop(Card::MobileBeacon));
    assert_eq!(sandbox.board().side(Yours).beacon, Some(beacon));
    ok(&mut sandbox, drop(Card::CommandBeacon));
    assert_eq!(sandbox.board().side(Yours).beacon, None);
    assert!(sandbox.undo());
    assert_eq!(sandbox.board().side(Yours).beacon, Some(beacon));
    // A wall chosen in its path takes it away: a path along the whole
    // middle of the arena meets a wall of some layout.
    let long = PlannedBeacon {
        centre,
        bend: point(1000, 1750),
        end: point(1000, 100),
    };
    ok(
        &mut sandbox,
        Edit::DrawBeacon {
            side: Yours,
            beacon: long,
        },
    );
    let mut taken = 0;
    for walls in layout(LayoutId::Duel).walls_allowed {
        ok(&mut sandbox, Edit::SetWalls(*walls));
        let board = sandbox.board().clone();
        assert_eq!(board.check(), Ok(()));
        if board.side(Yours).beacon.is_none() {
            taken += 1;
            // Drawn again with these walls it is refused.
            let again = Edit::DrawBeacon {
                side: Yours,
                beacon: long,
            };
            assert_eq!(
                refused(&mut sandbox, again),
                EditRefusal::Beacon(BeaconFault::MeetsWall)
            );
        }
        assert!(sandbox.undo());
        assert_eq!(sandbox.board().side(Yours).beacon, Some(long));
    }
    assert!(taken > 0, "no wall layout meets the path");
}

/// R23.2: "each time, the units are numbered anew, pack after pack in that
/// order from each side's first counter, so what was added and removed on
/// the way to a board changes nothing in its battle", and the situation is
/// one of round 1 that `Situation`'s own defaults agree with.
#[test]
fn r23_2_the_way_to_a_board_changes_nothing_in_its_battle() {
    let mut direct = sandbox();
    add(&mut direct, Yours, UnitKind::Striker);
    add(&mut direct, Yours, UnitKind::Chaff);
    add(&mut direct, Enemy, UnitKind::Ranger);
    let mut detour = sandbox();
    let gone = add(&mut detour, Yours, UnitKind::Sentinel);
    add(&mut detour, Enemy, UnitKind::Ranger);
    add(&mut detour, Yours, UnitKind::Striker);
    ok(&mut detour, Edit::Remove(vec![gone]));
    add(&mut detour, Yours, UnitKind::Chaff);
    // The packs stand where the direct board's do.
    let places: Vec<Placement> = direct
        .board()
        .side(Yours)
        .packs
        .iter()
        .zip(&detour.board().side(Yours).packs)
        .map(|(wanted, placed)| Placement {
            pack: placed.key,
            centre: wanted.centre,
            rotated: wanted.rotated,
        })
        .collect();
    ok(&mut detour, Edit::Place(places));
    assert!(detour.board().same_as(direct.board()));
    assert_ne!(detour.board(), direct.board(), "the keys differ");
    assert_eq!(detour.board().situation(), direct.board().situation());
    assert_eq!(outcome(&mut detour), outcome(&mut direct));
    let situation = direct.board().situation();
    let fresh = Situation::new(LayoutId::Duel, &MatchRules::standard(), 1);
    assert_eq!(situation.round, fresh.round);
    assert_eq!(situation.players[0].lp, fresh.players[0].lp);
    assert_eq!(
        situation.players[0].packs[0].first_unit_id,
        UnitId::from_parts(sim::Slot(0), 1)
    );
    assert!(
        situation
            .players
            .iter()
            .flat_map(|player| &player.packs)
            .all(|placed| placed.xp == 0)
    );
}
