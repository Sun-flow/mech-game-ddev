//! What the tests of the commands share: running the program and reading
//! what it printed, files in the test folder, match files made by hand or
//! played by `play`, and the battles they hold worked out with `sim`'s own
//! functions.

#![allow(dead_code, reason = "each test file uses its own part")]

use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::{Command, Output};

use gamelog::report_to_json;
use protocol::MismatchReport;
use protocol::hash::{round_seed, state_digest, to_hex};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, FileSeat, MatchOutcome, NOBODY,
    OutReason, decode_match_file, encode_match_file,
};
use protocol::message::{AiLevel, MatchSettings, SeatKind};
use protocol::plan::encode_round_plan;
use protocol::{MatchFile, MatchId, Nonce, StateDigest};
use session::{RandomSource, Session, SessionConfig};
use sim::data::layout;
use sim::rules::situation::Situation;
use sim::rules::{MatchState, RoundResult, apply_plan, begin_round, round_result};
use sim::state::{BattleStatus, TickFrame, create_battle, step, write_state_bytes};
use sim::{BattleState, Fx, LayoutId, PlannedPack, Rng, RoundPlan, Slot, UnitId, UnitKind, Vec2};

/// The game's version: every crate shares it (section 7.2). `run` and
/// `verify` refuse a file of another version, so it is read from the build.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The match ID of the hand-made files.
pub const MATCH: MatchId = MatchId([0x4D; 16]);

/// The sentence of section 13.3 for a file that cannot be read.
pub const CANNOT_READ: &str = "That match file could not be read.";

pub fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mech-harness"))
        .args(args)
        .output()
        .expect("mech-harness runs")
}

/// The standard output of a run that must succeed.
pub fn stdout_of(args: &[&str]) -> String {
    let output = harness(args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "mech-harness {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("the output is text")
}

/// Runs every one of `parts` on a thread of its own and waits for all of
/// them: checks of one long match that do not depend on each other. Each
/// that fails has printed why; the test then fails with their names.
pub fn side_by_side(parts: &[(&str, &(dyn Fn() + Sync))]) {
    let failed: Vec<&str> = std::thread::scope(|scope| {
        let running: Vec<_> = parts
            .iter()
            .map(|(name, part)| (*name, scope.spawn(part)))
            .collect();
        running
            .into_iter()
            .filter_map(|(name, part)| part.join().is_err().then_some(name))
            .collect()
    });
    assert!(failed.is_empty(), "failed: {}", failed.join("; "));
}

/// The random bytes of a match (R5.3): `said`, then those of a generator.
pub struct Source {
    said: VecDeque<u8>,
    then: Rng,
}

impl Source {
    pub fn seeded(seed: u64) -> Source {
        Source {
            said: VecDeque::new(),
            then: Rng::from_seed(seed),
        }
    }

    /// The bytes `file` was played with, from its round `round` on: the
    /// match ID, then in each round the nonces in slot order (section 13.5).
    pub fn of(file: &MatchFile, round: u32) -> Source {
        let later = file.rounds.iter().filter(|held| held.round >= round);
        let nonces = later.flat_map(|held| held.plans.iter().flat_map(|plan| plan.nonce.0));
        Source {
            said: file.match_id.0.into_iter().chain(nonces).collect(),
            then: Rng::from_seed(0),
        }
    }
}

impl RandomSource for Source {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            let said = self.said.pop_front();
            *byte = said.unwrap_or_else(|| self.then.next_u64().to_le_bytes()[0]);
        }
    }
}

/// Plays a match of AI seats with `levels` in turn, from `situation` where
/// one is given (section 13.11), until it is decided or has `rounds` rounds.
pub fn play(
    layout: LayoutId,
    levels: [AiLevel; 2],
    settings: MatchSettings,
    source: Source,
    rounds: usize,
    situation: Option<Situation>,
) -> MatchFile {
    let config = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(source));
    if let Some(situation) = situation {
        session
            .start_next_match_from(situation)
            .expect("at the main menu");
    }
    session
        .start_ai_only_match_with(layout, levels, settings)
        .expect("the match starts");
    (0..100_000)
        .flat_map(|update| session.update(update * 1_000, Vec::new()).match_files)
        .find(|file| file.outcome != MatchOutcome::NotFinished || file.rounds.len() >= rounds)
        .expect("the match goes on")
}

/// The usage text of a run with arguments the program does not understand
/// (section 13.1): the status must be 2, nothing printed to standard
/// output, and the error stream must hold the usage text, which is returned
/// for the caller to look its own command up in.
pub fn usage_of(args: &[&str]) -> String {
    let output = harness(args);
    assert_eq!(output.status.code(), Some(2), "mech-harness {args:?}");
    assert!(output.stdout.is_empty(), "mech-harness {args:?}");
    let usage = String::from_utf8(output.stderr).expect("the usage is text");
    assert!(
        usage.starts_with("usage:"),
        "mech-harness {args:?}: {usage}"
    );
    usage
}

/// `verify FILE`: its status, standard output and error stream.
pub fn verify(path: &str) -> (Option<i32>, String, String) {
    let output = harness(&["verify", path]);
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("text"),
        String::from_utf8(output.stderr).expect("text"),
    )
}

/// The lines of `text` whose first word is `word`, each split into words.
pub fn lines_of<'a>(text: &'a str, word: &str) -> Vec<Vec<&'a str>> {
    text.lines()
        .map(|line| line.split(' ').collect::<Vec<_>>())
        .filter(|words| words.first() == Some(&word))
        .collect()
}

/// A path in the test folder, unique to `name`.
pub fn temp_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("harness-{name}"))
}

/// The path of `name` in the test folder, as text, with no file there: a
/// file an earlier run left is removed.
pub fn fresh_path(name: &str) -> String {
    let path = temp_path(name);
    let _ = std::fs::remove_file(&path);
    path.to_string_lossy().into_owned()
}

/// Writes `bytes` to a file of the test folder and returns its path.
pub fn write_temp(name: &str, bytes: &[u8]) -> String {
    let path = temp_path(name);
    std::fs::write(&path, bytes).expect("the test folder is writable");
    path.to_string_lossy().into_owned()
}

/// Writes the match file `file` to the test folder and returns its path.
pub fn write_match_file(name: &str, file: &MatchFile) -> String {
    write_temp(name, &encode_match_file(file))
}

/// Writes `report` as its JSON file and returns the path.
pub fn write_report(name: &str, report: &MismatchReport) -> String {
    write_temp(name, report_to_json(report).to_string().as_bytes())
}

/// A match of AI seats on `layout`, slot 0's level `medium` and slot 1's
/// `hard`, played by `mech-harness play` until it is decided or has
/// `rounds` rounds: the path of its file, and the file. `play` must work
/// and print nothing.
pub fn played_on(name: &str, layout: &str, seed: u64, rounds: u32) -> (String, MatchFile) {
    let out = fresh_path(name);
    let output = harness(&[
        "play",
        "--layout",
        layout,
        "--seed",
        &seed.to_string(),
        "--rounds",
        &rounds.to_string(),
        "--builder",
        "medium",
        "--builder",
        "hard",
        "--out",
        &out,
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.is_empty(),
        "play prints nothing when it works"
    );
    let bytes = std::fs::read(&out).expect("the match file was written");
    (out, decode_match_file(&bytes).expect("a match file"))
}

/// The point `dx` and `dy` in from the top-left corner of the deploy zone of
/// `slot` on `duel` (section 12.5).
pub fn in_zone(slot: u8, dx: i32, dy: i32) -> Vec2 {
    let corner = layout(LayoutId::Duel).seats[usize::from(slot)]
        .deploy_zone
        .min;
    Vec2 {
        x: corner.x + Fx::from_int(dx),
        y: corner.y + Fx::from_int(dy),
    }
}

/// A pack of `kind` for `slot` whose first unit has the counter `counter`.
pub fn pack(slot: u8, kind: UnitKind, counter: u32, centre: Vec2) -> PlannedPack {
    PlannedPack {
        kind: kind as u8,
        centre,
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
    }
}

/// Round 1 of `slot`: a Chaff pack near the middle line and a Sniper behind
/// it (200 gold).
pub fn round_1_plan(slot: u8) -> RoundPlan {
    let (chaff, sniper) = if slot == 0 { (380, 300) } else { (100, 180) };
    RoundPlan {
        packs: vec![
            pack(slot, UnitKind::Chaff, 1, in_zone(slot, chaff, 800)),
            pack(slot, UnitKind::Sniper, 19, in_zone(slot, sniper, 900)),
        ],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// Round 2 of `slot`: one more Sniper.
pub fn round_2_plan(slot: u8) -> RoundPlan {
    let dx = if slot == 0 { 300 } else { 180 };
    RoundPlan {
        packs: vec![pack(slot, UnitKind::Sniper, 20, in_zone(slot, dx, 700))],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// The nonce of `slot` in `round`.
pub fn nonce(slot: u8, round: u32) -> Nonce {
    Nonce([slot.wrapping_add(0x10).wrapping_add(round as u8); 32])
}

/// One revealed plan, as bytes.
pub fn file_plan_bytes(slot: u8, round: u32, plan: Vec<u8>) -> FilePlan {
    FilePlan {
        slot,
        nonce: nonce(slot, round),
        plan,
    }
}

/// One revealed plan.
pub fn file_plan(slot: u8, round: u32, plan: &RoundPlan) -> FilePlan {
    file_plan_bytes(slot, round, encode_round_plan(plan))
}

/// The seat of `slot` as a match file holds it when no player chose a
/// team, a colour or a name: its own team, the colour after its slot's
/// number, no name.
pub fn seat(slot: u8, kind: SeatKind, builder: AiLevel) -> FileSeat {
    FileSeat {
        slot,
        team: slot,
        kind,
        colour: slot + 1,
        builder,
        name: String::new(),
    }
}

/// The seats of a duel: slot 0 and slot 1, teams 0 and 1, both people.
pub fn people() -> Vec<FileSeat> {
    (0..2)
        .map(|slot| seat(slot, SeatKind::Person, AiLevel::Random))
        .collect()
}

/// A duel's match file with no walls and no draft/ban, holding `rounds`,
/// with `outcome` 0.
pub fn duel_file(rounds: Vec<FileRound>) -> MatchFile {
    MatchFile {
        game_version: VERSION.to_string(),
        match_id: MATCH,
        layout: 0,
        settings: MatchSettings {
            walls: 0,
            draft_ban: false,
            ..MatchSettings::online_start()
        },
        walls_in_use: 0,
        seats: people(),
        bans: Vec::new(),
        rounds,
        placings: Vec::new(),
        outcome: MatchOutcome::NotFinished,
        winner_team: NOBODY,
        reason: FileEndReason::None,
        out_slot: NOBODY,
        out_reason: OutReason::None,
        out_at_end: Vec::new(),
        started: 0,
        situation: None,
    }
}

/// The battle of `round` and `attempt` from `state`, with the nonces of
/// both players (R7.9, R8.14).
pub fn battle_of(state: &MatchState, round: u32, attempt: u8) -> BattleState {
    battle_with(state, round, attempt, &[nonce(0, round), nonce(1, round)])
}

/// The battle of `round` and `attempt` from `state` with `nonces`.
pub fn battle_with(state: &MatchState, round: u32, attempt: u8, nonces: &[Nonce]) -> BattleState {
    create_battle(state, round_seed(&MATCH, round, attempt, nonces))
}

pub fn digest_of(battle: &BattleState) -> StateDigest {
    let mut bytes = Vec::new();
    write_state_bytes(battle, &mut bytes);
    state_digest(&bytes)
}

/// A battle run to its end: the digests of R6.28 (tick, digest), the final
/// state and its round result.
pub struct Fought {
    pub digests: Vec<(u32, StateDigest)>,
    pub battle: BattleState,
    pub result: RoundResult,
}

impl Fought {
    pub fn final_tick(&self) -> u32 {
        self.battle.tick
    }

    pub fn final_digest(&self) -> StateDigest {
        digest_of(&self.battle)
    }

    /// The attempt of the file for this battle, with `status`.
    pub fn attempt(&self, attempt: u8, status: AttemptStatus) -> FileAttempt {
        FileAttempt {
            attempt,
            final_tick: self.final_tick(),
            digest: self.final_digest(),
            status,
            out: Vec::new(),
        }
    }

    /// The `digest ROUND ATTEMPT TICK HEX` lines of this battle.
    pub fn digest_lines(&self, round: u32, attempt: u8) -> String {
        self.digests
            .iter()
            .map(|(tick, digest)| {
                format!("digest {round} {attempt} {tick} {}\n", to_hex(&digest.0))
            })
            .collect()
    }

    /// The `result` line of this battle with the life points `lp`.
    pub fn result_line(&self, round: u32, attempt: u8, lp: &[i32]) -> String {
        let lp: Vec<String> = lp.iter().map(i32::to_string).collect();
        format!(
            "result {round} {attempt} {} {}\n",
            outcome_and_winner(&self.result),
            lp.join(" ")
        )
    }
}

/// The words of a result as `run` prints them: the outcome and the winning
/// team, or `-` for none (section 13.5).
pub fn outcome_and_winner(result: &RoundResult) -> String {
    let winner = result
        .winner_team
        .map_or_else(|| "-".to_string(), |team| team.0.to_string());
    format!("{} {winner}", result.outcome.name())
}

/// Runs `battle` to its end, taking the digests of R6.28: tick 0, after
/// every tick whose new count is a multiple of 30, and the final state, once
/// for a tick that is both.
pub fn fight(mut battle: BattleState) -> Fought {
    let mut frame = TickFrame::default();
    let mut digests = vec![(0, digest_of(&battle))];
    loop {
        let over = step(&mut battle, &mut frame) == BattleStatus::Over;
        if over || battle.tick.is_multiple_of(30) {
            digests.push((battle.tick, digest_of(&battle)));
        }
        if over {
            let result = round_result(&battle);
            return Fought {
                digests,
                battle,
                result,
            };
        }
    }
}

/// The match state of a duel with no walls after the build phase of round 1
/// with both of [`round_1_plan`] applied.
pub fn state_after_round_1_plans() -> MatchState {
    let mut state = sim::rules::new_match(LayoutId::Duel, sim::WallLayoutId::NONE);
    begin_round(&mut state);
    for slot in 0..2 {
        apply_plan(&mut state, Slot(slot), &round_1_plan(slot)).expect("the plan is valid");
    }
    state
}

/// The life points of every player in slot order.
pub fn life_points(state: &MatchState) -> Vec<i32> {
    state.players.iter().map(|player| player.lp).collect()
}

/// The lines of standard output, each with its line ending.
pub fn lines(text: &str) -> Vec<String> {
    text.split_inclusive('\n').map(str::to_string).collect()
}
