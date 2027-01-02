//! The golden set of section 13.8, whose exact contents the build chooses:
//! each kind against three others, every tech in use, each wall layout, and
//! eight teams on `test-8`; `ffa4-1`, the free-for-all battle section 16.9
//! adds; `cards-1`, the cards that act on a whole army or change a kind's
//! stats; `variants-1`, every variant card; `beacon-1`, a duel with beacons
//! (R20.25); and `summoners-1`, Summoners that copy the dead (R21.16). Every
//! one of them runs until its battle ends: at the latest the longest battle
//! of section 12.4.
//!
//! The packs are placed as a player's are (R8.22, R8.23), but without the
//! checks of placement (section 9.3); every one stands well inside its own
//! deploy zone and clear of the blocked cells of the walls.

use super::Scenario;
use super::armies::{FIFTEEN_KINDS, hold_cards, own_every_tech_of, own_techs, place_pack, point};
use crate::data::{
    Card, CardCategory, LayoutId, Tech, UnitKind, WallLayoutId, cards, layout, pack, rule_constants,
};
use crate::num::{Fx, Slot, Vec2};
use crate::rules::{HeldCard, MatchState, PlannedBeacon, new_match};
use crate::state::create_battle;

use UnitKind::{
    Artillery, Berserker, Bruiser, Chaff, Dragoon, Echo, Interceptor, Ranger, Scout, Seeder,
    Sentinel, Shield, Skirmisher, Sniper, Striker, Summoner,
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

/// Each of the first 13 kinds against the three kinds that follow it among
/// them in the order of section 12.1, wrapping round from Interceptor to
/// Striker, so each of those meets six others: three on each side. Then the
/// Echo against the first three kinds, and after it the Seeder against
/// them; their duels are added at the end, so the earlier ones keep their
/// names and round seeds.
const KIND_DUELS: [KindDuel; 48] = [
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
    duel("kinds-echo-vs-striker", Echo, Striker),
    duel("kinds-echo-vs-sentinel", Echo, Sentinel),
    duel("kinds-echo-vs-ranger", Echo, Ranger),
    duel("kinds-seeder-vs-striker", Seeder, Striker),
    duel("kinds-seeder-vs-sentinel", Seeder, Sentinel),
    duel("kinds-seeder-vs-ranger", Seeder, Ranger),
    duel("kinds-summoner-vs-striker", Summoner, Striker),
    duel("kinds-summoner-vs-sentinel", Summoner, Sentinel),
    duel("kinds-summoner-vs-ranger", Summoner, Ranger),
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
    "techs-echo",
    "techs-seeder",
    "techs-summoner",
];

/// `walls-N` for the duel's wall layouts, 1 to 5.
const WALL_TRIALS: [&str; 5] = ["walls-1", "walls-2", "walls-3", "walls-4", "walls-5"];

/// Eight teams on `test-8`.
const FFA_8: &str = "ffa-8";

/// Section 16.9: one battle of a free-for-all.
const FFA4_1: &str = "ffa4-1";

/// Section 13.8: the kind upgrades and army-wide cards in battle.
const CARDS_1: &str = "cards-1";

/// `cards-1`: the army-wide cards that act in a battle, which both players
/// hold (R20.19, R20.21).
const ARMY_WIDE_CARDS: [Card; 11] = [
    Card::ForcedMarch,
    Card::OpeningVolley,
    Card::DeploymentShields,
    Card::Adrenaline,
    Card::LastStand,
    Card::HardenedArmy,
    Card::Munitions,
    Card::FieldRepairs,
    Card::AttritionDoctrine,
    Card::CombinedArms,
    Card::Spearhead,
];

/// `cards-1`: the kind cards that change a stat, which player 0 holds, each
/// with a kind that player has a pack of.
const KIND_CARDS: [(Card, UnitKind); 8] = [
    (Card::Reinforced, Striker),
    (Card::Swift, Sentinel),
    (Card::Sharpened, Artillery),
    (Card::Extended, Ranger),
    (Card::Rapid, Seeder),
    (Card::Improved, Shield),
    (Card::Plated, Sentinel),
    (Card::MassProduced, Echo),
];

/// `cards-1`: the packs of each side, from the front of the column down.
const CARDS_1_PACKS: [UnitKind; 8] = [
    Striker, Sentinel, Artillery, Ranger, Seeder, Shield, Sentinel, Echo,
];

/// Section 13.8: every variant card in play (AC125).
const VARIANTS_1: &str = "variants-1";

/// Section 13.8 with R20.25: a duel in which both players have a beacon.
const BEACON_1: &str = "beacon-1";

/// Section 13.8: Necromancy, Acidic Retort and Healing Spawns in play (AC141
/// and AC142).
const SUMMONERS_1: &str = "summoners-1";

/// Section 13.8: the `kinds` scenario whose Sentinel player owns Chaff Bay,
/// the one tech owned in a `kinds` scenario. Its Sentinels die, so the spawn
/// is seen to fire; in `techs-sentinel` none does.
const CHAFF_BAY_DUEL: &str = "kinds-striker-vs-sentinel";

/// Where the two columns of a scenario with the Summoner are centred, for
/// slot 0 and for slot 1: towards opposite corners of the duel arena, about
/// 2,300 apart, so that Thralls are summoned before and while the armies
/// meet (section 13.8, "in which Thralls are summoned"; a group comes each
/// 300 ticks, and armies that start 200 apart have fought it out by the
/// second).
const FAR_COLUMNS: [(i32, i32); 2] = [(380, 790), (1_620, 2_710)];

/// The gold each side of a `kinds-A-vs-B` scenario spends on packs.
const KIND_DUEL_GOLD: u32 = 600;

/// The names of the golden set, in the order they are listed.
pub(super) fn names() -> Vec<&'static str> {
    let mut names = vec![FFA_8];
    names.extend(KIND_DUELS.iter().map(|duel| duel.name));
    names.extend(TECH_TRIALS);
    names.extend(WALL_TRIALS);
    names.push(CARDS_1);
    names.push(FFA4_1);
    names.push(VARIANTS_1);
    names.push(BEACON_1);
    names.push(SUMMONERS_1);
    names
}

/// Builds the golden scenario called `name`, or `None` for another name.
pub(super) fn build(name: &str) -> Option<Scenario> {
    if name == FFA_8 {
        return Some(ffa_8());
    }
    if name == FFA4_1 {
        return Some(ffa4_1());
    }
    if name == CARDS_1 {
        return Some(cards_1());
    }
    if name == VARIANTS_1 {
        return Some(variants_1());
    }
    if name == BEACON_1 {
        return Some(beacon_1());
    }
    if name == SUMMONERS_1 {
        return Some(summoners_1());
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
pub(super) fn to_the_end(
    name: &'static str,
    match_state: &MatchState,
    round_seed: u64,
) -> Scenario {
    Scenario {
        name,
        ticks: rule_constants().longest_battle_ticks,
        state: create_battle(match_state, round_seed),
    }
}

/// The middle of the duel arena along y.
pub(super) const MIDDLE_Y: i32 = 1_750;

/// Places `kinds` for `slot` in one column centred on (`x`, `y`), `gap`
/// apart along y.
pub(super) fn place_column(
    state: &mut MatchState,
    slot: Slot,
    kinds: &[UnitKind],
    (x, y): (i32, i32),
    gap: i32,
    rotated: bool,
) {
    // At most 8 packs, so these are small whole numbers.
    let count = kinds.len() as i32;
    for (&kind, i) in kinds.iter().zip(0i32..) {
        let y = y + gap * i - gap * (count - 1) / 2;
        place_pack(state, slot, kind, point(x, y), rotated);
    }
}

/// `kinds-A-vs-B`: no walls; each side spends 600 gold on packs of its one
/// kind (6 packs of a tier-1 kind, 3 of tier 2, 2 of tier 3), in a column
/// 100 from the middle line of the arena; the n-th duel has round seed n.
/// No techs, but for Chaff Bay in [`CHAFF_BAY_DUEL`]. A duel with the
/// Summoner starts from [`FAR_COLUMNS`] (section 13.8).
fn kind_duel(duel: &KindDuel, n: u64) -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    if duel.name == CHAFF_BAY_DUEL {
        for (slot, kind) in [(Slot(0), duel.left), (Slot(1), duel.right)] {
            if kind == Sentinel {
                own_techs(&mut state, slot, kind, &[Tech::ChaffBay]);
            }
        }
    }
    let [left, right] = if duel.left.summons() || duel.right.summons() {
        FAR_COLUMNS
    } else {
        [(900, MIDDLE_Y), (1_100, MIDDLE_Y)]
    };
    for (slot, kind, centre) in [(Slot(0), duel.left, left), (Slot(1), duel.right, right)] {
        let packs = KIND_DUEL_GOLD / pack(kind).cost;
        let kinds = vec![kind; packs as usize];
        place_column(&mut state, slot, &kinds, centre, 60, false);
    }
    to_the_end(duel.name, &state, n)
}

/// `techs-KIND`: no walls; slot 0 owns every tech of KIND and has three
/// rotated packs of it; slot 1, with no techs, has a pack each of Strikers,
/// Artillery, Chaff and Bruisers, so that the techs meet bullets, rockets,
/// melee and kills. Round seed 101 + the kind's number. The Summoner's
/// starts from [`FAR_COLUMNS`] (section 13.8).
fn tech_trial(name: &'static str, kind: UnitKind) -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    own_every_tech_of(&mut state, Slot(0), kind);
    let [left, right] = if kind.summons() {
        FAR_COLUMNS
    } else {
        [(900, MIDDLE_Y), (1_120, MIDDLE_Y)]
    };
    place_column(&mut state, Slot(0), &[kind; 3], left, 150, true);
    place_column(
        &mut state,
        Slot(1),
        &[Striker, Artillery, Chaff, Bruiser],
        right,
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
    for (i, kind) in (0i32..).zip(FIFTEEN_KINDS) {
        // Pack i: column i % 2 (x = 400 or 580), row i / 2 (200 apart, the
        // second column 100 lower).
        let x = 400 + 180 * (i % 2);
        let y = 730 + 200 * (i / 2) + 100 * (i % 2);
        place_pack(&mut state, Slot(0), kind, point(x, y), false);
        place_pack(&mut state, Slot(1), kind, point(2_000 - x, y), false);
    }
    to_the_end(name, &state, 200 + u64::from(walls.0))
}

/// `ffa-8`: the `test-8` layout without walls; the player in slot s has a
/// pack of kind s and a pack of kind s + 8 (wrapping round at 15), placed
/// on the middle line of its deploy zone, 120 apart; no techs; round seed 8.
fn ffa_8() -> Scenario {
    let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
    for seat in layout(LayoutId::Test8).seats {
        let zone = seat.deploy_zone;
        let middle_x = zone.min.x + (zone.max.x - zone.min.x).div_int(2);
        let s = usize::from(seat.slot.0);
        let kinds = [
            FIFTEEN_KINDS[s],
            FIFTEEN_KINDS[(s + 8) % FIFTEEN_KINDS.len()],
        ];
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

/// `ffa4-1` (section 16.9): "a free-for-all round 1 with one fixed plan per
/// seat and no walls". On the `ffa-4` layout the player in slot s has a
/// pack each of kinds s, s + 4 and s + 8 of section 12.1, placed along the
/// longer side of its deploy zone: at the zone's centre and 240 to either
/// side of it; no techs; round seed 4.
fn ffa4_1() -> Scenario {
    let mut state = new_match(LayoutId::Ffa4, WallLayoutId::NONE);
    for seat in layout(LayoutId::Ffa4).seats {
        let zone = seat.deploy_zone;
        let width = zone.max.x - zone.min.x;
        let height = zone.max.y - zone.min.y;
        let centre = Vec2 {
            x: zone.min.x + width.div_int(2),
            y: zone.min.y + height.div_int(2),
        };
        let s = usize::from(seat.slot.0);
        for (step, offset) in [(0usize, -240), (1, 0), (2, 240)] {
            let Some(&kind) = FIFTEEN_KINDS.get(s + 4 * step) else {
                continue;
            };
            let along = Fx::from_int(offset);
            let at = if width > height {
                Vec2 {
                    x: centre.x + along,
                    y: centre.y,
                }
            } else {
                Vec2 {
                    x: centre.x,
                    y: centre.y + along,
                }
            };
            place_pack(&mut state, seat.slot, kind, at, false);
        }
    }
    to_the_end(FFA4_1, &state, 4)
}

/// `cards-1`: no walls and no techs; both players have the packs of
/// [`CARDS_1_PACKS`] in a column 250 from the middle line of the arena and
/// hold [`ARMY_WIDE_CARDS`]; player 0 holds [`KIND_CARDS`] after them. Round
/// seed 20.
fn cards_1() -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let held = |card, kind| HeldCard {
        card,
        kind,
        tech: None,
        round: 2,
        used: false,
    };
    for player in &mut state.players {
        player
            .cards
            .extend(ARMY_WIDE_CARDS.map(|card| held(card, None)));
    }
    state.players[0]
        .cards
        .extend(KIND_CARDS.map(|(card, kind)| held(card, Some(kind))));
    place_column(
        &mut state,
        Slot(0),
        &CARDS_1_PACKS,
        (750, MIDDLE_Y),
        150,
        true,
    );
    place_column(
        &mut state,
        Slot(1),
        &CARDS_1_PACKS,
        (1_250, MIDDLE_Y),
        150,
        true,
    );
    to_the_end(CARDS_1, &state, 20)
}

/// `variants-1` (section 13.8): no walls; each player holds the fifteen
/// variant cards and has one pack of each of the fifteen kinds, in five rows of three
/// columns, slot 1 the mirror image of slot 0; no techs; round seed 301.
/// The frontline kinds stand nearest to the middle, so that every kind
/// lives long enough to use its variant.
fn variants_1() -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let variants: Vec<Card> = cards()
        .iter()
        .filter(|row| row.category == CardCategory::Variant)
        .map(|row| row.card)
        .collect();
    let columns = [
        (880, [Sentinel, Bruiser, Berserker, Dragoon, Chaff]),
        (760, [Scout, Skirmisher, Striker, Interceptor, Shield]),
        (620, [Ranger, Echo, Seeder, Sniper, Artillery]),
    ];
    for slot in [Slot(0), Slot(1)] {
        hold_cards(&mut state, slot, &variants);
        for (x, kinds) in columns {
            let x = if slot == Slot(0) { x } else { 2_000 - x };
            place_column(&mut state, slot, &kinds, (x, MIDDLE_Y), 130, false);
        }
    }
    to_the_end(VARIANTS_1, &state, 301)
}

/// `beacon-1` (section 13.8): the duel on wall layout 1, whose block stands
/// in the middle of the arena. Slot 0 has Strikers and Rangers in the circle
/// of a beacon whose path leads round the block, over its top and down its
/// right side, and a pack of Chaff and one of Shields outside it; slot 1's
/// army and beacon are the same turned a half turn, so each path leads past
/// the other player's Chaff and Shields. The path ends 15 inside the line of
/// the block's right side, below it: from the bend a follower's straight
/// line to the end cuts the block's corner, so it follows the field round
/// it (with the Chaff of A257 no fight draws a follower behind the block,
/// which is what showed this before). No techs; round seed 206.
fn beacon_1() -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId(1));
    let packs = [
        (Striker, 860, 1_390),
        (Ranger, 860, 1_490),
        (Chaff, 720, 1_790),
        (Shield, 820, 2_030),
    ];
    let path = [(860, 1_430), (1_195, 1_530), (1_085, 2_100)];
    for (slot, turned) in [(Slot(0), false), (Slot(1), true)] {
        let at = |(x, y): (i32, i32)| {
            if turned {
                point(2_000 - x, 3_500 - y)
            } else {
                point(x, y)
            }
        };
        for (kind, x, y) in packs {
            place_pack(&mut state, slot, kind, at((x, y)), false);
        }
        if let Some(player) = state.player_mut(slot) {
            let [centre, bend, end] = path.map(at);
            player.beacon = Some(PlannedBeacon { centre, bend, end });
        }
    }
    to_the_end(BEACON_1, &state, 206)
}

/// `summoners-1` (section 13.8): no walls; each player has a front of a
/// Berserker, a Bruiser pack and a Sentinel pack, each of level 2, and two
/// packs of Chaff, and three Summoners behind it, slot 1 the mirror image of slot 0,
/// near enough that the front's dead lie within a Summoner's range. The
/// fronts stand 400 apart: nearer, the fight is over at the pace of A253
/// before a level 2 unit dies in a Summoner's range, and only Chaff and
/// Thralls are copied. Both
/// own Necromancy, Acidic Retort, Healing Spawns and Soul Link for the
/// Summoner, so that Thralls and copies die on both sides, and not Ranged
/// Spawns, so that they die among the enemy. Round seed 207.
fn summoners_1() -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    const LEVEL_2: [UnitKind; 3] = [Berserker, Bruiser, Sentinel];
    let front = [Chaff, Berserker, Bruiser, Sentinel, Chaff];
    let techs = [
        Tech::Necromancy,
        Tech::AcidicRetort,
        Tech::HealingSpawns,
        Tech::SoulLink,
    ];
    for slot in [Slot(0), Slot(1)] {
        let x = |x: i32| if slot == Slot(0) { x } else { 2_000 - x };
        place_column(&mut state, slot, &front, (x(800), MIDDLE_Y), 130, false);
        place_column(
            &mut state,
            slot,
            &[Summoner; 3],
            (x(720), MIDDLE_Y),
            150,
            false,
        );
        own_techs(&mut state, slot, Summoner, &techs);
        if let Some(player) = state.player_mut(slot) {
            for placed in player
                .packs
                .iter_mut()
                .filter(|p| LEVEL_2.contains(&p.kind))
            {
                placed.level = 2;
            }
        }
    }
    to_the_end(SUMMONERS_1, &state, 207)
}
