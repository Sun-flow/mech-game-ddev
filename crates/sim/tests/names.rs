//! The small read-only accessors that other crates use to name a kind, a
//! tech, a round outcome and to find a seat: each answers what its table
//! holds (SPECS.md sections 12.1, 12.3, 12.5 and 13.2).

use sim::data::layout;
use sim::{LayoutId, RoundOutcome, Slot, Tech, UnitKind};

#[test]
fn a_kinds_name_is_its_row_of_the_names_of_section_12_1() {
    for (number, kind) in UnitKind::ALL.into_iter().enumerate() {
        assert_eq!(kind.name(), UnitKind::NAMES[number], "{kind:?}");
    }
    assert_eq!(UnitKind::Striker.name(), "striker");
    assert_eq!(UnitKind::Chaff.name(), "chaff");
    assert_eq!(UnitKind::Interceptor.name(), "interceptor");
}

#[test]
fn a_techs_identifier_is_its_row_of_the_identifiers_of_section_12_3() {
    for (index, tech) in Tech::ALL.into_iter().enumerate() {
        assert_eq!(tech.identifier(), Tech::IDENTIFIERS[index], "{tech:?}");
        assert_eq!(usize::from(tech as u8), index + 1, "{tech:?}");
    }
    assert_eq!(Tech::RangeBoost.identifier(), "range_boost");
    assert_eq!(Tech::FortressMode.identifier(), "fortress_mode");
    assert_eq!(Tech::FlakBurst.identifier(), "flak_burst");
}

#[test]
fn section_13_2_a_round_outcome_is_written_win_draw_or_timeout() {
    assert_eq!(RoundOutcome::Win.name(), "win");
    assert_eq!(RoundOutcome::Draw.name(), "draw");
    assert_eq!(RoundOutcome::Timeout.name(), "timeout");
}

#[test]
fn section_12_5_a_layouts_seat_of_a_slot_is_the_row_with_that_slot() {
    for id in [
        LayoutId::Duel,
        LayoutId::Test8,
        LayoutId::Ffa4,
        LayoutId::Rr8,
    ] {
        let row = layout(id);
        for number in 0..=u8::MAX {
            let slot = Slot(number);
            let by_hand = row.seats.iter().find(|seat| seat.slot == slot);
            assert_eq!(row.seat(slot), by_hand, "{id:?} slot {number}");
        }
        for seat in row.seats {
            assert_eq!(row.seat(seat.slot), Some(seat), "{id:?}");
        }
    }
    assert_eq!(layout(LayoutId::Duel).seat(Slot(2)), None);
    assert_eq!(layout(LayoutId::Ffa4).seat(Slot(4)), None);
}
