# Apply treemom's package 28 answers to the battlefield drawing

- Branch: `claude/project-thread-q9ydt2`, restarted from `claude/project-thread-rq6hjq` (pull request 62, which records Q205 to Q212 and decision A112) and stacked on it until it merges; then `origin/main` is merged in and the pull request targets `main`. PR: not opened yet.
- State: branch claimed.
- Next action: interface change first, in a commit of its own: `render::look::WorldColours` gains the world colours of SPECS 12.12 (outside the arena, arena edge, grid, light marks, three debug colours) and `render::frame::PlanningColours` gains the focus ring colour of the selection; then tests first, then `crates/render/src/world/` reads them (palette constants go) and paints the outside of the arena `#14171C` with the edge kept (Q207). Standard tier: one Opus agent at high effort. The placement ghost is left to branch `claude/project-thread-6yx7wl`.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: branch cut from origin/claude/project-thread-rq6hjq at ad33205, 2026-12-11.
