# Balance

One entry per balance change: which game numbers changed, why, on what evidence, and what else the change moved.
The numbers themselves live in `SPECS.md` section 12; the reasoning behind the original ones is in [../reference-balance.md](../reference-balance.md).

- **Name:** `YYYY-MM-DD-<slug>.md`, the UTC date the entry was written, slug in lower-case letters, digits and hyphens.
- **Added** in the pull request that changes the data tables, and never edited once merged.
  A change that is undone is a new entry.
- **Needs treemom's choice.** A number in `SPECS.md` section 12 is a product standard, and `SPECS.md` is the only file that sets them ([setup.md](../setup.md), "Where things go").
  Changing one is a design choice, so a proposal is not a decision ([setup.md](../setup.md) rule 4): treemom approves every balance change, and her words are recorded in a note in [../decisions/](../decisions/README.md) before the change merges.
  An agent proposes a change as a question in [../open-questions.md](../open-questions.md).

## How a game number is changed (verified 2026-12-11)

0. Measure first: [../design/balance-testing.md](../design/balance-testing.md) gives the suites of `mech-harness balance` to run before proposing a change and again before it merges, and the targets a change aims for; the pull request carries the before and after tables.

1. Record treemom's choice in a decision note.
2. Change the row in `SPECS.md` section 12 (12.1 unit kinds, 12.2 packs, 12.3 techs, 12.4 constants, 12.5 layouts).
   Recompute by hand every value that follows from it: the derived values of 12.13, the domain checks of 12.14 against [../domain.md](../domain.md), the ledger of 12.8 and the worked examples of 8.13.
   Commit `SPECS.md` in a commit of its own, before any code (definition of done P11).
3. Change the same number in `crates/sim/src/data/` (one file per table: `units.rs`, `packs.rs`, `techs.rs`, `constants.rs`, `layouts.rs`, `scavenge.rs`).
   Every game number comes from there alone (CQ12).
4. Change the tests that pin it to the new `SPECS.md` value, and no other way: the expected rows in the same file (for example `every_row_matches_section_12_1` and `derived_values_match_section_12_13_and_their_formulas` in `units.rs`, the `*_match_section_12_4` tests in `constants.rs`), and any rule test or worked example in `crates/sim` that fails.
   Tests are never weakened ([setup.md](../setup.md) rule 12).
5. Write the golden digests again, on Linux (`SPECS.md` 13.8):

        python3 context/golden_digests.py --write

    It builds the harness and runs every scenario, as the CI step does, and takes about two minutes.
    Without `--write` it only compares and exits with status 1 on a difference.

    Read `git diff --stat crates/sim/golden-digests.txt`: a change to one unit's number should move only the scenarios that field it.
    The Windows job of CI in the same pull request compares Windows with the new file (`.github/workflows/ci.yml`, step "Golden scenarios"); the pull request merges only when it passes.

    The harness's leaver tests read match files of live matches from `crates/harness/tests/fixtures/`; when they fail with "difference", write the fixtures again with `MECH_WRITE_FIXTURES=1 cargo test -p session --test leavers section_16_9_the_harness_fixtures` (seen 2026-12-14).
6. Run the test gate (`SPECS.md` 13.8; the command is in [setup.md](../setup.md), "Commands").
   `mech-harness play` runs (13.5) with fixed seeds may be added as evidence.
7. Add a row of Type Changed to the "Unreleased" section of PATCH_NOTES.md at the repository root.
8. Write this entry, and the log entry with `Compatibility: sim` ([../log/README.md](../log/README.md)).

## Versions

| Version | Where | Raised by a balance change? |
| --- | --- | --- |
| Game version | `version` in `[workspace.package]` of the root `Cargo.toml` (`SPECS.md` 7.2, 13.9) | Not in this pull request, but always before players get the change: hosts refuse a joiner of another game version (R7.6) and replays refuse a match file of another (13.3), so this is what keeps builds with different numbers apart. Raised in the release pull request ([../releases/](../releases/README.md)) |
| Protocol version | `PROTOCOL_VERSION` in `crates/protocol/src/envelope.rs` (R7.2) | No, unless a message, field or order changes (R7.2). Whether a new unit kind or tech, which widens the range a field allows (R7.3), raises it is not settled (?; a question for treemom) |
| Settings file version | `FILE_VERSION` in `crates/settings/src/values.rs` (12.11) | No |

There is no version of the data tables or rules of their own, and the match file and mismatch report have none (13.3, 13.4).

## Format

    # <the change in a few words>

    | Table (SPECS.md 12.x) | Item | Stat | Old | New |
    | --- | --- | --- | --- | --- |
    | <12.1> | <Striker> | <HP> | <old> | <new> |

    - Reason: <the problem, in one or two sentences>
    - Evidence: <playtest findings such as `2026-12-20-first-session#F3`; `mech-harness play` runs with seed, rounds, builders and result>

    | Effect | Value |
    | --- | --- |
    | Golden digests changed | <yes or no> |
    | Versions raised | <none, or `PROTOCOL_VERSION`, `FILE_VERSION`> |
    | Ships in version | <game version, or "unreleased"> |
    | Patch-notes row added | <yes or no> |
    | Decision note | <link> |
