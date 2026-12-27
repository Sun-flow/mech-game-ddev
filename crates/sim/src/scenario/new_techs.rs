//! `tech-NAME`: one small scenario for each of techs 41 to 47 (SPECS.md
//! sections 13.8 and 21.6), in which it is seen to fire.
//!
//! Each is a duel without walls. Player 0 owns the one tech, for every kind
//! that may have it, and has the packs of `left`; player 1 owns none and
//! has those of `right`. The two columns stand 100 from the middle line of
//! the arena, as in the `kinds` scenarios.

use super::Scenario;
use super::armies::own_techs;
use super::golden::{MIDDLE_Y, place_column, to_the_end};
use crate::data::{LayoutId, Tech, UnitKind, WallLayoutId, tech_row};
use crate::num::Slot;
use crate::rules::new_match;

use UnitKind::{Berserker, Bruiser, Dragoon, Ranger, Scout, Seeder, Sentinel, Striker};

/// One `tech-NAME` scenario.
struct TechSolo {
    name: &'static str,
    tech: Tech,
    left: &'static [UnitKind],
    right: &'static [UnitKind],
}

/// The scenarios, in the order of the techs' numbers. The n-th has round
/// seed 300 + n.
const TECH_SOLOS: [TechSolo; 7] = [
    TechSolo {
        name: "tech-final-stand",
        tech: Tech::FinalStand,
        left: &[Berserker, Berserker],
        right: &[Striker, Striker, Striker, Striker],
    },
    TechSolo {
        name: "tech-undying",
        tech: Tech::Undying,
        left: &[Berserker, Berserker],
        right: &[Striker, Striker, Striker, Striker],
    },
    // Only an enemy within the Berserker's reach can be countered.
    TechSolo {
        name: "tech-retribution",
        tech: Tech::Retribution,
        left: &[Berserker, Berserker],
        right: &[Bruiser, Bruiser, Bruiser, Bruiser],
    },
    // Shots and blows: Elusive dodges both.
    TechSolo {
        name: "tech-elusive",
        tech: Tech::Elusive,
        left: &[Scout, Scout, Scout],
        right: &[Striker, Bruiser, Bruiser, Striker],
    },
    // Struck from afar and from beside it.
    TechSolo {
        name: "tech-toxic-skin",
        tech: Tech::ToxicSkin,
        left: &[Bruiser, Bruiser, Bruiser],
        right: &[Striker, Bruiser, Bruiser, Striker],
    },
    // Slow enough a fight that some Bruiser outlives its ten seconds.
    TechSolo {
        name: "tech-bulk-up",
        tech: Tech::BulkUp,
        left: &[Bruiser, Bruiser, Bruiser],
        right: &[Sentinel, Sentinel, Sentinel],
    },
    // The four kinds that may have it.
    TechSolo {
        name: "tech-regeneration",
        tech: Tech::Regeneration,
        left: &[Bruiser, Sentinel, Dragoon, Seeder],
        right: &[Ranger, Ranger, Striker, Striker, Ranger],
    },
];

/// The names of the scenarios, in the order they are listed.
pub(super) fn names() -> impl Iterator<Item = &'static str> {
    TECH_SOLOS.iter().map(|solo| solo.name)
}

/// Builds the scenario called `name`, or `None` for another name.
pub(super) fn build(name: &str) -> Option<Scenario> {
    let (n, solo) = (1u64..).zip(&TECH_SOLOS).find(|(_, s)| s.name == name)?;
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    for &kind in tech_row(solo.tech).applies_to {
        own_techs(&mut state, Slot(0), kind, &[solo.tech]);
    }
    place_column(&mut state, Slot(0), solo.left, (900, MIDDLE_Y), 120, false);
    place_column(
        &mut state,
        Slot(1),
        solo.right,
        (1_100, MIDDLE_Y),
        120,
        false,
    );
    Some(to_the_end(solo.name, &state, 300 + n))
}
