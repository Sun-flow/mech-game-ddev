---
title: treemom drops the unused tracing-appender pin
topic: decision
sources:
  - treemom, decision card in the package 33 thread, 2026-12-11 (08:58 UTC), option "Drop it from spec and code"
  - pull request 76 (package 33), gap G33-1: with cargo's unused-dependency lint on, `tracing-appender` is unused in `gamelog`
updated: 2026-12-11
status: stable
---

# treemom drops the unused tracing-appender pin

## Summary

Package 33 turned cargo's unused-dependency lint back on, and cargo reported `tracing-appender` unused in `gamelog`: `gamelog` writes its files on a background thread of its own (section 5.3), which is what design row D14 asked for, so the crate is never called. treemom chose to drop it from the spec and the code. The spec follows in decision A115.

## Her choice, word for word

- Question on the card: "Drop the unused tracing-appender pin when the unused-dependency lint turns back on?"
- Her option: "Drop it from spec and code", whose stated consequence was: "SPECS 2.2 and 5.1 lose tracing-appender in a commit of their own, gamelog's manifest and the lock follow; gamelog keeps its own background writer thread."

## What changes

- `SPECS.md`: the `tracing-appender` row leaves the table of section 2.2; the `gamelog` row of section 5.1 no longer lists it; decision A115 is added to section 3, and D14 in the index by source names A44 and A115.
- Code: `tracing-appender` leaves the root `Cargo.toml`, `crates/gamelog/Cargo.toml` and `Cargo.lock`; the workspace test that compares each crate's dependencies and pins with sections 2.2 and 5.1 follows.
- No question moves (it was asked on a card, not filed as a Q row); no definition-of-done item changes.
