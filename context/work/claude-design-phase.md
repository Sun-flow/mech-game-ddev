# Close the two evidence gaps: rendering speed and a real two-network connection

- Branch: `claude/design-phase`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/3 (Gate 2, open).
- State: treemom approved running both measurements on her machine (2026-12-09), the connection test locally first, then between her PC and a laptop on a phone hotspot. Two new spikes: `spikes/render-speed` (wgpu 30, instanced shapes, window or `--offscreen`) and `spikes/transport-connect` (iroh 1.6, `host`, `join <code>`, `selftest`). Both build in the cloud; the shader validates; the offscreen mode runs on a software renderer; the connection self-test passes without reaching a relay.
- Next action: build and run both on treemom's PC through a remote session; write each spike's README with the results; quote them in `context/design/rendering.md`, `networking-transport.md` and the index.
- Tried and ruled out: running the window mode in the cloud (no display libraries); using the cloud machine as the second network (it cannot reach relays).
- Waiting on treemom: running `join` on the second laptop when asked.
- Last verified: `python3 context/check.py` exit 0 before this work file was added, 2026-12-09 UTC.
