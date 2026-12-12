# Minimum range shown in red beside the range circles

- Date and who: 2026-12-12, Claude (Opus) in the project thread "Show unit range circles"
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/101, `claude/project-thread-dhh4d3`
- Input: treemom on the three readings of A128 (project chat, 2026-12-12 01:28 UTC): one outline per pack and the light marks colour stand; minimum range gets "a red outline with semi-transparent fill"
- Changed: `SPECS.md` A128, 10.5, 10.6 and a new world colour in 12.12, minimum range `#FF4D4D`; the decision note and UI13; `look/palette.toml`. `ui` reports each pack's minimum range with its range. `render` fills the ground within it once (`Canvas::filled_union`) at a quarter of full opacity and outlines it with a solid line, one outline per pack, under the units; in battle for the carded unit. Also merged `main` with the Units guide (PR 100): the range uses its `panel::player_techs`.
- Player-facing: the range circles row in Unreleased now names the red area
- Compatibility: none
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test` 2,384 passed, 0 failed, 2 ignored (Linux, 2026-12-12); new tests: a pack's minimum range area (render), a carded Sniper's (render), the Artillery's 150 reported by the Build screen (ui). Not seen on screen.
- Open: our readings of the colour's value and the fill's opacity
