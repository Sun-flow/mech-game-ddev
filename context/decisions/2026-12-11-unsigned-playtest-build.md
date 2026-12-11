---
title: treemom's choice to send 0.2.0 to playtesters unsigned
topic: decision
sources:
  - treemom, decision card "Send 0.2.0 to outside playtesters unsigned, or sign it first?", 2026-12-11 12:42 UTC, option "Unsigned for now"
  - SPECS.md section 2.3 and decision A66: signing is decided before builds go to playtesters beyond treemom's own machines
updated: 2026-12-11
status: stable
---

# treemom's choice to send 0.2.0 to playtesters unsigned

## Summary

`SPECS.md` 2.3 (A66, Q28) leaves signing to be decided before a build goes to playtesters beyond treemom's own machines. treemom decided that 0.2.0 goes to outside playtesters unsigned.

## Her choice, word for word

| Question | Options offered | Her choice |
| --- | --- | --- |
| Send 0.2.0 to outside playtesters unsigned, or sign it first? | Unsigned for now; Sign before playtesters; Only my own machines for now | "Unsigned for now" |

## What it changes

| What | Change |
| --- | --- |
| Release 0.2.0 | May go to outside playtesters as built, unsigned |
| `README.md`, `release/README.txt`, `PATCH_NOTES.md` | Already describe the unsigned build: the "Windows protected your PC" warning and Smart App Control; no change |
| Later releases | Signing stays on the list of `SPECS.md` 15.2 ("Signed Windows builds"); each later release to outside playtesters is unsigned until treemom decides otherwise |
