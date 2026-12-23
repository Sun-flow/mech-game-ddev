//! Necromancy (SPECS.md rule R21.16), effect 8 of R8.10: the soul essence of
//! the Summoners near a death, and the copies they make.

use super::spawns::{NewSpawn, create_spawn};
use crate::data::{Card, Tech, UnitKind, rule_constants};
use crate::num::{Fx, Slot, UnitId, Vec2, within};
use crate::state::{BattleState, TickFrame, Unit};

/// One Summoner whose owner has Necromancy.
struct Necromancer {
    /// Its ID.
    id: UnitId,
    /// Its attack range, which nothing changes during a battle: read once,
    /// not for every death.
    range: Fx,
    /// Where it stands: no unit moves in step 8, so most deaths, which are
    /// out of its range, are passed over without looking the Summoner up.
    pos: Vec2,
}

impl Necromancer {
    /// The Summoner `unit` as the list holds it.
    fn of(state: &BattleState, unit: &Unit) -> Necromancer {
        Necromancer {
            id: unit.id,
            range: state.stats_of(unit).attack_range,
            pos: unit.pos,
        }
    }
}

/// The Summoners that gather essence in one step 8, in ID order. A dead one
/// may still be in the list and is passed over.
pub(crate) struct Necromancers(Vec<Necromancer>);

impl Necromancers {
    /// The living Summoners of `state` whose owners have Necromancy, at the
    /// start of step 8.
    pub(crate) fn of(state: &BattleState) -> Necromancers {
        let has_tech = |slot: Slot| state.has_tech(slot, UnitKind::Summoner, Tech::Necromancy);
        if !state.players.iter().any(|player| has_tech(player.slot)) {
            // Most battles: no walk over the units.
            return Necromancers(Vec::new());
        }
        let list = state
            .units
            .iter()
            .filter(|unit| unit.alive && unit.kind.summons() && has_tech(unit.owner))
            .map(|unit| Necromancer::of(state, unit));
        Necromancers(list.collect())
    }

    /// R21.16, for one death or fall, that of `victim`: each living Summoner
    /// of the list that has the place of the death within its attack range,
    /// in ID order, gains one soul essence, or at 15 makes a copy of the
    /// victim and starts again from 0. One death gives each player at most
    /// one copy; a Summoner at 15 that makes none stays at 15. A copy's own
    /// death gives nothing (A232), so the copies of one step 8 come to an
    /// end. The IDs of the copies, which the frame's grid does not hold yet,
    /// are added to `new_units`.
    pub(crate) fn gather(
        &mut self,
        state: &mut BattleState,
        frame: &mut TickFrame,
        victim: &Unit,
        new_units: &mut Vec<UnitId>,
    ) {
        if victim.copied {
            return;
        }
        let full = rule_constants().necromancy_essence;
        let mut copy_made = [false; Slot::COUNT];
        let mut new_summoners = Vec::new();
        for necromancer in &self.0 {
            if necromancer.id == victim.id
                || !within(necromancer.pos, victim.pos, necromancer.range)
            {
                continue;
            }
            let Some(index) = state.unit_index(necromancer.id) else {
                continue;
            };
            let summoner = &state.units[index];
            if !summoner.alive {
                continue;
            }
            if summoner.essence < full {
                state.units[index].essence += 1;
                continue;
            }
            let slot = usize::from(summoner.owner.0);
            if copy_made[slot] {
                continue;
            }
            let summoner = summoner.clone();
            // The Summoner's place, taken before the copy moves it.
            state.units[index].essence = 0;
            copy_made[slot] = true;
            let copy = raise_copy(state, frame, &summoner, victim);
            new_units.extend(copy);
            if victim.kind.summons() {
                new_summoners.extend(copy);
            }
        }
        // A copied Summoner gathers from the next death on, and its timer
        // does not fall in this tick (R21.14).
        for &id in &new_summoners {
            let Some(unit) = state.unit(id) else {
                continue;
            };
            let necromancer = Necromancer::of(state, unit);
            let place = self.0.partition_point(|other| other.id < id);
            self.0.insert(place, necromancer);
        }
        frame.copied_summoners.extend(new_summoners);
    }
}

/// R21.16: a copy of `victim` appears where it was, for the owner of
/// `summoner`: its kind and level, with that owner's stats and techs, at
/// full strength, and with the shield of Deployment Shields if that owner
/// holds the card: a tenth of the HP it appears with (P77.3).
fn raise_copy(
    state: &mut BattleState,
    frame: &mut TickFrame,
    summoner: &Unit,
    victim: &Unit,
) -> Option<UnitId> {
    let copy = NewSpawn {
        kind: victim.kind,
        level: victim.level,
        near: victim.pos,
        copied: true,
    };
    let id = create_spawn(state, frame, summoner, copy)?;
    if state.holds_card(summoner.owner, Card::DeploymentShields)
        && let Some(unit) = state.unit_mut(id)
    {
        unit.shield_hp = unit.hp.scaled(rule_constants().shield_share);
    }
    Some(id)
}
