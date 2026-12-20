//! What the network side keeps about the match in flight (SPECS.md
//! sections 7.4 to 7.6): who committed and revealed, the digests of the
//! battle, what is kept until it is due (R7.19), and each player's waiting
//! allowance (R7.14).

use protocol::message::{self as wire, PhaseKind};
use protocol::report::ReportDigest;
use protocol::{MatchId, Message, StateDigest};
use sim::Slot;

use crate::constants::FLOW_CONSTANTS;
use crate::match_flow::{MatchSnap, Step};
use crate::view::ResultClock;

/// A flag per slot.
type PerSlot = [bool; Slot::COUNT];

/// Reads the flag of `slot`; a slot outside the table has none.
fn flag(flags: &PerSlot, slot: Slot) -> bool {
    flags.get(usize::from(slot.0)).copied().unwrap_or(false)
}

/// Sets the flag of `slot`.
fn set_flag(flags: &mut PerSlot, slot: Slot) {
    if let Some(flag) = flags.get_mut(usize::from(slot.0)) {
        *flag = true;
    }
}

/// A `Digest` of the player in `player` as the battle's digests keep it,
/// and as a mismatch report lists it (section 13.4): the local client's
/// own, noted when it is said, and another player's, kept when it arrives
/// (R7.19).
pub(in crate::online) fn report_digest(player: Slot, digest: &wire::Digest) -> ReportDigest {
    ReportDigest {
        player,
        tick: digest.tick,
        last: digest.last,
        digest: digest.digest,
    }
}

/// One match, from `Start` until the session leaves it or returns to the
/// lobby.
#[derive(Debug)]
pub(in crate::online) struct Watch {
    /// The match ID of `Start`.
    pub(in crate::online) match_id: MatchId,
    /// R7.14: each player's waiting allowance, by slot.
    allowances: [Allowance; Slot::COUNT],
    /// When the allowances were last counted.
    counted_ms: u64,
    /// The plan exchange of the phase the match is in.
    pub(in crate::online) exchange: Exchange,
    /// The battle of the round and attempt the match is in.
    pub(in crate::online) battle: Battle,
    /// R7.19: `Rematch` messages kept until Game over.
    rematches: Vec<wire::Rematch>,
    /// The player who was last found gone, for the banner (section 7.6).
    pub(in crate::online) gone_banner: Option<Slot>,
    /// On a client: its connection to the host closed without the host
    /// saying why ("Connection lost").
    pub(in crate::online) host_lost: bool,
    /// R7.14, case 5: when the `Phase` the host owes was due.
    pub(in crate::online) phase_due_ms: Option<u64>,
}

/// R7.14: one player's waiting allowance.
#[derive(Clone, Copy, Debug)]
struct Allowance {
    /// What is left of the 60 s.
    left_ms: u32,
    /// Since when the player has been late, while they are.
    late_since_ms: Option<u64>,
}

/// What counting a player's allowance found (R7.14, section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::online) enum Lateness {
    /// Nothing to say.
    Unchanged,
    /// The player became late, with this much allowance left.
    Began(u32),
    /// The player stopped being late, with this much allowance left.
    Ended(u32),
    /// The allowance reached 0: the player is gone.
    Overdue,
}

/// The plan exchange of one phase (section 7.4), as far as the network
/// side follows it.
#[derive(Debug)]
pub(in crate::online) struct Exchange {
    /// The round: 0 in the ban phase.
    pub(in crate::online) round: u32,
    /// Ban or build.
    pub(in crate::online) kind: PhaseKind,
    /// Whether the plans were applied: the exchange is over.
    pub(in crate::online) over: bool,
    /// Whose `Commit` is held.
    committed: PerSlot,
    /// Whose `Reveal` arrived, handled or kept.
    revealed: PerSlot,
    /// R7.19: `Reveal` messages kept until every `Commit` is held.
    reveals: Vec<wire::Reveal>,
    /// When every commitment was in (R7.14, case 3).
    pub(in crate::online) all_in_ms: Option<u64>,
    /// When the phase's timer will end, while it runs.
    timer_ends_ms: Option<u64>,
    /// When the phase's timer ended (R7.14, case 2).
    pub(in crate::online) timer_ended_ms: Option<u64>,
}

impl Exchange {
    /// The exchange of a phase that just started.
    fn new(round: u32, kind: PhaseKind) -> Exchange {
        Exchange {
            round,
            kind,
            over: false,
            committed: [false; Slot::COUNT],
            revealed: [false; Slot::COUNT],
            reveals: Vec::new(),
            all_in_ms: None,
            timer_ends_ms: None,
            timer_ended_ms: None,
        }
    }

    /// Whether the `Commit` of the player in `slot` is held.
    pub(in crate::online) fn has_committed(&self, slot: Slot) -> bool {
        flag(&self.committed, slot)
    }

    /// Whether the `Reveal` of the player in `slot` arrived.
    pub(in crate::online) fn has_revealed(&self, slot: Slot) -> bool {
        flag(&self.revealed, slot)
    }

    /// The `Commit` of the player in `slot` is held from now on.
    pub(in crate::online) fn note_commit(&mut self, slot: Slot) {
        set_flag(&mut self.committed, slot);
    }

    /// The `Reveal` of the player in `slot` arrived.
    pub(in crate::online) fn note_reveal(&mut self, slot: Slot) {
        set_flag(&mut self.revealed, slot);
    }

    /// R7.19: keeps a `Reveal` until every `Commit` is held.
    pub(in crate::online) fn keep(&mut self, reveal: wire::Reveal) {
        self.reveals.push(reveal);
    }

    /// Follows the phase of the exchange as `snap` reads it: whether the
    /// plans were applied (`over`), the moment every commitment was in
    /// (R7.14, case 3), and when the phase's timer ends or ended (case 2).
    fn follow(&mut self, snap: &MatchSnap, over: bool, now_ms: u64) {
        self.over = over;
        if !over && self.all_in_ms.is_none() && self.all_committed(snap) {
            self.all_in_ms = Some(now_ms);
        }
        let timer_left_ms = match snap.step {
            Step::Ban { timer_left_ms, .. } => timer_left_ms,
            Step::Build { timer_left_ms, .. } => timer_left_ms,
            _ => None,
        };
        match timer_left_ms {
            Some(0) if self.timer_ended_ms.is_none() => {
                let ended_ms = self.timer_ends_ms.map_or(now_ms, |at_ms| at_ms.min(now_ms));
                self.timer_ended_ms = Some(ended_ms);
            }
            Some(left_ms) if left_ms > 0 => {
                self.timer_ends_ms = Some(now_ms.saturating_add(u64::from(left_ms)));
            }
            _ => {}
        }
    }

    /// R7.9: whether a `Commit` is held "from every player still in the
    /// match". The commitments that arrive are those of people: an AI seat
    /// sends none (R16.9), and the match flow makes its commitment the
    /// moment every person's is held.
    pub(in crate::online) fn all_committed(&self, snap: &MatchSnap) -> bool {
        snap.players
            .iter()
            .filter(|player| player.person && !player.out)
            .all(|player| self.has_committed(player.slot))
    }
}

/// The local battle's end (section 7.5).
#[derive(Clone, Copy, Debug)]
pub(in crate::online) struct LocalEnd {
    /// The tick the battle ended on.
    pub(in crate::online) tick: u32,
    /// The final digest.
    pub(in crate::online) digest: StateDigest,
    /// When it ended, on the local clock (R7.14, case 4).
    pub(in crate::online) at_ms: u64,
}

/// A digest another player sent, with how its comparison ended.
#[derive(Clone, Copy, Debug)]
pub(in crate::online) struct Received {
    /// The digest as it arrived.
    pub(in crate::online) digest: ReportDigest,
    /// Whether it equals the local one, once compared.
    pub(in crate::online) same: Option<bool>,
}

/// The digests of one battle state (section 7.5): the one battle of a
/// round, or in a round robin one board of it (R16.7).
#[derive(Debug)]
pub(in crate::online) struct BoardDigests {
    /// The board's number; 0 outside a round robin (section 16.5).
    pub(in crate::online) board: u8,
    /// The digests this client sent, in order.
    pub(in crate::online) local: Vec<ReportDigest>,
    /// The local battle's end, once it is over.
    pub(in crate::online) ended: Option<LocalEnd>,
    /// The digests received, in the order they came.
    pub(in crate::online) received: Vec<Received>,
    /// The lowest tick at which a received digest differed.
    pub(in crate::online) first_bad_tick: Option<u32>,
}

impl BoardDigests {
    /// The digests received from the player in `slot`.
    pub(in crate::online) fn from(&self, slot: Slot) -> impl Iterator<Item = &Received> {
        self.received
            .iter()
            .filter(move |received| received.digest.player == slot)
    }

    /// Whether a digest of the player in `slot` differed on this board.
    pub(in crate::online) fn differed(&self, slot: Slot) -> bool {
        self.from(slot).any(|received| received.same == Some(false))
    }
}

/// The digests of one battle: a round and an attempt (section 7.5). In a
/// round robin the battle is fought on boards, each with digests of its own
/// (R16.7); in every other mode it has the one board 0.
#[derive(Debug)]
pub(in crate::online) struct Battle {
    /// The round.
    pub(in crate::online) round: u32,
    /// The attempt.
    pub(in crate::online) attempt: u8,
    /// The digests of each board a digest was sent or received for, in the
    /// order the boards were first heard of.
    pub(in crate::online) boards: Vec<BoardDigests>,
    /// Whether the match flow was told how the confirmation ended.
    pub(in crate::online) settled: bool,
    /// R7.13 with three or more players: the players who forfeited in this
    /// battle because they were gone before their `last` digest arrived.
    /// Their digests no longer decide the round; a mismatch report is
    /// still written where one had differed.
    forfeited: Vec<Slot>,
    /// Whose `Continue` arrived, handled or kept (R7.22).
    continued: PerSlot,
    /// R7.19: `Continue` messages kept until the local Result screen.
    continues: Vec<wire::Continue>,
}

impl Battle {
    /// The battle of a round and attempt that has just become current.
    fn new(round: u32, attempt: u8) -> Battle {
        Battle {
            round,
            attempt,
            boards: Vec::new(),
            settled: false,
            forfeited: Vec::new(),
            continued: [false; Slot::COUNT],
            continues: Vec::new(),
        }
    }

    /// The digests of the board numbered `board`, if any were sent or
    /// received.
    pub(in crate::online) fn board(&self, board: u8) -> Option<&BoardDigests> {
        self.boards.iter().find(|held| held.board == board)
    }

    /// The digests of the board numbered `board`, to add to.
    pub(in crate::online) fn board_mut(&mut self, board: u8) -> &mut BoardDigests {
        let index = match self.boards.iter().position(|held| held.board == board) {
            Some(index) => index,
            None => {
                self.boards.push(BoardDigests {
                    board,
                    local: Vec::new(),
                    ended: None,
                    received: Vec::new(),
                    first_bad_tick: None,
                });
                self.boards.len().saturating_sub(1)
            }
        };
        // The index was found or pushed just above.
        &mut self.boards[index]
    }

    /// The local battle's end, once it is over: in a round robin "the
    /// Battle state ends on a client when every board's battle is over"
    /// (R16.7), so the end of the board of `boards` (the round's boards)
    /// that ended last; `None` while one of them still runs.
    pub(in crate::online) fn ended(&self, boards: &[u8]) -> Option<LocalEnd> {
        let mut latest: Option<LocalEnd> = None;
        for board in boards {
            let end = self.board(*board)?.ended?;
            if latest.is_none_or(|held| (end.at_ms, end.tick) >= (held.at_ms, held.tick)) {
                latest = Some(end);
            }
        }
        latest
    }

    /// The digests received from the player in `slot`, on every board.
    pub(in crate::online) fn from(&self, slot: Slot) -> impl Iterator<Item = &Received> {
        self.boards.iter().flat_map(move |board| board.from(slot))
    }

    /// Whether the `last` digest of the player in `slot` arrived, for every
    /// board of `boards` (the round's boards): one per board (R16.7).
    pub(in crate::online) fn has_last(&self, slot: Slot, boards: &[u8]) -> bool {
        boards.iter().all(|board| {
            self.board(*board)
                .is_some_and(|held| held.from(slot).any(|received| received.digest.last))
        })
    }

    /// Whether a digest of the player in `slot` differed in this attempt,
    /// on any board.
    pub(in crate::online) fn differed(&self, slot: Slot) -> bool {
        self.boards.iter().any(|board| board.differed(slot))
    }

    /// R7.13: the players in `slots` forfeited in this battle, gone before
    /// their `last` digest arrived.
    pub(in crate::online) fn note_forfeited(&mut self, slots: &[Slot]) {
        self.forfeited.extend_from_slice(slots);
    }

    /// The players who forfeited in this battle, gone before their `last`
    /// digest arrived (R7.13), in the order they did.
    pub(in crate::online) fn forfeited(&self) -> &[Slot] {
        &self.forfeited
    }

    /// Whether a `Continue` of the player in `slot` arrived.
    pub(in crate::online) fn has_continued(&self, slot: Slot) -> bool {
        flag(&self.continued, slot)
    }

    /// A `Continue` of the player in `slot` arrived.
    pub(in crate::online) fn note_continue(&mut self, slot: Slot) {
        set_flag(&mut self.continued, slot);
    }

    /// R7.19: keeps a `Continue` until the local Result screen.
    pub(in crate::online) fn keep(&mut self, said: wire::Continue) {
        self.continues.push(said);
    }
}

impl Watch {
    /// The watch of a match that just started.
    pub(in crate::online) fn new(match_id: MatchId, now_ms: u64) -> Watch {
        Watch {
            match_id,
            allowances: [Allowance {
                left_ms: FLOW_CONSTANTS.waiting_allowance_ms,
                late_since_ms: None,
            }; Slot::COUNT],
            counted_ms: now_ms,
            exchange: Exchange::new(0, PhaseKind::Ban),
            battle: Battle::new(0, 0),
            rematches: Vec::new(),
            gone_banner: None,
            host_lost: false,
            phase_due_ms: None,
        }
    }

    /// Makes the exchange of (`round`, `kind`) the current one, if a later
    /// one than the current.
    fn enter_exchange(&mut self, round: u32, kind: PhaseKind) {
        let later = round > self.exchange.round
            || (round == self.exchange.round
                && kind == PhaseKind::Build
                && self.exchange.kind == PhaseKind::Ban);
        if later {
            self.exchange = Exchange::new(round, kind);
        }
    }

    /// Makes the battle of (`round`, `attempt`) the current one, if a later
    /// one than the current.
    fn enter_battle(&mut self, round: u32, attempt: u8) {
        if (round, attempt) > (self.battle.round, self.battle.attempt) {
            self.battle = Battle::new(round, attempt);
            self.phase_due_ms = None;
        }
    }

    /// Follows the match flow to the state it is in now: the round, attempt
    /// and phase that are current, the phase's timer, the moment every
    /// commitment was in, and the moment a `Phase` of the host became due.
    pub(in crate::online) fn follow(&mut self, snap: &MatchSnap, now_ms: u64) {
        if let Some((round, attempt)) = snap.current() {
            self.enter_battle(round, attempt);
        }
        let Some((round, kind, over)) = snap.exchange() else {
            return;
        };
        self.enter_exchange(round, kind);
        self.exchange.follow(snap, over, now_ms);
        self.follow_phase_owed(snap.step, now_ms);
    }

    /// R7.14, case 5: notes the moment a `Phase` of the host became due, in
    /// the state `step`: "the one after the bans (due 2 s after the
    /// observer applied them, R7.9) or the one after a Result screen (due
    /// when the observer's screen was done, R7.22)". None is owed in any
    /// other state.
    fn follow_phase_owed(&mut self, step: Step, now_ms: u64) {
        let owed_from_ms = match step {
            Step::Ban { shown: true, .. } => {
                Some(now_ms.saturating_add(u64::from(FLOW_CONSTANTS.show_bans_ms)))
            }
            Step::Result {
                clock: ResultClock::WaitingForHost,
                ..
            } => Some(now_ms),
            _ => None,
        };
        match owed_from_ms {
            Some(due_ms) => {
                self.phase_due_ms.get_or_insert(due_ms);
            }
            None => self.phase_due_ms = None,
        }
    }

    /// Takes note of a message the local client says: its own commitment
    /// and plan, its digests (section 7.5) and its `Continue`.
    pub(in crate::online) fn said(&mut self, message: &Message, local: Slot, now_ms: u64) {
        if message.sender() != local.0 {
            return;
        }
        match message {
            Message::Commit(commit) => {
                self.enter_exchange(commit.round, commit.phase);
                if (commit.round, commit.phase) == (self.exchange.round, self.exchange.kind) {
                    self.exchange.note_commit(local);
                }
            }
            Message::Reveal(reveal)
                if (reveal.round, reveal.phase) == (self.exchange.round, self.exchange.kind) =>
            {
                self.exchange.note_reveal(local);
            }
            Message::Digest(digest) => self.said_digest(digest, local, now_ms),
            Message::Continue(said)
                if (said.round, said.attempt) == (self.battle.round, self.battle.attempt) =>
            {
                self.battle.note_continue(local);
            }
            _ => {}
        }
    }

    /// Section 7.5: takes note of a digest of the local battle as this
    /// client sends it: it is what the others' digests for its board are
    /// compared with, and its `last` one is the local end of that board.
    fn said_digest(&mut self, digest: &wire::Digest, local: Slot, now_ms: u64) {
        self.enter_battle(digest.round, digest.attempt);
        if (digest.round, digest.attempt) != (self.battle.round, self.battle.attempt) {
            return;
        }
        let board = self.battle.board_mut(digest.board);
        board.local.push(report_digest(local, digest));
        if digest.last {
            board.ended = Some(LocalEnd {
                tick: digest.tick,
                digest: digest.digest,
                at_ms: now_ms,
            });
        }
    }

    /// R7.19: keeps a `Rematch` until Game over.
    pub(in crate::online) fn keep_rematch(&mut self, said: wire::Rematch) {
        // A player's latest answer stands: one is kept per player.
        self.rematches.retain(|kept| kept.from != said.from);
        self.rematches.push(said);
    }

    /// R7.19, "kept, and handled when the receiver gets there": the kept
    /// messages that are due in the state the match is in now, in the order
    /// they came. They are no longer kept.
    pub(in crate::online) fn take_due(&mut self, snap: &MatchSnap) -> Vec<Message> {
        let mut due = Vec::new();
        if !self.exchange.over && self.exchange.all_committed(snap) {
            due.extend(self.exchange.reveals.drain(..).map(Message::Reveal));
        }
        if matches!(snap.step, Step::Battle { .. } | Step::Result { .. })
            && snap.current() == Some((self.battle.round, self.battle.attempt))
        {
            due.extend(self.battle.continues.drain(..).map(Message::Continue));
        }
        if snap.is_over() {
            due.extend(self.rematches.drain(..).map(Message::Rematch));
        }
        due
    }

    /// R7.14: counts the allowance of the player in `slot` up to `now_ms`.
    /// `late_from_ms` is the moment from which the player counts as late,
    /// if they are late now. "While a player is late their allowance
    /// decreases in real time (once, however many of the five hold)."
    pub(in crate::online) fn count_allowance(
        &mut self,
        slot: Slot,
        late_from_ms: Option<u64>,
        now_ms: u64,
    ) -> Lateness {
        let since_counted_ms = now_ms.saturating_sub(self.counted_ms);
        let Some(allowance) = self.allowances.get_mut(usize::from(slot.0)) else {
            return Lateness::Unchanged;
        };
        let spend = |allowance: &mut Allowance, spent_ms: u64| {
            let spent_ms = u32::try_from(spent_ms).unwrap_or(u32::MAX);
            allowance.left_ms = allowance.left_ms.saturating_sub(spent_ms);
        };
        let change = match (allowance.late_since_ms, late_from_ms) {
            (None, None) => return Lateness::Unchanged,
            (None, Some(from_ms)) => {
                let from_ms = from_ms.min(now_ms);
                allowance.late_since_ms = Some(from_ms);
                spend(allowance, now_ms.saturating_sub(from_ms));
                Lateness::Began(allowance.left_ms)
            }
            (Some(_), Some(_)) => {
                spend(allowance, since_counted_ms);
                Lateness::Unchanged
            }
            (Some(_), None) => {
                spend(allowance, since_counted_ms);
                allowance.late_since_ms = None;
                Lateness::Ended(allowance.left_ms)
            }
        };
        // "When it reaches 0 the player is gone", whichever way the time
        // they were late for was counted: also when it is counted as their
        // lateness ends.
        if allowance.left_ms == 0 {
            return Lateness::Overdue;
        }
        change
    }

    /// Every allowance has been counted up to `now_ms`.
    pub(in crate::online) fn counted(&mut self, now_ms: u64) {
        self.counted_ms = now_ms;
    }

    /// The player in `slot` is no longer observed (they are gone): they are
    /// not late any more.
    pub(in crate::online) fn stop_observing(&mut self, slot: Slot) {
        if let Some(allowance) = self.allowances.get_mut(usize::from(slot.0)) {
            allowance.late_since_ms = None;
        }
    }

    /// R7.14: the player in `slot` is out, and nobody waits for a player
    /// who is out. If they were late, they are late no longer: answers what
    /// is left of their allowance, of which nothing more is spent.
    pub(in crate::online) fn stop_waiting_for(&mut self, slot: Slot) -> Option<u32> {
        let allowance = self.allowances.get_mut(usize::from(slot.0))?;
        allowance.late_since_ms.take().map(|_| allowance.left_ms)
    }

    /// The first player who has been late for at least `shown_after_ms`,
    /// with what is left of their allowance: the banner "Waiting for NAME".
    pub(in crate::online) fn waiting_for(
        &self,
        now_ms: u64,
        shown_after_ms: u64,
    ) -> Option<(Slot, u32)> {
        (0u8..)
            .zip(&self.allowances)
            .find(|(_, allowance)| {
                allowance
                    .late_since_ms
                    .is_some_and(|since_ms| now_ms.saturating_sub(since_ms) >= shown_after_ms)
            })
            .map(|(slot, allowance)| (Slot(slot), allowance.left_ms))
    }
}

#[cfg(test)]
mod tests {
    use protocol::report::ReportDigest;
    use protocol::{MatchId, StateDigest};
    use sim::Slot;

    use super::{Battle, Lateness, LocalEnd, Received, Watch};

    /// A digest of `player` as it arrived, with how its comparison ended.
    fn received(player: u8, tick: u32, last: bool, same: bool) -> Received {
        Received {
            digest: ReportDigest {
                player: Slot(player),
                tick,
                last,
                digest: StateDigest([0; 16]),
            },
            same: Some(same),
        }
    }

    /// R16.7: "The Battle state ends on a client when every board's battle
    /// is over", and every client "sends a `Digest` for every board": the
    /// local battle has ended when every board of the round has, at the
    /// moment the last one did, and a player's `last` digest is in when
    /// one arrived for every board. R16.8: a difference on any board is a
    /// difference of the round.
    #[test]
    fn r16_7_a_round_robin_battle_is_over_and_checked_board_by_board() {
        let boards = [1, 2, 3];
        let mut battle = Battle::new(4, 0);
        assert!(battle.ended(&boards).is_none());
        let end = |tick, at_ms| LocalEnd {
            tick,
            digest: StateDigest([0; 16]),
            at_ms,
        };
        battle.board_mut(2).ended = Some(end(40, 1_500));
        battle.board_mut(1).ended = Some(end(300, 10_000));
        assert!(battle.ended(&boards).is_none(), "board 3 still runs");
        battle.board_mut(3).ended = Some(end(90, 3_000));
        let ended = battle.ended(&boards).expect("every board is over");
        assert_eq!((ended.tick, ended.at_ms), (300, 10_000));

        let player = Slot(5);
        battle
            .board_mut(1)
            .received
            .push(received(5, 0, false, true));
        battle
            .board_mut(1)
            .received
            .push(received(5, 300, true, true));
        battle
            .board_mut(2)
            .received
            .push(received(5, 40, true, true));
        assert!(!battle.has_last(player, &boards), "board 3 is missing");
        assert!(!battle.differed(player));
        battle
            .board_mut(3)
            .received
            .push(received(5, 90, true, false));
        assert!(battle.has_last(player, &boards));
        assert!(battle.differed(player));
        assert!(!battle.has_last(Slot(6), &boards));
        assert_eq!(battle.from(player).count(), 4);
        // Each board keeps its own.
        let on = |board: u8| battle.board(board).map(|held| held.differed(player));
        assert_eq!(
            (on(1), on(2), on(3), on(4)),
            (Some(false), Some(false), Some(true), None)
        );

        // Outside a round robin the round has the one board 0.
        let mut duel = Battle::new(1, 0);
        assert!(duel.ended(&[0]).is_none());
        duel.board_mut(0).ended = Some(end(77, 2_000));
        assert_eq!(duel.ended(&[0]).map(|ended| ended.tick), Some(77));
    }

    /// R7.14: "While a player is late their allowance decreases in real
    /// time ... When it reaches 0 the player is gone". The allowance is 60 s
    /// (section 12.4). A player late from 5 s on, who is found not late any
    /// more at 65 s, was late for all of it: gone, not "no longer late".
    #[test]
    fn r7_14_an_allowance_that_reaches_0_as_the_lateness_ends_is_overdue() {
        let player = Slot(1);
        let mut watch = Watch::new(MatchId([0; 16]), 0);
        assert_eq!(
            watch.count_allowance(player, Some(5_000), 5_100),
            Lateness::Began(59_900)
        );
        watch.counted(5_100);
        assert_eq!(
            watch.count_allowance(player, Some(5_000), 35_000),
            Lateness::Unchanged
        );
        watch.counted(35_000);
        assert_eq!(
            watch.count_allowance(player, None, 65_000),
            Lateness::Overdue
        );
    }

    /// R7.14: "It only runs down, and only while the match is waiting on
    /// that player": a player who stops being late with allowance left
    /// keeps what is left.
    #[test]
    fn r7_14_a_lateness_that_ends_with_allowance_left_is_not_overdue() {
        let player = Slot(1);
        let mut watch = Watch::new(MatchId([0; 16]), 0);
        assert_eq!(
            watch.count_allowance(player, Some(5_000), 5_100),
            Lateness::Began(59_900)
        );
        watch.counted(5_100);
        assert_eq!(
            watch.count_allowance(player, None, 64_999),
            Lateness::Ended(1)
        );
        watch.counted(64_999);
        assert_eq!(
            watch.count_allowance(player, None, 90_000),
            Lateness::Unchanged
        );
    }
}
