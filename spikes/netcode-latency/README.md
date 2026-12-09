# Spike: netcode models under latency and loss

- **Question:** for an auto-battler whose battle takes no player commands, what do latency and packet loss cost each netcode model, for 2 and 8 players, and how much bandwidth does each need?
- **Date:** 2026-12-09
- **Machine:** Linux cloud container, 4 virtual cores of an Intel Xeon at 2.30 GHz, 15 GB RAM, rustc 1.97.0, `cargo run --release`. The result is a model and does not depend on the machine.
- **Run:** `cargo run --release` in this folder. No dependencies.

## Method

A discrete model of message delivery, not a real network: one-way latency with 20% jitter either way; reliable delivery where each lost packet costs one retransmission timeout (twice the one-way latency plus 50 ms). A battle is 5,400 ticks (90 s at 60 ticks per second).

- **Model 1, inputs then digests.** Every input to the battle is exchanged before it starts. Each client simulates on its own clock and sends a state digest once a second; the battle never waits for the network. Measured: delay between computing a digest and holding every peer's copy.
- **Model 2, lockstep with input delay.** What would be needed if players could command units during battle: a client runs tick T only when it holds every player's input for T. Measured: the smallest input delay that keeps stalled ticks under 1%, and the stalls that remain.
- **Model 3, authoritative snapshots.** One machine simulates and streams state at 20 snapshots a second. Only bandwidth is estimated.
- Bandwidth is payload only, per client, with stated message sizes (see `src/main.rs`).

## Result

Lockstep with input delay (Model 2):

| Players | Round trip, ms | Loss | Input delay needed, ms | Stalled ticks | Total stall in 90 s, ms | Worst stall, ms |
| --- | --- | --- | --- | --- | --- | --- |
| 2 | 50 | 0% | 33 | 0.02% | 24 | 25 |
| 2 | 50 | 2% | 133 | 0.15% | 377 | 94 |
| 2 | 150 | 0% | 100 | 0.02% | 72 | 75 |
| 2 | 150 | 2% | 283 | 0.54% | 910 | 188 |
| 2 | 300 | 0% | 183 | 0.05% | 148 | 150 |
| 2 | 300 | 2% | 517 | 0.56% | 1,593 | 326 |
| 8 | 50 | 0% | 33 | 0.02% | 29 | 30 |
| 8 | 50 | 2% | 183 | 0.92% | 1,426 | 172 |
| 8 | 150 | 0% | 100 | 0.02% | 88 | 90 |
| 8 | 150 | 2% | 383 | 0.99% | 3,085 | 264 |
| 8 | 300 | 0% | 183 | 0.03% | 177 | 180 |
| 8 | 300 | 2% | 700 | 0.95% | 4,943 | 485 |

Inputs then digests (Model 1): battle stalls are 0 ms in every case. Time to hold every peer's digest:

| Players | Round trip, ms | Loss | Mean, ms | Worst, ms |
| --- | --- | --- | --- | --- |
| 2 | 50 | 0% | 28 | 32 |
| 2 | 150 | 2% | 87 | 295 |
| 2 | 300 | 2% | 173 | 541 |
| 8 | 50 | 0% | 27 | 32 |
| 8 | 150 | 2% | 86 | 473 |
| 8 | 300 | 2% | 171 | 846 |

Bandwidth per client during battle, bytes per second of payload:

| Units | Players | Model 1 digests | Old prototype (hash every tick) | Model 2 inputs | Model 3 snapshots |
| --- | --- | --- | --- | --- | --- |
| 2,000 | 2 | 24 | 720 | 840 | 400,000 |
| 2,000 | 8 | 168 | 5,040 | 5,880 | 400,000 |
| 5,000 | 2 | 24 | 720 | 840 | 1,000,000 |
| 5,000 | 8 | 168 | 5,040 | 5,880 | 1,000,000 |

## What it shows

- With no commands during battle, the battle itself is immune to latency and loss: the network only delays when agreement is confirmed, by under a second even at 300 ms round trip with 2% loss and 8 players.
- If commands during battle are ever added, the cost is an input delay of 33 to 183 ms on a clean link and several hundred milliseconds with loss, growing with player count. Model 1's messages (inputs with a tick number, digests) are the same kinds lockstep needs, so the step from one to the other adds waiting rules, not a new protocol.
- Streaming state costs 400 KB to 1 MB per second per client at these unit counts, and puts the outcome in one machine's hands, which works against "the same winner on all clients, for the same reasons, confirmable" (hard rule B4.1).
- Sending a hash every tick, as the old prototype does, buys nothing over one a second except earlier detection, at 30 times the traffic.

### Second machine

The same program on a Windows 11 laptop (16-core x86-64 processor; model not recorded here, to keep machine details out of the repository), rustc 1.94.1 with the MSVC toolchain, run through a Remote Control session on 2026-12-09 gave the same picture, somewhat faster. The model printed identical figures there, as expected.

## Limits

A model with assumed jitter and retransmission behaviour, not a measurement on a real network. Bandwidth excludes transport overhead. Model 1 depends completely on a deterministic simulation (see the fixed-vs-float spike).
