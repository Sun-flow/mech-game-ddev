//! Budget 8 of SPECS.md section 9.3: "Network traffic during a battle, per
//! client, sent: 1 KiB per second at 1x", in "a two-client match", measured
//! by "byte counters in the two-client test".
//!
//! Two sessions play a duel on the in-memory transport with the delays of
//! section 7.8, a seeded random source and a fake clock (R5.2, R5.3). The
//! counter is the transport's own (`MemoryTransport::bytes_sent`): every
//! byte a client hands its transport, whole messages counted in full.

mod api {
    pub use session::*;
}
mod support;

use protocol::event::PhaseName;
use protocol::message::{AiBuilder, BattleSpeed, MatchSettings};
use session::Command;
use session::view::PhaseView;
use sim::UnitKind;

use support::{FRAME_MS, LOSSY, Table};

/// Budget 8: 1 KiB per second.
const LIMIT_BYTES_PER_SECOND: u64 = 1_024;

/// Section 6.1, R6.4: 30 ticks per second.
const TICKS_PER_SECOND: u64 = 30;

/// What one client sent while its battle ran.
#[derive(Debug, Default)]
struct Traffic {
    /// The transport's counter at the end of the last update before the
    /// client's battle began.
    bytes_before: Option<u64>,
    /// The counter at the end of the update in which the battle ended.
    bytes_after: Option<u64>,
    /// The last tick the Battle screen showed: the battle's length, to
    /// within the ticks of its last frame.
    ticks: u32,
    /// The counter at the end of every update from the one before the
    /// battle began to the one in which it ended, with the fake clock's
    /// time.
    samples: Vec<(u64, u64)>,
}

impl Traffic {
    fn bytes(&self) -> u64 {
        self.bytes_after.expect("the battle ended") - self.bytes_before.expect("a battle began")
    }

    /// The most bytes sent in any stretch of one second of the fake clock.
    fn busiest_second(&self) -> u64 {
        let mut most = 0;
        let mut from = 0;
        for &(now_ms, bytes) in &self.samples {
            // `from` is the last sample at least a second before this one:
            // what was sent after it was sent within the second.
            while self.samples[from + 1].0 + 1_000 <= now_ms {
                from += 1;
            }
            if self.samples[from].0 + 1_000 <= now_ms {
                most = most.max(bytes - self.samples[from].1);
            }
        }
        most
    }
}

fn bytes_sent(table: &Table, client: usize) -> u64 {
    table.clients[client]
        .transport
        .as_ref()
        .expect("the client has its transport")
        .bytes_sent()
}

/// Budget 8. Both clients field an army, lock in, and watch the whole battle
/// at 1x. For each client, everything its transport sent from the update
/// before its battle began to the update in which the battle ended, divided
/// by the battle's length in seconds (ticks / 30), is at most 1,024 bytes a
/// second; and so is what it sent in any single second of the battle.
#[test]
fn budget_8_a_client_sends_at_most_1_kib_per_second_during_a_battle_at_1x() {
    let settings = MatchSettings {
        walls: 0,
        draft_ban: false,
        ai_builder: AiBuilder::Random,
        ..MatchSettings::online_start()
    };
    let mut table = Table::duel(33, LOSSY, settings);
    // Armies far apart, so the battle lasts: the two Snipers stand in
    // opposite corners and must walk into range first.
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.buy(0, UnitKind::Chaff, 300, 300);
    table.buy_far(1, UnitKind::Sniper, 100, 100);
    table.buy_far(1, UnitKind::Chaff, 300, 300);
    for client in 0..2 {
        table.ok(client, Command::LockIn);
    }

    let mut traffic = [Traffic::default(), Traffic::default()];
    let mut waited_ms = 0;
    while traffic.iter().any(|client| client.bytes_after.is_none()) {
        assert!(waited_ms < 200_000, "the battles did not end: {traffic:?}");
        let before = [bytes_sent(&table, 0), bytes_sent(&table, 1)];
        let before_ms = table.now_ms;
        table.step(FRAME_MS);
        waited_ms += FRAME_MS;
        for client in 0..2 {
            let seen = &mut traffic[client];
            if seen.bytes_after.is_some() {
                continue;
            }
            let phase = table.phase(client);
            if seen.bytes_before.is_none() {
                if matches!(phase, Some(PhaseName::Build | PhaseName::Reveal)) {
                    continue;
                }
                // This update began the battle.
                seen.bytes_before = Some(before[client]);
                seen.samples.push((before_ms, before[client]));
            }
            seen.samples
                .push((table.now_ms, bytes_sent(&table, client)));
            if phase == Some(PhaseName::Battle) {
                seen.ticks = table.battle_tick(client).expect("a battle");
                let speed = table.in_match(client, |view| match &view.phase {
                    PhaseView::Battle(battle) => battle.speed_in_use,
                    other => panic!("client {client} shows {other:?}"),
                });
                assert_eq!(speed, BattleSpeed::X1, "the battle runs at 1x");
            } else {
                // This update ended it: the final digest is counted.
                assert_eq!(phase, Some(PhaseName::Result));
                seen.bytes_after = Some(bytes_sent(&table, client));
            }
        }
    }

    for (client, seen) in traffic.iter().enumerate() {
        // A battle long enough for a rate to mean something: 10 s or more.
        assert!(
            seen.ticks >= 300,
            "client {client}: the battle lasted only {} ticks",
            seen.ticks
        );
        let bytes = seen.bytes();
        let ticks = u64::from(seen.ticks);
        // bytes / (ticks / 30) <= limit, without dividing.
        let per_second = bytes * TICKS_PER_SECOND / ticks;
        let busiest = seen.busiest_second();
        println!(
            "budget 8, client {client}: {bytes} bytes in {ticks} ticks: {per_second} bytes \
             per second on average, {busiest} in the busiest second (limit \
             {LIMIT_BYTES_PER_SECOND})"
        );
        assert!(
            bytes * TICKS_PER_SECOND <= LIMIT_BYTES_PER_SECOND * ticks,
            "budget 8, client {client}: {bytes} bytes in {ticks} ticks is {per_second} bytes \
             per second on average; the limit is {LIMIT_BYTES_PER_SECOND}"
        );
        assert!(
            busiest <= LIMIT_BYTES_PER_SECOND,
            "budget 8, client {client}: {busiest} bytes in one second of a battle that \
             averaged {per_second}; the limit is {LIMIT_BYTES_PER_SECOND}"
        );
        assert!(bytes > 0, "client {client} sent its digests");
    }

    // The round was a real one: both clients confirmed the same result.
    table.until_results_final(10_000);
    // Whatever the battle's last digest is sent with, it is sent by now:
    // counted up to here, the battle's traffic is still within the limit.
    for (client, seen) in traffic.iter().enumerate() {
        let start = seen.bytes_before.expect("the battle began");
        let bytes = bytes_sent(&table, client) - start;
        let ticks = u64::from(seen.ticks);
        assert!(
            bytes * TICKS_PER_SECOND <= LIMIT_BYTES_PER_SECOND * ticks,
            "budget 8, client {client}: {bytes} bytes up to the confirmed result over a \
             battle of {ticks} ticks; the limit is {LIMIT_BYTES_PER_SECOND} per second"
        );
    }
}
