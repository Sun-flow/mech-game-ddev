//! What a match's view answers of itself, the same way in every mode
//! (SPECS.md sections 5.4, 16.3 and 16.8).

use protocol::MatchId;
use protocol::event::{LpChange, PairingBoard, PointsChange};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use protocol::message::{BattleSpeed, SeatKind};
use sim::rules::{new_match, round_result};
use sim::state::create_battle;
use sim::{
    LayoutId, LpLoss, MatchState, RoundOutcome, RoundResult, Slot, TeamId, UnitId, Vec2,
    WallLayoutId,
};

use super::{
    BanStage, BanView, BattleOutcome, BattleView, BoardOutcome, BoardView, Confirmation, DamageRow,
    EscapeOptions, GameOverView, MatchEnd, MatchView, PhaseView, PlayMode, PlayerView, ResultClock,
    ResultView, RoundBoards, RoundOutcomes, RoundRobinView, RoundSummary, StandingChange,
    TickFraction, own_pair, scores_points,
};

/// A match on `layout` as it starts, with the first player's life points
/// set apart and the last player out.
fn state(layout: LayoutId) -> MatchState {
    let mut state = new_match(layout, WallLayoutId::NONE);
    if let Some(first) = state.players.first_mut() {
        first.lp = 2_602;
    }
    if let Some(last) = state.players.last_mut() {
        last.out = true;
    }
    state
}

/// The view of `state` in its ban phase, seen from `local`, each player
/// with 100 points per slot number plus 40.
fn view<'a>(
    state: &'a MatchState,
    local: u8,
    round_robin: Option<RoundRobinView<'a>>,
) -> MatchView<'a> {
    MatchView {
        mode: PlayMode::Online,
        match_id: MatchId([3; 16]),
        local_slot: Slot(local),
        players: state
            .players
            .iter()
            .map(|player| PlayerView {
                slot: player.slot,
                team: player.team,
                kind: SeatKind::Person,
                name: "",
                colour: player.slot.0 + 1,
                speed: BattleSpeed::X1,
                wants_rematch: false,
                gone: false,
                points: u32::from(player.slot.0) * 100 + 40,
                went_out: None,
                shares: false,
            })
            .collect(),
        state,
        phase: PhaseView::Ban(BanView {
            timer_left_ms: None,
            picks: &[],
            stage: BanStage::Choosing,
        }),
        escape: EscapeOptions {
            surrender: Ok(()),
            leaving_forfeits: true,
        },
        paused: false,
        last_digest: None,
        last_round: None,
        match_check: None,
        round_robin: round_robin.map(Box::new),
    }
}

fn pair(board: u8, seat0: u8, seat1: u8, copy: bool) -> PairingBoard {
    PairingBoard {
        board,
        seat0: Slot(seat0),
        seat1: Slot(seat1),
        copy,
    }
}

/// The pairs of a round of seven players: three boards of two and a copy
/// of slot 4 for slot 6 (R16.5).
fn pairs() -> Vec<PairingBoard> {
    vec![
        pair(1, 4, 5, false),
        pair(2, 0, 1, false),
        pair(3, 2, 3, false),
        pair(4, 6, 4, true),
    ]
}

/// Section 5.4: a player and a team's player are found by slot and by
/// team; a slot or a team with no player has none.
#[test]
fn section_5_4_a_player_is_found_by_slot_and_by_team() {
    let state = state(LayoutId::Ffa4);
    let shown = view(&state, 2, None);
    assert_eq!(shown.player(Slot(3)).map(|player| player.colour), Some(4));
    assert_eq!(shown.player(Slot(4)), None);
    assert_eq!(
        shown.local_player().map(|player| player.slot),
        Some(Slot(2))
    );
    assert_eq!(
        shown.player_of_team(TeamId(1)).map(|player| player.slot),
        Some(Slot(1))
    );
    assert_eq!(shown.player_of_team(TeamId(7)), None);
}

/// R16.3 with section 16.8: a free-for-all is played for points and a
/// player stands at their points; every other mode at their life points.
/// R8.30: who is out is read from the match state.
#[test]
fn r16_3_a_player_stands_at_points_in_a_free_for_all_and_at_life_points_elsewhere() {
    let free_for_all = state(LayoutId::Ffa4);
    let shown = view(&free_for_all, 0, None);
    assert!(shown.scores_points());
    assert!(scores_points(LayoutId::Ffa4));
    assert!(!scores_points(LayoutId::Test8));
    assert_eq!(shown.standing(Slot(0)), 40);
    assert_eq!(shown.standing(Slot(3)), 340);
    assert_eq!(shown.standing(Slot(6)), 0);
    assert!(shown.is_out(Slot(3)));
    assert!(!shown.is_out(Slot(0)));
    assert!(!shown.is_out(Slot(6)));

    for layout in [LayoutId::Duel, LayoutId::Rr8] {
        let state = state(layout);
        let shown = view(&state, 0, None);
        assert!(!shown.scores_points(), "{layout:?}");
        assert_eq!(shown.standing(Slot(0)), 2_602, "{layout:?}");
        assert_eq!(
            shown.standing(Slot(1)),
            i64::from(state.rules.starting_life_points),
            "{layout:?}"
        );
        assert_eq!(shown.standing(Slot(7 + 1)), 0, "{layout:?}");
    }
}

/// R16.4 and R16.5: a player fights as themselves in board seat 0, or in
/// board seat 1 when that is no copy; the player a copy is made of has
/// their own board elsewhere.
#[test]
fn r16_5_a_player_fights_as_themselves_on_one_board() {
    let pairs = pairs();
    assert!(pairs[1].is_fought_by(Slot(0)));
    assert!(pairs[1].is_fought_by(Slot(1)));
    assert!(pairs[3].is_fought_by(Slot(6)));
    assert!(!pairs[3].is_fought_by(Slot(4)));
    assert_eq!(own_pair(&pairs, Slot(4)).map(|pair| pair.board), Some(1));
    assert_eq!(own_pair(&pairs, Slot(6)).map(|pair| pair.board), Some(4));
    assert_eq!(own_pair(&pairs, Slot(7)), None);
    // The other side: the opponent, and whether it is a copy.
    assert_eq!(pairs[1].opponent_of(Slot(0)), (Slot(1), false));
    assert_eq!(pairs[1].opponent_of(Slot(1)), (Slot(0), false));
    assert_eq!(pairs[3].opponent_of(Slot(6)), (Slot(4), true));
}

/// Section 16.8: the local player's own board is the one they fight on as
/// themselves; a player who is out, an unpaired player and a player of any
/// other mode have none.
#[test]
fn section_16_8_the_own_board_of_the_local_player() {
    let state = state(LayoutId::Rr8);
    let pairs = pairs();
    let robin = || {
        Some(RoundRobinView {
            pairs: &pairs,
            board_in_view: None,
            boards: Vec::new(),
            rounds: &[],
        })
    };
    assert_eq!(view(&state, 0, robin()).pairs(), &pairs[..]);
    assert_eq!(view(&state, 0, robin()).own_board(), Some(2));
    assert_eq!(view(&state, 4, robin()).own_board(), Some(1));
    assert_eq!(view(&state, 6, robin()).own_board(), Some(4));
    // Slot 7 is out, and has no pair either.
    assert_eq!(view(&state, 7, robin()).own_board(), None);
    // No round robin: no pairs and no board.
    let duel = self::state(LayoutId::Duel);
    assert!(view(&duel, 0, None).pairs().is_empty());
    assert_eq!(view(&duel, 0, None).own_board(), None);
}

/// Sections 16.5 and 16.8: every mode's round is fought on boards. The
/// one battle of a duel is the one board, with no pair and the number 0,
/// while it is fought and on its Result screen; a round robin's boards
/// are those the view lists, each with its pair; outside a battle there
/// is none.
#[test]
fn section_16_5_a_round_has_its_boards_in_every_mode() {
    let duel = state(LayoutId::Duel);
    let battle = create_battle(&duel, 7);
    let previous = [(UnitId(1), Vec2::default())];
    let mut shown = view(&duel, 0, None);
    assert!(shown.boards().is_empty(), "the ban phase has no battle");

    shown.phase = PhaseView::Battle(BattleView {
        round: 1,
        attempt: 0,
        battle: &battle,
        previous_positions: &previous,
        tick_fraction: TickFraction {
            numerator: 0,
            denominator: 1,
        },
        speed_in_use: BattleSpeed::X1,
    });
    let boards = shown.boards();
    assert_eq!(boards.len(), 1);
    assert_eq!((boards[0].pair, boards[0].number()), (None, 0));
    assert!(std::ptr::eq(boards[0].battle, &raw const battle));
    assert_eq!(boards[0].previous_positions, &previous[..]);
    assert_eq!((boards[0].result, boards[0].damage), (None, None));

    let result = round_result(&battle);
    let damage: Vec<DamageRow> = Vec::new();
    shown.phase = PhaseView::Result(ResultView {
        round: 1,
        attempt: 0,
        battle: &battle,
        result: &result,
        lp: &[],
        points: None,
        confirmation: Confirmation::ComputedLocally,
        damage: Some(&damage),
        spent: &[],
        clock: ResultClock::NotStarted,
    });
    let boards = shown.boards();
    assert_eq!(boards.len(), 1);
    assert_eq!((boards[0].pair, boards[0].number()), (None, 0));
    assert!(std::ptr::eq(boards[0].battle, &raw const battle));
    assert!(boards[0].previous_positions.is_empty());
    assert_eq!(boards[0].result, Some(&result));
    assert_eq!(boards[0].damage, Some(&damage[..]));

    // A round robin: the boards the view lists, in their order, each with
    // its pair, whatever the Result state itself shows.
    let robin_state = state(LayoutId::Rr8);
    let pairs = pairs();
    let board_battles: Vec<_> = pairs
        .iter()
        .map(|pair| create_battle(&robin_state, u64::from(pair.board)))
        .collect();
    let mut robin = view(
        &robin_state,
        0,
        Some(RoundRobinView {
            pairs: &pairs,
            board_in_view: Some(2),
            boards: pairs
                .iter()
                .zip(&board_battles)
                .map(|(pair, battle)| BoardView {
                    pair: *pair,
                    seed: u64::from(pair.board),
                    battle,
                    previous_positions: &previous,
                    result: (pair.board == 1).then_some(&result),
                    damage: None,
                })
                .collect(),
            rounds: &[],
        }),
    );
    robin.phase = shown.phase.clone();
    let boards = robin.boards();
    assert_eq!(
        boards.iter().map(|board| board.pair).collect::<Vec<_>>(),
        pairs.iter().copied().map(Some).collect::<Vec<_>>()
    );
    assert_eq!(
        boards
            .iter()
            .map(|board| board.number())
            .collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    for (board, battle) in boards.iter().zip(&board_battles) {
        assert!(std::ptr::eq(board.battle, battle));
        assert_eq!(board.previous_positions, &previous[..]);
    }
    assert_eq!(boards[0].result, Some(&result));
    assert_eq!(boards[1].result, None);
}

/// Sections 10.7 and 16.8: a round changes each player's standing, read
/// the same way in every mode: life points with the loss this client
/// computed (R8.16), zero for a player the result does not name; in a
/// free-for-all points with the gain this client works out from its own
/// final state (R16.3).
#[test]
fn section_10_7_a_round_changes_each_players_standing() {
    let duel = state(LayoutId::Duel);
    let battle = create_battle(&duel, 7);
    let result = RoundResult {
        outcome: RoundOutcome::Win,
        winner_team: Some(TeamId(1)),
        lp_losses: vec![LpLoss {
            slot: Slot(0),
            loss: 730,
        }],
    };
    let lp = [
        LpChange {
            player: Slot(0),
            before: 2_602,
            after: 1_872,
        },
        LpChange {
            player: Slot(1),
            before: 2_868,
            after: 2_868,
        },
    ];
    let mut shown = ResultView {
        round: 1,
        attempt: 0,
        battle: &battle,
        result: &result,
        lp: &lp,
        points: None,
        confirmation: Confirmation::Verified,
        damage: None,
        spent: &[],
        clock: ResultClock::NotStarted,
    };
    assert!(!shown.scores_points());
    assert_eq!((shown.lp_loss(Slot(0)), shown.lp_loss(Slot(1))), (730, 0));
    assert_eq!(
        shown.standing_changes(),
        [
            StandingChange {
                player: Slot(0),
                before: 2_602,
                computed: -730,
                after: 1_872,
            },
            StandingChange {
                player: Slot(1),
                before: 2_868,
                computed: 0,
                after: 2_868,
            },
        ]
    );

    // A free-for-all: the points, and what the final state gives each
    // player; nobody has a unit alive here, and a player the battle does
    // not hold gains nothing.
    let free_for_all = state(LayoutId::Ffa4);
    let battle = create_battle(&free_for_all, 7);
    let points = [
        PointsChange {
            player: Slot(0),
            before: 1_200,
            after: 2_130,
        },
        PointsChange {
            player: Slot(9),
            before: 5,
            after: 5,
        },
    ];
    shown.battle = &battle;
    shown.lp = &[];
    shown.points = Some(&points);
    assert!(shown.scores_points());
    assert_eq!(
        shown.standing_changes(),
        [
            StandingChange {
                player: Slot(0),
                before: 1_200,
                computed: 0,
                after: 2_130,
            },
            StandingChange {
                player: Slot(9),
                before: 5,
                computed: 0,
                after: 5,
            },
        ]
    );
}

/// Sections 10.8 and 16.8: a match that is over lists its rounds one way
/// in every mode: one battle a round, or a round robin's boards in board
/// order, whose round takes the status of the round's summary and its own
/// where there is none. Before Game over there are none.
#[test]
fn section_10_8_a_finished_match_lists_its_rounds_in_every_mode() {
    let summaries = [
        RoundSummary {
            round: 1,
            outcome: Some(RoundOutcome::Win),
            winner_team: Some(TeamId(1)),
            status: AttemptStatus::Verified,
        },
        RoundSummary {
            round: 2,
            outcome: Some(RoundOutcome::Timeout),
            winner_team: None,
            status: AttemptStatus::NotConfirmed,
        },
    ];
    let over = PhaseView::GameOver(GameOverView {
        end: MatchEnd {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(1)),
            reason: FileEndReason::LifePoints,
            out_slot: None,
            out_reason: OutReason::None,
            round: 2,
        },
        rounds: &summaries,
        statistics: &[],
        rematch_available: false,
        placings: &[],
    });

    let duel = state(LayoutId::Duel);
    let mut shown = view(&duel, 0, None);
    assert!(shown.round_outcomes().is_empty(), "the ban phase");
    shown.phase = over.clone();
    assert_eq!(
        shown.round_outcomes(),
        [
            RoundOutcomes {
                round: 1,
                status: AttemptStatus::Verified,
                battles: vec![BattleOutcome {
                    pair: None,
                    outcome: Some(RoundOutcome::Win),
                    winner_team: Some(TeamId(1)),
                }],
            },
            RoundOutcomes {
                round: 2,
                status: AttemptStatus::NotConfirmed,
                battles: vec![BattleOutcome {
                    pair: None,
                    outcome: Some(RoundOutcome::Timeout),
                    winner_team: None,
                }],
            },
        ]
    );

    // A round robin: rounds 2 and 3 with their boards. Round 2 has a
    // summary, whose status it takes; round 3 has none and keeps its own.
    let robin_state = state(LayoutId::Rr8);
    let pairs = pairs();
    let board = |pair: &PairingBoard, winner: Option<u8>| BoardOutcome {
        pair: *pair,
        outcome: Some(if winner.is_some() {
            RoundOutcome::Win
        } else {
            RoundOutcome::Draw
        }),
        winner_team: winner.map(TeamId),
    };
    let rounds = [
        RoundBoards {
            round: 2,
            status: AttemptStatus::Verified,
            boards: vec![board(&pairs[0], Some(4)), board(&pairs[3], None)],
        },
        RoundBoards {
            round: 3,
            status: AttemptStatus::NotVerified,
            boards: vec![board(&pairs[1], Some(1))],
        },
    ];
    let mut robin = view(
        &robin_state,
        0,
        Some(RoundRobinView {
            pairs: &pairs,
            board_in_view: None,
            boards: Vec::new(),
            rounds: &rounds,
        }),
    );
    robin.phase = over;
    let listed = robin.round_outcomes();
    assert_eq!(
        listed
            .iter()
            .map(|round| (round.round, round.status))
            .collect::<Vec<_>>(),
        [
            (2, AttemptStatus::NotConfirmed),
            (3, AttemptStatus::NotVerified)
        ]
    );
    assert_eq!(
        listed[0].battles,
        [
            BattleOutcome {
                pair: Some(pairs[0]),
                outcome: Some(RoundOutcome::Win),
                winner_team: Some(TeamId(4)),
            },
            BattleOutcome {
                pair: Some(pairs[3]),
                outcome: Some(RoundOutcome::Draw),
                winner_team: None,
            },
        ]
    );
    assert_eq!(listed[1].battles.len(), 1);
    assert_eq!(listed[1].battles[0].pair, Some(pairs[1]));
}
