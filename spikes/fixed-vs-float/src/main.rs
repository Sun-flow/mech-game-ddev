//! Spike: the same movement-and-damage kernel in f32 and in Q16.16 fixed
//! point. Prints time per tick and a digest of the final state, so the
//! digests can be compared between builds, compilers and machines.
//! Throwaway code: see README.md.

use std::hint::black_box;
use std::time::Instant;

const UNITS: usize = 5000;
const TICKS: usize = 600;

fn fnv1a(digest: u64, word: u32) -> u64 {
    let mut d = digest;
    for byte in word.to_le_bytes() {
        d ^= byte as u64;
        d = d.wrapping_mul(0x0000_0100_0000_01B3);
    }
    d
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// Starting values as integers, shared by both versions.
struct Start {
    x: Vec<i32>,
    y: Vec<i32>,
    speed: Vec<i32>,
}

fn start_values() -> Start {
    let mut rng = Rng(2026);
    let mut s = Start { x: vec![], y: vec![], speed: vec![] };
    for _ in 0..UNITS {
        s.x.push((rng.next() % 3360) as i32);
        s.y.push((rng.next() % 1920) as i32);
        s.speed.push(45 + (rng.next() % 146) as i32);
    }
    s
}

// ------------------------------------------------------------------ f32

fn run_f32(start: &Start) -> (u64, f64) {
    let mut x: Vec<f32> = start.x.iter().map(|&v| v as f32).collect();
    let mut y: Vec<f32> = start.y.iter().map(|&v| v as f32).collect();
    let speed: Vec<f32> = start.speed.iter().map(|&v| v as f32).collect();
    let mut hp = vec![1000.0f32; UNITS];
    let dt = 1.0f32 / 60.0;
    let clock = Instant::now();
    for tick in 0..TICKS {
        for i in 0..UNITS {
            // Chase the unit half the list away (a moving target).
            let j = (i + UNITS / 2 + tick) % UNITS;
            let dx = x[j] - x[i];
            let dy = y[j] - y[i];
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 30.0 {
                let step = speed[i] * dt / dist;
                x[i] += dx * step;
                y[i] += dy * step;
            } else {
                // In range: damage with armour and a percentage bonus.
                let damage = (17.0f32 * 1.15 - 3.0).max(0.0);
                hp[j] = (hp[j] - damage * dt).max(0.0);
            }
            // Push away from the next unit when too close.
            let k = (i + 1) % UNITS;
            let px = x[i] - x[k];
            let py = y[i] - y[k];
            let d2 = px * px + py * py;
            if d2 < 441.0 && d2 > 0.000_001 {
                let d = d2.sqrt();
                let scale = (21.0 - d) * 0.5 / d;
                x[i] += px * scale;
                y[i] += py * scale;
            }
        }
        black_box(&x);
    }
    let per_tick_ms = clock.elapsed().as_secs_f64() * 1000.0 / TICKS as f64;
    let mut digest = 0xCBF2_9CE4_8422_2325u64;
    for i in 0..UNITS {
        digest = fnv1a(digest, x[i].to_bits());
        digest = fnv1a(digest, y[i].to_bits());
        digest = fnv1a(digest, hp[i].to_bits());
    }
    (digest, per_tick_ms)
}

// ------------------------------------------------------------- Q16.16

const ONE: i64 = 1 << 16;

fn fx(v: i32) -> i32 {
    v << 16
}
fn mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}
fn div(a: i32, b: i32) -> i32 {
    (((a as i64) << 16) / b as i64) as i32
}
/// Length of a vector, exact to the last fixed-point bit, in integers only.
fn length(dx: i32, dy: i32) -> i32 {
    let sum = (dx as i64 * dx as i64 + dy as i64 * dy as i64) as u64;
    sum.isqrt() as i32
}

fn run_fixed(start: &Start) -> (u64, f64) {
    let mut x: Vec<i32> = start.x.iter().map(|&v| fx(v)).collect();
    let mut y: Vec<i32> = start.y.iter().map(|&v| fx(v)).collect();
    let speed: Vec<i32> = start.speed.iter().map(|&v| fx(v)).collect();
    let mut hp = vec![fx(1000); UNITS];
    let dt = (ONE / 60) as i32;
    let range = fx(30);
    let near = fx(21);
    let bonus = (ONE * 115 / 100) as i32;
    let clock = Instant::now();
    for tick in 0..TICKS {
        for i in 0..UNITS {
            let j = (i + UNITS / 2 + tick) % UNITS;
            let dx = x[j] - x[i];
            let dy = y[j] - y[i];
            let dist = length(dx, dy);
            if dist > range {
                let step = div(mul(speed[i], dt), dist);
                x[i] += mul(dx, step);
                y[i] += mul(dy, step);
            } else {
                let damage = (mul(fx(17), bonus) - fx(3)).max(0);
                hp[j] = (hp[j] - mul(damage, dt)).max(0);
            }
            let k = (i + 1) % UNITS;
            let px = x[i] - x[k];
            let py = y[i] - y[k];
            let d = length(px, py);
            if d < near && d > 0 {
                let scale = div((near - d) / 2, d);
                x[i] += mul(px, scale);
                y[i] += mul(py, scale);
            }
        }
        black_box(&x);
    }
    let per_tick_ms = clock.elapsed().as_secs_f64() * 1000.0 / TICKS as f64;
    let mut digest = 0xCBF2_9CE4_8422_2325u64;
    for i in 0..UNITS {
        digest = fnv1a(digest, x[i] as u32);
        digest = fnv1a(digest, y[i] as u32);
        digest = fnv1a(digest, hp[i] as u32);
    }
    (digest, per_tick_ms)
}

// ------------------------------------------- library maths (the hazard)

fn library_maths_digest() -> u64 {
    let mut digest = 0xCBF2_9CE4_8422_2325u64;
    for i in 0..100_000u32 {
        let v = black_box(i as f32 * 0.37);
        digest = fnv1a(digest, v.sin().to_bits());
        digest = fnv1a(digest, v.cos().to_bits());
        digest = fnv1a(digest, (v + 1.0).ln().to_bits());
        digest = fnv1a(digest, v.atan2(3.0).to_bits());
        digest = fnv1a(digest, v.powf(1.3).to_bits());
    }
    digest
}

fn main() {
    let start = start_values();
    let (float_digest, float_ms) = run_f32(&start);
    let (fixed_digest, fixed_ms) = run_fixed(&start);
    println!("build: {} {} debug_assertions={}", std::env::consts::OS, std::env::consts::ARCH, cfg!(debug_assertions));
    println!("f32      digest {:016x}  {:.4} ms per tick ({} units)", float_digest, float_ms, UNITS);
    println!("q16.16   digest {:016x}  {:.4} ms per tick ({} units)", fixed_digest, fixed_ms, UNITS);
    println!("libm     digest {:016x}  (sin, cos, ln, atan2, powf on f32)", library_maths_digest());
}
