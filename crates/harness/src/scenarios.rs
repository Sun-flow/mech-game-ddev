//! The scenarios `mech-harness scenario` lists and runs (SPECS.md sections
//! 13.5, 13.8 and 16.9).
//!
//! Those of one battle are `sim`'s. Section 16.9 adds, after them, the two
//! benchmarks of the second milestone and `rr8-1`: "`mech-harness scenario
//! --list` names the new scenarios after those of the first milestone, in
//! this order: `ffa4-1`, `ffa4-3000`, `rr8-4000`, `rr8-1`". `rr8-1` "is
//! built by the harness and not by `sim`, because the pairs and the board
//! seeds are `session`'s and `protocol`'s". Section 13.8 adds `third-1`
//! after those, the third milestone's scenario, built here from `sim`'s
//! public pieces.

use protocol::hash::{battle_digest, digest_due, to_hex};
use protocol::{MatchId, Nonce};
use session::match_flow::{PairingHistory, create_board};
use sim::data::{layout, packs, rule_constants};
use sim::rules::{OwnedTech, RoundResult, apply_plan, begin_round, new_match, round_result};
use sim::scenario::{self, Scenario, place_pack};
use sim::state::{BattleStatus, TickFrame, create_battle, step};
use sim::{
    BattleState, Fx, LayoutId, PlannedPack, RoundPlan, Slot, Tech, UnitId, UnitKind, Vec2,
    WallLayoutId,
};

/// The free-for-all benchmark of section 16.9.
const FFA4_3000: &str = "ffa4-3000";
/// The round-robin benchmark of section 16.9: four boards.
const RR8_4000: &str = "rr8-4000";
/// The Summoner's benchmark of section 9.3 (AC144), listed last (section
/// 13.8).
const SUMMONERS_200: &str = "summoners-200";
/// The golden round of a round robin (section 16.9).
const RR8_1: &str = "rr8-1";

/// Section 13.8: the benchmark scenarios run 1,800 ticks, but their golden
/// digests cover only the first 600 ticks of each (300 until A253, when
/// their armies met sooner).
const BENCHMARK_GOLDEN_TICKS: u32 = 600;

/// The scenarios whose golden run is cut at [`BENCHMARK_GOLDEN_TICKS`]:
/// those of section 9.3 and the two section 16.9 adds, which "join the
/// golden set for their first 600 ticks".
const BENCHMARK_SCENARIOS: [&str; 5] =
    ["duel-2000", "ffa-5000", FFA4_3000, RR8_4000, SUMMONERS_200];

/// Section 16.9: `rr8-1`'s "match ID is the 16 bytes of the text
/// `mgd/golden/rr8-1`".
const RR8_1_MATCH: MatchId = MatchId(*b"mgd/golden/rr8-1");

/// The golden scenario of the third milestone (section 13.8).
const THIRD_1: &str = "third-1";

/// `third-1`'s round seed.
const THIRD_1_SEED: u64 = 31;

/// `third-1`: each side's three columns, front first: how far the column
/// stands from the middle line of the arena, and its packs from the lowest
/// y to the highest, 130 apart and centred on the middle of the arena.
const THIRD_1_COLUMNS: [(i32, &[UnitKind]); 3] = [
    (
        100,
        &[
            UnitKind::Chaff,
            UnitKind::Chaff,
            UnitKind::Sentinel,
            UnitKind::Sentinel,
            UnitKind::Chaff,
            UnitKind::Sentinel,
            UnitKind::Sentinel,
            UnitKind::Chaff,
            UnitKind::Chaff,
        ],
    ),
    (
        200,
        &[
            UnitKind::Skirmisher,
            UnitKind::Skirmisher,
            UnitKind::Seeder,
            UnitKind::Seeder,
            UnitKind::Seeder,
            UnitKind::Seeder,
            UnitKind::Skirmisher,
            UnitKind::Skirmisher,
        ],
    ),
    (
        320,
        &[
            UnitKind::Ranger,
            UnitKind::Echo,
            UnitKind::Ranger,
            UnitKind::Sniper,
            UnitKind::Echo,
            UnitKind::Ranger,
            UnitKind::Echo,
        ],
    ),
];

/// `third-1`: the techs both players own, in purchase order; a tech named
/// more than once is owned at that level (R8.1). The Sentinels' Armour is
/// at level 3 and the Rangers' Range at level 2; of the Seeder's five, Wide
/// Canisters is at level 2 and Lingering Ground at level 3.
const THIRD_1_TECHS: [(UnitKind, Tech); 17] = [
    (UnitKind::Echo, Tech::Aftershock),
    (UnitKind::Ranger, Tech::Toxin),
    (UnitKind::Ranger, Tech::Pierce),
    (UnitKind::Skirmisher, Tech::IncendiaryRounds),
    (UnitKind::Seeder, Tech::IncendiaryCanisters),
    (UnitKind::Seeder, Tech::CryoCanisters),
    (UnitKind::Seeder, Tech::TwinLaunch),
    (UnitKind::Seeder, Tech::WideCanisters),
    (UnitKind::Seeder, Tech::LingeringGround),
    (UnitKind::Sentinel, Tech::ArmourBoost),
    (UnitKind::Ranger, Tech::RangeBoost),
    (UnitKind::Sentinel, Tech::ArmourBoost),
    (UnitKind::Ranger, Tech::RangeBoost),
    (UnitKind::Sentinel, Tech::ArmourBoost),
    (UnitKind::Seeder, Tech::WideCanisters),
    (UnitKind::Seeder, Tech::LingeringGround),
    (UnitKind::Seeder, Tech::LingeringGround),
];

/// `third-1`: the level of each tech both players own.
#[cfg(test)]
const THIRD_1_TECH_LEVELS: [(UnitKind, Tech, u8); 11] = [
    (UnitKind::Echo, Tech::Aftershock, 1),
    (UnitKind::Ranger, Tech::Toxin, 1),
    (UnitKind::Ranger, Tech::Pierce, 1),
    (UnitKind::Skirmisher, Tech::IncendiaryRounds, 1),
    (UnitKind::Seeder, Tech::IncendiaryCanisters, 1),
    (UnitKind::Seeder, Tech::CryoCanisters, 1),
    (UnitKind::Seeder, Tech::TwinLaunch, 1),
    (UnitKind::Seeder, Tech::WideCanisters, 2),
    (UnitKind::Seeder, Tech::LingeringGround, 3),
    (UnitKind::Sentinel, Tech::ArmourBoost, 3),
    (UnitKind::Ranger, Tech::RangeBoost, 2),
];

/// `third-1`: the kind whose first pack is at level 2, for slot 0 and for
/// slot 1.
const THIRD_1_LEVELLED: [UnitKind; 2] = [UnitKind::Ranger, UnitKind::Echo];

/// The names of every scenario, in the order `scenario --list` prints them
/// and the golden file holds them.
pub fn names() -> Vec<&'static str> {
    let mut names = scenario::names();
    names.extend([FFA4_3000, RR8_4000, RR8_1, THIRD_1, SUMMONERS_200]);
    names
}

/// The lines `mech-harness scenario NAME` prints, or `None` for a name
/// that is no scenario's.
///
/// A scenario of one battle prints [`golden_lines`]. "A scenario of several
/// boards (`rr8-4000`, `rr8-1`) prints its boards one after another in
/// board order, each as section 13.5 prints a scenario, with the board's
/// number as one more word at the end of every line" (section 16.9).
pub fn lines(name: &str) -> Option<String> {
    if !names().contains(&name) {
        return None;
    }
    if name == THIRD_1 {
        return Some(golden_lines(third_1(), None));
    }
    let boards = if name == RR8_1 {
        Some(rr8_1()?)
    } else {
        scenario::build_boards(name)
    };
    match boards {
        Some(boards) => Some(
            (1u8..)
                .zip(boards)
                .map(|(board, scenario)| golden_lines(scenario, Some(board)))
                .collect(),
        ),
        None => scenario::build(name).map(|scenario| golden_lines(scenario, None)),
    }
}

/// How many ticks the golden run of `scenario` lasts at most.
fn golden_ticks(scenario: &Scenario) -> u32 {
    if BENCHMARK_SCENARIOS.contains(&scenario.name) {
        scenario.ticks.min(BENCHMARK_GOLDEN_TICKS)
    } else {
        scenario.ticks
    }
}

/// Runs `scenario` and returns the lines `mech-harness scenario` prints:
///
/// - `digest NAME TICK HEX` for the state at tick 0, after every tick whose
///   new count is a multiple of 30, and for the final state, once for a tick
///   that is both (the ticks of R6.28);
/// - a last line `result NAME TICK OUTCOME WINNER_TEAM`: TICK is the final
///   tick; OUTCOME is `win`, `draw` or `timeout` (R8.16, the words of the
///   event log) when the battle is over, or `stopped` when the run reached
///   its tick limit first; WINNER_TEAM is the winning team's number, or `-`.
///
/// For a board of a scenario of several, every line ends with one more
/// word, the board's number (section 16.9).
fn golden_lines(scenario: Scenario, board: Option<u8>) -> String {
    let limit = golden_ticks(&scenario);
    let name = scenario.name;
    let board = board.map_or_else(String::new, |board| format!(" {board}"));
    let mut state = scenario.state;
    let mut frame = TickFrame::default();
    let mut bytes = Vec::new();
    let mut lines = digest_line(name, &state, &mut bytes, &board);
    let mut over = false;
    while state.tick < limit && !over {
        over = step(&mut state, &mut frame) == BattleStatus::Over;
        let last = over || state.tick >= limit;
        if digest_due(state.tick, last) {
            lines.push_str(&digest_line(name, &state, &mut bytes, &board));
        }
    }
    let (outcome, winner) = if over {
        outcome_and_winner(&round_result(&state))
    } else {
        ("stopped", "-".to_string())
    };
    lines.push_str(&format!(
        "result {name} {} {outcome} {winner}{board}\n",
        state.tick
    ));
    lines
}

/// The OUTCOME and WINNER_TEAM of a `result` line: `win`, `draw` or
/// `timeout` (R8.16, the words of the event log), and the winning team's
/// number or `-`.
pub fn outcome_and_winner(result: &RoundResult) -> (&'static str, String) {
    let winner = result
        .winner_team
        .map_or_else(|| "-".to_string(), |team| team.0.to_string());
    (result.outcome.name(), winner)
}

/// The line `digest NAME TICK HEX` for `state`, its digest taken as R6.27
/// says, with ` BOARD` after it for a board. `bytes` is reused for the
/// canonical bytes.
fn digest_line(name: &str, state: &BattleState, bytes: &mut Vec<u8>, board: &str) -> String {
    let digest = battle_digest(state, bytes);
    format!(
        "digest {name} {} {}{board}\n",
        state.tick,
        to_hex(&digest.0)
    )
}

/// `rr8-1` (section 16.9): "round 1 of a round robin with eight fixed plans
/// and wall layout 2, which checks the half turn of R16.6 and the board
/// seeds": its boards, in board order. "The player in slot s has the nonce
/// of 32 bytes s + 1, the plans are applied as round 1's (R8.24), the pairs
/// are those of R16.4 and the boards those of R16.6 for attempt 0."
///
/// The plans are the build's choice: the player in slot s spends round 1's
/// gold on packs of row s of the table of section 12.2 (two of a tier-1
/// kind for slots 0 to 3, one of a tier-2 kind for slots 4 to 7), placed in
/// the planning frame 300 from the zone's lowest x, the first 500 + 60 x s
/// from its lowest y and each further one 300 beyond the one before; no
/// techs. `None` if a plan is not valid, which the tests rule out.
fn rr8_1() -> Option<Vec<Scenario>> {
    let mut state = new_match(LayoutId::Rr8, WallLayoutId(2));
    begin_round(&mut state);
    let mut history = PairingHistory::default();
    let pairs = history.pair(&RR8_1_MATCH, &state);
    let mut nonces: Vec<(Slot, Nonce)> = Vec::new();
    for seat in layout(LayoutId::Rr8).seats {
        let slot = seat.slot;
        let row = packs().get(usize::from(slot.0))?;
        let kind = row.kind;
        // Round 1's gold, without what the match started with (R17.13),
        // so that the plans stay the eight they were.
        let gold = state
            .player(slot)?
            .gold
            .checked_sub(state.rules.starting_gold)?;
        let corner = seat.deploy_zone.min;
        let mut packs = Vec::new();
        let mut counter = 1u32;
        for index in 0..gold.checked_div(row.cost)? {
            let down = 500 + 60 * i32::from(slot.0) + 300 * i32::try_from(index).ok()?;
            packs.push(PlannedPack {
                kind: kind as u8,
                centre: Vec2 {
                    x: corner.x + Fx::from_int(300),
                    y: corner.y + Fx::from_int(down),
                },
                rotated: false,
                first_unit_id: UnitId::from_parts(slot, counter),
            });
            counter += row.size;
        }
        let plan = RoundPlan {
            packs,
            techs: Vec::new(),
            levels: Vec::new(),
            ..RoundPlan::default()
        };
        apply_plan(&mut state, slot, &plan).ok()?;
        nonces.push((slot, Nonce([slot.0 + 1; 32])));
    }
    Some(
        pairs
            .iter()
            .map(|pair| {
                let (_, battle) = create_board(&state, &RR8_1_MATCH, 0, pair, &nonces);
                Scenario {
                    name: RR8_1,
                    ticks: rule_constants().longest_battle_ticks,
                    state: battle,
                }
            })
            .collect(),
    )
}

/// `third-1` (section 13.8): "a duel of 4,000 gold a side, its packs and
/// one level, that fields Echoes with Aftershock, Rangers with Toxin,
/// Pierce and Range at level 2, Skirmishers with Incendiary Rounds, a
/// Sniper, Sentinels with Armour at level 3, Seeders with all five of
/// their own techs, Wide Canisters at level 2 and Lingering Ground at
/// level 3, and one level 2 pack on each side".
///
/// The rest is the build's choice. The `duel` layout without walls; each
/// side has 4 packs of Sentinels, 5 of Chaff, 4 of Skirmishers, 4 of
/// Seeders, 3 of Rangers, 3 of Echo (one unit each) and one Sniper, 3,800
/// gold, and one level (200 gold): slot 0's first pack of Rangers and slot
/// 1's first Echo pack are at level 2. The packs stand rotated in the columns
/// of [`THIRD_1_COLUMNS`], slot 1 the mirror image of slot 0, and are
/// placed as a scenario's are, without the checks of placement (section
/// 9.3). Both players own the techs of [`THIRD_1_TECHS`], without gold.
/// It runs to the battle's end.
fn third_1() -> Scenario {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    for (slot, levelled) in [Slot(0), Slot(1)].into_iter().zip(THIRD_1_LEVELLED) {
        for (from_middle, kinds) in THIRD_1_COLUMNS {
            let x = if slot.0 == 0 {
                1_000 - from_middle
            } else {
                1_000 + from_middle
            };
            let count = i32::try_from(kinds.len()).unwrap_or(0);
            for (&kind, index) in kinds.iter().zip(0i32..) {
                let centre = Vec2 {
                    x: Fx::from_int(x),
                    y: Fx::from_int(1_750 + 130 * index - 65 * (count - 1)),
                };
                place_pack(&mut state, slot, kind, centre, true);
            }
        }
        if let Some(player) = state.player_mut(slot) {
            if let Some(placed) = player.packs.iter_mut().find(|p| p.kind == levelled) {
                placed.level = 2;
            }
            player.techs = THIRD_1_TECHS
                .iter()
                .map(|&(kind, tech)| OwnedTech { kind, tech })
                .collect();
        }
    }
    Scenario {
        name: THIRD_1,
        ticks: rule_constants().longest_battle_ticks,
        state: create_battle(&state, THIRD_1_SEED),
    }
}

#[cfg(test)]
mod tests {
    use sim::data::pack;

    use super::*;

    /// Section 13.8: `third-1` is "a duel of 4,000 gold a side, its packs
    /// and one level, that fields Echoes with Aftershock, Rangers with
    /// Toxin, Pierce and Range at level 2, Skirmishers with Incendiary
    /// Rounds, a Sniper, Sentinels with Armour at level 3, Seeders with all
    /// five of their own techs, Wide Canisters at level 2 and Lingering
    /// Ground at level 3, and one level 2 pack on each side".
    #[test]
    fn section_13_8_third_1_fields_what_the_third_milestone_added() {
        let battle = third_1().state;
        assert_eq!(battle.players.len(), 2);
        for player in &battle.players {
            let own: Vec<_> = battle
                .units
                .iter()
                .filter(|unit| unit.owner == player.slot)
                .collect();
            // 4,000 gold: each pack's cost, once per level (R17.10).
            let mut packs: Vec<(u32, UnitKind, u8)> = own
                .iter()
                .map(|unit| (unit.pack_id.0, unit.kind, unit.level))
                .collect();
            packs.sort_unstable_by_key(|&(id, _, _)| id);
            packs.dedup();
            let gold: u32 = packs
                .iter()
                .map(|&(_, kind, level)| pack(kind).cost * u32::from(level))
                .sum();
            assert_eq!(gold, 4_000, "slot {}", player.slot.0);
            let count = |kind: UnitKind| own.iter().filter(|unit| unit.kind == kind).count();
            for kind in [UnitKind::Echo, UnitKind::Ranger, UnitKind::Skirmisher] {
                assert!(count(kind) > 0, "{}", kind.name());
            }
            assert_eq!(
                count(UnitKind::Sniper),
                pack(UnitKind::Sniper).size as usize
            );
            assert!(count(UnitKind::Seeder) > 0);
            for (kind, tech, level) in THIRD_1_TECH_LEVELS {
                assert_eq!(player.techs[kind as usize].level(tech), level, "{tech:?}");
                assert!(count(kind) > 0, "{}", kind.name());
            }
            // No tech but those, and the levels written out above are the
            // list the scenario is built from.
            let owned: u32 = player
                .techs
                .iter()
                .flat_map(|levels| levels.0)
                .map(u32::from)
                .sum();
            assert_eq!(owned, 17);
            assert_eq!(THIRD_1_TECHS.len(), 17);
            // R8.1: Armour 60 + 30 + 15 + 15, Range 300 + 40 + 20, and the
            // Seeder's splash radius 40 + 10 + 5, at level 1 of the pack.
            let stats = |kind: UnitKind| player.stats[kind as usize];
            assert_eq!(stats(UnitKind::Sentinel).armour, Fx::from_int(120));
            assert_eq!(stats(UnitKind::Ranger).attack_range, Fx::from_int(360));
            assert_eq!(stats(UnitKind::Seeder).splash_radius, Fx::from_int(55));
            let seeder_techs = [
                Tech::IncendiaryCanisters,
                Tech::CryoCanisters,
                Tech::TwinLaunch,
                Tech::WideCanisters,
                Tech::LingeringGround,
            ];
            for tech in seeder_techs {
                assert!(
                    player.techs[UnitKind::Seeder as usize].has(tech),
                    "{tech:?}"
                );
            }
            // One pack at level 2, the others at level 1.
            let mut levelled: Vec<u32> = own
                .iter()
                .filter(|unit| unit.level == 2)
                .map(|unit| unit.pack_id.0)
                .collect();
            levelled.dedup();
            assert_eq!(levelled.len(), 1, "slot {}", player.slot.0);
            assert!(own.iter().all(|unit| unit.level == 1 || unit.level == 2));
        }
    }

    /// Section 13.8, as for the techs of the small scenarios (Q99): what
    /// `third-1` is there for is seen to happen in its run: a delayed blast
    /// (Aftershock), poison (Toxin), a burn (Incendiary Rounds), a ground,
    /// its fire, and a freeze (the Seeder's techs). The fire is seen to do
    /// damage: a Seeder's own damage is 0, so what its units have dealt is
    /// their grounds' fire on enemies (R17.19, R17.21). A ground with
    /// Lingering Ground at level 3 lies 60 + 60 + 30 + 30 ticks (R17.18).
    #[test]
    fn section_13_8_third_1_sees_its_effects_fire() {
        let scenario = third_1();
        let mut state = scenario.state;
        let mut frame = TickFrame::default();
        // Blast, poison, burn, ground, fire, freeze.
        let mut seen = [false; 6];
        let mut longest_ground = 0;
        while state.tick < scenario.ticks {
            let over = step(&mut state, &mut frame) == BattleStatus::Over;
            seen[0] |= !state.delayed_blasts.is_empty();
            seen[3] |= !state.grounds.is_empty();
            for ground in &state.grounds {
                longest_ground = longest_ground.max(ground.ticks_left);
                assert_eq!(ground.radius, Fx::from_int(55));
            }
            for unit in &state.units {
                seen[1] |= unit.poison_stacks > 0;
                seen[2] |= unit.burn_ticks > 0;
                seen[4] |= unit.fire_ticks > 0;
                seen[5] |= unit.frozen_ticks > 0;
            }
            if over {
                break;
            }
        }
        assert_eq!(seen, [true; 6], "blast, poison, burn, ground, fire, freeze");
        assert_eq!(longest_ground, 180);
        for slot in 0..2 {
            let fire: i64 = state
                .units
                .iter()
                .filter(|unit| unit.owner.0 == slot && unit.kind == UnitKind::Seeder)
                .map(|unit| unit.damage_dealt)
                .sum();
            // One 20 of a burning ground at the least (R17.19).
            assert!(fire >= 20 * i64::from(Fx::ONE.raw()), "slot {slot}: {fire}");
        }
    }
}
