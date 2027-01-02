//! The Build screen's part of the text table (SPECS.md sections 10.5 and
//! 12.3): every word the screen shows, the names of the techs, and the
//! techs' effects in the words of section 12.3 without the rule numbers.
//! The names of packs and kinds are the base's (`base::pieces`).

use sim::{Tech, UnitKind};

use crate::base::context::text;
use crate::base::text::{TextEntry, entry, texts};

texts! {
    /// Every text of this file, in the file's order.
    const LIST;

    // ---------------------------------------------------------------------------
    // The top bar.
    // ---------------------------------------------------------------------------

    /// "Round n".
    pub(crate) const ROUND: TextEntry = entry("build.round", "Round N");
    /// The build timer's label.
    pub(crate) const BUILD_TIME: TextEntry = entry("build.build_time", "Build time");
    /// The player's gold.
    pub(crate) const GOLD: TextEntry = entry("build.gold", "Gold");
    /// "Packs k / 3".
    pub(crate) const PACKS: TextEntry = entry("build.planning.packs", "Packs");
    /// The value of "Packs": bought this round of the most a round allows.
    pub(crate) const PACK_COUNT: TextEntry = entry("build.pack_count", "N / M");
    /// The army value (R8.26).
    pub const ARMY_VALUE: TextEntry = entry("build.army_value", "Army value");
    /// Section 16.8: a round robin's board and opponent, followed by the
    /// opponent's swatch and name.
    pub const BOARD_AGAINST: TextEntry = entry("build.board_against", "Board N against");
    /// Section 16.8: an unpaired player's board, against a copy (R16.5).
    pub const BOARD_AGAINST_COPY: TextEntry =
        entry("build.board_against_copy", "Board N against a copy of NAME");

    // ---------------------------------------------------------------------------
    // The shop.
    // ---------------------------------------------------------------------------

    /// The shop's heading.
    pub(crate) const SHOP: TextEntry = entry("build.shop", "Shop");
    /// The heading of a tier's group, which names the tier (A99).
    pub(crate) const TIER: TextEntry = entry("build.tier", "Tier N");
    /// A pack's unit count.
    pub(crate) const UNITS: TextEntry = entry("build.units", "N units");
    /// A pack of one unit.
    pub(crate) const ONE_UNIT: TextEntry = entry("build.one_unit", "1 unit");
    /// A price.
    pub(crate) const COST: TextEntry = entry("build.cost", "N gold");

    /// Section 10.5, "Cannot buy".
    pub(crate) const NOT_ENOUGH_GOLD: TextEntry = entry("build.not_enough_gold", "Not enough gold");
    /// Section 10.5, "Cannot buy": N is the most packs a round allows.
    pub(crate) const PACK_LIMIT: TextEntry =
        entry("build.pack_limit", "N packs already bought this round");
    /// Section 10.5, "Cannot buy": the pack has no free spot in the deploy zone
    /// (R8.25).
    pub(crate) const NO_ROOM: TextEntry = entry("build.no_room", "No room in the deploy zone");

    // ---------------------------------------------------------------------------
    // The field and the toolbar.
    // ---------------------------------------------------------------------------

    /// The name of the arena's stop in the Tab order (section 10.5, "Focus and
    /// the field").
    pub(crate) const FIELD: TextEntry = entry("build.field", "Field");
    /// A pack's label on the field from level 6: the pack's name and "Lv N",
    /// as "Strikers · Lv 6" (A188, A196). LABEL is the name, LEVEL the level.
    pub(crate) const PACK_LABEL_LEVEL: TextEntry =
        entry("build.pack_label_level", "LABEL · Lv LEVEL");
    /// A pack's label on the field from level 6 where its name does not show
    /// (Pack names off; A196): "Lv 6". LEVEL is the level.
    pub(crate) const PACK_LEVEL: TextEntry = entry("build.pack_level", "Lv LEVEL");
    /// Toolbar.
    pub(crate) const UNDO: TextEntry = entry("build.undo", "Undo");
    /// Toolbar.
    pub(crate) const GRID: TextEntry = entry("build.grid", "Grid");
    /// Toolbar.
    pub(crate) const ROTATE: TextEntry = entry("build.rotate", "Rotate");
    /// Toolbar.
    pub(crate) const REFUND: TextEntry = entry("build.refund", "Refund");
    /// The button over the field, and the count in the top bar.
    pub(crate) const SELL: TextEntry = entry("build.sell", "Sell");
    /// The count of moves left in the top bar.
    pub(crate) const MOVE: TextEntry = entry("build.move", "Move");
    /// In the info box, and over the shop while a pack is dragged onto it:
    /// N is the gold a refund gives back.
    pub(crate) const REFUND_FOR: TextEntry = entry("build.refund_for", "Refund · N");
    /// In the info box: N is the gold a sale returns.
    pub(crate) const SELL_FOR: TextEntry = entry("build.sell_for", "Sell · N");
    /// In place of the hint line while the Sell button is pressed; KEY is
    /// that of `build.sell_pack`.
    pub(crate) const SELLING_HINT: TextEntry = entry(
        "build.selling_hint",
        "Sell: click a pack to sell it for the gold above it · Esc or KEY: stop",
    );
    /// The button of the top bar that draws a beacon (section 20.10).
    pub(crate) const BEACON: TextEntry = entry("build.beacon", "Beacon");
    /// What the button does.
    pub(crate) const BEACON_TIP: TextEntry = entry(
        "build.beacon_tip",
        "Draw a path with one bend: the units that start inside its circle follow it",
    );
    /// In place of the hint line while the circle is set.
    pub(crate) const BEACON_CIRCLE_HINT: TextEntry = entry(
        "build.beacon_circle_hint",
        "Beacon: click a pack or the ground to set the circle · Esc: stop",
    );
    /// In place of the hint line while the bend is set.
    pub(crate) const BEACON_BEND_HINT: TextEntry = entry(
        "build.beacon_bend_hint",
        "Beacon: click to set the bend · Esc: drop the last point · a leg cannot cross a wall",
    );
    /// In place of the hint line while the end is set.
    pub(crate) const BEACON_END_HINT: TextEntry = entry(
        "build.beacon_end_hint",
        "Beacon: click to set the end · Esc: drop the last point · a leg cannot cross a wall",
    );
    /// Why a beacon's circle cannot be set.
    pub(crate) const BEACON_OUTSIDE_ZONE: TextEntry = entry(
        "build.beacon_outside_zone",
        "A beacon starts in your deploy zone",
    );
    /// Why a point of a beacon's path cannot be set.
    pub(crate) const BEACON_OUTSIDE_ARENA: TextEntry = entry(
        "build.beacon_outside_arena",
        "The path stays inside the arena",
    );
    /// Why a point of a beacon's path cannot be set.
    pub(crate) const BEACON_MEETS_WALL: TextEntry =
        entry("build.beacon_meets_wall", "The path cannot cross a wall");
    /// Under a beacon's circle: N is how many units start inside it.
    pub(crate) const UNITS_FOLLOW: TextEntry = entry("build.units_follow", "N units follow");
    /// Under a beacon's circle with one unit inside it.
    pub(crate) const ONE_UNIT_FOLLOWS: TextEntry =
        entry("build.one_unit_follows", "1 unit follows");
    /// Beside that count: takes the beacon out of the draft.
    pub(crate) const REMOVE_BEACON: TextEntry = entry("build.remove_beacon", "Remove");
    /// Toolbar.
    pub(crate) const LOCK_IN: TextEntry = entry("build.lock_in", "Lock in");
    /// Section 10.5, "Locked in": what Lock in reads once the plan is locked
    /// in, and what a try at a control that edits shows in place of the hint
    /// line.
    pub(crate) const LOCKED_IN: TextEntry = entry("build.locked_in", "Locked in");
    // The offer of reinforcement cards (section 20.10); the cards' own names
    // and texts are the base's (`base/card_texts.rs`).

    /// The heading of the panel, also the first word of its tab.
    pub(crate) const OFFER_HEADING: TextEntry = entry("build.offer.heading", "Reinforcements");
    /// Beside the heading while no card waits for a choice.
    pub(crate) const OFFER_NOTE: TextEntry =
        entry("build.offer.note", "Take one card, or skip.");
    /// The skip: N is its gold.
    pub(crate) const OFFER_SKIP: TextEntry = entry("build.offer.skip", "Skip · +N");
    /// On the tab while nothing is chosen.
    pub(crate) const OFFER_CHOOSE: TextEntry = entry("build.offer.choose", "Choose a card");
    /// The name of the tab for the Tab order: CHOICE is what it shows.
    pub(crate) const OFFER_TAB: TextEntry = entry("build.offer.tab", "Reinforcements: CHOICE");
    /// A card taken with a kind chosen for it.
    pub(crate) const OFFER_TAKEN_KIND: TextEntry = entry("build.offer.taken_kind", "CARD: KIND");
    /// A card taken with a kind and a tech chosen for it.
    pub(crate) const OFFER_TAKEN_TECH: TextEntry =
        entry("build.offer.taken_tech", "CARD: KIND, TECH");
    /// On the card taken.
    pub(crate) const OFFER_TAKEN: TextEntry = entry("build.offer.taken", "Taken");
    /// On a card that waits for its choice.
    pub(crate) const OFFER_CHOOSE_BELOW: TextEntry =
        entry("build.offer.choose_below", "Choose below");
    /// Beside the heading while a card waits for a kind.
    pub(crate) const OFFER_NEEDS_KIND: TextEntry =
        entry("build.offer.needs_kind", "CARD is taken once you choose a kind.");
    /// Beside the heading while a card waits for a kind and a tech.
    pub(crate) const OFFER_NEEDS_KIND_AND_TECH: TextEntry = entry(
        "build.offer.needs_kind_and_tech",
        "CARD is taken once you choose a kind and a tech.",
    );
    /// Beside the heading while a card waits for a pack.
    pub(crate) const OFFER_NEEDS_PACK: TextEntry =
        entry("build.offer.needs_pack", "CARD is taken once you choose a pack.");
    /// Before the kinds of a card that asks for one of a tier.
    pub(crate) const OFFER_ASK_TIER: TextEntry =
        entry("build.offer.ask_tier", "Choose a tier N kind");
    /// Before the kinds of a card that asks for any.
    pub(crate) const OFFER_ASK_KIND: TextEntry = entry("build.offer.ask_kind", "Choose a kind");
    /// Before the techs of the kind chosen.
    pub(crate) const OFFER_ASK_TECH: TextEntry = entry("build.offer.ask_tech", "Choose its tech");
    /// While a card waits for a pack.
    pub(crate) const OFFER_ASK_PACK: TextEntry = entry(
        "build.offer.ask_pack",
        "Choose a pack: click one of yours on the field.",
    );
    /// At the pointer: what a card that gives a level does to the pack.
    pub(crate) const OFFER_GAINS_LEVEL: TextEntry =
        entry("build.offer.gains_level", "NAME: level N to M");
    /// At the pointer: what Drill does to the pack.
    pub(crate) const OFFER_GAINS_XP: TextEntry = entry("build.offer.gains_xp", "NAME: +N XP");
    /// Said when a card is tried for which the player has nothing to choose.
    pub(crate) const OFFER_NO_CHOICE: TextEntry =
        entry("build.offer.no_choice", "Nothing you can choose for it");
    /// Said when another card is tried while the draft uses what the card
    /// taken gives: its moves, its sells or its beacon.
    pub(crate) const OFFER_IN_USE: TextEntry = entry(
        "build.offer.in_use",
        "Undo what the card you have was used for first",
    );

    /// Section 20.10: why a pack cannot be sold.
    pub(crate) const NO_SELL_LEFT: TextEntry =
        entry("build.no_sell_left", "No sell left this round");
    /// Section 20.10: why packs of earlier rounds cannot be moved.
    pub(crate) const NO_MOVE_LEFT: TextEntry =
        entry("build.no_move_left", "Not enough moves left this round");
    /// Section 10.5: what a refused rotation shows in place of the hint
    /// line.
    pub(crate) const NO_ROOM_TO_TURN: TextEntry = entry(
        "build.no_room_to_turn",
        "No room to turn where they stand: try open ground, or fewer packs",
    );
    /// A toolbar button's tooltip, with the key bound to it.
    pub(crate) const WITH_KEY: TextEntry = entry("build.with_key", "ACTION (KEY)");

    /// One hint of the hint line: "R: rotate".
    pub(crate) const HINT: TextEntry = entry("build.hint", "KEY: EFFECT");
    /// Between two hints, with a space on each side.
    pub(crate) const HINT_SEPARATOR: TextEntry = entry("build.hint_separator", "·");
    /// The left button's drag, which is not rebindable.
    pub(crate) const HINT_DRAG: TextEntry = entry("build.hint.drag", "Click twice or drag");
    /// A drag with the right button, which is not rebindable (Q241).
    pub(crate) const HINT_RIGHT_DRAG: TextEntry = entry("build.hint.right_drag", "Right drag");
    /// The wheel, which is not rebindable.
    pub(crate) const HINT_WHEEL: TextEntry = entry("build.hint.wheel", "Wheel");
    /// In the hint line and the toolbar's tooltips, in place of the key of an
    /// action with no key: "unbound: rotate" (section 10.5; Q125).
    pub(crate) const UNBOUND: TextEntry = entry("build.unbound", "unbound");
    /// What a hint's control does.
    pub(crate) const HINT_MOVE: TextEntry = entry("build.hint.move", "move");
    /// What a hint's control does.
    pub(crate) const HINT_ROTATE: TextEntry = entry("build.hint.rotate", "rotate");
    /// What a hint's control does.
    pub(crate) const HINT_REFUND: TextEntry = entry("build.hint.refund", "refund");
    /// The effect of `build.sell_pack`.
    pub(crate) const HINT_SELL: TextEntry = entry("build.hint.sell", "sell");
    /// What a hint's control does.
    pub(crate) const HINT_GRID: TextEntry = entry("build.hint.grid", "grid");
    /// What a hint's control does.
    pub(crate) const HINT_UNDO: TextEntry = entry("build.hint.undo", "undo");
    /// What a hint's control does.
    pub(crate) const HINT_ZOOM: TextEntry = entry("build.hint.zoom", "zoom");
    /// What dragging with the right button does (Q241).
    pub(crate) const HINT_PAN: TextEntry = entry("build.hint.pan", "pan");

    // ---------------------------------------------------------------------------
    // The info box (section 10.5; UI16).
    // ---------------------------------------------------------------------------

    /// The unit count beside the kind's name, "x3"; N is the count.
    pub(crate) const COUNT: TextEntry = entry("build.box.count", "xN");
    /// The pack's level, at the right of the box's first line.
    pub(crate) const LEVEL: TextEntry = entry("build.box.level", "Lv N");
    /// Under the bar: the pack's experience, A, against its threshold, B.
    pub(crate) const XP: TextEntry = entry("build.box.xp", "XP A / B");
    /// The button that buys a level; N is the level's cost.
    pub(crate) const LEVEL_UP: TextEntry = entry("build.box.level_up", "Level up · N");
    /// Level up's tooltip line for a pack levelled this build phase, while
    /// planning (Q428); N is the gold the level gives back.
    pub(crate) const TAKE_BACK_LEVEL: TextEntry = entry(
        "build.box.take_back_level",
        "Right click to take the level back: +N gold",
    );
    /// Section 10.5, "Cannot buy": a level for a pack that cannot level.
    pub(crate) const NOT_ENOUGH_XP: TextEntry = entry("build.not_enough_xp", "Not enough XP");
    /// A tech's card: its name and a level, "High-Caliber II".
    pub(crate) const TECH_LEVEL: TextEntry = entry("build.box.tech_level", "NAME LEVEL");
    /// A tech's levels as a tile and a card write them.
    pub(crate) const LEVEL_NUMERALS: [TextEntry; 3] = [
        entry("build.box.numeral.1", "I"),
        entry("build.box.numeral.2", "II"),
        entry("build.box.numeral.3", "III"),
    ];

    /// A stat.
    pub(crate) const HP: TextEntry = entry("build.stat.hp", "HP");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const HP_MEANS: TextEntry = entry(
        "build.stat.hp.means",
        "The damage a unit can take before it is destroyed.",
    );
    /// A stat.
    pub(crate) const DAMAGE: TextEntry = entry("build.stat.damage", "Damage");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const DAMAGE_MEANS: TextEntry = entry(
        "build.stat.damage.means",
        "What one attack takes from its target's HP, before armour.",
    );

    /// Section 10.5: what stands where the damage would, for a kind whose
    /// damage is 0, the Seeder and the Summoner (A159), and the Summoner's
    /// attacks per second, as it never attacks (R21.12).
    pub(crate) const NO_DAMAGE: TextEntry = entry("build.stat.no_damage", "-");
    /// Section 10.5, "Summoning": the line under the Summoner's stats;
    /// COUNT is the Thralls of a group and N the time between two groups in
    /// seconds (R21.14).
    pub(crate) const SUMMONS: TextEntry = entry("build.summons", "Summons COUNT Thralls every N s");
    /// The heading of the Thrall's stats under the Summoner's in the shop's
    /// stat block (section 10.5; A233) and the Units guide (10.15; A238).
    pub(crate) const EACH_THRALL: TextEntry = entry("build.each_thrall", "Each Thrall");
    /// A stat.
    pub(crate) const RANGE: TextEntry = entry("build.stat.range", "Range");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const RANGE_MEANS: TextEntry = entry(
        "build.stat.range.means",
        "How far away the unit can attack.",
    );
    /// A stat, shown only where the kind has one.
    pub(crate) const MIN_RANGE: TextEntry = entry("build.stat.min_range", "Minimum range");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const MIN_RANGE_MEANS: TextEntry = entry(
        "build.stat.min_range.means",
        "The unit cannot attack an enemy nearer than this.",
    );
    /// A stat.
    pub(crate) const ATTACKS: TextEntry = entry("build.stat.attacks", "Attacks/s");
    /// Its name in full, the heading of its card and its name in the Units
    /// guide's group "What the stats mean" (R18.9).
    pub(crate) const ATTACKS_LONG: TextEntry =
        entry("build.stat.attacks_long", "Attacks per second");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const ATTACKS_MEANS: TextEntry = entry(
        "build.stat.attacks.means",
        "How often the unit attacks.",
    );
    /// A stat worked from two others: damage x attacks per second (A171).
    /// The letters stand where an icon would, and in the Units guide.
    pub(crate) const DPS: TextEntry = entry("build.stat.dps", "DPS");
    /// The label of the letters "DPS" for R11.8.
    pub(crate) const DPS_LONG: TextEntry = entry("build.stat.dps_long", "Damage per second");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const DPS_MEANS: TextEntry = entry(
        "build.stat.dps.means",
        "Damage per second: damage x attacks per second against one target, before armour.",
    );
    /// A stat, shown for every kind that is not melee (A172).
    pub(crate) const PROJECTILE_SPEED: TextEntry =
        entry("build.stat.projectile_speed", "Projectile speed");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const PROJECTILE_SPEED_MEANS: TextEntry = entry(
        "build.stat.projectile_speed.means",
        "How fast its shot travels. An instant shot lands at once.",
    );
    /// Where the projectile speed of an instant shot would stand (the
    /// Sniper's; R8.11).
    pub(crate) const INSTANT: TextEntry = entry("build.stat.instant", "instant");
    /// What a level would add to a stat, beside it while Level up is
    /// hovered or focused (A171); N is the amount.
    pub(crate) const GAIN: TextEntry = entry("build.box.gain", "+N");
    /// A stat.
    pub(crate) const MOVE_SPEED: TextEntry = entry("build.stat.move_speed", "Move speed");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const MOVE_SPEED_MEANS: TextEntry = entry(
        "build.stat.move_speed.means",
        "How far the unit moves in a second.",
    );
    /// A stat.
    pub(crate) const ARMOUR: TextEntry = entry("build.stat.armour", "Armour");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const ARMOUR_MEANS: TextEntry = entry(
        "build.stat.armour.means",
        "Taken off every hit before it lands, so a hit of 100 on 30 armour removes 70. A hit always removes at least 1. Strong against many small hits, weak against a few large ones.",
    );
    /// A stat, shown only where the kind has one.
    pub(crate) const SPLASH: TextEntry = entry("build.stat.splash", "Splash radius");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const SPLASH_MEANS: TextEntry = entry(
        "build.stat.splash.means",
        "Its attack also hits enemies within this distance of where it lands. A melee attack's splash deals 70%.",
    );
    /// A stat, shown only where the kind has one.
    pub(crate) const BARRIER_RADIUS: TextEntry = entry("build.stat.barrier_radius", "Barrier radius");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const BARRIER_RADIUS_MEANS: TextEntry = entry(
        "build.stat.barrier_radius.means",
        "The size of the barrier that stops enemy shots.",
    );
    /// A stat, shown only where the kind has one.
    pub(crate) const BARRIER_HP: TextEntry = entry("build.stat.barrier_hp", "Barrier HP");
    /// Its card's text (R18.9; section 10.5, "What a stat means").
    pub(crate) const BARRIER_HP_MEANS: TextEntry = entry(
        "build.stat.barrier_hp.means",
        "The damage the barrier absorbs before it breaks.",
    );
    /// A column of the statistics.
    pub(crate) const LAST_ROUND: TextEntry = entry("build.last_round", "Last round");
    /// A column of the statistics.
    pub(crate) const WHOLE_MATCH: TextEntry = entry("build.whole_match", "Match");
    /// A row of the statistics: the pack's damage dealt.
    pub(crate) const DAMAGE_DEALT: TextEntry = entry("build.damage_dealt", "Damage");
    /// A row of the statistics.
    pub(crate) const KILLS: TextEntry = entry("build.kills", "Kills");

    /// The heading of the tech tiles.
    pub(crate) const TECHS: TextEntry = entry("build.techs", "Techs");
    /// On a tech's card: no further level of it can be bought.
    pub(crate) const OWNED: TextEntry = entry("build.owned", "Owned");
    /// The last line of the card of a tile with a level bought this build
    /// phase, while planning (A195); N is the gold the refund gives back.
    pub(crate) const REFUND_TECH: TextEntry = entry(
        "build.box.refund_tech",
        "Bought this round. Right click to refund: +N gold",
    );

    /// The panel with several packs selected: their number.
    pub(crate) const SELECTED_COUNT: TextEntry = entry("build.selected_count", "N packs selected");
    /// The panel with several packs selected: their summed cost.
    pub(crate) const SELECTED_COST: TextEntry = entry("build.selected_cost", "Total cost N gold");

    // ---------------------------------------------------------------------------
    // Names and effects.
    // ---------------------------------------------------------------------------

    /// The tech names of section 12.3, in the order of the table (`tech as
    /// usize - 1`).
    pub(crate) const TECH_NAMES: [TextEntry; Tech::COUNT] = [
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
        entry("build.tech.aftershock", "Aftershock"),
        entry("build.tech.toxin", "Toxin"),
        entry("build.tech.incendiary_rounds", "Incendiary Rounds"),
        entry("build.tech.incendiary_canisters", "Incendiary Canisters"),
        entry("build.tech.cryo_canisters", "Cryo Canisters"),
        entry("build.tech.twin_launch", "Twin Launch"),
        entry("build.tech.wide_canisters", "Wide Canisters"),
        entry("build.tech.lingering_ground", "Lingering Ground"),
        entry("build.tech.chaff_bay", "Chaff Bay"),
        entry("build.tech.final_stand", "Final Stand"),
        entry("build.tech.undying", "Undying"),
        entry("build.tech.retribution", "Retribution"),
        entry("build.tech.elusive", "Elusive"),
        entry("build.tech.toxic_skin", "Toxic Skin"),
        entry("build.tech.bulk_up", "Bulk Up"),
        entry("build.tech.regeneration", "Regeneration"),
        entry("build.tech.ranged_spawns", "Ranged Spawns"),
        entry("build.tech.necromancy", "Necromancy"),
        entry("build.tech.acidic_retort", "Acidic Retort"),
        entry("build.tech.healing_spawns", "Healing Spawns"),
        entry("build.tech.soul_link", "Soul Link"),
        entry("build.tech.swift_summoning", "Swift Summoning"),
    ];

    /// The effects of section 12.3, in the order of the table, without the
    /// numbers of the rules they cite.
    pub(crate) const TECH_EFFECTS: [TextEntry; Tech::COUNT] = [
        entry("build.effect.range_boost", "Attack range +40."),
        entry("build.effect.armour_boost", "Armour +30."),
        entry(
            "build.effect.splash_boost",
            "Splash radius +10.",
        ),
        entry("build.effect.hardened_frame", "Maximum HP x 6/5."),
        entry("build.effect.overdrive", "Move speed x 6/5."),
        entry("build.effect.high_caliber", "Damage x 23/20."),
        entry("build.effect.rapid_fire", "Attacks per second +0.2."),
        entry("build.effect.frenzy", "Attacks per second +0.25."),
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
            "Each shot can pass through two more units.",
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
            "Damage +3 for each other living Chaff of the same owner within 50, counting at most 6.",
        ),
        entry(
            "build.effect.armour_pierce",
            "Its shots ignore armour.",
        ),
        entry(
            "build.effect.lifesteal",
            "After each attack it heals 3/10 of the damage dealt x (1 - its HP fraction when it attacked), up to maximum HP.",
        ),
        entry(
            "build.effect.dual_weapon",
            "In a tick in which it shoots at a rocket it may also attack a unit; the one cooldown covers both.",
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
            "When it dies, enemy units within 60 take 250 damage, reduced by armour.",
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
        entry(
            "build.effect.aftershock",
            "One second after its shot bursts, a second blast in the same area deals half the shot's damage.",
        ),
        entry(
            "build.effect.toxin",
            "Each unit its shot hits has a 50% chance to gain a stack of poison: 2% of its maximum HP a second for 4 s, up to 5 stacks.",
        ),
        entry(
            "build.effect.incendiary_rounds",
            "Each hit has a 30% chance to set the unit burning: 30 damage a second for 3 s.",
        ),
        entry(
            "build.effect.incendiary_canisters",
            "Its ground burns: a unit standing on it loses 40 HP a second, ignoring armour.",
        ),
        entry(
            "build.effect.cryo_canisters",
            "Its ground freezes: a unit that has stood on it for 1.5 seconds is frozen for 0.75 seconds.",
        ),
        entry(
            "build.effect.twin_launch",
            "Each launch fires a second canister at a second enemy in range.",
        ),
        entry(
            "build.effect.wide_canisters",
            "Splash radius +10, so its ground is wider.",
        ),
        entry(
            "build.effect.lingering_ground",
            "Its ground lasts 2 seconds longer.",
        ),
        entry(
            "build.effect.chaff_bay",
            "When it dies, Chaff appear where it stood: 5, and more the higher its maximum HP.",
        ),
        entry(
            "build.effect.final_stand",
            "The first time it falls to 30% of its HP it becomes intangible for 2 seconds: it cannot be targeted or damaged, and shots pass through it.",
        ),
        entry(
            "build.effect.undying",
            "The first time it would die it instead freezes, intangible, for 2 seconds while its HP rises to 30%, then fights on at double move speed for 6 seconds.",
        ),
        entry(
            "build.effect.retribution",
            "When an enemy within its reach strikes it, it has a 30% chance to strike back at once, without spending its cooldown.",
        ),
        entry(
            "build.effect.elusive",
            "Each attack gives a stack: +2% chance to dodge a shot or a blow aimed at it. At 7 stacks it is shrouded: it dodges the next one for certain, and the stacks start again.",
        ),
        entry(
            "build.effect.toxic_skin",
            "Each enemy that strikes it has a 50% chance to gain a stack of poison.",
        ),
        entry(
            "build.effect.bulk_up",
            "The first time it falls to 50% of its HP, for 10 seconds it takes 30% less damage, heals 20 HP a second and deals 30 more damage.",
        ),
        entry(
            "build.effect.regeneration",
            "It heals 4% of its maximum HP a second.",
        ),
        entry(
            "build.effect.ranged_spawns",
            "Its Thralls shoot: attack range 140.",
        ),
        entry(
            "build.effect.necromancy",
            "Each unit that dies within its range gives it soul essence. At 15, the next unit to die there rises again on its side. A risen unit rises only once.",
        ),
        entry(
            "build.effect.acidic_retort",
            "A Thrall or a Necromancy copy that dies explodes: 100 damage within 60, and acid on the ground there for 6 seconds that halves armour and adds 20% to damage taken.",
        ),
        entry(
            "build.effect.healing_spawns",
            "A Thrall or a Necromancy copy that dies heals allies within 60 by its maximum HP.",
        ),
        entry(
            "build.effect.soul_link",
            "Each of your Thralls and Necromancy copies has +5% HP, armour and damage for every other one of yours alive.",
        ),
        entry(
            "build.effect.swift_summoning",
            "It summons its Thralls 1 second sooner.",
        ),
    ];

    /// The effects that differ by kind (A234): for the kind named, the text
    /// in place of the tech's in [`TECH_EFFECTS`]. In the order of section
    /// 12.3, then of section 12.1.
    pub(crate) const KIND_EFFECTS: [((Tech, UnitKind), TextEntry); 3] = [
        (
            (Tech::SplashBoost, UnitKind::Artillery),
            entry("build.effect.splash_boost.artillery", "Splash radius +15."),
        ),
        (
            (Tech::SplashBoost, UnitKind::Berserker),
            entry("build.effect.splash_boost.berserker", "Splash radius becomes 12."),
        ),
        (
            (Tech::Regeneration, UnitKind::Sentinel),
            entry(
                "build.effect.regeneration.sentinel",
                "It heals 2% of its maximum HP a second.",
            ),
        ),
    ];

    /// The effect of a level 2 or 3 of each tech that has levels: the
    /// column "Levels 2 and 3, each" of R8.1, in the words of
    /// [`TECH_EFFECTS`]. In the order of section 12.3.
    pub(crate) const LATER_LEVEL_EFFECTS: [(&str, TextEntry); 14] = [
        ("range_boost", entry("build.later.range_boost", "Attack range +20.")),
        ("armour_boost", entry("build.later.armour_boost", "Armour +15.")),
        (
            "splash_boost",
            entry(
                "build.later.splash_boost",
                "Splash radius +5.",
            ),
        ),
        ("hardened_frame", entry("build.later.hardened_frame", "Maximum HP x 11/10.")),
        ("overdrive", entry("build.later.overdrive", "Move speed x 11/10.")),
        ("high_caliber", entry("build.later.high_caliber", "Damage x 43/40.")),
        ("rapid_fire", entry("build.later.rapid_fire", "Attacks per second +0.1.")),
        ("frenzy", entry("build.later.frenzy", "Attacks per second +0.125.")),
        ("expand_barrier", entry("build.later.expand_barrier", "Barrier radius +15.")),
        ("blast_radius", entry("build.later.blast_radius", "Splash radius +12.5.")),
        ("fortify", entry("build.later.fortify", "Maximum HP +125 and armour +7.5.")),
        ("wide_canisters", entry("build.later.wide_canisters", "Splash radius +5.")),
        (
            "lingering_ground",
            entry("build.later.lingering_ground", "Its ground lasts 1 second longer."),
        ),
        (
            "swift_summoning",
            entry(
                "build.later.swift_summoning",
                "It summons its Thralls another second sooner.",
            ),
        ),
    ];

    /// The effects of a level 2 or 3 that differ by kind (A234), in place of
    /// the tech's in [`LATER_LEVEL_EFFECTS`].
    pub(crate) const KIND_LATER_LEVEL_EFFECTS: [((Tech, UnitKind), TextEntry); 1] = [(
        (Tech::SplashBoost, UnitKind::Artillery),
        entry("build.later.splash_boost.artillery", "Splash radius +7.5."),
    )];

    /// The two letters a behaviour tech's tile shows in place of an icon
    /// (section 10.5, "Icons"), each with the tech's name in the data.
    pub(crate) const TECH_LETTERS: [(&str, TextEntry); 37] = [
        ("pierce", entry("build.letters.pierce", "Pi")),
        ("evasion", entry("build.letters.evasion", "Ev")),
        ("cleave", entry("build.letters.cleave", "Cl")),
        ("slow_shells", entry("build.letters.slow_shells", "SS")),
        ("overwhelm", entry("build.letters.overwhelm", "Ow")),
        ("armour_pierce", entry("build.letters.armour_pierce", "AP")),
        ("lifesteal", entry("build.letters.lifesteal", "Li")),
        ("dual_weapon", entry("build.letters.dual_weapon", "DW")),
        ("entrench", entry("build.letters.entrench", "En")),
        ("taunt_aura", entry("build.letters.taunt_aura", "TA")),
        ("unstoppable", entry("build.letters.unstoppable", "Un")),
        ("death_throes", entry("build.letters.death_throes", "DT")),
        ("charge", entry("build.letters.charge", "Ch")),
        ("expendable", entry("build.letters.expendable", "Ex")),
        ("scavenge", entry("build.letters.scavenge", "Sc")),
        ("reflective_barrier", entry("build.letters.reflective_barrier", "RB")),
        ("flak_burst", entry("build.letters.flak_burst", "FB")),
        ("aftershock", entry("build.letters.aftershock", "Af")),
        ("toxin", entry("build.letters.toxin", "To")),
        ("incendiary_rounds", entry("build.letters.incendiary_rounds", "IR")),
        ("incendiary_canisters", entry("build.letters.incendiary_canisters", "IC")),
        ("cryo_canisters", entry("build.letters.cryo_canisters", "CC")),
        ("twin_launch", entry("build.letters.twin_launch", "TL")),
        ("lingering_ground", entry("build.letters.lingering_ground", "LG")),
        ("chaff_bay", entry("build.letters.chaff_bay", "CB")),
        ("final_stand", entry("build.letters.final_stand", "FS")),
        ("undying", entry("build.letters.undying", "Ud")),
        ("retribution", entry("build.letters.retribution", "Re")),
        ("elusive", entry("build.letters.elusive", "El")),
        ("toxic_skin", entry("build.letters.toxic_skin", "TS")),
        ("bulk_up", entry("build.letters.bulk_up", "BU")),
        ("regeneration", entry("build.letters.regeneration", "Rg")),
        ("necromancy", entry("build.letters.necromancy", "Ne")),
        ("acidic_retort", entry("build.letters.acidic_retort", "AR")),
        ("healing_spawns", entry("build.letters.healing_spawns", "HS")),
        ("soul_link", entry("build.letters.soul_link", "SL")),
        ("swift_summoning", entry("build.letters.swift_summoning", "Sw")),
    ];
}

/// The screen's whole part of the table: the texts that stand alone, then
/// the tech names and the tech effects. The names of packs and kinds are
/// the base's, which every screen shares. An array, as `build.rs` takes it.
pub(crate) const ALL: [TextEntry; LIST.len()] = *LIST.first_chunk().expect("the whole list");

/// A tech's name.
pub(crate) fn tech_name(tech: Tech) -> &'static str {
    text(&TECH_NAMES[tech as usize - 1])
}

/// A tech's effect for `kind`: what it does for that kind and no other
/// (A234).
pub(crate) fn tech_effect(tech: Tech, kind: UnitKind) -> &'static str {
    let own = of_kind(&KIND_EFFECTS, tech, kind);
    text(own.unwrap_or(&TECH_EFFECTS[tech as usize - 1]))
}

/// The text `by_kind` has for `tech` and `kind`, if the tech's differs for
/// that kind.
fn of_kind(
    by_kind: &'static [((Tech, UnitKind), TextEntry)],
    tech: Tech,
    kind: UnitKind,
) -> Option<&'static TextEntry> {
    by_kind
        .iter()
        .find(|(of, _)| *of == (tech, kind))
        .map(|(_, entry)| entry)
}

/// The name of `tech` in the data, the last part of its keys in the text
/// table: "range_boost".
fn data_name(tech: Tech) -> &'static str {
    tech.identifier()
}

/// The effect of level `level` of `tech` for `kind` (R8.1): the tech's text
/// of section 12.3 for its first level, and for a later one the change of
/// each further level. A tech with one level has only the first.
pub(crate) fn tech_level_effect(tech: Tech, kind: UnitKind, level: u8) -> &'static str {
    let name = data_name(tech);
    let later = LATER_LEVEL_EFFECTS
        .iter()
        .find(|(of, _)| *of == name)
        .filter(|_| level > 1);
    later.map_or_else(
        || tech_effect(tech, kind),
        |(_, usual)| text(of_kind(&KIND_LATER_LEVEL_EFFECTS, tech, kind).unwrap_or(usual)),
    )
}

/// The two letters of a behaviour tech's tile; `None` for a stat tech,
/// whose tile shows a stat's icon.
pub(crate) fn tech_letters(tech: Tech) -> Option<&'static str> {
    let name = data_name(tech);
    TECH_LETTERS
        .iter()
        .find(|(of, _)| *of == name)
        .map(|(_, entry)| text(entry))
}

/// A level as a tile and a card write it: I, II or III.
pub(crate) fn numeral(level: u8) -> &'static str {
    let index = usize::from(level.clamp(1, 3)) - 1;
    text(&LEVEL_NUMERALS[index])
}
