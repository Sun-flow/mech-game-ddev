//! The opponent an AI reads (SPECS.md rules R19.5, R19.6 and R19.8) and
//! what Medium and Hard work out from it: the mass opposite, the exposed
//! packs and the flank side (R19.13, R19.15).

use sim::data::{Role, is_long_range, pack, role};
use sim::rules::{MatchState, PlayerState};
use sim::{LayoutId, Slot, UnitKind};

use crate::field::{Field, FlankSide, mass};
use crate::seat::SeatView;

/// R19.15: a pack is covered by a Screen or Front pack within this much of
/// it across.
const COVER_REACH: i64 = 250;

/// R19.5: one pack of the opponent as it stood in the last battle.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OpponentPack {
    /// The pack's kind.
    pub kind: UnitKind,
    /// The pack's level; only Hard reads it (R19.6).
    pub level: u32,
    /// The tech levels the pack's owner owns for its kind, each purchase
    /// counted; only Hard reads them (R19.6).
    pub tech_levels: u32,
    /// R19.8: where the pack stands across, in the frame of the AI's own
    /// zone, as a whole number; `None` when its position is not read
    /// (R19.5: `test-8`).
    pub across: Option<i64>,
    /// The player who owns the pack.
    pub owner: Slot,
    /// R19.8: the pack's lane, the coordinate of its centre along the
    /// longer side of its owner's own zone, as a whole number; exposure is
    /// measured by it (R19.15).
    pub lane: i64,
}

/// R19.5: what an AI reads of the opponent it is about to fight: every pack
/// they placed in an earlier round, with the techs they own. The default
/// is nothing to read, as in round 1.
///
/// Easy and the random builder read none of it (R19.6); Medium reads the
/// kinds and the positions; Hard reads the levels and the techs too.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct Opponent {
    /// The packs, in the order they were read: by player, each player's in
    /// purchase order.
    pub packs: Vec<OpponentPack>,
}

/// R19.5 and R19.8: how the positions of one player's packs are read.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Positions {
    /// Not at all: only the kinds, the levels and the techs.
    NotRead,
    /// R19.8, a duel and a free-for-all: the coordinate of the pack's
    /// centre along the AI zone's longer side, "the pack as it stands in
    /// the arena, seen from the AI's zone".
    AsPlaced,
    /// R19.8, a round robin: the zone's two ends added, less that
    /// coordinate, which for the round robin's zone is 3,500 less the
    /// coordinate, "because one of the two fights turned a half turn".
    HalfTurned,
}

impl Opponent {
    /// Nothing to read.
    pub fn nothing() -> Opponent {
        Opponent::default()
    }

    /// R19.5: the opponent the AI in `slot` reads for the round `state` is
    /// in, by the match's layout. The packs of `state` are those "placed in
    /// an earlier round": the plans of the round being built are not in it.
    ///
    /// - Duel: the other player.
    /// - Free-for-all: every other player who is not out, "for the kinds
    ///   they field and for their positions" (A250).
    /// - Round robin: `paired_with`, the player this round's pairs give the
    ///   AI or the player whose army it will fight a copy of; nothing when
    ///   it is `None`.
    /// - `test-8`: every other player who is not out, and no positions.
    pub fn of_round(state: &MatchState, slot: Slot, paired_with: Option<Slot>) -> Opponent {
        let mut opponent = Opponent::nothing();
        if state.layout == LayoutId::Rr8 {
            if let Some(other) = paired_with.filter(|&other| other != slot) {
                opponent.read(state, slot, other, Positions::HalfTurned);
            }
            return opponent;
        }
        let positions = match state.layout {
            LayoutId::Duel | LayoutId::Ffa4 => Positions::AsPlaced,
            _ => Positions::NotRead,
        };
        for player in &state.players {
            if player.slot == slot || player.out {
                continue;
            }
            opponent.read(state, slot, player.slot, positions);
        }
        opponent
    }

    /// Adds the packs of the player in `other` as the AI in `slot` reads
    /// them, their places across by `positions`. A slot without a player,
    /// or an AI without a seat, adds nothing.
    pub fn read(&mut self, state: &MatchState, slot: Slot, other: Slot, positions: Positions) {
        let (Some(field), Some(player)) =
            (Field::of(SeatView::of(state, slot)), state.player(other))
        else {
            return;
        };
        // The owner's own zone gives the lanes; a player without a seat
        // has none, and the AI's frame stands in.
        let own = Field::of(SeatView::of(state, other)).unwrap_or(field);
        self.packs.extend(player.packs.iter().map(|placed| {
            let coordinate = field.across_of(placed.centre);
            OpponentPack {
                owner: other,
                lane: own.across_of(placed.centre),
                kind: placed.kind,
                level: placed.level,
                tech_levels: tech_levels(player, placed.kind),
                across: match positions {
                    Positions::NotRead => None,
                    Positions::AsPlaced => Some(coordinate),
                    Positions::HalfTurned => Some(field.a0 + field.a1 - coordinate),
                },
            }
        }));
    }

    /// The packs whose positions are read, each with its place across.
    fn placed(&self) -> impl Iterator<Item = (&OpponentPack, i64)> {
        self.packs
            .iter()
            .filter_map(|seen| seen.across.map(|across| (seen, across)))
    }

    /// R19.13: the mass of the packs whose positions are read; `None` when
    /// there are none.
    pub(crate) fn mass(&self) -> Option<i64> {
        mass(
            self.placed()
                .map(|(seen, across)| (across, pack(seen.kind).cost)),
        )
    }

    /// R19.15: whether a pack is exposed: its kind is long-range and no pack
    /// of its owner with the role Screen or Front stands within 250 of it
    /// by their lanes. Only packs whose positions are read count.
    pub(crate) fn has_exposed_pack(&self) -> bool {
        self.placed().any(|(seen, _)| {
            is_long_range(seen.kind)
                && !self.placed().any(|(cover, _)| {
                    cover.owner == seen.owner
                        && matches!(role(cover.kind), Role::Screen | Role::Front)
                        && (cover.lane - seen.lane).abs() <= COVER_REACH
                })
        })
    }

    /// R19.15: the half of the zone, split at its middle, opposite which
    /// the packs cost less, the lower half on a tie. The lower half holds
    /// the packs whose place across is less than the middle.
    pub(crate) fn flank_side(&self, field: &Field) -> FlankSide {
        let middle = field.middle();
        let (lower, upper) = self
            .placed()
            .fold((0u64, 0u64), |(lower, upper), (seen, across)| {
                let cost = u64::from(pack(seen.kind).cost);
                if across < middle {
                    (lower + cost, upper)
                } else {
                    (lower, upper + cost)
                }
            });
        if upper < lower {
            FlankSide::Upper
        } else {
            FlankSide::Lower
        }
    }
}

/// R19.17: the tech levels `player` owns for `kind`, each purchase counted.
fn tech_levels(player: &PlayerState, kind: UnitKind) -> u32 {
    let owned = player.techs.iter().filter(|tech| tech.kind == kind).count();
    u32::try_from(owned).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::{Opponent, OpponentPack, Positions};
    use crate::field::{Field, FlankSide};
    use crate::seat::SeatView;
    use crate::testing::{give, match_on, pack_at, point};
    use sim::rules::{OwnedTech, PlacedPack, put_out};
    use sim::{Fx, LayoutId, Slot, Tech, UnitKind, Vec2};

    /// A pack of `kind` of slot 0 read at `across`, its lane the same, at
    /// level 1 with no tech.
    fn seen(kind: UnitKind, across: i64) -> OpponentPack {
        OpponentPack {
            kind,
            level: 1,
            tech_levels: 0,
            across: Some(across),
            owner: Slot(0),
            lane: across,
        }
    }

    /// [`seen`] for a pack of `owner` whose lane is `lane`.
    fn seen_of(owner: u8, kind: UnitKind, across: i64, lane: i64) -> OpponentPack {
        OpponentPack {
            owner: Slot(owner),
            lane,
            ..seen(kind, across)
        }
    }

    fn opponent(packs: &[OpponentPack]) -> Opponent {
        Opponent {
            packs: packs.to_vec(),
        }
    }

    /// R19.5: "every pack they placed in an earlier round, with its kind,
    /// centre, rotation and level, and the techs they own."
    #[test]
    fn r19_5_a_duels_ai_reads_the_other_players_packs_levels_and_techs() {
        let mut state = match_on(LayoutId::Duel);
        give(
            &mut state,
            Slot(0),
            &[
                PlacedPack {
                    level: 3,
                    ..pack_at(UnitKind::Ranger, point(300, 1_000), true)
                },
                pack_at(UnitKind::Chaff, point(600, 400), true),
            ],
        );
        let player = state.player_mut(Slot(0)).unwrap();
        for tech in [Tech::RangeBoost, Tech::RangeBoost, Tech::ArmourBoost] {
            player.techs.push(OwnedTech {
                kind: UnitKind::Ranger,
                tech,
            });
        }
        let read = Opponent::of_round(&state, Slot(1), None);
        assert_eq!(
            read.packs,
            vec![
                OpponentPack {
                    kind: UnitKind::Ranger,
                    level: 3,
                    tech_levels: 3,
                    ..seen(UnitKind::Ranger, 1_000)
                },
                seen(UnitKind::Chaff, 400),
            ]
        );
        // The other way round, slot 0 reads slot 1, who has no pack: "there
        // is nothing to read".
        assert_eq!(
            Opponent::of_round(&state, Slot(0), None),
            Opponent::nothing()
        );
    }

    /// P62.2: "A coordinate that is not a whole number is rounded down
    /// first."
    #[test]
    fn r19_8_a_centre_that_is_not_whole_is_rounded_down() {
        let mut state = match_on(LayoutId::Duel);
        let centre = Vec2 {
            x: Fx::from_int(300),
            y: Fx::from_decimal(10_009, 10),
        };
        give(
            &mut state,
            Slot(0),
            &[pack_at(UnitKind::Sniper, centre, false)],
        );
        let read = Opponent::of_round(&state, Slot(1), None);
        assert_eq!(read.packs, vec![seen(UnitKind::Sniper, 1_000)]);
        // In a round robin: 3,500 less the coordinate rounded down.
        let mut state = match_on(LayoutId::Rr8);
        give(
            &mut state,
            Slot(3),
            &[pack_at(UnitKind::Sniper, centre, false)],
        );
        let read = Opponent::of_round(&state, Slot(6), Some(Slot(3)));
        assert_eq!(read.packs, vec![seen_of(3, UnitKind::Sniper, 2_500, 1_000)]);
    }

    /// R19.5: "In a round robin it is the player this round's pairs give
    /// the AI"; R19.8: "For a round robin it is 3,500 less that
    /// coordinate."
    #[test]
    fn r19_5_a_round_robins_ai_reads_the_paired_player_alone_half_turned() {
        let mut state = match_on(LayoutId::Rr8);
        give(
            &mut state,
            Slot(2),
            &[pack_at(UnitKind::Striker, point(500, 400), true)],
        );
        give(
            &mut state,
            Slot(4),
            &[pack_at(UnitKind::Chaff, point(600, 2_000), true)],
        );
        let read = Opponent::of_round(&state, Slot(0), Some(Slot(2)));
        assert_eq!(read.packs, vec![seen_of(2, UnitKind::Striker, 3_100, 400)]);
        let read = Opponent::of_round(&state, Slot(0), Some(Slot(4)));
        assert_eq!(read.packs, vec![seen_of(4, UnitKind::Chaff, 1_500, 2_000)]);
        // No pair, or itself: nothing to read.
        assert_eq!(
            Opponent::of_round(&state, Slot(0), None),
            Opponent::nothing()
        );
        assert_eq!(
            Opponent::of_round(&state, Slot(2), Some(Slot(2))),
            Opponent::nothing()
        );
    }

    /// R19.5 (A250): "In a free-for-all it is every other player who is not
    /// out, for the kinds they field and for their positions." R19.8: "a
    /// neighbour's pack therefore stands past one end of the AI's zone", and
    /// its lane is "along the longer side of its owner's own zone".
    #[test]
    fn r19_5_a_free_for_alls_ai_reads_every_players_kinds_and_positions() {
        let mut state = match_on(LayoutId::Ffa4);
        // Slot 0 (across is x, from 875 to 3,125) faces slot 2; slots 1 and
        // 3 are neighbours, whose zones run along y.
        give(
            &mut state,
            Slot(1),
            &[pack_at(UnitKind::Sentinel, point(300, 1_000), false)],
        );
        give(
            &mut state,
            Slot(2),
            &[pack_at(UnitKind::Ranger, point(900, 300), false)],
        );
        give(
            &mut state,
            Slot(3),
            &[pack_at(UnitKind::Chaff, point(3_500, 1_500), false)],
        );
        let read = Opponent::of_round(&state, Slot(0), None);
        assert_eq!(
            read.packs,
            vec![
                seen_of(1, UnitKind::Sentinel, 300, 1_000),
                seen_of(2, UnitKind::Ranger, 900, 900),
                seen_of(3, UnitKind::Chaff, 3_500, 1_500),
            ]
        );
        // Slot 1 (across is y) sees the same board from its side.
        let read = Opponent::of_round(&state, Slot(1), None);
        assert_eq!(
            read.packs,
            vec![
                seen_of(2, UnitKind::Ranger, 300, 900),
                seen_of(3, UnitKind::Chaff, 1_500, 1_500),
            ]
        );
        // A player who is out is not read; the others still are, with
        // their positions.
        put_out(&mut state, Slot(1));
        put_out(&mut state, Slot(2));
        let read = Opponent::of_round(&state, Slot(0), None);
        assert_eq!(read.packs, vec![seen_of(3, UnitKind::Chaff, 3_500, 1_500)]);
        assert_eq!(read.mass(), Some(3_500));
    }

    /// R19.15 (A250): "no pack of its owner ... within 250 of it by their
    /// lanes": another player's pack covers nothing, and a neighbour's
    /// formation is judged along its own zone.
    #[test]
    fn r19_15_exposure_is_by_the_owners_lanes_and_packs() {
        let exposed = |packs: &[OpponentPack]| opponent(packs).has_exposed_pack();
        // The same place across, but far apart in their owner's lanes.
        assert!(exposed(&[
            seen_of(1, UnitKind::Ranger, 300, 800),
            seen_of(1, UnitKind::Chaff, 300, 1_600),
        ]));
        // Far apart across, in one lane.
        assert!(!exposed(&[
            seen_of(1, UnitKind::Ranger, 100, 800),
            seen_of(1, UnitKind::Chaff, 500, 900),
        ]));
        // Another player's Chaff in the same lane covers nothing.
        assert!(exposed(&[
            seen_of(1, UnitKind::Ranger, 300, 800),
            seen_of(2, UnitKind::Chaff, 300, 800),
        ]));
    }

    /// P62.9: in `test-8` the kinds of every other player who is not out
    /// are read, and no positions.
    #[test]
    fn r19_5_in_test_8_no_position_is_read() {
        let mut state = match_on(LayoutId::Test8);
        give(
            &mut state,
            Slot(4),
            &[pack_at(UnitKind::Sniper, point(100, 600), false)],
        );
        let read = Opponent::of_round(&state, Slot(0), None);
        assert_eq!(read.packs.len(), 1);
        assert_eq!(read.packs[0].across, None);
    }

    #[test]
    fn positions_are_read_as_placed_half_turned_or_not_at_all() {
        let mut state = match_on(LayoutId::Duel);
        give(
            &mut state,
            Slot(0),
            &[pack_at(UnitKind::Sniper, point(300, 700), false)],
        );
        let across = |positions| {
            let mut read = Opponent::nothing();
            read.read(&state, Slot(1), Slot(0), positions);
            read.packs[0].across
        };
        assert_eq!(across(Positions::AsPlaced), Some(700));
        assert_eq!(across(Positions::HalfTurned), Some(2_800));
        assert_eq!(across(Positions::NotRead), None);
    }

    /// R19.13: "the mass of the opponent's packs whose positions are read".
    #[test]
    fn r19_13_the_mass_counts_only_packs_whose_positions_are_read() {
        // Rangers (200) at 1,000 and a Sniper (100) at 1,600: 1,200.
        let mut read = opponent(&[seen(UnitKind::Ranger, 1_000), seen(UnitKind::Sniper, 1_600)]);
        assert_eq!(read.mass(), Some(1_200));
        read.packs.push(OpponentPack {
            across: None,
            ..seen(UnitKind::Artillery, 0)
        });
        assert_eq!(read.mass(), Some(1_200));
        assert_eq!(Opponent::nothing().mass(), None);
    }

    /// R19.15: "An opponent's pack is exposed when its kind is long-range
    /// and no pack of theirs with the role Screen or Front stands within
    /// 250 of it across."
    #[test]
    fn r19_15_a_long_range_pack_without_cover_within_250_is_exposed() {
        let exposed = |packs: &[OpponentPack]| opponent(packs).has_exposed_pack();
        assert!(exposed(&[seen(UnitKind::Ranger, 1_000)]));
        // Chaff (Screen) and Sentinels (Front) cover at 250, not at 251.
        for cover in [UnitKind::Chaff, UnitKind::Sentinel, UnitKind::Scout] {
            assert!(!exposed(&[
                seen(UnitKind::Ranger, 1_000),
                seen(cover, 1_250)
            ]));
            assert!(!exposed(&[seen(UnitKind::Ranger, 1_000), seen(cover, 750)]));
            assert!(exposed(&[
                seen(UnitKind::Ranger, 1_000),
                seen(cover, 1_251)
            ]));
            assert!(exposed(&[seen(UnitKind::Ranger, 1_000), seen(cover, 749)]));
        }
        // Shields (Support) and Strikers (Line) cover nothing.
        for other in [UnitKind::Shield, UnitKind::Striker, UnitKind::Sniper] {
            assert!(exposed(&[
                seen(UnitKind::Ranger, 1_000),
                seen(other, 1_000)
            ]));
        }
        // Every long-range kind can be exposed; no other kind is.
        for kind in UnitKind::ALL {
            assert_eq!(
                exposed(&[seen(kind, 1_000)]),
                sim::data::is_long_range(kind),
                "{kind:?}"
            );
        }
        // One exposed pack among covered ones is enough.
        assert!(exposed(&[
            seen(UnitKind::Ranger, 400),
            seen(UnitKind::Chaff, 400),
            seen(UnitKind::Sniper, 2_000),
        ]));
        assert!(!exposed(&[]));
    }

    #[test]
    fn r19_15_packs_whose_positions_are_not_read_are_neither_exposed_nor_cover() {
        let unplaced = |kind| OpponentPack {
            across: None,
            ..seen(kind, 0)
        };
        assert!(!opponent(&[unplaced(UnitKind::Ranger)]).has_exposed_pack());
        assert!(
            opponent(&[seen(UnitKind::Ranger, 1_000), unplaced(UnitKind::Chaff)])
                .has_exposed_pack()
        );
    }

    /// R19.15 (A250): "In a free-for-all the packs of the neighbour past an
    /// end of the zone count for that end's half."
    #[test]
    fn r19_15_a_neighbours_packs_count_for_the_half_at_their_end() {
        let state = match_on(LayoutId::Ffa4);
        let field = Field::of(SeatView::of(&state, Slot(0))).unwrap();
        let read = opponent(&[
            seen_of(1, UnitKind::Ranger, 300, 1_000),
            seen_of(3, UnitKind::Sniper, 3_500, 1_000),
        ]);
        assert_eq!(read.flank_side(&field), FlankSide::Upper);
    }

    /// R19.15: "The flank side is the half of the zone, split at its
    /// middle, opposite which the opponent's packs cost less, the lower
    /// half on a tie."
    #[test]
    fn r19_15_the_flank_side_is_the_half_whose_packs_cost_less() {
        let state = match_on(LayoutId::Duel);
        let field = Field::of(SeatView::of(&state, Slot(1))).unwrap();
        let side = |packs: &[OpponentPack]| opponent(packs).flank_side(&field);
        // Rangers (200) below the middle, 1,750, and a Sniper (100) above.
        assert_eq!(
            side(&[seen(UnitKind::Ranger, 1_000), seen(UnitKind::Sniper, 2_000)]),
            FlankSide::Upper
        );
        assert_eq!(
            side(&[seen(UnitKind::Sniper, 1_000), seen(UnitKind::Ranger, 2_000)]),
            FlankSide::Lower
        );
        // A tie, and no pack at all: the lower half.
        assert_eq!(
            side(&[seen(UnitKind::Sniper, 1_000), seen(UnitKind::Chaff, 2_000)]),
            FlankSide::Lower
        );
        assert_eq!(side(&[]), FlankSide::Lower);
        // P62.4: a pack at the middle is in the upper half; one below it
        // in the lower.
        assert_eq!(side(&[seen(UnitKind::Sniper, 1_750)]), FlankSide::Lower);
        assert_eq!(side(&[seen(UnitKind::Sniper, 1_749)]), FlankSide::Upper);
    }
}
