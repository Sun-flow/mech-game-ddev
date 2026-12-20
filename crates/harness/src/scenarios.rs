//! The scenarios `mech-harness scenario` lists and runs (SPECS.md sections
//! 13.5, 13.8 and 16.9).
//!
//! Those of one battle are `sim`'s. Section 16.9 adds, after them, the two
//! benchmarks of the second milestone and `rr8-1`: "`mech-harness scenario
//! --list` names the new scenarios after those of the first milestone, in
//! this order: `ffa4-1`, `ffa4-3000`, `rr8-4000`, `rr8-1`". `rr8-1` "is
//! built by the harness and not by `sim`, because the pairs and the board
//! seeds are `session`'s and `protocol`'s".

use protocol::hash::{DIGEST_EVERY_TICKS, battle_digest, to_hex};
use protocol::{MatchId, Nonce};
use session::match_flow::{PairingHistory, create_board};
use sim::data::{layout, packs, rule_constants};
use sim::rules::{RoundOutcome, RoundResult, apply_plan, begin_round, new_match, round_result};
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleState, Fx, LayoutId, PlannedPack, RoundPlan, Slot, UnitId, Vec2, WallLayoutId};

/// The free-for-all benchmark of section 16.9.
const FFA4_3000: &str = "ffa4-3000";
/// The round-robin benchmark of section 16.9: four boards.
const RR8_4000: &str = "rr8-4000";
/// The golden round of a round robin (section 16.9).
const RR8_1: &str = "rr8-1";

/// Section 13.8: the benchmark scenarios run 900 ticks, but their golden
/// digests cover only the first 300 ticks of each.
const BENCHMARK_GOLDEN_TICKS: u32 = 300;

/// The scenarios whose golden run is cut at [`BENCHMARK_GOLDEN_TICKS`]:
/// those of section 9.3 and the two section 16.9 adds, which "join the
/// golden set for their first 300 ticks".
const BENCHMARK_SCENARIOS: [&str; 4] = ["duel-2000", "ffa-5000", FFA4_3000, RR8_4000];

/// Section 16.9: `rr8-1`'s "match ID is the 16 bytes of the text
/// `mgd/golden/rr8-1`".
const RR8_1_MATCH: MatchId = MatchId(*b"mgd/golden/rr8-1");

/// The names of every scenario, in the order `scenario --list` prints them
/// and the golden file holds them.
pub fn names() -> Vec<&'static str> {
    let mut names = scenario::names();
    names.extend([FFA4_3000, RR8_4000, RR8_1]);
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
        if last || state.tick.is_multiple_of(DIGEST_EVERY_TICKS) {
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
    let outcome = match result.outcome {
        RoundOutcome::Win => "win",
        RoundOutcome::Draw => "draw",
        RoundOutcome::Timeout => "timeout",
    };
    let winner = result
        .winner_team
        .map_or_else(|| "-".to_string(), |team| team.0.to_string());
    (outcome, winner)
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
