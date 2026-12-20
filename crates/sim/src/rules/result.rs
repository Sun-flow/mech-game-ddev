//! The round result and the end of the match (SPECS.md rules R8.16 and
//! R8.30).

use super::experience::record_experience;
use super::{MatchState, StatTotals};
use crate::data::{UnitKind, pack};
use crate::num::{Slot, TeamId};
use crate::state::{BattlePlayer, BattleState, Unit};

/// How a round ended (R8.16). The event log writes `win`, `draw` and
/// `timeout` (section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RoundOutcome {
    /// Exactly one team has a living unit: that team wins the round.
    Win,
    /// No team has a living unit: a draw, and nobody loses LP.
    Draw,
    /// The time ran out with two or more teams alive: a draw in which every
    /// player loses 1 LP for each living enemy unit.
    Timeout,
}

impl RoundOutcome {
    /// The outcome's fixed word: `win`, `draw` or `timeout`. The event log
    /// (section 13.2) and the `result` lines of `mech-harness` (section 13.5)
    /// write it; it is a fixed identifier, not player-facing text.
    pub fn name(self) -> &'static str {
        match self {
            RoundOutcome::Win => "win",
            RoundOutcome::Draw => "draw",
            RoundOutcome::Timeout => "timeout",
        }
    }
}

/// The life points one player loses in a round.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LpLoss {
    /// The player.
    pub slot: Slot,
    /// The life points lost; zero or positive.
    pub loss: i32,
}

/// R8.16: the result of a round, computed by every client from its own final
/// state.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RoundResult {
    /// How the round ended.
    pub outcome: RoundOutcome,
    /// The winning team, when the outcome is a win.
    pub winner_team: Option<TeamId>,
    /// What every player of the battle loses, in slot order, zero included.
    pub lp_losses: Vec<LpLoss>,
}

/// Where the match stands after a round or after a player is put out (R8.30).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MatchDecision {
    /// More than one team still has a player who is not out: the match goes
    /// on.
    Undecided,
    /// Exactly one team still has a player who is not out: it wins.
    Won(TeamId),
    /// No team has one: a draw with no winner.
    Draw,
}

/// R8.16: the round result of a battle that is over.
pub fn round_result(battle: &BattleState) -> RoundResult {
    match teams_with_a_living_unit(&battle.units).as_slice() {
        [] => RoundResult {
            outcome: RoundOutcome::Draw,
            winner_team: None,
            lp_losses: lp_losses(battle, |_| 0),
        },
        [winner] => {
            let survivors_value = living_units_value(&battle.units, *winner);
            RoundResult {
                outcome: RoundOutcome::Win,
                winner_team: Some(*winner),
                lp_losses: lp_losses(battle, |player| {
                    if player.team == *winner {
                        0
                    } else {
                        survivors_value
                    }
                }),
            }
        }
        _ => RoundResult {
            outcome: RoundOutcome::Timeout,
            winner_team: None,
            lp_losses: lp_losses(battle, |player| {
                living_enemy_units(&battle.units, player.team)
            }),
        },
    }
}

/// The teams that have a living unit, in ascending order, each once.
fn teams_with_a_living_unit(units: &[Unit]) -> Vec<TeamId> {
    let mut teams: Vec<TeamId> = units
        .iter()
        .filter(|unit| unit.alive)
        .map(|unit| unit.team)
        .collect();
    teams.sort_unstable();
    teams.dedup();
    teams
}

/// What every player of the battle loses, in the battle's order of players
/// (slot order), where `loss_of` gives one player's loss.
fn lp_losses(battle: &BattleState, loss_of: impl Fn(&BattlePlayer) -> i32) -> Vec<LpLoss> {
    battle
        .players
        .iter()
        .map(|player| LpLoss {
            slot: player.slot,
            loss: loss_of(player),
        })
        .collect()
}

/// R8.16: the summed unit values of the living units of `team`.
fn living_units_value(units: &[Unit], team: TeamId) -> i32 {
    let value = units
        .iter()
        .filter(|unit| unit.alive && unit.team == team)
        .map(unit_value)
        .fold(0, u32::saturating_add);
    i32::try_from(value).unwrap_or(i32::MAX)
}

/// R8.16: the unit value of a unit (section 12.2); one spawned by Scavenge
/// counts as Chaff. The round result sums it for the winner's living units,
/// and `session` for the points of a free-for-all (R16.3).
pub fn unit_value(unit: &Unit) -> u32 {
    let counted_as = if unit.id.is_spawned() {
        UnitKind::Chaff
    } else {
        unit.kind
    };
    pack(counted_as).unit_value
}

/// R8.16: how many living units are enemies of `team`.
fn living_enemy_units(units: &[Unit], team: TeamId) -> i32 {
    let enemies = units
        .iter()
        .filter(|unit| unit.alive && unit.team != team)
        .count();
    i32::try_from(enemies).unwrap_or(i32::MAX)
}

/// R8.16 and R8.30, for a round that counts (R7.12): subtracts the LP losses,
/// then puts out every player whose LP is 0 or less.
pub fn apply_round_result(state: &mut MatchState, result: &RoundResult) {
    for lost in &result.lp_losses {
        if let Some(player) = state.player_mut(lost.slot) {
            player.lp = player.lp.saturating_sub(lost.loss);
        }
    }
    for player in &mut state.players {
        if player.lp <= 0 {
            player.out = true;
        }
    }
}

/// R8.16, statistics (UN15), for a round that counts: each unit's damage
/// dealt, damage soaked and kills are added to its pack's totals for the
/// round and for the match. With them, each unit's experience goes into its
/// pack (R17.9).
pub fn record_statistics(state: &mut MatchState, battle: &BattleState) {
    for totals in &mut state.pack_totals {
        totals.last_round = StatTotals::default();
    }
    for unit in &battle.units {
        if let Some(totals) = state.pack_totals_mut(unit.pack_id) {
            add_unit_statistics(&mut totals.last_round, unit);
            add_unit_statistics(&mut totals.whole_match, unit);
        }
    }
    record_experience(state, battle);
}

/// Adds one unit's statistics of a battle to `totals`.
fn add_unit_statistics(totals: &mut StatTotals, unit: &Unit) {
    totals.damage_dealt = totals.damage_dealt.saturating_add(unit.damage_dealt);
    totals.damage_soaked = totals.damage_soaked.saturating_add(unit.damage_soaked);
    totals.kills = totals.kills.saturating_add(unit.kills);
}

/// R8.30: whether the match is decided.
pub fn match_decision(state: &MatchState) -> MatchDecision {
    let mut teams_still_in = state
        .players
        .iter()
        .filter(|player| !player.out)
        .map(|player| player.team);
    match teams_still_in.next() {
        None => MatchDecision::Draw,
        Some(team) if teams_still_in.all(|other| other == team) => MatchDecision::Won(team),
        Some(_) => MatchDecision::Undecided,
    }
}

/// R8.30: puts out a player who surrenders or forfeits, whatever their LP.
/// The caller then asks [`match_decision`].
pub fn put_out(state: &mut MatchState, slot: Slot) {
    if let Some(player) = state.player_mut(slot) {
        player.out = true;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        LpLoss, MatchDecision, RoundOutcome, RoundResult, apply_round_result, match_decision,
        put_out, record_statistics, round_result,
    };
    use crate::data::{LayoutId, Tech, UnitKind, WallLayoutId};
    use crate::num::{PackId, Slot, TeamId, UnitId};
    use crate::rules::match_state::test_support::{
        battle, plan, planned_pack, planned_tech, unit, units,
    };
    use crate::rules::{
        MatchState, OwnedTech, PackTotals, PlanError, PlanFault, StatTotals, apply_plan,
        army_value, begin_round, new_match, validate_plan,
    };
    use crate::state::Unit;
    use crate::testing::point;

    /// The tick at which a battle's time runs out (R8.15).
    const TIME_LIMIT: u32 = 2_700;

    fn open_duel() -> MatchState {
        new_match(LayoutId::Duel, WallLayoutId::NONE)
    }

    fn losses(per_slot: &[i32]) -> Vec<LpLoss> {
        per_slot
            .iter()
            .zip(0u8..)
            .map(|(&loss, slot)| LpLoss {
                slot: Slot(slot),
                loss,
            })
            .collect()
    }

    fn win(team: u8, per_slot: &[i32]) -> RoundResult {
        RoundResult {
            outcome: RoundOutcome::Win,
            winner_team: Some(TeamId(team)),
            lp_losses: losses(per_slot),
        }
    }

    fn timeout(per_slot: &[i32]) -> RoundResult {
        RoundResult {
            outcome: RoundOutcome::Timeout,
            winner_team: None,
            lp_losses: losses(per_slot),
        }
    }

    fn living(owner: u8, kind: UnitKind, first_counter: u32, count: u32) -> Vec<Unit> {
        units(owner, kind, first_counter, count, true)
    }

    fn dead(owner: u8, kind: UnitKind, first_counter: u32, count: u32) -> Vec<Unit> {
        units(owner, kind, first_counter, count, false)
    }

    fn lp(state: &MatchState) -> Vec<i32> {
        state.players.iter().map(|player| player.lp).collect()
    }

    fn out(state: &MatchState) -> Vec<bool> {
        state.players.iter().map(|player| player.out).collect()
    }

    // The round result (R8.16).

    #[test]
    fn example_15_round_damage() {
        // The winner has 2 Strikers and 5 Chaff alive: 2 x 66 + 5 x 5 = 157.
        let survivors = [
            living(0, UnitKind::Striker, 1, 2),
            dead(0, UnitKind::Striker, 3, 1),
            living(0, UnitKind::Chaff, 4, 5),
            dead(0, UnitKind::Chaff, 9, 13),
            dead(1, UnitKind::Sentinel, 1, 2),
        ]
        .concat();
        let result = round_result(&battle(900, &[0, 1], survivors));
        assert_eq!(result, win(0, &[0, 157]));

        // The loser goes from 3,000 to 2,843 LP.
        let mut state = open_duel();
        apply_round_result(&mut state, &result);
        assert_eq!(lp(&state), [3_000, 2_843]);
        assert_eq!(out(&state), [false, false]);
        assert_eq!(match_decision(&state), MatchDecision::Undecided);
    }

    #[test]
    fn r8_16_the_only_team_with_a_living_unit_wins_the_round() {
        // Player 1's Sniper (unit value 100) is the last unit standing.
        let survivors = [
            dead(0, UnitKind::Striker, 1, 3),
            living(1, UnitKind::Sniper, 1, 1),
        ]
        .concat();
        assert_eq!(
            round_result(&battle(450, &[0, 1], survivors)),
            win(1, &[100, 0])
        );
    }

    #[test]
    fn r8_16_a_win_at_the_time_limit_is_still_a_win() {
        let survivors = [
            dead(0, UnitKind::Striker, 1, 3),
            living(1, UnitKind::Sniper, 1, 1),
        ]
        .concat();
        assert_eq!(
            round_result(&battle(TIME_LIMIT, &[0, 1], survivors)),
            win(1, &[100, 0])
        );
    }

    #[test]
    fn r8_16_each_living_unit_of_the_winner_counts_its_unit_value() {
        // One unit of each kind, with the unit values of section 12.2:
        // 66 + 100 + 66 + 16 + 100 + 150 + 5 + 100 + 8 + 50 + 66 + 150 + 66 +
        // 100 + 100.
        let survivors: Vec<Unit> = UnitKind::ALL
            .into_iter()
            .zip(1u32..)
            .map(|(kind, counter)| unit(1, 1, counter, kind, true))
            .collect();
        assert_eq!(
            round_result(&battle(600, &[0, 1], survivors)),
            win(1, &[1_143, 0])
        );
    }

    #[test]
    fn r8_16_units_spawned_by_scavenge_count_as_chaff() {
        // A Striker (66) and two spawned Chaff (5 each).
        let mut survivors = living(0, UnitKind::Striker, 1, 1);
        survivors.extend(living(0, UnitKind::Chaff, 0x80_0001, 2));
        assert_eq!(
            round_result(&battle(600, &[0, 1], survivors.clone())),
            win(0, &[0, 76])
        );
        // A spawned unit counts as Chaff whatever its record says.
        survivors.push(unit(0, 0, 0x80_0003, UnitKind::Artillery, true));
        assert_eq!(
            round_result(&battle(600, &[0, 1], survivors)),
            win(0, &[0, 81])
        );
    }

    #[test]
    fn r8_16_no_team_alive_is_a_draw_and_nobody_loses_lp() {
        let nobody = [
            dead(0, UnitKind::Striker, 1, 3),
            dead(1, UnitKind::Chaff, 1, 18),
        ]
        .concat();
        let draw = RoundResult {
            outcome: RoundOutcome::Draw,
            winner_team: None,
            lp_losses: losses(&[0, 0]),
        };
        assert_eq!(round_result(&battle(700, &[0, 1], nobody)), draw);
        // A battle with no units at all ends the same way.
        assert_eq!(round_result(&battle(1, &[0, 1], Vec::new())), draw);

        let mut state = open_duel();
        apply_round_result(&mut state, &draw);
        assert_eq!(state, open_duel());
    }

    #[test]
    fn r8_16_the_outcome_follows_the_teams_alive_not_the_tick() {
        // Two teams alive before the time limit is still a timeout, and no
        // team alive at the time limit is still a draw.
        let both = [
            living(0, UnitKind::Sniper, 1, 1),
            living(1, UnitKind::Sniper, 1, 2),
        ]
        .concat();
        assert_eq!(
            round_result(&battle(TIME_LIMIT - 1, &[0, 1], both)),
            timeout(&[2, 1])
        );
        let nobody = [
            dead(0, UnitKind::Sniper, 1, 1),
            dead(1, UnitKind::Sniper, 1, 1),
        ]
        .concat();
        let result = round_result(&battle(TIME_LIMIT, &[0, 1], nobody));
        assert_eq!(result.outcome, RoundOutcome::Draw);
        assert_eq!(result.winner_team, None);
        assert_eq!(result.lp_losses, losses(&[0, 0]));
    }

    #[test]
    fn example_16_time_limit() {
        // At tick 2,700 player 0 has 4 living units and player 1 has 7: a
        // draw; player 0 loses 7 LP and player 1 loses 4.
        let survivors = [
            living(0, UnitKind::Sentinel, 1, 2),
            living(0, UnitKind::Artillery, 3, 2),
            living(1, UnitKind::Chaff, 1, 7),
            dead(1, UnitKind::Chaff, 8, 11),
        ]
        .concat();
        let result = round_result(&battle(TIME_LIMIT, &[0, 1], survivors));
        assert_eq!(result, timeout(&[7, 4]));

        let mut state = open_duel();
        apply_round_result(&mut state, &result);
        assert_eq!(lp(&state), [2_993, 2_996]);
        assert_eq!(match_decision(&state), MatchDecision::Undecided);
    }

    #[test]
    fn r8_16_a_win_by_one_of_three_teams_costs_every_other_team() {
        // Two Snipers of team 1 survive: 200 for each player of another team.
        let survivors = [
            dead(0, UnitKind::Striker, 1, 3),
            living(1, UnitKind::Sniper, 1, 2),
            dead(2, UnitKind::Striker, 1, 3),
        ]
        .concat();
        assert_eq!(
            round_result(&battle(800, &[0, 1, 2], survivors)),
            win(1, &[200, 0, 200])
        );
    }

    #[test]
    fn r8_16_the_winners_units_are_those_of_the_whole_team() {
        // R6.18: slots 0 and 1 share team 0. A Sniper (100) of slot 0 and a
        // Striker (66) of slot 1 survive; slot 2, alone on team 1, loses 166.
        let survivors = vec![
            unit(0, 0, 1, UnitKind::Sniper, true),
            unit(1, 0, 1, UnitKind::Striker, true),
            unit(2, 1, 1, UnitKind::Bruiser, false),
        ];
        assert_eq!(
            round_result(&battle(800, &[0, 0, 1], survivors)),
            win(0, &[0, 0, 166])
        );
    }

    #[test]
    fn r8_16_at_a_timeout_every_player_loses_1_lp_per_living_enemy_unit() {
        // Slots 0 and 1 are allies (team 0); slot 2 is team 1, slot 3 team 2.
        // Living units: 2, 3, 4 and 5; one dead unit each, which counts for
        // nothing. A unit's value plays no part: an Artillery counts 1.
        let mut survivors = Vec::new();
        for (slot, team, count) in [(0, 0, 2), (1, 0, 3), (2, 1, 4), (3, 2, 5)] {
            for counter in 1..=count {
                survivors.push(unit(slot, team, counter, UnitKind::Artillery, true));
            }
            survivors.push(unit(slot, team, 99, UnitKind::Chaff, false));
        }
        // Team 0 faces 4 + 5; slot 2 faces 2 + 3 + 5; slot 3 faces 2 + 3 + 4.
        assert_eq!(
            round_result(&battle(TIME_LIMIT, &[0, 0, 1, 2], survivors)),
            timeout(&[9, 9, 10, 9])
        );
    }

    // Applying the result, and the end of the match (R8.30).

    #[test]
    fn r8_30_a_new_match_is_undecided() {
        assert_eq!(match_decision(&open_duel()), MatchDecision::Undecided);
        assert_eq!(
            match_decision(&new_match(LayoutId::Test8, WallLayoutId::NONE)),
            MatchDecision::Undecided
        );
    }

    #[test]
    fn r8_30_a_player_at_exactly_0_lp_is_out_and_the_other_team_wins() {
        let mut state = open_duel();
        state.players[1].lp = 100;
        apply_round_result(&mut state, &win(0, &[0, 100]));
        assert_eq!(lp(&state), [3_000, 0]);
        assert_eq!(out(&state), [false, true]);
        assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(0)));
    }

    #[test]
    fn r8_30_a_player_with_1_lp_left_plays_on() {
        let mut state = open_duel();
        state.players[0].lp = 101;
        apply_round_result(&mut state, &win(1, &[100, 0]));
        assert_eq!(lp(&state), [1, 3_000]);
        assert_eq!(out(&state), [false, false]);
        assert_eq!(match_decision(&state), MatchDecision::Undecided);
    }

    #[test]
    fn r8_17_lp_may_go_below_0() {
        let mut state = open_duel();
        state.players[0].lp = 40;
        apply_round_result(&mut state, &win(1, &[943, 0]));
        assert_eq!(lp(&state), [-903, 3_000]);
        assert_eq!(out(&state), [true, false]);
        assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(1)));
    }

    #[test]
    fn example_17_both_players_out() {
        // Before the round player 0 has 5 LP and player 1 has 3. The round
        // times out with 6 units alive on each side: they end at -1 and -3.
        let mut state = open_duel();
        state.players[0].lp = 5;
        state.players[1].lp = 3;
        let survivors = [
            living(0, UnitKind::Chaff, 1, 6),
            living(1, UnitKind::Scout, 1, 6),
        ]
        .concat();
        let result = round_result(&battle(TIME_LIMIT, &[0, 1], survivors));
        assert_eq!(result, timeout(&[6, 6]));
        apply_round_result(&mut state, &result);
        assert_eq!(lp(&state), [-1, -3]);
        assert_eq!(out(&state), [true, true]);
        // The match is a draw.
        assert_eq!(match_decision(&state), MatchDecision::Draw);
    }

    #[test]
    fn r8_30_applying_a_result_changes_only_lp_and_who_is_out() {
        let mut state = open_duel();
        state.round = 4;
        state.players[0].gold = 350;
        state.players[1].lp = 10;
        let mut expected = state.clone();
        apply_round_result(&mut state, &timeout(&[7, 12]));
        expected.players[0].lp = 2_993;
        expected.players[1].lp = -2;
        expected.players[1].out = true;
        assert_eq!(state, expected);
    }

    #[test]
    fn r8_30_a_player_who_surrenders_is_out_whatever_their_lp() {
        let mut state = open_duel();
        put_out(&mut state, Slot(0));
        assert_eq!(lp(&state), [3_000, 3_000]);
        assert_eq!(out(&state), [true, false]);
        // In a duel the other player wins.
        assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(1)));

        let mut state = open_duel();
        put_out(&mut state, Slot(1));
        assert_eq!(out(&state), [false, true]);
        assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(0)));
    }

    #[test]
    fn r8_30_a_player_who_was_put_out_stays_out_after_later_rounds() {
        // Slot 3 surrenders with all their LP. A later round that costs them
        // nothing does not bring them back.
        let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        put_out(&mut state, Slot(3));
        apply_round_result(&mut state, &timeout(&[1, 1, 1, 0, 1, 1, 1, 1]));
        assert_eq!(
            lp(&state),
            [2_999, 2_999, 2_999, 3_000, 2_999, 2_999, 2_999, 2_999]
        );
        assert_eq!(
            out(&state),
            [false, false, false, true, false, false, false, false]
        );
        assert_eq!(match_decision(&state), MatchDecision::Undecided);
    }

    #[test]
    fn r8_30_when_every_player_forfeits_the_match_is_a_draw() {
        // R7.11: both plans of a duel were invalid.
        let mut state = open_duel();
        put_out(&mut state, Slot(0));
        put_out(&mut state, Slot(1));
        assert_eq!(match_decision(&state), MatchDecision::Draw);
    }

    #[test]
    fn r8_30_putting_out_a_slot_without_a_player_changes_nothing() {
        let mut state = open_duel();
        put_out(&mut state, Slot(2));
        put_out(&mut state, Slot(255));
        assert_eq!(state, open_duel());
    }

    #[test]
    fn r8_30_the_match_goes_on_while_two_teams_have_a_player() {
        let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        for slot in [0, 1, 2, 4, 5, 7] {
            put_out(&mut state, Slot(slot));
            assert_eq!(match_decision(&state), MatchDecision::Undecided);
        }
        // Slots 3 and 6 are left; then slot 6 alone.
        put_out(&mut state, Slot(3));
        assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(6)));
    }

    #[test]
    fn r8_30_a_team_is_in_the_match_while_one_of_its_players_is() {
        // Teams of two, made by hand: slots 0 and 1 are team 0, slots 2 and
        // 3 are team 1.
        let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        state.players.truncate(4);
        for (player, team) in state.players.iter_mut().zip([0, 0, 1, 1]) {
            player.team = TeamId(team);
        }
        put_out(&mut state, Slot(0));
        put_out(&mut state, Slot(2));
        assert_eq!(match_decision(&state), MatchDecision::Undecided);
        put_out(&mut state, Slot(3));
        assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(0)));
    }

    #[test]
    fn r8_30_a_result_names_players_by_slot() {
        // TC9: the loss of slot 1 reaches slot 1 wherever it stands in the
        // list, and a slot without a player is passed over.
        let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        state.players.remove(0);
        let result = RoundResult {
            outcome: RoundOutcome::Timeout,
            winner_team: None,
            lp_losses: vec![
                LpLoss {
                    slot: Slot(0),
                    loss: 500,
                },
                LpLoss {
                    slot: Slot(1),
                    loss: 7,
                },
            ],
        };
        apply_round_result(&mut state, &result);
        assert_eq!(
            lp(&state),
            [2_993, 3_000, 3_000, 3_000, 3_000, 3_000, 3_000]
        );
    }

    #[test]
    fn r8_30_a_player_at_0_lp_is_put_out_even_if_the_result_does_not_name_them() {
        let mut state = open_duel();
        state.players[1].lp = 0;
        let result = RoundResult {
            outcome: RoundOutcome::Draw,
            winner_team: None,
            lp_losses: losses(&[0]),
        };
        apply_round_result(&mut state, &result);
        assert_eq!(out(&state), [false, true]);
        assert_eq!(match_decision(&state), MatchDecision::Won(TeamId(0)));
    }

    // Statistics (UN15).

    fn totals(damage_dealt: i64, damage_soaked: i64, kills: u32) -> StatTotals {
        StatTotals {
            damage_dealt,
            damage_soaked,
            kills,
        }
    }

    fn fighter(owner: u8, counter: u32, pack: u32, alive: bool, stats: StatTotals) -> Unit {
        Unit {
            pack_id: PackId(pack),
            damage_dealt: stats.damage_dealt,
            damage_soaked: stats.damage_soaked,
            kills: stats.kills,
            ..unit(owner, owner, counter, UnitKind::Striker, alive)
        }
    }

    /// Player 1's pack: R6.20, the ID of its first unit.
    const THEIR_PACK: u32 = 0x0100_0001;

    #[test]
    fn un15_unit_statistics_are_added_to_the_packs_round_and_match_totals() {
        let mut state = open_duel();
        state.pack_totals = vec![
            PackTotals {
                pack: PackId(1),
                last_round: StatTotals::default(),
                whole_match: StatTotals::default(),
            },
            PackTotals {
                pack: PackId(THEIR_PACK),
                last_round: StatTotals::default(),
                whole_match: StatTotals::default(),
            },
        ];
        // Round 1: a dead unit's statistics count like a living one's.
        let first = battle(
            500,
            &[0, 1],
            vec![
                fighter(0, 1, 1, true, totals(1_000, 200, 2)),
                fighter(0, 2, 1, false, totals(500, 700, 1)),
                fighter(0, 3, 1, true, totals(0, 0, 0)),
                fighter(1, 1, THEIR_PACK, false, totals(900, 0, 1)),
            ],
        );
        record_statistics(&mut state, &first);
        assert_eq!(
            state.pack_totals,
            vec![
                PackTotals {
                    pack: PackId(1),
                    last_round: totals(1_500, 900, 3),
                    whole_match: totals(1_500, 900, 3),
                },
                PackTotals {
                    pack: PackId(THEIR_PACK),
                    last_round: totals(900, 0, 1),
                    whole_match: totals(900, 0, 1),
                },
            ]
        );

        // Round 2: the round totals start again, the match totals grow.
        let second = battle(
            500,
            &[0, 1],
            vec![
                fighter(0, 1, 1, true, totals(100, 50, 0)),
                fighter(0, 2, 1, true, totals(0, 0, 0)),
                fighter(0, 3, 1, true, totals(0, 0, 0)),
                fighter(1, 1, THEIR_PACK, false, totals(0, 150, 0)),
            ],
        );
        record_statistics(&mut state, &second);
        assert_eq!(
            state.pack_totals,
            vec![
                PackTotals {
                    pack: PackId(1),
                    last_round: totals(100, 50, 0),
                    whole_match: totals(1_600, 950, 3),
                },
                PackTotals {
                    pack: PackId(THEIR_PACK),
                    last_round: totals(0, 150, 0),
                    whole_match: totals(900, 150, 1),
                },
            ]
        );
    }

    #[test]
    fn un15_spawned_units_count_towards_the_pack_of_the_chaff_that_spawned_them() {
        // The Chaff pack is pack 4; the unit it spawned carries that pack ID.
        let mut state = open_duel();
        let chaff = Unit {
            kind: UnitKind::Chaff,
            ..fighter(0, 4, 4, true, totals(300, 10, 1))
        };
        let spawned = Unit {
            kind: UnitKind::Chaff,
            ..fighter(0, 0x80_0001, 4, true, totals(60, 30, 2))
        };
        assert_eq!(spawned.id, UnitId(0x0080_0001));
        record_statistics(&mut state, &battle(500, &[0, 1], vec![chaff, spawned]));
        assert_eq!(
            state.pack_totals,
            vec![PackTotals {
                pack: PackId(4),
                last_round: totals(360, 40, 3),
                whole_match: totals(360, 40, 3),
            }]
        );
    }

    #[test]
    fn un15_totals_at_the_top_of_their_range_stay_there() {
        let mut state = open_duel();
        let most = totals(i64::MAX, i64::MAX, u32::MAX);
        let fight = battle(500, &[0, 1], vec![fighter(0, 1, 1, true, most)]);
        record_statistics(&mut state, &fight);
        record_statistics(&mut state, &fight);
        assert_eq!(
            state.pack_totals,
            vec![PackTotals {
                pack: PackId(1),
                last_round: most,
                whole_match: most,
            }]
        );
    }

    #[test]
    fn un15_pack_totals_stay_in_ascending_pack_id_order() {
        // A state made by hand with no totals yet: each pack met in the
        // battle gets its entry at its place.
        let mut state = open_duel();
        state.pack_totals = vec![PackTotals {
            pack: PackId(4),
            last_round: totals(9, 9, 9),
            whole_match: totals(20, 20, 20),
        }];
        let fighters = vec![
            fighter(0, 1, 1, true, totals(1, 2, 3)),
            fighter(0, 7, 7, true, totals(4, 5, 6)),
            fighter(1, 1, THEIR_PACK, true, totals(7, 8, 9)),
        ];
        record_statistics(&mut state, &battle(500, &[0, 1], fighters));
        assert_eq!(
            state.pack_totals,
            vec![
                PackTotals {
                    pack: PackId(1),
                    last_round: totals(1, 2, 3),
                    whole_match: totals(1, 2, 3),
                },
                // No unit of pack 4 in this battle: its round totals are
                // zero and its match totals stay.
                PackTotals {
                    pack: PackId(4),
                    last_round: StatTotals::default(),
                    whole_match: totals(20, 20, 20),
                },
                PackTotals {
                    pack: PackId(7),
                    last_round: totals(4, 5, 6),
                    whole_match: totals(4, 5, 6),
                },
                PackTotals {
                    pack: PackId(THEIR_PACK),
                    last_round: totals(7, 8, 9),
                    whole_match: totals(7, 8, 9),
                },
            ]
        );
    }

    #[test]
    fn un15_recording_statistics_changes_only_the_pack_totals() {
        let mut state = open_duel();
        let fighters = vec![fighter(0, 1, 1, true, totals(1, 2, 3))];
        record_statistics(&mut state, &battle(500, &[0, 1], fighters));
        state.pack_totals.clear();
        assert_eq!(state, open_duel());
    }

    // A whole match (section 12.8).

    #[test]
    fn example_19_a_match_ledger() {
        let gold = |state: &MatchState| [state.players[0].gold, state.players[1].gold];
        // The ledger is worked with the Starting gold setting at 0.
        let rules = crate::rules::MatchRules {
            starting_gold: 0,
            ..crate::rules::MatchRules::standard()
        };
        let mut state = crate::rules::new_match_with(LayoutId::Duel, WallLayoutId::NONE, rules);
        assert_eq!(gold(&state), [0, 0]);
        assert_eq!(lp(&state), [3_000, 3_000]);

        // Round 1: 200 gold. Player 0 buys Strikers (200); player 1 buys
        // Chaff (100) and Scouts (100).
        begin_round(&mut state);
        assert_eq!(gold(&state), [200, 200]);
        let strikers = planned_pack(UnitKind::Striker, 0, 1, point(400, 480));
        assert_eq!(
            apply_plan(&mut state, Slot(0), &plan(&[strikers], &[])),
            Ok(0)
        );
        let chaff = planned_pack(UnitKind::Chaff, 1, 1, point(1_000, 100));
        let scouts = planned_pack(UnitKind::Scout, 1, 19, point(1_000, 200));
        assert_eq!(
            apply_plan(&mut state, Slot(1), &plan(&[chaff, scouts], &[])),
            Ok(0)
        );
        assert_eq!(gold(&state), [0, 0]);
        // Player 0 wins with 2 Strikers alive: 2 x 66 = 132.
        let survivors = [
            living(0, UnitKind::Striker, 1, 2),
            dead(0, UnitKind::Striker, 3, 1),
            dead(1, UnitKind::Chaff, 1, 18),
            dead(1, UnitKind::Scout, 19, 6),
        ]
        .concat();
        let result = round_result(&battle(1_200, &[0, 1], survivors));
        assert_eq!(result, win(0, &[0, 132]));
        apply_round_result(&mut state, &result);
        assert_eq!(lp(&state), [3_000, 2_868]);
        assert_eq!(match_decision(&state), MatchDecision::Undecided);

        // Round 2: 400 gold. Player 0 buys Sentinels (200) and Range for
        // Striker, the first Striker tech (200); player 1 buys Artillery
        // (300) and keeps 100.
        begin_round(&mut state);
        assert_eq!(gold(&state), [400, 400]);
        let sentinels = planned_pack(UnitKind::Sentinel, 0, 4, point(400, 300));
        let range = planned_tech(UnitKind::Striker, Tech::RangeBoost);
        assert_eq!(
            apply_plan(&mut state, Slot(0), &plan(&[sentinels], &[range])),
            Ok(0)
        );
        let artillery = planned_pack(UnitKind::Artillery, 1, 25, point(1_000, 300));
        assert_eq!(
            apply_plan(&mut state, Slot(1), &plan(&[artillery], &[])),
            Ok(100)
        );
        assert_eq!(gold(&state), [0, 100]);
        // Player 1 wins with 2 Artillery, 10 Chaff and 3 Scouts alive:
        // 300 + 50 + 48 = 398.
        let survivors = [
            dead(0, UnitKind::Striker, 1, 3),
            dead(0, UnitKind::Sentinel, 4, 2),
            living(1, UnitKind::Chaff, 1, 10),
            dead(1, UnitKind::Chaff, 11, 8),
            living(1, UnitKind::Scout, 19, 3),
            dead(1, UnitKind::Scout, 22, 3),
            living(1, UnitKind::Artillery, 25, 2),
        ]
        .concat();
        let result = round_result(&battle(1_500, &[0, 1], survivors));
        assert_eq!(result, win(1, &[398, 0]));
        apply_round_result(&mut state, &result);
        assert_eq!(lp(&state), [2_602, 2_868]);
        assert_eq!(match_decision(&state), MatchDecision::Undecided);

        // Round 3: 600 gold. Player 0 buys Rangers (200) and Armour for
        // Striker, the second Striker tech (400). Player 1 buys Shields
        // (300), Dragoons (200) and a Sniper (100), the limit of 3 packs:
        // 100 + 600 - 600 = 100.
        begin_round(&mut state);
        assert_eq!(gold(&state), [600, 700]);
        let rangers = planned_pack(UnitKind::Ranger, 0, 6, point(400, 600));
        let armour = planned_tech(UnitKind::Striker, Tech::ArmourBoost);
        assert_eq!(
            apply_plan(&mut state, Slot(0), &plan(&[rangers], &[armour])),
            Ok(0)
        );
        let shields = planned_pack(UnitKind::Shield, 1, 27, point(1_000, 400));
        let dragoons = planned_pack(UnitKind::Dragoon, 1, 29, point(1_000, 500));
        let sniper = planned_pack(UnitKind::Sniper, 1, 33, point(1_000, 600));
        let fourth = planned_pack(UnitKind::Sniper, 1, 34, point(1_000, 700));
        assert_eq!(
            validate_plan(
                &state,
                Slot(1),
                &plan(&[shields, dragoons, sniper, fourth], &[])
            ),
            Err(PlanError {
                fault: PlanFault::PackCount,
                index: None,
            })
        );
        assert_eq!(
            apply_plan(
                &mut state,
                Slot(1),
                &plan(&[shields, dragoons, sniper], &[])
            ),
            Ok(100)
        );
        assert_eq!(gold(&state), [0, 100]);
        // Time runs out with 5 units of player 0 and 9 of player 1 alive: a
        // draw; player 0 loses 9, player 1 loses 5.
        let survivors = [
            living(0, UnitKind::Striker, 1, 3),
            living(0, UnitKind::Sentinel, 4, 2),
            dead(0, UnitKind::Ranger, 6, 3),
            dead(1, UnitKind::Chaff, 1, 18),
            dead(1, UnitKind::Scout, 19, 6),
            living(1, UnitKind::Artillery, 25, 2),
            living(1, UnitKind::Shield, 27, 2),
            living(1, UnitKind::Dragoon, 29, 4),
            living(1, UnitKind::Sniper, 33, 1),
        ]
        .concat();
        let result = round_result(&battle(TIME_LIMIT, &[0, 1], survivors));
        assert_eq!(result, timeout(&[9, 5]));
        apply_round_result(&mut state, &result);
        assert_eq!(lp(&state), [2_593, 2_863]);
        assert_eq!(match_decision(&state), MatchDecision::Undecided);

        // After round 3 the army values are 600 and 1,100, and every pack
        // is still placed for round 4.
        assert_eq!(state.round, 3);
        assert_eq!(army_value(&state.players[0]), 600);
        assert_eq!(army_value(&state.players[1]), 1_100);
        assert_eq!(state.players[0].packs.len(), 3);
        assert_eq!(state.players[1].packs.len(), 6);
        assert_eq!(
            state.players[0].techs,
            vec![
                OwnedTech {
                    kind: UnitKind::Striker,
                    tech: Tech::RangeBoost,
                },
                OwnedTech {
                    kind: UnitKind::Striker,
                    tech: Tech::ArmourBoost,
                },
            ]
        );
        assert_eq!(state.players[0].next_unit_counter, 9);
        assert_eq!(state.players[1].next_unit_counter, 34);
    }
}
