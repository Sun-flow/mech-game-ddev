//! What a spawn that dies does (SPECS.md rule R8.10, effects 6 and 7): the
//! explosion and the acid of Acidic Retort (R21.17), and the healing of
//! Healing Spawns (R21.18). Both act for every spawn, a Thrall or a copy of
//! any kind (A228).

use crate::attack::{Area, Blow, deal_damage, hit_enemies_around};
use crate::data::{Tech, UnitKind, rule_constants};
use crate::ground::leave_acid;
use crate::projectile::Lookup;
use crate::state::{BattleState, Death, TickFrame, Unit};

/// Whether `victim` is a spawn whose owner has `tech` for the Summoner.
fn is_spawn_with(state: &BattleState, victim: &Unit, tech: Tech) -> bool {
    victim.is_spawn() && state.has_tech(victim.owner, UnitKind::Summoner, tech)
}

/// R8.10, Acidic Retort: if `victim` is a spawn whose owner has it, whatever
/// killed it, every living enemy of it within 60 of its position takes 100
/// from it, armour applying, in ID order; then acid lies there. A unit this
/// kills dies as by any attack: its death is not one by Death Throes.
pub(crate) fn acidic_retort(
    state: &mut BattleState,
    frame: &mut TickFrame,
    victim: &Unit,
    lookup: &mut Lookup,
) {
    if !is_spawn_with(state, victim, Tech::AcidicRetort) {
        return;
    }
    let constants = rule_constants();
    let area = Area {
        team: victim.team,
        centre: victim.pos,
        radius: constants.acidic_retort_radius,
    };
    // The units spawned earlier in this step are in reach too.
    lookup.refresh(state, frame);
    let found = &mut lookup.found;
    hit_enemies_around(state, frame, area, None, found, |state, frame, other| {
        let blow = Blow::new(other, victim.id, constants.acidic_retort_damage, false);
        deal_damage(state, frame, blow);
    });
    leave_acid(state, victim);
}

/// R8.10, Healing Spawns: if `victim` is a spawn whose owner has it, every
/// other living unit of its team within 60 of its position gains the
/// victim's maximum HP, as `death` keeps it, up to its own maximum HP, in ID
/// order. A reviving unit gains nothing (R21.6).
pub(crate) fn healing_spawns(
    state: &mut BattleState,
    frame: &mut TickFrame,
    victim: &Unit,
    death: &Death,
    lookup: &mut Lookup,
) {
    if !is_spawn_with(state, victim, Tech::HealingSpawns) {
        return;
    }
    let radius = rule_constants().healing_spawns_radius;
    lookup.units_within(state, frame, victim.pos, radius);
    for &index in &lookup.found {
        let ally = &state.units[index];
        if !ally.alive || ally.team != victim.team || ally.id == victim.id || ally.is_reviving() {
            continue;
        }
        let max_hp = state.stats_of(ally).max_hp;
        let ally = &mut state.units[index];
        ally.hp = (ally.hp + death.max_hp).min(max_hp);
    }
}
