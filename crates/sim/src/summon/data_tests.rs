//! AC139: the data tables hold the Summoner's and the Thrall's rows, the
//! Summoner's pack and techs 48 to 53 as SPECS.md sections 12.1 to 12.4
//! give them, and a plan or a ban naming the Thrall is rejected.

use crate::data::{
    ProjectileKind, Stat, StatChange, Tech, TechType, UnitKind, pack, packs, rule_constants,
    tech_row, techs_for, tier_of, unit_stats, unit_value_of,
};
use crate::num::Fx;
use crate::num::{UnitId, Vec2};
use crate::rules::{
    PlanError, PlanFault, PlannedPack, PlannedTech, RoundPlan, TechFault, kill_experience,
    new_match, pack_experience, validate_ban_list, validate_plan,
};
use crate::testing::{point, whole};
use crate::{LayoutId, Slot, WallLayoutId};

/// A pack of a plan, not rotated, whose first unit has `counter` in the ID
/// range of `slot`.
fn planned_pack(kind: UnitKind, slot: u8, counter: u32, centre: Vec2) -> PlannedPack {
    PlannedPack {
        kind: kind as u8,
        centre,
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
    }
}

fn planned_tech(kind: UnitKind, tech: Tech) -> PlannedTech {
    PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    }
}

fn plan(packs: &[PlannedPack], techs: &[PlannedTech]) -> RoundPlan {
    RoundPlan {
        packs: packs.to_vec(),
        techs: techs.to_vec(),
        ..RoundPlan::default()
    }
}

#[test]
fn ac139_the_summoners_row_is_that_of_section_12_1() {
    let row = unit_stats(UnitKind::Summoner);
    assert_eq!(row.hp, whole(1_200));
    assert_eq!(row.damage, whole(0));
    assert_eq!(row.range, whole(200));
    assert_eq!(row.min_range, whole(0));
    assert_eq!(row.attacks_per_second, whole(0));
    assert_eq!(row.projectile, Some(ProjectileKind::Summon));
    assert_eq!(row.projectile_speed, whole(0));
    assert_eq!(row.move_speed, whole(30));
    assert_eq!(row.radius, whole(15));
    assert_eq!(row.armour, whole(0));
    assert_eq!(row.splash_radius, whole(0));
    assert_eq!((row.barrier_radius, row.barrier_hp), (whole(0), whole(0)));
}

#[test]
fn ac139_the_thralls_row_is_that_of_section_12_1() {
    let row = unit_stats(UnitKind::Thrall);
    assert_eq!(row.hp, whole(400));
    assert_eq!(row.damage, whole(120));
    assert_eq!(row.range, whole(30));
    assert_eq!(row.min_range, whole(0));
    assert_eq!(row.attacks_per_second, Fx::from_decimal(5, 10));
    assert_eq!(row.projectile, None);
    assert_eq!(row.projectile_speed, whole(0));
    assert_eq!(row.move_speed, whole(65));
    assert_eq!(row.radius, whole(6));
    assert_eq!(row.armour, whole(0));
    assert_eq!(row.splash_radius, whole(0));
    assert_eq!((row.barrier_radius, row.barrier_hp), (whole(0), whole(0)));
}

/// Section 12.13, the Thrall's row: its rate, its interval, its move per
/// tick and its damage per second; it has no pack, so no pack HP.
#[test]
fn the_thralls_derived_values_are_those_of_section_12_13() {
    let row = unit_stats(UnitKind::Thrall);
    assert_eq!(row.attacks_per_second.raw(), 32_768);
    assert_eq!((Fx::from_int(30) / row.attacks_per_second).raw(), 3_932_160);
    assert_eq!(row.move_speed.div_int(30).raw(), 141_994);
    assert_eq!(row.damage * row.attacks_per_second, whole(60));
    assert_eq!(unit_value_of(UnitKind::Thrall), 15);
}

#[test]
fn ac139_the_summoners_pack_is_the_last_row_of_section_12_2() {
    let row = pack(UnitKind::Summoner);
    assert_eq!(row.kind, UnitKind::Summoner);
    assert_eq!((row.rows, row.columns, row.size), (1, 1, 1));
    assert_eq!((row.cost, row.tier, row.unit_value), (300, 3, 300));
    assert_eq!(row.spacing, Fx::from_decimal(375, 10));
    assert_eq!((row.width, row.height), (whole(30), whole(30)));
    assert_eq!(packs().len(), 16);
    assert_eq!(packs()[15].kind, UnitKind::Summoner);
    // Its death gives its pack's whole experience (R21.12).
    assert_eq!(pack_experience(UnitKind::Summoner), 1_080);
    assert_eq!(kill_experience(UnitKind::Summoner, 1), 1_080);
}

/// R21.13: the Thrall has no pack; where a rule reads a pack's numbers it
/// reads 15, tier 1 and 30 experience x its level (section 12.4).
#[test]
fn ac139_the_thrall_has_no_pack_and_its_three_numbers_are_those_of_section_12_4() {
    assert!(packs().iter().all(|row| row.kind != UnitKind::Thrall));
    let constants = rule_constants();
    assert_eq!(constants.thrall_unit_value, 15);
    assert_eq!(constants.thrall_tier, 1);
    assert_eq!(constants.thrall_experience, 30);
    assert_eq!(unit_value_of(UnitKind::Thrall), 15);
    assert_eq!(tier_of(UnitKind::Thrall), 1);
    assert_eq!(kill_experience(UnitKind::Thrall, 1), 30);
    assert_eq!(kill_experience(UnitKind::Thrall, 2), 60);
    assert_eq!(kill_experience(UnitKind::Thrall, 3), 90);
    // A Skirmisher's (section 12.4).
    assert_eq!(kill_experience(UnitKind::Skirmisher, 1), 30);
    // Every kind with a pack reads its pack's numbers.
    for kind in UnitKind::ALL {
        assert_eq!(tier_of(kind), pack(kind).tier, "{kind:?}");
        assert_eq!(unit_value_of(kind), pack(kind).unit_value, "{kind:?}");
    }
}

#[test]
fn the_numbers_of_summoning_and_soul_link_are_those_of_section_12_4() {
    let constants = rule_constants();
    assert_eq!(constants.summon_ticks, 300);
    assert_eq!(constants.swift_summoning_ticks, 30);
    assert_eq!(
        [0, 1, 2, 3].map(|level| constants.summoning_ticks(level)),
        [300, 270, 240, 210]
    );
    assert_eq!(
        (
            constants.soul_link_per_spawn.n,
            constants.soul_link_per_spawn.d
        ),
        (1, 20)
    );
}

#[test]
fn ac139_tech_48_is_ranged_spawns_a_stat_tech_of_the_summoner_that_changes_the_thralls_row() {
    let tech = Tech::RangedSpawns;
    assert_eq!(tech as u8, 48);
    assert_eq!(tech.identifier(), "ranged_spawns");
    assert_eq!(Tech::from_number(48), Some(tech));
    assert_eq!(tech.levels(), 1);
    let row = tech_row(tech);
    assert_eq!(row.tech, tech);
    assert_eq!(row.tech_type, TechType::Stat);
    assert_eq!(row.applies_to, [UnitKind::Summoner]);
    // Nothing of the Summoner's (R21.15).
    assert!(row.changes_for(UnitKind::Summoner).is_empty());
    assert_eq!(
        row.changes_for(UnitKind::Thrall),
        [
            StatChange::Set(Stat::AttackRange, whole(140)),
            StatChange::Shoots(ProjectileKind::Bullet),
            StatChange::Set(Stat::ProjectileSpeed, whole(175)),
        ]
    );
}

#[test]
fn ac139_tech_52_is_soul_link_a_behaviour_tech_of_the_summoner() {
    let tech = Tech::SoulLink;
    assert_eq!(tech as u8, 52);
    assert_eq!(tech.identifier(), "soul_link");
    assert_eq!(Tech::from_number(52), Some(tech));
    assert_eq!(tech.levels(), 1);
    let row = tech_row(tech);
    assert_eq!(row.tech_type, TechType::Behaviour);
    assert_eq!(row.applies_to, [UnitKind::Summoner]);
    assert!(row.stat_changes.is_empty());
    assert!(row.kind_changes.is_empty());
}

/// Section 12.3: the Summoner has Armour, Hardened Frame and High-Caliber,
/// with their three levels, its five own of one level and Swift Summoning
/// with three (A281); the Thrall has none.
#[test]
fn ac139_the_summoner_has_nine_techs_and_the_thrall_none() {
    assert_eq!(
        techs_for(UnitKind::Summoner),
        [
            Tech::ArmourBoost,
            Tech::HardenedFrame,
            Tech::HighCaliber,
            Tech::RangedSpawns,
            Tech::Necromancy,
            Tech::AcidicRetort,
            Tech::HealingSpawns,
            Tech::SoulLink,
            Tech::SwiftSummoning,
        ]
    );
    for tech in [
        Tech::ArmourBoost,
        Tech::HardenedFrame,
        Tech::HighCaliber,
        Tech::SwiftSummoning,
    ] {
        assert_eq!(tech.levels(), 3, "{tech:?}");
    }
    assert!(techs_for(UnitKind::Thrall).is_empty());
    for tech in Tech::ALL {
        assert!(!tech.applies_to(UnitKind::Thrall), "{tech:?}");
    }
}

/// Section 12.3, rows 49 to 51: behaviour techs of the Summoner alone, of one
/// level, that change no number.
#[test]
fn section_12_3_techs_49_to_51_are_behaviour_techs_of_the_summoner() {
    let rows = [
        (Tech::Necromancy, 49, "necromancy"),
        (Tech::AcidicRetort, 50, "acidic_retort"),
        (Tech::HealingSpawns, 51, "healing_spawns"),
    ];
    for (tech, number, identifier) in rows {
        assert_eq!(tech as u8, number);
        assert_eq!(tech.identifier(), identifier);
        assert_eq!(Tech::from_number(number), Some(tech));
        assert_eq!(tech.levels(), 1);
        let row = tech_row(tech);
        assert_eq!(row.tech, tech);
        assert_eq!(row.tech_type, TechType::Behaviour);
        assert_eq!(row.applies_to, [UnitKind::Summoner]);
        assert!(row.stat_changes.is_empty());
        assert!(row.kind_changes.is_empty());
    }
    assert_eq!(Tech::from_number(54), None);
}

/// Section 12.3, row 53 (A281): a behaviour tech of the Summoner alone, with
/// three levels, that changes no stat: R21.14 reads its level.
#[test]
fn section_12_3_tech_53_is_swift_summoning_a_behaviour_tech_with_three_levels() {
    let tech = Tech::SwiftSummoning;
    assert_eq!(tech as u8, 53);
    assert_eq!(tech.identifier(), "swift_summoning");
    assert_eq!(Tech::from_number(53), Some(tech));
    assert_eq!(tech.levels(), 3);
    let row = tech_row(tech);
    assert_eq!(row.tech, tech);
    assert_eq!(row.tech_type, TechType::Behaviour);
    assert_eq!(row.applies_to, [UnitKind::Summoner]);
    assert!(row.stat_changes.is_empty());
    assert!(row.kind_changes.is_empty());
    for level in 1..=3 {
        for kind in [UnitKind::Summoner, UnitKind::Thrall] {
            assert!(crate::data::changes_at_level(tech, kind, level).is_empty());
        }
    }
}

fn rejected(fault: PlanFault, index: u32) -> Result<u32, PlanError> {
    Err(PlanError {
        fault,
        index: Some(index),
    })
}

/// AC139, R8.22 step 1: a plan may name kinds 0 to 15; the Thrall's 16 is
/// rejected as an unknown kind, the Summoner's 15 is bought.
#[test]
fn ac139_a_plan_that_names_the_thrall_is_rejected_and_one_that_names_the_summoner_is_not() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    state.players[0].gold = 1_000;
    let centre = point(400, 480);

    let summoner = planned_pack(UnitKind::Summoner, 0, 1, centre);
    assert_eq!(summoner.kind, 15);
    assert_eq!(
        validate_plan(&state, Slot(0), &plan(&[summoner], &[])),
        Ok(700)
    );

    let mut thrall = summoner;
    thrall.kind = UnitKind::Thrall as u8;
    assert_eq!(thrall.kind, 16);
    assert_eq!(thrall.kind(), None);
    assert_eq!(thrall.pack_box(), None);
    assert_eq!(
        validate_plan(&state, Slot(0), &plan(&[thrall], &[])),
        rejected(PlanFault::Kind, 0)
    );
    // After a valid pack, the index is the Thrall's.
    let mut second = planned_pack(UnitKind::Summoner, 0, 2, point(400, 300));
    second.kind = 16;
    assert_eq!(
        validate_plan(&state, Slot(0), &plan(&[summoner, second], &[])),
        rejected(PlanFault::Kind, 1)
    );
}

/// R8.22 step 4: no tech is bought for the Thrall, and the Summoner's own
/// five are bought once, for it alone.
#[test]
fn ac139_a_plan_cannot_buy_a_tech_for_the_thrall_and_buys_the_summoners_five_once() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    state.players[0].gold = 10_000;
    let not_for_kind = rejected(PlanFault::Tech(TechFault::NotForKind), 0);

    for tech in Tech::ALL {
        let mut for_the_thrall = planned_tech(UnitKind::Summoner, tech);
        for_the_thrall.kind = 16;
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[for_the_thrall])),
            not_for_kind,
            "{tech:?}"
        );
    }

    // The Summoner's own five: 200 gold for the first and 200 more for each
    // after it (R8.22), 3,000 in all.
    let own = [
        Tech::RangedSpawns,
        Tech::Necromancy,
        Tech::AcidicRetort,
        Tech::HealingSpawns,
        Tech::SoulLink,
    ];
    let bought = own.map(|tech| planned_tech(UnitKind::Summoner, tech));
    assert_eq!(bought.map(|entry| entry.tech), [48, 49, 50, 51, 52]);
    assert!(bought.iter().all(|entry| entry.kind == 15));
    assert_eq!(
        validate_plan(&state, Slot(0), &plan(&[], &bought)),
        Ok(7_000)
    );
    for (entry, tech) in bought.into_iter().zip(own) {
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[entry, entry])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), 1),
            "{tech:?}"
        );
        // It is a tech of no other kind.
        for kind in UnitKind::ALL {
            if kind != UnitKind::Summoner {
                assert_eq!(
                    validate_plan(&state, Slot(0), &plan(&[], &[planned_tech(kind, tech)])),
                    not_for_kind,
                    "{tech:?} for {kind:?}"
                );
            }
        }
    }
}

/// AC139, R8.29: a ban list may name kinds 0 to 15; the Thrall's 16 is an
/// unknown kind.
#[test]
fn ac139_a_ban_that_names_the_thrall_is_rejected_and_the_summoner_can_be_banned() {
    assert_eq!(validate_ban_list(&[15]), Ok(vec![UnitKind::Summoner]));
    let at = |index| {
        Err(PlanError {
            fault: PlanFault::BanList,
            index: Some(index),
        })
    };
    assert_eq!(validate_ban_list(&[16]), at(0));
    assert_eq!(validate_ban_list(&[15, 16]), at(1));
    assert_eq!(validate_ban_list(&[17]), at(0));
}
