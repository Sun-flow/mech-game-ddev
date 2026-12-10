//! What the counter-picking builder knows of the last round that counted
//! (SPECS.md rule R8.33).

use sim::data::category;
use sim::rules::{RoundOutcome, RoundResult};
use sim::{BattleState, Category, TeamId, UnitKind};

/// Units counted by category (R8.33): the four categories of `sim`'s table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct CategoryCounts {
    /// Sentinel, Bruiser, Dragoon.
    pub frontline: u32,
    /// Striker, Ranger, Artillery, Sniper.
    pub ranged: u32,
    /// Shield, Interceptor.
    pub support: u32,
    /// Chaff, Skirmisher, Scout, Berserker.
    pub swarm: u32,
}

impl CategoryCounts {
    /// The count of `category`.
    pub fn of(&self, category: Category) -> u32 {
        match category {
            Category::Frontline => self.frontline,
            Category::Ranged => self.ranged,
            Category::Support => self.support,
            Category::Swarm => self.swarm,
        }
    }

    /// N of R8.33: the units of every category.
    pub fn total(&self) -> u32 {
        [self.frontline, self.ranged, self.support, self.swarm]
            .into_iter()
            .fold(0, u32::saturating_add)
    }

    /// Counts one more unit of `kind`, in the category of `sim`'s table.
    fn count_unit(&mut self, kind: UnitKind) {
        let count = match category(kind) {
            Category::Frontline => &mut self.frontline,
            Category::Ranged => &mut self.ranged,
            Category::Support => &mut self.support,
            Category::Swarm => &mut self.swarm,
        };
        *count = count.saturating_add(1);
    }
}

/// R8.33: what the counter-picking builder knows of the last round that
/// counted (R7.12). `session` keeps it between rounds; before the first
/// battle it is the default: not won by another team, no units.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct LastRound {
    /// Whether another team won it. A draw or a timeout is not a round won
    /// by another team, and neither is a round the AI's team won.
    pub won_by_another_team: bool,
    /// Every unit the opponents fielded at the start of that battle, counted
    /// by category.
    pub opposing_army: CategoryCounts,
}

impl LastRound {
    /// R8.33: what the AI of team `ai_team` knows of a round that counted,
    /// from its battle (at any tick: see [`opposing_army`]) and its result.
    pub fn of_battle(battle: &BattleState, result: &RoundResult, ai_team: TeamId) -> LastRound {
        LastRound {
            won_by_another_team: won_by_another_team(result, ai_team),
            opposing_army: opposing_army(battle, ai_team),
        }
    }
}

/// R8.33: whether a team other than `ai_team` won the round of `result`.
pub fn won_by_another_team(result: &RoundResult, ai_team: TeamId) -> bool {
    result.outcome == RoundOutcome::Win
        && result.winner_team.is_some_and(|winner| winner != ai_team)
}

/// R8.33: every unit the opponents of `ai_team` fielded at the start of the
/// battle, counted by category.
///
/// Units are never removed from a battle and spawned units carry IDs of
/// their own (R6.19), so the count is the same at every tick of the battle:
/// every unit of another team that was not spawned during it.
pub fn opposing_army(battle: &BattleState, ai_team: TeamId) -> CategoryCounts {
    let mut counts = CategoryCounts::default();
    battle
        .units
        .iter()
        .filter(|unit| unit.team != ai_team && !unit.id.is_spawned())
        .for_each(|unit| counts.count_unit(unit.kind));
    counts
}
