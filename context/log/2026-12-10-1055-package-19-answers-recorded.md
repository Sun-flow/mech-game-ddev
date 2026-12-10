# treemom's answers on package 19's readings recorded and written into the spec (Q95 to Q99)

- Date and who: 2026-12-10 UTC, Claude (an Opus agent, cloud session), for treemom
- PR and branch: pull request not opened yet, `claude/project-thread-rq6hjq`
- Input: treemom's answers on the decision page "Package 19: choices the spec left open", five rows from pull request 40 (package 19, proof of the simulation), read at 10:52 UTC. All five approved as proposed, with no notes.
- Changed:
  - `context/decisions/2026-12-10-package-19-readings.md`: new note with her five answers and what follows from each.
  - `context/open-questions.md`: rows Q95 to Q99 added to Answered; the sentence above the Open table now says everything up to Q99 apart from Q81 and Q83 to Q85 is answered. Those four stay open.
  - `context/setup.md`: a gotcha: in a shallow clone `check.py` reports false commit-order failures; run `git fetch --unshallow origin` first.
  - `SPECS.md`, in a commit of its own: `ffa-5000` is golden, pinned over its first 300 ticks like `duel-2000` (13.8; Q95); the output of `mech-harness scenario` and of `--list`, and the golden file as every scenario's output in the order of `--list` (13.5, 13.8; Q96); usage texts of the harness and the benchmark to the error stream, an unknown scenario name gives status 2, a budget that is over gives status 1 (9.3, 13.1, 13.5; Q97); the digests committed from Linux, the Windows CI job of the same pull request as the comparison of the two systems, and the interim third job of 13.9 replaced by each runner's comparison with the committed file (13.8, 13.9; Q98); "every tech in use" as owned and fielded in a small scenario, with a tech whose effect is an event of its own seen to fire (13.8; Q99). Decision A102 and the index by source. No rule renumbered; no wave or package number changed.
  - No definition-of-done item changed: HR9's check, that the golden digests match on Windows and Linux, holds when both match the same committed file.
- Verified: `python3 context/check.py`, all checks passed, after each of the four commits. The cargo gate was not run: documents only, no Rust file changed. Drafted by one Opus agent, with no second reader.
- Open: Q81 and Q83 to Q85, as before. Pull request 40 itself is not merged yet; its code already follows these answers.
