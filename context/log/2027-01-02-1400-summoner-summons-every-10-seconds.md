# The Summoner summons every 10 seconds, and Swift Summoning takes a second off per level

- Date and who: 2027-01-02, a cloud session (Fable) in the project thread "Tone down the Summoner's spawn rate"
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/231, `claude/project-thread-dloib8`
- Input: treemom, project thread, 2027-01-02: "summoner seems overturned, we should increase the base spawn time and add a tech with 3 levels that takes 1 second off the spawn time. let's start with 10s spawn instead of 7 and see how it fares." ([decision note](../decisions/2027-01-02-summoner-summoning-time.md), A281)
- Changed: `SPECS.md` first (R8.1, R21.14, sections 6.5, 7.2, 9.3, 10.4, 10.5, 10.15, 12.3, 12.4, 12.16, 12.19, AC12, AC140).
  `crates/sim`: `Tech::SwiftSummoning` (53) in `data/techs.rs` and `data/tech_levels.rs`, `summon_ticks` 300 and `swift_summoning_ticks` 30 with `RuleConstants::summoning_ticks` in `data/constants.rs`, the timer's restart in `summon/thralls.rs`, the counter table in `data/roles.rs`, the Summoner's worths in `data/tech_worth.rs`.
  `crates/ui`: the tech's name, two effect texts and letters "Sw"; the info box's line shows the pack owner's time (`summons_words`); the Units guide says ten seconds.
  Tests of `sim`, `ai`, `ui` and `protocol` that pinned 210 ticks, 52 techs, 219 purchases or the old worths now pin the spec's new values; two AI tests use Hardened Frame where Armour's second level fell under the least rate of 50.
- Player-facing: [patch-notes/2027-01-02-1400-summoner-summons-every-10-seconds.md](../../patch-notes/2027-01-02-1400-summoner-summons-every-10-seconds.md): the 10 seconds, the new tech, and that this version cannot join an earlier one.
- Compatibility: `sim` (and a tech field now allows 53, as the Summoner's techs did without a new protocol version: the game version tells builds apart).
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run --workspace` for `sim`, `ai`, `ui`, `protocol`, `harness`, `bench`, `session` and `game`: 3,785 passed.
  `mech-harness balance` matrix, counters, mixes at 2,000 and 4,000 gold and techs, before and after (balance entry).
  `mech-bench summoners-200` in the cloud: average 4.9 ms, slowest 13.7 ms, digest 0.9 ms, all inside their limits.
  Not run: the whole suite and the golden digest comparison, which are GitHub's; the game on a screen.
- Open: Q484 (the tech's name and text, and that each level takes a whole second). "See how it fares": the 10 seconds is a first number to look at again after play. The next release needs a new game version.
