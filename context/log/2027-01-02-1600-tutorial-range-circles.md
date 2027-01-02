# The tutorial explains the range circles

- Date and who: 2027-01-02, Claude (Opus 5.6) for treemom
- PR and branch: the pull request of branch `claude/project-thread-pa4maq`
- Input: a playtester's feedback ([entry](../playtests/2027-01-02-range-circles-and-cards.md), F1) and treemom, project chat, 2027-01-02: "range circles can be explained, let's save the cards/techs issue for later." ([decision note](../decisions/2027-01-02-tutorial-range-circles.md); A289)
- Changed:
  - `SPECS.md` 10.17: step 7, "The range key", so the steps from Lock in on count one higher, fifteen in all; step 6 no longer names the circle; 10.8 and AC116 for the count. `definition-of-done.md` UI26; the step numbers of `open-questions/P61.md`.
  - `ui`: the step, its two marked rows, with the kinds that have a minimum range looked up in the unit table; the dashed circle of the stat icons is now in the shared controls.
  - `render`: the two opacities of the range circles moved to the look table, where the tutorial's marks read them; nothing is drawn differently.
- Player-facing: [patch-notes/2027-01-02-1600-tutorial-range-circles.md](../../patch-notes/2027-01-02-1600-tutorial-range-circles.md): the new step.
- Compatibility: none
- Verified:
  - `cargo nextest run -p ui -p render -p game`, filtered to the coach, text, look, planning, battle, tutorial and button tests: 239 run, 236 passed; the 3 that failed counted the old number of steps or texts, and pass after the correction. The whole suite is GitHub's (A259).
  - New tests: the range key's rows and the kinds they name; step 7 keeps the selection, has no check box and ends only with "Next"; a Lock in does not pass it. The accessibility checks cover step 7 at every scale.
  - `cargo clippy -p ui -p render --all-targets -- -D warnings`, `cargo fmt --check` and `python3 context/check.py` pass.
  - Seen on a virtual display at 1280 by 720, from the start of the tutorial to step 7, with a Chaff pack and with a Sniper selected.
- Found on the way: the Battle screen's accessibility check of "Leave the tutorial?" was set to the Lock in step, which that screen does not show; it is set to the battle's step now, and passes.
- After the first version: treemom gave the two definitions in her own words (2027-01-02 16:08 UTC), which the rows now use.
- Open: F2, cards that overlap with techs, waits for treemom.
