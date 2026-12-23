//! Package 55's tests of the Build screen: the texts of Chaff Bay, the
//! Sentinel's tech 40 (SPECS.md sections 10.5 and 12.3; A194). They stand
//! beside `tests.rs`, in a file of their own (section 18.13).

use sim::{Tech, UnitKind};

use super::texts;

#[test]
fn section_12_3_chaff_bay_has_its_name_its_effect_and_its_letters() {
    assert_eq!(Tech::ChaffBay as u8, 40);
    assert_eq!(texts::tech_name(Tech::ChaffBay), "Chaff Bay");
    assert_eq!(
        texts::tech_effect(Tech::ChaffBay, UnitKind::Sentinel),
        "When it dies, Chaff appear where it stood: 5, and more the higher its maximum HP."
    );
    // Section 10.5, "Icons": a behaviour tech shows two letters.
    assert_eq!(texts::tech_letters(Tech::ChaffBay), Some("CB"));
}
