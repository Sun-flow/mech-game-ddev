# Cut work that is done and not used, or done more than once

- Branch: `claude/project-thread-2nxi8c`. PR: not opened yet.
- State: profiled the tick, a whole match of AI players and the tests of `ui` and `session`; two changes that leave every result the same are ready.
- Next action: the uniform grid's cell at 100 (spec first), then the drop spot's search; close and open the pull request.
- Sim: no
- Numbers: none
- Tried and ruled out: grid cells of 150 gain little over 100 in a small battle and nothing in a crowd.
- Waiting on treemom: whether the state digest may leave out the distance fields' cells (it changes every digest).
- Last verified: `cargo test -p session --lib draft::plan::drop`, 23 passed, 2026-12-27
