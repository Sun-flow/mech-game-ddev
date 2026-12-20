# Work files

One file per branch in flight.
It tells the next session what the branch is for and where it stopped.

- **Name:** the branch name with every character other than a letter, digit, `.`, `_` or `-` replaced by `-`, plus `.md`.
  Branch `claude/camera-notes` gives `claude-camera-notes.md`.
- **Added** in the branch's first commit, and pushed at once: that is how work is claimed.
- **Only its own branch edits it.**
- **Deleted** in the branch's closing commit, the same commit that adds the log entry.
  No work file reaches `main`.
- **Numbers** are claimed here first, and **Sim** says from the claim whether the branch changes the simulation (setup.md, "Parallel branches").
- About 300 words.

## Format

    # <goal in plain words>

    - Branch: `<name>`. PR: <link or "not opened yet">.
    - State: <what is done>
    - Next action: <the one next step>
    - Sim: <"yes" if the branch changes the battle result for the same inputs (golden digests, `SPECS.md` 13.8), else "no">
    - Numbers: <the decision (A) and question (Q) numbers this branch reserves, the next free ones that `check.py` prints, as a list or a range with "to", or "none"; a package's own questions (`P52.1`) are not listed>
    - Tried and ruled out: <approaches that failed, and why>
    - Waiting on treemom: <questions or decisions, or "nothing">
    - Last verified: <command, result, UTC date>
