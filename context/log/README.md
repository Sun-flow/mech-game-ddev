# Log

One entry per merged piece of work.
Entries replace the old changelog and handoff notes.

- **Name:** `YYYY-MM-DD-HHMM-<slug>.md`, the UTC time the entry was written, slug in lower-case letters, digits and hyphens.
- **Added** in the branch's closing commit, which also deletes the work file.
- **Never edited once merged.** A correction is a new entry.
- Nothing keeps a list of entries, so parallel branches never conflict.
  `ls context/log` is the index.
- **Player-facing and Compatibility** were added on 2026-12-11; entries already merged then do not carry them.

## Format

    # <what this work did>

    - Date and who: <UTC date>, <who did the work>
    - PR and branch: <link>, `<branch>`
    - Input: <what was asked, and by which message or decision>
    - Changed: <files and what changed in them>
    - Player-facing: <"none", or the file of `patch-notes/` this branch adds, named like this entry, and its rows in short>
    - Compatibility: <"none", or any of the codes below>
    - Verified: <each command and its result; what was not run>
    - Open: <what is left, questions raised>

## Compatibility codes

Each code names one thing that an older build or an older file can no longer work with after the change.
Only the protocol and the settings file have a version number of their own; for the rest, the game version (`[workspace.package]` of the root `Cargo.toml`) is what tells builds apart, so a change with any code ships only in a new game version ([../releases/](../releases/README.md)).

| Code | What changed | Where (`SPECS.md`) |
| --- | --- | --- |
| `sim` | The battle result for the same inputs: golden digests change, old match files replay differently, an older build disagrees in a match | `crates/sim`; the work file says `Sim: yes` (6, 12, 13.8) |
| `protocol` | A message, field or order; `PROTOCOL_VERSION` is raised | `crates/protocol/src/envelope.rs` (R7.2) |
| `invite` | The invite code's text; an older build reads it as an invalid invite, not as another version | `INVITE_PREFIX` in `crates/protocol/src/invite.rs` (R7.5) |
| `match-file` | The match file's layout | `crates/protocol/src/match_file.rs` (13.3) |
| `settings` | The settings file's keys or meaning; `FILE_VERSION` is raised | `crates/settings/src/values.rs` (12.11) |
| `events` | An event name, field or value of the game event log | `crates/protocol/src/event.rs` (13.2) |
| `report` | The mismatch report's fields | `crates/protocol/src/report.rs` (13.4) |
