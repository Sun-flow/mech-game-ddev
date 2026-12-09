# Spike: drawing speed for 1000s of instanced flat shapes

- **Question:** how long does a frame take when wgpu draws every unit and projectile as one instance of a flat shape, at the unit counts the game is sized for?
- **Date:** 2026-12-09
- **Machine:** a Windows 11 laptop with both integrated and discrete graphics (16-core x86-64 processor; models not recorded here, to keep machine details out of the repository), rustc 1.94.1 (MSVC), Vulkan backend. Also smoke-run on the Linux cloud container with a software renderer, only to prove the pipeline and shader work; those timings mean nothing.
- **Run:** `cargo run --release --locked` in this folder opens a window, runs six phases of 4 seconds (1 second warm-up, 3 measured) and closes by itself. `--low-power` asks for the power-saving graphics device. `--offscreen` draws into a texture with no window and waits for the device after every frame. `cargo test --release` validates the shader without a graphics device.
- **Versions:** `wgpu` 30.0.2, `winit` 0.30.13 (the versions the design notes propose).

## Method

One render pipeline and one draw call per frame. Each unit is one instanced quad (40 bytes: position, half size, rotation, colour, shape, team, health); the fragment shader cuts one of five shapes out of the quad with an outline, a health tint and a stripe pattern for the second team. Each unit also has one small projectile, so instances are twice the units. Every frame the CPU recomputes every instance (standing in for interpolation between ticks) and uploads the whole buffer. The window is 1920 x 1080 with vertical sync off (`Immediate` presentation), the arena fitted to the window; one phase zooms in three times. Frame time is the interval between frames.

Not included: the interface, text, effects, health bars as separate shapes, and the simulation itself.

## Result

Window, vertical sync off, milliseconds per frame:

| Units | Instances | Zoom | Integrated: mean | Integrated: p99 | Integrated: max | Discrete: mean | Discrete: p99 | Discrete: max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2,000 | 4,000 | 1x | 2.32 | 5.96 | 7.93 | 0.71 | 2.49 | 22.23 |
| 5,000 | 10,000 | 1x | 2.74 | 7.29 | 9.46 | 0.70 | 2.40 | 3.85 |
| 10,000 | 20,000 | 1x | 3.64 | 8.95 | 9.91 | 0.71 | 2.26 | 3.77 |
| 20,000 | 40,000 | 1x | 5.40 | 11.86 | 16.67 | 0.87 | 1.42 | 1.94 |
| 5,000 | 10,000 | 3x | 2.40 | 6.35 | 8.33 | 0.69 | 1.81 | 3.09 |
| 50,000 | 100,000 | 1x | 9.89 | 19.10 | 20.84 | 1.81 | 3.22 | 4.12 |

The single 22 ms frame on the discrete device is in the first measured phase, right after the window opened.

Offscreen (no window, waiting for the device after every frame), mean milliseconds per frame, with the CPU share (recompute, upload, encode, submit) in brackets:

| Units | Integrated | Discrete |
| --- | --- | --- |
| 2,000 | 1.41 (0.20) | 0.20 (0.10) |
| 5,000 | 1.47 (0.23) | 0.34 (0.18) |
| 10,000 | 2.20 (0.33) | 0.58 (0.33) |
| 20,000 | 3.45 (0.56) | 1.07 (0.67) |
| 50,000 | 8.03 (1.26) | 2.88 (2.04) |

## What it means

- At the design target (5,000 units plus their projectiles) the integrated device draws a frame in 2.7 ms on average and under 7.3 ms for 99% of frames, against 16.7 ms for 60 frames per second. The first-milestone target of 2,000 units takes 2.3 ms.
- Cost grows gently with unit count: ten times the units (5,000 to 50,000) costs under four times the frame time on the integrated device.
- The CPU side of drawing is small: about 0.2 ms per frame at 5,000 units.
- One instanced pipeline is enough; nothing here needs batching tricks or culling.

## Limits

- The integrated device in this laptop is newer than the reference machine in the spec's performance budget (a desktop from about 2018 with integrated graphics). This result shows wide headroom, not a pass on that machine. The build benchmark must be run on the reference machine or a stated equivalent.
- One machine, one driver, Vulkan only. Direct3D 12 and Linux were not measured.
- Shapes only, as listed under Method.
