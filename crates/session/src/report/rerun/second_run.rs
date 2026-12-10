//! The second run of a battle (SPECS.md section 13.4): the digests it gives
//! at the ticks of R6.28, and the window of ticks before the first bad tick.

use std::ops::RangeInclusive;

use protocol::StateDigest;
use protocol::hash::{entity_hash, state_digest};
use protocol::report::{EntityHash, ReportDigest, ReportTick};
use sim::BattleState;
use sim::state::{write_projectile_bytes, write_state_bytes, write_unit_bytes};

use super::ticks::drive;

/// R6.28: a digest is taken after every tick whose new tick count is a
/// multiple of this.
const DIGEST_EVERY_TICKS: u32 = 30;

/// What the second run gave.
pub(super) struct SecondRun {
    /// The digests of R6.28: tick, whether it is the final one, and the
    /// digest.
    digests: Vec<(u32, bool, StateDigest)>,
    /// The window of section 13.4, in tick order.
    window: Vec<ReportTick>,
}

impl SecondRun {
    /// Section 13.4, `self_consistent`: whether this run gave every digest
    /// in `sent` at its tick, with its `last` flag.
    pub(super) fn reproduces(&self, sent: &[ReportDigest]) -> bool {
        sent.iter().all(|digest| {
            self.digests
                .contains(&(digest.tick, digest.last, digest.digest))
        })
    }

    /// The window.
    pub(super) fn into_window(self) -> Vec<ReportTick> {
        self.window
    }
}

/// Runs `battle` from its creation with the fault injection of
/// `corrupt_tick`, until it is over or has reached `until`. It keeps the
/// digests of R6.28 and, for each tick count in `window`, the state's digest
/// and a hash of every unit and projectile.
pub(super) fn run(
    mut battle: BattleState,
    corrupt_tick: Option<u32>,
    window: RangeInclusive<u32>,
    until: u32,
) -> SecondRun {
    let mut second_run = SecondRun {
        digests: Vec::new(),
        window: Vec::new(),
    };
    let mut bytes = Vec::new();
    drive(&mut battle, corrupt_tick, |state, over| {
        let tick = state.tick;
        let digest_due = over || tick.is_multiple_of(DIGEST_EVERY_TICKS);
        let in_window = window.contains(&tick);
        if digest_due || in_window {
            let digest = digest_of(state, &mut bytes);
            if digest_due {
                second_run.digests.push((tick, over, digest));
            }
            if in_window {
                second_run
                    .window
                    .push(window_tick(state, digest, &mut bytes));
            }
        }
        tick < until
    });
    second_run
}

/// R6.27: the digest of `state`. `bytes` is reused for its canonical bytes.
fn digest_of(state: &BattleState, bytes: &mut Vec<u8>) -> StateDigest {
    bytes.clear();
    write_state_bytes(state, bytes);
    state_digest(bytes)
}

/// One tick of the window: the digest, and every unit and projectile with
/// "the first 8 bytes of BLAKE3 over that entity's canonical bytes".
fn window_tick(state: &BattleState, digest: StateDigest, bytes: &mut Vec<u8>) -> ReportTick {
    let mut hash_of = |id: u32, write: &dyn Fn(&mut Vec<u8>)| {
        bytes.clear();
        write(bytes);
        EntityHash {
            id,
            hash: entity_hash(bytes),
        }
    };
    let units = state
        .units
        .iter()
        .map(|unit| hash_of(unit.id.0, &|out| write_unit_bytes(unit, out)))
        .collect();
    let projectiles = state
        .projectiles
        .iter()
        .map(|projectile| {
            hash_of(projectile.id.0, &|out| {
                write_projectile_bytes(projectile, out)
            })
        })
        .collect();
    ReportTick {
        tick: state.tick,
        digest,
        units,
        projectiles,
    }
}
