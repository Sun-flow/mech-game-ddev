---
title: Design note: serialization and the state digest
topic: design
sources:
  - Brief B4.1, B5.2, B8; definition of done HR2, HR3, NE5, DV4, CQ9, LG3; legacy.md rows L30, L32, L39 and Lessons 6, 11, 24
  - RUSTSEC-2025-0141 (bincode); READMEs of postcard and bitcode; crates.io API. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: serialization and the state digest

## Summary

Three things are turned into bytes: network messages, recorded match files for replay, and the simulation state when it is hashed into a digest. The old game uses bincode for the first, which is now flagged as unmaintained, and the standard library's default hasher for the last, which is not specified to be stable. The recommendation is `postcard` for messages and match files, inside a small envelope that carries a protocol version, and a digest computed by our own explicit code that feeds each field to BLAKE3 in an order the spec lists.

## What it must do

- Encode every network message with a protocol version, and reject malformed or oversized input without panicking (NE5, CQ9). Replaces bincode 1 messages with no version (L30, L39).
- Record a match's inputs to a file that replays to the same digests (DV4).
- Produce a state digest that is identical for identical state on every platform and Rust version, covers everything that affects the outcome, and does not depend on insertion or hash-map order (HR2; L32; Lessons 6, 11, 24).

## Constraints

- With fixed-point state ([number-representation.md](number-representation.md)) every field is an integer, which makes canonical bytes straightforward.
- [netcode-model.md](netcode-model.md)'s commit-then-reveal needs a cryptographic hash; the digest can use the same one.
- Settings use a separate, human-readable format ([settings-and-display.md](settings-and-display.md)).

## Options: message and file encoding

### A. postcard, in a versioned envelope (recommended)

- **How it works.** Message types derive `serde` traits and are encoded with `postcard`, a compact binary format with a published, stable wire specification. Every message starts with a fixed envelope written by hand: a magic number, the protocol version, the message type and the payload length. Decoding checks the envelope and a size limit before touching the payload.
- **Costs.** One small dependency plus `serde`.
- **Risks.** Field order in a struct is the wire order, so changing a message means bumping the protocol version; the spec lists every message's fields in order. The repository's main-branch README describes a coming 2.0; the stable release is 1.2.0 and is what would be pinned.
- **Rules out.** Nothing.

### B. bincode (the old stack)

- **How it works.** As today (L39).
- **Risks.** The advisory database lists bincode as unmaintained: development has ceased permanently. It names postcard, bitcode, rkyv and wincode as alternatives.
- **Rules out.** Nothing technically; it is ruled out by maintenance.

### C. bitcode

- **How it works.** A very compact, fast binary encoder.
- **Risks.** Its README lists "Stable format across major versions" as a non-goal, and its last release was 2025-12-18. Recorded match files should outlive a dependency update.
- **Rules out.** Long-lived replay files, unless the version is frozen.

### D. Hand-written encoding for every message

- **How it works.** Each message type has explicit write and read functions.
- **Costs.** More code and more tests; full control and no dependency.
- **Risks.** Mistakes in hand-written decoders are a classic source of crashes on bad input; needs fuzz or property tests either way (CQ9).
- **Rules out.** Nothing. Reasonable if treemom prefers no dependency here; the message set is small.

## Options: the state digest

### A. Explicit field-by-field hashing with BLAKE3 (recommended)

- **How it works.** One function walks the simulation state in ID order and feeds each field, as little-endian integers, to the hasher: tick, random-generator state, every unit's fields including cached and derived ones, every projectile, every obstacle. The spec lists the fields in order. The digest is the first 16 bytes of the BLAKE3 hash; logs print it as hexadecimal.
- **Costs.** One dependency. The function must be kept in step with the state: a test fails if a state field is added without being hashed or explicitly excluded.
- **Risks.** Forgetting a field hides a divergence until later (Lesson 24); the test above is the guard.

### B. A fast non-cryptographic hash

- **How it works.** The same explicit walk, hashed with FNV-1a (no dependency; used in the spikes) or xxHash.
- **Costs.** FNV is trivial to write. `xxhash-rust` is under the Boost licence, which is permissive but not on the list proposed in Q14.
- **Risks.** Fine for catching accidental divergence. Not suitable for commitments, so a cryptographic hash would be needed anyway.

### C. The standard library's default hasher over derived `Hash` (the old stack)

- **How it works.** As today (L32).
- **Risks.** The algorithm behind the default hasher is not guaranteed to stay the same between Rust versions, and derived hashing follows struct layout rather than a spec.
- **Rules out.** Comparing digests between clients built with different compilers.

## Evidence

All checked 2026-12-09.

- RUSTSEC-2025-0141, published 2025-12-16: bincode is unmaintained, development has ceased permanently; alternatives named are wincode, postcard, bitcode and rkyv. https://api.osv.dev/v1/vulns/RUSTSEC-2025-0141. `bincode` 3.0.0, 2025-12-16: https://crates.io/crates/bincode.
- postcard README: "As of v1.0.0, `postcard` has a documented and stable wire format"; "All signed and unsigned integers larger than eight bits are encoded using a `varint`"; the README on the main branch says it describes a later version and names 1.2.0 as the current stable release. https://github.com/jamesmunns/postcard. `postcard` 1.2.0, 2026-11-21, MIT or Apache-2.0: https://crates.io/crates/postcard.
- bitcode README: non-goals include "Stable format across major versions". https://github.com/SoftbearStudios/bitcode. `bitcode` 0.6.9, 2025-12-18.
- `blake3` 1.8.9, 2026-12-01, CC0-1.0 or Apache-2.0: https://crates.io/crates/blake3. `xxhash-rust` 0.8.21, 2026-11-15, BSL-1.0: https://crates.io/crates/xxhash-rust. `rkyv` 0.8.18 and `borsh` 1.9.0 were looked up and not pursued: neither adds anything this small message set needs.
- The old hash missed cached paths until the April fix (Lesson 24), and sorted projectiles because they had no stable ID (Lesson 6).
- Not measured: the time to hash a 5,000-unit state. The state is a few hundred kilobytes and is hashed about once a second, so it is not expected to matter, but the build's benchmark must report it (DV3). The statement about the default hasher is from the standard library's documentation as I recall it and was not re-read today; the docs site was not reachable from the cloud machine.

## Recommendation

postcard in a versioned envelope for messages and match files, and an explicit BLAKE3 digest. The trade-off treemom is choosing between is two small, maintained dependencies with a published format (A) against hand-written encoders with no dependency and more of our own code to test (D).

## Decision

treemom, 2026-12-09: option A, postcard in a versioned envelope, with the explicit field-by-field BLAKE3 digest.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q14 (licences): BLAKE3's CC0-1.0 or Apache-2.0 fits the proposed list through Apache-2.0.
- Q7 (how agreement is confirmed) uses this digest.

## Related

- [netcode-model.md](netcode-model.md), [number-representation.md](number-representation.md), [logging.md](logging.md), [dev-tools-and-testing.md](dev-tools-and-testing.md)
