# The Chaff at the longer pace and the true DPS: treemom's answers to Q478 to Q480

- Date and who: 2026-12-26, a cloud session of an agent, run for treemom.
- PR and branch: the pull request of `claude/project-thread-h7j5dn`, the same as the [longer battles](2026-12-25-0930-longer-battles-and-larger-boards.md), reopened after its closing commit.
- Input: treemom's answers on the decision page of 2026-12-26 and in the project thread: fix the Chaff and leave the Summoner for now, then "let's try out 45 damage on chaff, with 100 speed. ship it for 0.7.0"; the benchmark runs become 60 seconds after 0.7.0; a level's gain in DPS shows "the true value" ([decision](../decisions/2026-12-26-chaff-and-true-dps.md), A257, A258).
- Changed:
  - `SPECS.md`, first: the Chaff's row of 12.1 (damage 45, move speed 100), 12.13 and worked examples 1 and 7; 12.16, ten numbers of the AI's counter table, all the Chaff's; 12.19, the AI's tech worths measured again, 60 of 103 numbers, with the burn of A256; 10.1 and 10.5, DPS with one decimal at least and three at most and a level's gain taken before rounding.
  - `crates/sim/src/data/`: `units.rs`, `roles.rs`, `tech_worth.rs`.
  - `crates/sim/src/scenario/golden.rs`: the path of `beacon-1` ends 15 inside the line of the block's right side; with the new Chaff no fight drew a follower behind the block, so nothing showed it following the field round it.
  - `crates/ui/src/screens/build/info_box.rs`: DPS as section 10.5 has it; a stored rate within 2 raw units of the thousandths it is written with counts as them, so the Sentinel shows 34.0 and not 33.999.
  - Tests of `sim`, `ai`, `ui` and `harness`: each pinned number worked out again from the spec; three boards of the AI's tests changed so that each still shows what its test's name says, and one more assertion shows a tech at a level's own rate.
    In the harness's verify tests, one Chaff of the match that ends with both players out stands further left in round 12, so that the round 14 timeout again puts both out (life points 2 and 31 before it, -1 and -6 after).
  - The card balance pass's branch is merged in again, with A256 (burning 30 a second, Flame Lance 100 from round 3); section 12.19 and `tech_worth.rs` settled by hand.
    It has merged since, and `main` is merged in.
  - Q478 to Q480 leave `open-questions/` for [the answered rows](../questions-answered/2026-12-25-0930-longer-battles-and-larger-boards.md); `todo.md`, "Later": the benchmark runs of 1,800 ticks.
- Player-facing: [patch notes](../../patch-notes/2026-12-25-0930-longer-battles-and-larger-boards.md): two more rows, Changed: Balance one, Screens one.
- Compatibility: sim
- Verified, on Linux:
  - `cargo fmt --check` and clippy pass.
  - `cargo test --workspace`, once: 4,226 passed, 1 failed, 2 ignored. The one failure was the both-out match above; its file passes since (10 tests).
  - `python3 context/check.py` passes.
  - `mech-harness balance`, with a build that took the Chaff's numbers from the environment, at 30, 45, 50 and 60 damage: the counter suite meets 21 of 25 checks (18 before), `mixes --seeds 300` has the Chaff at -1.7 for each 100 gold (-3.3), and alone it loses only to the Sentinel and the Bruiser; the reports are the project's files `balance/chaff-2026-12-26/` ([balance entry](../balance/2026-12-26-chaff-damage-and-speed.md)).
  - `cargo run --release -p bench`: every line ok; `summoners-200` has its slowest tick at 10.3 ms of 16.
  - Not run: `python3 context/golden_digests.py` and Windows, both left to the pull request's checks (treemom, project thread, 2026-12-26: a branch tests what it touched and GitHub runs the whole suite); the game on a screen with the new DPS.
- Open:
  - Four counter checks are still missed: `striker-v-summoner`, `echo-v-summoner`, `summoner-v-sniper` and `dragoon-v-ranger`. treemom leaves the Summoner "for now", and named taking power out of its first group as a way to weaken it later.
  - Alone, at equal gold, the Chaff now also beats the Dragoon, the Berserker and the Echo; she chose 45 with that before her.
  - The card worths of section 12.18 are still measured at the old pace; the card balance thread measures them again once both branches are in.
