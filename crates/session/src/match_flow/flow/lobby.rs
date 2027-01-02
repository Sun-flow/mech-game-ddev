//! The Lobby state (SPECS.md sections 4.1, 4.3, 7.3 and 10.3).

use protocol::message::{
    self as wire, AiLevel, LobbyState, MAX_COLOUR, MatchSettings, Seat, SeatKind, WALLS_OFF,
    WALLS_RANDOM,
};
use protocol::{MatchId, Message};
use sim::{LayoutId, Slot, WallLayoutId};

use super::Ctx;
use super::game::paces;
use crate::command::{Command, Refusal, RememberedSettings, StartBlocked};
use crate::constants::clean_name;
use crate::view::PlayMode;

/// Section 16.4: the made-up names of AI seats: a seat the host adds "takes
/// the first name of this list that no seat of the lobby holds". The name
/// travels in `Lobby`, so it is the host's session that gives it.
pub(super) const AI_NAMES: [&str; 10] = [
    "Anvil", "Bastion", "Cinder", "Dynamo", "Ember", "Flint", "Gauntlet", "Harrier", "Ironclad",
    "Javelin",
];

/// A lobby on one client.
#[derive(Debug)]
pub(super) struct Lobby {
    /// Online, or against the AI.
    pub(super) mode: PlayMode,
    /// The local player's slot. Slot 0 is the host.
    pub(super) local_slot: Slot,
    /// The lobby as it stands; on a joiner, the host's values.
    pub(super) state: LobbyState,
    /// On a joiner: the match ID of the host's `Start`, until the first
    /// `Phase` that follows it "at once" arrives and the match begins.
    pub(super) starting: Option<MatchId>,
    /// Section 12.11 (A142): the settings each mode starts from when the
    /// owner of the lobby chooses it, in the order of
    /// [`RememberedSettings::index`], as the settings file remembers them.
    pub(super) remembered: [Option<MatchSettings>; 3],
    /// R19.2: the level a seat starts at when an AI is put in it: "the
    /// level the host last gave an AI seat", Easy, Medium or Hard.
    pub(super) ai_level: AiLevel,
}

/// R19.1: whether a lobby offers `level`: Easy, Medium and Hard. "The
/// random builder stays, for tests and the harness only: no lobby offers
/// it."
fn offered(level: AiLevel) -> bool {
    matches!(level, AiLevel::Easy | AiLevel::Medium | AiLevel::Hard)
}

/// R19.2: the level new AI seats start at, from the remembered one: "it
/// starts at Medium", which also stands in for a level no lobby offers.
fn starting_level(remembered: AiLevel) -> AiLevel {
    if offered(remembered) {
        remembered
    } else {
        AiLevel::Medium
    }
}

/// What a command of the lobby leaves the session in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum LobbyStep {
    /// The lobby stays open.
    Stay,
    /// The player left: the main menu.
    Leave,
    /// The host starts the match.
    Start,
}

/// R7.6: the name of a player of an online lobby as the host seats it: the
/// display name, and for an empty one "Player" and the slot number plus 1.
fn name_in_seat(name: &str, slot: u8) -> String {
    let name = clean_name(name);
    if name.is_empty() {
        format!("Player {}", u32::from(slot) + 1)
    } else {
        name
    }
}

/// R16.1: whether a lobby on the layout numbered `layout` can hold the
/// `walls` setting: "0 (off), a wall layout the chosen layout allows, or 6
/// (random)".
fn walls_setting_allowed(layout: u8, walls: u8) -> bool {
    walls == WALLS_OFF
        || walls == WALLS_RANDOM
        || LayoutId::from_number(layout)
            .is_some_and(|layout| sim::data::layout(layout).allows_walls(WallLayoutId(walls)))
}

/// Section 12.11 (A142): the settings `remembered` holds for `layout`, if
/// it holds any and they are all valid; `remembered` is in the order of
/// [`RememberedSettings::index`].
fn remembered_for(
    layout: LayoutId,
    remembered: &[Option<MatchSettings>; 3],
) -> Option<MatchSettings> {
    RememberedSettings::index(layout)
        .and_then(|index| remembered.get(index).copied().flatten())
        .filter(|settings| settings.is_valid())
}

/// How many seats a lobby on `layout` has: one per seat of the layout
/// (section 16.5).
fn seat_count(layout: LayoutId) -> u8 {
    u8::try_from(sim::data::layout(layout).seats.len()).unwrap_or(u8::MAX)
}

/// Section 4.4: the settings a lobby on `layout` opens with: the ones
/// `remembered` holds for it, or `start`. A remembered walls setting the
/// layout does not allow is off (R16.1); remembered settings that are not
/// all valid are not used.
fn opening_settings(
    layout: LayoutId,
    remembered: &[Option<MatchSettings>; 3],
    start: MatchSettings,
) -> MatchSettings {
    let Some(mut settings) = remembered_for(layout, remembered) else {
        return start;
    };
    if !walls_setting_allowed(layout as u8, settings.walls) {
        settings.walls = WALLS_OFF;
    }
    settings
}

/// Section 7.2: a seat nobody sits in has no name and colour 0.
fn empty(slot: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Empty,
        level: AiLevel::Random,
        name: String::new(),
        colour: 0,
        ready: false,
        shares: false,
    }
}

/// The seat of a person who just sat down in `slot`, under `name` and with
/// the team entry `colour`: not ready yet. `shares` is what their game said
/// of Share matches (R22.12).
fn person(slot: u8, name: String, colour: u8, shares: bool) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Person,
        level: AiLevel::Random,
        name,
        colour,
        ready: false,
        shares,
    }
}

/// The seat `slot` with an AI in it, under `name` and with the team entry
/// `colour`: "an AI's seat reads READY whatever happens" (section 10.3).
/// It plays at `level` (R19.2).
fn ai(slot: u8, name: &str, colour: u8, level: AiLevel) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Ai,
        level,
        name: name.to_string(),
        colour,
        ready: true,
        shares: false,
    }
}

impl Lobby {
    /// Section 4.3: the lobby of "Play against the AI": the local player in
    /// seat 0 under `name`, the AI in the second seat, always ready, with a
    /// made-up name (section 16.4, A136), at the level the player last gave
    /// an AI seat (R19.2).
    ///
    /// Its match settings are the duel's that `remembered` holds, or those
    /// section 4.4 starts a lobby against the AI at. The player's seat holds
    /// `shares`, their choice on Share matches; "there is nobody to tell"
    /// (R22.12).
    pub(super) fn against_ai(name: &str, remembered: &RememberedSettings, shares: bool) -> Lobby {
        let mut lobby = Lobby {
            mode: PlayMode::AgainstAi,
            local_slot: Slot(0),
            state: LobbyState {
                layout: LayoutId::Duel as u8,
                settings: opening_settings(
                    LayoutId::Duel,
                    &remembered.against_ai,
                    MatchSettings::against_ai_start(),
                ),
                seats: vec![person(0, clean_name(name), 1, shares), empty(1)],
            },
            starting: None,
            remembered: remembered.against_ai,
            ai_level: starting_level(remembered.ai_level),
        };
        lobby.seat_ai_opponents();
        lobby
    }

    /// Sections 13.5 and 16.9: the lobby a match of AI seats starts from:
    /// every seat of `layout` an AI, walls random, no draft/ban. "The seats
    /// with an even slot use A and those with an odd slot B", which are
    /// `levels[0]` and `levels[1]`.
    ///
    /// This is the one lobby that can hold an AI seat of the random builder,
    /// level 0 (R19.1: "for tests and the harness only"). `Lobby` and
    /// `Start` on the wire refuse such a seat (R19.3), so the lobby is made
    /// only in a session with no network, where what it says is never
    /// encoded ([`super::start_ai_only_match`]); the match file is where
    /// level 0 is written (section 13.3). No command of a lobby gives a
    /// seat level 0.
    pub(super) fn of_ai_seats(
        layout: LayoutId,
        levels: [AiLevel; 2],
        settings: MatchSettings,
    ) -> Lobby {
        let seat = |slot: u8| Seat {
            slot,
            kind: SeatKind::Ai,
            level: levels[usize::from(slot % 2)],
            name: String::new(),
            colour: slot.saturating_add(1),
            ready: true,
            shares: false,
        };
        Lobby {
            mode: PlayMode::AgainstAi,
            local_slot: Slot(0),
            state: LobbyState {
                layout: layout as u8,
                settings: MatchSettings {
                    draft_ban: false,
                    ..settings
                },
                seats: (0..seat_count(layout)).map(seat).collect(),
            },
            starting: None,
            remembered: [None; 3],
            ai_level: AiLevel::Medium,
        }
    }

    /// Section 7.3, Hosting: the lobby of an online session this client
    /// hosts on `layout`: "the host in seat 0" under `name`, and every other
    /// seat of the layout empty. The match settings are those `remembered`
    /// holds for the layout, or those section 4.4 starts an online lobby
    /// at.
    /// A host who emptied the name field "is shown to others as "Player" and
    /// their seat number" (section 10.2), as a joiner is (R7.6). "The host's
    /// own seat holds the host's" choice on Share matches, `shares` (R22.12).
    pub(super) fn hosted(
        name: &str,
        layout: LayoutId,
        remembered: &RememberedSettings,
        shares: bool,
    ) -> Lobby {
        let mut seats = vec![person(0, name_in_seat(name, 0), 1, shares)];
        seats.extend((1..seat_count(layout)).map(empty));
        Lobby {
            mode: PlayMode::Online,
            local_slot: Slot(0),
            state: LobbyState {
                layout: layout as u8,
                settings: opening_settings(
                    layout,
                    &remembered.online,
                    MatchSettings::online_start(),
                ),
                seats,
            },
            starting: None,
            remembered: remembered.online,
            ai_level: starting_level(remembered.ai_level),
        }
    }

    /// R7.6: the host seats a player who said `Hello`: "the lowest empty
    /// slot and the lowest free colour entry", then `Lobby`. "The name is
    /// trimmed and stripped of control characters ...; an empty name becomes
    /// "Player" and the slot number plus 1." The seat takes the `shares` of
    /// the `Hello` (R22.12). `None` when no seat is empty, or when this is
    /// not a lobby this client hosts.
    pub(super) fn seat_joiner(
        &mut self,
        ctx: &mut Ctx<'_>,
        name: &str,
        shares: bool,
    ) -> Option<Slot> {
        if !self.hosts_online() {
            return None;
        }
        let colour = self.lowest_free_colour()?;
        let seat = self
            .state
            .seats
            .iter_mut()
            .filter(|seat| seat.kind == SeatKind::Empty)
            .min_by_key(|seat| seat.slot)?;
        let slot = Slot(seat.slot);
        *seat = person(slot.0, name_in_seat(name, slot.0), colour, shares);
        self.say_lobby(ctx);
        Some(slot)
    }

    /// R7.6: "the lowest free colour entry": the lowest team entry no seat
    /// holds.
    fn lowest_free_colour(&self) -> Option<u8> {
        (1..=MAX_COLOUR).find(|entry| {
            !self
                .state
                .seats
                .iter()
                .any(|seat| seat.kind != SeatKind::Empty && seat.colour == *entry)
        })
    }

    /// Section 16.4: "the first name of this list that no seat of the lobby
    /// holds".
    fn free_ai_name(&self) -> Option<&'static str> {
        AI_NAMES
            .iter()
            .copied()
            .find(|name| !self.state.seats.iter().any(|seat| seat.name == *name))
    }

    /// R16.9: whether the local player may put AIs in seats and take them
    /// out: "in an online lobby of any layout the host can". "A match
    /// against the AI with no network keeps section 4.3 as written."
    fn hosts_online(&self) -> bool {
        self.mode == PlayMode::Online && self.local_slot == Slot(0)
    }

    /// R16.9: the host puts an AI in the empty seat `slot`. Section 16.4:
    /// it takes "the first name of this list that no seat of the lobby
    /// holds"; like a joiner it takes the lowest free colour entry (R7.6);
    /// an AI's seat reads READY whatever happens (section 10.3). It "starts
    /// at the level the host last gave an AI seat" (R19.2). The new `Lobby`
    /// says it.
    ///
    /// The other seats' ready flags stay: the spec clears them for a change
    /// of a setting or of the layout (sections 7.3 and 16.5), and names
    /// neither here.
    fn add_ai(&mut self, ctx: &mut Ctx<'_>, slot: Slot) -> Result<(), Refusal> {
        if !self.hosts_online() {
            return Err(Refusal::NotNow);
        }
        let name = self.free_ai_name().ok_or(Refusal::NotNow)?;
        let colour = self.lowest_free_colour().ok_or(Refusal::NotNow)?;
        let seat = self
            .state
            .seats
            .iter_mut()
            .find(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Empty)
            .ok_or(Refusal::NotNow)?;
        *seat = ai(slot.0, name, colour, self.ai_level);
        self.say_lobby(ctx);
        Ok(())
    }

    /// R19.2: the owner of the lobby gives the AI in the seat `slot` the
    /// level `level`, one of Easy, Medium and Hard, and the new `Lobby`
    /// says it. A seat an AI is put in later starts at it. Nobody's ready
    /// changes: the level is no match setting (section 4.4), and adding or
    /// removing an AI clears none either (R16.9).
    fn set_ai_level(
        &mut self,
        ctx: &mut Ctx<'_>,
        slot: Slot,
        level: AiLevel,
    ) -> Result<(), Refusal> {
        if !self.paces() || !offered(level) {
            return Err(Refusal::NotNow);
        }
        let seat = self
            .state
            .seats
            .iter_mut()
            .find(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Ai)
            .ok_or(Refusal::NotNow)?;
        self.ai_level = level;
        if seat.level != level {
            seat.level = level;
            self.say_lobby(ctx);
        }
        Ok(())
    }

    /// R16.9: the host takes the AI out of the seat `slot`, which is empty
    /// again, and the new `Lobby` says it.
    fn remove_ai(&mut self, ctx: &mut Ctx<'_>, slot: Slot) -> Result<(), Refusal> {
        if !self.hosts_online() {
            return Err(Refusal::NotNow);
        }
        let seat = self
            .state
            .seats
            .iter_mut()
            .find(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Ai)
            .ok_or(Refusal::NotNow)?;
        *seat = empty(slot.0);
        self.say_lobby(ctx);
        Ok(())
    }

    /// Section 16.5: the owner of the lobby chooses `layout`: "the host
    /// changes `layout` like any setting, which clears every `ready`", and
    /// the new `Lobby` says it. The lobby then has one seat per seat of the
    /// layout: a seat the layout adds is empty, and "its AI seats beyond
    /// its seat count are removed". A person keeps their seat: a layout
    /// that has no seat for one of them cannot be chosen
    /// ([`crate::view::LobbyView::can_choose_layout`]). A `walls` setting
    /// the layout does not allow becomes off (R16.1). Against the AI with
    /// no network "every seat but the player's is then an AI again"
    /// (section 16.4). Choosing the layout the lobby already has changes
    /// nothing.
    fn set_layout(&mut self, ctx: &mut Ctx<'_>, layout: LayoutId) -> Result<(), Refusal> {
        if !self.view().can_choose_layout(layout) {
            return Err(Refusal::NotNow);
        }
        if self.state.layout == layout as u8 {
            return Ok(());
        }
        // Section 12.11: the mode chosen starts from its remembered
        // settings, where there are any; otherwise the lobby keeps its own.
        if let Some(settings) = remembered_for(layout, &self.remembered) {
            self.state.settings = settings;
        }
        self.state.layout = layout as u8;
        let mut held = std::mem::take(&mut self.state.seats);
        self.state.seats = (0..seat_count(layout))
            .map(
                |slot| match held.iter().position(|seat| seat.slot == slot) {
                    Some(index) => held.swap_remove(index),
                    None => empty(slot),
                },
            )
            .collect();
        if self.mode == PlayMode::AgainstAi {
            self.seat_ai_opponents();
        }
        if !walls_setting_allowed(self.state.layout, self.state.settings.walls) {
            self.state.settings.walls = WALLS_OFF;
        }
        self.clear_ready();
        self.say_lobby(ctx);
        Ok(())
    }

    /// Section 16.4, against the AI with no network: every seat but the
    /// player's holds an AI. The AIs, a duel's included, take the made-up
    /// names "the same way, in slot order": each the first name of the list
    /// that no seat holds (A136). Each takes the lowest free colour entry,
    /// in slot order. A seat that held an AI keeps its level, and any other
    /// starts at the level the player last gave an AI seat (R19.2).
    fn seat_ai_opponents(&mut self) {
        let local = self.local_slot.0;
        let mut held = Vec::new();
        for seat in &mut self.state.seats {
            if seat.slot != local {
                if seat.kind == SeatKind::Ai && offered(seat.level) {
                    held.push((seat.slot, seat.level));
                }
                *seat = empty(seat.slot);
            }
        }
        for index in 0..self.state.seats.len() {
            let is_empty = |seat: &Seat| seat.kind == SeatKind::Empty;
            if !self.state.seats.get(index).is_some_and(is_empty) {
                continue;
            }
            let Some(colour) = self.lowest_free_colour() else {
                return;
            };
            let name = self.free_ai_name().unwrap_or_default();
            if let Some(seat) = self.state.seats.get_mut(index) {
                let level = held
                    .iter()
                    .find(|(slot, _)| *slot == seat.slot)
                    .map_or(self.ai_level, |(_, level)| *level);
                *seat = ai(seat.slot, name, colour, level);
            }
        }
    }

    /// "Changing a setting clears every `ready`" (section 7.3). An AI's
    /// seat reads READY whatever happens (section 10.3).
    fn clear_ready(&mut self) {
        for seat in &mut self.state.seats {
            seat.ready = seat.kind == SeatKind::Ai;
        }
    }

    /// The lobby of a joiner in `local_slot`, as the host said it stands:
    /// the one a joiner opens "on Welcome" (section 7.3), and the one the
    /// host's `Lobby` brings a joiner back to after a rematch (R7.16). A
    /// joiner owns no lobby, so it holds no remembered settings.
    pub(super) fn joined(local_slot: Slot, state: LobbyState) -> Lobby {
        Lobby {
            mode: PlayMode::Online,
            local_slot,
            state,
            starting: None,
            remembered: [None; 3],
            ai_level: AiLevel::Medium,
        }
    }

    /// The lobby a rematch returns to (R7.16): "the same seats, colours and
    /// settings and every ready cleared". The AI's seat reads READY whatever
    /// happens (section 10.3), and "a rematch keeps each seat's level"
    /// (R19.2).
    pub(super) fn after_rematch(
        mode: PlayMode,
        local_slot: Slot,
        state: LobbyState,
        remembered: &RememberedSettings,
    ) -> Lobby {
        let mut lobby = Lobby {
            mode,
            local_slot,
            state,
            starting: None,
            remembered: match mode {
                PlayMode::AgainstAi => remembered.against_ai,
                PlayMode::Online => remembered.online,
                PlayMode::Replay | PlayMode::Sandbox => [None; 3],
            },
            ai_level: starting_level(remembered.ai_level),
        };
        lobby.clear_ready();
        lobby
    }

    /// Whether this client owns the lobby (section 7.3).
    pub(super) fn paces(&self) -> bool {
        paces(self.mode, self.local_slot)
    }

    /// Section 10.3: whether Start is possible, or why not.
    pub(super) fn start_blocked(&self) -> Result<(), StartBlocked> {
        let seats = &self.state.seats;
        let seats_of_layout = LayoutId::from_number(self.state.layout)
            .map_or(0, |layout| sim::data::layout(layout).seats.len());
        if seats.len() < seats_of_layout || seats.iter().any(|seat| seat.kind == SeatKind::Empty) {
            return Err(StartBlocked::SeatsNotFilled);
        }
        if seats.iter().any(|seat| !seat.ready) {
            return Err(StartBlocked::NotAllReady);
        }
        Ok(())
    }

    /// "Sends Lobby after every change" (section 7.3): the owner of the
    /// lobby says how it stands now.
    pub(super) fn say_lobby(&self, ctx: &mut Ctx<'_>) {
        ctx.outgoing.push(Message::Lobby(wire::Lobby {
            from: self.local_slot.0,
            lobby: self.state.clone(),
        }));
    }

    /// Why the player in `slot` cannot pick the team entry `colour`, if so:
    /// it is not one of the entries, or "another seat holds it".
    fn colour_refused(&self, slot: Slot, colour: u8) -> Option<Refusal> {
        if !(1..=MAX_COLOUR).contains(&colour) {
            return Some(Refusal::NotNow);
        }
        let taken = self.state.seats.iter().any(|seat| {
            seat.slot != slot.0 && seat.kind != SeatKind::Empty && seat.colour == colour
        });
        taken.then_some(Refusal::ColourTaken)
    }

    /// The owner of the lobby applies a seat's choice of team entry, "only
    /// an entry no other seat holds", and says the lobby if it changed.
    pub(super) fn set_colour(
        &mut self,
        ctx: &mut Ctx<'_>,
        slot: Slot,
        colour: u8,
    ) -> Result<(), Refusal> {
        if let Some(refusal) = self.colour_refused(slot, colour) {
            return Err(refusal);
        }
        let Some(seat) = self.person_seat_mut(slot) else {
            return Err(Refusal::NotNow);
        };
        if seat.colour != colour {
            seat.colour = colour;
            self.say_lobby(ctx);
        }
        Ok(())
    }

    /// The owner of the lobby applies a seat's ready flag, and says the
    /// lobby if it changed.
    pub(super) fn set_ready(&mut self, ctx: &mut Ctx<'_>, slot: Slot, ready: bool) {
        let Some(seat) = self.person_seat_mut(slot) else {
            return;
        };
        if seat.ready != ready {
            seat.ready = ready;
            self.say_lobby(ctx);
        }
    }

    /// Section 7.3 (A190): the owner of the lobby gives a seat its new name,
    /// cleaned as a joiner's is (R7.6), and says the lobby if it changed.
    /// Nobody's ready changes. Against the AI an empty name stays empty,
    /// as it does when that lobby opens: the interface shows it as "Player"
    /// and the seat's number.
    pub(super) fn set_name(&mut self, ctx: &mut Ctx<'_>, slot: Slot, name: &str) {
        let name = if self.mode == PlayMode::Online {
            name_in_seat(name, slot.0)
        } else {
            clean_name(name)
        };
        let Some(seat) = self.person_seat_mut(slot) else {
            return;
        };
        if seat.name != name {
            seat.name = name;
            self.say_lobby(ctx);
        }
    }

    /// R22.12: the owner of the lobby gives a seat its player's choice on
    /// Share matches, and says the lobby if it changed. Nobody's ready
    /// changes.
    pub(super) fn set_shares(&mut self, ctx: &mut Ctx<'_>, slot: Slot, shares: bool) {
        let Some(seat) = self.person_seat_mut(slot) else {
            return;
        };
        if seat.shares != shares {
            seat.shares = shares;
            self.say_lobby(ctx);
        }
    }

    /// R22.12: the local player's choice on Share matches is now `shares`.
    /// The owner of the lobby changes its own seat, "with no message"; a
    /// joiner says `SetShare`, and its seat changes when the host's `Lobby`
    /// comes back. A joiner says every change, whatever its seat holds: a
    /// choice made twice before the host answered would otherwise stay as
    /// the first.
    pub(super) fn local_shares(&mut self, ctx: &mut Ctx<'_>, shares: bool) {
        let local = self.local_slot;
        if self.paces() {
            self.set_shares(ctx, local, shares);
        } else if self.local_seat_shares().is_some() {
            ctx.outgoing.push(Message::SetShare(wire::SetShare {
                from: local.0,
                shares,
            }));
        }
    }

    /// What the local player's seat holds of Share matches, if a person
    /// sits in it.
    pub(super) fn local_seat_shares(&self) -> Option<bool> {
        let local = self.local_slot.0;
        self.state
            .seats
            .iter()
            .find(|seat| seat.slot == local && seat.kind == SeatKind::Person)
            .map(|seat| seat.shares)
    }

    /// The seat in `slot`, if a person sits in it.
    fn person_seat_mut(&mut self, slot: Slot) -> Option<&mut Seat> {
        self.state
            .seats
            .iter_mut()
            .find(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Person)
    }

    /// Section 7.6: a player is gone from the host's lobby: "the seat is
    /// emptied", and the new `Lobby` says it.
    pub(super) fn empty_seat(&mut self, ctx: &mut Ctx<'_>, slot: Slot) {
        let Some(seat) = self.person_seat_mut(slot) else {
            return;
        };
        *seat = empty(slot.0);
        self.say_lobby(ctx);
    }

    /// Carries out one command of the local player in the lobby, or refuses
    /// it (section 10.3).
    ///
    /// The owner of the lobby applies its own choices at once. A joiner's
    /// colour, ready and name go to the host as `SetColour`, `SetReady` and
    /// `SetName` and
    /// take effect when the host's `Lobby` comes back.
    pub(super) fn command(
        &mut self,
        ctx: &mut Ctx<'_>,
        command: Command,
    ) -> Result<LobbyStep, Refusal> {
        let local = self.local_slot;
        match command {
            Command::SetColour(colour) => {
                if self.paces() {
                    self.set_colour(ctx, local, colour)?;
                } else if let Some(refusal) = self.colour_refused(local, colour) {
                    return Err(refusal);
                } else {
                    ctx.outgoing.push(Message::SetColour(wire::SetColour {
                        from: local.0,
                        colour,
                    }));
                }
            }
            Command::SetReady(ready) => {
                if self.paces() {
                    self.set_ready(ctx, local, ready);
                } else {
                    ctx.outgoing.push(Message::SetReady(wire::SetReady {
                        from: local.0,
                        ready,
                    }));
                }
            }
            Command::SetName(name) => {
                if self.paces() {
                    self.set_name(ctx, local, &name);
                } else {
                    // "The sender applies the limits" (section 7.2).
                    ctx.outgoing.push(Message::SetName(wire::SetName {
                        from: local.0,
                        name: clean_name(&name),
                    }));
                }
            }
            Command::SetMatchSettings(settings) => {
                // The host's edit; the walls setting is off, random or a
                // wall layout the lobby's layout allows (R16.1), and every
                // other setting one of its values (section 4.4).
                if !self.paces()
                    || !walls_setting_allowed(self.state.layout, settings.walls)
                    || !settings.is_valid()
                {
                    return Err(Refusal::NotNow);
                }
                if self.state.settings != settings {
                    self.state.settings = settings;
                    // "Changing a setting clears every ready."
                    self.clear_ready();
                    self.say_lobby(ctx);
                }
            }
            Command::SetLayout(layout) => self.set_layout(ctx, layout)?,
            Command::StartMatch => {
                if !self.paces() {
                    return Err(Refusal::NotNow);
                }
                self.start_blocked().map_err(Refusal::Start)?;
                return Ok(LobbyStep::Start);
            }
            Command::AddAi { slot } => self.add_ai(ctx, slot)?,
            Command::RemoveAi { slot } => self.remove_ai(ctx, slot)?,
            Command::SetAiLevel { slot, level } => self.set_ai_level(ctx, slot, level)?,
            Command::Leave => return Ok(LobbyStep::Leave),
            _ => return Err(Refusal::NotNow),
        }
        Ok(LobbyStep::Stay)
    }
}
