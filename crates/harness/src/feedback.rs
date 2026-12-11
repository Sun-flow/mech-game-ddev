//! `mech-harness feedback FILE DIR` (SPECS.md section 13.10, "Reading one
//! back"): prints a feedback file's codes and ratings and the list of its
//! files, and writes each file back into DIR with the two texts and the
//! settings beside them. It never runs or replays what it writes out.

#![expect(unused_variables, reason = "bodies follow the interface commit")]

use protocol::FeedbackFile;

/// `mech-harness feedback FILE DIR`: status 0 when everything was printed
/// and written; 1 when the feedback file cannot be read, a name in it is
/// not a file name of section 13.1, or a file already exists in DIR; 2,
/// after the usage text, for other arguments.
pub fn feedback_command(args: &[String]) -> u8 {
    todo!()
}

/// The lines printed for a feedback file: `NAME VALUE` for each of
/// `game_version`, `os`, `graphics_backend`, `kind`, `severity`, `screen`,
/// `repeats`, `match`, `round` and `after_crash` (`-` for `null`), then
/// `rating NAME VALUE` for each of the six ratings, then
/// `file NAME TYPE BYTES TRUNCATED` per file.
pub fn feedback_lines(file: &FeedbackFile) -> String {
    todo!()
}
