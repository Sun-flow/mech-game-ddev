//! Match, economy and rule constants (SPECS.md section 12.4).

use super::{PerKind, UnitKind, ratio};
use crate::num::{Fx, Ratio};

/// The game's own constants of section 12.4, from "Starting life points" down
/// to "Least damage of a hit after armour", and the two that section 16 adds
/// for larger battles. Every rule and the interface read them from here
/// (CQ12).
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
    /// Gold each player starts the match with: 100 (R8.20, R17.13).
    pub starting_gold: u32,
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
    /// The longest battle: 5,400 ticks to start (R8.15).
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
    /// Overwhelm: the most Chaff counted: 6 (A167).
    pub overwhelm_max_counted: u32,
    /// Melee splash: the fraction of the blow's damage each unit other than
    /// the target takes: 7/10 (R8.11, A145).
    pub melee_splash: Ratio,
    /// Pass-through: the units a Ranger's shot can pass through: 1 (R8.8,
    /// A147).
    pub ranger_pass_through: u8,
    /// Pass-through: the units a Ranger's shot can pass through when its
    /// owner has Pierce: 3.
    pub ranger_pass_through_with_pierce: u8,
    /// Pass-through: the fraction of its damage a shot keeps each time it
    /// passes through a unit: 7/10.
    pub pass_through_damage: Ratio,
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
    /// Evasion: the points of chance, of 100, that a Scout dodges a shot:
    /// 25 (R21.8).
    pub evasion_chance: u8,
    /// Elusive: the points of chance, of 100, that each stack adds: 2
    /// (R21.8, A216).
    pub elusive_chance_per_stack: u8,
    /// Elusive: the stacks at which the Scout becomes shrouded: 7 (R21.7).
    pub elusive_stacks_to_shroud: u8,
    /// Regeneration: it heals in each tick that is a multiple of this: 15
    /// (R21.11, A216).
    pub regeneration_ticks: u32,
    /// Regeneration: the fraction of maximum HP healed each time: 2/100,
    /// and 1/100 for a Sentinel (A234).
    pub regeneration: PerKind<Ratio>,
    /// Reflective Barrier: the fraction of the projectile's damage returned:
    /// 3/20 (R8.9).
    pub reflective_barrier: Ratio,
    /// Interception: the points of chance, of 100, an Interceptor loses for
    /// each rocket it has shot down in this battle: 20 (R8.7, A186).
    pub interception_chance_step: u8,
    /// Interception: the least points of chance, of 100: 20.
    pub interception_chance_floor: u8,
    /// Aftershock: ticks from a pulse's splash to its delayed blast: 30
    /// (R8.8, A148).
    pub aftershock_ticks: u16,
    /// Aftershock: the fraction of the pulse's damage the delayed blast
    /// deals: 1/2.
    pub aftershock_damage: Ratio,
    /// Toxin: the chance out of 16,777,216 that a hit adds a stack of
    /// poison: 8,388,608, which is 50% (R8.8, A152).
    pub toxin_chance: u32,
    /// Poison: the most stacks: 5 (R8.11).
    pub poison_max_stacks: u8,
    /// Poison: how long the stacks last from the newest: 120 ticks.
    pub poison_ticks: u16,
    /// Poison: the fraction of maximum HP each stack removes each time:
    /// 1/100.
    pub poison_damage_per_stack: Ratio,
    /// Incendiary Rounds: the chance out of 16,777,216 that a hit sets the
    /// unit burning: 5,033,165, which is 30% (R8.8, A152).
    pub incendiary_chance: u32,
    /// Burn: how long it lasts from the newest: 90 ticks (R8.11).
    pub burn_ticks: u16,
    /// Burn: the damage each time: 15.
    pub burn_damage: Fx,
    /// Poison and Burn do their damage when their time left is a multiple of
    /// this many ticks: 15.
    pub status_damage_ticks: u16,
    /// Ground: how long a ground lies without Lingering Ground: 60 ticks
    /// (R17.18, A159).
    pub ground_ticks: u16,
    /// Lingering Ground: the ticks its first level adds to a ground's time:
    /// 60.
    pub lingering_ground_first: u16,
    /// Lingering Ground: the ticks each later level adds: 30.
    pub lingering_ground_later: u16,
    /// Ground: a unit standing on one has `slow_ticks` of at least this: 2
    /// (R17.19).
    pub ground_slow_ticks: u16,
    /// Burning ground: the ticks of standing on it between two damages: 15.
    pub ground_fire_ticks: u16,
    /// Burning ground: the damage each time, ignoring armour: 20.
    pub ground_fire_damage: Fx,
    /// Freezing ground: the ticks of standing on it that freeze: 45.
    pub ground_frost_ticks: u16,
    /// Freezing ground: how long a unit stays frozen: 22 ticks (R17.20).
    pub ground_frozen_ticks: u16,
    /// Corrosive Darts: the chance out of 16,777,216 that a hit takes armour
    /// away: 3,355,443, which is 20% (R20.26, R6.25; A249).
    pub corrosive_darts_chance: u32,
    /// Corrosive Darts: the armour such a hit takes away: 2.
    pub corrosive_darts_armour: Fx,
    /// Rending Blades: the armour a blow takes away: 5.
    pub rending_blades_armour: Fx,
    /// Tracer Rounds: how long the mark lasts: 90 ticks (R20.27).
    pub tracer_rounds_ticks: u16,
    /// Tracer Rounds: how much more damage the mark makes a unit take, in
    /// points of 100: 15.
    pub tracer_rounds_pct: u8,
    /// Hunter's Mark: how long the mark lasts: 150 ticks.
    pub hunters_mark_ticks: u16,
    /// Hunter's Mark: how much more damage, in points of 100: 100.
    pub hunters_mark_pct: u8,
    /// Cryo Rounds: the points of a chill: 8 (R20.28).
    pub cryo_rounds_chill: u8,
    /// Cryo Rounds: the least time the points last: 90 ticks.
    pub cryo_rounds_ticks: u16,
    /// Frost Bolts: the points of a chill: 5.
    pub frost_bolts_chill: u8,
    /// Frost Bolts: the least time the points last: 120 ticks.
    pub frost_bolts_ticks: u16,
    /// Chill: the points that freeze a unit: 15.
    pub chill_full: u8,
    /// Chill: how long the unit is then frozen: 60 ticks.
    pub chill_frozen_ticks: u16,
    /// Chill: how long it then gains no chill: 90 ticks.
    pub chill_immune_ticks: u16,
    /// Shock Hammer: one attack in this many freezes what its blow reaches: 2
    /// (R20.30).
    pub shock_hammer_every: u8,
    /// Shock Hammer: how long each unit the blow reaches is frozen: 30
    /// ticks.
    pub shock_hammer_frozen_ticks: u16,
    /// Concussive Blows: the points of a chill: 5 (R20.30).
    pub concussive_blows_chill: u8,
    /// Concussive Blows: the least time the points last: 120 ticks.
    pub concussive_blows_ticks: u16,
    /// Static Barrier: a unit inside gains a point of chill in each tick
    /// whose number is a multiple of this: 3 (R20.30).
    pub static_barrier_chill_every: u32,
    /// Static Barrier: the least time those points last: 60 ticks.
    pub static_barrier_chill_ticks: u16,
    /// Toxic ground: the ticks of standing on it that give a stack of
    /// poison: 30 (R20.29).
    pub toxic_ground_ticks: u16,
    /// Toxic Swarm: the radius of the ground a Chaff leaves: 10.
    pub toxic_swarm_radius: Fx,
    /// Toxic Swarm: how long it lies: 300 ticks.
    pub toxic_swarm_ticks: u16,
    /// Toxic Pulse: how long the ground of a pulse lies: 90 ticks.
    pub toxic_pulse_ticks: u16,
    /// Incendiary Shells: how long the ground of a shell lies: 120 ticks
    /// (R20.30).
    pub incendiary_shells_ticks: u16,
    /// Final Stand fires at or below this fraction of maximum HP: 3/10
    /// (R21.4).
    pub final_stand_below: Ratio,
    /// Final Stand: how long the unit is intangible: 60 ticks.
    pub final_stand_ticks: u16,
    /// Undying: how long the unit revives: 60 ticks (R21.6).
    pub undying_revive_ticks: u16,
    /// Undying: the fraction of maximum HP it returns with: 3/10.
    pub undying_hp: Ratio,
    /// Undying: how long its haste lasts after it has returned: 180 ticks.
    pub undying_haste_ticks: u16,
    /// Undying: the move speed multiplier of its haste: 2/1.
    pub undying_haste_speed: Ratio,
    /// Retribution: the chance out of 16,777,216 of a counterattack:
    /// 5,033,165, which is 30% (R21.5, R6.25).
    pub retribution_chance: u32,
    /// Toxic Skin: the chance out of 16,777,216 that a unit that strikes
    /// the Bruiser gains a stack of poison: 8,388,608, which is 50%
    /// (R21.9).
    pub toxic_skin_chance: u32,
    /// Bulk Up fires at or below this fraction of maximum HP: 1/2 (R21.10).
    pub bulk_up_below: Ratio,
    /// Bulk Up: how long it lasts: 300 ticks.
    pub bulk_up_ticks: u16,
    /// Bulk Up: the fraction of each amount the unit takes: 7/10.
    pub bulk_up_taken: Ratio,
    /// Bulk Up: the damage added to each attack: 30.
    pub bulk_up_damage: Fx,
    /// Bulk Up: the HP gained each time, when its time left is a multiple
    /// of `status_damage_ticks`: 10.
    pub bulk_up_heal: Fx,
    /// Opening Volley: the first attack's damage multiplier: 3/2 (R8.11,
    /// R20.21).
    pub opening_volley_damage: Ratio,
    /// Attrition Doctrine acts from this tick of a battle on: 600 (R8.11).
    pub attrition_from_tick: u32,
    /// Attrition Doctrine: the damage multiplier of an attack: 5/4.
    pub attrition_damage: Ratio,
    /// Adrenaline acts in the first this many ticks of a battle: 150
    /// (section 8.5).
    pub adrenaline_ticks: u32,
    /// Adrenaline: the attack rate multiplier: 5/4.
    pub adrenaline_rate: Ratio,
    /// Deployment Shields: the shield, as a fraction of maximum HP: 3/20
    /// (R8.14).
    pub shield_share: Ratio,
    /// Last Stand holds below this fraction of maximum HP: 2/5 (R8.12).
    pub last_stand_below: Ratio,
    /// Last Stand: the fraction of each amount the unit takes: 13/20.
    pub last_stand_taken: Ratio,
    /// Field Repairs: the ticks without damage before the first heal: 60
    /// (R8.11).
    pub field_repairs_after: u16,
    /// Field Repairs: the ticks between two heals: 15.
    pub field_repairs_ticks: u16,
    /// Field Repairs: the fraction of maximum HP healed each time: 1/25.
    pub field_repairs_heal: Ratio,
    /// Death Throes: the damage: 250 (R8.10).
    pub death_throes_damage: Fx,
    /// Death Throes: the radius: 60.
    pub death_throes_radius: Fx,
    /// Expendable: the radius: 40 (R8.10).
    pub expendable_radius: Fx,
    /// Expendable: the most stacks: 3.
    pub expendable_max_stacks: u8,
    /// Expendable: how long the stacks last: 90 ticks.
    pub expendable_ticks: u16,
    /// Expendable: attack rate added per stack: 3/20 (section 8.5).
    pub expendable_rate_per_stack: Ratio,
    /// Chaff Bay: the Chaff a Sentinel leaves at the maximum HP of its row
    /// of section 12.1: 5 (R8.10, A194).
    pub chaff_bay_count: u32,
    /// Summoning: the Thralls a Summoner summons at once, a group: 4
    /// (R21.14, A239).
    pub summon_group: u16,
    /// Summoning: a Summoner's `summon_ticks` when it is created, so the
    /// tick it counts in which its first group comes: 1 (R21.14, A239).
    pub summon_first_ticks: u16,
    /// Summoning: the ticks between two groups of a Summoner whose owner
    /// has no level of Swift Summoning: 300 (R21.14, A281).
    pub summon_ticks: u16,
    /// Swift Summoning: the ticks each of its levels takes off the time
    /// between two groups: 30 (R21.14, A281).
    pub swift_summoning_ticks: u16,
    /// A Thrall's unit value, where a rule reads one: 15 (R21.13).
    pub thrall_unit_value: u32,
    /// A Thrall's tier, where a rule reads one: 1 (R21.13).
    pub thrall_tier: u32,
    /// The experience a Thrall's death gives, for each of its levels: 30
    /// (R21.13, R17.8).
    pub thrall_experience: u32,
    /// Necromancy: the soul essence at which a Summoner makes a copy: 15
    /// (R21.16).
    pub necromancy_essence: u8,
    /// Acidic Retort: the damage of a dead spawn's explosion: 100 (R8.10).
    pub acidic_retort_damage: Fx,
    /// Acidic Retort: the radius of the explosion and of the acid it leaves:
    /// 60 (R8.10).
    pub acidic_retort_radius: Fx,
    /// Acidic Retort: how long the acid lies: 180 ticks (R8.10).
    pub acid_ground_ticks: u16,
    /// Standing on acid: `acid_ticks` is at least this: 2 (R21.17).
    pub ground_acid_ticks: u16,
    /// On acid: what is left of the armour: 1/2 (R21.17, R8.12).
    pub acid_armour: Ratio,
    /// On acid: the share of each amount taken: 6/5 (R21.17, R8.12).
    pub acid_taken: Ratio,
    /// Healing Spawns: within 60 of the dead spawn (R8.10).
    pub healing_spawns_radius: Fx,
    /// Soul Link: the share of its maximum HP, armour and damage a spawn
    /// gains for each other living spawn of its owner: 1/20 (R21.19).
    pub soul_link_per_spawn: Ratio,
    /// The least damage of a hit after armour: 1 (R8.12, A127).
    pub least_damage: Fx,
    /// The experience a pack's units give in all at level 1, for each tier
    /// of the pack: 360 (R17.8, A149).
    pub xp_given_per_tier: u32,
    /// The base experience threshold of a pack, for each tier of the pack:
    /// 720 (R17.10).
    pub xp_threshold_per_tier: u32,
    /// The share of a kill's experience divided among the units that
    /// assisted: 1/2 (R17.8).
    pub xp_assist_share: Ratio,
    /// Points that win a free-for-all: 3,000 (R16.3).
    pub free_for_all_winning_points: u32,
    /// Most kinds banned in a match: 4 (R16.10).
    pub most_kinds_banned: u32,
    /// Extra Deployment: the packs per round each one held adds: 1
    /// (R20.20).
    pub extra_deployment_packs: u32,
    /// Rapid Deployment: the packs it adds in the round it is taken: 2
    /// (R20.20).
    pub rapid_deployment_packs: u32,
    /// Redeploy: the packs of earlier rounds that can be moved in the round
    /// it is taken: 2 (R20.23).
    pub redeploy_moves: u32,
    /// Mobile Command: the packs of earlier rounds that can be moved each
    /// round it is held: 1 (R20.23).
    pub mobile_command_moves: u32,
    /// The packs a player may sell per round: 1 (R20.24, Q452).
    pub sells_per_round: u32,
    /// Recycler: the sells per round it adds: 2 (R20.24).
    pub recycler_sells: u32,
    /// A beacon: the radius of its circle: 80 (R20.25).
    pub beacon_radius: Fx,
    /// A beacon: how near a unit comes to a point of its path to reach it:
    /// 20 (R20.25).
    pub beacon_reach: Fx,
}

impl RuleConstants {
    /// R21.14 (A281): the ticks between two groups of a Summoner whose
    /// owner has Swift Summoning for it at `level`: 300 less 30 for each
    /// level, so 300, 270, 240 or 210.
    pub fn summoning_ticks(&self, level: u8) -> u16 {
        self.summon_ticks
            .saturating_sub(self.swift_summoning_ticks.saturating_mul(u16::from(level)))
    }
}

/// The constants of section 12.4.
pub fn rule_constants() -> &'static RuleConstants {
    &RULE_CONSTANTS
}

static RULE_CONSTANTS: RuleConstants = RuleConstants {
    starting_life_points: 3000,
    gold_per_round: 200,
    starting_gold: 100,
    packs_per_round: 3,
    tech_cost_base: 200,
    tech_cost_step: 200,
    bans_per_player: 2,
    ticks_per_second: 30,
    longest_battle_ticks: 5400,
    field_cell: Fx::from_int(10),
    field_refresh_ticks: 6,
    wall_growth_paths: Fx::from_int(15),
    wall_growth_sight: Fx::from_int(3),
    projectile_hit_margin: Fx::from_int(3),
    projectile_travel_limit: ratio(11, 10),
    target_search_margin: Fx::from_int(50),
    target_research_ticks: 6,
    retreat_below: ratio(4, 5),
    advance_beyond: ratio(9, 10),
    separation: ratio(21, 20),
    slow_speed: ratio(1, 2),
    slow_ticks: 60,
    hold_distance: Fx::from_int(10),
    entrench_ticks_per_stack: 30,
    entrench_max_stacks: 4,
    entrench_rate_per_stack: ratio(3, 25),
    taunt_radius: Fx::from_int(120),
    overwhelm_damage: Fx::from_int(3),
    overwhelm_radius: Fx::from_int(50),
    overwhelm_max_counted: 6,
    melee_splash: ratio(7, 10),
    ranger_pass_through: 1,
    ranger_pass_through_with_pierce: 3,
    pass_through_damage: ratio(7, 10),
    charge_distance: Fx::from_int(100),
    charge_damage: ratio(2, 1),
    lifesteal: ratio(3, 10),
    berserker_rage: ratio(3, 2),
    unstoppable_below: ratio(1, 2),
    unstoppable_speed: ratio(6, 5),
    evasion_chance: 25,
    elusive_chance_per_stack: 2,
    elusive_stacks_to_shroud: 7,
    regeneration_ticks: 15,
    regeneration: PerKind::new(ratio(2, 100), &[(UnitKind::Sentinel, ratio(1, 100))]),
    reflective_barrier: ratio(3, 20),
    interception_chance_step: 20,
    interception_chance_floor: 20,
    aftershock_ticks: 30,
    aftershock_damage: ratio(1, 2),
    toxin_chance: 8_388_608,
    poison_max_stacks: 5,
    poison_ticks: 120,
    poison_damage_per_stack: ratio(1, 100),
    incendiary_chance: 5_033_165,
    burn_ticks: 90,
    burn_damage: Fx::from_int(15),
    status_damage_ticks: 15,
    ground_ticks: 60,
    lingering_ground_first: 60,
    lingering_ground_later: 30,
    ground_slow_ticks: 2,
    ground_fire_ticks: 15,
    ground_fire_damage: Fx::from_int(20),
    ground_frost_ticks: 45,
    ground_frozen_ticks: 22,
    corrosive_darts_chance: 3_355_443,
    corrosive_darts_armour: Fx::from_int(2),
    rending_blades_armour: Fx::from_int(5),
    tracer_rounds_ticks: 90,
    tracer_rounds_pct: 15,
    hunters_mark_ticks: 150,
    hunters_mark_pct: 100,
    cryo_rounds_chill: 8,
    cryo_rounds_ticks: 90,
    frost_bolts_chill: 5,
    frost_bolts_ticks: 120,
    chill_full: 15,
    chill_frozen_ticks: 60,
    chill_immune_ticks: 90,
    shock_hammer_every: 2,
    shock_hammer_frozen_ticks: 30,
    concussive_blows_chill: 5,
    concussive_blows_ticks: 120,
    static_barrier_chill_every: 3,
    static_barrier_chill_ticks: 60,
    toxic_ground_ticks: 30,
    toxic_swarm_radius: Fx::from_int(10),
    toxic_swarm_ticks: 300,
    toxic_pulse_ticks: 90,
    incendiary_shells_ticks: 120,
    final_stand_below: ratio(3, 10),
    final_stand_ticks: 60,
    undying_revive_ticks: 60,
    undying_hp: ratio(3, 10),
    undying_haste_ticks: 180,
    undying_haste_speed: ratio(2, 1),
    retribution_chance: 5_033_165,
    toxic_skin_chance: 8_388_608,
    bulk_up_below: ratio(1, 2),
    bulk_up_ticks: 300,
    bulk_up_taken: ratio(7, 10),
    bulk_up_damage: Fx::from_int(30),
    bulk_up_heal: Fx::from_int(10),
    opening_volley_damage: ratio(3, 2),
    attrition_from_tick: 600,
    attrition_damage: ratio(5, 4),
    adrenaline_ticks: 150,
    adrenaline_rate: ratio(5, 4),
    shield_share: ratio(3, 20),
    last_stand_below: ratio(2, 5),
    last_stand_taken: ratio(13, 20),
    field_repairs_after: 60,
    field_repairs_ticks: 15,
    field_repairs_heal: ratio(1, 25),
    death_throes_damage: Fx::from_int(250),
    death_throes_radius: Fx::from_int(60),
    expendable_radius: Fx::from_int(40),
    expendable_max_stacks: 3,
    expendable_ticks: 90,
    expendable_rate_per_stack: ratio(3, 20),
    chaff_bay_count: 5,
    summon_group: 4,
    summon_first_ticks: 1,
    summon_ticks: 300,
    swift_summoning_ticks: 30,
    thrall_unit_value: 15,
    thrall_tier: 1,
    thrall_experience: 30,
    necromancy_essence: 15,
    acidic_retort_damage: Fx::from_int(100),
    acidic_retort_radius: Fx::from_int(60),
    acid_ground_ticks: 180,
    ground_acid_ticks: 2,
    acid_armour: ratio(1, 2),
    acid_taken: ratio(6, 5),
    healing_spawns_radius: Fx::from_int(60),
    soul_link_per_spawn: ratio(1, 20),
    least_damage: Fx::ONE,
    xp_given_per_tier: 360,
    xp_threshold_per_tier: 720,
    xp_assist_share: ratio(1, 2),
    free_for_all_winning_points: 3000,
    most_kinds_banned: 4,
    extra_deployment_packs: 1,
    rapid_deployment_packs: 2,
    redeploy_moves: 2,
    mobile_command_moves: 1,
    sells_per_round: 1,
    recycler_sells: 2,
    beacon_radius: Fx::from_int(80),
    beacon_reach: Fx::from_int(20),
};

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio(n: i64, d: i64) -> Ratio {
        Ratio { n, d }
    }

    #[test]
    fn economy_and_match_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.starting_life_points, 3000);
        assert_eq!(constants.gold_per_round, 200);
        assert_eq!(constants.starting_gold, 100);
        assert_eq!(constants.packs_per_round, 3);
        assert_eq!(constants.tech_cost_base, 200);
        assert_eq!(constants.tech_cost_step, 200);
        assert_eq!(constants.bans_per_player, 2);
        assert_eq!(constants.ticks_per_second, 30);
        assert_eq!(constants.longest_battle_ticks, 5400);
    }

    /// Section 16: R16.3, "Section 12.4 gains 'Points that win a
    /// free-for-all: 3,000'", and R16.10, "Section 12.4 gains 'Most kinds
    /// banned in a match: 4'".
    #[test]
    fn larger_battle_constants_match_section_16() {
        let constants = rule_constants();
        assert_eq!(constants.free_for_all_winning_points, 3000);
        assert_eq!(constants.most_kinds_banned, 4);
        // R16.10: in a duel at most 4 kinds can be named, so every named
        // kind is banned, as before.
        assert_eq!(constants.most_kinds_banned, 2 * constants.bans_per_player);
    }

    #[test]
    fn field_and_wall_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.field_cell, Fx::from_int(10));
        assert_eq!(constants.field_refresh_ticks, 6);
        assert_eq!(constants.wall_growth_paths, Fx::from_int(15));
        assert_eq!(constants.wall_growth_sight, Fx::from_int(3));
    }

    #[test]
    fn projectile_and_targeting_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.projectile_hit_margin, Fx::from_int(3));
        assert_eq!(constants.projectile_travel_limit, ratio(11, 10));
        assert_eq!(constants.target_search_margin, Fx::from_int(50));
        assert_eq!(constants.target_research_ticks, 6);
        assert_eq!(constants.retreat_below, ratio(4, 5));
        assert_eq!(constants.advance_beyond, ratio(9, 10));
        assert_eq!(constants.separation, ratio(21, 20));
    }

    #[test]
    fn slow_entrench_and_taunt_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.slow_speed, ratio(1, 2));
        assert_eq!(constants.slow_ticks, 60);
        assert_eq!(constants.hold_distance, Fx::from_int(10));
        assert_eq!(constants.entrench_ticks_per_stack, 30);
        assert_eq!(constants.entrench_max_stacks, 4);
        assert_eq!(constants.entrench_rate_per_stack, ratio(3, 25));
        assert_eq!(constants.taunt_radius, Fx::from_int(120));
    }

    #[test]
    fn tech_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.overwhelm_damage, Fx::from_int(3));
        assert_eq!(constants.overwhelm_radius, Fx::from_int(50));
        assert_eq!(constants.overwhelm_max_counted, 6);
        assert_eq!(constants.melee_splash, ratio(7, 10));
        assert_eq!(constants.ranger_pass_through, 1);
        assert_eq!(constants.ranger_pass_through_with_pierce, 3);
        assert_eq!(constants.pass_through_damage, ratio(7, 10));
        assert_eq!(constants.charge_distance, Fx::from_int(100));
        assert_eq!(constants.charge_damage, ratio(2, 1));
        assert_eq!(constants.lifesteal, ratio(3, 10));
        assert_eq!(constants.berserker_rage, ratio(3, 2));
        assert_eq!(constants.unstoppable_below, ratio(1, 2));
        assert_eq!(constants.unstoppable_speed, ratio(6, 5));
        assert_eq!(constants.evasion_chance, 25);
        assert_eq!(constants.elusive_chance_per_stack, 2);
        assert_eq!(constants.elusive_stacks_to_shroud, 7);
        assert_eq!(constants.regeneration_ticks, 15);
        // 2/100, and the Sentinel's 1/100 (A234).
        for kind in UnitKind::ALL {
            let healed = match kind {
                UnitKind::Sentinel => ratio(1, 100),
                _ => ratio(2, 100),
            };
            assert_eq!(constants.regeneration.of(kind), healed, "{kind:?}");
        }
        assert_eq!(constants.reflective_barrier, ratio(3, 20));
        assert_eq!(constants.interception_chance_step, 20);
        assert_eq!(constants.interception_chance_floor, 20);
        assert_eq!(constants.aftershock_ticks, 30);
        assert_eq!(constants.aftershock_damage, ratio(1, 2));
        assert_eq!(constants.toxin_chance, 8_388_608);
        assert_eq!(constants.poison_max_stacks, 5);
        assert_eq!(constants.poison_ticks, 120);
        assert_eq!(constants.poison_damage_per_stack, ratio(1, 100));
        assert_eq!(constants.incendiary_chance, 5_033_165);
        assert_eq!(constants.burn_ticks, 90);
        assert_eq!(constants.burn_damage, Fx::from_int(15));
        assert_eq!(constants.status_damage_ticks, 15);
        assert_eq!(constants.ground_ticks, 60);
        assert_eq!(constants.lingering_ground_first, 60);
        assert_eq!(constants.lingering_ground_later, 30);
        assert_eq!(constants.ground_slow_ticks, 2);
        assert_eq!(constants.ground_fire_ticks, 15);
        assert_eq!(constants.ground_fire_damage, Fx::from_int(20));
        assert_eq!(constants.ground_frost_ticks, 45);
        assert_eq!(constants.ground_frozen_ticks, 22);
        // Section 21: Final Stand, Undying, Retribution, Toxic Skin, Bulk Up.
        assert_eq!(constants.final_stand_below, ratio(3, 10));
        assert_eq!(constants.final_stand_ticks, 60);
        assert_eq!(constants.undying_revive_ticks, 60);
        assert_eq!(constants.undying_hp, ratio(3, 10));
        assert_eq!(constants.undying_haste_ticks, 180);
        assert_eq!(constants.undying_haste_speed, ratio(2, 1));
        assert_eq!(constants.retribution_chance, 5_033_165);
        assert_eq!(constants.toxic_skin_chance, 8_388_608);
        assert_eq!(constants.bulk_up_below, ratio(1, 2));
        assert_eq!(constants.bulk_up_ticks, 300);
        assert_eq!(constants.bulk_up_taken, ratio(7, 10));
        assert_eq!(constants.bulk_up_damage, Fx::from_int(30));
        assert_eq!(constants.bulk_up_heal, Fx::from_int(10));
        // The army-wide cards that act in battle (R20.21).
        assert_eq!(constants.opening_volley_damage, ratio(3, 2));
        assert_eq!(constants.attrition_from_tick, 600);
        assert_eq!(constants.attrition_damage, ratio(5, 4));
        assert_eq!(constants.adrenaline_ticks, 150);
        assert_eq!(constants.adrenaline_rate, ratio(5, 4));
        assert_eq!(constants.shield_share, ratio(3, 20));
        assert_eq!(constants.last_stand_below, ratio(2, 5));
        assert_eq!(constants.last_stand_taken, ratio(13, 20));
        assert_eq!(constants.field_repairs_after, 60);
        assert_eq!(constants.field_repairs_ticks, 15);
        assert_eq!(constants.field_repairs_heal, ratio(1, 25));
        assert_eq!(constants.death_throes_damage, Fx::from_int(250));
        assert_eq!(constants.death_throes_radius, Fx::from_int(60));
        assert_eq!(constants.expendable_radius, Fx::from_int(40));
        assert_eq!(constants.expendable_max_stacks, 3);
        assert_eq!(constants.expendable_ticks, 90);
        assert_eq!(constants.expendable_rate_per_stack, ratio(3, 20));
        assert_eq!(constants.chaff_bay_count, 5);
        assert_eq!(constants.least_damage, Fx::from_int(1));
    }

    /// Section 12.4, the rows of the variant cards (R20.26 to R20.30).
    #[test]
    fn variant_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.corrosive_darts_chance, 3_355_443);
        assert_eq!(constants.corrosive_darts_armour, Fx::from_int(2));
        assert_eq!(constants.rending_blades_armour, Fx::from_int(5));
        assert_eq!(constants.tracer_rounds_ticks, 90);
        assert_eq!(constants.tracer_rounds_pct, 15);
        assert_eq!(constants.hunters_mark_ticks, 150);
        assert_eq!(constants.hunters_mark_pct, 100);
        assert_eq!(constants.cryo_rounds_chill, 8);
        assert_eq!(constants.cryo_rounds_ticks, 90);
        assert_eq!(constants.frost_bolts_chill, 5);
        assert_eq!(constants.frost_bolts_ticks, 120);
        assert_eq!(constants.chill_full, 15);
        assert_eq!(constants.chill_frozen_ticks, 60);
        assert_eq!(constants.chill_immune_ticks, 90);
        assert_eq!(constants.shock_hammer_every, 2);
        assert_eq!(constants.shock_hammer_frozen_ticks, 30);
        assert_eq!(constants.concussive_blows_chill, 5);
        assert_eq!(constants.concussive_blows_ticks, 120);
        assert_eq!(constants.static_barrier_chill_every, 3);
        assert_eq!(constants.static_barrier_chill_ticks, 60);
        assert_eq!(constants.toxic_ground_ticks, 30);
        assert_eq!(constants.toxic_swarm_radius, Fx::from_int(10));
        assert_eq!(constants.toxic_swarm_ticks, 300);
        assert_eq!(constants.toxic_pulse_ticks, 90);
        assert_eq!(constants.incendiary_shells_ticks, 120);
    }

    /// Section 12.4, the numbers of the deployment cards, selling and
    /// beacons (R20.20, R20.23 to R20.25).
    #[test]
    fn deployment_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.extra_deployment_packs, 1);
        assert_eq!(constants.rapid_deployment_packs, 2);
        assert_eq!(constants.redeploy_moves, 2);
        assert_eq!(constants.mobile_command_moves, 1);
        assert_eq!(constants.sells_per_round, 1);
        assert_eq!(constants.recycler_sells, 2);
        assert_eq!(constants.beacon_radius, Fx::from_int(80));
        assert_eq!(constants.beacon_reach, Fx::from_int(20));
    }

    /// Section 12.4, the rows of Summoning, Necromancy, Acidic Retort, acid
    /// and Healing Spawns (R21.14, R21.16 to R21.18).
    #[test]
    fn spawn_tech_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.summon_group, 4);
        assert_eq!(constants.summon_first_ticks, 1);
        assert_eq!(constants.summon_ticks, 300);
        assert_eq!(constants.swift_summoning_ticks, 30);
        assert_eq!(constants.necromancy_essence, 15);
        assert_eq!(constants.acidic_retort_damage, Fx::from_int(100));
        assert_eq!(constants.acidic_retort_radius, Fx::from_int(60));
        assert_eq!(constants.acid_ground_ticks, 180);
        assert_eq!(constants.ground_acid_ticks, 2);
        let (armour, taken) = (constants.acid_armour, constants.acid_taken);
        assert_eq!((armour.n, armour.d), (1, 2));
        assert_eq!((taken.n, taken.d), (6, 5));
        assert_eq!(constants.healing_spawns_radius, Fx::from_int(60));
    }

    /// Section 12.4, the experience numbers (A149).
    #[test]
    fn experience_constants_match_section_12_4() {
        let constants = rule_constants();
        assert_eq!(constants.xp_given_per_tier, 360);
        assert_eq!(constants.xp_threshold_per_tier, 720);
        assert_eq!(constants.xp_assist_share, ratio(1, 2));
    }

    #[test]
    fn toxin_is_a_half_and_incendiary_rounds_three_tenths_of_two_to_the_24th() {
        let constants = rule_constants();
        assert_eq!(constants.toxin_chance * 2, 16_777_216);
        // 16,777,216 x 3/10 = 5,033,164.8, to the nearest whole number.
        assert_eq!((16_777_216_u64 * 3 + 5) / 10, 5_033_165);
        assert_eq!(u64::from(constants.incendiary_chance), 5_033_165);
    }

    #[test]
    fn corrosive_darts_is_a_fifth_of_two_to_the_24th() {
        // 16,777,216 / 5 = 3,355,443.2, to the nearest whole number.
        assert_eq!((16_777_216_u64 * 2 + 5) / 10, 3_355_443);
        assert_eq!(
            u64::from(rule_constants().corrosive_darts_chance),
            3_355_443
        );
    }
}
