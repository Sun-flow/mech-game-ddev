//! What the reinforcement cards do to a unit's stats (SPECS.md rule R20.19,
//! the table of section 8.1).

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::cards;

    /// The table of R20.19 in `SPECS.md`: each card's name and its cell.
    fn spec_rows() -> Vec<(String, String)> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../SPECS.md");
        let spec = std::fs::read_to_string(path).expect("SPECS.md");
        let rule = spec
            .split("- **R20.19 Card changes to stats.**")
            .nth(1)
            .expect("R20.19 in section 8.1");
        let mut rows = Vec::new();
        for line in rule
            .lines()
            .map(str::trim)
            .skip_while(|line| !line.starts_with("| ---"))
            .skip(1)
            .take_while(|line| line.starts_with('|'))
        {
            let mut cells = line.trim_matches('|').split('|').map(str::trim);
            let names = cells.next().expect("the card's cell");
            let change = cells.next().expect("the change's cell");
            for name in names.split(", ") {
                rows.push((name.to_string(), change.to_string()));
            }
        }
        rows
    }

    /// The identifier of section 12.17 for a card's name: "Hardened Army" is
    /// `hardened_army`.
    fn identifier(name: &str) -> String {
        name.to_lowercase().replace([' ', '-'], "_")
    }

    fn stat_name(stat: Stat) -> &'static str {
        match stat {
            Stat::MaxHp => "maximum HP",
            Stat::Damage => "damage",
            Stat::AttackRange => "attack range",
            Stat::AttacksPerSecond => "attacks per second",
            Stat::MoveSpeed => "move speed",
            Stat::Armour => "armour",
            other => panic!("no card changes {other:?}"),
        }
    }

    /// A list of changes in the words of the spec's table.
    fn in_words(changes: &[StatChange]) -> String {
        let words: Vec<String> = changes
            .iter()
            .map(|change| match *change {
                StatChange::Add(stat, amount) => {
                    format!("{} + {}", stat_name(stat), amount.raw() / 65_536)
                }
                StatChange::Scale(stat, Ratio { n, d }) => {
                    format!("{} x {n}/{d}", stat_name(stat))
                }
                StatChange::Set(..) => panic!("no card sets a stat"),
            })
            .collect();
        words.join(", ")
    }

    #[test]
    fn r20_19_every_card_changes_the_stats_the_spec_says_and_the_others_none() {
        let mut rows = spec_rows();
        assert_eq!(rows.len(), 13);
        for row in cards() {
            let place = rows
                .iter()
                .position(|(name, _)| identifier(name) == row.identifier);
            let cell = place.map(|place| rows.remove(place).1);
            let expected = match card_effect(row.card) {
                CardEffect::Always([]) => None,
                CardEffect::Always(changes) => Some(in_words(changes)),
                CardEffect::ForEachKindPlaced {
                    stats,
                    per_kind: Ratio { n, d },
                    most_kinds,
                } => {
                    let words: Vec<String> = stats
                        .iter()
                        .map(|&stat| format!("{} x ({d} + {n} x k) / {d}", stat_name(stat)))
                        .collect();
                    Some(format!(
                        "{}, k being the different kinds among the player's placed packs, at most {most_kinds}",
                        words.join(", ")
                    ))
                }
                CardEffect::MostPlacedKind(changes) => Some(format!(
                    "{}, for the kind the player has the most placed packs of (the first in the order of section 12.1 on a tie)",
                    in_words(changes)
                )),
            };
            assert_eq!(cell, expected, "{:?}", row.card);
        }
        assert!(rows.is_empty(), "no card of section 12.17: {rows:?}");
    }
}
