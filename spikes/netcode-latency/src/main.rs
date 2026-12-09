//! Spike: what latency and loss cost each netcode model for an auto-battler.
//! A discrete model, not a real network. Throwaway code: see README.md.
//!
//! Model 1, "inputs then digests": every input to a battle is known before it
//! starts (no commands during battle). Clients simulate on their own clocks
//! and exchange small state digests. Latency can only delay the start signal
//! and the confirmation of a digest.
//!
//! Model 2, "lockstep with input delay": needed if players could issue
//! commands during battle. A client may run tick T only when it holds every
//! player's input for T, so latency above the input delay stalls the game.
//!
//! Model 3, "authoritative snapshots": one machine simulates and streams
//! state. No determinism needed, bandwidth grows with the unit count.

const TICK_MS: f64 = 1000.0 / 60.0;
const BATTLE_TICKS: usize = 5400; // 90 seconds

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Arrival time of a reliable message sent at `sent_ms`: one-way latency with
/// +/-20% jitter; each loss costs one retransmission timeout.
fn arrival(rng: &mut Rng, sent_ms: f64, one_way_ms: f64, loss: f64) -> f64 {
    let mut time = sent_ms;
    let timeout = 2.0 * one_way_ms + 50.0;
    while rng.unit() < loss {
        time += timeout;
    }
    time + one_way_ms * (0.8 + 0.4 * rng.unit())
}

/// Model 2. Returns (share of ticks that stalled, total stall in ms, worst stall in ms).
fn lockstep(players: usize, one_way_ms: f64, loss: f64, delay_ticks: usize, seed: u64) -> (f64, f64, f64) {
    let mut rng = Rng(seed);
    // ready[p][t]: when player p holds everyone's input for tick t.
    // Inputs for tick t are sent when the sender runs tick t - delay.
    let mut ran_at = vec![vec![0.0f64; BATTLE_TICKS]; players];
    let mut stalled = 0usize;
    let mut total_stall = 0.0;
    let mut worst: f64 = 0.0;
    for t in 0..BATTLE_TICKS {
        // When each player sent its input for tick t.
        let sent: Vec<f64> = (0..players)
            .map(|p| if t >= delay_ticks { ran_at[p][t - delay_ticks] } else { 0.0 })
            .collect();
        for p in 0..players {
            let scheduled = if t == 0 { 0.0 } else { ran_at[p][t - 1] + TICK_MS };
            let mut have_all = scheduled;
            for (q, &sent_ms) in sent.iter().enumerate() {
                if q != p {
                    have_all = have_all.max(arrival(&mut rng, sent_ms, one_way_ms, loss));
                }
            }
            let stall = have_all - scheduled;
            if stall > 0.5 {
                stalled += 1;
                total_stall += stall;
                worst = worst.max(stall);
            }
            ran_at[p][t] = have_all;
        }
    }
    (stalled as f64 / (BATTLE_TICKS * players) as f64, total_stall / players as f64, worst)
}

/// Model 1. Returns (worst start skew between two clients in ms, mean and worst
/// delay in ms between computing a digest and holding every peer's copy).
fn digests(players: usize, one_way_ms: f64, loss: f64, seed: u64) -> (f64, f64, f64) {
    let mut rng = Rng(seed);
    // Start barrier: the last "ready" is echoed as a start time far enough in
    // the future (4 x one-way + 100 ms) for everyone to receive it; skew is
    // then only clock error, modelled as up to 1/4 of the latency spread.
    let start_skew = one_way_ms * 0.4 * 0.25;
    let mut total = 0.0;
    let mut worst: f64 = 0.0;
    let mut count = 0usize;
    for check in 0..(BATTLE_TICKS / 60) {
        let sent = check as f64 * 1000.0;
        for _ in 0..players * (players - 1) {
            let delay = arrival(&mut rng, sent, one_way_ms, loss) - sent + start_skew;
            total += delay;
            worst = worst.max(delay);
            count += 1;
        }
    }
    (start_skew, total / count as f64, worst)
}

fn main() {
    println!("# Model 2: lockstep with input delay (90 s battle)");
    println!("players,rtt_ms,loss_pct,input_delay_ticks,input_delay_ms,stalled_tick_pct,total_stall_ms,worst_stall_ms");
    for &players in &[2usize, 8] {
        for &one_way in &[25.0f64, 75.0, 150.0] {
            for &loss in &[0.0f64, 0.02] {
                // Smallest delay with under 1% of ticks stalled, plus the row before it.
                let mut chosen = None;
                for delay in 1..60 {
                    let (share, total, worst) = lockstep(players, one_way, loss, delay, 11);
                    if share < 0.01 {
                        chosen = Some((delay, share, total, worst));
                        break;
                    }
                }
                if let Some((delay, share, total, worst)) = chosen {
                    println!(
                        "{},{:.0},{:.0},{},{:.0},{:.2},{:.0},{:.0}",
                        players, one_way * 2.0, loss * 100.0, delay, delay as f64 * TICK_MS, share * 100.0, total, worst
                    );
                }
            }
        }
    }

    println!();
    println!("# Model 1: inputs then digests (one digest per second)");
    println!("players,rtt_ms,loss_pct,battle_stalls_ms,start_skew_ms,mean_confirm_ms,worst_confirm_ms");
    for &players in &[2usize, 8] {
        for &one_way in &[25.0f64, 75.0, 150.0] {
            for &loss in &[0.0f64, 0.02] {
                let (skew, mean, worst) = digests(players, one_way, loss, 11);
                println!("{},{:.0},{:.0},0,{:.0},{:.0},{:.0}", players, one_way * 2.0, loss * 100.0, skew, mean, worst);
            }
        }
    }

    println!();
    println!("# Bandwidth per client during battle, bytes per second (payload only)");
    println!("units,players,model1_digests,old_per_tick_hashes,model2_inputs,model3_snapshots_20hz");
    for &units in &[200usize, 2000, 5000] {
        for &players in &[2usize, 8] {
            let peers = players - 1;
            let digest_msg = 4 + 4 + 16; // match tick, sender, 128-bit digest
            let model1 = digest_msg * peers; // one per second to each peer
            let old = (4 + 8) * 60 * peers; // frame + 64-bit hash every tick
            let model2 = (4 + 2 + 8) * 60 * peers; // tick, sender, a small command every tick
            let model3 = units * 10 * 20; // 10 bytes per unit (id, x, y, hp), 20 snapshots a second
            println!("{},{},{},{},{},{}", units, players, model1, old, model2, model3);
        }
    }
}
