//! A round robin through the match flow (SPECS.md sections 16.3 and 16.9):
//! one session, the host of a lobby on `rr-8`, with an AI in every other
//! seat (R16.9). There is no network side here, so the test tells the flow
//! how each round's confirmation ended, as `crate::online` does.
//!
//! What a board must be is worked out from the match state and the match
//! file with the rules of `round_robin.rs`, which have tests of their own.

use std::ops::{Deref, DerefMut};

use ai::Opponent;
use protocol::event::{EventKind, LpChange, PairingBoard};
use protocol::hash::round_digest;
use protocol::match_file::AttemptStatus;
use protocol::message::{SeatKind, Surrender};
use protocol::report::ReportDigest;
use protocol::{GameEvent, MatchFile, Message, MismatchReport, Nonce, StateDigest};
use sim::rules::{MatchState, StatTotals, round_result};
use sim::{BattleState, LayoutId, RoundOutcome, RoundResult, Slot, UnitKind};

use super::super::round_boards::paired_with;
use super::super::{Stage, open_online_lobby_on, receive, round_robin, settle_round};
use crate::command::Command;
use crate::draft::DraftEdit;
use crate::match_flow::{board_result, boards_created_from, create_board, match_file};
use crate::report::{ReportRequest, rerun};
use crate::session::SessionConfig;
use crate::support::Solo;
use crate::view::{PhaseView, Place, RoundBoards};

/// The session with its fake clock and everything its updates returned:
/// the rig the match flow's tests share, with what this file reads of a
/// round robin.
struct Rig(Solo);

impl Deref for Rig {
    type Target = Solo;

    fn deref(&self) -> &Solo {
        &self.0
    }
}

impl DerefMut for Rig {
    fn deref_mut(&mut self) -> &mut Solo {
        &mut self.0
    }
}

/// What a board of the battle shows, taken out of the view.
#[derive(Clone, Debug)]
struct Shown {
    pair: PairingBoard,
    seed: u64,
    battle: BattleState,
    result: Option<RoundResult>,
}

impl Rig {
    /// The host of a round robin with an AI in seats 1 to 7, in Build 1.
    fn in_build_1() -> Rig {
        let config = SessionConfig {
            game_version: "0.3.0".to_string(),
            corrupt_tick: None,
        };
        let mut rig = Rig(Solo::new(config, 1_000));
        open_online_lobby_on(&mut rig.session, "Player 1", LayoutId::Rr8);
        for slot in 1..8 {
            rig.ok(Command::AddAi { slot: Slot(slot) });
        }
        rig.ok(Command::SetReady(true));
        rig.ok(Command::StartMatch);
        rig.step(0);
        assert!(matches!(rig.phase(), PhaseView::Build(_)));
        rig
    }

    fn phase(&self) -> PhaseView<'_> {
        match self.session.view().place {
            Place::Match(view) => view.phase,
            other => panic!("not in a match: {other:?}"),
        }
    }

    fn state(&self) -> MatchState {
        match self.session.view().place {
            Place::Match(view) => view.state.clone(),
            other => panic!("not in a match: {other:?}"),
        }
    }

    fn lp(&self) -> Vec<i32> {
        self.state()
            .players
            .iter()
            .map(|player| player.lp)
            .collect()
    }

    fn pairs(&self) -> Vec<PairingBoard> {
        round_robin(&self.session)
            .expect("a round robin")
            .pairs
            .to_vec()
    }

    fn board_in_view(&self) -> Option<u8> {
        let view = round_robin(&self.session).expect("a round robin");
        // The view of the match carries the same, for the screens of
        // section 16.8.
        match self.session.view().place {
            Place::Match(in_match) => assert_eq!(in_match.round_robin.as_deref(), Some(&view)),
            other => panic!("not in a match: {other:?}"),
        }
        view.board_in_view
    }

    fn boards(&self) -> Vec<Shown> {
        round_robin(&self.session)
            .expect("a round robin")
            .boards
            .iter()
            .map(|board| Shown {
                pair: board.pair,
                seed: board.seed,
                battle: board.battle.clone(),
                result: board.result.cloned(),
            })
            .collect()
    }

    fn rounds(&self) -> Vec<RoundBoards> {
        round_robin(&self.session)
            .expect("a round robin")
            .rounds
            .to_vec()
    }

    /// The player the AI in `slot` reads for the round the match is in
    /// (R19.5).
    fn read_by(&self, slot: u8) -> Option<Slot> {
        let Stage::Match(game) = &self.session.flow.stage else {
            panic!("not in a match");
        };
        let player = game.player(Slot(slot)).expect("a player");
        assert_eq!(player.kind, SeatKind::Ai);
        paired_with(&self.pairs(), Slot(slot))
    }

    /// What the AI in `slot` is given of its opponent for the round being
    /// planned (R19.5), as the plan exchange asks for it.
    fn opponent_of(&self, slot: u8) -> Opponent {
        let Stage::Match(game) = &self.session.flow.stage else {
            panic!("not in a match");
        };
        game.opponent_read_by(Slot(slot))
    }

    /// Steps until the battle has begun; what it wrote at its start is
    /// collected.
    fn until_battle(&mut self) {
        for _ in 0..50 {
            if matches!(self.phase(), PhaseView::Battle(_)) {
                self.step(0);
                return;
            }
            self.step(16);
        }
        panic!("no battle began");
    }

    /// Steps until the battle is over on every board: the Result screen.
    fn until_result(&mut self) {
        for _ in 0..3_000 {
            if matches!(self.phase(), PhaseView::Result(_)) {
                return;
            }
            // At most 8 ticks an update (section 5.4, step 3).
            self.step(250);
        }
        panic!("the battle did not end");
    }

    /// The round on the Result screen is verified, and its screen runs
    /// down into the next build phase.
    fn verify(&mut self) {
        settle_round(&mut self.session, AttemptStatus::Verified);
        self.step(0);
    }

    /// The Result screen's 10 s pass (R7.22), and the host starts the next
    /// build phase. With no person left in the match nobody is waited for,
    /// and the next battle begins at once.
    fn after_result(&mut self) {
        self.step(u64::from(crate::FLOW_CONSTANTS.result_screen_ms));
        self.step(16);
        assert!(
            matches!(self.phase(), PhaseView::Build(_) | PhaseView::Battle(_)),
            "the next round began"
        );
    }

    /// Every digest this client sent for `board` in `round` and `attempt`,
    /// as a mismatch report lists them (section 13.4).
    fn sent_on(&self, round: u32, attempt: u8, board: u8) -> Vec<ReportDigest> {
        self.events_of(round, "digest_sent")
            .iter()
            .filter(|event| event.context.attempt == Some(attempt))
            .filter_map(|event| match event.kind {
                EventKind::DigestSent {
                    board: of,
                    last,
                    digest,
                } if of == board => Some(ReportDigest {
                    player: Slot(0),
                    tick: event.context.tick.expect("a tick"),
                    last,
                    digest,
                }),
                _ => None,
            })
            .collect()
    }

    /// The re-run of section 13.4 for one board, handed the match file as
    /// it stands, the digests this client sent, and the pairs and the
    /// players out that section 16.9 names.
    fn rerun_of(
        &self,
        (round, attempt, board): (u32, u8, u8),
        pairs: &[PairingBoard],
        out: &[Slot],
    ) -> MismatchReport {
        rerun(&ReportRequest {
            match_file: match_file(&self.session),
            round,
            attempt,
            board,
            pairs: pairs.to_vec(),
            out: out.to_vec(),
            player: Slot(0),
            digests: self.sent_on(round, attempt, board),
            corrupt_tick: None,
        })
    }

    /// The events of `round` with this name, in order.
    fn events_of(&self, round: u32, name: &str) -> Vec<GameEvent> {
        self.events
            .iter()
            .filter(|event| event.context.round == Some(round) && event.kind.name() == name)
            .cloned()
            .collect()
    }
}

/// The nonce of every plan of the latest round of the match file, by slot.
fn nonces_of(file: &MatchFile) -> Vec<(Slot, Nonce)> {
    file.rounds
        .last()
        .expect("a round")
        .plans
        .iter()
        .map(|plan| (Slot(plan.slot), plan.nonce))
        .collect()
}

/// The sum of the statistics of the units of `pack` in `battle`.
fn totals_in(battle: &BattleState, pack: sim::PackId) -> StatTotals {
    let mut totals = StatTotals::default();
    for unit in battle.units.iter().filter(|unit| unit.pack_id == pack) {
        totals.damage_dealt += unit.damage_dealt;
        totals.damage_soaked += unit.damage_soaked;
        totals.kills += unit.kills;
    }
    totals
}

/// The board a player fights on as themselves.
fn own_board(boards: &[Shown], slot: Slot) -> &Shown {
    boards
        .iter()
        .find(|board| board.pair.seat0 == slot || (board.pair.seat1 == slot && !board.pair.copy))
        .expect("every player in the match has a board")
}

/// R19.5: the player an AI on `board` reads in a round robin: "the player
/// this round's pairs give the AI, or the player whose army it will fight a
/// copy of", which is the other seat of its own board.
fn read_on(board: &Shown, ai: Slot) -> Slot {
    if board.pair.seat0 == ai {
        board.pair.seat1
    } else {
        board.pair.seat0
    }
}

/// R16.6 to R16.8 and section 16.9 through one round of eight players:
/// four boards, each created from its pair alone with its own seed; a
/// `battle_started`, digests, a `battle_ended` and a `round_result` per
/// board; "LP changes are applied, all at once, only when the round is
/// verified"; "each pack's statistics come from the board it fought on";
/// and what the match file holds for the attempt.
#[test]
fn r16_6_to_r16_8_a_round_of_eight_is_four_boards_settled_at_once() {
    let mut rig = Rig::in_build_1();
    let match_id = match rig.session.view().place {
        Place::Match(view) => view.match_id,
        other => panic!("{other:?}"),
    };
    // R16.4: the pairs are known from the start of the build phase.
    let pairs = rig.pairs();
    assert_eq!(pairs.len(), 4);
    assert!(pairs.iter().all(|pair| !pair.copy));
    assert_eq!(
        rig.events_of(1, "pairings")
            .iter()
            .map(|event| event.kind.clone())
            .collect::<Vec<_>>(),
        [EventKind::Pairings {
            boards: pairs.clone()
        }]
    );
    let own = pairs
        .iter()
        .find(|pair| pair.seat0 == Slot(0) || pair.seat1 == Slot(0))
        .expect("the host has a board");
    assert_eq!(rig.board_in_view(), Some(own.board));
    assert!(rig.boards().is_empty(), "no battle yet");

    rig.ok(Command::Draft(DraftEdit::Buy {
        kind: UnitKind::Sniper,
    }));
    rig.ok(Command::LockIn);
    rig.until_battle();

    // R16.6: every board is its pair's battle, with its own seed.
    let state = rig.state();
    let file = match_file(&rig.session);
    let nonces = nonces_of(&file);
    assert_eq!(nonces.len(), 8);
    let boards = rig.boards();
    assert_eq!(boards.len(), 4);
    let mut started = Vec::new();
    for (board, pair) in boards.iter().zip(&pairs) {
        assert_eq!(board.pair, *pair);
        let (seed, battle) = create_board(&state, &match_id, 0, pair, &nonces);
        assert_eq!(board.seed, seed);
        // The view is read a few ticks in: the start is in the event.
        started.push((pair.board, seed, battle));
    }
    let events = rig.events_of(1, "battle_started");
    assert_eq!(events.len(), 4);
    for (event, (board, seed, battle)) in events.iter().zip(&started) {
        let EventKind::BattleStarted {
            board: said,
            seed: said_seed,
            units,
            ..
        } = &event.kind
        else {
            panic!("{event:?}");
        };
        assert_eq!((said, said_seed), (board, seed));
        let counted: Vec<(Slot, usize)> = units
            .iter()
            .map(|count| (count.player, count.count as usize))
            .collect();
        let expected: Vec<(Slot, usize)> = battle
            .players
            .iter()
            .map(|player| {
                let units = battle.units.iter().filter(|unit| unit.owner == player.slot);
                (player.slot, units.count())
            })
            .collect();
        assert_eq!(counted, expected);
    }
    // R16.7: a tick-0 digest for every board, with its number.
    let tick_0: Vec<u8> = rig
        .events_of(1, "digest_sent")
        .iter()
        .filter(|event| event.context.tick == Some(0))
        .filter_map(|event| match event.kind {
            EventKind::DigestSent { board, .. } => Some(board),
            _ => None,
        })
        .collect();
    assert_eq!(tick_0, [1, 2, 3, 4]);

    // The view of the match shows the local player's own board.
    let shown_tick = match rig.phase() {
        PhaseView::Battle(battle) => battle.battle.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(shown_tick, own_board(&boards, Slot(0)).battle);

    let lp_before = rig.lp();
    rig.until_result();
    // R16.7: "the Battle state ends on a client when every board's battle
    // is over". Each board ran as the battle its seed gives, by itself.
    let boards = rig.boards();
    let ended = rig.events_of(1, "battle_ended");
    assert_eq!(ended.len(), 4);
    let mut digests = vec![StateDigest([0; 16]); 4];
    let mut final_tick = 0;
    for (board, (number, _, start)) in boards.iter().zip(started) {
        let mut alone = start;
        let mut frame = sim::state::TickFrame::default();
        while sim::state::step(&mut alone, &mut frame) != sim::state::BattleStatus::Over {}
        assert_eq!(board.battle, alone, "board {number}");
        assert_eq!(
            board.result.as_ref(),
            Some(&board_result(&board.pair, &alone))
        );
        let event = ended
            .iter()
            .find(|event| matches!(event.kind, EventKind::BattleEnded { board, .. } if board == number))
            .expect("a battle_ended per board");
        assert_eq!(event.context.tick, Some(alone.tick));
        if let EventKind::BattleEnded { digest, .. } = event.kind {
            digests[usize::from(number) - 1] = digest;
        }
        final_tick = final_tick.max(alone.tick);
    }
    // Nothing is applied before the round is verified.
    assert_eq!(rig.lp(), lp_before);
    assert!(rig.events_of(1, "round_result").is_empty());
    assert!(
        rig.state()
            .pack_totals
            .iter()
            .all(|totals| totals.whole_match == StatTotals::default())
    );

    rig.verify();
    // R16.8: every player's LP changes by the result of their own board.
    let after = rig.state();
    for player in &after.players {
        let board = own_board(&boards, player.slot);
        let result = round_result(&board.battle);
        let loss = result
            .lp_losses
            .iter()
            .find(|loss| loss.slot == player.slot)
            .map_or(0, |loss| loss.loss);
        assert_eq!(player.lp, 3_000 - loss, "slot {}", player.slot.0);
        // Section 16.3: "each pack's statistics come from the board it
        // fought on".
        for pack in &player.packs {
            let id = sim::PackId(pack.first_unit_id.0);
            let totals = after
                .pack_totals
                .iter()
                .find(|totals| totals.pack == id)
                .expect("totals for every pack that fought");
            assert_eq!(totals.last_round, totals_in(&board.battle, id));
            assert_eq!(totals.whole_match, totals.last_round);
        }
    }
    // Section 16.9: one `round_result` per board, with its own players.
    let results = rig.events_of(1, "round_result");
    assert_eq!(results.len(), 4);
    for (event, board) in results.iter().zip(&boards) {
        let result = board.result.as_ref().expect("a result");
        let lp_of = |slot: Slot| LpChange {
            player: slot,
            before: 3_000,
            after: after.player(slot).expect("a player").lp,
        };
        assert_eq!(
            event.kind,
            EventKind::RoundResult {
                board: board.pair.board,
                outcome: result.outcome,
                winner_team: result.winner_team,
                lp: vec![lp_of(board.pair.seat0), lp_of(board.pair.seat1)],
                status: AttemptStatus::Verified,
                points: None,
            }
        );
    }
    // Section 16.9: the attempt in the match file.
    let file = match_file(&rig.session);
    let attempt = file.rounds[0].attempts[0].clone();
    assert_eq!(attempt.status, AttemptStatus::Verified);
    assert_eq!(attempt.final_tick, final_tick);
    assert_eq!(attempt.digest, round_digest(&digests));
    // Section 16.8: the Rounds panel's boards.
    let rounds = rig.rounds();
    assert_eq!(rounds.len(), 1);
    assert_eq!(rounds[0].status, AttemptStatus::Verified);
    for (outcome, board) in rounds[0].boards.iter().zip(&boards) {
        let result = board.result.as_ref().expect("a result");
        assert_eq!(outcome.pair, board.pair);
        assert_eq!(outcome.outcome, Some(result.outcome));
        assert_eq!(outcome.winner_team, result.winner_team);
    }
    // R19.5: each AI reads the player its own board pairs it with.
    for slot in 1..8 {
        let board = own_board(&boards, Slot(slot));
        assert_eq!(
            rig.read_by(slot),
            Some(read_on(board, Slot(slot))),
            "slot {slot}"
        );
    }

    // R19.5 and R19.8 in Build 2, when there are boards to read: the
    // `Opponent` an AI is given holds the packs of the other seat of its
    // board, each "3,500 less that coordinate" across, the coordinate being
    // the pack's centre along the zone's longer side, y in `rr-8`, rounded
    // down. It is so from either seat of a board.
    rig.after_result();
    assert!(matches!(rig.phase(), PhaseView::Build(_)));
    let state = rig.state();
    assert_eq!(state.round, 2);
    let pairs = rig.pairs();
    assert_eq!(pairs.len(), 4);
    let mut read_from = [0, 0];
    for slot in 1..8 {
        let ai = Slot(slot);
        let pair = pairs
            .iter()
            .find(|pair| pair.seat0 == ai || pair.seat1 == ai)
            .expect("every player has a board");
        assert!(!pair.copy);
        let (other, seat) = if pair.seat0 == ai {
            (pair.seat1, 0)
        } else {
            (pair.seat0, 1)
        };
        read_from[seat] += 1;
        let placed = &state.player(other).expect("the other seat").packs;
        assert!(!placed.is_empty(), "slot {} placed a pack", other.0);
        let expected: Vec<_> = placed
            .iter()
            .map(|pack| {
                let across = 3_500 - i64::from(pack.centre.y.floor());
                (pack.kind, pack.level, Some(across))
            })
            .collect();
        let read: Vec<_> = rig
            .opponent_of(slot)
            .packs
            .iter()
            .map(|pack| (pack.kind, pack.level, pack.across))
            .collect();
        assert_eq!(read, expected, "slot {slot} reads slot {}", other.0);
    }
    assert!(read_from[0] > 0 && read_from[1] > 0, "{read_from:?}");
}

/// R16.5 through the flow, with seven players in the match: the host
/// surrenders during the battle of round 1, so round 2 pairs seven. "An
/// unpaired player fights a copy of another player's army on the next
/// board"; "only the real player's LP can change"; "the copy's statistics
/// count for nobody"; and an unpaired AI reads "the player whose army it
/// will fight a copy of" (R19.5). Every board of round 2 is built again from the match
/// file by the re-run of section 13.4 (section 16.9).
#[test]
fn r16_5_the_unpaired_of_seven_fights_a_copy_that_costs_nobody_else() {
    let mut rig = Rig::in_build_1();
    let pairs_1 = rig.pairs();
    rig.ok(Command::LockIn);
    rig.until_battle();
    // The host goes out while the battle runs: the boards stand.
    receive(&mut rig.session, &Message::Surrender(Surrender { from: 0 }));
    // Section 16.9: who was out when the boards were created.
    assert_eq!(boards_created_from(&rig.session), (pairs_1.clone(), vec![]));
    rig.until_result();
    rig.verify();
    rig.after_result();

    // Round 2: seven players, three pairs and a copy on board 4.
    let pairs = rig.pairs();
    assert_eq!(pairs.len(), 4);
    let copy = pairs[3];
    assert!(copy.copy && pairs[..3].iter().all(|pair| !pair.copy));
    assert_eq!(copy.board, 4);
    let mut real: Vec<u8> = pairs[..3]
        .iter()
        .flat_map(|pair| [pair.seat0.0, pair.seat1.0])
        .chain([copy.seat0.0])
        .collect();
    real.sort_unstable();
    assert_eq!(real, [1, 2, 3, 4, 5, 6, 7]);
    assert_ne!(copy.seat1, copy.seat0);
    assert_ne!(copy.seat1, Slot(0));
    // Section 16.8: "a player who is out starts on board 1".
    assert_eq!(rig.board_in_view(), Some(1));

    // Nobody is waited for: the AIs commit and the battle begins.
    rig.until_battle();
    let state = rig.state();
    let lp_before = rig.lp();
    let totals_before = state.pack_totals.clone();
    rig.until_result();
    let boards = rig.boards();
    rig.verify();

    let after = rig.state();
    let on_copy = &boards[3];
    let result = on_copy.result.as_ref().expect("a result");
    // "Only the real player's LP can change."
    assert!(result.lp_losses.iter().all(|loss| loss.slot == copy.seat0));
    for player in &after.players {
        let before = lp_before[usize::from(player.slot.0)];
        if player.slot == Slot(0) {
            assert_eq!(player.lp, before);
            continue;
        }
        let board = own_board(&boards, player.slot);
        let loss = board
            .result
            .as_ref()
            .expect("a result")
            .lp_losses
            .iter()
            .find(|loss| loss.slot == player.slot)
            .map_or(0, |loss| loss.loss);
        assert_eq!(player.lp, before - loss, "slot {}", player.slot.0);
        // "The copy's statistics count for nobody": a pack's totals come
        // from its owner's own board, also for the copied player.
        for pack in &player.packs {
            let id = sim::PackId(pack.first_unit_id.0);
            let totals = after
                .pack_totals
                .iter()
                .find(|totals| totals.pack == id)
                .expect("totals");
            let own = totals_in(&board.battle, id);
            assert_eq!(totals.last_round, own);
            let earlier = totals_before
                .iter()
                .find(|totals| totals.pack == id)
                .map_or(StatTotals::default(), |totals| totals.whole_match);
            assert_eq!(
                totals.whole_match.damage_dealt,
                earlier.damage_dealt + own.damage_dealt
            );
            assert_eq!(totals.whole_match.kills, earlier.kills + own.kills);
        }
    }
    // The copy is the copied player's army, and it fought.
    let copied_units = |battle: &BattleState| {
        battle
            .units
            .iter()
            .filter(|unit| unit.owner == copy.seat1 && !unit.id.is_spawned())
            .count()
    };
    assert!(copied_units(&on_copy.battle) > 0);
    assert_eq!(
        copied_units(&on_copy.battle),
        copied_units(&own_board(&boards, copy.seat1).battle)
    );
    // Section 16.9: the copy's board lists the real player alone.
    let results = rig.events_of(2, "round_result");
    assert_eq!(results.len(), 4);
    let EventKind::RoundResult { board: 4, lp, .. } = &results[3].kind else {
        panic!("{:?}", results[3]);
    };
    assert_eq!(lp.len(), 1);
    assert_eq!(lp[0].player, copy.seat0);
    // "`battle_started` ... count a copy's units under the copied player's
    // slot."
    let started = rig.events_of(2, "battle_started");
    let EventKind::BattleStarted {
        board: 4, units, ..
    } = &started[3].kind
    else {
        panic!("{:?}", started[3]);
    };
    let slots: Vec<Slot> = units.iter().map(|count| count.player).collect();
    let mut expected = vec![copy.seat0, copy.seat1];
    expected.sort();
    assert_eq!(slots, expected);

    // R19.5: the unpaired AI reads "the player whose army it will fight a
    // copy of"; the copied AI reads the player of its own board, not the
    // unpaired one.
    for slot in 1..8 {
        let board = own_board(&boards, Slot(slot));
        assert_eq!(
            rig.read_by(slot),
            Some(read_on(board, Slot(slot))),
            "slot {slot}"
        );
    }
    assert_eq!(rig.read_by(copy.seat0.0), Some(copy.seat1));
    assert_ne!(rig.read_by(copy.seat1.0), Some(copy.seat0));

    // Section 16.9: the re-run builds every board of both rounds again,
    // the copy's included, from the match file, the round's pairs and who
    // was out when its boards were created: nobody in round 1, where the
    // host went out during the battle, and the host in round 2.
    let file = match_file(&rig.session);
    assert_eq!(file.rounds[1].plans.len(), 7, "the host revealed no plan");
    let handed = [(1u32, &pairs_1, vec![]), (2u32, &pairs, vec![Slot(0)])];
    for (round, pairs, out) in &handed {
        for board in 1..=4u8 {
            assert!(rig.sent_on(*round, 0, board).len() >= 2);
            let report = rig.rerun_of((*round, 0, board), pairs, out);
            assert_eq!(report.board, board);
            assert!(report.self_consistent, "round {round} board {board}");
            assert!(!report.window.is_empty());
        }
    }
    // A board the round does not have, or one whose pair the re-run is not
    // handed, gives no battle.
    for (board, pairs) in [(5, pairs.as_slice()), (4, &pairs[..3]), (1, &[])] {
        let report = rig.rerun_of((2, 0, board), pairs, &[Slot(0)]);
        assert!(!report.self_consistent);
        assert!(report.window.is_empty());
    }
}

/// R16.6: "The pairs stand for the whole round: a player who goes out
/// after they were worked out has no units on their board (R8.14), which
/// is fought all the same". The host buys a Sniper and surrenders in the
/// build phase: its board has the other player's units alone, who wins it
/// and loses nothing.
#[test]
fn r16_6_a_player_out_after_the_pairing_leaves_an_empty_side_on_their_board() {
    let mut rig = Rig::in_build_1();
    let pairs = rig.pairs();
    rig.ok(Command::Draft(DraftEdit::Buy {
        kind: UnitKind::Sniper,
    }));
    // Section 16.8: until then the host's own board is in view.
    let own_number = pairs
        .iter()
        .find(|pair| pair.seat0 == Slot(0) || pair.seat1 == Slot(0))
        .expect("the host has a board")
        .board;
    assert_ne!(own_number, 1, "the test needs a host who is not on board 1");
    assert_eq!(rig.board_in_view(), Some(own_number));
    receive(&mut rig.session, &Message::Surrender(Surrender { from: 0 }));
    // Section 16.8: "a player who is out starts on board 1", though the
    // pairs still give them a board.
    assert_eq!(rig.board_in_view(), Some(1));
    rig.until_battle();
    // The pairs are those of the start of the build phase.
    assert_eq!(rig.pairs(), pairs);
    assert_eq!(rig.events_of(1, "pairings").len(), 1);
    let boards = rig.boards();
    assert_eq!(boards.len(), 4);
    assert_eq!(rig.board_in_view(), Some(1));
    let PhaseView::Battle(shown) = rig.phase() else {
        panic!("not in a battle");
    };
    assert_eq!(shown.battle, &boards[0].battle, "the view is board 1's");
    // Section 16.9: the host was out when the boards were created.
    assert_eq!(
        boards_created_from(&rig.session),
        (pairs.clone(), vec![Slot(0)])
    );
    let own = own_board(&boards, Slot(0));
    assert!(own.battle.units.iter().all(|unit| unit.owner != Slot(0)));
    assert_eq!(own.battle.players.len(), 1);

    rig.until_result();
    let boards = rig.boards();
    let own = own_board(&boards, Slot(0));
    let other = if own.pair.seat0 == Slot(0) {
        own.pair.seat1
    } else {
        own.pair.seat0
    };
    let result = own.result.as_ref().expect("a result");
    assert_eq!(result.outcome, RoundOutcome::Win);
    assert_eq!(
        result.winner_team,
        rig.state().player(other).map(|p| p.team)
    );
    // Section 16.9: the host has no plan in the match file, and a replay
    // of the file would pair the round without them. The re-run is handed
    // the pairs the match used and builds every board again.
    assert_eq!(match_file(&rig.session).rounds[0].plans.len(), 7);
    for board in 1..=4u8 {
        let report = rig.rerun_of((1, 0, board), &pairs, &[Slot(0)]);
        assert!(report.self_consistent, "board {board}");
        assert!(!report.window.is_empty());
    }
    rig.verify();
    assert_eq!(rig.lp()[usize::from(other.0)], 3_000);
    assert_eq!(rig.lp()[0], 3_000);
}

/// Section 16.9: the re-run of a replayed round's board is handed "the
/// players who were out when that attempt's boards were created (R16.6), a
/// player who went out ... on its Result screen included". The host fields
/// a Sniper in attempt 0, the round is not verified, and the host's
/// `Surrender` reaches the flow while the Result screen shows: in attempt 1
/// its board is fought
/// without its units (R16.6), though its plan is in the match file. The
/// re-run of that board reproduces attempt 1 only when it knows the host
/// was out, and attempt 0 only when it knows nobody was.
#[test]
fn section_16_9_the_rerun_of_a_replay_knows_who_went_out_after_attempt_0() {
    let mut rig = Rig::in_build_1();
    let pairs = rig.pairs();
    let own = pairs
        .iter()
        .find(|pair| pair.seat0 == Slot(0) || pair.seat1 == Slot(0))
        .expect("the host has a board")
        .board;
    rig.ok(Command::Draft(DraftEdit::Buy {
        kind: UnitKind::Sniper,
    }));
    rig.ok(Command::LockIn);
    rig.until_battle();
    let battle_with_host = own_board(&rig.boards(), Slot(0)).battle.clone();
    let with_host = battle_with_host.units.len();
    assert_eq!(boards_created_from(&rig.session), (pairs.clone(), vec![]));
    rig.until_result();
    settle_round(&mut rig.session, AttemptStatus::NotVerified);
    rig.step(0);
    receive(&mut rig.session, &Message::Surrender(Surrender { from: 0 }));
    // What attempt 0 was created from stands while its Result screen does.
    assert_eq!(boards_created_from(&rig.session), (pairs.clone(), vec![]));

    // R7.12: the round is fought again, with the same pairs.
    rig.step(u64::from(crate::FLOW_CONSTANTS.result_screen_ms));
    rig.step(16);
    rig.until_battle();
    let PhaseView::Battle(battle) = rig.phase() else {
        panic!("not in a battle");
    };
    assert_eq!((battle.round, battle.attempt), (1, 1));
    assert_eq!(rig.pairs(), pairs);
    assert_eq!(
        boards_created_from(&rig.session),
        (pairs.clone(), vec![Slot(0)])
    );
    let boards = rig.boards();
    let replayed = own_board(&boards, Slot(0));
    assert!(
        replayed
            .battle
            .units
            .iter()
            .all(|unit| unit.owner != Slot(0))
    );
    let battle_without_host = replayed.battle.clone();
    let without_host = battle_without_host.units.len();
    assert!(without_host < with_host);
    rig.until_result();

    let file = match_file(&rig.session);
    assert_eq!(file.rounds[0].plans.len(), 8, "the host's plan is in it");
    assert_eq!(file.rounds[0].attempts.len(), 2);
    // The units of a board after `tick` ticks: a Summoner's first Thralls
    // appear in the first (R21.14).
    let units_at = |battle: &sim::BattleState, tick: u32| {
        let mut battle = battle.clone();
        let mut frame = sim::state::TickFrame::default();
        assert!(battle.tick <= tick);
        while battle.tick < tick {
            sim::state::step(&mut battle, &mut frame);
        }
        battle.units.len()
    };
    for (attempt, out, battle) in [
        (0, vec![], &battle_with_host),
        (1, vec![Slot(0)], &battle_without_host),
    ] {
        for board in 1..=4u8 {
            let report = rig.rerun_of((1, attempt, board), &pairs, &out);
            assert!(report.self_consistent, "attempt {attempt} board {board}");
        }
        let report = rig.rerun_of((1, attempt, own), &pairs, &out);
        let first = &report.window[0];
        assert_eq!(
            first.units.len(),
            units_at(battle, first.tick),
            "attempt {attempt}"
        );
    }
    // Handed the wrong players, the re-run builds another board.
    assert!(!rig.rerun_of((1, 1, own), &pairs, &[]).self_consistent);
    assert!(
        !rig.rerun_of((1, 0, own), &pairs, &[Slot(0)])
            .self_consistent
    );
}
