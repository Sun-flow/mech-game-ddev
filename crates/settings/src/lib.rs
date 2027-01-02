//! Client settings, the input-action table, key bindings and the settings
//! file (SPECS.md sections 12.10, 12.11 and 13.1).
//!
//! Package 1 wrote every public type and signature. Package 6 owns the whole
//! crate and fills in every body. An interface changes only in a pull request
//! of its own (section 15.6).
//!
//! | Module | Holds |
//! | --- | --- |
//! | [`values`] | The settings and their ranges (section 12.11) |
//! | [`actions`] | The input-action table (section 12.10) |
//! | [`bindings`] | Keys, the two slots of each action, matching and rebinding (section 12.10) |
//! | [`mod@file`] | `settings.toml`: reading, writing and where it lives (sections 12.11 and 13.1) |
//!
//! This crate never reads a clock or a random source (R5.3): the display name
//! of a first start is made by `game`. Match settings are not here: they
//! belong to the lobby (section 5.5).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod actions;
pub(crate) mod bindings;
pub mod file;
pub mod values;

pub use actions::Action;
pub use actions::ActiveWhen;
pub use actions::InputContext;
pub use actions::InputState;
pub use bindings::BindError;
pub use bindings::Bindings;
pub use bindings::KeyChord;
pub use file::FileError;
pub use file::FileValue;
pub use file::Loaded;
pub use file::ResetReason;
pub use values::AiLevel;
pub use values::DiagLevel;
pub use values::DisplayMode;
pub use values::DisplaySettings;
pub use values::EventLevel;
pub use values::HealthBars;
pub use values::InterfaceSettings;
pub use values::LobbyMode;
pub use values::LobbyTable;
pub use values::LobbyTables;
pub use values::LoggingSettings;
pub use values::NetworkSettings;
pub use values::NumberSetting;
pub use values::Settings;
pub use values::TeamPatterns;
pub use values::ValueRange;
