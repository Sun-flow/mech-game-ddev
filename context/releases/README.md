# Releases

One record per build given to players: what was built, from which commit, by whom, with which checks, and what was known to be wrong.
No record is written for a build that players did not get.

- **Name:** `<version>.md`, the version of the `game` package (`version` in `[workspace.package]` of the root `Cargo.toml`), for example `0.2.0.md`.
- **Added** in the pull request that sets the version and moves the "Unreleased" rows of PATCH_NOTES.md under that version's heading.
  The zips are built from a commit of that pull request, which the record names; commits after it in the same pull request may change only this record.
  The record is complete before the build goes out.
- **Never edited once players have the build,** except to add one line at the end: `Withdrawn: <UTC date>, <why>, <what replaces it>`.
- **Built by** is `treemom`, `agent` (a cloud session of an agent) or `CI`, never a machine name.
  In the first milestone releases are built by hand (`SPECS.md` 13.9); no CI job builds one yet (2026-12-11).
- **Signing:** Windows builds are unsigned in the first milestone, and signing is decided before a build goes to playtesters beyond treemom's own machines (`SPECS.md` 2.3, Q28).
- How to build and pack a zip is in `DEVELOPING.md`, "Making a release"; what the player reads is `release/README.txt`.
  Setting a new version also means changing the version shown in `release/README.txt` and in the zip names of the root `README.md`.

## Checks

| Check | What it is |
| --- | --- |
| Test gate | `SPECS.md` 13.8, on the release commit, on each platform built |
| CI | Both jobs of `.github/workflows/ci.yml` (rule-book check, format, lints, build, tests, golden scenarios) on the release pull request |
| Final review | The sections of [../deliverables/final-review.md](../deliverables/final-review.md) that the changes since the last release touch; name them |
| Zip starts | Each zip unpacked and started; the events file holds `app_started` with this version (`SPECS.md` 13.2) |
| Two-machine match | An online match between two machines, hosted to Game over, in sync (final review C1) |

Result is one of `pass`, `fail` or `not run`.
A `fail` at release is also a row of the known problems.

## Format

    # <version>

    | Field | Value |
    | --- | --- |
    | Version | <version> |
    | Commit | <full hash> |
    | Date | <UTC date the build was given to players> |
    | Patch notes | PATCH_NOTES.md, section "<version> (<date>)" |

    | Platform | Built by | Zip | SHA-256 | Signed |
    | --- | --- | --- | --- | --- |
    | Windows | <treemom, agent or CI> | mech-game-<version>-windows-x86_64.zip | <hash> | <yes or no> |
    | Linux | <treemom, agent or CI> | mech-game-<version>-linux-x86_64.zip | <hash> | <yes or no> |

    | Check | Result | Where recorded |
    | --- | --- | --- |
    | <check> | <pass, fail or not run> | <PR, CI run, final-review section, or log entry> |

    | Known problem | Platform | Since | Tracked in |
    | --- | --- | --- | --- |
    | <one sentence> | <Windows, Linux or both> | <version> | <playtest finding, question or PR> |
