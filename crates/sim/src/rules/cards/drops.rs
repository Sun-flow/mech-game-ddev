//! Unit drops (SPECS.md section 20.5, rules R20.14 and R20.17): what the
//! cards of this category need, accept and do when taken, and the plan's
//! `drops`, Bulk Order's free copies among them.

use super::prices::{drop_paid, tech_price_without_field_research};
use super::{CardChoice, HeldCard, OfferedCard};
use crate::data::card_economy::{BULK_ORDER_EVERY, FREE_TECH_MOST};
use crate::data::{Card, Tech, UnitKind, card_row, pack};
use crate::num::UnitId;
use crate::rules::plan::{PlanError, PlanFault, PlannedDrop, PlannedPack, RoundPlan, SellFault};
use crate::rules::{MatchState, OwnedTech, PlacedPack, PlayerState, is_banned};

/// R20.14: a drop a player's cards give them this round: a pack of `kind`
/// that arrives at `level`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GivenDrop {
    /// The pack's kind.
    pub kind: UnitKind,
    /// The level it arrives at: 1 "unless the text says more".
    pub level: u8,
    /// R20.17: the bought pack it is Bulk Order's copy of, by its first
    /// unit's ID; `None` for a drop of the card taken. It tells two drops of
    /// one kind and level apart for a draft, which a plan need not.
    pub copy_of: Option<UnitId>,
}

impl GivenDrop {
    /// Whether `entry` of a plan's `drops` is this drop: "with its `kind`
    /// and its `level`" (R8.22).
    pub fn is(&self, entry: &PlannedDrop) -> bool {
        entry.pack.kind == self.kind as u8 && entry.level == self.level
    }
}

/// R20.3: whether `player` could take `offered`, a card of this
/// category, gold aside: "Heavy Drop with a tier 3 kind that is not banned
/// and a tech the card accepts" (R20.18). A drop whose every kind is
/// banned is not in the pool (R20.3).
pub(super) fn can_take(state: &MatchState, player: &PlayerState, offered: &OfferedCard) -> bool {
    offered.card != Card::HeavyDrop
        || UnitKind::ALL.into_iter().any(|kind| {
            brings(state, offered.card, kind)
                && Tech::ALL
                    .into_iter()
                    .any(|tech| is_free_tech(player, kind, tech))
        })
}

/// R20.10 step 0a: whether `choice`, already found to hold what the
/// card's row asks for, is one `offered` accepts from `player`: "a card
/// that asks for a kind takes one of the tier it names ... that is not
/// banned", and Heavy Drop's tech is "one tech of section 12.3 for the
/// chosen kind" that the player does not own and "whose price for the
/// player ... is 400 or less" (R20.14).
pub(super) fn accepts(
    state: &MatchState,
    player: &PlayerState,
    offered: &OfferedCard,
    choice: &CardChoice,
) -> bool {
    choice.kind.is_none_or(|kind| {
        brings(state, offered.card, kind)
            && choice
                .tech
                .is_none_or(|tech| is_free_tech(player, kind, tech))
    })
}

/// R20.14: whether `card`, which asks for a kind, can bring `kind`.
fn brings(state: &MatchState, card: Card, kind: UnitKind) -> bool {
    card_row(card).needs_tier == Some(pack(kind).tier) && !is_banned(state, kind)
}

/// Whether section 12.3 lists `kind` for `tech` and `player` does not own
/// it for that kind, at any level: what Heavy Drop (R20.14) and Prototype
/// (R20.18) add.
pub(super) fn is_new_tech(player: &PlayerState, kind: UnitKind, tech: Tech) -> bool {
    tech.applies_to(kind) && player.tech_level_of(kind, tech) == 0
}

/// Whether `tech` is one Heavy Drop (R20.14) or Prototype (R20.18) can add
/// for `kind` without payment: one "the player does not own, whose price
/// for the player (R20.16, an unused Field Research not counted and not
/// used up) is 400 or less".
pub(super) fn is_free_tech(player: &PlayerState, kind: UnitKind, tech: Tech) -> bool {
    is_new_tech(player, kind, tech)
        && tech_price_without_field_research(player, kind) <= FREE_TECH_MOST
}

/// R20.10 step 0a: what `held`, a card of this category that `player`
/// has just taken, does at once: Heavy Drop's tech is "added to the
/// player's techs at its first level without payment; it counts as owned
/// for later costs" (R20.14). The packs a card brings are the plan's
/// `drops`, which [`check_drops`] places.
pub(super) fn when_taken(
    _state: &MatchState,
    player: &mut PlayerState,
    held: &HeldCard,
    _choice: &CardChoice,
) {
    if let (Card::HeavyDrop, Some(kind), Some(tech)) = (held.card, held.kind, held.tech) {
        player.techs.push(OwnedTech { kind, tech });
    }
}

/// R20.14 and R20.17: the drops the cards of `player` give this round to a
/// plan that buys `packs`: those of the card taken this round, then Bulk
/// Order's free copies in the order the packs bring them. An entry of a
/// plan's `drops` is one of these ([`GivenDrop::is`]), and one of these
/// without an entry was sold (R8.22).
///
/// `player` is the player as step 0 of R8.22 leaves them, who holds the
/// card the plan takes ([`player_for_plan`](crate::rules::player_for_plan)).
pub fn drops_given(
    state: &MatchState,
    player: &PlayerState,
    packs: &[PlannedPack],
) -> Vec<GivenDrop> {
    player
        .cards
        .iter()
        .filter(|held| held.round == state.round)
        .flat_map(drops_of)
        .chain(free_copies(player, packs))
        .collect()
}

/// R20.14: the drops `held` gives in the round it is taken, none for a card
/// that gives none.
fn drops_of(held: &HeldCard) -> Vec<GivenDrop> {
    let (kind, level, count) = match held.card {
        Card::SwarmDrop
        | Card::SkirmishDrop
        | Card::WildDrop
        | Card::LineDrop
        | Card::HeavyDrop => (kind_of(held), 1, 1),
        Card::TwinDrop => (kind_of(held), 1, 2),
        Card::ReconDrop | Card::MarksmanDrop | Card::VeteranDrop => (kind_of(held), 2, 1),
        Card::EliteDrop => (kind_of(held), 3, 1),
        _ => return Vec::new(),
    };
    kind.map_or_else(Vec::new, |kind| {
        let given = GivenDrop {
            kind,
            level,
            copy_of: None,
        };
        vec![given; count]
    })
}

/// The kind a drop card brings: the one its row names, or the one it is
/// held with: "the kind the player chose, or the kind Wild Drop drew"
/// (R20.7).
fn kind_of(held: &HeldCard) -> Option<UnitKind> {
    card_row(held.card).names.or(held.kind)
}

/// R20.17: Bulk Order's free copies for a plan that buys `packs`: "each
/// time the count reaches a multiple of 3, the pack that brought it there
/// gives one drop of its kind", "at level 1, also of a kind the player holds
/// Elite for". None without the card.
fn free_copies(player: &PlayerState, packs: &[PlannedPack]) -> Vec<GivenDrop> {
    if !player.holds(Card::BulkOrder) {
        return Vec::new();
    }
    let mut count = player.bulk_count;
    let mut copies = Vec::new();
    for (kind, bought) in tier_1_packs(packs) {
        count = count.saturating_add(1);
        if count.is_multiple_of(BULK_ORDER_EVERY) {
            copies.push(GivenDrop {
                kind,
                level: 1,
                copy_of: Some(bought),
            });
        }
    }
    copies
}

/// The kinds of the tier 1 packs of `packs` with their first units' IDs, in
/// their order.
fn tier_1_packs(packs: &[PlannedPack]) -> impl Iterator<Item = (UnitKind, UnitId)> + '_ {
    packs
        .iter()
        .filter_map(|bought| Some((bought.kind()?, bought.first_unit_id)))
        .filter(|&(kind, _)| pack(kind).tier == 1)
}

/// R20.17: the plan's `packs` are bought: with Bulk Order held, `player`'s
/// `bulk_count` goes up by the tier 1 packs among them. "A free copy is not
/// a purchase: it is not counted".
pub(in crate::rules) fn count_bulk_order(player: &mut PlayerState, packs: &[PlannedPack]) {
    if player.holds(Card::BulkOrder) {
        let bought = u32::try_from(tier_1_packs(packs).count()).unwrap_or(u32::MAX);
        player.bulk_count = player.bulk_count.saturating_add(bought);
    }
}

/// R8.22 steps 2 and 3 for `drops`: "The entries of `drops` are checked
/// first against what the player's cards give this round (R20.14, R20.17):
/// each entry is one of the drops given, with its `kind` and its `level`,
/// and no drop is named twice", with the reason `drop` and the entry's
/// index. "A drop given and not in the list was sold: it counts as one of
/// the round's sells (R20.24), and its `paid` (R20.9) is added to the
/// player's gold"; more of them than `sells_left`, the sells the plan's
/// `sells` left the player, fail "with the reason `sell` and no index".
///
/// Returns the plan's drops as they are placed, in the list's order: each
/// entry's kind, centre, rotation and first unit ID, at its level and with
/// the `paid` of R20.9. The plan's check then puts them through the unit
/// IDs of step 2 and the placements of step 3 with the packs bought, and
/// places them after those.
pub(in crate::rules) fn check_drops(
    state: &MatchState,
    player: &mut PlayerState,
    plan: &RoundPlan,
    sells_left: u32,
) -> Result<Vec<PlacedPack>, PlanError> {
    let mut left = drops_given(state, player, &plan.packs);
    let mut placed = Vec::new();
    for (index, entry) in plan.drops.iter().enumerate() {
        let given = left
            .iter()
            .position(|given| given.is(entry))
            .map(|place| left.remove(place))
            .ok_or_else(|| PlanError::at_entry(PlanFault::Drop, index))?;
        let level = u32::from(given.level);
        placed.push(PlacedPack {
            level,
            paid: drop_paid(given.kind, level),
            ..entry.pack.placed(given.kind, state.round)
        });
    }
    if u32::try_from(left.len()).map_or(true, |sold| sold > sells_left) {
        return Err(PlanError::of_whole_plan(PlanFault::Sell(
            SellFault::NoneLeft,
        )));
    }
    for sold in &left {
        let paid = drop_paid(sold.kind, u32::from(sold.level));
        player.gold = player.gold.saturating_add(paid);
    }
    Ok(placed)
}
