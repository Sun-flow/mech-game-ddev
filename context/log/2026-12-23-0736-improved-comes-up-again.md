# A template card comes up again for other kinds

- Date and who: 2026-12-23, an agent session for treemom
- PR and branch: [pull request 202](https://github.com/Sun-flow/mech-game-ddev/pull/202), `claude/project-thread-x1acr6`
- Input: treemom's answer to P65.3 in the project thread on 2026-12-23.
- Changed: the decision note, A235, the answered row, and R20.3's bullet in `SPECS.md` section 8.9 with her words. No code: package 65 built it this way, with the test `r20_7_a_template_leaves_the_pool_only_with_the_kind_it_is_held_with`.
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/check.py` passed. The tests were not run, as no code or data table changed.
- Open: P65.2 and P65.5 still wait for treemom, each built as its default.
