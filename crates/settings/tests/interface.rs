//! The action list of SPECS.md section 12.10, as far as the interface fixes
//! it. These tests call no placeholder.

use settings::Action;

#[test]
fn the_action_list_has_the_30_actions_of_section_12_10_once_each() {
    assert_eq!(Action::COUNT, 30);
    assert_eq!(Action::ALL.len(), 30);
    for (index, action) in Action::ALL.iter().enumerate() {
        let first = Action::ALL.iter().position(|other| other == action);
        assert_eq!(first, Some(index), "{action:?} is listed twice");
    }
}

#[test]
fn the_action_list_is_in_table_order() {
    assert_eq!(Action::ALL[0], Action::CameraPanUp);
    assert_eq!(Action::ALL[9], Action::CameraResetRotation);
    assert_eq!(Action::ALL[10], Action::BuildRotate);
    assert_eq!(Action::ALL[16], Action::BuildLockIn);
    assert_eq!(Action::ALL[17], Action::BuildCards);
    assert_eq!(Action::ALL[18], Action::BattleSpeedUp);
    assert_eq!(Action::ALL[22], Action::BattleNextBoard);
    assert_eq!(Action::ALL[23], Action::BattlePreviousBoard);
    assert_eq!(Action::ALL[24], Action::ChatOpen);
    assert_eq!(Action::ALL[25], Action::GameoverRematch);
    assert_eq!(Action::ALL[26], Action::DisplayToggleFullscreen);
    assert_eq!(Action::ALL[27], Action::FeedbackOpen);
    assert_eq!(Action::ALL[29], Action::DebugPanel);
    let mut sorted = Action::ALL;
    sorted.sort();
    assert_eq!(sorted, Action::ALL, "ALL is not in declaration order");
}
