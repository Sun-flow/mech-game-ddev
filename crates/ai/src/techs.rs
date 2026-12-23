//! Buying techs (SPECS.md rule R8.32).

use sim::rules::{OwnedTech, PlayerState, next_tech_price, tech_applies_for};
use sim::{Tech, UnitKind};

use crate::draws::Draws;

/// R8.32: the AI makes five attempts at buying a tech.
const TECH_ATTEMPTS: usize = 5;

/// The techs bought in one round and what they cost.
pub(crate) struct TechPurchases {
    /// The techs, in purchase order.
    pub(crate) techs: Vec<OwnedTech>,
    /// Their summed cost.
    pub(crate) spent: u32,
}

/// R8.32: the techs the AI buys before any pack, with `gold`, the G of the
/// rule: what it holds after the levels (R17.10). The budget is a third of
/// that gold, rounded down. Each of five attempts picks one of the kinds it
/// has a placed pack of at random, and buys one of that kind's techs it can
/// still buy a level of at random, when its price (R20.16) fits both
/// its remaining gold and the budget.
pub(crate) fn buy_techs(player: &PlayerState, gold: u32, draws: &mut Draws) -> TechPurchases {
    let budget = gold / 3;
    let kinds = kinds_with_a_placed_pack(player);
    let mut bought = TechPurchases {
        techs: Vec::new(),
        spent: 0,
    };
    if kinds.is_empty() {
        return bought;
    }
    for _ in 0..TECH_ATTEMPTS {
        let Some(kind) = draws.pick(&kinds) else {
            break;
        };
        let owned = owned_techs(player, &bought.techs, kind);
        let buyable: Vec<Tech> = techs_open_to(player, kind)
            .filter(|&tech| levels_owned(&owned, tech) < usize::from(tech.levels()))
            .collect();
        if buyable.is_empty() {
            continue;
        }
        let cost = next_tech_price(player, &bought.techs, kind);
        let remaining_gold = gold.saturating_sub(bought.spent);
        if cost > remaining_gold || bought.spent.saturating_add(cost) > budget {
            continue;
        }
        if let Some(tech) = draws.pick(&buyable) {
            bought.techs.push(OwnedTech { kind, tech });
            bought.spent += cost;
        }
    }
    bought
}

/// The kinds the player has a placed pack of, each once, in the order of
/// section 12.1.
fn kinds_with_a_placed_pack(player: &PlayerState) -> Vec<UnitKind> {
    UnitKind::ALL
        .into_iter()
        .filter(|&kind| player.packs.iter().any(|placed| placed.kind == kind))
        .collect()
}

/// The techs that apply to `kind` for `player`, in the order of section
/// 12.3: "one that Cross-Training opened stands in its place" (R20.34).
pub(crate) fn techs_open_to(player: &PlayerState, kind: UnitKind) -> impl Iterator<Item = Tech> {
    Tech::ALL
        .into_iter()
        .filter(move |&tech| tech_applies_for(player, kind, tech))
}

/// How many levels of `tech` are among `owned`, the purchases for one kind.
pub(crate) fn levels_owned(owned: &[Tech], tech: Tech) -> usize {
    owned.iter().filter(|&&other| other == tech).count()
}

/// The techs the player owns for `kind`, one entry per purchase: from
/// earlier rounds and `bought` this round.
pub(crate) fn owned_techs(player: &PlayerState, bought: &[OwnedTech], kind: UnitKind) -> Vec<Tech> {
    player
        .techs
        .iter()
        .chain(bought)
        .filter(|owned| owned.kind == kind)
        .map(|owned| owned.tech)
        .collect()
}
