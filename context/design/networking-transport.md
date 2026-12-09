---
title: Design note: networking transport and topology
topic: design
sources:
  - Brief B4.3, B5.4, B7.3; definition of done NE1, NE2, NE5, TC4, HR7; legacy.md rows L29, L40, L54, L61 and Lesson 26
  - spikes/netcode-latency, 2026-12-09
  - READMEs of iroh, iroh-relay, matchbox, quinn, renet and steamworks; iroh documentation pages on relays; crates.io API. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: networking transport and topology

## Summary

The netcode needs very little from the network: reliable ordered messages, a few bytes per second, no latency pressure. So the transport choice is really about who has to run a server and how players find each other. Three workable options: iroh (connect by public key, with hole punching and relay fallback, no server of ours needed to start), matchbox (the old stack, WebRTC, needs a signalling server), or a small relay program of our own (simplest and gives short room codes, but someone must host it). The recommendation is to hide the transport behind a small interface and ship iroh first, with the relay address in settings. No option was tested on real home networks; that test needs two machines on different networks.

## What it must do

- Let one player host and another join over the internet with no router setup and no file editing (NE1). Replaces matchbox 0.10 on a hard-coded third-party signalling server (L29, L54).
- Report failures clearly (NE2) and refuse mismatched versions (NE5).
- Reach 8 players (TC4).
- Put no personal information in logs (HR7): network libraries log addresses (Lesson 26).

## Constraints

- [netcode-model.md](netcode-model.md) needs only reliable ordered delivery. Traffic is 24 to 168 bytes per second per client in battle, so relaying everything through a server costs almost nothing.
- Q4's default: any service must be a small program anyone can run, at a configurable address, with no paid service assumed.
- A server address belonging to the developer must not be committed (B4.3): any default address in the repository has to be one that is not personal.
- Direct peer-to-peer connections show each player's IP address to the other player's machine. A relay hides players from each other but shows them to whoever runs the relay.

## Options

### A. iroh (recommended to start)

- **How it works.** Each client has a key pair; a client connects to another by its public key. iroh tries a direct connection by hole punching and otherwise carries the traffic through a relay server, encrypted end to end. Connections are QUIC.
- **Costs.** A large dependency tree (QUIC, TLS, an async runtime). The public key is 32 bytes, so an invite is a string of about 52 characters: it is pasted, not typed. Short typed room codes would need a lookup service on top.
- **Risks.** The public relays are run by one company for development and hobby use: they are rate-limited, carry no uptime guarantee and support only the latest stable iroh release, so an old build of the game could stop connecting through them. The relay can see IP addresses, connection times and data volumes, though not content. The mitigation is that the relay address is a setting and the relay server can be self-hosted. Not tested by us on real networks.
- **Rules out.** Nothing: with the transport behind an interface, B or C can replace it.

### B. matchbox (the old stack, current version)

- **How it works.** WebRTC data channels between peers, set up through a signalling server reached by room code. `matchbox_server` is a ready signalling server for full-mesh rooms.
- **Costs.** Someone must host the signalling server (the old code borrowed the library author's demo server, L54). Players behind strict routers also need a TURN relay, so in practice two services. Eight players in a full mesh means 28 connections.
- **Risks.** The WebRTC stack is heavy and noisy: most lines in the April session logs came from it (L61, Lesson 26). Its main advantage, running in a browser, is outside the brief (B5.6).
- **Rules out.** Nothing.

### C. A small relay program of our own

- **How it works.** A program in this repository that accepts outbound connections from clients (TLS over TCP or QUIC, for example with `quinn`), groups them by a short room code and forwards messages. Every client connects out, so no router setup is ever needed.
- **Costs.** We write, test and document a server (small: rooms, forwarding, limits, version check, structured logs per Q23), and somebody has to run it at a public address for anyone to play online.
- **Risks.** Hosting falls on the developer or on players; a public server needs basic abuse limits. A default address in a public repository must not identify anyone.
- **Rules out.** Playing online with no server at all.

### Not proposed

- **Direct connection by IP address.** Needs port forwarding, which NE1 rules out. Still useful as a fallback for two machines on one local network.
- **Steam networking** (`steamworks` 0.13.1, bindings to the Steamworks SDK). Only for a game that ships on Steam, and it ties players to accounts (Q11).
- **`renet`** (2.0.1) describes itself as "a network library for Server/Client games ... focused on fast-paced games such as FPS": it solves a problem this game does not have and does not solve finding the host.
- **`laminar`**: last released 2021-05-06.

### Sub-choice: topology for more than two players

- **Star through the host** (recommended): every joiner connects to the host, which forwards messages. Seven connections for eight players. A host that altered a forwarded build would be caught, because the players' digests would differ ([netcode-model.md](netcode-model.md)). If the host leaves, the match ends; host migration can come later.
- **Full mesh**: 28 connections for eight players, no single point of failure, more connection failures to explain.

### The interface

Whatever is chosen, the game talks to a small transport interface: open or join a session, send a message to all or one, receive messages and connection events. A second implementation that runs in memory with simulated delay, loss and reordering serves the tests (DV2), as the old harness did (Lesson 12).

## Evidence

All checked 2026-12-09.

- iroh README: "Iroh gives you an API for dialing by public key"; "if necessary, iroh tries to hole-punch. Should this fail, it can fall back to an open ecosystem of public relay servers"; built on QUIC. https://github.com/n0-computer/iroh. `iroh` 1.6.0, released 2026-12-02, MIT or Apache-2.0: https://crates.io/crates/iroh.
- iroh relay documentation: "Relay servers cannot read any of the traffic they handle; it's encrypted end-to-end"; "roughly 9 out of 10 networking conditions allow a direct connection". https://docs.iroh.computer/concepts/relays. The public relays page says, in paraphrase: they are provided free by n0.computer for development and hobby use, need no setup, are rate-limited, have no uptime guarantee, support only the latest stable iroh release, can see IP addresses, connection times and data volumes but not content, and managed relays are recommended for production. https://docs.iroh.computer/iroh-services/relays/public (read through a summarizing fetch tool, so these are not word-for-word quotes; the two quotes from the concepts page were returned as quotes by the same tool and not checked against the raw page).
- iroh-relay README: the crate includes a "Server Binary: A CLI for running your own relay server". https://github.com/n0-computer/iroh/tree/main/iroh-relay. `iroh-relay` 1.6.0, 2026-12-02.
- matchbox README: "some kind of signaling service is needed. `matchbox_server` is such a service"; "The signaling service needs to run somewhere all clients can reach it"; the socket can report whether a peer "is reached through a TURN relay". https://github.com/johanhelsing/matchbox. `matchbox_socket` 0.15.0, 2026-10-29, MIT or Apache-2.0 (the old code pins 0.10).
- quinn README: "a pure-Rust, async-compatible implementation of the IETF QUIC transport protocol", tested on Linux, macOS and Windows. https://github.com/quinn-rs/quinn. `quinn` 0.11.12, 2026-09-14.
- renet README: https://github.com/lucaspoffo/renet. steamworks README: https://github.com/Noxime/steamworks-rs. `laminar` 0.5.0: https://crates.io/crates/laminar.
- Traffic figures: [netcode-latency spike](../../spikes/netcode-latency/README.md).
- Not verified: the exact text length of an iroh invite (derived from a 32-byte key), who else runs public relays, and connection success between two home networks. Measured on 2026-12-09 ([transport-connect spike](../../spikes/transport-connect/README.md)): treemom's PC on her home network joined a host on a cloud runner in a data centre; connected through the relay in 79 ms, direct path in use after 336 ms, 150 of 150 pings echoed, median round trip 26.8 ms. Two home routers facing each other are the harder case and were not run; the first build's two-network match (NE1) checks it.

## Recommendation

A transport interface, with iroh as the first implementation and the relay address in settings. It is the only option that lets two players connect today without anyone hosting anything, which matters most for a project with one developer and occasional playtests. If treemom would rather have short typed room codes, hide players' addresses from each other, or avoid the dependency weight, option C is the alternative, at the cost of running a server. The trade-off treemom is choosing between is no server to run and a pasted invite (A) against a server to run and a short code (C).

## Decision

treemom, 2026-12-09: option A, a transport interface with iroh as the first implementation and the relay address in settings. More than two players connect as a star through the host; the lobby, the protocol and the tests handle up to 8 players from the first milestone, though only the two-player board ships. Tested so far ([transport-connect spike](../../spikes/transport-connect/README.md), 2026-12-09): both ends on one Windows PC connected in 88 ms and moved to a direct path after 180 ms, with both ends reaching a public relay; and her PC on a home network joined a host on a cloud machine in a data centre in 79 ms through the relay, moving to a direct path after 336 ms, median round trip 26.8 ms. Not yet tested: two home networks, each behind its own router; the first build's two-network match (NE1) covers it.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q4 (may the game depend on a network service, and who runs it) is the heart of this choice.
- Q11 (identity) and Q23 (server logging).

## Related

- [netcode-model.md](netcode-model.md), [hosting-and-joining.md](hosting-and-joining.md), [logging.md](logging.md), [settings-and-display.md](settings-and-display.md), [build-and-packaging.md](build-and-packaging.md)
