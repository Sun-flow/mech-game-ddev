# Spike: connecting two machines with iroh

- **Question:** do two game clients connect with iroh without any setup, over which kind of path (direct or through a relay), how quickly, and with what round trip?
- **Date:** 2026-12-09
- **Machine:** a Windows 11 laptop on a home network (rustc 1.94.1, MSVC). The cloud container builds the program and passes its self-test, but cannot reach a relay, so it cannot stand in for a second network.
- **Run:** `cargo run --release --locked -- host` prints an invite code and echoes pings; `cargo run --release --locked -- join "<code>"` connects, sends 150 pings of 64 bytes over 15 seconds and prints a report; `-- selftest` runs both ends in one process.
- **Versions:** `iroh` 1.6.0 with its default public relays and address lookup (the `N0` preset).

## Method

The host binds an endpoint and waits until it has reached a relay. The invite code is its endpoint ID plus its relay address. The joiner connects by that code, opens one two-way stream and sends a ping every 100 ms; the host echoes each. After every ping the joiner records which path carries the data. The report prints the time to connect, when a direct path was first in use, the path in use at the end, and round-trip times. The program never prints an IP address: it says only whether a path is a relay or direct, and whether a direct address is private or public.

## Result

Both ends on the same PC (2026-12-09):

| Measure | Value |
| --- | --- |
| Reached a relay | Both ends, within the 15 s limit; the host had its invite code about 4 s after starting |
| Time to connect | 88 ms |
| Direct path first in use | 180 ms after starting to connect |
| Path at the end | Direct, private IPv4; the relay path stayed open as a spare |
| Pings | 150 of 150 echoed, none while on the relay |
| Round trip | min 0.2 ms, median 0.4 ms, p95 0.7 ms, max 91.7 ms (the first ping, before the direct path) |

Two machines on two different networks: not run yet. That is the measurement this spike exists for.

## What it means so far

- The whole flow works on Windows with no configuration: bind, reach a relay, connect by a pasted code, move to a direct path.
- A match would not notice the relay phase: it lasted under 200 ms here.

## Limits

- The local run does not test hole punching between two home routers, which is the open risk named in the design note.
- The public relays have no uptime promise and can see connection timing and addresses, though not content (see the design note).
