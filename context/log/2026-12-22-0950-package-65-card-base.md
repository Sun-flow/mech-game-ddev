# Package 65: the base of the reinforcement cards

- Date and who: 2026-12-22, an agent session for treemom; the code written by an agent at medium effort and read by a second, lower-tier model
- PR and branch: [pull request 191](https://github.com/Sun-flow/mech-game-ddev/pull/191), `claude/project-thread-x1acr6`
- Input: `SPECS.md` sections 20.1 to 20.4 and the row of package 65 in section 20.14 (A202 to A211), after treemom's "lets go ahead and start building those, with the goal of releasing them in 0.7.0" in the project thread on 2026-12-22.
- Changed:
  - `SPECS.md`, in commits before the code: R20.1 moved into section 4.4; R20.2 to R20.9 into 8.9, with step 0 and the card's cost in R8.22; the card table with R20.12 and R20.13 into the new section 12.17; the plan's bytes and version 7 into 7.2, budget 9 into 9.3, the events into 13.2, the file into 13.3 and 16.9.
    The memory of a click on Skip (A223), which came from `main`, stands in R20.8 as package 71's to build.
  - `sim`: the 72 cards (`data/cards.rs`); the offer, held cards and step 0 (`rules/cards/`); the plan's new fields; `paid` on every placed pack, which a refund returns.
    `rules/cards/` has one file per category, with its functions in place, for packages 66 to 69; `player_for_plan`, `packs_per_round`, `sells_per_round` and `prices.rs` are what they extend.
  - `protocol`: version 7, the settings `cards` and `card_ruleset`, the plan's fields, the seeds of the offer and of Wild Drop, the events `card_offered` and `card_taken`, and `out_at_build` in the match file.
  - `session`: the offer in the live match and in the stepper; the draft edits `TakeCard` and `SkipCard`.
  - `settings`, `ui`, `gamelog`, `harness`: the remembered setting, the events as JSON, and the harness's own replay of the offers.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0950-package-65-card-base.md): the reinforcement cards, one row that the later packages add to.
- Compatibility: `protocol`, `match-file`, `settings` (the lobby table gains a key; the file's version stays), `events`. The golden digests match, so not `sim`.
- Verified: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` on the code merged with package 73: 3,551 passed, 0 failed, 2 ignored. `python3 context/golden_digests.py`: the digests match the base's. `python3 context/check.py` passed. The tests that compare live and replayed offers were each seen to fail with the rule broken by hand. Not run: Windows; a match on a screen, as no screen changed.
- Open:
  - No card has an effect yet, and no screen shows the offer: a player can only skip, which gives 50 gold a round from round 2, as every AI does.
    Packages 66 to 69 add the effects, 70 the AI's choice, 71 the screens, so no build goes to players before them, and the game version must be raised first.
  - A plan with a non-empty `drops`, `moves`, `sells` or `beacon` is rejected until package 66 or 69 checks it.
  - The readings P65.2, P65.3, P65.5 and P65.6 wait for treemom.
  - R17.10 says a pack's level has no highest, while R20.18 speaks of "a pack already at the highest level"; package 66 meets this.
  - The replay of a mismatch report in a match of three or more players runs no earlier battle, so experience, and later the gold of Salvage Rights and Consolation Fund, are not worked out there; found by reading, older than this package, for package 66.
