//! The debug tools (SPECS.md section 13.7): what they ask of `game` and
//! which debug views are on.
//!
//! The sandbox screen is in `screens/sandbox.rs`. The debug screens are in
//! English only, are not in the text table and are outside the accessibility
//! checks of section 11, though they are built from the same controls.

pub mod overlay;
pub mod panel;

use sim::{TeamId, TechLevels, UnitKind, WallLayoutId};

/// A request of the debug tools to `game` (section 13.7).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DebugRequest {
    /// A request of the Sandbox screen.
    Sandbox(SandboxRequest),
}

/// A button of the Sandbox screen (section 13.7). `game` runs the sandbox's
/// battle and shows it through a view it builds itself.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SandboxRequest {
    /// Run: place the packs of the setup, apply the techs and create the
    /// battle. Boxed: the setup holds a level for every tech of every kind
    /// of both sides, far more than any other request.
    Run(Box<SandboxSetup>),
    /// Pause.
    Pause,
    /// Step: run one tick.
    Step,
    /// Reset: drop the battle.
    Reset,
    /// Back: drop the battle and return to the main menu. From then on
    /// `game` hands the interface the session's own view again.
    Back,
    /// The speed choice.
    SetSpeed(SandboxSpeed),
}

/// What Run is given: two sides, a seed and a wall layout.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SandboxSetup {
    /// Side 0 and side 1.
    pub sides: [SandboxSide; 2],
    /// The seed field: it seeds the placement and is the round seed.
    pub seed: u64,
    /// The wall layout choice.
    pub wall_layout: WallLayoutId,
}

/// One side of the sandbox: for each pack kind, in the order of section
/// 12.1, how many packs and which techs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SandboxSide {
    /// A count from 0 to 10 for each pack kind.
    pub packs: [u8; UnitKind::COUNT],
    /// The checked techs of each kind.
    pub techs: [TechLevels; UnitKind::COUNT],
}

/// The sandbox's speed choice; the value is the factor.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SandboxSpeed {
    /// 1x.
    X1 = 1,
    /// 2x.
    X2 = 2,
    /// 4x.
    X4 = 4,
    /// 8x.
    X8 = 8,
    /// 16x.
    X16 = 16,
}

/// The check boxes of the debug panel (section 13.7): which debug views are
/// drawn. `game` hands them on to `render`, which draws those that live in
/// the world.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DebugViewChoices {
    /// The distance field of the chosen team, as shaded cells.
    pub distance_field: Option<TeamId>,
    /// The uniform grid.
    pub uniform_grid: bool,
    /// Unit IDs. Only the check box is the interface's: `render` draws the
    /// IDs with the other debug views (section 5.1).
    pub unit_ids: bool,
    /// A line from each unit to its target.
    pub targets: bool,
    /// Hit discs.
    pub hit_discs: bool,
}
