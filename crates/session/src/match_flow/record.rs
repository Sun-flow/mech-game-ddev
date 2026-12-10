//! The match file's contents (SPECS.md section 13.3).
//!
//! Owned by package 21, which fills in every body in this file. The session
//! produces the contents and `gamelog` writes them: the whole file again,
//! after every Result screen and at Game over, through
//! [`crate::Output::match_files`].

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 21 fills them"
)]

use protocol::MatchFile;

use crate::session::Session;

/// The match file as it stands at this moment: every input of the match so
/// far (section 13.3), with `outcome` 0 until the match is over. A mismatch
/// report carries it (section 13.4).
#[allow(dead_code, reason = "called from package 21 on")]
pub(crate) fn match_file(session: &Session) -> MatchFile {
    todo!()
}
