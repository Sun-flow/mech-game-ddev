//! R7.19: what a receiver does with a message of a match that arrives when
//! its own state does not expect it: a protocol error, ignored, kept until
//! it is due, or handled.
//!
//! The host applies this to every message from a client before relaying it
//! (R7.20); a client applies it to what the host relays.

use protocol::Message;
use protocol::hash::DIGEST_EVERY_TICKS;
use protocol::message as wire;
use protocol::report::ReportDigest;
use sim::Slot;
use sim::data::rule_constants;

use crate::match_flow::{MatchSnap, Step};
use crate::online::state::{Received, Watch};

/// What the receiver does with a message (the table of R7.19).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Verdict {
    /// A protocol error, with the fixed phrase that names the check.
    Offence(&'static str),
    /// Nothing: it is about something that is over.
    Ignore,
    /// It was kept, and is handled when the receiver gets there.
    Kept,
    /// The match flow is handed it now.
    Handle,
}

/// How (`round`, `attempt`) stands against the round and attempt the
/// receiver is in.
enum Against {
    /// "Not started yet".
    Ahead,
    /// "Already over".
    Over,
    /// The current one.
    Current,
}

/// Judges (`round`, `attempt`) "against the receiver's own match state: the
/// round and attempt it is in".
fn against(current: (u32, u8), round: u32, attempt: u8) -> Against {
    match (round, attempt).cmp(&current) {
        std::cmp::Ordering::Greater => Against::Ahead,
        std::cmp::Ordering::Less => Against::Over,
        std::cmp::Ordering::Equal => Against::Current,
    }
}

/// R7.19 for a relayed message of a match (`Commit`, `Reveal`, `Digest`,
/// `Continue`, `Rematch`, `Speed`) that arrived from the player in its
/// `from`, in the match as `snap` reads it; `None` outside a match. What is
/// kept is kept in `watch`.
pub(super) fn judge(
    watch: Option<&mut Watch>,
    snap: Option<&MatchSnap>,
    message: &Message,
) -> Verdict {
    // "A match message ... in the lobby or after the receiver reached Game
    // over" and "a Rematch that arrives when the receiver is back in the
    // lobby" are ignored.
    let Some(snap) = snap else {
        return Verdict::Ignore;
    };
    let Some(current) = snap.current() else {
        return match message {
            Message::Rematch(_) => Verdict::Handle,
            _ => Verdict::Ignore,
        };
    };
    let Some(watch) = watch else {
        return Verdict::Ignore;
    };
    match message {
        Message::Commit(commit) => judge_commit(watch, snap, current, commit),
        Message::Reveal(reveal) => judge_reveal(watch, snap, current, reveal),
        Message::Digest(digest) => judge_digest(watch, snap, current, digest),
        Message::Continue(said) => judge_continue(watch, snap, current, said),
        Message::Rematch(said) => {
            watch.keep_rematch(*said);
            Verdict::Kept
        }
        Message::Speed(_) => Verdict::Handle,
        _ => Verdict::Ignore,
    }
}

/// Whether the plan exchange of (`round`, `phase`) is the one the match is
/// in and still runs. A `Commit` or `Reveal` of the current round for any
/// other exchange is about one that is over.
fn exchange_runs(watch: &Watch, round: u32, phase: wire::PhaseKind) -> bool {
    let exchange = &watch.exchange;
    !exchange.over && (round, phase) == (exchange.round, exchange.kind)
}

/// R7.19 for a `Commit`.
fn judge_commit(
    watch: &mut Watch,
    snap: &MatchSnap,
    current: (u32, u8),
    commit: &wire::Commit,
) -> Verdict {
    if commit.attempt != 0 {
        return Verdict::Offence("Commit whose attempt is not 0");
    }
    if commit.round > current.0 {
        return Verdict::Offence("Commit for a round that has not started");
    }
    if commit.round < current.0 || !exchange_runs(watch, commit.round, commit.phase) {
        return Verdict::Ignore;
    }
    let slot = Slot(commit.from);
    if watch.exchange.has_committed(slot) {
        return Verdict::Offence("a second Commit for the same round and phase");
    }
    // A player who is out has no plan to commit to (R8.30).
    if !snap.is_in(slot) {
        return Verdict::Ignore;
    }
    watch.exchange.note_commit(slot);
    Verdict::Handle
}

/// R7.19 for a `Reveal`.
fn judge_reveal(
    watch: &mut Watch,
    snap: &MatchSnap,
    current: (u32, u8),
    reveal: &wire::Reveal,
) -> Verdict {
    if reveal.attempt != 0 {
        return Verdict::Offence("Reveal whose attempt is not 0");
    }
    if reveal.round > current.0 {
        return Verdict::Offence("Reveal for a round that has not started");
    }
    if reveal.round < current.0 || !exchange_runs(watch, reveal.round, reveal.phase) {
        return Verdict::Ignore;
    }
    let slot = Slot(reveal.from);
    if watch.exchange.has_revealed(slot) {
        return Verdict::Offence("a second Reveal for the same round and phase");
    }
    if !snap.is_in(slot) {
        return Verdict::Ignore;
    }
    watch.exchange.note_reveal(slot);
    // "Reveal before the receiver has every Commit" is kept.
    if watch.exchange.all_committed(snap) {
        Verdict::Handle
    } else {
        watch.exchange.keep(reveal.clone());
        Verdict::Kept
    }
}

/// R7.19 for a `Digest`. One that is neither over nor an offence is kept
/// with the battle's digests and compared as soon as the local battle has
/// its counterpart (section 7.5).
fn judge_digest(
    watch: &mut Watch,
    snap: &MatchSnap,
    current: (u32, u8),
    digest: &wire::Digest,
) -> Verdict {
    match against(current, digest.round, digest.attempt) {
        Against::Ahead => {
            return Verdict::Offence("Digest for a round or attempt that has not started");
        }
        Against::Over => return Verdict::Ignore,
        Against::Current => {}
    }
    // The ban phase has no battle.
    if matches!(snap.step, Step::Ban { .. }) {
        return Verdict::Ignore;
    }
    if digest.tick > rule_constants().longest_battle_ticks {
        return Verdict::Offence("Digest whose tick is over the longest battle");
    }
    if !digest.last && !digest.tick.is_multiple_of(DIGEST_EVERY_TICKS) {
        return Verdict::Offence("Digest whose tick is not a multiple of 30 and that is not last");
    }
    let slot = Slot(digest.from);
    // Section 16.5: "two cases come before the board is looked at: a
    // `Digest` from a player who is out is ignored whatever its board,
    // since a player who is out is not compared with (R8.30)".
    if !snap.is_in(slot) {
        return Verdict::Ignore;
    }
    if !snap.boards.contains(&digest.board) {
        // "A client whose own player is out ignores a `Digest` for a board
        // it does not have, since it follows the host's phases (R7.7) and
        // may not hold the round's pairs."
        if !snap.is_in(snap.local) {
            return Verdict::Ignore;
        }
        // "A `Digest` for a board that the round does not have is a
        // protocol error". Outside a round robin the round has board 0.
        return Verdict::Offence("Digest for a board the round does not have");
    }
    if watch.battle.board(digest.board).is_some_and(|board| {
        board
            .from(slot)
            .any(|received| received.digest.tick == digest.tick)
    }) {
        return Verdict::Offence("a second Digest for the same round, attempt and tick");
    }
    watch
        .battle
        .board_mut(digest.board)
        .received
        .push(Received {
            digest: ReportDigest {
                player: slot,
                tick: digest.tick,
                last: digest.last,
                digest: digest.digest,
            },
            same: None,
        });
    Verdict::Kept
}

/// R7.19 for a `Continue`.
fn judge_continue(
    watch: &mut Watch,
    snap: &MatchSnap,
    current: (u32, u8),
    said: &wire::Continue,
) -> Verdict {
    match against(current, said.round, said.attempt) {
        Against::Ahead => {
            return Verdict::Offence("Continue for a round or attempt that has not started");
        }
        Against::Over => return Verdict::Ignore,
        Against::Current => {}
    }
    let slot = Slot(said.from);
    // The ban phase has no Result screen; "a second Continue for the same
    // round and attempt" is ignored.
    if matches!(snap.step, Step::Ban { .. }) || watch.battle.has_continued(slot) {
        return Verdict::Ignore;
    }
    watch.battle.note_continue(slot);
    // "Continue before the receiver's Result screen" is kept. The match
    // flow takes one while its battle still runs, so it is handed over as
    // soon as there is a battle.
    if matches!(snap.step, Step::Battle { .. } | Step::Result { .. }) {
        Verdict::Handle
    } else {
        watch.battle.keep(*said);
        Verdict::Kept
    }
}
