//! The reinforcement cards that change stats (SPECS.md rule R20.19 in
//! section 8.1; AC123): each card's values worked by hand from the rows of
//! section 12.1, and what a battle created with the cards holds.

use super::{create_battle, player_effective_stats, player_stats};
use crate::data::{Card, LayoutId, Tech, UnitKind, UnitStats, WallLayoutId, pack, unit_stats};
use crate::num::{Fx, Slot, UnitId, Vec2};
use crate::rules::{HeldCard, MatchState, OwnedTech, PlacedPack, PlayerState, new_match};
use crate::testing::{point, whole};

use UnitKind::{Artillery, Bruiser, Chaff, Dragoon, Ranger, Scout, Sentinel, Shield, Striker};

fn held(card: Card, kind: Option<UnitKind>) -> HeldCard {
    HeldCard {
        card,
        kind,
        tech: None,
        round: 2,
        used: false,
    }
}

fn placed(kind: UnitKind, level: u32, first_unit_id: u32, centre: Vec2) -> PlacedPack {
    PlacedPack {
        kind,
        centre,
        rotated: false,
        first_unit_id: UnitId(first_unit_id),
        round: 1,
        level,
        xp: 0,
        paid: pack(kind).cost,
    }
}

/// A duel in which player 0 holds `cards` and has placed a level 1 pack of
/// each of `kinds`.
fn duel(cards: &[HeldCard], kinds: &[UnitKind]) -> MatchState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let player = &mut state.players[0];
    player.cards = cards.to_vec();
    for (n, &kind) in (0u32..).zip(kinds) {
        let row = 100 * i32::try_from(n).expect("a few packs");
        player
            .packs
            .push(placed(kind, 1, 1 + 32 * n, point(300, 300 + row)));
    }
    state
}

fn holder(cards: &[HeldCard], kinds: &[UnitKind]) -> PlayerState {
    duel(cards, kinds).players[0].clone()
}

/// The level 1 stats of `kind` for a player who holds the one kind card
/// `card`, taken for `kind`.
fn with_kind_card(card: Card, kind: UnitKind) -> UnitStats {
    player_stats(&holder(&[held(card, Some(kind))], &[]), kind, 1)
}

/// The level 1 stats of `kind` for a player who holds the one army-wide
/// card `card` and has placed `packs`.
fn with_army_card(card: Card, packs: &[UnitKind], kind: UnitKind) -> UnitStats {
    player_stats(&holder(&[held(card, None)], packs), kind, 1)
}

#[test]
fn r20_19_each_kind_card_changes_its_stats_and_no_other() {
    let striker = *unit_stats(Striker);
    // 600 x 23/20.
    assert_eq!(
        with_kind_card(Card::Reinforced, Striker),
        UnitStats {
            hp: whole(690),
            ..striker
        }
    );
    // A melee kind, as Swift is open to those only: 45 x 3/2.
    assert_eq!(
        with_kind_card(Card::Swift, Bruiser),
        UnitStats {
            move_speed: Fx::from_decimal(675, 10),
            ..*unit_stats(Bruiser)
        }
    );
    // 185 x 6/5.
    assert_eq!(
        with_kind_card(Card::Sharpened, Ranger),
        UnitStats {
            damage: whole(222),
            ..*unit_stats(Ranger)
        }
    );
    // 160 + 60.
    assert_eq!(
        with_kind_card(Card::Extended, Striker),
        UnitStats {
            range: whole(220),
            ..striker
        }
    );
    // The rule adds to the attack range alone: for a kind with a minimum
    // range (the Artillery, which the card is not open to), that stays 150.
    assert_eq!(
        with_kind_card(Card::Extended, Artillery),
        UnitStats {
            range: whole(460),
            ..*unit_stats(Artillery)
        }
    );
    // 40,960 raw x 13/10 = 53,248.
    assert_eq!(
        with_kind_card(Card::Rapid, Striker),
        UnitStats {
            attacks_per_second: Fx::from_raw(53_248),
            ..striker
        }
    );
    assert_eq!(
        with_kind_card(Card::Improved, Striker),
        UnitStats {
            hp: whole(720),
            damage: whole(231),
            ..striker
        }
    );
    assert_eq!(
        with_kind_card(Card::Plated, Dragoon),
        UnitStats {
            armour: whole(55),
            ..*unit_stats(Dragoon)
        }
    );
    assert_eq!(
        with_kind_card(Card::MassProduced, Striker),
        // 600 x 3/4 and 210 x 3/4 = 157.5.
        UnitStats {
            hp: whole(450),
            damage: Fx::from_decimal(1_575, 10),
            ..striker
        }
    );
}

#[test]
fn r20_19_a_kind_card_changes_its_kind_only() {
    for card in [
        Card::Reinforced,
        Card::Swift,
        Card::Sharpened,
        Card::Extended,
        Card::Rapid,
        Card::Improved,
        Card::Plated,
        Card::MassProduced,
    ] {
        let player = holder(&[held(card, Some(Dragoon))], &[Dragoon, Ranger]);
        for kind in UnitKind::ALL {
            let changed = player_stats(&player, kind, 1) != *unit_stats(kind);
            assert_eq!(changed, kind == Dragoon, "{card:?} {kind:?}");
        }
    }
}

#[test]
fn r20_19_the_three_plain_army_wide_cards_change_every_kind() {
    for kind in UnitKind::ALL {
        let row = *unit_stats(kind);
        // Hardened Army and Munitions x 6/5, Forced March x 5/4.
        assert_eq!(
            with_army_card(Card::HardenedArmy, &[], kind),
            UnitStats {
                hp: row.hp.ratio(6, 5),
                ..row
            }
        );
        assert_eq!(
            with_army_card(Card::Munitions, &[], kind),
            UnitStats {
                damage: row.damage.ratio(6, 5),
                ..row
            }
        );
        assert_eq!(
            with_army_card(Card::ForcedMarch, &[], kind),
            UnitStats {
                move_speed: row.move_speed.ratio(5, 4),
                ..row
            }
        );
    }
    // 2,200 x 6/5, 210 x 6/5 and 140 x 5/4.
    assert_eq!(
        with_army_card(Card::HardenedArmy, &[], Sentinel).hp,
        whole(2_640)
    );
    assert_eq!(
        with_army_card(Card::Munitions, &[], Striker).damage,
        whole(252)
    );
    assert_eq!(
        with_army_card(Card::ForcedMarch, &[], Striker).move_speed,
        Fx::from_decimal(875, 10)
    );
}

#[test]
fn r20_19_combined_arms_adds_three_hundredths_for_each_kind_placed_up_to_six() {
    let striker = |packs: &[UnitKind]| {
        let stats = with_army_card(Card::CombinedArms, packs, Striker);
        assert_eq!(
            UnitStats {
                hp: unit_stats(Striker).hp,
                damage: unit_stats(Striker).damage,
                ..stats
            },
            *unit_stats(Striker),
        );
        (stats.hp, stats.damage)
    };
    // No pack, no kind.
    assert_eq!(striker(&[]), (whole(600), whole(210)));
    // One kind, however many packs: 600 x 103/100 = 618; 210 x 103/100 =
    // 216.3, raw 13,762,560 x 103 / 100 = 14,175,436.8, cut.
    let one = (whole(618), Fx::from_raw(14_175_436));
    assert_eq!(striker(&[Striker]), one);
    assert_eq!(striker(&[Ranger, Ranger, Ranger]), one);
    // Six kinds: x 118/100, 708 and 247.8 (raw 16,239,820.8); a seventh and
    // an eighth add nothing.
    let six = [Striker, Ranger, Chaff, Scout, Shield, Dragoon];
    let most = (whole(708), Fx::from_raw(16_239_820));
    assert_eq!(striker(&six), most);
    let mut eight = six.to_vec();
    eight.extend([Sentinel, Artillery]);
    assert_eq!(striker(&eight), most);
}

#[test]
fn r20_19_spearhead_changes_the_kind_with_the_most_packs_the_first_on_a_tie() {
    let changed = |packs: &[UnitKind]| -> Vec<UnitKind> {
        UnitKind::ALL
            .into_iter()
            .filter(|&kind| with_army_card(Card::Spearhead, packs, kind) != *unit_stats(kind))
            .collect()
    };
    assert!(changed(&[]).is_empty());
    assert_eq!(changed(&[Striker, Ranger, Ranger]), [Ranger]);
    // On a tie, the order of section 12.1 decides, not that of the packs.
    assert_eq!(changed(&[Ranger, Chaff, Striker]), [Striker]);
    assert_eq!(changed(&[Chaff, Ranger, Chaff, Ranger]), [Ranger]);
    // 850 x 5/4 = 1,062.5 and 185 x 5/4 = 231.25.
    let ranger = with_army_card(Card::Spearhead, &[Ranger], Ranger);
    assert_eq!(
        ranger,
        UnitStats {
            hp: Fx::from_decimal(10_625, 10),
            damage: Fx::from_decimal(23_125, 100),
            ..*unit_stats(Ranger)
        }
    );
}

#[test]
fn r20_19_cards_come_after_the_level_and_the_techs_in_the_order_taken() {
    // The rule's own examples: Hardened Frame, then Reinforced, then
    // Hardened Army; and Improved at level 2.
    let mut player = holder(
        &[
            held(Card::Reinforced, Some(Striker)),
            held(Card::HardenedArmy, None),
        ],
        &[],
    );
    player.techs = vec![OwnedTech {
        kind: Striker,
        tech: Tech::HardenedFrame,
    }];
    // 720, x 23/20 = 828, then x 6/5 = 993.6: raw 54,263,808 x 6 / 5 =
    // 65,116,569.6.
    assert_eq!(
        player_stats(&player, Striker, 1).hp,
        Fx::from_raw(65_116_569)
    );
    let improved = holder(&[held(Card::Improved, Some(Striker))], &[]);
    let stats = player_stats(&improved, Striker, 2);
    assert_eq!((stats.hp, stats.damage), (whole(1_440), whole(462)));

    // A flat change of a tech is scaled too: a level 2 Shield with Fortify
    // has 2,600 + 250 = 2,850, x 6/5 = 3,420; and Plated's 20 is the same
    // at every level: 80 + 15 + 20.
    let mut player = holder(
        &[
            held(Card::HardenedArmy, None),
            held(Card::Plated, Some(Shield)),
        ],
        &[],
    );
    player.techs = vec![OwnedTech {
        kind: Shield,
        tech: Tech::Fortify,
    }];
    let shield = player_stats(&player, Shield, 2);
    assert_eq!((shield.hp, shield.armour), (whole(3_420), whole(115)));

    // The order taken shows in the last digit: 7,208,960 x 103/100 =
    // 7,425,228 (.8 cut), x 23/20 = 8,539,012 (.2 cut); the other way
    // 8,290,304, then 8,539,013 (.12 cut).
    let arms = held(Card::CombinedArms, None);
    let reinforced = held(Card::Reinforced, Some(Chaff));
    let chaff_hp = |cards: &[HeldCard]| {
        let player = holder(cards, &[Chaff]);
        player_stats(&player, Chaff, 1).hp.raw()
    };
    assert_eq!(chaff_hp(&[arms, reinforced]), 8_539_012);
    assert_eq!(chaff_hp(&[reinforced, arms]), 8_539_013);
}

#[test]
fn r20_19_the_speeds_are_divided_after_the_cards() {
    // A Sentinel's 32.5 x 3/2 = 48.75 a second; raw 3,194,880 / 30 = 106,496.
    // The other way round, 2,129,920 / 30 = 70,997 (.33 cut), x 3/2 =
    // 106,495 (.5 cut), would give one less.
    let player = holder(&[held(Card::Swift, Some(Sentinel))], &[]);
    let sentinel = player_effective_stats(&player, Sentinel, 1);
    assert_eq!(sentinel.move_speed_per_tick, Fx::from_raw(106_496));
}

#[test]
fn r20_19_a_battle_is_created_with_the_stats_after_the_cards() {
    let cards = [
        held(Card::HardenedArmy, None),
        held(Card::Improved, Some(Striker)),
    ];
    let mut state = duel(&cards, &[Striker]);
    state.players[0]
        .packs
        .push(placed(Striker, 2, 100, point(300, 600)));
    // Player 1 has the same packs and no card.
    let mirror = |first: u32| UnitId::from_parts(Slot(1), first);
    state.players[1].packs = vec![
        PlacedPack {
            first_unit_id: mirror(1),
            ..placed(Striker, 1, 0, point(1_100, 300))
        },
        PlacedPack {
            first_unit_id: mirror(100),
            ..placed(Striker, 2, 0, point(1_100, 600))
        },
    ];

    let battle = create_battle(&state, 1);

    // 600 x 6/5 x 6/5 = 864 at level 1, 1,728 at level 2; Improved alone
    // changes the damage, 210 x 11/10.
    for (slot, level, hp, damage) in [
        (0, 1, 864, 231),
        (0, 2, 1_728, 462),
        (1, 1, 600, 210),
        (1, 2, 1_200, 420),
    ] {
        let units: Vec<_> = battle
            .units
            .iter()
            .filter(|unit| unit.owner == Slot(slot) && unit.level == level)
            .collect();
        assert_eq!(units.len(), 3);
        for unit in units {
            assert_eq!(unit.hp, whole(hp), "slot {slot}, level {level}");
            let stats = battle.stats_of(unit);
            assert_eq!((stats.max_hp, stats.damage), (whole(hp), whole(damage)));
        }
    }
    // The header's rows are those of level 1 for every kind, so a Chaff
    // spawned in the battle is changed as its kind is.
    let chaff = battle.players[0].stats[Chaff as usize];
    // 110 x 6/5.
    assert_eq!(chaff.max_hp, whole(132));
    for kind in UnitKind::ALL {
        for (player, in_battle) in state.players.iter().zip(&battle.players) {
            assert_eq!(
                in_battle.stats[kind as usize],
                player_effective_stats(player, kind, 1)
            );
        }
    }
}
