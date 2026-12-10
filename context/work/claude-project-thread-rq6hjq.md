# Build package 1: the workspace and the core interfaces

- Branch: `claude/project-thread-rq6hjq`. PR: not opened yet.
- State: claimed. Nothing written yet. This is package 1 of the build plan in `SPECS.md` section 15.6 (tier Deep): the Cargo workspace with pinned versions and the CI workflow; the public types, traits and function signatures, with no behaviour, of `sim`, `protocol`, `net`, `settings`, `camera` and `gamelog`; the module layout of `sim` and `net`; the tick as one function per step.
- Next action: write the workspace and the interfaces, then have a second agent read the diff against the package's sections.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10.
