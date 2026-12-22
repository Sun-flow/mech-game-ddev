//! What the reinforcement cards do to a unit's stats (SPECS.md rule R20.19,
//! the table of section 8.1). `tests/card_stats.rs` compares it with the
//! spec's table.

use super::{Card, Stat, StatChange, ratio, whole};
use crate::num::Ratio;

/// What a held card does to the stats of the units it acts on: those of the
/// kind it is held with, or every unit of the player for an army-wide card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CardEffect {
    /// These changes, in this order; none for a card that changes no stat.
    Always(&'static [StatChange]),
    /// Combined Arms: each stat of `stats` x (1 + `per_kind` x k), k being
    /// the different kinds among the player's placed packs, at most
    /// `most_kinds`.
    ForEachKindPlaced {
        /// The stats it changes.
        stats: &'static [Stat],
        /// Added to the factor 1 for each kind counted.
        per_kind: Ratio,
        /// The most kinds counted.
        most_kinds: u32,
    },
    /// Spearhead: these changes, for the kind the player has the most placed
    /// packs of only (the first in the order of section 12.1 on a tie).
    MostPlacedKind(&'static [StatChange]),
}

const fn scale(stat: Stat, n: i64, d: i64) -> StatChange {
    StatChange::Scale(stat, ratio(n, d))
}

use CardEffect::{Always, ForEachKindPlaced, MostPlacedKind};

/// The cards that change a stat, in the order of the table of R20.19.
static CARD_EFFECTS: [(Card, CardEffect); 13] = [
    (Card::Reinforced, Always(&[scale(Stat::MaxHp, 11, 10)])),
    (Card::HardenedArmy, Always(&[scale(Stat::MaxHp, 11, 10)])),
    (Card::Swift, Always(&[scale(Stat::MoveSpeed, 23, 20)])),
    (Card::ForcedMarch, Always(&[scale(Stat::MoveSpeed, 11, 10)])),
    (Card::Sharpened, Always(&[scale(Stat::Damage, 11, 10)])),
    (Card::Munitions, Always(&[scale(Stat::Damage, 11, 10)])),
    (
        Card::Extended,
        Always(&[StatChange::Add(Stat::AttackRange, whole(30))]),
    ),
    (
        Card::Rapid,
        Always(&[scale(Stat::AttacksPerSecond, 23, 20)]),
    ),
    (
        Card::Improved,
        Always(&[scale(Stat::MaxHp, 6, 5), scale(Stat::Damage, 11, 10)]),
    ),
    (
        Card::Plated,
        Always(&[StatChange::Add(Stat::Armour, whole(20))]),
    ),
    (
        Card::MassProduced,
        Always(&[scale(Stat::MaxHp, 7, 10), scale(Stat::Damage, 7, 10)]),
    ),
    (
        Card::CombinedArms,
        ForEachKindPlaced {
            stats: &[Stat::MaxHp, Stat::Damage],
            per_kind: ratio(3, 100),
            most_kinds: 6,
        },
    ),
    (
        Card::Spearhead,
        MostPlacedKind(&[scale(Stat::MaxHp, 5, 4), scale(Stat::Damage, 5, 4)]),
    ),
];

/// R20.19: what `card` does to stats.
pub(crate) fn card_effect(card: Card) -> CardEffect {
    CARD_EFFECTS
        .iter()
        .find(|(of, _)| *of == card)
        .map_or(Always(&[]), |(_, effect)| *effect)
}
