//! The reinforcement cards and the Summoner (SPECS.md rules R21.13 and
//! R20.19): the cards that change the Summoner's stats change its Thralls'
//! row too, and what the army-wide cards do for a Thrall in battle.

use super::thralls::summon_thralls;
use crate::attack::{Blow, deal_damage};
use crate::data::{Card, LayoutId, Tech, UnitKind, UnitStats, WallLayoutId, unit_stats};
use crate::num::{Fx, Slot, UnitId};
use crate::rules::{HeldCard, MatchState, OwnedTech, PlacedPack, PlayerState, new_match};
use crate::state::{BattleState, Unit, create_battle, player_effective_stats, player_stats};
use crate::testing::{SLOT_1, frame_of, of, point, whole};

use UnitKind::{Chaff, Striker, Summoner, Thrall};

fn held(card: Card, kind: Option<UnitKind>) -> HeldCard {
    HeldCard {
        card,
        kind,
        tech: None,
        round: 2,
        used: false,
    }
}

/// A duel in which player 0 has a level `level` pack of one Summoner, holds
/// `cards` and owns `techs` for the Summoner, and player 1 has one Summoner
/// and nothing else.
fn duel(cards: &[HeldCard], techs: &[Tech], level: u32) -> MatchState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let pack = |slot: u8, level: u32, y: i32| PlacedPack {
        kind: Summoner,
        centre: point(400, y),
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), 1),
        round: 1,
        level,
        xp: 0,
        paid: 300,
    };
    state.players[0].packs = vec![pack(0, level, 480)];
    state.players[1].packs = vec![pack(1, 1, 2_000)];
    state.players[0].cards = cards.to_vec();
    state.players[0].techs = techs
        .iter()
        .map(|&tech| OwnedTech {
            kind: Summoner,
            tech,
        })
        .collect();
    state
}

fn holder(cards: &[HeldCard], techs: &[Tech]) -> PlayerState {
    duel(cards, techs, 1).players[0].clone()
}

/// The Thrall's stats for a player who holds `card` for the Summoner.
fn with_kind_card(card: Card) -> UnitStats {
    player_stats(&holder(&[held(card, Some(Summoner))], &[]), Thrall, 1)
}

/// Player 0's Summoner summons a group of four Thralls; the first is
/// returned.
fn summon(state: &mut BattleState) -> Unit {
    let id = UnitId::from_parts(Slot(0), 1);
    state.unit_mut(id).expect("the Summoner").summon_ticks = 1;
    let mut frame = frame_of(state);
    summon_thralls(state, &mut frame);
    let thrall = state.units.iter().find(|unit| unit.kind == Thrall);
    thrall.expect("a Thrall").clone()
}

/// R21.13: each card held for the Summoner makes on the Thrall's row, 400 HP,
/// 120 damage, range 30, 0.5 attacks a second, speed 65 and armour 0, the
/// change it makes on a row, and no other.
#[test]
fn r21_13_a_kind_card_for_the_summoner_changes_the_thralls_row() {
    let row = *unit_stats(Thrall);
    let expected = [
        (
            Card::Reinforced,
            UnitStats {
                // 400 x 23/20.
                hp: whole(460),
                ..row
            },
        ),
        // 65 x 3/2. Swift is offered for melee kinds only (A255), so no
        // plan can take it for the Summoner; held with it, it would change
        // the row as every kind card does.
        (
            Card::Swift,
            UnitStats {
                move_speed: Fx::from_decimal(975, 10),
                ..row
            },
        ),
        // 120 x 6/5.
        (
            Card::Sharpened,
            UnitStats {
                damage: whole(144),
                ..row
            },
        ),
        // 30 + 60.
        (
            Card::Extended,
            UnitStats {
                range: whole(90),
                ..row
            },
        ),
        // 32,768 raw x 13/10 = 42,598.4, cut.
        (
            Card::Rapid,
            UnitStats {
                attacks_per_second: Fx::from_raw(42_598),
                ..row
            },
        ),
        (
            Card::Improved,
            UnitStats {
                hp: whole(480),
                damage: whole(132),
                ..row
            },
        ),
        (
            Card::Plated,
            UnitStats {
                armour: whole(20),
                ..row
            },
        ),
        (
            Card::MassProduced,
            // 400 x 3/4 and 120 x 3/4.
            UnitStats {
                hp: whole(300),
                damage: whole(90),
                ..row
            },
        ),
    ];
    for (card, stats) in expected {
        assert_eq!(with_kind_card(card), stats, "{card:?}");
        // Held for another kind it changes nothing of a Thrall.
        let other = holder(&[held(card, Some(Striker))], &[]);
        assert_eq!(player_stats(&other, Thrall, 1), row, "{card:?}");
    }
}

/// R21.13: an army-wide card changes the Thrall as every unit, and
/// Spearhead while the Summoner is the kind with the most packs.
#[test]
fn r21_13_the_army_wide_cards_change_the_thralls_row() {
    let row = *unit_stats(Thrall);
    let with = |card: Card| player_stats(&holder(&[held(card, None)], &[]), Thrall, 1);
    // 400 x 6/5, 65 x 5/4 = 81.25 and 120 x 6/5.
    assert_eq!(with(Card::HardenedArmy).hp, whole(480));
    assert_eq!(with(Card::ForcedMarch).move_speed, whole(325).ratio(1, 4));
    assert_eq!(with(Card::Munitions).damage, whole(144));
    // One kind placed, the Summoner: x 103/100.
    assert_eq!(with(Card::CombinedArms).hp, whole(412));
    // 400 x 5/4 and 120 x 5/4.
    let spearhead = with(Card::Spearhead);
    assert_eq!((spearhead.hp, spearhead.damage), (whole(500), whole(150)));
    // Two packs of Chaff beside the one Summoner: Spearhead is the Chaff's.
    let mut player = holder(&[held(Card::Spearhead, None)], &[]);
    let chaff = PlacedPack {
        kind: Chaff,
        ..player.packs[0]
    };
    player.packs.extend([chaff, chaff]);
    assert_eq!(player_stats(&player, Thrall, 1), row);
}

/// R21.13 and P76.9: the level, then the techs in purchase order, Ranged
/// Spawns setting the range at its place, then the cards in the order taken.
#[test]
fn r21_13_the_cards_come_after_the_level_and_the_techs() {
    let cards = [
        held(Card::HardenedArmy, None),
        held(Card::Reinforced, Some(Summoner)),
        held(Card::Extended, Some(Summoner)),
    ];
    // The rule's own example: 400 x 6/5 = 480, then x 23/20 = 552; and the
    // range 30 + 60.
    let thrall = player_stats(&holder(&cards, &[]), Thrall, 1);
    assert_eq!((thrall.hp, thrall.range), (whole(552), whole(90)));
    let techs = [Tech::RangedSpawns, Tech::HardenedFrame];
    let thrall = player_stats(&holder(&cards, &techs), Thrall, 2);
    // 800 x 6/5 = 960, x 6/5 = 1,152, x 23/20 = 1,324.8: raw 75,497,472 x
    // 23/20 = 86,822,092.8, cut. The range is 140 + 60.
    assert_eq!(thrall.hp, Fx::from_raw(86_822_092));
    assert_eq!(thrall.range, whole(200));
    // The Summoner's own row has the same cards: 200 + 60, and 1,200 x 6/5
    // = 1,440, x 6/5 = 1,728, x 23/20 = 1,987.2: raw 113,246,208 x 23/20 =
    // 130,233,139.2, cut.
    let summoner = player_stats(&holder(&cards, &techs), Summoner, 1);
    assert_eq!(summoner.range, whole(260));
    assert_eq!(summoner.hp, Fx::from_raw(130_233_139));
    assert_eq!(summoner.damage, Fx::ZERO);
}

/// The battle holds the changed row at every level a Summoner has, and a
/// Thrall summoned in it has full HP by that row, also under Soul Link.
#[test]
fn r21_13_a_summoned_thrall_has_the_cards_of_its_owner() {
    let cards = [
        held(Card::Reinforced, Some(Summoner)),
        held(Card::Plated, Some(Summoner)),
    ];
    let state = duel(&cards, &[], 2);
    let mut battle = create_battle(&state, 1);
    for level in [1, 2] {
        assert_eq!(
            *battle.players[0].stats_at(Thrall, level),
            player_effective_stats(&state.players[0], Thrall, level)
        );
    }
    // The other player holds nothing.
    assert_eq!(
        battle.players[1].stats_at(Thrall, 1).max_hp,
        unit_stats(Thrall).hp
    );
    let thrall = summon(&mut battle);
    // 400 x 2 x 23/20.
    assert_eq!((thrall.level, thrall.hp), (2, whole(920)));
    assert_eq!(battle.armour_of(&thrall), whole(20));

    // Armour lost to Corrosive Darts comes off the linked armour: beside
    // the three others of its group 20 x 23/20 = 23, less 6; and its
    // maximum HP is the card's 460 x 23/20 = 529.
    let mut linked = create_battle(&duel(&cards, &[Tech::SoulLink], 1), 1);
    let first = summon(&mut linked).id;
    assert_eq!(linked.spawns[0], 4);
    linked.unit_mut(first).expect("the first").armour_lost = whole(6);
    let first = of(&linked, first.0);
    assert_eq!(linked.stats_of(&first).max_hp, whole(529));
    assert_eq!(linked.armour_of(&first), whole(17));
}

/// P67.4: a shield is given when a battle is created only, so the Summoner
/// has one and a Thrall summoned later none.
#[test]
fn p67_4_deployment_shields_gives_a_summoned_thrall_no_shield() {
    let state = duel(&[held(Card::DeploymentShields, None)], &[], 1);
    let mut battle = create_battle(&state, 1);
    // 1,200 x 3/20.
    assert_eq!(battle.units[0].shield_hp, whole(180));
    assert_eq!(summon(&mut battle).shield_hp, Fx::ZERO);
}

/// R20.11 and R21.13: a killed Thrall adds its unit value of 15 to the
/// salvage of its killer's owner.
#[test]
fn r21_13_a_killed_thrall_is_worth_15_salvage() {
    let mut battle = create_battle(&duel(&[], &[], 1), 1);
    let thrall = summon(&mut battle).id;
    assert_eq!(battle.players[1].salvage, 0);
    let mut frame = frame_of(&battle);
    let foe = UnitId(SLOT_1 | 1);
    deal_damage(
        &mut battle,
        &mut frame,
        Blow::new(thrall, foe, whole(1_000), true),
    );
    assert!(!of(&battle, thrall.0).alive);
    assert_eq!(battle.players[1].salvage, 15);
    // The three others of its group live.
    assert_eq!(battle.spawns[0], 3);
}
