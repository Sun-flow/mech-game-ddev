//! The golden set of section 13.8, whose exact contents the build chooses:
//! each kind against three others, every tech in use, each wall layout, and
//! eight teams on `test-8`. Every one of them runs until its battle ends:
//! at the latest the longest battle of section 12.4.
//!
//! The packs are placed as a player's are (R8.22, R8.23), but without the
//! checks of placement (section 9.3); every one stands well inside its own
//! deploy zone and clear of the blocked cells of the walls.

use super::Scenario;
use super::armies::{own_every_tech_of, place_pack, point};
use crate::data::{LayoutId, UnitKind, WallLayoutId, layout, pack, rule_constants};
use crate::num::{Fx, Slot, Vec2};
use crate::rules::{MatchState, new_match};
use crate::state::create_battle;

use UnitKind::{
    Artillery, Berserker, Bruiser, Chaff, Dragoon, Interceptor, Ranger, Scout, Sentinel, Shield,
    Skirmisher, Sniper, Striker,
};

/// One `kinds-A-vs-B` scenario: slot 0 has packs of `left` only, slot 1
/// packs of `right` only.
struct KindDuel {
    name: &'static str,
    left: UnitKind,
    right: UnitKind,
}

const fn duel(name: &'static str, left: UnitKind, right: UnitKind) -> KindDuel {
    KindDuel { name, left, right }
}

/// Each kind against the three kinds that follow it in the order of section
/// 12.1, wrapping round from Interceptor to Striker. So each kind meets six
/// others: three on each side.
const KIND_DUELS: [KindDuel; 39] = [
    duel("kinds-striker-vs-sentinel", Striker, Sentinel),
    duel("kinds-striker-vs-ranger", Striker, Ranger),
    duel("kinds-striker-vs-scout", Striker, Scout),
    duel("kinds-sentinel-vs-ranger", Sentinel, Ranger),
    duel("kinds-sentinel-vs-scout", Sentinel, Scout),
    duel("kinds-sentinel-vs-bruiser", Sentinel, Bruiser),
    duel("kinds-ranger-vs-scout", Ranger, Scout),
    duel("kinds-ranger-vs-bruiser", Ranger, Bruiser),
    duel("kinds-ranger-vs-artillery", Ranger, Artillery),
    duel("kinds-scout-vs-bruiser", Scout, Bruiser),
    duel("kinds-scout-vs-artillery", Scout, Artillery),
    duel("kinds-scout-vs-chaff", Scout, Chaff),
    duel("kinds-bruiser-vs-artillery", Bruiser, Artillery),
    duel("kinds-bruiser-vs-chaff", Bruiser, Chaff),
    duel("kinds-bruiser-vs-sniper", Bruiser, Sniper),
    duel("kinds-artillery-vs-chaff", Artillery, Chaff),
    duel("kinds-artillery-vs-sniper", Artillery, Sniper),
    duel("kinds-artillery-vs-skirmisher", Artillery, Skirmisher),
    duel("kinds-chaff-vs-sniper", Chaff, Sniper),
    duel("kinds-chaff-vs-skirmisher", Chaff, Skirmisher),
    duel("kinds-chaff-vs-dragoon", Chaff, Dragoon),
    duel("kinds-sniper-vs-skirmisher", Sniper, Skirmisher),
    duel("kinds-sniper-vs-dragoon", Sniper, Dragoon),
    duel("kinds-sniper-vs-berserker", Sniper, Berserker),
    duel("kinds-skirmisher-vs-dragoon", Skirmisher, Dragoon),
    duel("kinds-skirmisher-vs-berserker", Skirmisher, Berserker),
    duel("kinds-skirmisher-vs-shield", Skirmisher, Shield),
    duel("kinds-dragoon-vs-berserker", Dragoon, Berserker),
    duel("kinds-dragoon-vs-shield", Dragoon, Shield),
    duel("kinds-dragoon-vs-interceptor", Dragoon, Interceptor),
    duel("kinds-berserker-vs-shield", Berserker, Shield),
    duel("kinds-berserker-vs-interceptor", Berserker, Interceptor),
    duel("kinds-berserker-vs-striker", Berserker, Striker),
    duel("kinds-shield-vs-interceptor", Shield, Interceptor),
    duel("kinds-shield-vs-striker", Shield, Striker),
    duel("kinds-shield-vs-sentinel", Shield, Sentinel),
    duel("kinds-interceptor-vs-striker", Interceptor, Striker),
    duel("kinds-interceptor-vs-sentinel", Interceptor, Sentinel),
    duel("kinds-interceptor-vs-ranger", Interceptor, Ranger),
];

/// `techs-KIND` for each kind, in the order of section 12.1.
const TECH_TRIALS: [&str; UnitKind::COUNT] = [
    "techs-striker",
    "techs-sentinel",
    "techs-ranger",
    "techs-scout",
    "techs-bruiser",
    "techs-artillery",
    "techs-chaff",
    "techs-sniper",
    "techs-skirmisher",
    "techs-dragoon",
    "techs-berserker",
    "techs-shield",
    "techs-interceptor",
];

/// `walls-N` for wall layouts 1 to 5.
const WALL_TRIALS: [&str; WallLayoutId::MAX as usize] =
    ["walls-1", "walls-2", "walls-3", "walls-4", "walls-5"];

/// Eight teams on `test-8`.
const FFA_8: &str = "ffa-8";

/// The gold each side of a `kinds-A-vs-B` scenario spends on packs.
const KIND_DUEL_GOLD: u32 = 600;

/// The names of the golden set, in the order they are listed.
pub(super) fn names() -> Vec<&'static str> {
    let mut names = vec![FFA_8];
    names.extend(KIND_DUELS.iter().map(|duel| duel.name));
    names.extend(TECH_TRIALS);
    names.extend(WALL_TRIALS);
    names
}

/// Builds the golden scenario called `name`, or `None` for another name.
pub(super) fn build(name: &str) -> Option<Scenario> {
    if name == FFA_8 {
        return Some(ffa_8());
    }
    if let Some((n, duel)) = (1u64..).zip(&KIND_DUELS).find(|(_, d)| d.name == name) {
        return Some(kind_duel(duel, n));
    }
    if let Some((kind, name)) = UnitKind::ALL
        .into_iter()
        .zip(TECH_TRIALS)
        .find(|(_, t)| *t == name)
    {
        return Some(tech_trial(name, kind));
    }
    let (number, name) = (1u8..).zip(WALL_TRIALS).find(|(_, w)| *w == name)?;
    Some(wall_trial(name, WallLayoutId(number)))
}

/// A scenario that runs until its battle is over.
fn to_the_end(name: &'static str, match_state: &MatchState, round_seed: u64) -> Scenario {
    Scenario {
        name,
        ticks: rule_constants().longest_battle_ticks,
        state: create_battle(match_state, round_seed),
    }
}

/// Places `kinds` for `slot` in one column at `x`, centred on y = 840 (the
/// middle of the duel arena), `gap` apart.
fn place_column(
    state: &mut MatchState,
    slot: Slot,
    kinds: &[UnitKind],
    x: i32,
    gap: i32,
    rotated: bool,
) {
    // At most 6 packs, so these are small whole numbers.
    let count = kinds.len() as i32;
    for (&kind, i) in kinds.iter().zip(0i32..) {
        let y = 840 + gap * i - gap * (count - 1) / 2;
        place_pack(state, slot, kind, point(x, y), rotated);
    }
}

/// `kinds-A-vs-B`: no walls; each side spends 600 gold on packs of its one
/// kind (6 packs of a tier-1 kind, 3 of tier 2, 2 of tier 3), in a column
/// 100 from the middle line of the arena; the n-th duel has round seed n.
fn kind_duel(duel: &KindDuel, n: u64) -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    for (slot, kind, x) in [(Slot(0), duel.left, 380), (Slot(1), duel.right, 580)] {
        let packs = KIND_DUEL_GOLD / pack(kind).cost;
        let kinds = vec![kind; packs as usize];
        place_column(&mut state, slot, &kinds, x, 60, false);
    }
    to_the_end(duel.name, &state, n)
}

/// `techs-KIND`: no walls; slot 0 owns every tech of KIND and has three
/// rotated packs of it; slot 1, with no techs, has a pack each of Strikers,
/// Artillery, Chaff and Bruisers, so that the techs meet bullets, rockets,
/// melee and kills. Round seed 101 + the kind's number.
fn tech_trial(name: &'static str, kind: UnitKind) -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    own_every_tech_of(&mut state, Slot(0), kind);
    place_column(&mut state, Slot(0), &[kind; 3], 380, 150, true);
    place_column(
        &mut state,
        Slot(1),
        &[Striker, Artillery, Chaff, Bruiser],
        600,
        100,
        false,
    );
    to_the_end(name, &state, 101 + u64::from(kind as u8))
}

/// `walls-N`: wall layout N; each side has one pack of every kind, in two
/// columns far from the walls, slot 1 the mirror image of slot 0; no techs.
/// Round seed 200 + N.
fn wall_trial(name: &'static str, walls: WallLayoutId) -> Scenario {
    let mut state = new_match(LayoutId::Duel, walls);
    for (i, kind) in (0i32..).zip(UnitKind::ALL) {
        // Pack i: column i % 2 (x = 120 or 300), row i / 2 (200 apart, the
        // second column 100 lower).
        let x = 120 + 180 * (i % 2);
        let y = 240 + 200 * (i / 2) + 100 * (i % 2);
        place_pack(&mut state, Slot(0), kind, point(x, y), false);
        place_pack(&mut state, Slot(1), kind, point(960 - x, y), false);
    }
    to_the_end(name, &state, 200 + u64::from(walls.0))
}

/// `ffa-8`: the `test-8` layout without walls; the player in slot s has a
/// pack of kind s and a pack of kind s + 8 (wrapping round at 13), placed
/// on the middle line of its deploy zone, 120 apart; no techs; round seed 8.
fn ffa_8() -> Scenario {
    let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
    for seat in layout(LayoutId::Test8).seats {
        let zone = seat.deploy_zone;
        let middle_x = zone.min.x + (zone.max.x - zone.min.x).div_int(2);
        let s = usize::from(seat.slot.0);
        let kinds = [UnitKind::ALL[s], UnitKind::ALL[(s + 8) % UnitKind::COUNT]];
        for (kind, y) in kinds.into_iter().zip([180, 300]) {
            let centre = Vec2 {
                x: middle_x,
                y: zone.min.y + Fx::from_int(y),
            };
            place_pack(&mut state, seat.slot, kind, centre, false);
        }
    }
    to_the_end(FFA_8, &state, 8)
}
