//! The free-for-all in the match flow (SPECS.md section 16.2, rule R16.3,
//! and acceptance criterion AC74): four sessions on the in-memory transport,
//! through the public interface.
//!
//! Points are worked by hand here, from the unit values of section 12.2 as
//! this file writes them down, and from each client's own final state of a
//! battle; the costs of the scripted plans are those of section 12.2 too,
//! and the gold that of R8.20. Nothing expected is read from the session's
//! points or from the data tables of `sim`.

mod api {
    pub use session::*;
}
mod support;

use net::DelayModel;
use protocol::event::{EventKind, MatchEndReason, PhaseName};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use protocol::message::SeatKind;
use session::view::{Confirmation, MatchEnd, PhaseView};
use session::{Command, SessionConfig};
use sim::{BattleState, LayoutId, Slot, TeamId, UnitKind};

use support::{FRAME_MS, Table, VERSION, fixed_delay};

/// Section 12.4: "Points that win a free-for-all: 3,000".
const WINNING_POINTS: u32 = 3_000;

/// Section 12.2, the column "Unit value": cost / size, rounded down.
fn unit_value(kind: UnitKind) -> u32 {
    match kind {
        UnitKind::Chaff => 5,
        UnitKind::Skirmisher => 8,
        UnitKind::Scout => 16,
        UnitKind::Sniper
        | UnitKind::Bruiser
        | UnitKind::Sentinel
        | UnitKind::Echo
        | UnitKind::Seeder => 100,
        UnitKind::Striker | UnitKind::Ranger | UnitKind::Berserker | UnitKind::Interceptor => 66,
        UnitKind::Dragoon => 50,
        UnitKind::Artillery | UnitKind::Shield => 150,
        UnitKind::Summoner => 300,
        // Section 12.4: a Thrall, which has no pack, counts 15 (R21.13).
        UnitKind::Thrall => 15,
    }
}

/// Section 12.2, the column "Cost".
fn cost(kind: UnitKind) -> u32 {
    match kind {
        UnitKind::Chaff | UnitKind::Skirmisher | UnitKind::Scout | UnitKind::Sniper => 100,
        UnitKind::Artillery | UnitKind::Shield | UnitKind::Summoner => 300,
        _ => 200,
    }
}

/// R16.3 by hand: what each of the four players gains from a battle that
/// ended in `battle`: "the sum of the unit values (section 12.2) of their
/// own units alive in the final state, units spawned by Scavenge counting
/// as Chaff".
fn gains_by_hand(battle: &BattleState) -> [u32; 4] {
    let mut gains = [0; 4];
    for unit in battle.units.iter().filter(|unit| unit.alive) {
        let value = if unit.id.is_spawned() {
            5
        } else {
            unit_value(unit.kind)
        };
        gains[usize::from(unit.owner.0)] += value;
    }
    gains
}

/// R16.11 by hand, for a free-for-all: "by points at the end, most first";
/// "equal points share a place"; a player's place is 1 plus the number of
/// players with more points. With `winner`, that player is "always alone in
/// first place". As (player, place) pairs in place order, players who share
/// a place in slot order.
fn placings_by_hand(points: [u32; 4], winner: Option<u8>) -> Vec<(u8, u8)> {
    let mut placed: Vec<(u8, u8)> = (0..4u8)
        .map(|player| {
            if winner == Some(player) {
                return (player, 1);
            }
            let own = points[usize::from(player)];
            let above = (0..4u8)
                .filter(|other| *other != player)
                .filter(|other| winner == Some(*other) || points[usize::from(*other)] > own)
                .count();
            (player, above as u8 + 1)
        })
        .collect();
    placed.sort_by_key(|(player, place)| (*place, *player));
    placed
}

/// A table whose four clients are in a free-for-all that just started:
/// client 0 hosts, chooses the layout, and three more join, each client in
/// the slot of its number.
fn free_for_all_with(seed: u64, delay: DelayModel, configs: [SessionConfig; 4]) -> Table {
    let mut table = Table::new(seed);
    table.network.set_delay(delay);
    let mut configs = configs.into_iter();
    let host = table.add_with(configs.next().expect("four configs"));
    let invite = table.host(host, "Player 1");
    table.ok(host, Command::SetLayout(LayoutId::Ffa4));
    for (n, config) in (2..).zip(configs) {
        let client = table.add_with(config);
        table.join(client, &invite, &format!("Player {n}"));
    }
    for client in 0..4 {
        let slot = table.lobby(client).map(|(slot, _)| slot);
        assert_eq!(slot, Some(Slot(client as u8)));
    }
    table.start();
    for client in 0..4 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        table.in_match(client, |view| {
            assert_eq!(view.state.layout, LayoutId::Ffa4);
            // R16.3: "Every player starts with 0 points."
            assert!(view.players.iter().all(|player| player.points == 0));
        });
    }
    table
}

/// [`free_for_all_with`] on four honest clients.
fn free_for_all(seed: u64, delay: DelayModel) -> Table {
    free_for_all_with(seed, delay, std::array::from_fn(|_| support::config()))
}

/// Every player's points, in slot order, as `client` shows them.
fn points_on(table: &Table, client: usize) -> Vec<u32> {
    table.in_match(client, |view| {
        view.players.iter().map(|player| player.points).collect()
    })
}

/// The points of the Result screen of `client`: (before, after) in slot
/// order.
fn result_points_on(table: &Table, client: usize) -> Vec<(u32, u32)> {
    table.in_match(client, |view| match &view.phase {
        PhaseView::Result(result) => result
            .points
            .expect("a free-for-all shows points")
            .iter()
            .map(|change| (change.before, change.after))
            .collect(),
        other => panic!("client {client} is not on the Result screen: {other:?}"),
    })
}

/// What each player gains from the battle on the Result screen of `client`,
/// by hand from that client's own final state.
fn gains_on(table: &Table, client: usize) -> [u32; 4] {
    table.in_match(client, |view| match &view.phase {
        PhaseView::Result(result) => gains_by_hand(result.battle),
        other => panic!("client {client} is not on the Result screen: {other:?}"),
    })
}

/// The slots of the players who are out, as `client` holds them.
fn out_on(table: &Table, client: usize) -> Vec<u8> {
    table.in_match(client, |view| {
        view.state
            .players
            .iter()
            .filter(|player| player.out)
            .map(|player| player.slot.0)
            .collect()
    })
}

/// The `points` of every `round_result` the client wrote, in order, each as
/// (before, after) in slot order.
fn logged_points(table: &Table, client: usize) -> Vec<Vec<(u32, u32)>> {
    table.clients[client]
        .events
        .iter()
        .filter_map(|event| match &event.kind {
            EventKind::RoundResult { points, lp, .. } => {
                // Section 16.9: "Its `lp` list is empty there."
                assert!(lp.is_empty(), "client {client}");
                let points = points.as_ref().expect("points in a free-for-all");
                assert!(
                    points
                        .iter()
                        .zip(0..)
                        .all(|(change, slot)| change.player == Slot(slot)),
                    "one item per player, in slot order"
                );
                Some(points.iter().map(|c| (c.before, c.after)).collect())
            }
            _ => None,
        })
        .collect()
}

/// What `match_ended` on `client` says: outcome, winner, reason, rounds and
/// the placings as (player, place) pairs.
fn match_ended_on(
    table: &Table,
    client: usize,
) -> (
    MatchOutcome,
    Option<TeamId>,
    MatchEndReason,
    u32,
    Vec<(u8, u8)>,
) {
    table.clients[client]
        .events
        .iter()
        .find_map(|event| match &event.kind {
            EventKind::MatchEnded {
                outcome,
                winner_team,
                reason,
                rounds,
                placings,
            } => Some((
                *outcome,
                *winner_team,
                *reason,
                *rounds,
                placings.iter().map(|p| (p.player.0, p.place)).collect(),
            )),
            _ => None,
        })
        .unwrap_or_else(|| panic!("client {client} wrote no match_ended"))
}

// ---------------------------------------------------------------------------
// AC74.
// ---------------------------------------------------------------------------

/// What each player wants to buy, in this order, again and again. No list
/// holds Dragoons, whose pack is wider than the spots below are apart.
const WISHES: [&[UnitKind]; 4] = [
    &[
        UnitKind::Striker,
        UnitKind::Berserker,
        UnitKind::Striker,
        UnitKind::Bruiser,
        UnitKind::Interceptor,
    ],
    &[
        UnitKind::Sniper,
        UnitKind::Skirmisher,
        UnitKind::Scout,
        UnitKind::Chaff,
    ],
    &[UnitKind::Scout, UnitKind::Striker],
    &[UnitKind::Berserker, UnitKind::Scout],
];

/// The first round each player buys in, and the most packs they buy in a
/// round (never more than the 3 of R8.22). Slot 1 alone buys in round 1, so
/// that its points are known without a battle being fought; slot 0 then
/// outgrows it, and slots 2 and 3 come in late. A battle costs four clients
/// its every tick, so the script keeps the battles of four armies few.
const FIRST_ROUND: [u32; 4] = [2, 1, 4, 4];
const MOST_PACKS: [usize; 4] = [3, 2, 1, 1];

/// The scripted plans of one player: their gold by hand (R8.20: "200 x n
/// gold" at the start of round n, added to what they kept), how far down
/// their wish list they are, and how many packs they have placed.
#[derive(Clone, Copy, Default)]
struct Script {
    gold: u32,
    wished: usize,
    placed: i32,
}

impl Script {
    /// The plan of `round` for the player in `slot`: the next wishes, while
    /// the gold lasts, each with its spot: how far across and down it
    /// stands from the corner of the deploy zone. The spots are 140 apart
    /// across and 45 apart down: more than any pack bought here is wide or
    /// high (section 12.2), and inside every zone of `ffa-4`, whose short
    /// side is 420 (section 16.1).
    fn plan(&mut self, slot: usize, round: u32) -> Vec<(UnitKind, i32, i32)> {
        self.gold += 200 * round;
        let mut packs = Vec::new();
        if round < FIRST_ROUND[slot] {
            return packs;
        }
        let wishes = WISHES[slot];
        while packs.len() < MOST_PACKS[slot] {
            let kind = wishes[self.wished % wishes.len()];
            if cost(kind) > self.gold {
                break;
            }
            self.gold -= cost(kind);
            self.wished += 1;
            let (column, row) = (self.placed % 3, self.placed / 3);
            assert!(row < 9, "the script has no spot left");
            packs.push((kind, 70 + 140 * column, 25 + 45 * row));
            self.placed += 1;
        }
        packs
    }
}

/// The client buys a pack of `kind` and puts it `dx` and `dy` in from the
/// corner of its deploy zone that touches a neighbour's: slots 0 and 1 meet
/// at (420, 1,500), slots 2 and 3 at (1,500, 420) (section 16.1). Armies
/// that start beside each other make short battles.
fn buy_at_the_shared_corner(table: &mut Table, client: usize, kind: UnitKind, dx: i32, dy: i32) {
    match client {
        0 | 3 => table.buy(client, kind, dx, dy),
        _ => table.buy_far(client, kind, dx, dy),
    }
}

/// AC74: "Four simulated clients on the in-memory transport play a
/// free-for-all with scripted plans until a player reaches 3,000 points:
/// every round is verified on every client, the points after each round
/// are those of R16.3 worked by hand, and the match ends in the round the
/// first player reaches 3,000."
#[test]
fn ac74_four_clients_play_a_free_for_all_until_a_player_reaches_3000_points() {
    let mut table = free_for_all(0x74, fixed_delay(40));
    let mut scripts = [Script::default(); 4];
    let mut points = [0u32; 4];
    let mut history: Vec<Vec<(u32, u32)>> = Vec::new();
    let mut fought_by_several = 0;
    let mut rounds = 0;

    while points.iter().all(|points| *points < WINNING_POINTS) {
        rounds += 1;
        assert!(rounds <= 9, "nobody reached 3,000 points in 9 rounds");
        for (client, script) in scripts.iter_mut().enumerate() {
            assert_eq!(
                table.phase(client),
                Some(PhaseName::Build),
                "round {rounds}"
            );
            assert_eq!(table.in_match(client, |view| view.state.round), rounds);
            for (kind, dx, dy) in script.plan(client, rounds) {
                buy_at_the_shared_corner(&mut table, client, kind, dx, dy);
            }
        }
        table.lock_in_all();
        table.until_results_final(400_000);

        // Every client fought the same battle to the same end, and works
        // the same points out of it.
        let gains = gains_on(&table, 0);
        let before = points;
        for (points, gain) in points.iter_mut().zip(gains) {
            *points += gain;
        }
        let expected: Vec<(u32, u32)> = before.into_iter().zip(points).collect();
        for client in 0..4 {
            assert_eq!(
                table.result(client).map(|(confirmation, _)| confirmation),
                Some(Confirmation::Verified),
                "round {rounds}, client {client}"
            );
            assert_eq!(table.battle_of(client), Some((rounds, 0)));
            assert_eq!(
                gains_on(&table, client),
                gains,
                "round {rounds}, client {client}"
            );
            assert_eq!(
                result_points_on(&table, client),
                expected,
                "round {rounds}, client {client}"
            );
            assert_eq!(
                points_on(&table, client),
                points,
                "round {rounds}, client {client}"
            );
            // R16.3: "nobody goes out except by surrendering or forfeiting".
            assert!(out_on(&table, client).is_empty());
        }
        if rounds == 1 {
            // Slot 1 alone has units, a Sniper and a pack of Skirmishers,
            // and every one is alive: 100 + 12 x 8 = 196.
            assert_eq!(points, [0, 196, 0, 0]);
        }
        let teams_fielded = table.in_match(0, |view| match &view.phase {
            PhaseView::Result(result) => (0..4u8)
                .filter(|slot| result.battle.units.iter().any(|unit| unit.owner.0 == *slot))
                .count(),
            other => panic!("not on the Result screen: {other:?}"),
        });
        if teams_fielded > 1 {
            fought_by_several += 1;
        }
        history.push(expected);

        table.continue_all();
        let decided = points.iter().any(|points| *points >= WINNING_POINTS);
        for client in 0..4 {
            // "The match ends in the round the first player reaches 3,000",
            // and not before.
            assert_eq!(
                table.end(client).is_some(),
                decided,
                "round {rounds}, client {client}, points {points:?}"
            );
        }
    }
    assert!(rounds > 1 && fought_by_several > 0, "no battle was fought");

    // R16.3: "the player with the most points wins the match; if two or
    // more share the most, the match is a draw with no winner."
    let most = points.into_iter().max().expect("four players");
    let leaders: Vec<u8> = (0..4u8)
        .filter(|slot| points[usize::from(*slot)] == most)
        .collect();
    let winner = match leaders.as_slice() {
        [winner] => Some(*winner),
        _ => None,
    };
    let outcome = if winner.is_some() {
        MatchOutcome::Won
    } else {
        MatchOutcome::Draw
    };
    let placings = placings_by_hand(points, winner);
    for client in 0..4 {
        assert_eq!(
            table.end(client),
            Some(MatchEnd {
                outcome,
                winner_team: winner.map(TeamId),
                reason: FileEndReason::LifePoints,
                out_slot: None,
                out_reason: OutReason::None,
                round: rounds,
            }),
            "client {client}"
        );
        // "Every round is verified on every client."
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::Verified; rounds as usize],
            "client {client}"
        );
        // "The points after each round are those of R16.3 worked by hand":
        // in the log too (section 16.9).
        assert_eq!(logged_points(&table, client), history, "client {client}");
        assert_eq!(points_on(&table, client), points);
        assert_eq!(
            match_ended_on(&table, client),
            (
                outcome,
                winner.map(TeamId),
                MatchEndReason::Lp,
                rounds,
                placings.clone()
            ),
            "client {client}"
        );
        let file = table.clients[client].files.last().expect("a match file");
        assert_eq!(file.outcome, outcome);
        assert_eq!(file.winner_team, winner.unwrap_or(255));
        assert_eq!(file.rounds.len(), rounds as usize);
        let in_file: Vec<(u8, u8)> = file.placings.iter().map(|p| (p.player, p.place)).collect();
        assert_eq!(in_file, placings);
        // No life points were used, and nobody went out.
        table.in_match(client, |view| {
            assert!(view.state.players.iter().all(|player| player.lp == 3_000));
        });
        assert!(out_on(&table, client).is_empty());
        let names = table.clients[client].event_names();
        assert!(!names.contains(&"mismatch"));
        assert!(!names.contains(&"forfeit"));
    }
}

// ---------------------------------------------------------------------------
// Surrender, forfeit and a round that does not count, between four clients.
// ---------------------------------------------------------------------------

/// Plays one round in which only `buyer` buys, one pack of `kind`, to the
/// Result screens with their status final. With nobody to fight, every unit
/// of the pack is alive at the end.
fn round_with_one_army(table: &mut Table, buyer: usize, kind: UnitKind, row: i32) {
    table.buy(buyer, kind, 100, 40 + 50 * row);
    table.lock_in_all();
    table.until_results_final(400_000);
}

/// R16.3: "A player who surrenders or forfeits is out at once and keeps
/// their points; when one player is left in the match, that player wins."
/// R16.11: placed "by points at the end, most first, whoever was out ...
/// except that the winner is always alone in first place". R8.14: a player
/// who is out has no units in a later battle.
#[test]
fn r16_3_a_surrender_keeps_the_points_and_the_last_player_left_wins() {
    let mut table = free_for_all(0x75, fixed_delay(0));

    // Round 1: slot 1's Sniper, 100.
    round_with_one_army(&mut table, 1, UnitKind::Sniper, 0);
    for client in 0..4 {
        assert_eq!(points_on(&table, client), [0, 100, 0, 0], "client {client}");
    }
    table.continue_all();

    // Slot 1 surrenders in Build 2: out at once on every client, with the
    // points; three players are left and the match goes on.
    table.ok(1, Command::Surrender);
    table.until(FRAME_MS, 2_000, "slot 1 out everywhere", |table| {
        (0..4).all(|client| out_on(table, client) == [1])
    });
    for client in 0..4 {
        assert_eq!(table.end(client), None);
        assert_eq!(points_on(&table, client), [0, 100, 0, 0]);
    }

    // Round 2: slot 2's Skirmishers, 12 x 8 = 96. Slot 1's Sniper is not in
    // the battle, or the two armies would have fought.
    round_with_one_army(&mut table, 2, UnitKind::Skirmisher, 0);
    for client in 0..4 {
        assert_eq!(gains_on(&table, client), [0, 0, 96, 0], "client {client}");
        assert_eq!(
            result_points_on(&table, client),
            [(0, 0), (100, 100), (0, 96), (0, 0)],
            "client {client}"
        );
    }
    table.continue_all();

    // Slots 3 and 0 surrender: slot 2 is left, and wins with fewer points
    // than slot 1 has.
    table.ok(3, Command::Surrender);
    table.until(FRAME_MS, 2_000, "slot 3 out everywhere", |table| {
        (0..4).all(|client| out_on(table, client) == [1, 3])
    });
    table.ok(0, Command::Surrender);
    table.until(FRAME_MS, 2_000, "game over everywhere", |table| {
        (0..4).all(|client| table.end(client).is_some())
    });
    table.step(FRAME_MS);
    for client in 0..4 {
        assert_eq!(
            table.end(client),
            Some(MatchEnd {
                outcome: MatchOutcome::Won,
                winner_team: Some(TeamId(2)),
                reason: FileEndReason::Surrender,
                out_slot: Some(Slot(0)),
                out_reason: OutReason::None,
                round: 3,
            }),
            "client {client}"
        );
        assert_eq!(points_on(&table, client), [0, 100, 96, 0]);
        let (.., placings) = match_ended_on(&table, client);
        assert_eq!(
            placings,
            [(2, 1), (1, 2), (0, 3), (3, 3)],
            "client {client}"
        );
    }
}

/// R16.3: a player who forfeits "is out at once and keeps their points";
/// section 4.1: "with three or more players a player who leaves or forfeits
/// is out ... and the match goes on while two or more teams are left". The
/// next round is checked between the three who are left, and the `points`
/// list keeps the item of the player who went (section 16.9).
#[test]
fn r16_3_a_forfeit_keeps_the_points_and_the_match_goes_on() {
    let mut table = free_for_all(0x76, fixed_delay(0));
    round_with_one_army(&mut table, 3, UnitKind::Sniper, 0);
    table.continue_all();
    for client in 0..4 {
        assert_eq!(points_on(&table, client), [0, 0, 0, 100]);
    }

    // Slot 3's game quits in Build 2.
    table.unplug(3);
    table.until(FRAME_MS, 5_000, "slot 3 out on the others", |table| {
        (0..3).all(|client| out_on(table, client) == [3])
    });
    for client in 0..3 {
        assert_eq!(table.end(client), None);
        assert_eq!(points_on(&table, client), [0, 0, 0, 100]);
    }

    // Round 2: slot 0's Strikers, 3 x 66 = 198.
    round_with_one_army(&mut table, 0, UnitKind::Striker, 0);
    for client in 0..3 {
        assert_eq!(
            table.result(client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::Verified),
            "client {client}"
        );
        assert_eq!(
            result_points_on(&table, client),
            [(0, 198), (0, 0), (0, 0), (100, 100)],
            "client {client}"
        );
    }
    table.continue_all();
    for client in 0..3 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(points_on(&table, client), [198, 0, 0, 100]);
    }
}

/// R16.3: points come "after each round that counts (R7.12)". One client's
/// battle is corrupted (section 13.7), so the round is not verified on any
/// client and gives no points; its replay is not verified either, and the
/// match ends with no winner (R7.12). R16.11: with equal points everyone
/// shares first place.
#[test]
fn r16_3_a_round_that_is_not_verified_gives_no_points() {
    let honest = support::config;
    let corrupting = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: Some(0),
    };
    let configs = [honest(), honest(), honest(), corrupting];
    let mut table = free_for_all_with(0x77, fixed_delay(0), configs);

    for attempt in 0..2 {
        if attempt == 0 {
            round_with_one_army(&mut table, 0, UnitKind::Sniper, 0);
        } else {
            table.until_results_final(400_000);
        }
        for client in 0..4 {
            assert_eq!(table.battle_of(client), Some((1, attempt)));
            assert_eq!(
                table.result(client).map(|(confirmation, _)| confirmation),
                Some(Confirmation::NotVerified),
                "attempt {attempt}, client {client}"
            );
            // The Sniper is alive, and would have given 100.
            assert_eq!(gains_on(&table, client), [100, 0, 0, 0]);
            assert_eq!(result_points_on(&table, client), [(0, 0); 4]);
            assert_eq!(points_on(&table, client), [0, 0, 0, 0]);
        }
        table.continue_all();
    }
    for client in 0..4 {
        let end = table.end(client).expect("game over");
        assert_eq!(end.outcome, MatchOutcome::NotVerified);
        assert_eq!(end.winner_team, None);
        assert_eq!(points_on(&table, client), [0, 0, 0, 0]);
        let (.., placings) = match_ended_on(&table, client);
        assert_eq!(
            placings,
            [(0, 1), (1, 1), (2, 1), (3, 1)],
            "client {client}"
        );
        assert_eq!(logged_points(&table, client), vec![vec![(0, 0); 4]; 2]);
    }
}

// ---------------------------------------------------------------------------
// Against the AI, with no network.
// ---------------------------------------------------------------------------

/// Section 16.4: "In a free-for-all the player has three AI opponents", and
/// the match "runs through the same state machine" (section 4.3): the three
/// AIs plan and fight each round, with no confirmation, and the points are
/// those of R16.3 by hand from the final state. The player buys nothing, so
/// their points stay at 0. Two rounds are played: a battle on this arena is
/// slow to run, and the end at 3,000 points is AC74's.
#[test]
fn section_16_4_a_free_for_all_against_three_ai_opponents_scores_points() {
    let mut table = Table::new(0x78);
    let client = table.add();
    table.ok(
        client,
        Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        },
    );
    table.ok(client, Command::SetLayout(LayoutId::Ffa4));
    table.ok(client, Command::SetReady(true));
    table.ok(client, Command::StartMatch);
    table.step(FRAME_MS);
    table.in_match(client, |view| {
        let kinds: Vec<SeatKind> = view.players.iter().map(|player| player.kind).collect();
        assert_eq!(
            kinds,
            [SeatKind::Person, SeatKind::Ai, SeatKind::Ai, SeatKind::Ai]
        );
    });

    let mut points = [0u32; 4];
    for round in 1..=2 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(table.in_match(client, |view| view.state.round), round);
        table.ok(client, Command::LockIn);
        table.until_results_final(400_000);
        assert_eq!(
            table.result(client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::ComputedLocally)
        );
        // Every AI bought something, so the round was fought.
        table.in_match(client, |view| {
            for player in view.state.players.iter().skip(1) {
                assert!(!player.packs.is_empty(), "slot {}", player.slot.0);
            }
        });
        let gains = gains_on(&table, client);
        let before = points;
        for (points, gain) in points.iter_mut().zip(gains) {
            *points += gain;
        }
        let expected: Vec<(u32, u32)> = before.into_iter().zip(points).collect();
        assert_eq!(result_points_on(&table, client), expected, "round {round}");
        assert_eq!(points_on(&table, client), points, "round {round}");
        assert!(out_on(&table, client).is_empty());
        assert!(
            points.iter().all(|points| *points < WINNING_POINTS),
            "the armies of two rounds cannot give 3,000 points: {points:?}"
        );
        table.ok(client, Command::Continue);
        table.step(FRAME_MS);
        assert_eq!(table.end(client), None);
    }
    assert_eq!(points[0], 0);
    assert_eq!(table.phase(client), Some(PhaseName::Build));
    assert_eq!(logged_points(&table, client).len(), 2);
}
