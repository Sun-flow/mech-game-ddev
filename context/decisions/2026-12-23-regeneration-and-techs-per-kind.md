---
title: Regeneration's rate on the Sentinel, and techs that differ by kind (A234)
topic: decision
sources:
  - treemom's answers on the decision page "New techs, two numbers to settle", 2026-12-23 07:32 UTC (P75.6, P75.7)
  - "`mech-harness balance` reports, kept with the project's files as `balance/new-techs-2026-12-23/`"
updated: 2026-12-23
status: stable
---

# Regeneration's rate on the Sentinel, and techs that differ by kind

## Summary

treemom took both proposals: Regeneration heals the Sentinel 2% a second and the other three kinds 4%, and it stays on the Seeder, which is looked at as a whole in the next balance pass.
With the first answer came a rule for every tech: it may differ by kind, and its text speaks only of the kind that has it.

## Her words

On P75.6: "techs can differ in their stats and implementation per-unit, and dont need to describe units besides themselves. this is something we can fix about other techs, too. how are units and techs implemented? if we arent using some sorts of objects and inheritance, it might be a good method here."
On P75.7 she chose the proposal without a note.

## What it changes

- **A234.** `SPECS.md` R21.11 and section 12.4: 1/100 of maximum HP each 15 ticks for a Sentinel, 2/100 for the others.
- Section 12.3: a tech's "Effect" cell gives the effect most of its kinds have, then each other kind's by name; the game shows the reading kind's alone.
  Every effect text was read for this. Besides Regeneration, only Splash spoke of more than one kind.
  Chaff Bay names Chaff because that is what a Sentinel with it leaves behind.
- Code: a number of a behaviour tech that differs by kind is one value with its exceptions by kind (`PerKind` in `crates/sim/src/data/`), as the stat techs' changes already were.

## Her question about objects and inheritance

Rust has no class inheritance.
A unit kind is a row of a data table and a tech is a row of another; the stat techs are data alone, with changes by kind where they differ, and each behaviour tech is a function that asks whether the unit's owner has it.
What was missing is what A234 adds: a behaviour tech's numbers were one for all its kinds.
Whether each tech should also become a unit of code of its own is not decided here.
