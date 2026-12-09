# Spike: connecting two machines with iroh

- **Question:** do two game clients connect with iroh without any setup, over which kind of path (direct or through a relay), how quickly, and with what round trip?
- **Date:** 2026-12-09
- **Machines:** a Windows 11 laptop on a home network (rustc 1.94.1, MSVC), and for the two-network run a GitHub-hosted Linux runner (ubuntu-26.04, rustc 1.100.1) in a data centre. The cloud container used for development builds the program and passes its self-test, but its network policy refuses the relay address, so it cannot stand in for a second network.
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

Two networks: the host on a cloud runner in a data centre, the joiner on the Windows laptop on a home network behind a home router (2026-12-09, one run):

| Measure | Value |
| --- | --- |
| Reached a relay | Both ends, within the 15 s limit |
| Time to connect | 79 ms, through the relay |
| Direct path first in use | 336 ms after starting to connect |
| Path at the end | Direct, public IPv4, as seen from both ends; the relay path stayed open as a spare |
| Pings | 150 of 150 echoed, 1 of them while on the relay |
| Round trip | min 25.3 ms, median 26.8 ms, 95th percentile 35.3 ms, max 121.4 ms |

How it was run: a temporary GitHub Actions workflow built the program with `cargo build --release --locked` and ran `host --once`; the laptop ran `join` with the runner's invite code. The workflow was deleted again in the same piece of work.

Two home networks, each behind its own router: not run. A first try with a second laptop on a phone hotspot stopped before any connection: that laptop's Smart App Control refused to start the unsigned program (see Limits).

## What it means so far

- The whole flow works on Windows with no configuration: bind, reach a relay, connect by a pasted code, move to a direct path.
- A match would not notice the relay phase: it lasted under 200 ms locally and under 350 ms across two networks.
- A home network behind an ordinary router reached a machine on another network directly, with no port forwarding or other setup, and the relay carried the connection until it did.

## Limits

- Neither run tests hole punching between two home routers, which is the open risk named in the design note: a data-centre machine is usually an easier partner than a second home router or a phone hotspot. The first build's two-network match (NE1) is where that gets checked.
- One run across two networks, at one time of day; no figure here is a distribution.
- A Windows 11 PC with Smart App Control switched on refuses an unsigned program outright. Microsoft's FAQ: "If the app has a valid signature, Smart App Control will let it run" and "There is currently no way to bypass Smart App Control protection for individual apps." https://support.microsoft.com/windows/smart-app-control-faq-285ea03d-fa88-4d56-882e-6698afdb7003 (read 2026-12-09). The same will happen to an unsigned game build (Q28).
- The public relays have no uptime promise and can see connection timing and addresses, though not content (see the design note).
