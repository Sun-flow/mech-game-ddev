# Package 68: the variant cards in battle

- Branch: `claude/project-thread-no2vuq`. PR: not opened yet.
- State: claimed; nothing built.
- Next action: move R20.26 to R20.30 of `SPECS.md` 20.9 (and their part of R20.22) into sections 6.5, 6.6, 8.4, 8.5 and 8.6, then the code in `crates/sim`.
  The held cards in the battle state's header (R20.19) are package 67's; this branch merges that commit.
- Sim: yes
- Numbers: none; this package's own questions are P68.1 on.
- Tried and ruled out: nothing.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py` on `main` at `792c3bad`, passed, 2026-12-22.
