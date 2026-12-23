//! Necromancy (SPECS.md rule R21.16), effect 8 of R8.10: the soul essence of
//! the Summoners near a death, and the copies they make.

use super::spawns::{NewSpawn, create_spawn};
use crate::data::{Card, Tech, UnitKind, rule_constants};
use crate::num::{Fx, Slot, UnitId, within};
use crate::state::{BattleState, TickFrame, Unit};

/// One Summoner whose owner has Necromancy.
struct Necromancer {
    /// Its ID.
    id: UnitId,
    /// Its attack range, which nothing changes during a battle: read once,
    /// not for every death.
    range: Fx,
    /// Whether it may still make a copy in this tick: it has made none, and
    /// it did not appear in it (P77.1). Every chain of deaths and copies in
    /// one step 8 ends because of this.
    may_copy: bool,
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
            .map(|unit| Necromancer {
                id: unit.id,
                range: state.stats_of(unit).attack_range,
                may_copy: true,
            });
        Necromancers(list.collect())
    }

    /// R21.16, for one death or fall, that of `victim`: each living Summoner
    /// of the list that has the place of the death within its attack range,
    /// in ID order, gains one soul essence, or at 15 makes a copy of the
    /// victim and starts again from 0. One death gives each player at most
    /// one copy; a Summoner at 15 that makes none stays at 15. Returns
    /// whether a unit was added, which the frame's grid does not hold yet.
    pub(crate) fn gather(
        &mut self,
        state: &mut BattleState,
        frame: &mut TickFrame,
        victim: &Unit,
    ) -> bool {
        let full = rule_constants().necromancy_essence;
        let mut copy_made = [false; Slot::COUNT];
        let mut new_summoners = Vec::new();
        for necromancer in &mut self.0 {
            let Some(index) = state.unit_index(necromancer.id) else {
                continue;
            };
            let summoner = &state.units[index];
            if !summoner.alive || summoner.id == victim.id {
                continue;
            }
            if !within(summoner.pos, victim.pos, necromancer.range) {
                continue;
            }
            if summoner.essence < full {
                state.units[index].essence += 1;
                continue;
            }
            let slot = usize::from(summoner.owner.0);
            if !necromancer.may_copy || copy_made[slot] {
                continue;
            }
            let summoner = summoner.clone();
            // The Summoner's place, taken before the copy moves it.
            state.units[index].essence = 0;
            necromancer.may_copy = false;
            copy_made[slot] = true;
            let copy = raise_copy(state, frame, &summoner, victim);
            if victim.kind.summons() {
                new_summoners.extend(copy);
            }
        }
        // A copied Summoner gathers from the next death on, and makes no
        // copy and no Thrall in this tick (P77.1, R21.14).
        for &id in &new_summoners {
            let Some(unit) = state.unit(id) else {
                continue;
            };
            let necromancer = Necromancer {
                id,
                range: state.stats_of(unit).attack_range,
                may_copy: false,
            };
            let place = self.0.partition_point(|other| other.id < id);
            self.0.insert(place, necromancer);
        }
        frame.copied_summoners.extend(new_summoners);
        copy_made.contains(&true)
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
