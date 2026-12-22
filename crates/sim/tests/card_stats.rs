//! The cards that change stats against `SPECS.md` (rule R20.19 in section
//! 8.1, AC123): the test reads the rule's table, works each card's change
//! out from its words, and compares it with the stats a player who holds the
//! card has. A card that is not in the table changes nothing.

use std::fs;
use std::path::PathBuf;

use sim::UnitKind;
use sim::data::{LayoutId, UnitStats, WallLayoutId, cards, pack, unit_stats};
use sim::num::{Fx, UnitId, Vec2};
use sim::rules::{HeldCard, PlacedPack, PlayerState, new_match};
use sim::state::player_stats;

/// The packs the player of the test has placed: two kinds, and the Ranger
/// most often though the Striker comes first in section 12.1.
const PLACED: [UnitKind; 3] = [UnitKind::Striker, UnitKind::Ranger, UnitKind::Ranger];
/// The number of different kinds among them: the k of Combined Arms.
const KINDS_PLACED: i64 = 2;
const MOST_PLACED: UnitKind = UnitKind::Ranger;

/// The table of R20.19: the name of each card and its "Change" cell.
fn spec_rows() -> Vec<(String, String)> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../SPECS.md");
    let spec = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"));
    let rule = spec
        .split("- **R20.19 Card changes to stats.**")
        .nth(1)
        .expect("R20.19 in section 8.1");
    let table = rule
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with("| ---"))
        .skip(1)
        .take_while(|line| line.starts_with('|'));
    let mut rows = Vec::new();
    for line in table {
        let (names, change) = line
            .trim_matches('|')
            .split_once('|')
            .unwrap_or_else(|| panic!("not two cells: {line}"));
        for name in names.split(',') {
            rows.push((name.trim().to_string(), change.trim().to_string()));
        }
    }
    rows
}

/// The identifier of section 12.17 for a card's name: "Hardened Army" is
/// `hardened_army`.
fn identifier(name: &str) -> String {
    name.to_lowercase().replace([' ', '-'], "_")
}

/// The place in `stats` of the stat the spec calls `name`.
fn stat<'a>(stats: &'a mut UnitStats, name: &str) -> &'a mut Fx {
    match name {
        "maximum HP" => &mut stats.hp,
        "damage" => &mut stats.damage,
        "attack range" => &mut stats.range,
        "attacks per second" => &mut stats.attacks_per_second,
        "move speed" => &mut stats.move_speed,
        "armour" => &mut stats.armour,
        _ => panic!("no such stat: {name:?}"),
    }
}

/// The stats of `kind` after the change that `cell` describes, or `None`
/// when the cell's change is for another kind.
fn changed_as_written(kind: UnitKind, cell: &str) -> Option<UnitStats> {
    let mut stats = *unit_stats(kind);
    for part in cell.split(", ") {
        if part.starts_with("k being ") {
            assert_eq!(
                part,
                "k being the different kinds among the player's placed packs"
            );
        } else if part.starts_with("at most ") {
            assert_eq!(part, "at most 6");
        } else if part.starts_with("for the kind ") {
            assert_eq!(
                part,
                "for the kind the player has the most placed packs of (the first in the order of section 12.1 on a tie)"
            );
            if kind != MOST_PLACED {
                return None;
            }
        } else if let Some((name, amount)) = part.split_once(" + ").filter(|_| !part.contains('/'))
        {
            let amount: i32 = amount.parse().expect("a whole number");
            *stat(&mut stats, name) += Fx::from_int(amount);
        } else {
            let (name, factor) = part.split_once(" x ").expect("a factor");
            let (n, d) = match factor {
                "(100 + 3 x k) / 100" => (100 + 3 * KINDS_PLACED, 100),
                _ => {
                    let (n, d) = factor.split_once('/').expect("a fraction");
                    (n.parse().expect("n"), d.parse().expect("d"))
                }
            };
            let value = stat(&mut stats, name);
            *value = value.ratio(n, d);
        }
    }
    Some(stats)
}

/// A player who has placed `PLACED` and holds no card.
fn player() -> PlayerState {
    let mut player = new_match(LayoutId::Duel, WallLayoutId::NONE)
        .players
        .remove(0);
    player.packs = (0u32..)
        .zip(PLACED)
        .map(|(n, kind)| PlacedPack {
            kind,
            centre: Vec2 {
                x: Fx::from_int(300),
                y: Fx::from_int(300),
            },
            rotated: false,
            first_unit_id: UnitId(1 + 32 * n),
            round: 1,
            level: 1,
            xp: 0,
            paid: pack(kind).cost,
        })
        .collect();
    player
}

#[test]
fn r20_19_every_card_changes_the_stats_its_row_says_and_a_card_without_a_row_none() {
    let mut rows = spec_rows();
    assert_eq!(rows.len(), 13);
    for card in cards() {
        let place = rows
            .iter()
            .position(|(name, _)| identifier(name) == card.identifier);
        let cell = place.map(|place| rows.remove(place).1);
        for kind in UnitKind::ALL {
            let mut player = player();
            player.cards.push(HeldCard {
                card: card.card,
                // The army-wide cards are held with no kind; the kind does
                // not matter to a card that changes no stat.
                kind: (card.category != sim::data::CardCategory::ArmyWide).then_some(kind),
                tech: None,
                round: 2,
                used: false,
            });
            let expected = cell
                .as_ref()
                .and_then(|cell| changed_as_written(kind, cell))
                .unwrap_or(*unit_stats(kind));
            assert_eq!(
                player_stats(&player, kind, 1),
                expected,
                "{} {kind:?}",
                card.identifier
            );
        }
    }
    assert!(rows.is_empty(), "no card of section 12.17: {rows:?}");
}
