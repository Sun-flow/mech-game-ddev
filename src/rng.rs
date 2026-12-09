//! Battle-local deterministic PRNG (xoshiro256++).
//!
//! Replaces `macroquad::rand` for combat-sim consumers (e.g. evasion rolls
//! in `combat::update_projectiles`). Two motivations:
//!
//! 1. `macroquad::rand` is process-global. Any unrelated caller (UI, lobby,
//!    AI economy, …) advances the same stream, so the order of evasion rolls
//!    relative to non-combat draws can differ between host and guest.
//! 2. The state is opaque, so we cannot snapshot/restore it across the
//!    rollback+replay path used by the sync protocol. xoshiro256++ has a
//!    fixed-size `[u64; 4]` state that serializes trivially.
//!
//! `BattleRng` is owned by `BattleState` and threaded through
//! `combat::run_one_frame`. Phase 2 of the determinism work will snapshot
//! its state into the per-frame sync payload so rollback+replay produces
//! the same evasion outcomes the host saw.

#[derive(Clone, Debug)]
pub struct BattleRng {
    s: [u64; 4],
}

impl BattleRng {
    /// Seed the generator from a single `u64` using SplitMix64 to expand
    /// the seed to four 64-bit words. xoshiro256++ requires a non-zero
    /// state; SplitMix64 with a non-zero increment never produces all-zero
    /// output, but we guard against it anyway.
    pub fn seed_from_u64(seed: u64) -> Self {
        let mut z = seed;
        let mut s = [0u64; 4];
        for slot in s.iter_mut() {
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            *slot = x ^ (x >> 31);
        }
        if s == [0; 4] {
            s[0] = 1;
        }
        Self { s }
    }

    /// The full internal state. Used by sync to snapshot the RNG into a
    /// state-correction payload so that rollback+replay produces the
    /// same evasion outcomes as the original simulation.
    pub fn state(&self) -> [u64; 4] {
        self.s
    }

    /// Restore from a previously captured state.
    pub fn from_state(s: [u64; 4]) -> Self {
        Self { s }
    }

    /// Advance the generator and return a 64-bit output.
    pub fn next_u64(&mut self) -> u64 {
        // xoshiro256++ — Blackman/Vigna 2018.
        let result = self.s[0]
            .wrapping_add(self.s[3])
            .rotate_left(23)
            .wrapping_add(self.s[0]);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// Uniform `f32` in `[0.0, 1.0)`. Uses the top 24 bits of `next_u64`
    /// to fill the f32 mantissa, giving 2^24 distinct values.
    pub fn gen_f32(&mut self) -> f32 {
        let bits = (self.next_u64() >> 40) as u32;
        (bits as f32) * (1.0_f32 / ((1u32 << 24) as f32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = BattleRng::seed_from_u64(0xC0FFEE);
        let mut b = BattleRng::seed_from_u64(0xC0FFEE);
        for _ in 0..1024 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let mut a = BattleRng::seed_from_u64(1);
        let mut b = BattleRng::seed_from_u64(2);
        let mut diff = 0;
        for _ in 0..256 {
            if a.next_u64() != b.next_u64() {
                diff += 1;
            }
        }
        assert!(diff > 200, "two seeds should diverge nearly always (got {} diffs / 256)", diff);
    }

    #[test]
    fn state_roundtrip_resumes_sequence() {
        let mut rng = BattleRng::seed_from_u64(42);
        for _ in 0..50 {
            rng.next_u64();
        }
        let snap = rng.state();
        let next_from_live = rng.next_u64();
        let mut restored = BattleRng::from_state(snap);
        let next_from_restored = restored.next_u64();
        assert_eq!(next_from_live, next_from_restored);
    }

    #[test]
    fn gen_f32_in_unit_interval() {
        let mut rng = BattleRng::seed_from_u64(7);
        for _ in 0..10_000 {
            let v = rng.gen_f32();
            assert!((0.0..1.0).contains(&v), "gen_f32 produced {}", v);
        }
    }

    #[test]
    fn zero_seed_does_not_break() {
        let mut rng = BattleRng::seed_from_u64(0);
        // First few outputs should not all be zero (sanity check on
        // the SplitMix64 expansion). Use wrapping_add since random u64
        // sums can overflow.
        let s = (0..8).fold(0u64, |acc, _| acc.wrapping_add(rng.next_u64()));
        assert_ne!(s, 0);
    }
}
