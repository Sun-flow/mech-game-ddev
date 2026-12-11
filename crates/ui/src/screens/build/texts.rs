//! The Build screen's part of the text table (SPECS.md sections 10.5, 12.2
//! and 12.3): every word the screen shows, the names of the packs, kinds
//! and techs, and the techs' effects in the words of section 12.3 without
//! the rule numbers.

use sim::{Tech, UnitKind};

use crate::base::context::text;
use crate::base::text::TextEntry;

/// A text of this screen: its key, `build.` and `name`, and its English.
const fn entry(key: &'static str, english: &'static str) -> TextEntry {
    TextEntry { key, english }
}

// ---------------------------------------------------------------------------
// The top bar.
// ---------------------------------------------------------------------------

/// "Round n".
pub const ROUND: TextEntry = entry("build.round", "Round N");
/// The build timer's label.
pub const BUILD_TIME: TextEntry = entry("build.build_time", "Build time");
/// The player's gold.
pub const GOLD: TextEntry = entry("build.gold", "Gold");
/// "Packs k / 3".
pub const PACKS: TextEntry = entry("build.packs", "Packs");
/// The value of "Packs": bought this round of the most a round allows.
pub const PACK_COUNT: TextEntry = entry("build.pack_count", "N / M");
/// The army value (R8.26).
pub const ARMY_VALUE: TextEntry = entry("build.army_value", "Army value");

// ---------------------------------------------------------------------------
// The shop.
// ---------------------------------------------------------------------------

/// The shop's heading.
pub const SHOP: TextEntry = entry("build.shop", "Shop");
/// The heading of a tier's group, which names the tier (A99).
pub const TIER: TextEntry = entry("build.tier", "Tier N");
/// Beside a tier's heading: the cost of its packs.
pub const TIER_COST: TextEntry = entry("build.tier_cost", "N gold each");
/// A pack's unit count.
pub const UNITS: TextEntry = entry("build.units", "N units");
/// A pack of one unit.
pub const ONE_UNIT: TextEntry = entry("build.one_unit", "1 unit");
/// A price.
pub const COST: TextEntry = entry("build.cost", "N gold");

/// Section 10.5, "Cannot buy".
pub const NOT_ENOUGH_GOLD: TextEntry = entry("build.not_enough_gold", "Not enough gold");
/// Section 10.5, "Cannot buy": N is the most packs a round allows.
pub const PACK_LIMIT: TextEntry = entry("build.pack_limit", "N packs already bought this round");
/// Section 10.5, "Cannot buy".
pub const NEED_PACK: TextEntry = entry("build.need_pack", "You need a pack of this kind");
/// Section 10.5: a sale that would leave a tech of this round without a
/// pack of its kind.
pub const TECH_NEEDS_PACK: TextEntry = entry(
    "build.tech_needs_pack",
    "A tech bought this round needs this pack",
);

// ---------------------------------------------------------------------------
// The field and the toolbar.
// ---------------------------------------------------------------------------

/// The name of the arena's stop in the Tab order (section 10.5, "Focus and
/// the field").
pub const FIELD: TextEntry = entry("build.field", "Field");
/// The label above a pack's box: its pack name and the round it was bought,
/// "Strikers · R2" (A99). NAME is the pack's name, N the round.
pub const PACK_LABEL: TextEntry = entry("build.pack_label", "NAME · RN");
/// Toolbar.
pub const UNDO: TextEntry = entry("build.undo", "Undo");
/// Toolbar.
pub const GRID: TextEntry = entry("build.grid", "Grid");
/// Toolbar.
pub const ROTATE: TextEntry = entry("build.rotate", "Rotate");
/// Toolbar.
pub const SELL: TextEntry = entry("build.sell", "Sell");
/// Toolbar.
pub const LOCK_IN: TextEntry = entry("build.lock_in", "Lock in");
/// A toolbar button's tooltip, with the key bound to it.
pub const WITH_KEY: TextEntry = entry("build.with_key", "ACTION (KEY)");

/// One hint of the hint line: "R: rotate".
pub const HINT: TextEntry = entry("build.hint", "KEY: EFFECT");
/// Between two hints, with a space on each side.
pub const HINT_SEPARATOR: TextEntry = entry("build.hint_separator", "·");
/// The left button's drag, which is not rebindable.
pub const HINT_DRAG: TextEntry = entry("build.hint.drag", "Drag");
/// The wheel, which is not rebindable.
pub const HINT_WHEEL: TextEntry = entry("build.hint.wheel", "Wheel");
/// What a hint's control does.
pub const HINT_MOVE: TextEntry = entry("build.hint.move", "move");
/// What a hint's control does.
pub const HINT_ROTATE: TextEntry = entry("build.hint.rotate", "rotate");
/// What a hint's control does.
pub const HINT_SELL: TextEntry = entry("build.hint.sell", "sell");
/// What a hint's control does.
pub const HINT_GRID: TextEntry = entry("build.hint.grid", "grid");
/// What a hint's control does.
pub const HINT_UNDO: TextEntry = entry("build.hint.undo", "undo");
/// What a hint's control does.
pub const HINT_ZOOM: TextEntry = entry("build.hint.zoom", "zoom");

// ---------------------------------------------------------------------------
// The selected-pack panel.
// ---------------------------------------------------------------------------

/// A stat.
pub const HP: TextEntry = entry("build.stat.hp", "HP");
/// A stat.
pub const DAMAGE: TextEntry = entry("build.stat.damage", "Damage");
/// A stat.
pub const RANGE: TextEntry = entry("build.stat.range", "Range");
/// A stat, shown only where the kind has one.
pub const MIN_RANGE: TextEntry = entry("build.stat.min_range", "Minimum range");
/// A stat.
pub const ATTACKS: TextEntry = entry("build.stat.attacks", "Attacks/s");
/// A stat.
pub const MOVE_SPEED: TextEntry = entry("build.stat.move_speed", "Move speed");
/// A stat.
pub const ARMOUR: TextEntry = entry("build.stat.armour", "Armour");
/// A stat, shown only where the kind has one.
pub const SPLASH: TextEntry = entry("build.stat.splash", "Splash radius");
/// A stat, shown only where the kind has one.
pub const BARRIER_RADIUS: TextEntry = entry("build.stat.barrier_radius", "Barrier radius");
/// A stat, shown only where the kind has one.
pub const BARRIER_HP: TextEntry = entry("build.stat.barrier_hp", "Barrier HP");
/// Beside a changed stat: its base value.
pub const BASE: TextEntry = entry("build.base", "base N");

/// The heading of the pack's statistics (UN15).
pub const STATISTICS: TextEntry = entry("build.statistics", "Statistics");
/// A column of the statistics.
pub const LAST_ROUND: TextEntry = entry("build.last_round", "Last round");
/// A column of the statistics.
pub const WHOLE_MATCH: TextEntry = entry("build.whole_match", "Match");
/// A row of the statistics.
pub const DAMAGE_DEALT: TextEntry = entry("build.damage_dealt", "Damage dealt");
/// A row of the statistics.
pub const DAMAGE_SOAKED: TextEntry = entry("build.damage_soaked", "Damage soaked");
/// A row of the statistics.
pub const KILLS: TextEntry = entry("build.kills", "Kills");

/// The heading of the tech cards; NAME is the kind's name.
pub const TECHS_FOR: TextEntry = entry("build.techs_for", "Techs for NAME");
/// A tech the player owns for that kind.
pub const OWNED: TextEntry = entry("build.owned", "Owned");
/// A tech card's button.
pub const BUY: TextEntry = entry("build.buy", "Buy");

/// The panel with several packs selected: their number.
pub const SELECTED_COUNT: TextEntry = entry("build.selected_count", "N packs selected");
/// The panel with several packs selected: their summed cost.
pub const SELECTED_COST: TextEntry = entry("build.selected_cost", "Total cost N gold");

// ---------------------------------------------------------------------------
// Names and effects.
// ---------------------------------------------------------------------------

/// The pack names of section 12.2, in the order of the kinds (`kind as
/// usize`).
pub const PACK_NAMES: [TextEntry; UnitKind::COUNT] = [
    entry("build.pack.striker", "Strikers"),
    entry("build.pack.sentinel", "Sentinels"),
    entry("build.pack.ranger", "Rangers"),
    entry("build.pack.scout", "Scouts"),
    entry("build.pack.bruiser", "Bruisers"),
    entry("build.pack.artillery", "Artillery"),
    entry("build.pack.chaff", "Chaff"),
    entry("build.pack.sniper", "Sniper"),
    entry("build.pack.skirmisher", "Skirmishers"),
    entry("build.pack.dragoon", "Dragoons"),
    entry("build.pack.berserker", "Berserkers"),
    entry("build.pack.shield", "Shields"),
    entry("build.pack.interceptor", "Interceptors"),
];

/// The kind names of section 12.1, in the order of the kinds.
pub const KIND_NAMES: [TextEntry; UnitKind::COUNT] = [
    entry("build.kind.striker", "Striker"),
    entry("build.kind.sentinel", "Sentinel"),
    entry("build.kind.ranger", "Ranger"),
    entry("build.kind.scout", "Scout"),
    entry("build.kind.bruiser", "Bruiser"),
    entry("build.kind.artillery", "Artillery"),
    entry("build.kind.chaff", "Chaff"),
    entry("build.kind.sniper", "Sniper"),
    entry("build.kind.skirmisher", "Skirmisher"),
    entry("build.kind.dragoon", "Dragoon"),
    entry("build.kind.berserker", "Berserker"),
    entry("build.kind.shield", "Shield"),
    entry("build.kind.interceptor", "Interceptor"),
];

/// The tech names of section 12.3, in the order of the table (`tech as
/// usize - 1`).
pub const TECH_NAMES: [TextEntry; Tech::COUNT] = [
    entry("build.tech.range_boost", "Range"),
    entry("build.tech.armour_boost", "Armour"),
    entry("build.tech.splash_boost", "Splash"),
    entry("build.tech.hardened_frame", "Hardened Frame"),
    entry("build.tech.overdrive", "Overdrive"),
    entry("build.tech.high_caliber", "High-Caliber"),
    entry("build.tech.rapid_fire", "Rapid Fire"),
    entry("build.tech.frenzy", "Frenzy"),
    entry("build.tech.stabilizer", "Stabilizer"),
    entry("build.tech.barrier", "Barrier"),
    entry("build.tech.expand_barrier", "Expand Barrier"),
    entry("build.tech.blast_radius", "Blast Radius"),
    entry("build.tech.fortify", "Fortify"),
    entry("build.tech.fortress_mode", "Fortress Mode"),
    entry("build.tech.pierce", "Pierce"),
    entry("build.tech.evasion", "Evasion"),
    entry("build.tech.cleave", "Cleave"),
    entry("build.tech.slow_shells", "Slow Shells"),
    entry("build.tech.overwhelm", "Overwhelm"),
    entry("build.tech.armour_pierce", "Armour Pierce"),
    entry("build.tech.lifesteal", "Lifesteal"),
    entry("build.tech.dual_weapon", "Dual Weapon"),
    entry("build.tech.entrench", "Entrench"),
    entry("build.tech.taunt_aura", "Taunt Aura"),
    entry("build.tech.unstoppable", "Unstoppable"),
    entry("build.tech.death_throes", "Death Throes"),
    entry("build.tech.charge", "Charge"),
    entry("build.tech.expendable", "Expendable"),
    entry("build.tech.scavenge", "Scavenge"),
    entry("build.tech.reflective_barrier", "Reflective Barrier"),
    entry("build.tech.flak_burst", "Flak Burst"),
];

/// The effects of section 12.3, in the order of the table, without the
/// numbers of the rules they cite.
pub const TECH_EFFECTS: [TextEntry; Tech::COUNT] = [
    entry("build.effect.range_boost", "Attack range +40."),
    entry("build.effect.armour_boost", "Armour +30."),
    entry("build.effect.splash_boost", "Splash radius +15."),
    entry("build.effect.hardened_frame", "Maximum HP x 6/5."),
    entry("build.effect.overdrive", "Move speed x 6/5."),
    entry("build.effect.high_caliber", "Damage x 23/20."),
    entry("build.effect.rapid_fire", "Attacks per second +0.4."),
    entry("build.effect.frenzy", "Attacks per second +0.5."),
    entry("build.effect.stabilizer", "Minimum range becomes 75."),
    entry(
        "build.effect.barrier",
        "The Sentinel projects a barrier: barrier radius 40, barrier HP 1,500.",
    ),
    entry("build.effect.expand_barrier", "Barrier radius +30."),
    entry("build.effect.blast_radius", "Splash radius +25."),
    entry("build.effect.fortify", "Maximum HP +250 and armour +15."),
    entry(
        "build.effect.fortress_mode",
        "Barrier HP +1,500; move speed becomes 0.",
    ),
    entry(
        "build.effect.pierce",
        "Each shot can hit two different units.",
    ),
    entry(
        "build.effect.evasion",
        "25% chance to dodge each projectile that would hit it directly.",
    ),
    entry(
        "build.effect.cleave",
        "Its splash damage ignores armour (the main target still uses armour).",
    ),
    entry(
        "build.effect.slow_shells",
        "Every unit its shell hits, directly or by splash, is slowed for 60 ticks.",
    ),
    entry(
        "build.effect.overwhelm",
        "Damage +3 for each other living Chaff of the same owner within 50, counting at most 10.",
    ),
    entry(
        "build.effect.armour_pierce",
        "Its projectiles ignore armour.",
    ),
    entry(
        "build.effect.lifesteal",
        "After each attack it heals 3/10 of the damage dealt x (1 - its HP fraction when it attacked), up to maximum HP.",
    ),
    entry(
        "build.effect.dual_weapon",
        "In a tick in which it shoots down a rocket it may also attack a unit; the one cooldown covers both.",
    ),
    entry(
        "build.effect.entrench",
        "Attacks per second x (1 + 3/25 per stack); one stack per 30 ticks spent holding position, at most 4.",
    ),
    entry(
        "build.effect.taunt_aura",
        "Enemy units within 120 must target this Sentinel.",
    ),
    entry(
        "build.effect.unstoppable",
        "While below half of maximum HP: ignores slow, and move speed x 6/5.",
    ),
    entry(
        "build.effect.death_throes",
        "When it dies, enemy units within 40 take 150 damage, reduced by armour.",
    ),
    entry(
        "build.effect.charge",
        "Its first attack made at a straight-line distance of 100 or more from where it started the battle deals double damage; once per battle.",
    ),
    entry(
        "build.effect.expendable",
        "When it dies, living Chaff of the same owner within 40 gain one stack (at most 3) for 90 ticks: attacks per second x (1 + 3/20 per stack).",
    ),
    entry(
        "build.effect.scavenge",
        "When it kills an enemy unit, 1, 2 or 3 new Chaff (the victim's tier) appear at the victim's position, even if the Chaff that made the kill has died.",
    ),
    entry(
        "build.effect.reflective_barrier",
        "When its barrier absorbs a projectile, the unit that fired it takes 3/20 of the projectile's damage, ignoring armour.",
    ),
    entry(
        "build.effect.flak_burst",
        "A rocket it shoots down explodes there: enemy units inside the rocket's splash radius take the rocket's damage, reduced by armour.",
    ),
];

/// The texts that stand alone, in the order of this file.
const SINGLES: [TextEntry; 56] = [
    ROUND,
    BUILD_TIME,
    GOLD,
    PACKS,
    PACK_COUNT,
    ARMY_VALUE,
    SHOP,
    TIER,
    TIER_COST,
    UNITS,
    ONE_UNIT,
    COST,
    NOT_ENOUGH_GOLD,
    PACK_LIMIT,
    NEED_PACK,
    TECH_NEEDS_PACK,
    FIELD,
    PACK_LABEL,
    UNDO,
    GRID,
    ROTATE,
    SELL,
    LOCK_IN,
    WITH_KEY,
    HINT,
    HINT_SEPARATOR,
    HINT_DRAG,
    HINT_WHEEL,
    HINT_MOVE,
    HINT_ROTATE,
    HINT_SELL,
    HINT_GRID,
    HINT_UNDO,
    HINT_ZOOM,
    HP,
    DAMAGE,
    RANGE,
    MIN_RANGE,
    ATTACKS,
    MOVE_SPEED,
    ARMOUR,
    SPLASH,
    BARRIER_RADIUS,
    BARRIER_HP,
    BASE,
    STATISTICS,
    LAST_ROUND,
    WHOLE_MATCH,
    DAMAGE_DEALT,
    DAMAGE_SOAKED,
    KILLS,
    TECHS_FOR,
    OWNED,
    BUY,
    SELECTED_COUNT,
    SELECTED_COST,
];

/// How many texts the screen has.
const COUNT: usize = SINGLES.len() + 2 * UnitKind::COUNT + 2 * Tech::COUNT;

/// The screen's whole part of the table: the texts that stand alone, then
/// the pack names, the kind names, the tech names and the tech effects.
pub const ALL: [TextEntry; COUNT] = all();

/// [`ALL`], put together at compile time.
const fn all() -> [TextEntry; COUNT] {
    let mut out = [ROUND; COUNT];
    let mut at = 0;
    let mut index = 0;
    while index < SINGLES.len() {
        out[at] = SINGLES[index];
        at += 1;
        index += 1;
    }
    index = 0;
    while index < UnitKind::COUNT {
        out[at] = PACK_NAMES[index];
        out[at + UnitKind::COUNT] = KIND_NAMES[index];
        at += 1;
        index += 1;
    }
    at += UnitKind::COUNT;
    index = 0;
    while index < Tech::COUNT {
        out[at] = TECH_NAMES[index];
        out[at + Tech::COUNT] = TECH_EFFECTS[index];
        at += 1;
        index += 1;
    }
    out
}

/// A pack's name, as the shop and the labels show it.
pub fn pack_name(kind: UnitKind) -> &'static str {
    text(&PACK_NAMES[kind as usize])
}

/// A kind's name, as the selected-pack panel shows it.
pub fn kind_name(kind: UnitKind) -> &'static str {
    text(&KIND_NAMES[kind as usize])
}

/// A tech's name.
pub fn tech_name(tech: Tech) -> &'static str {
    text(&TECH_NAMES[tech as usize - 1])
}

/// A tech's effect.
pub fn tech_effect(tech: Tech) -> &'static str {
    text(&TECH_EFFECTS[tech as usize - 1])
}
