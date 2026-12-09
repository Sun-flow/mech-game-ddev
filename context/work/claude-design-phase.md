# Run the connection spike between treemom's PC and a cloud machine

- Branch: `claude/design-phase`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/3 (Gate 2, open).
- State: the two-network run with a second laptop on a phone hotspot was not completed (the laptop's Smart App Control refused the unsigned program; treemom could not continue that evening). The cloud container cannot stand in: its network refuses the relay address. treemom suggested a cloud server (2026-12-09), so a GitHub Actions runner hosts and her PC joins through a remote session.
- Next action: push the temporary workflow `.github/workflows/spike-transport-connect.yml`, read the invite code from the run, run `join` on the PC, record both reports in `spikes/transport-connect/README.md` and `context/design/networking-transport.md`. Then delete the workflow in the same piece of work: it must not reach `main` (CI arrives with the first build pull request, per the build and packaging decision). Add an open question about signing Windows builds.
- Tried and ruled out: joining from the cloud container (relay address refused by its network policy, no direct internet path).
- Waiting on treemom: nothing; her PC has to stay on during the run.
- Last verified: `python3 context/check.py` exit 0 before this work file was added, 2026-12-09 UTC.
