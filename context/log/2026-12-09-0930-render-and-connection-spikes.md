# Rendering-speed and connection spikes: first results

- Date and who: 2026-12-09 UTC, Claude (cloud session and a remote session on treemom's PC), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/3, `claude/design-phase`
- Input: treemom approved running the two missing measurements on her machine, the connection test locally first.
- Changed: added `spikes/render-speed` (wgpu 30.0.2, winit 0.30.13) and `spikes/transport-connect` (iroh 1.6.0), each with a README holding method and results. Quoted the results in `context/design/rendering.md`, `networking-transport.md` and the design index.
- Verified: both spikes built with `cargo build --release --locked` in the cloud (rustc 1.97.0) and on the Windows PC (rustc 1.94.1). `cargo test --release` in `spikes/render-speed` validates the shader (1 test). The render spike ran four times on the PC (window and offscreen, integrated and discrete graphics); the connection spike ran host and join on the PC. `python3 context/check.py` exit 0. Not run: the connection spike between two different networks; the render spike on the reference machine, on Direct3D 12 or on Linux with a real graphics device.
- Open: the two-network connection run (treemom's PC on her home network, a second laptop on a phone hotspot). When it is in, add it to the spike README and to `networking-transport.md` in a new piece of work. The PC holds a detached worktree `.spike-worktree` with both builds; remove it with `git worktree remove` when the test is done.
