//! The names and texts of the reinforcement cards (SPECS.md sections 5.5,
//! 12.17 and 20.10): the columns "Name" and "Text" of the card table, which
//! a test compares with them, and the names of the seven categories.
//! Several screens show them, so they are the base's.

use sim::data::{Card, CardCategory, card_row};
use sim::{OfferedCard, UnitKind};

use super::pieces::{fill, pack_name};
use crate::base::context::text;
use crate::base::text::{TextEntry, entry, texts};

texts! {
    /// Every text of this file, in the file's order.
    pub(crate) const TEXT;

    /// The categories of section 12.17, in its order.
    const CATEGORIES: [TextEntry; 7] = [
        entry("base.card.category.unit_drops", "Unit drops"),
        entry("base.card.category.kind_upgrades", "Kind upgrades"),
        entry("base.card.category.economy", "Economy"),
        entry("base.card.category.deployment", "Deployment"),
        entry("base.card.category.army_wide", "Army-wide"),
        entry("base.card.category.variants", "Variants"),
        entry("base.card.category.tech_and_veterancy", "Tech and veterancy"),
    ];
    /// A template's name with the kind it is offered with: "Improved
    /// Rangers" (R20.5). CARD is the card's name, KIND the pack's.
    const TEMPLATE_NAME: TextEntry = entry("base.card.template_name", "CARD KIND");
    /// The cost of a card that costs nothing (section 20.10).
    pub(crate) const FREE: TextEntry = entry("base.card.free", "Free");
    /// Veteran's cost, which counts packs (R20.18): N per cent of a pack's
    /// cost for each.
    pub(crate) const PER_PACK: TextEntry = entry("base.card.per_pack", "N% per pack");
    /// The category of a card about one kind its name does not say.
    pub(crate) const CATEGORY_KIND: TextEntry = entry("base.card.category_kind", "CATEGORY · KIND");
    /// Each card's name and text, in the order of section 12.17.
    const CARDS: [(TextEntry, TextEntry); Card::COUNT] = [
        (entry("base.card.swarm_drop", "Swarm Drop"), entry("base.card.swarm_drop.text", "One Chaff pack.")),
        (entry("base.card.skirmish_drop", "Skirmish Drop"), entry("base.card.skirmish_drop.text", "One Skirmishers pack.")),
        (entry("base.card.wild_drop", "Wild Drop"), entry("base.card.wild_drop.text", "One tier 2 pack of a kind picked at random for you.")),
        (entry("base.card.recon_drop", "Recon Drop"), entry("base.card.recon_drop.text", "One Scouts pack at level 2.")),
        (entry("base.card.marksman_drop", "Marksman Drop"), entry("base.card.marksman_drop.text", "One Sniper at level 2.")),
        (entry("base.card.line_drop", "Line Drop"), entry("base.card.line_drop.text", "One tier 2 pack of your choice.")),
        (entry("base.card.twin_drop", "Twin Drop"), entry("base.card.twin_drop.text", "Two packs of one tier 2 kind of your choice.")),
        (entry("base.card.veteran_drop", "Veteran Drop"), entry("base.card.veteran_drop.text", "One tier 2 pack of your choice at level 2.")),
        (entry("base.card.heavy_drop", "Heavy Drop"), entry("base.card.heavy_drop.text", "One tier 3 pack of your choice, with one free tech for its kind that would cost you 400 or less.")),
        (entry("base.card.elite_drop", "Elite Drop"), entry("base.card.elite_drop.text", "One tier 2 pack of your choice at level 3.")),
        (entry("base.card.reinforced", "Reinforced"), entry("base.card.reinforced.text", "Maximum HP +15%.")),
        (entry("base.card.swift", "Swift"), entry("base.card.swift.text", "Move speed +50%.")),
        (entry("base.card.sharpened", "Sharpened"), entry("base.card.sharpened.text", "Damage +20%.")),
        (entry("base.card.extended", "Extended"), entry("base.card.extended.text", "Attack range +60.")),
        (entry("base.card.rapid", "Rapid"), entry("base.card.rapid.text", "Attacks per second +30%.")),
        (entry("base.card.improved", "Improved"), entry("base.card.improved.text", "Maximum HP +20% and damage +10%.")),
        (entry("base.card.plated", "Plated"), entry("base.card.plated.text", "Armour +20.")),
        (entry("base.card.elite", "Elite"), entry("base.card.elite.text", "Every pack of this kind you buy from now on starts at level 2 and costs 75% more.")),
        (entry("base.card.veteran", "Veteran"), entry("base.card.veteran.text", "Every pack of this kind you own gains a level.")),
        (entry("base.card.supply_line", "Supply Line"), entry("base.card.supply_line.text", "+40 gold at the start of every later round.")),
        (entry("base.card.salvage_rights", "Salvage Rights"), entry("base.card.salvage_rights.text", "After each battle, 1 gold for every 10 gold of enemy units your army destroyed, up to 75.")),
        (entry("base.card.consolation_fund", "Consolation Fund"), entry("base.card.consolation_fund.text", "+50 gold after each round you lose.")),
        (entry("base.card.surplus_stock", "Surplus Stock"), entry("base.card.surplus_stock.text", "Tier 1 packs cost 25 less.")),
        (entry("base.card.bulk_order", "Bulk Order"), entry("base.card.bulk_order.text", "Every third tier 1 pack you buy brings a free copy of it.")),
        (entry("base.card.mass_produced", "Mass-Produced"), entry("base.card.mass_produced.text", "Packs of this kind cost 100 less. Its units have 25% less damage and HP.")),
        (entry("base.card.research_grant", "Research Grant"), entry("base.card.research_grant.text", "Every tech costs 75 less, never below 100.")),
        (entry("base.card.field_academy", "Field Academy"), entry("base.card.field_academy.text", "A pack level costs half the pack's cost.")),
        (entry("base.card.interest", "Interest"), entry("base.card.interest.text", "Each round, +10% of the gold you kept, up to 50.")),
        (entry("base.card.investment", "Investment"), entry("base.card.investment.text", "+300 gold at the start of the third round from now.")),
        (entry("base.card.war_chest", "War Chest"), entry("base.card.war_chest.text", "+100 gold at the start of every later round.")),
        (entry("base.card.rapid_deployment", "Rapid Deployment"), entry("base.card.rapid_deployment.text", "This round you may buy 2 more packs.")),
        (entry("base.card.redeploy", "Redeploy"), entry("base.card.redeploy.text", "This round you may move and turn up to 2 packs placed in earlier rounds.")),
        (entry("base.card.recycler", "Recycler"), entry("base.card.recycler.text", "You may sell 2 more packs every round.")),
        (entry("base.card.extra_deployment", "Extra Deployment"), entry("base.card.extra_deployment.text", "Packs per round +1.")),
        (entry("base.card.mobile_command", "Mobile Command"), entry("base.card.mobile_command.text", "Every round you may move and turn one pack placed in an earlier round.")),
        (entry("base.card.mobile_beacon", "Mobile Beacon"), entry("base.card.mobile_beacon.text", "This round, draw a path with one bend: the units that start inside its circle follow it.")),
        (entry("base.card.command_beacon", "Command Beacon"), entry("base.card.command_beacon.text", "Every round, draw a path with one bend: the units that start inside its circle follow it.")),
        (entry("base.card.forced_march", "Forced March"), entry("base.card.forced_march.text", "Move speed +25%.")),
        (entry("base.card.opening_volley", "Opening Volley"), entry("base.card.opening_volley.text", "Each unit's first attack of a battle deals +50% damage.")),
        (entry("base.card.drilled_crews", "Drilled Crews"), entry("base.card.drilled_crews.text", "Your packs gain experience 25% faster.")),
        (entry("base.card.deployment_shields", "Deployment Shields"), entry("base.card.deployment_shields.text", "Each unit starts a battle with a shield of 15% of its maximum HP.")),
        (entry("base.card.adrenaline", "Adrenaline"), entry("base.card.adrenaline.text", "Attacks per second +25% for the first 5 seconds of a battle.")),
        (entry("base.card.last_stand", "Last Stand"), entry("base.card.last_stand.text", "A unit below 40% of its maximum HP takes 35% less damage.")),
        (entry("base.card.hardened_army", "Hardened Army"), entry("base.card.hardened_army.text", "Maximum HP +20%.")),
        (entry("base.card.munitions", "Munitions"), entry("base.card.munitions.text", "Damage +20%.")),
        (entry("base.card.field_repairs", "Field Repairs"), entry("base.card.field_repairs.text", "A unit that has not been hit for 2 seconds heals 8% of its maximum HP a second.")),
        (entry("base.card.attrition_doctrine", "Attrition Doctrine"), entry("base.card.attrition_doctrine.text", "From 20 seconds into a battle, damage +25%.")),
        (entry("base.card.combined_arms", "Combined Arms"), entry("base.card.combined_arms.text", "+3% maximum HP and damage for each different kind in your army, up to +18%.")),
        (entry("base.card.spearhead", "Spearhead"), entry("base.card.spearhead.text", "The kind you own the most packs of gains +25% maximum HP and damage.")),
        (entry("base.card.corrosive_darts", "Corrosive Darts"), entry("base.card.corrosive_darts.text", "Each hit has a 20% chance to lower the target's armour by 2 for the battle.")),
        (entry("base.card.tracer_rounds", "Tracer Rounds"), entry("base.card.tracer_rounds.text", "Each hit marks the target for 3 seconds: it takes +15% damage.")),
        (entry("base.card.scorch_flak", "Scorch Flak"), entry("base.card.scorch_flak.text", "Each hit on a unit sets it burning: 60 damage a second for 3 seconds.")),
        (entry("base.card.rending_blades", "Rending Blades"), entry("base.card.rending_blades.text", "Each hit lowers the target's armour by 5 for the battle.")),
        (entry("base.card.toxic_swarm", "Toxic Swarm"), entry("base.card.toxic_swarm.text", "A Chaff that dies leaves a toxic pool for 10 seconds. It poisons every unit in it, yours too.")),
        (entry("base.card.flame_lance", "Flame Lance"), entry("base.card.flame_lance.text", "Each hit sets the target burning: 60 damage a second for 3 seconds.")),
        (entry("base.card.concussive_blows", "Concussive Blows"), entry("base.card.concussive_blows.text", "Each blow slows and chills its target and every unit its splash reaches. Three chills freeze a unit for 2 seconds.")),
        (entry("base.card.frost_bolts", "Frost Bolts"), entry("base.card.frost_bolts.text", "Every unit the shot hits is slowed and chilled. Three chills freeze it for 2 seconds.")),
        (entry("base.card.shock_hammer", "Shock Hammer"), entry("base.card.shock_hammer.text", "Every second attack freezes each unit it hits for 1 second.")),
        (entry("base.card.cryo_rounds", "Cryo Rounds"), entry("base.card.cryo_rounds.text", "Each hit chills the target. Two chills freeze it for 2 seconds.")),
        (entry("base.card.hunters_mark", "Hunter's Mark"), entry("base.card.hunters_mark.text", "The shot marks its target for 5 seconds: it takes +100% damage.")),
        (entry("base.card.toxic_canisters", "Toxic Canisters"), entry("base.card.toxic_canisters.text", "Its ground poisons the units standing on it, yours too.")),
        (entry("base.card.static_barrier", "Static Barrier"), entry("base.card.static_barrier.text", "Enemy units inside its barrier are slowed and chilled. After 1.5 seconds inside they freeze for 2 seconds.")),
        (entry("base.card.incendiary_shells", "Incendiary Shells"), entry("base.card.incendiary_shells.text", "Each shell sets the units it hits burning and leaves burning ground for 4 seconds. The ground burns every unit on it, yours too.")),
        (entry("base.card.toxic_pulse", "Toxic Pulse"), entry("base.card.toxic_pulse.text", "Its burst poisons every unit it reaches and leaves a toxic pool for 3 seconds. The pool poisons your units too.")),
        (entry("base.card.field_research", "Field Research"), entry("base.card.field_research.text", "Your next tech costs 100 less.")),
        (entry("base.card.drill", "Drill"), entry("base.card.drill.text", "One pack gains experience: half of what its next level needs.")),
        (entry("base.card.prototype", "Prototype"), entry("base.card.prototype.text", "One tech that would cost you 400 or less, free.")),
        (entry("base.card.battlefield_promotion", "Battlefield Promotion"), entry("base.card.battlefield_promotion.text", "One tier 1 or tier 2 pack gains a level.")),
        (entry("base.card.war_college", "War College"), entry("base.card.war_college.text", "Every pack you own gains 360 experience.")),
        (entry("base.card.standardized_manufacturing", "Standardized Manufacturing"), entry("base.card.standardized_manufacturing.text", "Each tech you own for a kind raises its next tech's cost by 100, not 200.")),
        (entry("base.card.cross_training", "Cross-Training"), entry("base.card.cross_training.text", "One kind may buy one tech it cannot normally have.")),
        (entry("base.card.mastery", "Mastery"), entry("base.card.mastery.text", "One tech with levels that you own goes to level 3.")),
    ];
}

/// The row of [`CARDS`] of `card`.
fn row(card: Card) -> &'static (TextEntry, TextEntry) {
    // A card's number is 1 to 72, its place in the table (section 12.17).
    &CARDS[usize::from(card.number()) - 1]
}

/// The card's name, as "Supply Line".
pub(crate) fn card_name(card: Card) -> &'static str {
    text(&row(card).0)
}

/// The card's name as an offer shows it: a template's with its kind, as
/// "Improved Rangers" (R20.5).
pub(crate) fn offered_name(offered: &OfferedCard) -> String {
    match offered.kind {
        Some(kind) => fill(
            &TEMPLATE_NAME,
            &[("CARD", card_name(offered.card)), ("KIND", pack_name(kind))],
        ),
        None => card_name(offered.card).to_string(),
    }
}

/// The card's text.
pub(crate) fn card_text(card: Card) -> &'static str {
    text(&row(card).1)
}

/// The one kind a variant changes, which its name leaves unsaid:
/// "Corrosive Darts" is the Skirmisher's. `None` for any other card.
pub(crate) fn variant_kind(card: Card) -> Option<UnitKind> {
    let row = card_row(card);
    row.names.filter(|_| row.category == CardCategory::Variant)
}

/// The category's name, as "Unit drops".
pub(crate) fn category_name(category: CardCategory) -> &'static str {
    let index = match category {
        CardCategory::UnitDrop => 0,
        CardCategory::KindUpgrade => 1,
        CardCategory::Economy => 2,
        CardCategory::Deployment => 3,
        CardCategory::ArmyWide => 4,
        CardCategory::Variant => 5,
        CardCategory::TechAndVeterancy => 6,
    };
    text(&CATEGORIES[index])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Section 20.10, "Texts": "Every card name and text is a row of the
    /// text table, from the columns of section 12.17".
    #[test]
    fn section_12_17_every_cards_name_and_text_are_the_specs() {
        let spec = include_str!("../../../../SPECS.md");
        let from = spec.find("### 12.17").expect("section 12.17");
        let to = spec.find("## 13. Dev tools").expect("section 13");
        let mut category = "";
        let mut seen = 0;
        for line in spec[from..to].lines() {
            if let Some(heading) = line.strip_prefix("**") {
                category = heading.split("**").next().unwrap_or_default();
            }
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let Some(card) = cells
                .get(1)
                .and_then(|number| number.parse().ok())
                .and_then(Card::from_number)
            else {
                continue;
            };
            seen += 1;
            assert_eq!(cells[2], format!("`{}`", card.identifier()));
            // Mass-Produced's cell also says which kinds it is open to.
            let name = cells[3].split(" (").next().unwrap_or_default();
            assert_eq!(card_name(card), name);
            assert_eq!(Some(&card_text(card)), cells.iter().rev().nth(1));
            assert_eq!(category_name(card_row(card).category), category);
        }
        assert_eq!(seen, Card::COUNT);
    }

    #[test]
    fn r20_5_a_template_is_named_with_its_kind_and_a_variant_carries_its_own() {
        let offered = |card, kind| OfferedCard { card, kind };
        let improved = offered(Card::Improved, Some(UnitKind::Ranger));
        assert_eq!(offered_name(&improved), "Improved Rangers");
        let darts = offered(Card::CorrosiveDarts, None);
        assert_eq!(offered_name(&darts), "Corrosive Darts");
        assert_eq!(
            variant_kind(Card::CorrosiveDarts),
            Some(UnitKind::Skirmisher)
        );
        // A drop's kind is in its name or its text.
        assert_eq!(variant_kind(Card::SwarmDrop), None);
    }
}
