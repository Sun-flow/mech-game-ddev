---
title: treemom's choice on the palette and look-rules files
topic: decision
sources:
  - treemom, note on the approval page "Package 28: drawing the battlefield", 2026-12-11
  - treemom, message in the project chat, 2026-12-11 04:09 UTC, answering a decision card with three options
updated: 2026-12-11
status: stable
---

# treemom's choice on the palette and look-rules files

## Summary

The repository gets two files that hold the look of the game: a palette file with every colour, and a look-rules file with the rules in words. In the first milestone they are source files, and tests fail when the game's colour tables differ from the palette file. Loading the palettes at start from the game's data folder comes later, after the first milestone.

## Details

- On package 28's colours (Q212) treemom wrote: "we should include aesthetic constraints files that can contain our palletes and rules". The form was put to her as Q213 with three options: (A) checked source files in the repository, with a test comparing the game's colour tables with the palette file; (B) files the game loads at start, so colours change without a rebuild; (C) design documents only.
- treemom answered: "Lets do the A now, B later implementation."
- Our reading, not her words:
  - The files are `look/palette.toml` and `look/rules.md` at the root of the repository. TOML, because the settings file already uses it and option B can later load the same file unchanged.
  - The palette file holds the team colours (section 12.6), the interface colours and the world colours (section 12.12), and the tier stripe colours, by the names the spec's tables use.
  - The rules file states the rules that are not numbers (patterns and what tells them apart, not colour alone, the contrast rules, bold spacing) in a few lines each and points to the spec section that is the rule. The spec stays the law; the rules file adds no rule.
  - Tests in `render` and `ui` read the palette file and compare it with the crates' tables. A colour is changed in the spec's table, the palette file and the crate in one pull request.
  - Option B is listed under Later in `todo.md` and is not started in the first milestone.

## Open questions

none.

## Related

- [2026-12-11-package-28-battlefield.md](2026-12-11-package-28-battlefield.md)
- `SPECS.md` sections 12.6, 12.12, 15.4
