//! The JSON form of game events and mismatch reports (SPECS.md sections
//! 13.2 and 13.4). The types are plain data in `protocol`; their JSON form
//! lives here, in the crate that writes the files and may use the JSON
//! library (section 5.1).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 8 fills them"
)]

use protocol::{GameEvent, MismatchReport};
use serde_json::{Map, Value};

/// Section 13.2: the event as one JSON object without `t` and `instance`:
/// `ev`, then `match`, `round`, `attempt` and `tick` where the context has
/// them, then the event's own fields. A digest is 32 hexadecimal digits, a
/// commitment 64, a seed 16; a unit kind is its lower-case name and a tech
/// its identifier; positions are numbers in world units; a value that does
/// not apply is `null`.
pub fn event_to_json(event: &GameEvent) -> Map<String, Value> {
    todo!()
}

/// Section 13.4: the report as its JSON object.
pub fn report_to_json(report: &MismatchReport) -> Value {
    todo!()
}

/// Why a mismatch report could not be read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ReportReadError {
    /// The text is not JSON.
    NotJson,
    /// The JSON is not a report: a field is missing, of the wrong type or
    /// out of range. `field` names it.
    Field {
        /// The field's name in the JSON object.
        field: &'static str,
    },
}

/// Reads a report from the JSON text of section 13.4. A report is a file,
/// so reading one never panics (R5.5).
pub fn report_from_json(text: &str) -> Result<MismatchReport, ReportReadError> {
    todo!()
}
