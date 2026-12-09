---
title: The repository refers to the reviewer as treemom
topic: decision
sources:
  - treemom, answer to Q19 written on a private decision page, 2026-12-09 08:55 UTC
updated: 2026-12-09
status: stable
---

# The repository refers to the reviewer as treemom

## Summary

The reviewer chose the handle the repository uses for her: treemom. Every file now uses that handle wherever it refers to her, and no other name. This answers Q19 and changes HR5.

## Details

Her words:

> refer me as treemom anywhere that a name or reference to me is necessary.

What this changes:

- **Every file under version control** that referred to the reviewer by name now says treemom, including the transcription in [the brief](../brief.md), where it is listed as approved departure 2.
- **Definition of done:** HR5 now says that no real name is in the repository and that the reviewer is referred to only as treemom.
- **Open questions:** Q19 moved to Answered.
- **From now on:** commit messages, pull request titles and descriptions, notes and code comments use the handle.
- **Not changed:** commits already pushed keep their text, because shared branches are never force-pushed. A squash merge keeps the earlier text out of the default branch as long as the squash message is edited to match.

## Open questions

None.

## Related

- [definition-of-done.md](../definition-of-done.md) (HR5), [open-questions.md](../open-questions.md) (Q19), [brief.md](../brief.md)
