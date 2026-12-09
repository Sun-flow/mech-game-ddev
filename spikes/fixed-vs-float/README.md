# Spike: fixed-point against float

- **Question:** for the simulation's arithmetic, what do 32-bit floats and Q16.16 fixed-point cost, and does each give bit-identical results across builds and machines?
- **Date:** 2026-12-09
- **Machine:** Linux cloud container, 4 virtual cores of an Intel Xeon at 2.30 GHz, 15 GB RAM, rustc 1.97.0, `cargo run --release`. Second machine: a Windows 11 laptop (16-core x86-64 processor; model not recorded here, to keep machine details out of the repository), rustc 1.94.1 with the MSVC toolchain, run through a Remote Control session on 2026-12-09.
- **Run:** `cargo run --release` in this folder; also `cargo run` (debug) and `RUSTFLAGS="-C target-cpu=native" cargo run --release --target-dir target-native`. No dependencies.

## Method

The same kernel is written twice: 5,000 units for 600 ticks, each chasing a moving target (subtract, square, square root, divide, multiply, add), taking damage with armour and a percentage bonus, and being pushed away from a neighbour. One version uses `f32`; the other uses `i32` in Q16.16 with 64-bit intermediates and an integer square root. Each prints its time per tick and an FNV-1a digest of every unit's final position and HP. A third digest covers the float library functions `sin`, `cos`, `ln`, `atan2` and `powf`, which are not required by IEEE 754 to round the same way everywhere.

## Result

| Build (Linux x86-64) | f32 digest | f32 ms per tick | Q16.16 digest | Q16.16 ms per tick | Library maths digest |
| --- | --- | --- | --- | --- | --- |
| release | 9b503b61813c5a9e | 0.022 | 0267794cfbd5a8c5 | 0.233 | ffaad108a5722a4d |
| debug | 9b503b61813c5a9e | 0.204 | 0267794cfbd5a8c5 | 0.701 | ffaad108a5722a4d |
| release, target-cpu=native | 9b503b61813c5a9e | 0.033 | 0267794cfbd5a8c5 | 0.224 | ffaad108a5722a4d |

| Build (Windows x86-64, MSVC) | f32 digest | f32 ms per tick | Q16.16 digest | Q16.16 ms per tick | Library maths digest |
| --- | --- | --- | --- | --- | --- |
| release | 9b503b61813c5a9e | 0.014 | 0267794cfbd5a8c5 | 0.192 | **8be7b31bfa6a42c7** |
| debug | 9b503b61813c5a9e | 0.187 | 0267794cfbd5a8c5 | 0.558 | **8be7b31bfa6a42c7** |

## What it shows

- Arithmetic cost is not the bottleneck either way: for 5,000 units the kernel takes 0.02 ms per tick in floats and 0.23 ms in fixed-point, against a 16.7 ms tick. Fixed-point is about ten times slower here, almost all of it the 64-bit square root and division.
- On one platform, float results did not change with optimization level or CPU-specific code generation: Rust does not reorder float operations or fuse multiply-adds on its own.
- Fixed-point results are integers and cannot differ between machines.
- **Basic float arithmetic matched bit for bit between Linux and Windows,** across two compiler versions (1.97.0 and 1.94.1), two CPUs and two build modes: add, subtract, multiply, divide, square root, comparisons and `max`.
- **Float library functions did not match:** the digest of `sin`, `cos`, `ln`, `atan2` and `powf` differs between Linux and Windows. Any use of them inside the simulation would desync a Windows player from a Linux player.

## Limits

Two x86-64 machines only; no ARM, no 32-bit target, no other compiler back end. The float result holds only while every operation in the simulation is one that IEEE 754 defines exactly and the compiler is not allowed to rearrange; nothing in the type system enforces that, whereas a fixed-point type cannot call `sin` by accident. The kernel is a stand-in, not the real simulation.
