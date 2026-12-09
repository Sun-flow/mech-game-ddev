---
title: Design note: number representation in the simulation
topic: design
sources:
  - Brief B4.1, B5.3; definition of done HR1, HR2, TC3; legacy.md row L37
  - spikes/fixed-vs-float, run on Linux and on Windows, 2026-12-09
  - Rust standard library documentation for f32, checked 2026-12-09
  - crates.io API for fixed and cordic; README of the fixed crate, checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: number representation in the simulation

## Summary

The simulation must give the same bits on every client. The spike found that plain float arithmetic matched between Linux and Windows, but float library functions (sine, cosine, logarithm, power) did not. The recommendation is 32-bit fixed-point (16 integer bits, 16 fraction bits) for everything in the simulation state, written as a small type of our own, with floats used only for drawing. It costs about 0.2 ms per tick more than floats at 5,000 units and makes a cross-platform mismatch impossible by construction.

## What it must do

- Give bit-identical simulation state on Windows and Linux for the same inputs (HR1, HR2), so that state digests can be compared (see [netcode-model.md](netcode-model.md)).
- Cover positions, distances, HP, damage, timers, speeds and percentages. Replaces "`f32` throughout" (L37).
- Be measured before it is chosen (TC3, B5.3).

## Constraints

- The arena and every value must fit the format's range. With 16 integer bits the range is about plus or minus 32,767 with steps of 1/65,536. The largest arena considered is 3,360 by 1,920 units, and the largest stat is a few thousand HP. Squared distances do not fit in 32 bits, so distance comparisons use 64-bit intermediates.
- The choice here limits [physics-and-collision.md](physics-and-collision.md): an off-the-shelf float physics engine cannot be used with fixed-point state.
- Whatever is chosen, the spec must fix the order of operations (see [simulation-structure.md](simulation-structure.md)).

## Options

### A. Fixed-point for all simulation state (recommended)

- **How it works.** One type wrapping an `i32` with 16 fraction bits. Add and subtract are integer operations; multiply and divide go through `i64`; square root is an integer square root. No sine, cosine or logarithm exists on the type: directions are kept as vectors, not angles. Rendering converts to `f32` at the boundary.
- **Own type or a crate.** Either a type of our own (about a hundred lines, every rounding rule written in the spec and tested from it) or the `fixed` crate 1.31.0. The recommendation is our own type: the operation set is tiny, the simulation crate then has no dependencies at all, and the rounding rules are ours to state.
- **Costs.** About ten times the arithmetic cost of floats in the spike kernel, which is still only 0.23 ms per tick for 5,000 units. Overflow has to be thought about: the spec gives each quantity a range, and arithmetic that could exceed it saturates or uses the wider type.
- **Risks.** Precision loss in long chains of multiplications (for example percentage bonuses stacked on small numbers). Mitigated by keeping stats as whole numbers or simple fractions in the data tables.
- **Rules out.** Float physics libraries inside the simulation. Trigonometry inside the simulation, unless added later by table or CORDIC.

### B. Floats, restricted to exactly-defined operations

- **How it works.** Keep `f32`, but allow only add, subtract, multiply, divide, square root and comparisons inside the simulation. Ban every other float function with a lint and review.
- **Costs.** None at run time: it is the fastest option (0.02 ms per tick in the spike).
- **Risks.** The rule is a convention. Nothing in the type system stops a later change, or a dependency, from calling `sin` or `powf`, and the failure shows up only when a Windows player meets a Linux player. The spike covered two x86-64 machines; other processors or compiler back ends were not tested.
- **Rules out.** Nothing.

### C. Floats as in the old code

- **How it works.** `f32` with any function (L37).
- **Risks.** Measured to fail: the library-maths digest differed between Linux and Windows.
- **Rules out.** HR1 across platforms.

## Evidence

Spike [fixed-vs-float](../../spikes/fixed-vs-float/README.md), 2026-12-09, 5,000 units for 600 ticks:

| Machine and build | Float digest | Float ms per tick | Fixed-point digest | Fixed-point ms per tick | Library-maths digest |
| --- | --- | --- | --- | --- | --- |
| Linux, rustc 1.97.0, release | 9b503b61813c5a9e | 0.022 | 0267794cfbd5a8c5 | 0.233 | ffaad108a5722a4d |
| Linux, debug | same | 0.204 | same | 0.701 | same |
| Linux, release, CPU-specific code | same | 0.033 | same | 0.224 | same |
| Windows 11, rustc 1.94.1 (MSVC), release | same | 0.014 | same | 0.192 | **8be7b31bfa6a42c7** |
| Windows 11, debug | same | 0.187 | same | 0.558 | **8be7b31bfa6a42c7** |

- Rust's documentation for `f32` says of `sin`, `cos`, `ln`, `powf` and similar: "The precision of this function is non-deterministic. This means it varies by platform, Rust version, and can even differ within the same execution from one invocation to the next." It says `sqrt` and `mul_add` are "guaranteed to be the rounded infinite-precision result". https://doc.rust-lang.org/std/primitive.f32.html, checked 2026-12-09. The spike agrees with both statements.
- `fixed` 1.31.0, released 2026-03-20, MIT or Apache-2.0. Its README says: "No trigonometric functions are provided" and points to the `cordic` crate (0.1.5, last released 2021-05-16, BSD-3-Clause). https://crates.io/crates/fixed, https://gitlab.com/tspiteri/fixed, checked 2026-12-09.
- The old simulation itself calls float library functions: Scavenge places spawned Chaff with `angle.cos()` and `angle.sin()` (`src/combat.rs`, in the Scavenge block of `update_attacks`). By the result above, that is a place where a Windows client and a Linux client could diverge.
- The old prototype's f32 state hashes did agree between two Windows clients in the April sessions (legacy row L61): same platform, so not evidence for cross-platform play.

## Recommendation

Option A with our own type. The cost is measured and small; the benefit is that the hard rule "the same winner on all clients, for the same reasons" stops depending on every future contributor remembering a rule about floats. The trade-off treemom is choosing between is a guarantee enforced by the type (A) against a tenfold cheaper arithmetic that relies on discipline and on platforms we have not tested (B).

## Decision

treemom, 2026-12-09: option A, fixed-point everywhere in the simulation, with our own small type; floats only for drawing.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q8 (target platforms): if ARM or other targets are ever added, option B would need a new spike; option A would not.

## Related

- [simulation-structure.md](simulation-structure.md), [physics-and-collision.md](physics-and-collision.md), [pathfinding.md](pathfinding.md), [netcode-model.md](netcode-model.md)
