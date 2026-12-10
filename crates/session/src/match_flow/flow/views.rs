//! What the lobby and the match show: the view of section 5.1, made again
//! each frame from the flow's state (SPECS.md section 10).

use protocol::match_file::AttemptStatus;

use super::fight::Fight;
use super::game::{BanPhase, BuildPhase, Match, MatchPhase};
use super::lobby::Lobby;
use crate::view::{
    BanStage, BanView, BattleView, BuildStage, BuildView, Confirmation, EscapeOptions,
    GameOverView, LobbyView, MatchView, PhaseView, PlayMode, PlayerView, ResultClock, ResultView,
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
                    gone: player.gone.is_some(),
                })
                .collect(),
            state: &self.state,
            phase: self.phase_view(),
            escape: self.escape_options(),
            paused: self.paused,
            last_digest: self.last_digest,
        }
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
                match_code: self.match_code,
                rematch_available: self.rematch_available(),
            }),
        }
    }

    /// The Ban state (section 10.4).
    fn ban_view<'a>(&self, ban: &'a BanPhase) -> BanView<'a> {
        let stage = match &ban.shown {
            Some(shown) => BanStage::Revealed(&shown.bans),
            None if ban.exchange.has_committed(self.local_slot) => BanStage::Confirmed,
            None => BanStage::Choosing,
        };
        BanView {
            timer_left_ms: ban.exchange.timer_left_ms,
            picks: &ban.picks,
            stage,
        }
    }

    /// The Build and Reveal states (section 10.5).
    fn build_view<'a>(&self, build: &'a BuildPhase) -> BuildView<'a> {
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
            // Section 4.1, Reveal: no timer runs.
            timer_left_ms: (!exchange.revealing).then_some(exchange.timer_left_ms),
            stage,
            plan: build.draft.plan(),
            can_undo: stage == BuildStage::Planning && build.draft.can_undo(),
        }
    }

    /// The Battle state, or the Result state once the battle is over
    /// (sections 10.6 and 10.7).
    fn fight_view<'a>(&self, fight: &'a Fight) -> PhaseView<'a> {
        let speed_in_use = self.speed_in_use();
        let Some(ended) = &fight.ended else {
            return PhaseView::Battle(BattleView {
                round: fight.round,
                attempt: fight.attempt,
                battle: &fight.battle,
                previous_positions: &fight.previous,
                tick_fraction: fight.pacer.tick_fraction(u32::from(speed_in_use.number())),
                speed_in_use,
            });
        };
        let confirmation = match ended.status {
            // Section 4.3: against the AI "there is nobody to compare
            // with".
            _ if self.mode == PlayMode::AgainstAi => Confirmation::ComputedLocally,
            None | Some(AttemptStatus::NotFinished) => Confirmation::Checking,
            Some(AttemptStatus::Verified) => Confirmation::Verified,
            Some(AttemptStatus::NotVerified) => Confirmation::NotVerified,
            Some(AttemptStatus::NotConfirmed) => Confirmation::NotConfirmed,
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
        PhaseView::Result(ResultView {
            round: fight.round,
            attempt: fight.attempt,
            battle: &fight.battle,
            result: &ended.result,
            lp: &ended.lp,
            confirmation,
            digest: ended.digest,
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

    /// Section 7.6: whether the Result screen shows a round that was not
    /// verified on attempt 1, which settles the match with no winner.
    fn not_verified_again(&self) -> bool {
        matches!(
            &self.phase,
            MatchPhase::Fight(fight)
                if fight.attempt > 0
                    && fight
                        .ended
                        .as_ref()
                        .is_some_and(|ended| ended.status == Some(AttemptStatus::NotVerified))
        )
    }
}
