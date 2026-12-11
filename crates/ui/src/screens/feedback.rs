//! The Feedback screen (SPECS.md section 10.14).
//!
//! Owned by package 36, which fills in this file: the fields of [`State`],
//! the body of [`show`] and the entries of [`TEXT`].
//!
//! The router opens it with "Send feedback" on the Main menu, the Escape
//! menu and Game over, with the main menu's crash offer, and with
//! `feedback.open` on every screen while no text field has focus and no
//! dialog is showing; it sets [`State`] up for where it was opened
//! ([`State::opening`]). Like Settings, opened in a match it leaves the
//! match running underneath, and Cancel and Done return to where it was
//! opened. The files it offers, the save and the browser come from `game`
//! through `AppStatus::feedback`; Save, "Send on GitHub" and "Send it
//! myself" are `AppRequest`s.

#![expect(unused_variables, reason = "the body follows the interface commit")]

use protocol::feedback::FeedbackScreen;

use crate::base::context::ScreenContext;
use crate::base::text::TextEntry;

/// What the screen keeps from one frame to the next: the answers so far and
/// what is open.
#[derive(Debug, Default)]
pub struct State {}

impl State {
    /// The form as it opens (section 10.14): nothing chosen, How bad "Not
    /// sure", How often "Not tried again", every rating "Skip", empty texts,
    /// Where set to `screen`; from the crash offer (`after_crash`), About is
    /// "Crash or freeze" and Where "Somewhere else".
    pub fn opening(screen: FeedbackScreen, after_crash: bool) -> State {
        todo!()
    }
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    todo!()
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

const fn entry(key: &'static str, english: &'static str) -> TextEntry {
    TextEntry { key, english }
}

/// The heading.
pub const HEADING: TextEntry = entry("feedback.heading", "Feedback");
/// The line under the heading.
pub const INTRO: TextEntry = entry(
    "feedback.intro",
    "The game sends nothing. It saves a file, and you choose how to send it.",
);
/// About.
pub const ABOUT: TextEntry = entry("feedback.about", "About");
/// The first half of About's choices.
pub const PROBLEMS: TextEntry = entry("feedback.about.problems", "Problems");
/// The second half of About's choices.
pub const FEEDBACK: TextEntry = entry("feedback.about.feedback", "Feedback");
/// About's choices, in the order of `FeedbackKind::ALL`.
pub const KIND_NAMES: [TextEntry; 9] = [
    entry("feedback.kind.bug", "Bug"),
    entry("feedback.kind.crash", "Crash or freeze"),
    entry("feedback.kind.net", "Connection or results"),
    entry("feedback.kind.perf", "Slow or stuttering"),
    entry("feedback.kind.balance", "Balance"),
    entry("feedback.kind.feel", "Feel"),
    entry("feedback.kind.interface", "Interface"),
    entry("feedback.kind.idea", "Idea"),
    entry("feedback.kind.general", "General"),
];
/// What "Feel" covers, its tooltip.
pub const FEEL_HINT: TextEntry = entry("feedback.kind.feel.hint", "Controls, camera, pace");
/// How bad.
pub const HOW_BAD: TextEntry = entry("feedback.how_bad", "How bad");
/// How bad's choices, in the order of `Severity::ALL`.
pub const SEVERITY_NAMES: [TextEntry; 4] = [
    entry("feedback.severity.sev1", "Can't play"),
    entry("feedback.severity.sev2", "Wrong, but I can play"),
    entry("feedback.severity.sev3", "A problem with a way round"),
    entry("feedback.severity.sev4", "Only looks wrong"),
];
/// How bad's last choice, written as `null`.
pub const NOT_SURE: TextEntry = entry("feedback.severity.not_sure", "Not sure");
/// Where.
pub const WHERE: TextEntry = entry("feedback.where", "Where");
/// Where's choices, in the order of `FeedbackScreen::ALL`.
pub const SCREEN_NAMES: [TextEntry; 11] = [
    entry("feedback.screen.main_menu", "Main menu"),
    entry("feedback.screen.lobby", "Lobby"),
    entry("feedback.screen.draft_ban", "Draft/ban"),
    entry("feedback.screen.build", "Build"),
    entry("feedback.screen.battle", "Battle"),
    entry("feedback.screen.result", "Round result"),
    entry("feedback.screen.game_over", "Game over"),
    entry("feedback.screen.settings", "Settings"),
    entry("feedback.screen.replay", "Replay"),
    entry("feedback.screen.other", "Somewhere else"),
    entry("feedback.screen.all", "The whole game"),
];
/// How often.
pub const HOW_OFTEN: TextEntry = entry("feedback.how_often", "How often");
/// How often's choices, in the order of `Repeats::ALL`.
pub const REPEATS_NAMES: [TextEntry; 4] = [
    entry("feedback.repeats.always", "Every time"),
    entry("feedback.repeats.sometimes", "Sometimes"),
    entry("feedback.repeats.once", "Once"),
    entry("feedback.repeats.not_tried", "Not tried again"),
];
/// The heading of the ratings.
pub const RATINGS: TextEntry = entry("feedback.ratings", "How is it so far? (optional)");
/// The six rows of the ratings, in the order of `Ratings::NAMES`.
pub const RATING_NAMES: [TextEntry; 6] = [
    entry("feedback.rating.balance", "Balance"),
    entry("feedback.rating.feel", "Feel"),
    entry("feedback.rating.interface", "Interface"),
    entry("feedback.rating.look", "Look"),
    entry("feedback.rating.performance", "Performance"),
    entry("feedback.rating.fun", "Fun"),
];
/// What a rating of 1 means.
pub const POOR: TextEntry = entry("feedback.rating.poor", "Poor");
/// What a rating of 5 means.
pub const GREAT: TextEntry = entry("feedback.rating.great", "Great");
/// A rating's last choice, written as `null`.
pub const SKIP: TextEntry = entry("feedback.rating.skip", "Skip");
/// The first text, for a problem.
pub const WHAT_HAPPENED: TextEntry = entry("feedback.details.problem", "What happened");
/// The first text, otherwise.
pub const WHAT_DO_YOU_THINK: TextEntry = entry("feedback.details.feedback", "What do you think");
/// The second text, for a problem.
pub const WHAT_EXPECTED: TextEntry = entry("feedback.wanted.problem", "What you expected");
/// The second text, otherwise.
pub const WHAT_BETTER: TextEntry = entry("feedback.wanted.feedback", "What would make it better");
/// The count of characters under a text, from near its limit on. N is the
/// count and LIMIT the most the field takes.
pub const COUNT: TextEntry = entry("feedback.count", "N of LIMIT characters");
/// Under the first text.
pub const NO_PERSONAL_DETAILS: TextEntry = entry(
    "feedback.no_personal_details",
    "Please write no names, addresses or other personal details.",
);
/// Attach.
pub const ATTACH: TextEntry = entry("feedback.attach", "Attach");
/// The kinds of the offered files, in the order of `AttachmentType`:
/// events, diagnostics, match, report.
pub const FILE_KINDS: [TextEntry; 4] = [
    entry("feedback.file.events", "Event log"),
    entry("feedback.file.diagnostics", "Diagnostics log"),
    entry("feedback.file.match", "Match file"),
    entry("feedback.file.report", "Mismatch report"),
];
/// One offered file's box: its kind, its file name and its size in KB
/// rounded up.
pub const FILE_BOX: TextEntry = entry("feedback.file.box", "KIND: FILE (N KB)");
/// The mark of a diagnostics log that holds network addresses.
pub const HOLDS_ADDRESSES: TextEntry = entry("feedback.file.addresses", "Holds network addresses");
/// The last box.
pub const SETTINGS_BOX: TextEntry = entry("feedback.settings", "Settings (without your name)");
/// With no file to offer.
pub const NO_LOGS: TextEntry = entry("feedback.no_logs", "No logs to attach.");
/// Save.
pub const SAVE: TextEntry = entry("feedback.save", "Save");
/// Save's tooltip while it is disabled.
pub const CHOOSE_FIRST: TextEntry =
    entry("feedback.choose_first", "Choose what this is about first");
/// The message line while saving.
pub const SAVING: TextEntry = entry("feedback.saving", "Saving...");
/// The message line once saved. FILE is the file name only.
pub const SAVED: TextEntry = entry(
    "feedback.saved",
    "Saved as FILE (N KB). How do you want to send it?",
);
/// The message line when the save failed.
pub const NOT_SAVED: TextEntry = entry("feedback.not_saved", "The file could not be saved.");
/// "Send on GitHub".
pub const SEND_ON_GITHUB: TextEntry = entry("feedback.github", "Send on GitHub");
/// The line of "Send on GitHub". FILE is the file name only.
pub const GITHUB_LINE: TextEntry = entry(
    "feedback.github.line",
    "Opens a public page in your browser. Your GitHub name shows with what you post. Drag FILE into it.",
);
/// Why "Send on GitHub" is disabled for a file over 25 MB.
pub const TOO_LARGE: TextEntry = entry(
    "feedback.github.too_large",
    "Too large for a GitHub issue. Send it yourself.",
);
/// "Send it myself".
pub const SEND_MYSELF: TextEntry = entry("feedback.myself", "Send it myself");
/// The line of "Send it myself".
pub const MYSELF_LINE: TextEntry = entry(
    "feedback.myself.line",
    "Shows the file. Send it the way your build's instructions say, for example attached to an email or a message.",
);
/// Done.
pub const DONE: TextEntry = entry("feedback.done", "Done");
/// The message line when the browser could not be started.
pub const BROWSER_FAILED: TextEntry =
    entry("feedback.browser_failed", "Could not open the browser.");
/// Cancel or Escape after a choice or some text.
pub const DISCARD_QUESTION: TextEntry =
    entry("feedback.discard.question", "Discard this feedback?");
/// The question's action.
pub const DISCARD: TextEntry = entry("feedback.discard", "Discard");
/// The question's safe answer.
pub const KEEP_EDITING: TextEntry = entry("feedback.keep_editing", "Keep editing");
/// Section 13.10: the ending of a text shortened to fit the address of a
/// new issue.
pub const CUT: TextEntry = entry(
    "feedback.github.cut",
    "(cut: the whole text is in the file)",
);
/// Section 13.10: the last line of a new issue. FILE is the feedback
/// file's name.
pub const ATTACH_HERE: TextEntry = entry(
    "feedback.github.attach_here",
    "Attach FILE here: drag it from the folder the game showed into this box.",
);

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &[
    HEADING,
    INTRO,
    ABOUT,
    PROBLEMS,
    FEEDBACK,
    KIND_NAMES[0],
    KIND_NAMES[1],
    KIND_NAMES[2],
    KIND_NAMES[3],
    KIND_NAMES[4],
    KIND_NAMES[5],
    KIND_NAMES[6],
    KIND_NAMES[7],
    KIND_NAMES[8],
    FEEL_HINT,
    HOW_BAD,
    SEVERITY_NAMES[0],
    SEVERITY_NAMES[1],
    SEVERITY_NAMES[2],
    SEVERITY_NAMES[3],
    NOT_SURE,
    WHERE,
    SCREEN_NAMES[0],
    SCREEN_NAMES[1],
    SCREEN_NAMES[2],
    SCREEN_NAMES[3],
    SCREEN_NAMES[4],
    SCREEN_NAMES[5],
    SCREEN_NAMES[6],
    SCREEN_NAMES[7],
    SCREEN_NAMES[8],
    SCREEN_NAMES[9],
    SCREEN_NAMES[10],
    HOW_OFTEN,
    REPEATS_NAMES[0],
    REPEATS_NAMES[1],
    REPEATS_NAMES[2],
    REPEATS_NAMES[3],
    RATINGS,
    RATING_NAMES[0],
    RATING_NAMES[1],
    RATING_NAMES[2],
    RATING_NAMES[3],
    RATING_NAMES[4],
    RATING_NAMES[5],
    POOR,
    GREAT,
    SKIP,
    WHAT_HAPPENED,
    WHAT_DO_YOU_THINK,
    WHAT_EXPECTED,
    WHAT_BETTER,
    COUNT,
    NO_PERSONAL_DETAILS,
    ATTACH,
    FILE_KINDS[0],
    FILE_KINDS[1],
    FILE_KINDS[2],
    FILE_KINDS[3],
    FILE_BOX,
    HOLDS_ADDRESSES,
    SETTINGS_BOX,
    NO_LOGS,
    SAVE,
    CHOOSE_FIRST,
    SAVING,
    SAVED,
    NOT_SAVED,
    SEND_ON_GITHUB,
    GITHUB_LINE,
    TOO_LARGE,
    SEND_MYSELF,
    MYSELF_LINE,
    DONE,
    BROWSER_FAILED,
    DISCARD_QUESTION,
    DISCARD,
    KEEP_EDITING,
    CUT,
    ATTACH_HERE,
];
