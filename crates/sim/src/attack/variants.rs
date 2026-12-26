//! What the variant cards do to a unit (SPECS.md section 8.5, rules R20.26
//! to R20.28 and R20.30): what a hit gives beside its damage, Static
//! Barrier, and the timers of the mark and the chill.
//!
//! The grounds that variants create or change are in [`crate::ground`]
//! (R20.29).

use crate::data::{Card, UnitKind, rule_constants};
use crate::num::UnitId;
use crate::state::{BattleState, TickFrame, Unit};

/// How an attack has reached a unit. A delayed blast and a Flak Burst give
/// nothing and do not come here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reached {
    /// By the hit itself: a projectile's hit, an instant shot that lands, a
    /// melee blow on its target.
    ByHit,
    /// By the splash of a blow or of a projectile, or by its burst.
    BySplash,
}

/// Section 8.5, "what a variant card does to a unit": the attack of
/// `attacker` has just damaged `victim`, its slow and its rolls done. If the
/// attacker's owner holds the variant card of the attacker's kind and the
/// victim is alive and not intangible, the victim gets what the card gives.
/// The attacker may have died.
pub(crate) fn give_variant_status(
    state: &mut BattleState,
    attacker: UnitId,
    victim: UnitId,
    reached: Reached,
) {
    if !state
        .player(attacker.owner())
        .is_some_and(|owner| !owner.cards.is_empty())
    {
        // Every hit of a player without cards, in one read.
        return;
    }
    let Some(by) = state.unit(attacker) else {
        return;
    };
    let constants = rule_constants();
    let card = match (by.kind, reached) {
        (UnitKind::Skirmisher, Reached::ByHit) => Card::CorrosiveDarts,
        (UnitKind::Berserker, Reached::ByHit) => Card::RendingBlades,
        (UnitKind::Scout, Reached::ByHit) => Card::TracerRounds,
        (UnitKind::Sniper, Reached::ByHit) => Card::HuntersMark,
        (UnitKind::Striker, Reached::ByHit) => Card::CryoRounds,
        (UnitKind::Ranger, Reached::ByHit) => Card::FrostBolts,
        (UnitKind::Interceptor, Reached::ByHit) => Card::ScorchFlak,
        (UnitKind::Dragoon, Reached::ByHit) => Card::FlameLance,
        (UnitKind::Bruiser, _) if by.blows == constants.shock_hammer_every => Card::ShockHammer,
        (UnitKind::Sentinel, _) => Card::ConcussiveBlows,
        (UnitKind::Echo, _) => Card::ToxicPulse,
        (UnitKind::Artillery, _) => Card::IncendiaryShells,
        // The variants of the other kinds are a ground and a barrier.
        _ => return,
    };
    if !state.holds_card(attacker.owner(), card) {
        return;
    }
    // R21.1: no status reaches a unit the hit has killed, felled or made
    // intangible.
    if !state.unit(victim).is_some_and(Unit::can_be_reached) {
        return;
    }
    // R20.26 (A249): Corrosive Darts takes armour by chance, and its roll is
    // "made when the card's status would be given": no other hit draws.
    if card == Card::CorrosiveDarts && !state.rng.chance(constants.corrosive_darts_chance) {
        return;
    }
    let Some(unit) = state.unit_mut(victim) else {
        return;
    };
    match card {
        Card::CorrosiveDarts => unit.armour_lost += constants.corrosive_darts_armour,
        Card::RendingBlades => unit.armour_lost += constants.rending_blades_armour,
        Card::TracerRounds => mark(
            unit,
            constants.tracer_rounds_ticks,
            constants.tracer_rounds_pct,
        ),
        Card::HuntersMark => mark(
            unit,
            constants.hunters_mark_ticks,
            constants.hunters_mark_pct,
        ),
        Card::CryoRounds => chill(
            unit,
            constants.cryo_rounds_chill,
            constants.cryo_rounds_ticks,
        ),
        Card::FrostBolts => {
            chill(
                unit,
                constants.frost_bolts_chill,
                constants.frost_bolts_ticks,
            );
            unit.slow_ticks = constants.slow_ticks;
        }
        Card::ScorchFlak | Card::FlameLance | Card::IncendiaryShells => {
            unit.start_burning(attacker);
        }
        Card::ShockHammer => {
            unit.frozen_ticks = unit.frozen_ticks.max(constants.shock_hammer_frozen_ticks);
        }
        Card::ConcussiveBlows => {
            chill(
                unit,
                constants.concussive_blows_chill,
                constants.concussive_blows_ticks,
            );
            unit.slow_ticks = constants.slow_ticks;
        }
        Card::ToxicPulse => unit.gain_poison_stack(attacker),
        _ => {}
    }
}

/// R20.27: marks `unit` for `ticks` with `pct`, unless a stronger mark still
/// lasts.
fn mark(unit: &mut Unit, ticks: u16, pct: u8) {
    if unit.is_marked() && unit.mark_pct > pct {
        return;
    }
    unit.mark_ticks = ticks;
    unit.mark_pct = pct;
}

/// R20.28: a chill of `points` that lasts at least `ticks`; at 15 points the
/// unit is frozen for at least 60 ticks, and gains no chill for the next 90.
fn chill(unit: &mut Unit, points: u8, ticks: u16) {
    if unit.chill_immune > 0 {
        return;
    }
    let constants = rule_constants();
    unit.chill = unit.chill.saturating_add(points);
    unit.chill_ticks = unit.chill_ticks.max(ticks);
    if unit.chill >= constants.chill_full {
        unit.frozen_ticks = unit.frozen_ticks.max(constants.chill_frozen_ticks);
        unit.chill = 0;
        unit.chill_immune = constants.chill_immune_ticks;
    }
}

/// R20.30, Shock Hammer: the Bruiser at `index`, if it is one whose owner
/// holds the card, makes an attack: its `blows` goes from 1 to 2 and round
/// again.
pub(super) fn count_blow(state: &mut BattleState, index: usize) {
    let unit = &state.units[index];
    if unit.kind != UnitKind::Bruiser || !state.holds_card(unit.owner, Card::ShockHammer) {
        return;
    }
    let unit = &mut state.units[index];
    unit.blows = unit.blows % rule_constants().shock_hammer_every + 1;
}

/// The start of step 4: fills `frame.in_static_barrier` with whether each
/// unit, by its place in `state.units`, is an enemy within the barrier
/// radius of a Shield that has a barrier and whose owner holds Static
/// Barrier (R20.30). The list stays empty when there is no such unit. The
/// units are found through the grid (HR4).
pub(super) fn mark_units_in_static_barriers(state: &BattleState, frame: &mut TickFrame) {
    let TickFrame {
        grid,
        in_static_barrier,
        ..
    } = frame;
    in_static_barrier.clear();
    if !state
        .players
        .iter()
        .any(|player| player.holds_card(Card::StaticBarrier))
    {
        return;
    }
    for shield in &state.units {
        if shield.kind != UnitKind::Shield
            || !shield.has_barrier()
            || !state.holds_card(shield.owner, Card::StaticBarrier)
        {
            continue;
        }
        let radius = state.stats_of(shield).barrier_radius;
        grid.for_each_within(state, shield.pos, radius, |place| {
            if state.units[place].team != shield.team {
                in_static_barrier.resize(state.units.len(), false);
                in_static_barrier[place] = true;
            }
        });
    }
}

/// R20.22, step 4 for the living unit at `index`, after the grounds it
/// stands on: Static Barrier slows it and, in a tick whose number is a
/// multiple of 3, chills it (R20.30); then the ticks of its mark and its
/// chill fall by 1.
pub(super) fn count_down_variants(state: &mut BattleState, frame: &TickFrame, index: usize) {
    let tick = state.tick;
    let unit = &mut state.units[index];
    if !unit.alive {
        return;
    }
    let constants = rule_constants();
    let in_barrier = frame.in_static_barrier.get(index).copied();
    if in_barrier.unwrap_or(false) && !unit.is_intangible() {
        unit.slow_ticks = unit.slow_ticks.max(constants.ground_slow_ticks);
        if tick.is_multiple_of(constants.static_barrier_chill_every) {
            chill(unit, 1, constants.static_barrier_chill_ticks);
        }
    }
    unit.mark_ticks = unit.mark_ticks.saturating_sub(1);
    unit.chill_ticks = unit.chill_ticks.saturating_sub(1);
    if unit.chill_ticks == 0 {
        unit.chill = 0;
    }
    unit.chill_immune = unit.chill_immune.saturating_sub(1);
}

#[cfg(test)]
mod tests;
