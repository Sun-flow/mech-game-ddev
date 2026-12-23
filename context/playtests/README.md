# Playtests

One entry per playtest session or batch of player feedback: what build was played, how, and what was found.
Entries are the evidence that balance changes, fixes and questions cite.

- **Name:** `YYYY-MM-DD-<slug>.md`, the UTC date of the session (or of the day the feedback arrived), slug in lower-case letters, digits and hyphens.
- **Added** in a pull request of its own or with the work it led to.
- **Anonymized before it is written** ([setup.md](../setup.md), "Rules that are easy to break", rule 6): testers are `tester-1`, `tester-2`... in the order they first appear in the entry; no names, handles, machine names, addresses or paths, and no chat text.
  A seat in a match is named as the logs name it, by slot (`slot 0`).
- **Never committed:** a tester's data folder or anything from it (event and diagnostics logs, match files, mismatch reports).
  Where it lives is in `SPECS.md` 13.1.
  The entry names those files by file name only, and a match file by its match ID, because its name holds the players' names (`SPECS.md` 13.3).
- **Edited after merge only in the Status column,** in the pull request that fixes or answers the finding.
  Everything else is a record of what was seen.
- A `BAL` finding leads to an entry in [../balance/](../balance/README.md), which cites it.
  A finding that needs treemom's choice becomes a question in [../open-questions/](../open-questions/README.md), and its Status says which.

## Quoting the game instead of describing it

The game writes codes a finding can quote:

- **Game events** (`SPECS.md` 13.2): one JSON object per line in `events-YYYYMMDD-INSTANCE.jsonl`.
  The event type is defined in `crates/protocol/src/event.rs` and written by `crates/gamelog`.
  Quote the event name and its reason or field, for example `join_failed` with `reason` "unreachable", or `plan_invalid` with `reason` "placement".
  `match`, `round`, `attempt` and `tick` place it in a match.
- **Mismatch reports** (`SPECS.md` 13.4): `reports/mismatch-XXXXXXXX-rN-aM.json`, type defined in `crates/protocol/src/report.rs`, named by the `mismatch` event.
  `mech-harness compare REPORT_A REPORT_B` prints the first tick and entity that differ; quote its two lines.
  `mech-harness report-match REPORT --out FILE` writes out the match file it holds, which `run` and `verify` then replay.
- **Match files** (`SPECS.md` 13.3): `mech-harness run FILE` and `verify FILE` (13.5) replay one; quote their output lines.

## Codes

| Kind | Meaning |
| --- | --- |
| `BUG` | The game does something other than `SPECS.md` says |
| `CRASH` | The program stopped or froze |
| `NET` | Hosting, joining, a lost connection, or results that did not agree |
| `PERF` | Slow frames, slow battles, high memory |
| `BAL` | A unit, tech or number feels too strong or too weak |
| `UX` | Hard to understand, read or reach, though it works as specified |
| `FEEL` | Controls, camera or pace feel wrong, though they work as specified |
| `GEN` | General feedback on the game as a whole |
| `EXP` | An answer on the experience form: its ratings and what was enjoyed, frustrating or wished for |
| `IDEA` | A wish for something the game does not do |

| Severity | Meaning |
| --- | --- |
| `sev1` | Blocks play: the match cannot start or cannot finish |
| `sev2` | Play goes on, but a result, a rule or a whole screen is wrong |
| `sev3` | A part of a screen or a rule is wrong or confusing, with a way around it |
| `sev4` | Cosmetic |

| Status | Meaning |
| --- | --- |
| `open` | Nothing done yet |
| `fixed <version>` | Fixed in that game version |
| `wontfix` | Kept as it is; the Follow-up says who chose and where |
| `duplicate <entry>#<ID>` | The same as an earlier finding, for example `2026-12-20-first-session#F3` |
| `question Q<n>` | Waiting on treemom's answer to that question |

## Format

    # <session in a few words>

    | Field | Value |
    | --- | --- |
    | Build version | <version of the `game` package, as shown in the main menu> |
    | Commit | <short hash the build was made from> |
    | Platforms | <Windows, Linux, or both> |
    | Mode | <online match, match against the AI, replay, sandbox or bench scene> |
    | Players | <tester-1, tester-2...> |
    | Evidence | <file names only, or "none"> |

    | ID | Kind | Area | Severity | What was seen | Status | Follow-up |
    | --- | --- | --- | --- | --- | --- | --- |
    | F1 | <code> | <crate, or a screen as headed in SPECS.md 10.2 to 10.12> | <sev1 to sev4> | <one sentence, quoting a code where there is one> | <code> | <PR, balance entry, Q number, or "none"> |

The modes are those of `SPECS.md`: an online match (7.3), a match against the AI (4.3), a replay (`--replay`, 13.3), the sandbox (13.7, debug tools on) and the bench scene (9.3).
