# The AI builder, stage 1: a rule-based builder with difficulty levels

- Branch: `claude/project-thread-nj45jc`. PR: not opened yet.
- State: treemom approved the staged plan on 2026-12-21 and answered Q413 to Q425 on a page the same day; the answers are recorded (decision note, answered rows, A191, brief B0.14, UN12 and UN27).
- Next action: write `SPECS.md` section 19 from those answers in a commit of its own, then close out and open the spec pull request. The build (packages 62 to 64) is separate work, after the merge.
- Sim: no. The AI's plans are inputs; the battle result for the same inputs does not change.
- Numbers: A191, Q413 to Q425
- Tried and ruled out: rewriting section 8.12 and every line that names the builder setting in place; section 19 says what changes and the packages move the text, as section 17 did.
- Waiting on treemom: the readings section 19 marks, in the pull request.
- Last verified: `python3 context/check.py`, 2026-12-21.
