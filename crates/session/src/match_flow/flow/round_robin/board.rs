//! One board of a round robin (SPECS.md rules R16.5 and R16.6): its battle,
//! its result, and the units whose statistics count.

use protocol::event::PairingBoard;
use protocol::hash::board_seed;
use protocol::{MatchId, Nonce};
use sim::field::build_fields;
use sim::rules::{MatchState, round_result};
use sim::state::create_battle_without_fields;
use sim::{BattleState, Fx, Rng, RoundResult, Slot, Vec2};

/// R16.6: where a point of the planning frame stands for the player in
/// board seat 1, whose army is "turned a half turn about the arena's
/// centre": (x, y) on an arena `width` wide and `height` high goes to
/// (`width` - x, `height` - y), which on the duel arena is (2,000 - x,
/// 3,500 - y).
pub fn half_turned(width: Fx, height: Fx, point: Vec2) -> Vec2 {
    Vec2 {
        x: width - point.x,
        y: height - point.y,
    }
}

/// R16.6: the battle of one board of the round `state` is in, for `attempt`,
/// with its seed.
///
/// "Each pair's battle is created by R8.14 on the duel arena with the
/// round's walls, from that pair's two players only, or from the player and
/// the copy." The copy has "the copied player's slot and team" and is "that
/// player's army as it stands for this round's battle: every pack they have
/// placed, this round's included, their techs and the cards they hold"
/// (R16.5).
///
/// "The player in board seat 1 has their army turned a half turn about the
/// arena's centre: every unit that R8.23 places at (x, y) in that player's
/// plans stands at (2,000 - x, 3,500 - y)." The units keep their IDs, so the
/// unit list stays in ID order, and every team's distance field is built
/// from where the units stand after the turn.
///
/// "Each battle has its own seed: the first 8 bytes ... of
/// BLAKE3(`mgd/board/1`, `match_id`, `round`, `attempt`, the board number,
/// the N of the pair's two players in slot order, or for a copy the N of the
/// real player and then that of the copied player); a player with no plan
/// applied this round adds no N." `nonces` holds the nonce of every plan
/// applied this round, with its player.
///
/// "The pairs stand for the whole round: a player who goes out after they
/// were worked out has no units on their board (R8.14), which is fought all
/// the same, and a copy of such a player is still their army as it stood."
pub fn create_board(
    state: &MatchState,
    match_id: &MatchId,
    attempt: u8,
    pair: &PairingBoard,
    nonces: &[(Slot, Nonce)],
) -> (u64, BattleState) {
    let mut players = Vec::new();
    if let Some(player) = state.player(pair.seat0) {
        players.push(player.clone());
    }
    if let Some(player) = state.player(pair.seat1)
        && pair.seat1 != pair.seat0
    {
        let mut player = player.clone();
        if pair.copy {
            // A copy is an army, not a player of the match: it fights
            // whether or not the player it copies is still in.
            player.out = false;
        }
        players.push(player);
    }
    players.sort_by_key(|player| player.slot);
    let board_state = MatchState {
        layout: state.layout,
        wall_layout: state.wall_layout,
        banned: Vec::new(),
        round: state.round,
        players,
        pack_totals: Vec::new(),
        // R16.6: a board is fought under the match's settings, its longest
        // battle included (A174).
        rules: state.rules,
        offer: None,
    };

    let nonce_of = |slot: Slot| {
        nonces
            .iter()
            .find(|(owner, _)| *owner == slot)
            .map(|(_, nonce)| *nonce)
    };
    let board_nonces: Vec<Nonce> = [pair.seat0, pair.seat1]
        .into_iter()
        .filter_map(nonce_of)
        .collect();
    let seed = board_seed(match_id, state.round, attempt, pair.board, &board_nonces);

    let mut battle = create_battle_without_fields(&board_state, seed);
    let (width, height) = (battle.arena_width, battle.arena_height);
    for unit in &mut battle.units {
        if unit.owner == pair.seat1 {
            unit.pos = half_turned(width, height, unit.pos);
            unit.start_pos = unit.pos;
            unit.anchor = unit.pos;
            // R20.25: the path is turned with its beacon.
            unit.route_offset = Vec2::ZERO - unit.route_offset;
        }
    }
    for player in &mut battle.players {
        if player.slot == pair.seat1
            && let Some(beacon) = &mut player.beacon
        {
            for point in [&mut beacon.centre, &mut beacon.bend, &mut beacon.end] {
                *point = half_turned(width, height, *point);
            }
        }
    }
    // R8.14: "every team's distance field is built", from where the units
    // stand now.
    build_fields(&mut battle);
    (seed, battle)
}

/// R16.8 and R16.5: the result of one board's battle that is over: "that of
/// R8.16 between its two players". On a copy's board "only the real
/// player's LP can change: if the copy wins the board, the real player
/// loses the value of the copy's survivors as R8.16 says; if the real player
/// wins, nobody else loses LP; a timeout costs the real player 1 LP per
/// living unit of the copy": the copied player loses nothing here.
pub fn board_result(pair: &PairingBoard, battle: &BattleState) -> RoundResult {
    let mut result = round_result(battle);
    if pair.copy {
        result.lp_losses.retain(|loss| loss.slot != pair.seat1);
    }
    result
}

/// Section 16.3, "Statistics": "each pack's statistics come from the board
/// it fought on", and "the copy's statistics count for nobody" (R16.5).
///
/// The units of every board's real players, in board order, as one battle
/// state that holds nothing else: what `sim`'s `record_statistics` and
/// [`crate::match_flow::damage_rows`] read for a round of a round robin.
/// Each real player fights on one board, so every unit is in it once.
pub fn counted_units<'a>(
    boards: impl IntoIterator<Item = (&'a PairingBoard, &'a BattleState)>,
) -> BattleState {
    let mut counted = BattleState {
        tick: 0,
        rng: Rng::from_seed(0),
        next_projectile_id: 1,
        spawn_count: [0; Slot::COUNT],
        arena_width: Fx::ZERO,
        arena_height: Fx::ZERO,
        walls: Vec::new(),
        players: Vec::new(),
        units: Vec::new(),
        projectiles: Vec::new(),
        delayed_blasts: Vec::new(),
        grounds: Vec::new(),
        fields: Vec::new(),
        spawns: [0; Slot::COUNT],
        longest_battle_ticks: 0,
    };
    for (pair, battle) in boards {
        counted.tick = counted.tick.max(battle.tick);
        counted.arena_width = battle.arena_width;
        counted.arena_height = battle.arena_height;
        counted.units.extend(
            battle
                .units
                .iter()
                .filter(|unit| !pair.has_copy_of(unit.owner))
                .cloned(),
        );
    }
    counted
}
