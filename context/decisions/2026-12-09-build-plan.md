---
title: treemom's request: the spec includes a build plan
topic: decision
sources:
  - treemom, message in the work thread while reviewing the spec's pull request, 2026-12-09 17:19 UTC
updated: 2026-12-09
status: stable
---

# treemom's request: the spec includes a build plan

## Summary

Reviewing the spec's pull request on 2026-12-09, treemom asked whether it lays out an implementation order, and required that it does: a development and dependency flow saying what order things are built in, what relies on what, and what can be built at the same time, with a plan for which work needs high-thought agents and which low-thought agents, so that the right agents are started at each point and tokens are conserved. This is Q44. The spec draft had only one sentence on the order of work, so a build plan is added to its section 15.

## Details

Her message, in full:

"Does the spec outline an implementation phase order? I think that will be important moving forward, there should be a plan for what is parallelizable work and what requires high thought agents vs low thought agents, so that we can spin up appropriate subagents at each juncture and conserve tokens. Also, since our implementation has been split up into multiple crates, it should be relatively easy to implement in parallel. Make sure the spec includes a development and dependency flow that details what order things should be built in, what things rely on one another, and what things can be built simultaneously. If you have already included this, please point me to it."

How the spec applies it, as the spec author's reading:

- The first milestone is split into numbered work packages, each one branch and one pull request, each confined to one crate (inside the simulation crate, to its own modules) so that packages do not edit the same files.
- A first package fixes every crate's public interface; after it, packages work behind those interfaces in parallel.
- Each package lists the packages it needs, the spec sections its agent must read, and one of three effort tiers: deep, standard, light.
- What a tier means in models and effort settings is kept in `setup.md`, not in the spec, because it changes faster. The values there are a proposal she may change.

### What this changes

- **Open questions:** Q44 is in Answered; nothing is open.
- **Definition of done, changed first:** new S12, the spec has a build plan.
- **Checklists:** `deliverables/specs.md` names S12 in the outline and in a new "after writing" box, and says Q1 to Q44.
- **`setup.md`:** "Code conventions for parallel work" points to the plan and holds the tier table.
- **The spec:** a new subsection of section 15 with the plan, and a decision-list entry for it.

## Open questions

none

## Related

- [open-questions.md](../open-questions.md), Q44
- [definition-of-done.md](../definition-of-done.md), S12
- [setup.md](../setup.md), "Code conventions for parallel work"
- [deliverables/prototype.md](../deliverables/prototype.md), the build checklist the plan refines
