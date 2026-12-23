# Package 77: Necromancy, Acidic Retort and Healing Spawns, the Summoner's techs

- Date and who: 2026-12-23, Claude (Opus 5.6 at high effort, in Fable's place as treemom allowed) for treemom; the diff read a second time by Opus at high effort
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/201, `claude/project-thread-voepcn`, built on package 76's branch; it reaches `main` through https://github.com/Sun-flow/mech-game-ddev/pull/200
- Input: treemom's tech list of 2026-12-22 (brief B0.22), her answers in the [decision note](../decisions/2026-12-22-new-techs-and-summoner.md), and her choice that a raised unit rises only once ([decision note](../decisions/2026-12-23-raised-units-rise-once.md), A232); `SPECS.md` section 21, package 77.
- Changed: `SPECS.md`: the rules of the three techs, with effects 6 to 8 of R8.10, techs 49 to 51 in section 12.3, and the new fields of a unit and a ground.
  `crates/sim`: `summon/necromancy.rs` (soul essence and the copy), `summon/spawn_deaths.rs` (the explosion, its acid ground and the heal), the acid's armour and damage in `attack/damage.rs` and `ground/standing.rs`, the three rows of `data/techs.rs`; golden scenario `summoners-1`.
  `crates/ui`: the names, effects and letters its arrays need.
  `context/check.py`: check 15 no longer takes the rows a stacked branch carries from the branch below it for a second claim.
- Player-facing: `patch-notes/2026-12-23-0705-package-77-summoner-techs.md`: three New techs.
- Compatibility: sim
- Verified: on this branch before it was merged with `main` (Linux, 2026-12-23): `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace --locked`, 4,091 passed, 0 failed, 2 ignored; `mech-bench` within every budget (budget 13: 11.782 of 12 ms).
  Golden results against package 76's branch: 85 of 86 lines equal; `techs-summoner`, whose player owns the new techs, ends differently, as it should.
  With 20 Summoners a side, copies of copies reached 25,148 units before A232, and 229 after it.
  Not run: Windows by hand; budgets 1 to 4 with 100 Summoners a side (package 79).
- Open: nothing; P77.2 to P77.6 were answered before the merge ([entry](2026-12-23-0820-summoner-open-points.md)).
