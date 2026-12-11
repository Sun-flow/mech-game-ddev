# Package 35: measurements on treemom's PC

- Date and who: 2026-12-11, Claude (Opus 5.5), through a remote session on treemom's Windows laptop that she approved; no commits or pushes from that machine.
- PR and branch: pull request "Package 35: record the measurements made on treemom's PC", `claude/project-thread-91qg0s`.
- Input: the items PR 84 left open: budgets 5 to 7 on integrated graphics, the OpenGL memory saw, the host's events file.
- Changed: `context/deliverables/final-review.md`, Results: the budgets on integrated graphics, the OpenGL table, the events-file explanation.
- Verified: bench scene at `0dd17c5` with `WGPU_POWER_PREF=low`: Vulkan p95 2.166 ms, with camera 1.510 ms, memory at most 309 MB, all ok, diagnostics line names the integrated adapter; OpenGL with and without the frame bound (at `9670245`) saws to 664 to 737 MB either way. Two starts of one instance write two `app_started` lines. `python3 context/check.py`: passes.
- Open: the frames-in-flight bound (a3c86bd, 2703ae4) had no measured effect; whether to keep it is the build thread's call. Not run: any budget on a machine of the reference class; the rest listed under "Not run" in the Results.
