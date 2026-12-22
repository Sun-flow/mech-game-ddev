//! The numbers that are part of the interface of `sim`: they travel in
//! messages, files and the state digest, so they are fixed here against the
//! tables of SPECS.md. These tests call no placeholder.

use sim::{Fx, LayoutId, ProjectileKind, Slot, Tech, UnitId, UnitKind};

#[test]
fn unit_kinds_are_numbered_in_the_order_of_section_12_1() {
    let table = [
        (UnitKind::Striker, 0),
        (UnitKind::Sentinel, 1),
        (UnitKind::Ranger, 2),
        (UnitKind::Scout, 3),
        (UnitKind::Bruiser, 4),
        (UnitKind::Artillery, 5),
        (UnitKind::Chaff, 6),
        (UnitKind::Sniper, 7),
        (UnitKind::Skirmisher, 8),
        (UnitKind::Dragoon, 9),
        (UnitKind::Berserker, 10),
        (UnitKind::Shield, 11),
        (UnitKind::Interceptor, 12),
        (UnitKind::Echo, 13),
        (UnitKind::Seeder, 14),
        (UnitKind::Summoner, 15),
        (UnitKind::Thrall, 16),
    ];
    // Sixteen kinds can be bought; the Thrall is the spawned kind (R21.12).
    assert_eq!(UnitKind::COUNT, 16);
    assert_eq!(UnitKind::TOTAL, 17);
    assert_eq!(table.len(), UnitKind::TOTAL);
    for (index, (kind, number)) in table.into_iter().enumerate() {
        assert_eq!(kind as u8, number, "{kind:?}");
        assert_eq!(UnitKind::EVERY[index], kind, "EVERY[{index}]");
        if index < UnitKind::COUNT {
            assert_eq!(UnitKind::ALL[index], kind, "ALL[{index}]");
        }
    }
    assert_eq!(UnitKind::from_number(15), Some(UnitKind::Summoner));
    assert_eq!(UnitKind::from_number(16), None);
}

#[test]
fn techs_are_numbered_as_in_section_12_3() {
    let table = [
        (Tech::RangeBoost, 1),
        (Tech::ArmourBoost, 2),
        (Tech::SplashBoost, 3),
        (Tech::HardenedFrame, 4),
        (Tech::Overdrive, 5),
        (Tech::HighCaliber, 6),
        (Tech::RapidFire, 7),
        (Tech::Frenzy, 8),
        (Tech::Stabilizer, 9),
        (Tech::Barrier, 10),
        (Tech::ExpandBarrier, 11),
        (Tech::BlastRadius, 12),
        (Tech::Fortify, 13),
        (Tech::FortressMode, 14),
        (Tech::Pierce, 15),
        (Tech::Evasion, 16),
        (Tech::Cleave, 17),
        (Tech::SlowShells, 18),
        (Tech::Overwhelm, 19),
        (Tech::ArmourPierce, 20),
        (Tech::Lifesteal, 21),
        (Tech::DualWeapon, 22),
        (Tech::Entrench, 23),
        (Tech::TauntAura, 24),
        (Tech::Unstoppable, 25),
        (Tech::DeathThroes, 26),
        (Tech::Charge, 27),
        (Tech::Expendable, 28),
        (Tech::Scavenge, 29),
        (Tech::ReflectiveBarrier, 30),
        (Tech::FlakBurst, 31),
        (Tech::Aftershock, 32),
        (Tech::Toxin, 33),
        (Tech::IncendiaryRounds, 34),
        (Tech::IncendiaryCanisters, 35),
        (Tech::CryoCanisters, 36),
        (Tech::TwinLaunch, 37),
        (Tech::WideCanisters, 38),
        (Tech::LingeringGround, 39),
        (Tech::ChaffBay, 40),
        (Tech::FinalStand, 41),
        (Tech::Undying, 42),
        (Tech::Retribution, 43),
        (Tech::Elusive, 44),
        (Tech::ToxicSkin, 45),
        (Tech::BulkUp, 46),
        (Tech::Regeneration, 47),
        (Tech::RangedSpawns, 48),
        (Tech::SoulLink, 52),
    ];
    // 49 techs; the numbers run to 52, and 49 to 51 are kept
    // for techs that are not built yet (section 12.3).
    assert_eq!(Tech::COUNT, 52);
    assert_eq!(table.len(), 49);
    for (tech, number) in table {
        assert_eq!(tech as u8, number, "{tech:?}");
        assert_eq!(
            Tech::ALL[usize::from(number) - 1],
            tech,
            "ALL[{number} - 1]"
        );
        assert_eq!(Tech::from_number(number), Some(tech));
        assert!(!tech.is_reserved(), "{tech:?}");
    }
    let kept = Tech::ALL.iter().filter(|tech| tech.is_reserved());
    assert_eq!(
        kept.map(|tech| *tech as u8).collect::<Vec<_>>(),
        [49, 50, 51]
    );
}

#[test]
fn unit_kinds_have_the_lower_case_names_of_section_12_1() {
    // The "Kind" column of section 12.1, in lower case (section 13.2).
    let names = [
        "striker",
        "sentinel",
        "ranger",
        "scout",
        "bruiser",
        "artillery",
        "chaff",
        "sniper",
        "skirmisher",
        "dragoon",
        "berserker",
        "shield",
        "interceptor",
        "echo",
        "seeder",
        "summoner",
        "thrall",
    ];
    assert_eq!(UnitKind::NAMES, names);
    assert_eq!(UnitKind::NAMES[UnitKind::Chaff as usize], "chaff");
    for (kind, name) in UnitKind::EVERY.iter().zip(names) {
        assert_eq!(format!("{kind:?}").to_lowercase(), name);
    }
}

#[test]
fn techs_have_the_identifiers_of_section_12_3() {
    // The "Identifier" column of section 12.3.
    let identifiers = [
        "range_boost",
        "armour_boost",
        "splash_boost",
        "hardened_frame",
        "overdrive",
        "high_caliber",
        "rapid_fire",
        "frenzy",
        "stabilizer",
        "barrier",
        "expand_barrier",
        "blast_radius",
        "fortify",
        "fortress_mode",
        "pierce",
        "evasion",
        "cleave",
        "slow_shells",
        "overwhelm",
        "armour_pierce",
        "lifesteal",
        "dual_weapon",
        "entrench",
        "taunt_aura",
        "unstoppable",
        "death_throes",
        "charge",
        "expendable",
        "scavenge",
        "reflective_barrier",
        "flak_burst",
        "aftershock",
        "toxin",
        "incendiary_rounds",
        "incendiary_canisters",
        "cryo_canisters",
        "twin_launch",
        "wide_canisters",
        "lingering_ground",
        "chaff_bay",
        "final_stand",
        "undying",
        "retribution",
        "elusive",
        "toxic_skin",
        "bulk_up",
        "regeneration",
        "ranged_spawns",
        "reserved_49",
        "reserved_50",
        "reserved_51",
        "soul_link",
    ];
    assert_eq!(Tech::IDENTIFIERS, identifiers);
    assert_eq!(
        Tech::IDENTIFIERS[Tech::FlakBurst as usize - 1],
        "flak_burst"
    );
    // Each identifier is its variant's name in snake case.
    for (tech, identifier) in Tech::ALL.iter().zip(identifiers) {
        let variant = format!("{tech:?}").to_lowercase();
        assert_eq!(variant, identifier.replace('_', ""), "{tech:?}");
    }
}

#[test]
fn layouts_are_numbered_as_in_section_12_5() {
    assert_eq!(LayoutId::Duel as u8, 0);
    assert_eq!(LayoutId::Test8 as u8, 1);
    // Section 16.1: "Two rows join the table of layouts in section 12.5."
    assert_eq!(LayoutId::Ffa4 as u8, 2);
    assert_eq!(LayoutId::Rr8 as u8, 3);
}

#[test]
fn section_6_2_raw_is_the_value_times_65536() {
    assert_eq!(Fx::FRACTION_BITS, 16);
    assert_eq!(Fx::ZERO.raw(), 0);
    assert_eq!(Fx::ONE.raw(), 65_536);
    assert_eq!(Fx::MAX.raw(), i32::MAX);
    assert_eq!(Fx::MIN.raw(), i32::MIN);
    assert_eq!(Fx::from_raw(52_429).raw(), 52_429);
    assert_eq!(Fx::from_raw(-1).raw(), -1);
    assert!(Fx::from_raw(-1) < Fx::ZERO);
    assert!(Fx::from_raw(163_840) > Fx::ONE);
}

#[test]
fn projectile_kinds_are_numbered_as_in_section_6_5() {
    assert_eq!(ProjectileKind::Bullet as u8, 1);
    assert_eq!(ProjectileKind::Laser as u8, 2);
    assert_eq!(ProjectileKind::Rocket as u8, 3);
    assert_eq!(ProjectileKind::Pulse as u8, 4);
}

#[test]
fn r6_19_unit_id_ranges() {
    assert_eq!(UnitId::NONE, UnitId(0));
    assert_eq!(UnitId::COUNTER_BITS, 24);
    assert_eq!(UnitId::MAX_PACK_COUNTER, 8_388_607);
    // The first spawned unit of an owner has the counter 8,388,609.
    assert_eq!(UnitId::SPAWN_BASE + 1, 8_388_609);
}

#[test]
fn r6_17_there_are_eight_slots() {
    assert_eq!(Slot::COUNT, 8);
}
