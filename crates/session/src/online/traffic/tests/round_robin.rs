//! The round robin between clients (SPECS.md sections 16.3, 16.5 and 16.9,
//! acceptance checks AC75 and AC76): eight sessions on the in-memory
//! transport play on `rr-8`, every client runs every board, sends a
//! `Digest` per board and checks every board with every other player
//! (R16.7), and a round is verified only when every board is (R16.8).
//!
//! No command opens a lobby on `rr-8` yet (the lobby's layout choice is a
//! later package's), so the lobby of these tests is opened through the
//! crate, as the parent module does for `test-8`.

use protocol::event::PairingBoard;
use protocol::hash::{board_seed, round_digest};
use protocol::match_file::MatchFile;

use super::super::judge::{Verdict, judge};
use super::*;
use crate::match_flow::{MatchSnap, PlayerSnap, Step};
use crate::online::state::Watch;
use crate::support::config;
use crate::view::BuildStage;

/// Budget 8 (section 9.3): a client sends at most 1 KiB per second during
/// a battle at 1x.
const CLIENT_BYTES_PER_SECOND: u64 = 1_024;
/// Section 16.5: "during a round-robin battle the host sends at most 16
/// KiB per second, relayed digests included".
const HOST_BYTES_PER_SECOND: u64 = 16 * 1_024;
/// R6.4: 30 ticks per second.
const TICKS_PER_SECOND: u64 = 30;

/// A round robin of eight sessions, client n in slot n, in Build 1. With
/// `corrupt`, that client runs with the fault injection of section 13.7 at
/// that tick.
fn round_robin_of_eight(seed: u64, corrupt: Option<(usize, u32)>) -> Table {
    let mut table = Table::new(seed);
    let config_of = |client: usize| {
        let mut config = config();
        if let Some((corrupting, tick)) = corrupt
            && corrupting == client
        {
            config.corrupt_tick = Some(tick);
        }
        config
    };
    let host = table.add_with(config_of(0));
    table.ok(
        host,
        Command::Host {
            name: "Player 1".to_string(),
        },
    );
    crate::match_flow::open_online_lobby_on(
        &mut table.clients[host].session,
        "Player 1",
        LayoutId::Rr8,
    );
    table.until(FRAME_MS, 1_000, "the host's invite", |table| {
        table.online(host, |online| online.invite.is_some())
    });
    let invite = table.online(host, |online| {
        online.invite.expect("a host shows its invite").to_string()
    });
    table.network.set_delay(fixed_delay(40));
    for n in 1..8 {
        let client = table.add_with(config_of(n));
        table.join(client, &invite, &format!("Player {}", n + 1));
    }
    table.start();
    for client in 0..8 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(
            table.in_match(client, |view| (view.state.layout, view.local_slot)),
            (LayoutId::Rr8, Slot(client as u8))
        );
    }
    table
}

/// The round's pairs as a client's screens are shown them (section 16.8).
fn pairs_shown(table: &Table, client: usize) -> Vec<PairingBoard> {
    crate::match_flow::round_robin(&table.clients[client].session)
        .expect("a round robin")
        .pairs
        .to_vec()
}

/// The events of `round` and `attempt` a client wrote under `name`.
fn events_of(table: &Table, client: usize, round: u32, attempt: u8, name: &str) -> Vec<GameEvent> {
    table.clients[client]
        .events
        .iter()
        .filter(|event| {
            event.context.round == Some(round)
                && event.context.attempt == Some(attempt)
                && event.kind.name() == name
        })
        .cloned()
        .collect()
}

fn bytes_sent(table: &Table, client: usize) -> u64 {
    table.clients[client]
        .transport
        .as_ref()
        .expect("the client has its transport")
        .bytes_sent()
}

/// The scripted plan of the player in `slot` for `round`: the kind bought
/// and where its pack stands in the planning frame, if anything is bought.
///
/// A Sniper kills a Sniper with one shot (section 12.2), so a board of
/// Snipers alone is over after the first shots: a draw between equal
/// armies, a win for the larger one. The Scouts of round 7 stand at the
/// middle line, in range of the other side's from the first tick.
fn buys(slot: u8, round: u32) -> Option<(UnitKind, i32, i32)> {
    match round {
        1 if slot.is_multiple_of(2) => Some((UnitKind::Sniper, 900, 1_710)),
        2 if slot % 4 < 2 => Some((UnitKind::Sniper, 900, 1_790)),
        5 if slot % 4 == 3 => Some((UnitKind::Sniper, 900, 1_710)),
        7 => Some((UnitKind::Scout, 960, 1_750)),
        _ => None,
    }
}

/// How many units the player in `slot` fields in the battle of `round`.
fn fielded(slot: u8, round: u32) -> u32 {
    (1..=round)
        .filter_map(|earlier| buys(slot, earlier))
        .map(|(kind, _, _)| sim::data::pack(kind).size)
        .sum()
}

/// What one client sent while its battle ran: the transport's counter at
/// the end of every update, from the one before its battle began to the
/// one in which it ended, with the fake clock's time.
#[derive(Clone, Debug, Default)]
struct Traffic {
    samples: Vec<(u64, u64)>,
    ended: bool,
}

impl Traffic {
    fn bytes(&self) -> u64 {
        self.samples.last().expect("a battle").1 - self.samples[0].1
    }

    /// The most bytes sent in any stretch of one second of the fake clock.
    fn busiest_second(&self) -> u64 {
        let mut most = 0;
        let mut from = 0;
        for &(now_ms, bytes) in &self.samples {
            while self.samples[from].0 + 1_000 < now_ms {
                from += 1;
            }
            most = most.max(bytes - self.samples[from].1);
        }
        most
    }
}

/// Every player still in the match locks in, and the table is stepped
/// until every client shows a Result screen whose status is final. Answers
/// what each client sent during its battle.
fn fight_round(table: &mut Table) -> Vec<Traffic> {
    let clients = table.clients.len();
    for client in 0..clients {
        if table.phase(client) == Some(PhaseName::Build) {
            // A player who is out is refused.
            let _ = table.clients[client].session.command(Command::LockIn);
        }
    }
    let mut traffic = vec![Traffic::default(); clients];
    let mut waited_ms = 0;
    loop {
        let all_final = (0..clients).all(|client| {
            table
                .result(client)
                .is_some_and(|(confirmation, _)| confirmation != Confirmation::Checking)
        });
        if all_final {
            break;
        }
        assert!(waited_ms < 150_000, "the round did not end");
        let before: Vec<u64> = (0..clients)
            .map(|client| bytes_sent(table, client))
            .collect();
        let before_ms = table.now_ms;
        table.step(FRAME_MS);
        waited_ms += FRAME_MS;
        for client in 0..clients {
            let seen = &mut traffic[client];
            if seen.ended {
                continue;
            }
            let phase = table.phase(client);
            if seen.samples.is_empty() {
                if matches!(phase, Some(PhaseName::Build | PhaseName::Reveal)) {
                    continue;
                }
                // This update began the battle.
                seen.samples.push((before_ms, before[client]));
            }
            seen.samples.push((table.now_ms, bytes_sent(table, client)));
            seen.ended = phase != Some(PhaseName::Battle);
        }
    }
    traffic
}

/// AC75: "On the in-memory transport, eight simulated clients play seven
/// rounds of a round robin with scripted plans: every client computes the
/// same pairs, no pair repeats inside the recent-opponent window while
/// R16.4 allows it, every board is verified on every client, and when a
/// player is out in round 3 each later round has exactly one copy and the
/// same player is never unpaired twice running."
///
/// The scripted plans ([`buys`]) give the players armies of none, one or
/// two Snipers, which stand in each other's range on a board and decide it
/// within a second, and in the last round a pack of Scouts each, for a
/// battle of several seconds. Player 5 surrenders in the build phase of
/// round 3.
///
/// Section 16.5 is measured on the way, in every round, all at 1x: the
/// host's busiest second of a battle, and budget 8 for every other client.
#[test]
fn ac75_eight_clients_play_seven_rounds_of_a_round_robin() {
    const OUT: usize = 5;
    let mut table = round_robin_of_eight(0x75, None);
    let match_id = table.match_id(0);
    // The real pairs of each round's boards on which both players fought.
    let mut fought: Vec<Vec<(Slot, Slot)>> = Vec::new();
    let mut unpaired_before: Option<Slot> = None;
    let mut lp = vec![3_000i32; 8];

    for round in 1..=7u32 {
        // R16.4: "at the start of each build phase n, every client works
        // out the round's pairs the same way".
        let pairs = pairs_shown(&table, 0);
        for client in 0..8 {
            assert_eq!(pairs_shown(&table, client), pairs, "client {client}");
            let said: Vec<EventKind> = events_of(&table, client, round, 0, "pairings")
                .into_iter()
                .map(|event| event.kind)
                .collect();
            assert_eq!(
                said,
                [EventKind::Pairings {
                    boards: pairs.clone()
                }],
                "client {client}, round {round}"
            );
        }
        let in_match: Vec<u8> = (0..8u8)
            .filter(|slot| round <= 3 || usize::from(*slot) != OUT)
            .collect();
        let mut real: Vec<u8> = pairs
            .iter()
            .flat_map(|pair| [Some(pair.seat0.0), (!pair.copy).then_some(pair.seat1.0)])
            .flatten()
            .collect();
        real.sort_unstable();
        assert_eq!(real, in_match, "round {round}: everyone is on one board");
        assert_eq!(pairs.len(), 4);
        for (pair, number) in pairs.iter().zip(1u8..) {
            assert_eq!(pair.board, number);
            assert!(pair.copy || pair.seat0 < pair.seat1);
        }
        let copies: Vec<&PairingBoard> = pairs.iter().filter(|pair| pair.copy).collect();
        if round <= 3 {
            assert!(copies.is_empty(), "round {round}");
        } else {
            // "Each later round has exactly one copy", on the next board,
            // of a player still in the match; "the same player is never
            // unpaired twice running".
            assert_eq!(copies.len(), 1, "round {round}");
            assert_eq!(copies[0].board, 4);
            assert!(in_match.contains(&copies[0].seat1.0));
            assert_ne!(copies[0].seat1, copies[0].seat0);
            assert_ne!(Some(copies[0].seat0), unpaired_before, "round {round}");
        }
        unpaired_before = copies.first().map(|copy| copy.seat0);
        // "No pair repeats inside the recent-opponent window": the last
        // r = min(3, k - 2) = 3 battles, for eight and for seven players.
        let recent = &fought[fought.len().saturating_sub(3)..];
        for pair in pairs.iter().filter(|pair| !pair.copy) {
            assert!(
                !recent
                    .iter()
                    .flatten()
                    .any(|old| *old == (pair.seat0, pair.seat1)),
                "round {round}: {pair:?} met in {recent:?}"
            );
        }

        // The scripted plans.
        if round == 3 {
            table.ok(OUT, Command::Surrender);
            table.until(FRAME_MS, 2_000, "everyone sees the surrender", |table| {
                (0..8).all(|client| out_on(table, client) == [OUT as u8])
            });
            // "The pairs stand for the whole round" (R16.6).
            for client in 0..8 {
                assert_eq!(pairs_shown(&table, client), pairs);
            }
        }
        for client in 0..8 {
            if (round < 3 || client != OUT)
                && let Some((kind, x, y)) = buys(client as u8, round)
            {
                table.buy(client, kind, x, y);
            }
        }
        let out_now: Vec<u8> = if round >= 3 {
            vec![OUT as u8]
        } else {
            Vec::new()
        };
        fought.push(
            pairs
                .iter()
                .filter(|pair| !pair.copy)
                .filter(|pair| !out_now.contains(&pair.seat0.0) && !out_now.contains(&pair.seat1.0))
                .map(|pair| (pair.seat0, pair.seat1))
                .collect(),
        );

        let traffic = fight_round(&mut table);

        // R16.7 and R16.8: every board is verified on every client.
        let file: MatchFile = crate::match_flow::match_file(&table.clients[0].session);
        let plans = &file.rounds[round as usize - 1].plans;
        assert_eq!(plans.len(), 8 - out_now.len());
        let nonce_of = |slot: Slot| {
            plans
                .iter()
                .find(|plan| plan.slot == slot.0)
                .map(|plan| plan.nonce)
        };
        let started_on_host = events_of(&table, 0, round, 0, "battle_started");
        let ended_on_host = events_of(&table, 0, round, 0, "battle_ended");
        let results_on_host = events_of(&table, 0, round, 0, "round_result");
        assert_eq!(started_on_host.len(), 4);
        assert_eq!(ended_on_host.len(), 4);
        assert_eq!(results_on_host.len(), 4);
        for (event, pair) in started_on_host.iter().zip(&pairs) {
            let EventKind::BattleStarted {
                board, seed, units, ..
            } = &event.kind
            else {
                panic!("{event:?}");
            };
            assert_eq!(*board, pair.board);
            // R16.6: "the N of the pair's two players in slot order, or
            // for a copy the N of the real player and then that of the
            // copied player"; "a player with no plan applied this round
            // adds no N".
            let nonces: Vec<Nonce> = [pair.seat0, pair.seat1]
                .into_iter()
                .filter_map(nonce_of)
                .collect();
            assert_eq!(*seed, board_seed(&match_id, round, 0, pair.board, &nonces));
            // Each player fields what their plans bought so far, a copy
            // under the copied player's slot; a player who went out is not
            // in the battle.
            let expected: Vec<(u8, u32)> = {
                let mut seats = vec![pair.seat0.0, pair.seat1.0];
                seats.sort_unstable();
                seats
                    .into_iter()
                    .filter(|slot| !out_now.contains(slot))
                    .map(|slot| (slot, fielded(slot, round)))
                    .collect()
            };
            let counted: Vec<(u8, u32)> = units
                .iter()
                .map(|count| (count.player.0, count.count))
                .collect();
            assert_eq!(counted, expected, "round {round} board {board}");
        }
        // The boards end in any order; the file's digest takes them in
        // board order.
        let mut ticks = 0;
        let mut digests = vec![None; 4];
        for event in &ended_on_host {
            let EventKind::BattleEnded { board, digest, .. } = event.kind else {
                panic!("{event:?}");
            };
            ticks = ticks.max(event.context.tick.expect("a tick"));
            assert_eq!(digests[usize::from(board) - 1].replace(digest), None);
        }
        let digests: Vec<StateDigest> = digests.into_iter().flatten().collect();
        assert_eq!(digests.len(), 4);
        let mut lp_seen = Vec::new();
        for (event, pair) in results_on_host.iter().zip(&pairs) {
            let EventKind::RoundResult {
                board,
                lp: changes,
                status,
                points,
                ..
            } = &event.kind
            else {
                panic!("{event:?}");
            };
            assert_eq!(*board, pair.board);
            assert_eq!(*status, AttemptStatus::Verified);
            assert_eq!(*points, None);
            // "A board's `round_result` lists the life points of its own
            // players, a copy left out."
            let listed: Vec<u8> = changes.iter().map(|change| change.player.0).collect();
            let mut own = vec![pair.seat0.0];
            if !pair.copy {
                own.push(pair.seat1.0);
                own.sort_unstable();
            }
            assert_eq!(listed, own, "round {round} board {board}");
            for change in changes {
                assert_eq!(change.before, lp[usize::from(change.player.0)]);
                assert!(change.after <= change.before);
                lp_seen.push((change.player.0, change.after));
            }
        }
        // R16.5: "only the real player's LP can change": every player's LP
        // is what their own board's result made it.
        for (slot, after) in lp_seen {
            lp[usize::from(slot)] = after;
        }
        for client in 0..8 {
            assert_eq!(
                table.result(client).map(|(confirmation, _)| confirmation),
                Some(Confirmation::Verified),
                "client {client}, round {round}"
            );
            for (name, on_host) in [
                ("battle_started", &started_on_host),
                ("battle_ended", &ended_on_host),
                ("round_result", &results_on_host),
            ] {
                assert_eq!(
                    &events_of(&table, client, round, 0, name),
                    on_host,
                    "client {client}, round {round}: {name}"
                );
            }
            let shown: Vec<i32> = table.in_match(client, |view| {
                view.state.players.iter().map(|player| player.lp).collect()
            });
            assert_eq!(shown, lp, "client {client}, round {round}");
            assert_eq!(
                out_on(&table, client),
                out_now,
                "nobody is out on life points"
            );

            // It checked every board with every other player still in the
            // match, and all were the same.
            let mut checked = [[0u32; 5]; Slot::COUNT];
            for event in events_of(&table, client, round, 0, "digest_received") {
                let EventKind::DigestReceived {
                    board,
                    player,
                    same,
                    ..
                } = event.kind
                else {
                    panic!("{event:?}");
                };
                assert!(same, "client {client}: {event:?}");
                checked[usize::from(player.0)][usize::from(board)] += 1;
            }
            for other in 0..8u8 {
                let compared = usize::from(other) != client && !out_now.contains(&other);
                let [none, boards @ ..] = checked[usize::from(other)];
                for (count, board) in boards.iter().zip(1..) {
                    // At least tick 0 and the last one.
                    assert_eq!(
                        *count >= 2,
                        compared,
                        "client {client}, round {round}, player {other}, board {board}"
                    );
                }
                assert_eq!(none, 0);
            }
            // Section 16.9: the attempt in the match file.
            let file = crate::match_flow::match_file(&table.clients[client].session);
            let attempt = file.rounds[round as usize - 1].attempts[0].clone();
            assert_eq!(attempt.status, AttemptStatus::Verified);
            assert_eq!(attempt.final_tick, ticks);
            assert_eq!(attempt.digest, round_digest(&digests));

            // Section 16.5, at 1x: no second of the battle is over the
            // limit, the first, with every board's tick-0 digest, included.
            let seen = &traffic[client];
            assert!(seen.ended && seen.samples.len() >= 2);
            let busiest = seen.busiest_second();
            let limit = if client == 0 {
                HOST_BYTES_PER_SECOND
            } else {
                CLIENT_BYTES_PER_SECOND
            };
            assert!(
                busiest <= limit,
                "round {round}, client {client}: {busiest} bytes in one second"
            );
            assert!(seen.bytes() > 0, "client {client} sent its digests");
            // Budget 8 as the two-client test measures it, over a battle
            // long enough for a rate to mean something.
            if client != 0 && ticks >= 150 {
                let bytes = seen.bytes();
                assert!(
                    bytes * TICKS_PER_SECOND <= CLIENT_BYTES_PER_SECOND * u64::from(ticks),
                    "round {round}, client {client}: {bytes} bytes in {ticks} ticks"
                );
            }
        }
        // The last round's battle is long enough for the digests of every
        // 30th tick and for the rate of budget 8.
        assert_eq!(ticks >= 150, round == 7, "round {round}: {ticks} ticks");
        table.continue_all();
    }

    // The rounds counted: boards were won and lost.
    assert!(lp.iter().any(|lp| *lp < 3_000), "{lp:?}");
    for client in 0..8 {
        let me = &table.clients[client];
        let names = me.event_names();
        assert!(!names.contains(&"mismatch"), "client {client}");
        assert!(!names.contains(&"speed_changed"), "every battle ran at 1x");
        assert!(me.reports.is_empty());
        assert_eq!(table.statuses(client), vec![AttemptStatus::Verified; 28]);
        assert_eq!(table.phase(client), Some(PhaseName::Build), "round 8");
        // Every client holds the same match.
        assert_eq!(
            crate::match_flow::match_file(&me.session),
            crate::match_flow::match_file(&table.clients[0].session)
        );
        // Section 16.8: the boards of every round, for the Rounds panel.
        let robin = crate::match_flow::round_robin(&me.session).expect("a round robin");
        assert_eq!(robin.rounds.len(), 7);
        for (round, entry) in robin.rounds.iter().zip(1u32..) {
            assert_eq!(
                (round.round, round.status),
                (entry, AttemptStatus::Verified)
            );
            assert_eq!(round.boards.len(), 4);
            assert!(round.boards.iter().all(|board| board.outcome.is_some()));
        }
    }
}

/// AC76: "A round robin in which one client corrupts one board's battle is
/// not verified on every client and replays every board as attempt 1
/// (R16.8)."
///
/// The fault injection of client 3 (section 13.7) changes "the lowest-ID
/// living unit in every battle on this client" at tick 30, so it cannot be
/// aimed at one board: it changes every board whose battle reaches tick 30
/// with a unit alive. Two boards field armies here. Board 2's battle runs
/// past tick 30 and is the one that differs. Board 1's is a Sniper against
/// a Sniper, over before tick 30, so the fault never reaches it: its
/// digests, the final one included, are the same on every client, and it is
/// fought again all the same. The other boards have no unit and are over
/// after one tick. One mismatch report is asked for, for board 2 (section
/// 16.9), and its re-run is handed the round's pairs and who was out. The
/// game of a player of an empty board quits on the Result screen; they
/// forfeit before the replay, so attempt 1's re-run is handed that player. The replay is corrupted again, so the
/// match ends not verified (R7.12).
#[test]
fn ac76_one_corrupted_board_replays_every_board_as_attempt_1() {
    const CORRUPTING: usize = 3;
    let mut table = round_robin_of_eight(0x76, Some((CORRUPTING, 30)));
    let match_id = table.match_id(0);
    let pairs = pairs_shown(&table, 0);
    let fielded = pairs[1];
    assert_eq!((fielded.board, fielded.copy), (2, false));
    // A Sniper against six Scouts who reach it after about two seconds: the
    // board runs past tick 30 and is over soon after.
    table.buy(usize::from(fielded.seat0.0), UnitKind::Sniper, 900, 1_710);
    table.buy(usize::from(fielded.seat1.0), UnitKind::Scout, 820, 1_750);
    // A Sniper each, 520 apart along x and 80 along y, so 526 apart: they
    // walk into range, 0.75 a tick each, and shoot each other at once.
    // Their shots are instant (R8.11), so they stand farther apart than
    // their range, or the board would be over in its first tick.
    let quick = pairs[0];
    assert_eq!((quick.board, quick.copy), (1, false));
    table.buy(usize::from(quick.seat0.0), UnitKind::Sniper, 740, 1_710);
    table.buy(usize::from(quick.seat1.0), UnitKind::Sniper, 740, 1_710);
    fight_round(&mut table);

    for client in 0..8 {
        // R16.8: "if any board is not verified, the round is not verified".
        assert_eq!(
            table.result(client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::NotVerified),
            "client {client}"
        );
        let results = events_of(&table, client, 1, 0, "round_result");
        assert_eq!(results.len(), 4);
        for (event, pair) in results.iter().zip(&pairs) {
            let EventKind::RoundResult {
                board, status, lp, ..
            } = &event.kind
            else {
                panic!("{event:?}");
            };
            assert_eq!((*board, *status), (pair.board, AttemptStatus::NotVerified));
            // Section 7.5: no life points change.
            assert!(lp.iter().all(|change| change.before == change.after));
        }
        // Board 1 had units on both sides and was over before the tick of
        // the fault injection.
        let started = events_of(&table, client, 1, 0, "battle_started");
        let EventKind::BattleStarted {
            board: 1, units, ..
        } = &started[0].kind
        else {
            panic!("{:?}", started[0]);
        };
        assert_eq!(units.len(), 2);
        assert!(units.iter().all(|count| count.count > 0), "{units:?}");
        let ended = events_of(&table, client, 1, 0, "battle_ended");
        assert_eq!(ended.len(), 4);
        let quick_end = ended
            .iter()
            .find(|event| matches!(event.kind, EventKind::BattleEnded { board: 1, .. }))
            .and_then(|event| event.context.tick)
            .expect("board 1 ended at a tick");
        assert!(
            quick_end > 1 && quick_end < 30,
            "board 1 ended at {quick_end}"
        );
        // The board that differed, and only that one.
        let honest = client != CORRUPTING;
        let mut differed = [false; 5];
        let mut quick_last_same = 0;
        for event in events_of(&table, client, 1, 0, "digest_received") {
            let EventKind::DigestReceived {
                board,
                player,
                last,
                same,
                ..
            } = event.kind
            else {
                panic!("{event:?}");
            };
            let tick = event.context.tick.expect("a tick");
            if board == quick.board {
                // The populated board the fault did not reach stays `same`.
                assert!(same, "client {client}: {event:?}");
                if last {
                    assert_eq!(tick, quick_end);
                    quick_last_same += 1;
                }
            }
            let with_fault = honest == (usize::from(player.0) == CORRUPTING);
            assert_eq!(
                same,
                !(board == fielded.board && tick >= 30 && with_fault),
                "client {client}: {event:?}"
            );
            differed[usize::from(board)] |= !same;
        }
        assert_eq!(differed, [false, false, true, false, false]);
        assert_eq!(quick_last_same, 7, "every other player's final digest");
        // Section 16.9: "one report is written for each board that
        // differs", and its file name has the board.
        let me = &table.clients[client];
        let mismatches: Vec<GameEvent> = events_of(&table, client, 1, 0, "mismatch");
        assert_eq!(mismatches.len(), 1, "client {client}");
        assert_eq!(mismatches[0].context.tick, Some(30));
        let name = format!(
            "mismatch-{:02x}{:02x}{:02x}{:02x}-r1-a0-b2.json",
            match_id.0[0], match_id.0[1], match_id.0[2], match_id.0[3]
        );
        assert_eq!(
            mismatches[0].kind,
            EventKind::Mismatch {
                board: 2,
                report: name
            }
        );
        assert_eq!(me.reports.len(), 1);
        let request = &me.reports[0];
        assert_eq!((request.round, request.attempt, request.board), (1, 0, 2));
        assert_eq!(request.player, Slot(client as u8));
        // Section 16.9: the re-run is handed the round's pairs and the
        // players out when the boards were created: nobody.
        assert_eq!(request.pairs, pairs);
        assert_eq!(request.out, []);
        // The re-run builds that board again from the match file, with
        // this client's fault injection, and reproduces what it sent.
        let report = crate::report::rerun(request);
        assert_eq!((report.board, report.first_bad_tick), (2, 30));
        assert!(report.self_consistent, "client {client}");
        assert_eq!(report.window.len(), 31);
        let sent = request
            .digests
            .iter()
            .filter(|digest| digest.player == Slot(client as u8));
        assert!(sent.count() >= 3);
        let table_tick = request.digests.iter().map(|digest| digest.tick).max();
        assert!(table_tick.is_some_and(|tick| tick > 30));
    }

    // A player of an empty board goes out on the Result screen, where a
    // surrender is refused (R7.21).
    let leaver = [
        pairs[2].seat0,
        pairs[2].seat1,
        pairs[3].seat0,
        pairs[3].seat1,
    ]
    .into_iter()
    .find(|slot| slot.0 != 0 && usize::from(slot.0) != CORRUPTING)
    .expect("a player of an empty board who is neither");
    // Their game quits: they are gone, and forfeit when the Result screen
    // ends, before the replay (R7.12).
    table.unplug(usize::from(leaver.0));
    let staying: Vec<usize> = (0..8)
        .filter(|client| *client != usize::from(leaver.0))
        .collect();
    table.run(FRAME_MS, 500);

    // "Every board is fought again as attempt 1": the pairs stand, and
    // each board has the seed of attempt 1.
    table.continue_all();
    let file = crate::match_flow::match_file(&table.clients[0].session);
    let plans = &file.rounds[0].plans;
    for client in staying.iter().copied() {
        assert_eq!(table.battle_of(client), Some((1, 1)));
        assert_eq!(out_on(&table, client), [leaver.0], "client {client}");
        assert_eq!(pairs_shown(&table, client), pairs);
        assert_eq!(events_of(&table, client, 1, 0, "pairings").len(), 1);
        assert!(events_of(&table, client, 1, 1, "pairings").is_empty());
        let started = events_of(&table, client, 1, 1, "battle_started");
        assert_eq!(started.len(), 4, "client {client}");
        for (event, pair) in started.iter().zip(&pairs) {
            let EventKind::BattleStarted { board, seed, .. } = &event.kind else {
                panic!("{event:?}");
            };
            let nonces: Vec<Nonce> = [pair.seat0, pair.seat1]
                .iter()
                .filter_map(|slot| plans.iter().find(|plan| plan.slot == slot.0))
                .map(|plan| plan.nonce)
                .collect();
            assert_eq!(nonces.len(), 2);
            assert_eq!(*board, pair.board);
            assert_eq!(*seed, board_seed(&match_id, 1, 1, pair.board, &nonces));
            assert_ne!(*seed, board_seed(&match_id, 1, 0, pair.board, &nonces));
        }
    }

    // R7.12: not verified again: no winner.
    table.until_results_final(150_000);
    table.continue_all();
    for client in staying.iter().copied() {
        let end = table.end(client).expect("Game over");
        assert_eq!(end.outcome, MatchOutcome::NotVerified, "client {client}");
        assert_eq!(end.winner_team, None);
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::NotVerified; 8],
            "four boards, twice"
        );
        let names: Vec<String> = events_of(&table, client, 1, 1, "mismatch")
            .into_iter()
            .map(|event| match event.kind {
                EventKind::Mismatch { board: 2, report } => report,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(names.len(), 1);
        assert!(names[0].ends_with("-r1-a1-b2.json"), "{names:?}");
        // Section 16.9: attempt 1's re-run is handed the same pairs and the
        // player who went out before its boards were created.
        let me = &table.clients[client];
        assert_eq!(me.reports.len(), 2, "client {client}");
        let request = &me.reports[1];
        assert_eq!((request.round, request.attempt, request.board), (1, 1, 2));
        assert_eq!(request.pairs, pairs);
        assert_eq!(request.out, [leaver]);
        let report = crate::report::rerun(request);
        assert_eq!((report.board, report.first_bad_tick), (2, 30));
        assert!(report.self_consistent, "client {client}");
    }
}

/// A match on `rr-8` in the Battle state of round 2, as the network side
/// reads it: eight people, the local one in slot 0, and the round's boards.
fn in_battle_2(boards: Vec<u8>) -> MatchSnap {
    MatchSnap {
        match_id: MatchId([7; 16]),
        local: Slot(0),
        step: Step::Battle {
            round: 2,
            attempt: 0,
            tick: 45,
        },
        players: (0..8)
            .map(|slot| PlayerSnap {
                slot: Slot(slot),
                person: true,
                gone: false,
                out: false,
            })
            .collect(),
        boards,
        longest_battle_ticks: 5_400,
    }
}

fn digest_of(from: u8, board: u8, tick: u32, last: bool) -> Message {
    Message::Digest(wire::Digest {
        from,
        round: 2,
        attempt: 0,
        board,
        tick,
        last,
        digest: StateDigest([board; 16]),
    })
}

/// Section 16.5: "A `Digest` for a board that the round does not have is a
/// protocol error, and so is a second `Digest` for the same round, attempt,
/// board and tick (R7.19)." The same tick on another board is that board's
/// own digest.
#[test]
fn section_16_5_a_digest_is_judged_by_its_board() {
    let stage = in_battle_2(vec![1, 2, 3, 4]);
    let mut watch = Watch::new(MatchId([7; 16]), 0);
    let no_board = Verdict::Offence("Digest for a board the round does not have");
    for board in [0, 5, 255] {
        assert_eq!(
            judge(
                Some(&mut watch),
                Some(&stage),
                &digest_of(3, board, 30, false)
            ),
            no_board,
            "board {board}"
        );
    }
    for board in 1..=4 {
        assert_eq!(
            judge(
                Some(&mut watch),
                Some(&stage),
                &digest_of(3, board, 30, false)
            ),
            Verdict::Kept,
            "board {board}"
        );
    }
    assert_eq!(
        judge(Some(&mut watch), Some(&stage), &digest_of(3, 2, 30, false)),
        Verdict::Offence("a second Digest for the same round, attempt and tick")
    );
    // Another player's digest of that board and tick is its own.
    assert_eq!(
        judge(Some(&mut watch), Some(&stage), &digest_of(4, 2, 30, false)),
        Verdict::Kept
    );
    for board in 1..=4 {
        assert_eq!(
            watch.battle.board(board).map(|held| held.received.len()),
            Some(if board == 2 { 2 } else { 1 })
        );
    }

    // A round of three boards has no board 4; outside a round robin the
    // round has board 0 alone.
    let three = in_battle_2(vec![1, 2, 3]);
    let mut watch = Watch::new(MatchId([7; 16]), 0);
    assert_eq!(
        judge(Some(&mut watch), Some(&three), &digest_of(3, 4, 30, false)),
        no_board
    );
    let duel = in_battle_2(vec![0]);
    let mut watch = Watch::new(MatchId([7; 16]), 0);
    assert_eq!(
        judge(Some(&mut watch), Some(&duel), &digest_of(3, 1, 30, false)),
        no_board
    );
    assert_eq!(
        judge(Some(&mut watch), Some(&duel), &digest_of(3, 0, 30, false)),
        Verdict::Kept
    );
    // The boards are those of the round from the start of its build phase.
    let mut build = in_battle_2(vec![1, 2, 3, 4]);
    build.step = Step::Build {
        round: 2,
        stage: BuildStage::Planning,
        timer_left_ms: Some(30_000),
    };
    let mut watch = Watch::new(MatchId([7; 16]), 0);
    assert_eq!(
        judge(Some(&mut watch), Some(&build), &digest_of(3, 5, 0, false)),
        no_board
    );
    assert_eq!(
        judge(Some(&mut watch), Some(&build), &digest_of(3, 4, 0, false)),
        Verdict::Kept
    );
}

/// Section 16.5: "Two cases come before the board is looked at: a `Digest`
/// from a player who is out is ignored whatever its board, since a player
/// who is out is not compared with (R8.30); and a client whose own player
/// is out ignores a `Digest` for a board it does not have, since it follows
/// the host's phases (R7.7) and may not hold the round's pairs." Neither is
/// a protocol error, so nobody is disconnected over it.
#[test]
fn section_16_5_a_player_who_is_out_is_judged_before_the_board() {
    let with_out = |out: u8, boards: Vec<u8>| {
        let mut snap = in_battle_2(boards);
        snap.players[usize::from(out)].out = true;
        snap
    };
    let no_board = Verdict::Offence("Digest for a board the round does not have");

    // The sender is out: ignored on a board the round has and on one it
    // does not, and nothing is kept.
    let stage = with_out(3, vec![1, 2, 3, 4]);
    let mut watch = Watch::new(MatchId([7; 16]), 0);
    for board in [0, 2, 5, 255] {
        assert_eq!(
            judge(
                Some(&mut watch),
                Some(&stage),
                &digest_of(3, board, 30, false)
            ),
            Verdict::Ignore,
            "board {board}"
        );
    }
    assert!((1..=4).all(|board| {
        watch
            .battle
            .board(board)
            .is_none_or(|held| held.received.is_empty())
    }));
    // Another sender, who is in, is still held to the round's boards.
    assert_eq!(
        judge(Some(&mut watch), Some(&stage), &digest_of(4, 5, 30, false)),
        no_board
    );

    // The local player (slot 0) is out and holds three boards where the
    // players still in fight four: a digest for the fourth is ignored, and
    // one for a board this client has is kept as ever.
    let stage = with_out(0, vec![1, 2, 3]);
    let mut watch = Watch::new(MatchId([7; 16]), 0);
    assert_eq!(
        judge(Some(&mut watch), Some(&stage), &digest_of(3, 4, 30, false)),
        Verdict::Ignore
    );
    assert!(
        watch
            .battle
            .board(4)
            .is_none_or(|held| held.received.is_empty())
    );
    assert_eq!(
        judge(Some(&mut watch), Some(&stage), &digest_of(3, 2, 30, false)),
        Verdict::Kept
    );
    // The other checks of R7.19 hold for a client that is out.
    assert_eq!(
        judge(Some(&mut watch), Some(&stage), &digest_of(3, 2, 30, false)),
        Verdict::Offence("a second Digest for the same round, attempt and tick")
    );
    assert_eq!(
        judge(Some(&mut watch), Some(&stage), &digest_of(3, 4, 31, false)),
        Verdict::Offence("Digest whose tick is not a multiple of 30 and that is not last")
    );
}
