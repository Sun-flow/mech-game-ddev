# Package 65: the base of the reinforcement cards

- Branch: `claude/project-thread-x1acr6`. PR: not opened yet.
- State: claimed; nothing written yet.
  The package is row 65 of `SPECS.md` 20.14: the card table as data, the offer's draw, the plan's fields and step 0, held cards in the match state, costs and the skip, `paid` and refunds, the settings, the protocol version and the match file.
- Next action: move the rules this package builds from section 20 into sections 4.4, 7.2, 8.9, 12 and 13.3 in a commit of their own, then the code in `sim`, `protocol` and `session`.
- Sim: no
  The battle result for the same battle inputs does not change; plan checking and the match state do.
  `python3 context/golden_digests.py` confirms it before the pull request.
- Numbers: none
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py` passes on `main` at `0a86cb4`, 2026-12-22.
