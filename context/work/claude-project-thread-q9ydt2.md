# Add the look files: the palette and the look rules

- Branch: `claude/project-thread-q9ydt2`, restarted after pull request 70 (the painter's colours in the tables) merged; written locally on top of 70 meanwhile. PR: not opened yet.
- State: branch claimed.
- Next action: tests first in `render` and `ui` that read `look/palette.toml` and compare it with each crate's colour tables; then `look/palette.toml` (team colours 12.6, interface and world colours 12.12, tier stripes, by the spec tables' names) and `look/rules.md` (the look rules that are not numbers, each pointing to its spec section); `toml` as a development-only dependency of `render` and `ui` (SPECS 5.1, decision A114). Standard tier: one Opus agent at high effort.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: written on top of pull request 70's head 3f08883, 2026-12-11.
