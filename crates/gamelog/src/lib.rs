//! Everything written to the data folder (SPECS.md sections 13.1 to 13.4):
//! game events as JSON lines, diagnostics through `tracing`, match files and
//! mismatch reports, feedback files, and the folders and file names they
//! live in.
//!
//! An interface changes only in a pull request of its own (section 15.6).
//!
//! | Module | Holds |
//! | --- | --- |
//! | [`folders`] | Where the files live (section 13.1) |
//! | [`json`] | The JSON form of events and mismatch reports (sections 13.2, 13.4) |
//! | [`log`] | The running log: events, diagnostics, match files, reports, the clean-close marker |
//! | [`matches`] | Match files on disk: their names, which files are match files, when a match started (section 13.3) |
//! | [`feedback`] | The feedback file: which files are offered, building and writing it (sections 10.14 and 13.10) |
//!
//! This crate reads the wall clock, for time stamps and file names only
//! (R5.3), and writes files on a background thread (section 5.3). A log never
//! contains display names, chat text, network addresses (outside the
//! diagnostics file with network diagnostics on), user or machine names, or
//! full paths (HR7).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod feedback;
pub(crate) mod folders;
pub(crate) mod json;
pub(crate) mod log;
pub mod matches;

pub use folders::DataFolders;
pub use folders::data_folders;
pub use json::ReportReadError;
pub use json::event_to_json;
pub use json::report_from_json;
pub use json::report_to_json;
pub use log::DiagLevel;
pub use log::GameLog;
pub use log::Levels;
pub use log::LogConfig;
pub use log::files::write_replacing;
