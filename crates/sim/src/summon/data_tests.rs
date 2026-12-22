//! AC139: the data tables hold the Summoner's and the Thrall's rows, the
//! Summoner's pack and techs 48 and 52 as SPECS.md sections 12.1 to 12.4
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
        levels: Vec::new(),
    }
}

/// The numbers section 12.3 keeps for techs it does not hold yet.
const KEPT: [u8; 10] = [41, 42, 43, 44, 45, 46, 47, 49, 50, 51];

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
    assert_eq!(row.move_speed, whole(60));
    assert_eq!(row.radius, whole(15));
    assert_eq!(row.armour, whole(0));
    assert_eq!(row.splash_radius, whole(0));
    assert_eq!((row.barrier_radius, row.barrier_hp), (whole(0), whole(0)));
}

#[test]
fn ac139_the_thralls_row_is_that_of_section_12_1() {
    let row = unit_stats(UnitKind::Thrall);
    assert_eq!(row.hp, whole(300));
    assert_eq!(row.damage, whole(45));
    assert_eq!(row.range, whole(30));
    assert_eq!(row.min_range, whole(0));
    assert_eq!(row.attacks_per_second, Fx::from_decimal(10, 10));
    assert_eq!(row.projectile, None);
    assert_eq!(row.projectile_speed, whole(0));
    assert_eq!(row.move_speed, whole(130));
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
    assert_eq!(row.attacks_per_second.raw(), 65_536);
    assert_eq!((Fx::from_int(30) / row.attacks_per_second).raw(), 1_966_080);
    assert_eq!(row.move_speed.div_int(30).raw(), 283_989);
    assert_eq!(row.damage * row.attacks_per_second, whole(45));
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
    assert_eq!(constants.summon_ticks, 210);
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
            StatChange::Set(Stat::ProjectileSpeed, whole(350)),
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
/// with their three levels, and its two own; the Thrall has none.
#[test]
fn ac139_the_summoner_has_five_techs_and_the_thrall_none() {
    assert_eq!(
        techs_for(UnitKind::Summoner),
        [
            Tech::ArmourBoost,
            Tech::HardenedFrame,
            Tech::HighCaliber,
            Tech::RangedSpawns,
            Tech::SoulLink,
        ]
    );
    for tech in [Tech::ArmourBoost, Tech::HardenedFrame, Tech::HighCaliber] {
        assert_eq!(tech.levels(), 3, "{tech:?}");
    }
    assert!(techs_for(UnitKind::Thrall).is_empty());
    for tech in Tech::ALL {
        assert!(!tech.applies_to(UnitKind::Thrall), "{tech:?}");
    }
}

/// Section 12.3: the numbers 41 to 47 and 49 to 51 are kept: no kind can
/// buy one, and every other number is a tech of the table.
#[test]
fn the_numbers_section_12_3_keeps_can_be_bought_for_no_kind() {
    assert_eq!(Tech::COUNT, 52);
    for tech in Tech::ALL {
        let kept = KEPT.contains(&(tech as u8));
        assert_eq!(tech.is_reserved(), kept, "{tech:?}");
        if kept {
            assert_eq!(tech.identifier(), format!("reserved_{}", tech as u8));
            assert_eq!(tech.levels(), 1);
            for kind in UnitKind::EVERY {
                assert!(!tech.applies_to(kind), "{tech:?} for {kind:?}");
            }
        }
    }
    assert_eq!(
        Tech::ALL.iter().filter(|tech| !tech.is_reserved()).count(),
        42
    );
    for (index, tech) in Tech::ALL.into_iter().enumerate() {
        assert_eq!(tech as usize, index + 1);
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

/// R8.22 step 4: no tech is bought for the Thrall, a kept number is bought
/// for no kind, and the Summoner's own two are bought once.
#[test]
fn ac139_a_plan_cannot_buy_a_tech_for_the_thrall_or_a_kept_number() {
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
    for number in KEPT {
        for kind in UnitKind::ALL {
            let mut kept = planned_tech(kind, Tech::RangeBoost);
            kept.tech = number;
            assert_eq!(
                validate_plan(&state, Slot(0), &plan(&[], &[kept])),
                not_for_kind,
                "tech {number} for {kind:?}"
            );
        }
    }

    // Ranged Spawns and Soul Link: 200 and 400 gold, each once.
    let ranged = planned_tech(UnitKind::Summoner, Tech::RangedSpawns);
    let link = planned_tech(UnitKind::Summoner, Tech::SoulLink);
    assert_eq!((ranged.kind, ranged.tech), (15, 48));
    assert_eq!((link.kind, link.tech), (15, 52));
    assert_eq!(
        validate_plan(&state, Slot(0), &plan(&[], &[ranged, link])),
        Ok(9_400)
    );
    assert_eq!(
        validate_plan(&state, Slot(0), &plan(&[], &[ranged, ranged])),
        rejected(PlanFault::Tech(TechFault::AlreadyOwned), 1)
    );
    // Neither is a tech of another kind.
    let for_a_striker = planned_tech(UnitKind::Striker, Tech::SoulLink);
    assert_eq!(
        validate_plan(&state, Slot(0), &plan(&[], &[for_a_striker])),
        not_for_kind
    );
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
