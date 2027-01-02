//! Levels and techs of Medium and Hard, after the packs (SPECS.md rule
//! R19.21, A252): one at a time, each the choice among what is worth most
//! for its price.

use std::cmp::Reverse;

use protocol::message::AiLevel;
use sim::data::{TECH_WORTH_DIVISOR, pack, tech_worth};
use sim::rules::{
    OwnedTech, PlannedDrop, PlannedPack, PlayerState, bought_level, can_level, level_price,
    next_tech_price,
};
use sim::{Tech, UnitId, UnitKind};

use crate::draws::Draws;
use crate::techs::{levels_owned, owned_techs, techs_open_to};

/// R19.21: "while it has bought fewer than two techs this round".
const TECHS_PER_ROUND: usize = 2;

/// R19.21: an option "whose rate is below 50, is left out".
const LEAST_RATE: u64 = 50;

/// R19.21: Medium picks one of the first five, Hard one of the first three.
const MEDIUM_PICKS_AMONG: usize = 5;
const HARD_PICKS_AMONG: usize = 3;

/// The levels and techs bought after the packs.
pub(crate) struct Upgrades {
    /// The packs levelled, each by its first unit's ID.
    pub(crate) levels: Vec<UnitId>,
    /// The techs, in purchase order.
    pub(crate) techs: Vec<OwnedTech>,
}

/// What the AI has this round when it comes to levels and techs.
pub(crate) struct AfterPacks<'a> {
    /// The player as the round's card leaves them (R20.34).
    pub(crate) player: &'a PlayerState,
    /// The packs bought this round.
    pub(crate) packs: &'a [PlannedPack],
    /// The drops and free copies of this round (R20.34).
    pub(crate) drops: &'a [PlannedDrop],
    /// The gold left after the packs.
    pub(crate) gold: u32,
}

/// R19.21: one thing the gold left can buy.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Choice {
    /// A level for the pack whose first unit this is.
    Level(UnitId),
    /// A level of a tech for a kind.
    Tech(OwnedTech),
}

/// An option with its price and its rate.
#[derive(Clone, Copy)]
struct Priced {
    choice: Choice,
    price: u32,
    rate: u64,
}

/// R19.21: "100 x its worth / its price, rounded down; an option with a
/// price of 0 has the rate 100 x its worth."
fn rate(worth: u64, price: u32) -> u64 {
    worth.saturating_mul(100) / u64::from(price.max(1))
}

impl AfterPacks<'_> {
    /// R19.21: the kind's gold: "the sum over the AI's packs of the kind,
    /// placed and bought this round, of the pack's cost x its level, a
    /// level bought this round counted; a pack bought this round has the
    /// level it is placed at".
    fn kind_gold(&self, kind: UnitKind, levelled: &[UnitId]) -> u64 {
        let placed = self.player.packs.iter().filter(|p| p.kind == kind);
        let placed: u64 = placed
            .map(|p| u64::from(p.level) + u64::from(levelled.contains(&p.first_unit_id)))
            .sum();
        // A pack bought this round is placed at level 2 with Elite (R20.18).
        let bought = self.packs.iter().filter(|p| p.kind() == Some(kind)).count();
        let bought = u64::try_from(bought)
            .unwrap_or(u64::MAX)
            .saturating_mul(u64::from(bought_level(self.player, kind)));
        let dropped = self.drops.iter().filter(|d| d.pack.kind() == Some(kind));
        let dropped: u64 = dropped.map(|d| u64::from(d.level)).sum();
        let levels = placed.saturating_add(bought).saturating_add(dropped);
        levels.saturating_mul(u64::from(pack(kind).cost))
    }

    /// The kinds the AI has a pack of, placed or bought this round, in the
    /// order of section 12.1.
    fn kinds(&self) -> Vec<UnitKind> {
        UnitKind::ALL
            .into_iter()
            .filter(|&kind| self.kind_gold(kind, &[]) > 0)
            .collect()
    }

    /// R19.21: the options with `gold_left`, in the rule's order: by rate,
    /// highest first; among equals the levels first, in purchase order,
    /// then the techs by kind (section 12.1) and tech (section 12.3).
    fn options(&self, bought: &Upgrades, gold_left: u32) -> Vec<Priced> {
        let player = self.player;
        let mut options: Vec<Priced> = Vec::new();
        for placed in &player.packs {
            if can_level(placed) && !bought.levels.contains(&placed.first_unit_id) {
                let price = level_price(player, placed.kind);
                options.push(Priced {
                    choice: Choice::Level(placed.first_unit_id),
                    price,
                    rate: rate(u64::from(pack(placed.kind).cost), price),
                });
            }
        }
        if bought.techs.len() < TECHS_PER_ROUND {
            for kind in self.kinds() {
                let price = next_tech_price(player, &bought.techs, kind);
                let gold = self.kind_gold(kind, &bought.levels);
                let owned = owned_techs(player, &bought.techs, kind);
                for tech in techs_open_to(player, kind) {
                    let levels = levels_owned(&owned, tech);
                    if levels >= usize::from(tech.levels()) {
                        continue;
                    }
                    let worth = worth_of(kind, tech, levels).saturating_mul(gold)
                        / u64::from(TECH_WORTH_DIVISOR);
                    options.push(Priced {
                        choice: Choice::Tech(OwnedTech { kind, tech }),
                        price,
                        rate: rate(worth, price),
                    });
                }
            }
        }
        options.retain(|option| option.price <= gold_left && option.rate >= LEAST_RATE);
        // A stable sort keeps the order they were listed in among equals.
        options.sort_by_key(|option| Reverse(option.rate));
        options
    }
}

/// R19.21: the W of a tech for a kind of which `levels` are owned: the
/// worth of section 12.19, "halved and rounded down for a second or third
/// level of the tech".
fn worth_of(kind: UnitKind, tech: Tech, levels: usize) -> u64 {
    let worth = u64::from(tech_worth(kind, tech));
    if levels == 0 { worth } else { worth / 2 }
}

/// R19.21: the levels and techs `level` buys with the gold left after the
/// packs: while there is an option, it picks one of the first five
/// (Medium) or three (Hard) at random and buys it.
pub(crate) fn buy_upgrades(after: &AfterPacks<'_>, level: AiLevel, draws: &mut Draws) -> Upgrades {
    let among = if level == AiLevel::Hard {
        HARD_PICKS_AMONG
    } else {
        MEDIUM_PICKS_AMONG
    };
    let mut gold_left = after.gold;
    let mut upgrades = Upgrades {
        levels: Vec::new(),
        techs: Vec::new(),
    };
    loop {
        let options = after.options(&upgrades, gold_left);
        let Some(chosen) = draws.pick(options.get(..among).unwrap_or(&options)) else {
            return upgrades;
        };
        match chosen.choice {
            Choice::Level(pack) => upgrades.levels.push(pack),
            Choice::Tech(tech) => upgrades.techs.push(tech),
        }
        gold_left = gold_left.saturating_sub(chosen.price);
    }
}

#[cfg(test)]
mod tests {
    use super::{AfterPacks, Choice, Upgrades};
    use crate::testing::{give, match_on, pack_at, point};
    use sim::rules::{HeldCard, MatchState, OwnedTech, PlacedPack, PlannedDrop, PlannedPack};
    use sim::{Card, LayoutId, Slot, Tech, UnitId, UnitKind};

    const AI: Slot = Slot(1);

    /// The AI with packs of `kinds` from round 1, each at `level`, those
    /// listed in `can_level` with the experience for the next.
    fn ai_with(packs: &[(UnitKind, u32, bool)]) -> MatchState {
        let mut state = match_on(LayoutId::Duel);
        let placed: Vec<PlacedPack> = packs
            .iter()
            .map(|&(kind, level, can_level)| PlacedPack {
                level,
                xp: if can_level { 1_000_000 } else { 0 },
                ..pack_at(kind, point(900, 900), false)
            })
            .collect();
        give(&mut state, AI, &placed);
        state
    }

    fn nothing_bought() -> Upgrades {
        Upgrades {
            levels: Vec::new(),
            techs: Vec::new(),
        }
    }

    /// The options of the AI of `state` with `gold` and `bought`, each as
    /// (choice, price, rate).
    fn options(state: &MatchState, bought: &Upgrades, gold: u32) -> Vec<(Choice, u32, u64)> {
        let after = AfterPacks {
            player: state.player(AI).unwrap(),
            packs: &[],
            drops: &[],
            gold,
        };
        let options = after.options(bought, gold);
        options
            .iter()
            .map(|option| (option.choice, option.price, option.rate))
            .collect()
    }

    fn tech(kind: UnitKind, tech: Tech) -> Choice {
        Choice::Tech(OwnedTech { kind, tech })
    }

    /// The first unit of the AI's pack number `index`, as `give` numbers
    /// them.
    fn pack_id(index: u32) -> UnitId {
        UnitId::from_parts(AI, 1 + 200 * index)
    }

    /// R19.21: a tech "is worth W x G / 75 gold, rounded down", and the
    /// rate "is 100 x its worth / its price, rounded down"; "an option ...
    /// whose rate is below 50, is left out".
    #[test]
    fn r19_21_a_techs_rate_is_its_worth_for_the_kinds_gold_over_its_price() {
        use Tech::{Entrench, HighCaliber, Toxin};
        use UnitKind::Ranger;
        // Three packs of Rangers, G = 600, the first tech at 200: Entrench
        // 28 x 600 / 75 = 224, rate 112; High-Caliber and Toxin 13: 104,
        // rate 52, in the order of section 12.3. Armour 8: 64, rate 32, is
        // left out with Range's and Pierce's 24 and Hardened Frame's 4.
        let state = ai_with(&[(Ranger, 1, false); 3]);
        assert_eq!(
            options(&state, &nothing_bought(), 200),
            vec![
                (tech(Ranger, Entrench), 200, 112),
                (tech(Ranger, HighCaliber), 200, 52),
                (tech(Ranger, Toxin), 200, 52),
            ]
        );
        // "An option that costs more than the gold left ... is left out."
        assert_eq!(options(&state, &nothing_bought(), 199), vec![]);
        // One pack, G = 200: Entrench 74, rate 37. Nothing is worth it.
        let state = ai_with(&[(Ranger, 1, false)]);
        assert_eq!(options(&state, &nothing_bought(), 5_000), vec![]);
    }

    /// R19.21: G is "the pack's cost x its level, a level bought this round
    /// counted", and the packs bought and dropped this round count.
    #[test]
    fn r19_21_the_kinds_gold_counts_levels_and_this_rounds_packs() {
        use UnitKind::{Chaff, Ranger};
        let state = ai_with(&[(Ranger, 2, true), (Chaff, 1, false)]);
        let player = state.player(AI).unwrap();
        let planned = |kind: UnitKind| PlannedPack {
            kind: kind as u8,
            centre: point(1_000, 1_000),
            rotated: false,
            first_unit_id: UnitId::from_parts(AI, 900),
        };
        let after = AfterPacks {
            player,
            packs: &[planned(Ranger)],
            drops: &[PlannedDrop {
                pack: planned(Chaff),
                level: 3,
            }],
            gold: 0,
        };
        // Rangers: 200 x 2 placed + 200 bought; Chaff: 100 + 100 x 3.
        assert_eq!(after.kind_gold(Ranger, &[]), 600);
        assert_eq!(after.kind_gold(Ranger, &[pack_id(0)]), 800);
        assert_eq!(after.kind_gold(Chaff, &[pack_id(0)]), 400);
        assert_eq!(after.kind_gold(UnitKind::Sniper, &[]), 0);
        assert_eq!(after.kinds(), vec![Ranger, Chaff]);
        // With Elite held for Rangers, the pack bought stands at level 2.
        let mut elite = player.clone();
        elite.cards.push(HeldCard {
            card: Card::Elite,
            kind: Some(Ranger),
            tech: None,
            round: 1,
            used: false,
        });
        let after = AfterPacks {
            player: &elite,
            ..after
        };
        assert_eq!(after.kind_gold(Ranger, &[]), 800);
    }

    /// R19.21: a tech "it can still buy a level of (R8.22 step 4, counting
    /// those bought this round)".
    #[test]
    fn r19_21_a_tech_with_no_level_left_is_no_option_and_one_may_be_bought_twice() {
        use UnitKind::{Ranger, Summoner};
        // Rangers at level 40, G = 8,000, that own High-Caliber three
        // times: the next tech costs 800. Armour, 8 x 8,000 / 75 = 853, has
        // the rate 106; a fourth level of High-Caliber, half of 13, would
        // have 80, and is not there.
        let mut state = ai_with(&[(Ranger, 40, false)]);
        let caliber = OwnedTech {
            kind: Ranger,
            tech: Tech::HighCaliber,
        };
        state.player_mut(AI).unwrap().techs.extend([caliber; 3]);
        let listed = options(&state, &nothing_bought(), 5_000);
        assert!(listed.contains(&(tech(Ranger, Tech::ArmourBoost), 800, 106)));
        assert!(!listed.iter().any(|o| o.0 == Choice::Tech(caliber)));
        // Owned once, its second level is an option, worth half: 6 x 8,000
        // / 75 = 640 for 400. Two more bought this round make three.
        let mut state = ai_with(&[(Ranger, 40, false)]);
        state.player_mut(AI).unwrap().techs.push(caliber);
        let listed = options(&state, &nothing_bought(), 5_000);
        assert!(listed.contains(&(Choice::Tech(caliber), 400, 160)));
        let two = Upgrades {
            levels: Vec::new(),
            techs: vec![caliber; 2],
        };
        assert_eq!(options(&state, &two, 5_000), vec![]);
        // A Summoner at level 4 that bought Hardened Frame this round may
        // buy its second level, worth half of 36: 18 x 1,200 / 75 = 288 for
        // 400.
        let state = ai_with(&[(Summoner, 4, false)]);
        let frame = OwnedTech {
            kind: Summoner,
            tech: Tech::HardenedFrame,
        };
        let one = Upgrades {
            levels: Vec::new(),
            techs: vec![frame],
        };
        let listed = options(&state, &one, 5_000);
        assert!(listed.contains(&(Choice::Tech(frame), 400, 72)));
    }

    /// R19.21: a level "is worth the pack's cost and costs the level's
    /// price"; "among equals the levels come first, in purchase order".
    #[test]
    fn r19_21_a_level_has_the_rate_100_and_comes_before_a_tech_at_100() {
        use UnitKind::{Skirmisher, Sniper, Summoner};
        // A Summoner at level 2 (G = 600) between two Snipers that can
        // level. Before the levels Acidic Retort 72: 576, rate 288, Healing
        // Spawns 69: 552, rate 276, Soul Link 54: 432, rate 216, and
        // Hardened Frame 36: 288, rate 144; after them Armour 23: 184, rate
        // 92.
        let state = ai_with(&[(Sniper, 1, true), (Summoner, 2, false), (Sniper, 1, true)]);
        let listed = options(&state, &nothing_bought(), 5_000);
        assert_eq!(
            &listed[..7],
            &[
                (tech(Summoner, Tech::AcidicRetort), 200, 288),
                (tech(Summoner, Tech::HealingSpawns), 200, 276),
                (tech(Summoner, Tech::SoulLink), 200, 216),
                (tech(Summoner, Tech::HardenedFrame), 200, 144),
                (Choice::Level(pack_id(0)), 100, 100),
                (Choice::Level(pack_id(2)), 100, 100),
                (tech(Summoner, Tech::ArmourBoost), 200, 92),
            ]
        );
        // A tech at the levels' own rate comes after them: Skirmishers at
        // level 10 (G = 1,000), Incendiary Rounds 15 x 1,000 / 75 = 200,
        // rate 100.
        let equal = ai_with(&[
            (Sniper, 1, true),
            (Skirmisher, 10, false),
            (Sniper, 1, true),
        ]);
        assert_eq!(
            &options(&equal, &nothing_bought(), 5_000)[..3],
            &[
                (Choice::Level(pack_id(0)), 100, 100),
                (Choice::Level(pack_id(2)), 100, 100),
                (tech(Skirmisher, Tech::IncendiaryRounds), 200, 100),
            ]
        );
        // A pack given a level this round has no second one.
        let bought = Upgrades {
            levels: vec![pack_id(0)],
            techs: Vec::new(),
        };
        let listed = options(&state, &bought, 5_000);
        assert_eq!(listed[4].0, Choice::Level(pack_id(2)));
        assert!(!listed.iter().any(|o| o.0 == Choice::Level(pack_id(0))));
    }

    /// R19.21: W is "halved and rounded down for a second or third level of
    /// the tech", the price is "the kind's next tech price", and no tech is
    /// offered once two were bought this round.
    #[test]
    fn r19_21_a_later_level_is_worth_half_and_two_techs_end_the_techs() {
        use UnitKind::Summoner;
        // A Summoner at level 4, G = 1,200, that owns Hardened Frame: the
        // next tech costs 400. Hardened Frame's second level, half of 36:
        // 18 x 1,200 / 75 = 288, rate 72; Armour 23: 368, rate 92.
        let mut state = ai_with(&[(Summoner, 4, false)]);
        state.player_mut(AI).unwrap().techs.push(OwnedTech {
            kind: Summoner,
            tech: Tech::HardenedFrame,
        });
        let listed = options(&state, &nothing_bought(), 5_000);
        assert!(listed.contains(&(tech(Summoner, Tech::HardenedFrame), 400, 72)));
        assert!(listed.contains(&(tech(Summoner, Tech::ArmourBoost), 400, 92)));
        // With one bought this round the next costs 600; with two, none is
        // an option.
        let one = Upgrades {
            levels: Vec::new(),
            techs: vec![OwnedTech {
                kind: Summoner,
                tech: Tech::AcidicRetort,
            }],
        };
        let listed = options(&state, &one, 5_000);
        assert!(listed.iter().all(|o| o.1 == 600));
        assert!(
            !listed
                .iter()
                .any(|o| o.0 == tech(Summoner, Tech::AcidicRetort))
        );
        let two = Upgrades {
            levels: Vec::new(),
            techs: vec![one.techs[0]; 2],
        };
        assert_eq!(options(&state, &two, 5_000), vec![]);
    }
}
