//! Where a level places a pack, bought or dropped: R8.34 for the random
//! builder, R19.12 for Easy, and R19.15, R19.14 and then R19.12 for Medium
//! and Hard (SPECS.md section 8.12).

use protocol::message::AiLevel;
use sim::UnitKind;
use sim::data::is_fast;
use sim::rules::{MatchState, PlannedPack, PlayerState};

use crate::draws::Draws;
use crate::field::{
    Board, Field, Lie, Place, ROW_WINDOW, anchor, flank_place, row_place, row_start,
};
use crate::opponent::Opponent;
use crate::placement::find_position_turned;

/// The placing of one round's packs by the AI `player` at `level`.
pub(crate) struct Placer<'a> {
    state: &'a MatchState,
    /// The player as the round's card leaves them (R20.34).
    player: &'a PlayerState,
    level: AiLevel,
    opponent: &'a Opponent,
    field: Field,
    /// R19.13: "Worked out once per round, before any pack is bought" or
    /// dropped (R8.30).
    anchor: i64,
    /// R19.15: whether a pack was sent to a flank this round, a drop
    /// included (R20.33).
    flanked: bool,
}

impl<'a> Placer<'a> {
    /// The placer of a round in which nothing is placed yet; `None` for a
    /// player whose slot has no seat.
    pub(crate) fn new(
        state: &'a MatchState,
        player: &'a PlayerState,
        level: AiLevel,
        opponent: &'a Opponent,
    ) -> Option<Placer<'a>> {
        let field = Field::of(state, player.slot)?;
        Some(Placer {
            state,
            player,
            level,
            opponent,
            field,
            anchor: anchor(&field, state, player.slot, opponent.mass()),
            flanked: false,
        })
    }

    /// The place of a pack of `kind` beside the packs `earlier` this round,
    /// or `None` when no position is found.
    pub(crate) fn place(
        &mut self,
        earlier: &[PlannedPack],
        kind: UnitKind,
        draws: &mut Draws,
    ) -> Option<Place> {
        match self.level {
            AiLevel::Random => self.anywhere(earlier, kind, false, draws),
            AiLevel::Easy => self.anywhere_wide(earlier, kind, draws),
            AiLevel::Medium | AiLevel::Hard => self
                .on_a_flank(earlier, kind, draws)
                .or_else(|| self.in_its_row(earlier, kind, draws))
                .or_else(|| self.anywhere_wide(earlier, kind, draws)),
        }
    }

    /// R8.34.
    fn anywhere(
        &self,
        earlier: &[PlannedPack],
        kind: UnitKind,
        rotated: bool,
        draws: &mut Draws,
    ) -> Option<Place> {
        find_position_turned(self.state, self.player.slot, earlier, kind, rotated, draws)
            .map(|centre| (centre, rotated))
    }

    /// R19.12: R8.34 with the pack wide.
    fn anywhere_wide(
        &self,
        earlier: &[PlannedPack],
        kind: UnitKind,
        draws: &mut Draws,
    ) -> Option<Place> {
        let rotated = self.field.turned(kind, Lie::Wide).rotated;
        self.anywhere(earlier, kind, rotated, draws)
    }

    /// R19.15: "Before R19.14, for a pack of a fast kind, when no pack was
    /// sent to a flank earlier this round": Medium one time in three, Hard
    /// always, against an opponent with an exposed pack.
    fn on_a_flank(
        &mut self,
        earlier: &[PlannedPack],
        kind: UnitKind,
        draws: &mut Draws,
    ) -> Option<Place> {
        if !is_fast(kind) || self.flanked || !self.opponent.has_exposed_pack() {
            return None;
        }
        let flanks = self.level == AiLevel::Hard || draws.pick(&[true, false, false]) == Some(true);
        if !flanks {
            return None;
        }
        let side = self.opponent.flank_side(&self.field);
        let place = flank_place(&self.field, self.board(earlier), kind, side);
        self.flanked = place.is_some();
        place
    }

    /// R19.14 (A226): "it picks one of the 31 whole depths from its kind's
    /// row depth to 30 more at random".
    fn in_its_row(
        &self,
        earlier: &[PlannedPack],
        kind: UnitKind,
        draws: &mut Draws,
    ) -> Option<Place> {
        let drawn = draws.below(ROW_WINDOW)?;
        let start = row_start(&self.field, self.player, kind, drawn);
        row_place(&self.field, self.board(earlier), kind, self.anchor, start)
    }

    fn board<'b>(&self, earlier: &'b [PlannedPack]) -> Board<'b>
    where
        'a: 'b,
    {
        Board {
            state: self.state,
            slot: self.player.slot,
            earlier,
        }
    }
}
