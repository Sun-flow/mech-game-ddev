//! The presentation events of a tick (SPECS.md rule R6.6).

use crate::data::ProjectileKind;
use crate::num::{Fx, ProjectileId, UnitId, Vec2};

/// R6.6: one presentation event. A tick returns them in the order they
/// happened. Rendering, logging and (later) sound read them; they never feed
/// back into the state and are not part of the digest.
///
/// Each is produced by the package that owns the step that causes it
/// (section 15.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BattleEvent {
    /// A unit made an attack (R8.11).
    Attacked {
        /// The attacking unit.
        attacker: UnitId,
        /// Its target.
        target: UnitId,
    },
    /// A projectile was created (R8.8).
    ProjectileCreated {
        /// The new projectile.
        projectile: ProjectileId,
        /// The unit that fired it.
        attacker: UnitId,
        /// The projectile's kind.
        kind: ProjectileKind,
        /// Where it was created.
        pos: Vec2,
    },
    /// R8.12 was applied to a living unit, also when nothing was removed.
    Hit {
        /// The unit that was hit.
        victim: UnitId,
        /// The unit credited with the hit.
        attacker: UnitId,
        /// The HP removed.
        removed: Fx,
        /// Where the victim stood.
        pos: Vec2,
    },
    /// A Scout dodged a shot or a melee blow (R21.8).
    Dodged {
        /// The unit that dodged.
        unit: UnitId,
        /// The projectile it dodged; `None` for an instant shot and for
        /// a melee blow, which have none (R8.11).
        projectile: Option<ProjectileId>,
    },
    /// R8.12 killed a unit.
    Died {
        /// The unit that died.
        victim: UnitId,
        /// The unit credited with the kill.
        killer: UnitId,
        /// Where the victim stood.
        pos: Vec2,
    },
    /// A barrier absorbed a projectile (R8.9).
    BarrierHit {
        /// The unit whose barrier it is.
        unit: UnitId,
        /// The barrier HP removed.
        absorbed: Fx,
        /// Where the projectile was absorbed.
        pos: Vec2,
    },
    /// A barrier reached 0 (R8.9).
    BarrierBroken {
        /// The unit whose barrier it was.
        unit: UnitId,
    },
    /// A unit appeared during the battle (R8.10).
    Spawned {
        /// The new unit.
        unit: UnitId,
        /// Where it appeared.
        pos: Vec2,
    },
    /// An area effect: a splashing shot or melee blow, a shot that bursts at
    /// the end of its flight, Flak Burst, Death Throes.
    Splash {
        /// Its centre.
        pos: Vec2,
        /// Its radius.
        radius: Fx,
    },
    /// An Interceptor shot down a rocket (R8.7).
    RocketIntercepted {
        /// The Interceptor.
        interceptor: UnitId,
        /// The rocket.
        projectile: ProjectileId,
        /// Where the rocket was.
        pos: Vec2,
    },
    /// An instant shot was made (R8.11 sub-step 4), before the events of
    /// what it did; for drawing only.
    Shot {
        /// The unit that fired it.
        attacker: UnitId,
        /// Where it ended: its target's position, or the centre of the unit
        /// whose barrier absorbed it.
        end: Vec2,
    },
    /// An Interceptor shot at a rocket and missed; the rocket flies on
    /// (R8.7, A186).
    InterceptionMissed {
        /// The Interceptor.
        interceptor: UnitId,
        /// The rocket.
        projectile: ProjectileId,
        /// Where the rocket was.
        pos: Vec2,
    },
}
