# Make the code match the reshaped duel arena (960 along x by 1,680 along y)

- Branch: `claude/project-thread-czu61w`. PR: not opened yet.
- State: branch cut from `origin/main`; the spec change (decision A98, answer to Q62) is merged in from `claude/project-thread-kqpm8f` (pull request 13, not merged yet), and package 18 from `claude/project-thread-2pv58l` (pull request 32, not merged yet). This branch is stacked on both.
- Next action: change `crates/sim/src/data/layouts.rs` and every test that hard-codes the old duel shape, to `SPECS.md` sections 8.2, 9.3 and 12.5 as pull request 13 changes them; `test-8` is not changed; no signature changes.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py` on `origin/main`, 2026-12-10 UTC.
