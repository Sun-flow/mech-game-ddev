---
title: Design note: netcode model, match flow and outcome confirmation
topic: design
sources:
  - Brief B1, B4.1, B5.3, B5.4, B7; definition of done HR1 to HR3, NE3 to NE5, TC4, LG3, DV2, DV4
  - legacy.md rows L1, L30 to L32, L50, L55 and Lessons 4, 7 to 10, 12, 14, 18
  - spikes/netcode-latency, 2026-12-09
  - reference-mechabellum.md
  - "1500 Archers on a 28.8" (Game Developer, 2001) and the GGRS README, checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: netcode model, match flow and outcome confirmation

## Summary

Because players give no commands during a battle (Q10), everything that decides a battle is known before it starts. The recommendation is "inputs, then digests": clients exchange their planning choices, each simulates the battle on its own, and they compare digests of the state during and after the fight. The battle never waits for the network; the spike shows agreement is confirmed in under a second even at 300 ms round trip with 2% loss and 8 players. A mismatch is shown to every player and logged, and no client's state is ever overwritten by another's. This replaces the old host-pushed correction, which hides disagreement in the host's favour.

## What it must do

- Same winner on all clients, for the same reasons, confirmable (HR1 to HR3). Replaces lockstep with host-pushed state correction and the host-decided round result (L31, L50).
- Stay in sync through a full match under latency and loss with no action from the player (NE3); give disconnects a defined outcome (NE4, L55); carry a protocol version (NE5, L30).
- Reach 8 players without a rewrite (TC4).
- Run in tests with no real network (DV2) and allow a match to be replayed from its inputs (DV4).

## Constraints

- Depends completely on a deterministic simulation ([simulation-structure.md](simulation-structure.md), [number-representation.md](number-representation.md)).
- Needs only reliable, ordered messages from [networking-transport.md](networking-transport.md): no unreliable channel, no low-latency requirement.
- Digest and message encodings come from [serialization.md](serialization.md).

## Options

### A. Inputs, then digests (recommended)

- **How it works.** Planning choices are explicit actions (buy, place, move, rotate, sell, buy tech, ban). When planning ends, every client holds every player's action list for the round and a shared round seed, applies them through the same code as the local player's, and runs the battle on its own clock. Once a second, and at the end of the round, each client sends a digest of its simulation state with the tick number. The round result is shown as verified when every client's final digest matches.
- **Costs.** 24 bytes per second per client for two players and 168 for eight, during battle. Planning messages are a few kilobytes per round.
- **Risks.** A simulation bug that breaks determinism has no automatic repair; it is surfaced instead (see "When digests differ"). That is the point of hard rule B4.1, but it means determinism tests carry the weight (see [dev-tools-and-testing.md](dev-tools-and-testing.md)).
- **Rules out.** Nothing for later: if commands during battle are added, the same messages (inputs with a tick number, digests) become lockstep with an input delay.

### B. Lockstep with per-tick hashes and host-pushed correction (the old stack)

- **How it works.** Both peers simulate; each sends a hash every tick; on a mismatch the host sends its whole state and the guest rolls back and replays (L31).
- **Costs.** 720 bytes per second per client for hashes alone, plus a full state transfer on each correction, plus the rollback machinery that produced Lessons 7 to 9.
- **Risks.** It resolves disagreement silently in one client's favour, which is what HR3 forbids, and the host also dictates the round result (L50). With 8 players "the host is right" is harder still to justify.
- **Rules out.** HR3 as written.

### C. One machine simulates and streams state

- **How it works.** The host or a server runs the battle and sends snapshots; other clients display them.
- **Costs.** 400 KB to 1 MB per second per client at 2,000 to 5,000 units.
- **Risks.** Clients no longer reach the result themselves, so "for the same reasons" cannot be confirmed; and the stream is sensitive to latency and loss.
- **Rules out.** HR2, and peer-hosted play on ordinary upload speeds.

Rollback netcode in the GGPO style (for example the `ggrs` crate) is not listed as an option: it exists to hide input latency for games with constant player input, and this game has no input during battle. The old work also set it aside (Lesson 14).

### Sub-choice: how planning choices travel

- **Stream every action as it happens.** What Mechabellum's client does. Needed one day for spectators. But each client then holds the opponent's build while planning is still open, so a modified client could look.
- **Send the finished build when the player locks in** (the old way, L30). A modified client can delay its own lock-in until it has seen the opponent's.
- **Commit, then reveal** (recommended). At lock-in a client sends only a commitment: a cryptographic hash of its action list and a random value. When all commitments are in, each client sends the list and the value; everyone checks them against the commitment and validates the actions (gold, limits, deploy zone) by applying them. One extra message per player per round, and nobody can react to a build they should not have seen.

### When digests differ

Proposed rule, for treemom to change: the round is marked "not verified" on every client, with a clear message; each client logs every digest it holds and writes its recorded inputs to a file, so the round can be re-run offline and the first differing tick and entity found (LG3). The round does not count: no life points change, and it is replayed once from the same builds with a new seed. A second mismatch ends the match as "not verified", with no winner recorded. With three or more players the same rule applies; a majority does not overrule a minority.

### Disconnects (proposed for the first milestone)

- During planning or while waiting for a reveal: after a timeout the player who is gone forfeits the match; the remaining client shows why and logs it.
- During a battle: the battle finishes locally, since it needs nothing from the network. The result is shown as "not confirmed by the other player". If they have not returned by the end of the result screen, they forfeit.
- Reconnecting to a running match waits for a later milestone.

### Match flow

The phases of L1 are kept as an explicit state machine in the spec: lobby, draft/ban (if kept), planning, commit, reveal, battle, result, game over. Each client runs its own planning timer from a shared start signal; the battle starts when all reveals are in. Surrender is a message any client may send in any phase (Lesson 18).

## Evidence

Spike [netcode-latency](../../spikes/netcode-latency/README.md), 2026-12-09 (a model of message delivery, not a real network):

| Players | Round trip, ms | Loss | Option A: battle stall, ms | Option A: worst wait for all digests, ms | Lockstep input delay needed, ms |
| --- | --- | --- | --- | --- | --- |
| 2 | 50 | 0% | 0 | 32 | 33 |
| 2 | 150 | 2% | 0 | 295 | 283 |
| 2 | 300 | 2% | 0 | 541 | 517 |
| 8 | 150 | 2% | 0 | 473 | 383 |
| 8 | 300 | 2% | 0 | 846 | 700 |

Bandwidth per client during battle (payload only): option A 24 B/s (2 players) and 168 B/s (8 players); the old per-tick hash 720 and 5,040 B/s; snapshots 400,000 to 1,000,000 B/s.

- Mechabellum's client logs show the same shape: planning as named actions, a round seed, no per-tick traffic during a fight, an end-of-round record with hash-like fields, and a window for battle-sync errors ([reference-mechabellum.md](../reference-mechabellum.md)).
- "1500 Archers on a 28.8" (Paul Bettner, Game Developer, 22 March 2001) describes the same family of design for Age of Empires: every machine runs the same simulation from the same commands only, and out-of-sync bugs were the stubborn cost. https://www.gamedeveloper.com/programming/1500-archers-on-a-28-8-network-programming-in-age-of-empires-and-beyond, checked 2026-12-09.
- GGRS describes itself as "P2P Rollback Networking in Rust", a reimagination of GGPO: https://github.com/gschup/ggrs, checked 2026-12-09 (`ggrs` 0.13.0, 2026-06-26).
- The old prototype's April sessions showed no desync warnings at up to 90 units (legacy row L61), so its correction path was rarely exercised; its bugs were in the correction machinery itself (Lessons 7 to 9, L51).

## Recommendation

Option A with commit-then-reveal. It is the only option that makes every client reach the result itself and then prove agreement; it is also the cheapest and the least sensitive to bad connections. The trade-off treemom is choosing between is surfacing a disagreement and voiding the round (A) against quietly repairing it from one player's copy (B).

## Decision

treemom, 2026-12-09: option A, exchange plans (commit, then reveal), simulate locally, compare digests. When digests differ: the round is not verified, does not count and is replayed once; a second mismatch ends the match with no winner (Q26). Disconnects: forfeit rules as proposed, no reconnect in the first milestone (Q27). No commands during battle in the first milestone (Q10).

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q7 (how agreement is confirmed and shown) and Q10 (commands during battle) are answered by this note's recommendation if treemom accepts it.
- Q26 (what happens on a mismatch) and Q27 (what happens on a disconnect): the rules above are proposals and need treemom's choice.

## Related

- [networking-transport.md](networking-transport.md), [serialization.md](serialization.md), [logging.md](logging.md), [dev-tools-and-testing.md](dev-tools-and-testing.md), [hosting-and-joining.md](hosting-and-joining.md)
- [wireframes/round-result.md](wireframes/round-result.md) shows the verified mark and the mismatch message
