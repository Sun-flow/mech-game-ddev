//! Replaying a match file (SPECS.md sections 13.3 and 13.5): what
//! `mech-harness run` prints and what `mech-harness verify` finds different.
//!
//! The match file holds every input of the match, so the match state is
//! replayed from `Start`: the ban lists, then each round's plans in slot
//! order, then each attempt's battle; only a verified attempt changes life
//! points (section 7.5). Nothing here panics on what the file holds (R5.5).
//!
//! Every attempt is replayed as the boards it was fought on, one way for
//! every mode: the one battle of a duel or a free-for-all, or a round
//! robin's boards, one per pair. The larger battles of section 16 differ as
//! section 16.9 says: a free-for-all gives points where a duel gives life
//! points (R16.3), and a round robin prints its pairs, a result per board
//! and a `round` line, which `replay/boards.rs` holds.
//! The replay "uses what the file records, so that it matches the live
//! match also when a player went out mid-round": a round robin's pairs are
//! the round's `pairs`, the players of an attempt's `out` are put out
//! before its battle is created, and those of `out_at_end` after the last
//! round.
//!
//! This replay is deliberately independent of `session`'s stepper
//! (`session::replay`), which the game's replay and the mismatch report's
//! re-run drive (section 13.3, "One stepper"; Q287). `run` and `verify`
//! are a second opinion on a match file, so the rules of rebuilding a match
//! are written out here a second time and must not be replaced by a call to
//! that stepper: a mistake in one copy then shows as a difference. A test in
//! `tests/stepper_cross_check.rs` puts the same files, of each mode,
//! through both.

mod boards;

use protocol::MatchFile;
use protocol::event::PairingBoard;
use protocol::hash::{
    battle_digest, card_offer_seed, digest_due, round_digest, round_seed, to_hex, wild_drop_seed,
};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, MatchOutcome, NOBODY,
};
use protocol::message::{AiLevel, SeatKind};
use protocol::plan::{decode_ban_list, decode_round_plan, encode_ban_list, encode_round_plan};
use protocol::{Nonce, StateDigest};
use session::match_flow::{
    ai_opponent, board_result, counted_units, create_board, match_bans, points_decision,
    points_gained,
};
use sim::data::{CardCost, card_row};
use sim::rules::situation::{Situation, StartingOffer};
use sim::rules::{
    MatchDecision, MatchState, RoundResult, apply_bans, apply_plan, apply_round_result,
    begin_round, deal_offer, grant_card_gold, level_threshold, match_decision, new_match_with,
    put_out, record_experience, round_result, validate_ban_list_up_to,
};
use sim::state::{BattleStatus, TickFrame, create_battle, step};
use sim::{BattleState, Card, LayoutId, Slot, TeamId, WallLayoutId};

/// What a replay gave: the lines `run` prints, and every difference from
/// what the file recorded, which `verify` reports.
#[derive(Default)]
pub struct Replay {
    /// The output of `run`, each line with its line ending.
    pub lines: String,
    /// One sentence per difference, in the order found.
    pub differences: Vec<String>,
    /// The output of `xp` (section 13.5): one line per placed pack after
    /// each round that counted, each with its line ending.
    pub xp: String,
    /// The output of `cards` (section 13.5): the offer of each round that
    /// has one, one line per card, each with its line ending.
    pub offers: String,
}

/// The match file cannot be replayed to its end: its rounds do not follow
/// from `Start`, or its layout is not one of section 12.5.
pub struct CannotReplay {
    /// The lines of `run` for the part that could be replayed: every line
    /// before the round that does not follow, and no `end` line.
    pub lines: String,
    /// The `xp` lines of that part.
    pub xp: String,
}

/// Replays `file` from `Start` to its last round.
pub fn replay(file: &MatchFile) -> Result<Replay, CannotReplay> {
    let nothing_replayed = || CannotReplay {
        lines: String::new(),
        xp: String::new(),
    };
    let layout = LayoutId::from_number(file.layout).ok_or_else(nothing_replayed)?;
    if file.walls_in_use > WallLayoutId::MAX {
        return Err(nothing_replayed());
    }
    let started = file
        .start_from_situation()
        .map_err(|_| nothing_replayed())?;
    let mut replaying = Replaying {
        file,
        state: new_match_with(
            layout,
            WallLayoutId(file.walls_in_use),
            file.settings.rules(),
        ),
        points: Vec::new(),
        seed_for_offer: 0,
        starts_from: None,
        out: Replay::default(),
    };
    // Section 13.11: the state, the points and the round seed before it are
    // the situation's; its round then starts without `begin_round`.
    if let Some((situation, state)) = started {
        replaying.state = state;
        replaying.points = situation
            .players
            .iter()
            .filter(|player| player.points > 0)
            .map(|player| (player.slot, player.points))
            .collect();
        replaying.seed_for_offer = situation.seed_before;
        replaying.starts_from = Some(situation);
    }
    replaying.ban_phase();
    for file_round in &file.rounds {
        if !replaying.round(file_round) {
            return Err(CannotReplay {
                lines: replaying.out.lines,
                xp: replaying.out.xp,
            });
        }
    }
    // Section 16.9: "After the last round it puts out every player of
    // `out_at_end`."
    // Every player the replay itself has out must be in `out_at_end`, so
    // that the life-point decision below still checks the replayed LP.
    replaying.check_out_at_end();
    replaying.put_out_all(&file.out_at_end);
    if layout == LayoutId::Ffa4 {
        replaying.check_points_decision();
    } else {
        replaying.check_life_point_decision();
    }
    replaying.end_line();
    Ok(replaying.out)
}

/// A replay in progress.
struct Replaying<'a> {
    file: &'a MatchFile,
    /// The match state as the clients held it.
    state: MatchState,
    /// R16.3: the points gained so far in a free-for-all, per player who
    /// gained any; a player not in the list has 0.
    points: Vec<(Slot, u32)>,
    /// R20.4: the round seed the next round's offer reads: R7.9's value
    /// over every plan applied in the round before, for its last attempt;
    /// 0 before the first round.
    seed_for_offer: u64,
    /// Section 13.11: the situation the match starts from, until its round
    /// is replayed.
    starts_from: Option<Situation>,
    out: Replay,
}

impl Replaying<'_> {
    /// R8.29, R16.10 and R7.11: each ban list, in slot order, is validated;
    /// a player whose list is not valid is out, and gets a `forfeit` line
    /// for round 0; the vote over the valid lists is applied. "The AI's pick
    /// list is always empty."
    fn ban_phase(&mut self) {
        let mut lists = Vec::new();
        for ban in &self.file.bans {
            let slot = Slot(ban.slot);
            if !self.is_in(slot) {
                continue;
            }
            if self.level_of(slot).is_some() && ban.plan != encode_ban_list(&[]) {
                self.differ(format!(
                    "the ban list of the AI in slot {} is not its own",
                    ban.slot
                ));
            }
            let picks = decode_ban_list(&ban.plan).ok().and_then(|numbers| {
                validate_ban_list_up_to(&numbers, self.state.rules.bans_per_player).ok()
            });
            match picks {
                Some(picks) => lists.push(picks),
                None => self.forfeit(0, slot),
            }
        }
        // R16.10: the vote over the valid lists is what is banned.
        let banned = match_bans(&self.file.match_id, &lists, self.state.players.len());
        apply_bans(&mut self.state, &banned);
    }

    /// One round: its build phase, then each of its attempts. False, with
    /// nothing replayed, when the round's number is not the next one, or
    /// the round of a round robin has an attempt and no pairs (section
    /// 16.9).
    fn round(&mut self, file_round: &FileRound) -> bool {
        let situation = self.starts_from.take();
        if situation.is_none() {
            begin_round(&mut self.state);
        }
        if self.state.round != file_round.round {
            return false;
        }
        let round_robin = self.state.layout == LayoutId::Rr8;
        if round_robin && file_round.pairs.is_empty() && !file_round.attempts.is_empty() {
            return false;
        }
        // Section 13.3 and R20.4: the round's offer, worked out again from
        // the match ID and the round before, without the players the file
        // says were out when the build phase started.
        self.put_out_all(&file_round.out_at_build);
        match situation {
            Some(situation) if situation.offer != StartingOffer::Drawn => self.offer_lines(),
            _ => self.deal_offer(),
        }
        // Section 16.9: in the larger battles "a player who is in the
        // match and has no plan in a round's list is out before the
        // round's plans are applied", and "after the round's offer is
        // worked out, unless the round's `out_at_build` names them". A
        // duel's file ends in the round a player goes out.
        if round_robin || self.state.layout == LayoutId::Ffa4 {
            self.put_out_the_planless(file_round);
        }
        self.check_ai_plans(file_round);
        // Section 16.9: "A round robin's pairs are those of the round's
        // `pairs`; a replay works none out."
        let pairs: Vec<PairingBoard> = file_round
            .pairs
            .iter()
            .map(|pair| PairingBoard::from(*pair))
            .collect();
        let nonces = self.apply_plans(file_round);
        self.note_seed_for_offer(file_round, nonces.as_deref().unwrap_or_default());
        if round_robin {
            self.pairs_lines(file_round.round, &pairs);
        }
        let Some(nonces) = nonces else {
            if !file_round.attempts.is_empty() {
                self.differ(format!(
                    "round {} has a battle although a plan that is not valid ended the match",
                    file_round.round
                ));
            }
            return true;
        };
        // A round robin is fought on one board per pair (R16.6); every
        // other mode on the one battle of every player, which is no pair's.
        let boards: Vec<Option<PairingBoard>> = if round_robin {
            pairs.into_iter().map(Some).collect()
        } else {
            vec![None]
        };
        for attempt in &file_round.attempts {
            self.attempt(file_round.round, attempt, &boards, &nonces);
        }
        true
    }

    /// R20.4: the offer of the round the state is in, from the seeds of
    /// R20.4 and R20.15, worked out here from the hashes and `sim`'s draw
    /// and not with `session`'s function, as a second opinion.
    fn deal_offer(&mut self) {
        let (id, round, before) = (self.file.match_id, self.state.round, self.seed_for_offer);
        deal_offer(
            &mut self.state,
            card_offer_seed(&id, round, before),
            |slot| wild_drop_seed(&id, round, before, slot.0),
        );
        self.offer_lines();
    }

    /// Section 13.5, `mech-harness cards`: for "each card of its offer in
    /// order", one line `offer ROUND POSITION CARD KIND COST`, and after a
    /// Wild Drop's "one line `wild ROUND SLOT KIND` for each player who is
    /// not out, in slot order".
    fn offer_lines(&mut self) {
        let Some(offer) = &self.state.offer else {
            return;
        };
        let round = self.state.round;
        for (position, offered) in (1..).zip(&offer.cards) {
            let kind = offered
                .kind
                .map_or_else(|| "-".to_string(), |kind| kind.name().to_lowercase());
            let cost = match card_row(offered.card).cost {
                CardCost::Gold(gold) => gold.to_string(),
                CardCost::PerPackOfKind { .. } => "-".to_string(),
            };
            self.out.offers.push_str(&format!(
                "offer {round} {position} {} {kind} {cost}\n",
                offered.card.identifier()
            ));
            if offered.card == Card::WildDrop {
                for (slot, kind) in &offer.wild_kinds {
                    self.out.offers.push_str(&format!(
                        "wild {round} {} {}\n",
                        slot.0,
                        kind.name().to_lowercase()
                    ));
                }
            }
        }
    }

    /// R20.4: "the round seed of round n - 1 ... that of its last attempt":
    /// R7.9's value over the nonces of the plans applied, in slot order,
    /// with the last attempt the file holds for the round, or attempt 0.
    fn note_seed_for_offer(&mut self, file_round: &FileRound, nonces: &[(Slot, Nonce)]) {
        let attempt = file_round
            .attempts
            .last()
            .map_or(0, |attempt| attempt.attempt);
        let in_slot_order: Vec<Nonce> = nonces.iter().map(|(_, nonce)| *nonce).collect();
        self.seed_for_offer = round_seed(
            &self.file.match_id,
            file_round.round,
            attempt,
            &in_slot_order,
        );
    }

    /// Section 16.9: every player still in whose plan the round does not
    /// hold is out before the round: "a player who is out reveals no
    /// plan".
    fn put_out_the_planless(&mut self, file_round: &FileRound) {
        let planless: Vec<Slot> = self
            .state
            .players
            .iter()
            .filter(|player| !player.out)
            .map(|player| player.slot)
            .filter(|slot| !file_round.plans.iter().any(|plan| plan.slot == slot.0))
            .collect();
        for slot in planless {
            put_out(&mut self.state, slot);
        }
    }

    /// Section 13.3: "a replay also produces them again from R8.31, at the
    /// level of the seat's `builder` and with the opponent that level reads
    /// (R19.5), and compares". The AI plans from the state at the start of
    /// the build phase, before any plan of the round is applied; in a round
    /// robin the opponent is the one the round's `pairs` give it.
    fn check_ai_plans(&mut self, file_round: &FileRound) {
        for revealed in &file_round.plans {
            let slot = Slot(revealed.slot);
            let Some(level) = self.level_of(slot) else {
                continue;
            };
            if !self.is_in(slot) {
                continue;
            }
            // The same function the live match plans its AI seats with.
            let pairs: Vec<PairingBoard> = file_round
                .pairs
                .iter()
                .map(|pair| PairingBoard::from(*pair))
                .collect();
            let opponent = ai_opponent(&self.state, slot, &pairs);
            let expected = ai::plan_round(&self.state, &self.file.match_id, slot, level, &opponent);
            if revealed.plan != encode_round_plan(&expected) {
                self.differ(format!(
                    "the plan of the AI in slot {} in round {} is not its level's",
                    revealed.slot, file_round.round
                ));
            }
        }
    }

    /// R7.9 and R7.11: each revealed plan, in slot order, is decoded,
    /// validated and applied; a player whose plan is not valid is out and
    /// gets a `forfeit` line. The nonces of the plans applied, each with its
    /// player, in slot order, or `None` when no battle is run: a plan was
    /// not valid and that left fewer than two teams in the match. With two
    /// or more left the round goes on without those players (A176).
    fn apply_plans(&mut self, file_round: &FileRound) -> Option<Vec<(Slot, Nonce)>> {
        let mut nonces = Vec::new();
        let mut all_valid = true;
        for revealed in &file_round.plans {
            let slot = Slot(revealed.slot);
            if !self.is_in(slot) {
                continue;
            }
            if self.apply_plan(slot, revealed) {
                nonces.push((slot, revealed.nonce));
            } else {
                all_valid = false;
                self.forfeit(file_round.round, slot);
            }
        }
        let goes_on = matches!(match_decision(&self.state), MatchDecision::Undecided);
        (all_valid || goes_on).then_some(nonces)
    }

    /// Whether the plan of `revealed` decodes and is valid; if so it is
    /// applied.
    fn apply_plan(&mut self, slot: Slot, revealed: &FilePlan) -> bool {
        decode_round_plan(&revealed.plan)
            .ok()
            .is_some_and(|plan| apply_plan(&mut self.state, slot, &plan).is_ok())
    }

    /// One attempt of a round, in any mode: every board of `boards` in
    /// board order with its digest lines; and, unless the attempt never
    /// finished, a round robin's result line after each board, the
    /// comparison with the file, what a verified attempt changes, and the
    /// attempt's own line. `nonces` holds the nonce of every plan applied
    /// this round, with its player, in slot order.
    fn attempt(
        &mut self,
        round: u32,
        attempt: &FileAttempt,
        boards: &[Option<PairingBoard>],
        nonces: &[(Slot, Nonce)],
    ) {
        // Section 13.5: "An attempt with `status` 4 is run to the tick the
        // file records and gets `digest` lines but no `result` line"; in a
        // round robin it "has every board run to the tick the file records,
        // or to its end if that comes first, and gets `digest` lines and no
        // `result` or `round` line" (section 16.9).
        let unfinished = attempt.status == AttemptStatus::NotFinished;
        let stop_at = unfinished.then_some(attempt.final_tick);
        self.put_out_all(&attempt.out);
        let mut ended: Vec<EndedBoard> = Vec::new();
        for pair in boards {
            let battle = self.create(round, attempt.attempt, pair.as_ref(), nonces);
            let board = pair.as_ref().map(|pair| pair.board);
            let Fought {
                battle,
                final_digest,
            } = self.fight(battle, round, attempt.attempt, board, stop_at);
            // A battle that was not stopped at a tick ran to its end
            // (R8.15).
            if unfinished {
                continue;
            }
            let result = match pair {
                Some(pair) => {
                    let result = board_result(pair, &battle);
                    self.board_result_line(round, attempt.attempt, pair, &result);
                    result
                }
                None => round_result(&battle),
            };
            ended.push(EndedBoard {
                pair: *pair,
                battle,
                final_digest,
                result,
            });
        }
        if unfinished {
            return;
        }
        // The file holds the tick on which the battle ended and its final
        // digest (section 13.3); in a round robin "the tick on which its
        // last board ended" and the digest of every board's final digest
        // (section 16.9).
        let tick = ended
            .iter()
            .map(|board| board.battle.tick)
            .max()
            .unwrap_or(0);
        let digest = match ended.as_slice() {
            [
                EndedBoard {
                    pair: None,
                    final_digest,
                    ..
                },
            ] => *final_digest,
            _ => {
                let finals: Vec<StateDigest> =
                    ended.iter().map(|board| board.final_digest).collect();
                round_digest(&finals)
            }
        };
        if tick != attempt.final_tick || digest != attempt.digest {
            self.differ(format!(
                "round {round} attempt {}: the replay ends at tick {tick} with digest {}, the file has tick {} with digest {}",
                attempt.attempt,
                to_hex(&digest.0),
                attempt.final_tick,
                to_hex(&attempt.digest.0),
            ));
        }
        // "Life points change only after an attempt with `status` 1", in a
        // round robin "all at once, only when the round is verified"
        // (R16.8), where each player is a real player of one board; and so
        // do the points of a free-for-all (R16.3, section 16.9).
        let free_for_all = self.state.layout == LayoutId::Ffa4;
        if attempt.status == AttemptStatus::Verified {
            for board in &ended {
                if free_for_all {
                    self.gain_points(&board.battle);
                } else {
                    apply_round_result(&mut self.state, &board.result);
                }
            }
            // R20.11: "Life points are changed first, for every board of the
            // round, and then this gold is given", to a copied player "from
            // their own board".
            for board in &ended {
                let copy = match &board.pair {
                    Some(pair) if pair.copy => Some(pair.seat1),
                    _ => None,
                };
                grant_card_gold(&mut self.state, &board.battle, &board.result, copy);
            }
            // R17.9: the experience of a round that counts goes into the
            // packs, so that the next round's levels are checked as live. In
            // a round robin it comes from the boards' real players; a copy's
            // counts for nobody (R16.5).
            match ended.as_slice() {
                [
                    EndedBoard {
                        pair: None, battle, ..
                    },
                ] => record_experience(&mut self.state, battle),
                _ => {
                    let counted = counted_units(
                        ended
                            .iter()
                            .filter_map(|board| Some((board.pair.as_ref()?, &board.battle))),
                    );
                    record_experience(&mut self.state, &counted);
                }
            }
            self.xp_lines(round);
        }
        // The attempt's own line: the result of the one battle, with the
        // life points or the points after it; a round robin's boards have
        // their result lines, and the round has a `round` line.
        match ended.as_slice() {
            [
                EndedBoard {
                    pair: None, result, ..
                },
            ] => {
                if free_for_all {
                    self.points_result_line(round, attempt.attempt, result);
                } else {
                    self.result_line(round, attempt.attempt, result);
                }
            }
            _ => self.round_line(round, attempt.attempt, tick, &digest),
        }
    }

    /// Section 13.5, `mech-harness xp`: for a round that counted, "each
    /// placed pack, one line `xp ROUND SLOT PACK KIND LEVEL XP THRESHOLD`
    /// with the values after that round's battle, in slot and purchase
    /// order; PACK is the pack's first unit ID". KIND is the kind's name in
    /// lower case, as the event log writes it (section 13.2); THRESHOLD is
    /// the experience the pack needs for its next level (R17.10).
    fn xp_lines(&mut self, round: u32) {
        for player in &self.state.players {
            for placed in &player.packs {
                self.out.xp.push_str(&format!(
                    "xp {round} {} {} {} {} {} {}\n",
                    player.slot.0,
                    placed.first_unit_id.0,
                    placed.kind.name().to_lowercase(),
                    placed.level,
                    placed.xp,
                    level_threshold(placed.kind, placed.level),
                ));
            }
        }
    }

    /// One battle of `attempt` of `round`, as it is created from the
    /// applied plans: the board of `pair`, from its two players and its
    /// own seed, with the function `session` runs a match with, as the
    /// re-run of a mismatch report does (R16.6); or, for no pair, the
    /// battle of every player who is not out, from the round seed of R7.9
    /// (R8.14).
    fn create(
        &self,
        round: u32,
        attempt: u8,
        pair: Option<&PairingBoard>,
        nonces: &[(Slot, Nonce)],
    ) -> BattleState {
        match pair {
            Some(pair) => create_board(&self.state, &self.file.match_id, attempt, pair, nonces).1,
            None => {
                let in_slot_order: Vec<Nonce> = nonces.iter().map(|(_, nonce)| *nonce).collect();
                let seed = round_seed(&self.file.match_id, round, attempt, &in_slot_order);
                create_battle(&self.state, seed)
            }
        }
    }

    /// R16.3: "every player who was in the battle gains the sum of the unit
    /// values of their own units alive in the final state".
    fn gain_points(&mut self, battle: &BattleState) {
        for gain in points_gained(battle) {
            match self
                .points
                .iter_mut()
                .find(|(slot, _)| *slot == gain.player)
            {
                Some((_, points)) => *points = points.saturating_add(gain.points),
                None => self.points.push((gain.player, gain.points)),
            }
        }
    }

    /// The points of the player in `slot` so far (R16.3).
    fn points_of(&self, slot: Slot) -> u32 {
        self.points
            .iter()
            .find(|(held, _)| *held == slot)
            .map_or(0, |(_, points)| *points)
    }

    /// Runs `battle` until it is over, or until its tick count reaches
    /// `stop_at`, writing a digest line for each tick of R6.28, with the
    /// board's number in a round robin (section 16.9).
    fn fight(
        &mut self,
        mut battle: BattleState,
        round: u32,
        attempt: u8,
        board: Option<u8>,
        stop_at: Option<u32>,
    ) -> Fought {
        let mut bytes = Vec::new();
        let mut frame = TickFrame::default();
        let mut digest = battle_digest(&battle, &mut bytes);
        self.digest_line(round, attempt, 0, &digest, board);
        let mut over = false;
        for _ in 0..battle.longest_battle_ticks {
            if over || stop_at.is_some_and(|tick| battle.tick >= tick) {
                break;
            }
            over = step(&mut battle, &mut frame) == BattleStatus::Over;
            if digest_due(battle.tick, over) {
                digest = battle_digest(&battle, &mut bytes);
                self.digest_line(round, attempt, battle.tick, &digest, board);
            }
        }
        if !over {
            digest = battle_digest(&battle, &mut bytes);
        }
        Fought {
            battle,
            final_digest: digest,
        }
    }

    /// Section 13.5: "where the file says the match was decided on life
    /// points, that the replayed life points decide it the same way". Life
    /// points are the reason only of a win (R8.30; section 13.3, field 9): a
    /// draw because every player is out is "both out", so a draw recorded as
    /// decided on life points is a difference whatever the replay gives.
    fn check_life_point_decision(&mut self) {
        if self.file.reason != FileEndReason::LifePoints {
            return;
        }
        if self.file.outcome == MatchOutcome::Draw {
            self.differ(
                "the file records a draw decided on life points, but life points decide only a win; a draw is \"both out\""
                    .to_string(),
            );
            return;
        }
        let replayed = match_decision(&self.state);
        let recorded = match self.file.outcome {
            MatchOutcome::Won if self.file.winner_team != NOBODY => {
                Some(MatchDecision::Won(TeamId(self.file.winner_team)))
            }
            _ => None,
        };
        if recorded != Some(replayed) {
            self.differ(format!(
                "the file says the match was decided on life points, but the replayed life points give {}",
                decision_words(replayed)
            ));
        }
    }

    /// `digest ROUND ATTEMPT TICK HEX`, and in a round robin `digest ROUND
    /// ATTEMPT TICK HEX BOARD` (section 16.9).
    fn digest_line(
        &mut self,
        round: u32,
        attempt: u8,
        tick: u32,
        digest: &StateDigest,
        board: Option<u8>,
    ) {
        let board = board.map_or_else(String::new, |board| format!(" {board}"));
        self.out.lines.push_str(&format!(
            "digest {round} {attempt} {tick} {}{board}\n",
            to_hex(&digest.0)
        ));
    }

    /// `result ROUND ATTEMPT OUTCOME WINNER_TEAM LP...`, with every player's
    /// life points after the round in slot order.
    fn result_line(&mut self, round: u32, attempt: u8, result: &RoundResult) {
        let (outcome, winner) = crate::outcome_and_winner(result);
        let lp = self.life_points_words();
        self.out.lines.push_str(&format!(
            "result {round} {attempt} {outcome} {winner}{lp}\n"
        ));
    }

    /// Every player's life points as they stand, in slot order, each after
    /// a space: the end of a `result` line and of a round robin's `round`
    /// line.
    fn life_points_words(&self) -> String {
        let mut players: Vec<(Slot, i32)> = self
            .state
            .players
            .iter()
            .map(|player| (player.slot, player.lp))
            .collect();
        players.sort_by_key(|(slot, _)| *slot);
        players.iter().map(|(_, lp)| format!(" {lp}")).collect()
    }

    /// Section 16.9, a free-for-all: `result ROUND ATTEMPT OUTCOME
    /// WINNER_TEAM POINTS...`, "every player's points after the round, in
    /// slot order, where a duel's holds life points".
    fn points_result_line(&mut self, round: u32, attempt: u8, result: &RoundResult) {
        let (outcome, winner) = crate::outcome_and_winner(result);
        let mut slots: Vec<Slot> = self.state.players.iter().map(|p| p.slot).collect();
        slots.sort_unstable();
        let points: String = slots
            .iter()
            .map(|slot| format!(" {}", self.points_of(*slot)))
            .collect();
        self.out.lines.push_str(&format!(
            "result {round} {attempt} {outcome} {winner}{points}\n"
        ));
    }

    /// Section 16.9: "where the file's reason is `lp`, `verify` checks that
    /// the replayed points decide the match as the file says, a draw
    /// included (R16.3)": the test of 3,000 "is made over every player,
    /// whoever is out".
    fn check_points_decision(&mut self) {
        if self.file.reason != FileEndReason::LifePoints {
            return;
        }
        let points: Vec<(TeamId, u32)> = self
            .state
            .players
            .iter()
            .map(|player| (player.team, self.points_of(player.slot)))
            .collect();
        let replayed = points_decision(&points, self.state.rules.points_to_win);
        let recorded = match self.file.outcome {
            MatchOutcome::Won if self.file.winner_team != NOBODY => {
                Some(MatchDecision::Won(TeamId(self.file.winner_team)))
            }
            MatchOutcome::Draw => Some(MatchDecision::Draw),
            _ => None,
        };
        if recorded != Some(replayed) {
            self.differ(format!(
                "the file says the match was decided on points, but the replayed points give {}",
                decision_words(replayed)
            ));
        }
    }

    /// Section 16.9: "Before a replay creates an attempt's battle or
    /// boards, it puts out every player of that attempt's `out` who is not
    /// out yet: their plans stay applied, they have no units (R8.14)".
    /// Section 16.9: a player the replay has out (on life points, or an
    /// invalid plan) and the file's `out_at_end` does not list is a
    /// difference.
    fn check_out_at_end(&mut self) {
        let missing: Vec<u8> = self
            .state
            .players
            .iter()
            .filter(|player| player.out && !self.file.out_at_end.contains(&player.slot.0))
            .map(|player| player.slot.0)
            .collect();
        for slot in missing {
            self.differ(format!(
                "the replay has slot {slot} out at the end, but the file's out_at_end does not list it"
            ));
        }
    }

    fn put_out_all(&mut self, slots: &[u8]) {
        for slot in slots {
            put_out(&mut self.state, Slot(*slot));
        }
    }

    /// `forfeit ROUND SLOT invalid_plan`, and the player is out (R7.11).
    fn forfeit(&mut self, round: u32, slot: Slot) {
        self.out
            .lines
            .push_str(&format!("forfeit {round} {} invalid_plan\n", slot.0));
        put_out(&mut self.state, slot);
    }

    /// The last line, `end OUTCOME WINNER_TEAM REASON`, read from field 9.
    fn end_line(&mut self) {
        let file = self.file;
        let line = match file.outcome {
            MatchOutcome::NotFinished => "end unfinished - -\n".to_string(),
            MatchOutcome::NotVerified => "end not_verified - not_verified\n".to_string(),
            MatchOutcome::Won | MatchOutcome::Draw => {
                let outcome = if file.outcome == MatchOutcome::Won {
                    "win"
                } else {
                    "draw"
                };
                let winner = if file.winner_team == NOBODY {
                    "-".to_string()
                } else {
                    file.winner_team.to_string()
                };
                let reason = match file.reason {
                    FileEndReason::None => "-",
                    FileEndReason::LifePoints => "lp",
                    FileEndReason::Surrender => "surrender",
                    FileEndReason::Forfeit => "forfeit",
                    FileEndReason::BothOut => "both_out",
                    FileEndReason::BothInvalid => "both_invalid",
                };
                format!("end {outcome} {winner} {reason}\n")
            }
        };
        self.out.lines.push_str(&line);
    }

    /// The level of the AI seat in `slot` (section 13.3, field 6), or `None`
    /// for a person or a slot with no seat.
    fn level_of(&self, slot: Slot) -> Option<AiLevel> {
        self.file
            .seats
            .iter()
            .find(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Ai)
            .map(|seat| seat.builder)
    }

    /// Whether the player in `slot` is in the match and not out.
    fn is_in(&self, slot: Slot) -> bool {
        self.state.player(slot).is_some_and(|player| !player.out)
    }

    fn differ(&mut self, difference: String) {
        self.out.differences.push(difference);
    }
}

/// A battle as the replay left it, with the digest of its last state.
struct Fought {
    battle: BattleState,
    final_digest: StateDigest,
}

/// A board of an attempt that finished.
struct EndedBoard {
    /// Who fought on it in a round robin; `None` for the one battle of
    /// every other mode.
    pair: Option<PairingBoard>,
    /// Its final state.
    battle: BattleState,
    final_digest: StateDigest,
    /// Its result (R8.16, R16.8).
    result: RoundResult,
}

/// A match decision in the words of the event log.
fn decision_words(decision: MatchDecision) -> String {
    match decision {
        MatchDecision::Undecided => "no decision".to_string(),
        MatchDecision::Won(team) => format!("a win for team {}", team.0),
        MatchDecision::Draw => "a draw".to_string(),
    }
}
