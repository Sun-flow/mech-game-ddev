//! The grounds that cards create (SPECS.md rules R20.29 and R20.30), and the
//! acid that Acidic Retort leaves (R21.17).

use crate::data::{Card, ProjectileKind, UnitKind, rule_constants};
use crate::num::Vec2;
use crate::state::{BattleState, Ground, Projectile, Unit};

/// R20.29 and R20.30: `projectile` has landed its splash around `centre`,
/// by a hit or at the end of its flight: the pulse of a player who holds
/// Toxic Pulse leaves a toxic ground there, and the shell of one who holds
/// Incendiary Shells a burning one, each of the splash's radius and lying
/// from the next tick. The owner is the slot in the attacker's ID, so a shot
/// whose unit has died still leaves one.
pub(crate) fn leave_splash_ground(state: &mut BattleState, projectile: &Projectile, centre: Vec2) {
    let constants = rule_constants();
    // The Echo alone fires pulses and the Artillery alone rockets.
    let (card, ticks_left) = match projectile.kind {
        ProjectileKind::Pulse => (Card::ToxicPulse, constants.toxic_pulse_ticks),
        ProjectileKind::Rocket => (Card::IncendiaryShells, constants.incendiary_shells_ticks),
        _ => return,
    };
    if !state.holds_card(projectile.attacker.owner(), card) {
        return;
    }
    state.grounds.push(Ground {
        team: projectile.team,
        attacker: projectile.attacker,
        pos: centre,
        radius: projectile.splash_radius,
        // The end of this same step 7 lowers it to 0.
        delay: 1,
        ticks_left,
        burns: card == Card::IncendiaryShells,
        freezes: false,
        toxic: card == Card::ToxicPulse,
        slows: false,
        acid: false,
    });
}

/// R8.10, Toxic Swarm (R20.29): if `victim`, a unit that has died, is a
/// Chaff whose owner holds the card, a toxic ground lies where it was from
/// now on.
pub(crate) fn leave_toxic_pool(state: &mut BattleState, victim: &Unit) {
    if victim.kind != UnitKind::Chaff || !state.holds_card(victim.owner, Card::ToxicSwarm) {
        return;
    }
    let constants = rule_constants();
    state.grounds.push(Ground {
        team: victim.team,
        attacker: victim.id,
        pos: victim.pos,
        radius: constants.toxic_swarm_radius,
        delay: 0,
        ticks_left: constants.toxic_swarm_ticks,
        burns: false,
        freezes: false,
        toxic: true,
        slows: false,
        acid: false,
    });
}

/// R8.10, effect 6 (R21.17): `victim`, a spawn that has died or fallen,
/// leaves acid where it was from now on.
pub(crate) fn leave_acid(state: &mut BattleState, victim: &Unit) {
    let constants = rule_constants();
    state.grounds.push(Ground {
        team: victim.team,
        attacker: victim.id,
        pos: victim.pos,
        radius: constants.acidic_retort_radius,
        delay: 0,
        ticks_left: constants.acid_ground_ticks,
        burns: false,
        freezes: false,
        toxic: false,
        slows: false,
        acid: true,
    });
}

#[cfg(test)]
mod tests;
