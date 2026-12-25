//! What a pack, a tech and a level cost a player (SPECS.md rule R20.16).
//!
//! Plan checking (R8.22 steps 4 and 5) and what a pack records as `paid`
//! (R20.9) read every price here, and so can a screen or the AI that shows
//! or weighs one. A price starts from sections 12.2, 12.4 and R17.10; the
//! cards that change it (Surplus Stock, Mass-Produced, Elite, Standardized
//! Manufacturing, Research Grant, Field Research, Field Academy) are those
//! the player holds, so with the setting off none does.
//!
//! "A price is worked out in this order, each step on the result of the one
//! before", and "each step is rounded down to whole gold".

use crate::data::card_economy::{
    ELITE_PRICE, FIELD_ACADEMY_PRICE, FIELD_RESEARCH_LESS, LEAST_TECH_PRICE, MASS_PRODUCED_LESS,
    RESEARCH_GRANT_LESS, STANDARDIZED_TECH_STEP, SURPLUS_STOCK_LESS,
};
use crate::data::{Card, UnitKind, pack, rule_constants};
use crate::num::{Ratio, UnitId};
use crate::rules::{OwnedTech, PlayerState, tech_cost};

/// `amount` x `by`, "rounded down" (R20.11, R20.16, R20.18): a share of a
/// whole number of gold or experience.
pub(in crate::rules) fn share_of(amount: u32, by: Ratio) -> u32 {
    let scaled = i64::from(amount).saturating_mul(by.n).div_euclid(by.d);
    u32::try_from(scaled).unwrap_or(u32::MAX)
}

/// R20.16, a pack: what one pack of `kind` costs `player`: "the cost of
/// section 12.2; less 25 with Surplus Stock for a tier 1 pack; less 100
/// with Mass-Produced for its kind; then x 7/4 with Elite for its kind".
pub fn pack_price(player: &PlayerState, kind: UnitKind) -> u32 {
    let row = pack(kind);
    let mut price = row.cost;
    if row.tier == 1 && player.holds(Card::SurplusStock) {
        price = price.saturating_sub(SURPLUS_STOCK_LESS);
    }
    if player.holds_for(Card::MassProduced, kind) {
        price = price.saturating_sub(MASS_PRODUCED_LESS);
    }
    if player.holds_for(Card::Elite, kind) {
        price = share_of(price, ELITE_PRICE);
    }
    price
}

/// R20.16, a level (R17.10): what one level of a pack of `kind` costs
/// `player`: "the pack's cost of section 12.2, halved with Field Academy".
pub fn level_price(player: &PlayerState, kind: UnitKind) -> u32 {
    let price = pack(kind).cost;
    if player.holds(Card::FieldAcademy) {
        share_of(price, FIELD_ACADEMY_PRICE)
    } else {
        price
    }
}

/// [`level_price`] for the pack of `player` named `named` by a plan's
/// `levels`; nothing for an entry that names no pack, which the levels'
/// check refuses.
pub(in crate::rules) fn level_price_of(player: &PlayerState, named: UnitId) -> u32 {
    player
        .placed_pack(named)
        .map_or(0, |placed| level_price(player, placed.kind))
}

/// R20.9: what a pack that arrived as a drop or a free copy has as `paid`,
/// and so what it sells for: "the cost of section 12.2 for its kind times
/// its level, whatever the player's cards".
pub fn drop_paid(kind: UnitKind, level: u32) -> u32 {
    pack(kind).cost.saturating_mul(level)
}

/// R20.16, a tech (R8.22 step 4): what the next tech for `kind` costs
/// `player`, who has bought `bought` in this round's plan before it: the
/// price without Field Research, "less 100 with an unused Field Research
/// ...: each tech of the plan, in the order bought, takes one unused card
/// ..., and a tech that finds none pays the whole price; never below 100".
/// Each tech of `bought` took one, so this one finds a card when the player
/// holds more unused ones than that.
pub fn next_tech_price(player: &PlayerState, bought: &[OwnedTech], kind: UnitKind) -> u32 {
    let price = price_before_field_research(player, bought, kind);
    let less = if bought.len() < unused_field_research(player) {
        FIELD_RESEARCH_LESS
    } else {
        0
    };
    price.saturating_sub(less).max(LEAST_TECH_PRICE)
}

/// R20.18, Prototype: [`next_tech_price`] with "an unused Field Research not
/// counted and not used up", for a player who has bought no tech this round.
pub(super) fn tech_price_without_field_research(player: &PlayerState, kind: UnitKind) -> u32 {
    price_before_field_research(player, &[], kind).max(LEAST_TECH_PRICE)
}

/// R20.16, a tech: "200 + 200 x (techs and tech levels owned for the kind),
/// or 200 + 100 x that number with Standardized Manufacturing; less 75 with
/// Research Grant", those of `bought` counting as owned.
fn price_before_field_research(player: &PlayerState, bought: &[OwnedTech], kind: UnitKind) -> u32 {
    let in_this_plan = bought.iter().filter(|tech| tech.kind == kind).count();
    let owned = player.techs_owned_for(kind).saturating_add(in_this_plan);
    let owned = u32::try_from(owned).unwrap_or(u32::MAX);
    let price = if player.holds(Card::StandardizedManufacturing) {
        STANDARDIZED_TECH_STEP
            .saturating_mul(owned)
            .saturating_add(rule_constants().tech_cost_base)
    } else {
        tech_cost(owned)
    };
    if player.holds(Card::ResearchGrant) {
        price.saturating_sub(RESEARCH_GRANT_LESS)
    } else {
        price
    }
}

/// R20.16: how many Field Research cards `player` holds that no tech
/// purchase has used up.
fn unused_field_research(player: &PlayerState) -> usize {
    player
        .cards
        .iter()
        .filter(|held| held.card == Card::FieldResearch && !held.used)
        .count()
}

/// R20.16: a plan of `player` bought `techs` techs: each "takes one unused
/// card, the one taken first", which "that purchase uses up (its `used`
/// becomes yes)"; the cards beyond that number stay unused.
pub(in crate::rules) fn use_up_field_research(player: &mut PlayerState, techs: usize) {
    player
        .cards
        .iter_mut()
        .filter(|held| held.card == Card::FieldResearch && !held.used)
        .take(techs)
        .for_each(|held| held.used = true);
}

/// R20.16, a tech (R8.22 step 4): the summed price for `player` of buying
/// the techs `bought`, in that order, each at its [`next_tech_price`] after
/// those before it. `None` when the sum does not fit.
pub fn techs_price(player: &PlayerState, bought: &[OwnedTech]) -> Option<u32> {
    let mut cost = 0u32;
    for (index, tech) in bought.iter().enumerate() {
        let before = bought.get(..index).unwrap_or_default();
        cost = cost.checked_add(next_tech_price(player, before, tech.kind))?;
    }
    Some(cost)
}
