# Build and publish releases with GitHub Actions

- Branch: `claude/project-thread-gwvcjp`. PR: not opened yet.
- State: claimed; plan is a tag-triggered workflow `.github/workflows/release.yml` that builds, packs, starts and publishes both zips, and `context/release.py` that prepares the release pull request and pushes the tag.
- Next action: spec 13.9 first, alone; then the workflow and the script.
- Sim: no
- Numbers: none
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-16.
