//! What the lobby and the match show: the view of section 5.1, made again
//! each frame from the flow's state (SPECS.md section 10).

use protocol::match_file::AttemptStatus;

use super::fight::Fight;
use super::game::{BanPhase, BuildPhase, Match, MatchPhase};
use super::lobby::Lobby;
use crate::view::{
    BanStage, BanView, BattleView, BuildStage, BuildView, Confirmation, EscapeOptions,
    GameOverView, LobbyView, MatchCheck, MatchView, PhaseView, PlanningPicture, PlayMode,
    PlayerView, ResultClock, ResultView,
};

impl Lobby {
    /// The Lobby state as its screen shows it (section 10.3).
    pub(super) fn view(&self) -> LobbyView<'_> {
        LobbyView {
            mode: self.mode,
            local_slot: self.local_slot,
            lobby: &self.state,
            start: self.start_blocked(),
        }
    }
}

impl Match {
    /// Every state from Ban to Game over as its screen shows it.
    pub(super) fn view(&self) -> MatchView<'_> {
        MatchView {
            mode: self.mode,
            match_id: self.match_id,
            local_slot: self.local_slot,
            players: self
                .players
                .iter()
                .map(|player| PlayerView {
                    slot: player.slot,
                    team: player.team,
                    kind: player.kind,
                    name: &player.name,
                    colour: player.colour,
                    speed: player.speed,
                    wants_rematch: player.wants_rematch,
                    shares: player.shares,
                    gone: player.gone.is_some(),
                    points: player.points,
                    went_out: player.went_out,
                })
                .collect(),
            state: &self.state,
            phase: self.phase_view(),
            escape: self.escape_options(),
            paused: self.paused,
            last_digest: self.last_digest,
            last_round: self.last_check,
            match_check: self.match_check(),
            round_robin: self.round_robin_view().map(Box::new),
        }
    }

    /// Section 13.7: how the match so far was confirmed: "verified while
    /// every finished round was; otherwise not verified if the last attempt
    /// of some round was not verified, and not confirmed if none was but one
    /// was not confirmed". Its digest is that of the last finished round.
    fn match_check(&self) -> Option<MatchCheck> {
        let last = self.last_check?;
        // While a round is replayed its summary reads "not finished" again,
        // so the status of the attempt that just finished counts too.
        let rounds = self.summaries.iter().map(|round| round.status);
        Some(MatchCheck {
            status: match_status(rounds.chain([last.status])),
            digest: last.digest,
        })
    }

    /// The phase the match is in, with what its screen shows.
    fn phase_view(&self) -> PhaseView<'_> {
        match &self.phase {
            MatchPhase::Ban(ban) => PhaseView::Ban(self.ban_view(ban)),
            MatchPhase::Build(build) => PhaseView::Build(self.build_view(build)),
            MatchPhase::Fight(fight) => self.fight_view(fight),
            MatchPhase::GameOver(end) => PhaseView::GameOver(GameOverView {
                end: *end,
                rounds: &self.summaries,
                statistics: &self.statistics,
                rematch_available: self.rematch_available(),
                placings: &self.placings,
            }),
        }
    }

    /// The Ban state (section 10.4).
    pub(super) fn ban_view<'a>(&self, ban: &'a BanPhase) -> BanView<'a> {
        let stage = match &ban.shown {
            Some(shown) => BanStage::Revealed(&shown.bans),
            None if ban.exchange.has_committed(self.local_slot) => BanStage::Confirmed,
            None => BanStage::Choosing,
        };
        BanView {
            // The ban phase always has its timer (section 4.2).
            timer_left_ms: ban.exchange.timer_left_ms,
            picks: &ban.picks,
            stage,
        }
    }

    /// The Build and Reveal states (section 10.5).
    pub(super) fn build_view<'a>(&self, build: &'a BuildPhase) -> BuildView<'a> {
        let exchange = &build.exchange;
        let stage = if exchange.revealing {
            BuildStage::WaitingForPlans
        } else if exchange.has_committed(self.local_slot) {
            BuildStage::LockedIn
        } else {
            BuildStage::Planning
        };
        BuildView {
            round: exchange.round,
            // Section 4.1, Reveal: no timer runs; against the AI the build
            // phase has none at all (section 4.3).
            timer_left_ms: exchange.timer_left_ms.filter(|_| !exchange.revealing),
            stage,
            plan: build.draft.plan(),
            skip_clicked: build.draft.shown().skip_clicked,
            own_sold: build.draft.shown().own_sold,
            can_undo: stage == BuildStage::Planning && build.draft.can_undo(),
            sells_left: build.draft.sells_left(&self.state),
            moves_left: build.draft.moves_left(&self.state),
            planning: Some(self.planning_kept(build)),
        }
    }

    /// The planning picture the build phase keeps. A debug build works it
    /// out again and compares: whatever changed the match state, the pairs
    /// or the draft has then called [`Match::picture_planning`].
    fn planning_kept<'a>(&self, build: &'a BuildPhase) -> &'a PlanningPicture {
        debug_assert_eq!(
            *build.planning,
            self.planning_of(build.draft.plan()),
            "the planning picture is older than the match state or the draft"
        );
        &build.planning
    }

    /// The Battle state, or the Result state once the battle is over
    /// (sections 10.6 and 10.7).
    pub(super) fn fight_view<'a>(&self, fight: &'a Fight) -> PhaseView<'a> {
        let speed_in_use = self.speed_in_use();
        // In a round robin, the board in view (section 16.8).
        let (battle, previous_positions) = fight.in_view();
        let Some(ended) = &fight.ended else {
            return PhaseView::Battle(BattleView {
                round: fight.round,
                attempt: fight.attempt,
                battle,
                previous_positions,
                tick_fraction: fight.pacer.tick_fraction(u32::from(speed_in_use.number())),
                speed_in_use,
            });
        };
        let confirmation = if self.mode == PlayMode::AgainstAi {
            // Section 4.3: against the AI "there is nobody to compare
            // with".
            Confirmation::ComputedLocally
        } else {
            confirmation_of(ended.status)
        };
        let clock = if ended.status.is_none() {
            ResultClock::NotStarted
        } else if ended.done {
            ResultClock::WaitingForHost
        } else {
            ResultClock::Running {
                left_ms: ended.left_ms,
            }
        };
        // Section 10.7: the chart "is not shown when the round is not
        // verified or not confirmed, because those statistics are
        // discarded".
        let damage = match ended.status {
            Some(AttemptStatus::NotVerified | AttemptStatus::NotConfirmed) => None,
            _ => Some(ended.damage.as_slice()),
        };
        PhaseView::Result(ResultView {
            round: fight.round,
            attempt: fight.attempt,
            battle,
            result: &ended.result,
            lp: &ended.lp,
            points: ended.points.as_deref(),
            confirmation,
            damage,
            spent: &fight.spent,
            clock,
        })
    }

    /// What the escape menu offers (section 10.10, R7.21). On Game over the
    /// menu is closed, and nothing is left to lose.
    fn escape_options(&self) -> EscapeOptions {
        if self.is_over() {
            return EscapeOptions {
                surrender: Ok(()),
                leaving_forfeits: false,
            };
        }
        // "Leave the match?" only "when leaving no longer costs the match
        // (the other player is gone, or the round on the Result screen
        // already settled it)"; and a match with no person in it has nobody
        // to lose it.
        let settled = self.decided.is_some() || self.not_verified_again();
        EscapeOptions {
            surrender: self.surrender_blocked().map_or(Ok(()), Err),
            leaving_forfeits: self.local_is_person() && !settled && !self.others_are_gone(),
        }
    }
}

/// Section 13.7, the overlay's match line, from the status of each attempt
/// that finished: "verified while every finished round was; otherwise not
/// verified if the last attempt of some round was not verified, and not
/// confirmed if none was but one was not confirmed".
pub(crate) fn match_status(statuses: impl IntoIterator<Item = AttemptStatus>) -> AttemptStatus {
    let mut status = AttemptStatus::Verified;
    for held in statuses {
        match held {
            AttemptStatus::NotVerified => return AttemptStatus::NotVerified,
            AttemptStatus::NotConfirmed => status = AttemptStatus::NotConfirmed,
            AttemptStatus::Verified | AttemptStatus::NotFinished => {}
        }
    }
    status
}

/// Section 10.7: the Result screen's status line for the status a round
/// has where results are compared: checking until it has one.
pub(crate) fn confirmation_of(status: Option<AttemptStatus>) -> Confirmation {
    match status {
        None | Some(AttemptStatus::NotFinished) => Confirmation::Checking,
        Some(AttemptStatus::Verified) => Confirmation::Verified,
        Some(AttemptStatus::NotVerified) => Confirmation::NotVerified,
        Some(AttemptStatus::NotConfirmed) => Confirmation::NotConfirmed,
    }
}
