//! Match, economy and rule constants (SPECS.md section 12.4).

use crate::num::{Fx, Ratio};

/// The game's own constants of section 12.4, from "Starting life points" down
/// to "Scavenge". Every rule and the interface read them from here (CQ12).
///
/// The timers and limits of the match flow and the network, from "Ban phase"
/// on, are not game numbers: the simulation never reads them, and they are
/// one table in `session`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RuleConstants {
    /// Starting life points: 3,000 (R8.20).
    pub starting_life_points: i32,
    /// Gold granted at the start of round n is this times n: 200 (R8.20).
    pub gold_per_round: u32,
    /// Packs a player may buy per round: 3 (R8.22).
    pub packs_per_round: u32,
    /// Cost of a kind's first tech: 200 (R8.22).
    pub tech_cost_base: u32,
    /// Added to the cost for each tech already owned for that kind: 200.
    pub tech_cost_step: u32,
    /// Bans per player: 2 (R8.29).
    pub bans_per_player: u32,
    /// Ticks per second: 30 (R6.4).
    pub ticks_per_second: u32,
    /// The longest battle: 2,700 ticks (R8.15).
    pub longest_battle_ticks: u32,
    /// Side of a distance-field cell: 10 (R8.2).
    pub field_cell: Fx,
    /// A team's distance field is rebuilt every this many ticks: 6, team t on
    /// ticks where T % 6 = t % 6 (section 6.6).
    pub field_refresh_ticks: u32,
    /// Wall growth for paths: 15 (R8.2).
    pub wall_growth_paths: Fx,
    /// Wall growth for line of sight and projectiles: 3 (R8.13, R8.8).
    pub wall_growth_sight: Fx,
    /// A projectile hits a unit within its radius plus this: 3 (R8.8).
    pub projectile_hit_margin: Fx,
    /// A projectile may travel this fraction of the distance to its target
    /// when fired: 11/10 (R8.8).
    pub projectile_travel_limit: Ratio,
    /// The target search radius is the attack range plus this: 50 (R8.3).
    pub target_search_margin: Fx,
    /// A unit searches again on ticks where (T + unit ID) % this = 0: 6
    /// (R8.3).
    pub target_research_ticks: u32,
    /// A unit retreats below this fraction of its minimum range: 4/5 (R8.4).
    pub retreat_below: Ratio,
    /// A unit advances beyond this fraction of its attack range: 9/10 (R8.4).
    pub advance_beyond: Ratio,
    /// Units separate below this fraction of their two radii added: 21/20
    /// (R8.4).
    pub separation: Ratio,
    /// A slowed unit's speed is multiplied by this: 1/2 (R8.5).
    pub slow_speed: Ratio,
    /// Slow lasts this many ticks: 60 (R8.5).
    pub slow_ticks: u16,
    /// A unit holds position while within this distance of its anchor: 10
    /// (R8.6).
    pub hold_distance: Fx,
    /// Ticks of holding per Entrench stack: 30 (R8.6).
    pub entrench_ticks_per_stack: u16,
    /// The most Entrench stacks: 4 (R8.6).
    pub entrench_max_stacks: u16,
    /// Attack rate added per Entrench stack: 3/25 (section 8.5).
    pub entrench_rate_per_stack: Ratio,
    /// Taunt Aura radius: 120 (R8.3).
    pub taunt_radius: Fx,
    /// Overwhelm: damage added per counted Chaff: 3 (R8.11).
    pub overwhelm_damage: Fx,
    /// Overwhelm: the radius in which Chaff are counted: 50.
    pub overwhelm_radius: Fx,
    /// Overwhelm: the most Chaff counted: 10.
    pub overwhelm_max_counted: u32,
    /// Charge: the least distance from the start position: 100 (R8.11).
    pub charge_distance: Fx,
    /// Charge: the damage multiplier: 2/1.
    pub charge_damage: Ratio,
    /// Lifesteal: the fraction of the HP removed, before the missing-HP
    /// fraction: 3/10 (R8.11).
    pub lifesteal: Ratio,
    /// Berserker rage: the rate gained at 0 HP, as a fraction of the rate:
    /// 3/2 (section 8.5).
    pub berserker_rage: Ratio,
    /// Unstoppable applies below this fraction of maximum HP: 1/2 (R8.4).
    pub unstoppable_below: Ratio,
    /// Unstoppable: the speed multiplier: 6/5.
    pub unstoppable_speed: Ratio,
    /// Evasion: the chance out of 16,777,216: 4,194,304, which is 25%
    /// (R8.8, R6.25).
    pub evasion_chance: u32,
    /// Reflective Barrier: the fraction of the projectile's damage returned:
    /// 3/20 (R8.9).
    pub reflective_barrier: Ratio,
    /// Death Throes: the damage: 150 (R8.10).
    pub death_throes_damage: Fx,
    /// Death Throes: the radius: 40.
    pub death_throes_radius: Fx,
    /// Expendable: the radius: 40 (R8.10).
    pub expendable_radius: Fx,
    /// Expendable: the most stacks: 3.
    pub expendable_max_stacks: u8,
    /// Expendable: how long the stacks last: 90 ticks.
    pub expendable_ticks: u16,
    /// Expendable: attack rate added per stack: 3/20 (section 8.5).
    pub expendable_rate_per_stack: Ratio,
}

/// The constants of section 12.4.
pub fn rule_constants() -> &'static RuleConstants {
    todo!()
}
