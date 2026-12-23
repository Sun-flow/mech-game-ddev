//! Reinforcement cards outside a battle (SPECS.md rules R20.2 to R20.10,
//! with the table of section 12.17): the offer, taking a card or skipping,
//! the cards a player holds, and what a card costs.
//!
//! # One file per category
//!
//! A card's own rules are in the file of its category, so the packages
//! that build them (section 20.14) do not meet in one file:
//!
//! | File | Category | Built by |
//! | --- | --- | --- |
//! | [`drops`] | Unit drops, and the plan's `drops` (20.5) | 66 |
//! | [`kind_upgrades`] | Kind upgrades (20.6, 20.7) | 66 (Elite, Veteran), 67 |
//! | [`economy`] | Economy (R20.11, 20.6) | 66 |
//! | [`deployment`] | Deployment, and the plan's `moves`, `sells` and `beacon` (20.8) | 69 |
//! | [`army_wide`] | Army-wide (20.7) | 67 (66 for Drilled Crews) |
//! | [`variants`] | Variants (20.9) | 68 |
//! | [`veterancy`] | Tech and veterancy (20.6) | 66 |
//! | [`prices`] | What a pack, a tech and a level cost a player (R20.16) | 66 |
//!
//! Every category file has the same three functions, which this file calls
//! for a card of that category and which do nothing where the category's
//! package is not built yet or its cards need nothing:
//!
//! - `can_take`: what the card needs of a player, gold aside (R20.3);
//! - `accepts`: whether the choice a plan names is one the card accepts
//!   (R20.14, R20.18);
//! - `when_taken`: what the card does to its player in step 0a of R20.10,
//!   before the other steps read the player.

pub(super) mod army_wide;
pub(super) mod deployment;
pub(super) mod drops;
pub(super) mod economy;
pub(super) mod kind_upgrades;
mod offer;
pub(super) mod prices;
pub(super) mod variants;
pub(super) mod veterancy;

pub use deployment::has_beacon;
pub use deployment::may_place_beacon;
pub use deployment::moves_per_round;
pub use deployment::packs_per_round;
pub use deployment::sells_per_round;
pub use drops::GivenDrop;
pub use drops::drops_given;
pub use economy::grant_card_gold;
pub use kind_upgrades::bought_level;
pub use offer::deal_offer;
pub use offer::draw_offer;
pub use offer::has_offer;
pub use offer::open_kinds;
pub use offer::pool;
pub use prices::drop_paid;
pub use prices::level_price;
pub use prices::next_tech_price;
pub use prices::pack_price;
pub use prices::techs_price;
pub use veterancy::tech_applies_for;

use super::plan::{PlanError, PlanFault, RoundPlan};
use super::{MatchState, PlayerState};
use crate::data::{Card, CardCategory, CardCost, SKIP_GOLD, Tech, UnitKind, card_row, pack};
use crate::num::{Slot, UnitId};

/// R20.7: a card a player holds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HeldCard {
    /// The card.
    pub card: Card,
    /// "The kind a template was drawn with, the kind the player chose, or
    /// the kind Wild Drop drew; for every other card, a variant included",
    /// none (255 where it is written as a number).
    pub kind: Option<UnitKind>,
    /// The tech chosen with it, or none (255).
    pub tech: Option<Tech>,
    /// The round it was taken in.
    pub round: u32,
    /// For Field Research: whether a tech purchase has used it up
    /// (R20.16).
    pub used: bool,
}

/// R20.4, R20.5: one card of an offer, with the kind it was drawn with
/// when it is a template.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OfferedCard {
    /// The card.
    pub card: Card,
    /// The kind a template card was drawn with; `None` for any other card.
    pub kind: Option<UnitKind>,
}

/// R20.4: the offer of a round: "the cards in the order drawn, positions 1
/// to 4", the same for every player of the match.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Offer {
    /// The cards, in the order drawn: at most four.
    pub cards: Vec<OfferedCard>,
    /// R20.15: when the offer holds Wild Drop, its kind for each player who
    /// was not out when the offer was worked out, in slot order; empty
    /// otherwise.
    pub wild_kinds: Vec<(Slot, UnitKind)>,
}

impl Offer {
    /// The card at `position`, 1 to 4, as a plan's `card` names it (R20.8).
    pub fn at(&self, position: u8) -> Option<&OfferedCard> {
        self.cards.get(usize::from(position).checked_sub(1)?)
    }

    /// R20.15: the kind Wild Drop brings the player in `slot`.
    pub fn wild_kind(&self, slot: Slot) -> Option<UnitKind> {
        self.wild_kinds
            .iter()
            .find(|(player, _)| *player == slot)
            .map(|(_, kind)| *kind)
    }
}

/// What a plan chose for its card, read from `card_kind`, `card_tech` and
/// `card_pack` (R20.8) once they were found to be what the card asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CardChoice {
    /// The kind chosen, for a card that asks for one.
    pub kind: Option<UnitKind>,
    /// The tech chosen, for a card that asks for one.
    pub tech: Option<Tech>,
    /// The pack chosen, one the player placed in an earlier round, for a
    /// card that asks for one.
    pub pack: Option<UnitId>,
}

/// R20.3: whether `player` could take `offered`, gold aside.
///
/// A card that is not repeatable cannot be taken once a player holds it
/// from an earlier round, with the same kind for a template (R20.7; "Two
/// players may take the same card in the same round"). Beyond that each
/// category says what its cards need. The pool (R20.3), a template's kinds
/// (R20.5) and step 0a of R20.10 all ask here, so they cannot differ.
pub fn can_take(state: &MatchState, player: &PlayerState, offered: &OfferedCard) -> bool {
    let row = card_row(offered.card);
    if !row.repeatable && held_from_an_earlier_round(state, offered) {
        return false;
    }
    match row.category {
        CardCategory::UnitDrop => drops::can_take(state, player, offered),
        CardCategory::KindUpgrade => kind_upgrades::can_take(state, player, offered),
        CardCategory::Economy => economy::can_take(state, player, offered),
        CardCategory::Deployment => deployment::can_take(state, player, offered),
        CardCategory::ArmyWide => army_wide::can_take(state, player, offered),
        CardCategory::Variant => variants::can_take(state, player, offered),
        CardCategory::TechAndVeterancy => veterancy::can_take(state, player, offered),
    }
}

/// R20.7: whether any player of the match holds `offered` from a round
/// before the one the match is in: for a template, with the kind it is
/// offered with.
fn held_from_an_earlier_round(state: &MatchState, offered: &OfferedCard) -> bool {
    let template = card_row(offered.card).is_template();
    state
        .players
        .iter()
        .flat_map(|player| &player.cards)
        .any(|held| {
            held.card == offered.card
                && held.round < state.round
                && (!template || held.kind == offered.kind)
        })
}

/// R8.22 step 5: what `offered` costs `player` (R20.12): its row's gold,
/// or for Veteran "three quarters of the cost of section 12.2 ... for each
/// pack of the kind the player has placed in earlier rounds" (R20.18). The
/// player's placed packs are all of earlier rounds while a plan is checked.
pub fn card_cost(player: &PlayerState, offered: &OfferedCard) -> u32 {
    match card_row(offered.card).cost {
        CardCost::Gold(gold) => gold,
        CardCost::PerPackOfKind { n, d } => {
            let Some(kind) = offered.kind else {
                return 0;
            };
            let each = pack(kind).cost.saturating_mul(n) / d.max(1);
            let owned = player
                .packs
                .iter()
                .filter(|placed| placed.kind == kind)
                .count();
            each.saturating_mul(u32::try_from(owned).unwrap_or(u32::MAX))
        }
    }
}

/// The failure of step 0a: "rejected with the reason named", `card`, which
/// is not about one entry of a list.
const CARD_FAULT: PlanError = PlanError::of_whole_plan(PlanFault::Card);

/// R8.22 step 0 (R20.10 step 0a): checks the plan's card against the offer
/// of the round and, for a valid one, makes of `player` what the other
/// steps read: a skip adds 50 to the gold; a card taken is added to the
/// held cards and does what it does when taken. Returns the cost of the
/// card, which step 5 adds to the plan's other costs.
///
/// "In a round with no offer, and with the setting off, every one of these
/// fields must be empty or hold its "none" value; `card` 0 is then not a
/// skip and gives no gold" (R20.8).
pub(super) fn check_card(
    state: &MatchState,
    player: &mut PlayerState,
    plan: &RoundPlan,
) -> Result<u32, PlanError> {
    let Some(offer) = &state.offer else {
        return if plan.card == RoundPlan::NO_CARD && chooses_nothing(plan) {
            Ok(0)
        } else {
            Err(CARD_FAULT)
        };
    };
    if plan.card == RoundPlan::NO_CARD {
        if !chooses_nothing(plan) {
            return Err(CARD_FAULT);
        }
        // R20.6: "takes none: a skip, which gives 50 gold".
        player.give_card_gold(SKIP_GOLD);
        return Ok(0);
    }
    let offered = offer.at(plan.card).ok_or(CARD_FAULT)?;
    if !can_take(state, player, offered) {
        return Err(CARD_FAULT);
    }
    let choice = read_choice(player, offered.card, plan).ok_or(CARD_FAULT)?;
    if !accepts(state, player, offered, &choice) {
        return Err(CARD_FAULT);
    }
    let held = HeldCard {
        card: offered.card,
        kind: held_kind(offer, player.slot, offered, &choice),
        tech: choice.tech,
        round: state.round,
        used: false,
    };
    // Veteran's cost counts the packs as they stand before the card acts.
    let cost = card_cost(player, offered);
    player.cards.push(held);
    when_taken(state, player, &held, &choice);
    Ok(cost)
}

/// Whether the plan's three choices hold their "none" values (R20.8).
fn chooses_nothing(plan: &RoundPlan) -> bool {
    plan.card_kind == RoundPlan::NO_KIND
        && plan.card_tech == RoundPlan::NO_TECH
        && plan.card_pack == RoundPlan::NO_PACK
}

/// R20.10 step 0a: "`card_kind`, `card_tech` and `card_pack` hold what the
/// card's row asks for ... and "none" otherwise": a kind's number, a tech's
/// number, a pack the player placed in an earlier round. `None` when one of
/// them is not that. Which of them a card accepts is its category's to say
/// ([`accepts`]).
fn read_choice(player: &PlayerState, card: Card, plan: &RoundPlan) -> Option<CardChoice> {
    let asks = card_row(card).asks;
    let kind = if asks.kind {
        Some(UnitKind::from_number(plan.card_kind)?)
    } else if plan.card_kind == RoundPlan::NO_KIND {
        None
    } else {
        return None;
    };
    let tech = if asks.tech {
        // A number section 12.3 keeps is no tech's (P76.8).
        Some(Tech::from_number(plan.card_tech).filter(|tech| !tech.is_reserved())?)
    } else if plan.card_tech == RoundPlan::NO_TECH {
        None
    } else {
        return None;
    };
    let pack = if asks.pack {
        // The player's placed packs are all of earlier rounds: this
        // round's are in the plan, not in the match state yet.
        Some(player.placed_pack(plan.card_pack)?.first_unit_id)
    } else if plan.card_pack == RoundPlan::NO_PACK {
        None
    } else {
        return None;
    };
    Some(CardChoice { kind, tech, pack })
}

/// R20.7: the kind a held card records: "the kind a template was drawn
/// with, the kind the player chose, or the kind Wild Drop drew".
fn held_kind(
    offer: &Offer,
    slot: Slot,
    offered: &OfferedCard,
    choice: &CardChoice,
) -> Option<UnitKind> {
    if offered.card == Card::WildDrop {
        return offer.wild_kind(slot);
    }
    offered.kind.or(choice.kind)
}

/// R20.10 step 0a: whether `choice` is one `offered` accepts from `player`
/// (R20.14, R20.18): its category says.
fn accepts(
    state: &MatchState,
    player: &PlayerState,
    offered: &OfferedCard,
    choice: &CardChoice,
) -> bool {
    match card_row(offered.card).category {
        CardCategory::UnitDrop => drops::accepts(state, player, offered, choice),
        CardCategory::KindUpgrade => kind_upgrades::accepts(state, player, offered, choice),
        CardCategory::Economy => economy::accepts(state, player, offered, choice),
        CardCategory::Deployment => deployment::accepts(state, player, offered, choice),
        CardCategory::ArmyWide => army_wide::accepts(state, player, offered, choice),
        CardCategory::Variant => variants::accepts(state, player, offered, choice),
        CardCategory::TechAndVeterancy => veterancy::accepts(state, player, offered, choice),
    }
}

/// R20.10 step 0a: what `held`, just added to the held cards of `player`,
/// does when it is taken: its category says.
fn when_taken(state: &MatchState, player: &mut PlayerState, held: &HeldCard, choice: &CardChoice) {
    match card_row(held.card).category {
        CardCategory::UnitDrop => drops::when_taken(state, player, held, choice),
        CardCategory::KindUpgrade => kind_upgrades::when_taken(state, player, held, choice),
        CardCategory::Economy => economy::when_taken(state, player, held, choice),
        CardCategory::Deployment => deployment::when_taken(state, player, held, choice),
        CardCategory::ArmyWide => army_wide::when_taken(state, player, held, choice),
        CardCategory::Variant => variants::when_taken(state, player, held, choice),
        CardCategory::TechAndVeterancy => veterancy::when_taken(state, player, held, choice),
    }
}

#[cfg(test)]
mod tests;
