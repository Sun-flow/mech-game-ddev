---
title: treemom's choice: the model for each effort tier
topic: decision
sources:
  - treemom, messages in the work thread while reviewing the spec's pull request, 2026-12-09 18:04 to 18:14 UTC
updated: 2026-12-09
status: stable
---

# treemom's choice: the model for each effort tier

## Summary

The build plan in the spec gives every work package one of three effort tiers. Which model a tier means is kept in `setup.md`. On 2026-12-09 treemom chose the Standard and Light tiers: Opus at high effort for Standard packages, Sonnet for Light packages.

## Details

She asked how the tiers would be handled, then why the first proposal used Sonnet for Standard and the smallest model for Light. The answer given was that it was a judgement made to conserve tokens, not a measurement; that a cheaper agent which fails and retries can cost more than a stronger one doing the work once; and that with only two Light packages the smallest model saves almost nothing. Two options were put to her: Sonnet for both tiers with a move-up rule, or Opus for Standard.

Her decision, in full:

"lets use opus high for the standard packages, and sonnet for the light."

What she has not decided, so it stays a proposal in `setup.md`:

- The Deep tier: the strongest model available to the session at high effort, with a second agent reading the diff against the package's spec sections.
- The move-up rule: a package whose agent fails its own tests twice goes to the next tier up.

### What this changes

- **`setup.md`:** the tier table in "Code conventions for parallel work" has her values for Standard and Light, and says which parts are still proposals.
- **The spec:** nothing. It defines the tiers and assigns one to each package, and leaves the models to `setup.md`.
- **Open questions and definition of done:** nothing.

## Open questions

none

## Related

- [setup.md](../setup.md), "Code conventions for parallel work"
- [2026-12-09-build-plan.md](2026-12-09-build-plan.md), her request for the build plan
