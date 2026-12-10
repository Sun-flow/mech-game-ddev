---
title: A second reading is done by a lower-tier model than the writer
topic: decision
sources:
  - treemom, message in the project chat, 2026-12-10 09:45 UTC
updated: 2026-12-10
status: stable
---

# A second reading is done by a lower-tier model than the writer

## Summary

From 2026-12-10 09:45 UTC on, whenever a second agent reads a piece of work, that reader is a lower-tier model than the one that wrote it. Work written by Fable is read by Opus at high effort, not by Fable. This changes the Review column of the Deep row in `setup.md`; nothing else about the tiers changes.

## Details

treemom wrote: "for all future \"second readings\", let a lower tier model do the re-reading. (ie, fable output reviewed by opus high instead of by fable)."

- It applies to every second reading from then on: Deep packages, and follow-up work that is given a second reader.
- Packages 1, 2, 3 and 13 to 18 were read by a second Fable agent before this rule; they are not read again.
- It adds to [2026-12-09-effort-tier-models.md](2026-12-09-effort-tier-models.md), which chose the writer of each tier, and does not replace it.

## Open questions

none

## Related

- [setup.md](../setup.md), "Code conventions for parallel work"
