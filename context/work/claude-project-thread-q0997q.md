# The benchmark runs last 60 seconds of battle (Q478)

- Branch: `claude/project-thread-q0997q`. PR: not opened yet.
- State: 1,800-tick runs tried in a cloud container; the code change is not committed yet.
- Next action: `SPECS.md` 9.3 and 16.9, then `sim`'s `scenario/benchmark.rs` and its tests.
- Sim: no
- Numbers: A268
- Tried and ruled out: one quick saving for `summoners-200`: its instructions are spread over targets, fields and movement, with no single place to cut.
- Waiting on treemom: nothing
- Last verified: `mech-bench` on `main`, every line ok, 2027-01-01
