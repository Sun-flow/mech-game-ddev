//! Levels and techs of Medium and Hard, after the packs (SPECS.md rule
//! R19.21).

use std::cmp::Reverse;

use sim::data::{pack, techs_for};
use sim::rules::{OwnedTech, PlannedPack, PlayerState, can_level, tech_cost};
use sim::{UnitId, UnitKind};

/// R19.21: the kinds that get levels and techs: the first three.
const KINDS: usize = 3;

/// R19.21: at most this many techs for a kind in a round.
const TECHS_PER_KIND: usize = 2;

/// The levels and techs bought after the packs.
pub(crate) struct Upgrades {
    /// The packs levelled, each by its first unit's ID.
    pub(crate) levels: Vec<UnitId>,
    /// The techs, in purchase order.
    pub(crate) techs: Vec<OwnedTech>,
}

/// R19.21: with `gold`, what is left after the packs `bought` this round.
/// The kinds the AI has packs of, ordered by the cost of those packs,
/// placed and bought this round, highest first, then the order of section
/// 12.1; the first three. For each in turn: every pack of the kind from an
/// earlier round, in purchase order, that can level and whose level costs
/// no more than the gold left, gets one level; then the kind's techs that
/// can still be bought a level of, in the order of section 12.3, one level
/// each, while the cost is no more than the gold left, at most two.
pub(crate) fn buy_upgrades(player: &PlayerState, bought: &[PlannedPack], gold: u32) -> Upgrades {
    let mut gold_left = gold;
    let mut upgrades = Upgrades {
        levels: Vec::new(),
        techs: Vec::new(),
    };
    for kind in kinds_by_cost(player, bought).into_iter().take(KINDS) {
        let cost = pack(kind).cost;
        for placed in player.packs.iter().filter(|placed| placed.kind == kind) {
            if can_level(placed) && cost <= gold_left {
                upgrades.levels.push(placed.first_unit_id);
                gold_left -= cost;
            }
        }
        let mut for_kind = 0;
        for &tech in techs_for(kind) {
            if for_kind == TECHS_PER_KIND {
                break;
            }
            let owned_for_kind = owned(player, &upgrades.techs, kind);
            let of_this_tech = owned_for_kind
                .iter()
                .filter(|&&other| other == tech)
                .count();
            if of_this_tech >= usize::from(tech.levels()) {
                continue;
            }
            let cost = tech_cost(u32::try_from(owned_for_kind.len()).unwrap_or(u32::MAX));
            if cost > gold_left {
                break;
            }
            upgrades.techs.push(OwnedTech { kind, tech });
            gold_left -= cost;
            for_kind += 1;
        }
    }
    upgrades
}

/// The kinds the AI has packs of, placed and bought this round, by the
/// cost of those packs, highest first, then the order of section 12.1.
fn kinds_by_cost(player: &PlayerState, bought: &[PlannedPack]) -> Vec<UnitKind> {
    let cost_of = |kind: UnitKind| {
        let placed = player.packs.iter().filter(|placed| placed.kind == kind);
        let planned = bought.iter().filter(|planned| planned.kind() == Some(kind));
        let packs = u64::try_from(placed.count() + planned.count()).unwrap_or(u64::MAX);
        packs.saturating_mul(u64::from(pack(kind).cost))
    };
    let mut kinds: Vec<UnitKind> = UnitKind::ALL
        .into_iter()
        .filter(|&kind| cost_of(kind) > 0)
        .collect();
    // A stable sort keeps the order of section 12.1 among equals.
    kinds.sort_by_key(|&kind| Reverse(cost_of(kind)));
    kinds
}

/// The techs the player owns for `kind`, one entry per purchase: from
/// earlier rounds and `bought` this round.
fn owned(player: &PlayerState, bought: &[OwnedTech], kind: UnitKind) -> Vec<sim::Tech> {
    player
        .techs
        .iter()
        .chain(bought)
        .filter(|owned| owned.kind == kind)
        .map(|owned| owned.tech)
        .collect()
}
