//! The Lobby state (SPECS.md sections 4.1, 4.3, 7.3 and 10.3).

use protocol::message::{
    self as wire, AiBuilder, LobbyState, MatchSettings, Seat, SeatKind, WALLS_OFF, WALLS_RANDOM,
};
use protocol::{MatchId, Message};
use sim::{LayoutId, Slot, WallLayoutId};

use super::Ctx;
use crate::command::{Command, Refusal, StartBlocked};
use crate::constants::FLOW_CONSTANTS;
use crate::view::PlayMode;

/// The team entries of section 12.6 are numbered 1 to this.
const TEAM_ENTRIES: u8 = 8;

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

/// R7.6 and section 10.1: a display name as it is shown: control characters
/// removed, trimmed, cut to 24 characters.
///
/// An empty name stays empty here: the view says the interface shows it as
/// "Player" and the slot number plus 1.
pub(super) fn display_name(text: &str) -> String {
    let most = usize::try_from(FLOW_CONSTANTS.display_name_max_chars).unwrap_or(usize::MAX);
    let stripped: String = text.chars().filter(|c| !c.is_control()).collect();
    let cut: String = stripped.trim().chars().take(most).collect();
    cut.trim_end().to_string()
}

/// R7.6: the name of a player of an online lobby as the host seats it: the
/// display name, and for an empty one "Player" and the slot number plus 1.
fn name_in_seat(name: &str, slot: u8) -> String {
    let name = display_name(name);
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

/// Section 7.2: a seat nobody sits in has no name and colour 0.
fn empty(slot: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Empty,
        name: String::new(),
        colour: 0,
        ready: false,
    }
}

impl Lobby {
    /// Section 4.3: the lobby of "Play against the AI": the local player in
    /// seat 0 under `name`, the AI in the second seat, always ready.
    ///
    /// The spec does not say which match settings a lobby opens with: here
    /// each is at the first value its control lists (section 10.3): walls
    /// off, draft/ban off, the random builder.
    pub(super) fn against_ai(name: &str) -> Lobby {
        Lobby {
            mode: PlayMode::AgainstAi,
            local_slot: Slot(0),
            state: LobbyState {
                layout: LayoutId::Duel as u8,
                settings: MatchSettings {
                    walls: WALLS_OFF,
                    draft_ban: false,
                    ai_builder: AiBuilder::Random,
                },
                seats: vec![
                    Seat {
                        slot: 0,
                        kind: SeatKind::Person,
                        name: display_name(name),
                        colour: 1,
                        ready: false,
                    },
                    Seat {
                        slot: 1,
                        kind: SeatKind::Ai,
                        name: String::new(),
                        colour: 2,
                        ready: true,
                    },
                ],
            },
            starting: None,
        }
    }

    /// Section 13.5: the lobby a match between two AI seats starts from:
    /// the `duel` layout, walls random, no draft/ban. The file's
    /// `ai_builder` setting holds slot 0's builder.
    pub(super) fn of_two_ai_seats(builders: [AiBuilder; 2]) -> Lobby {
        let seat = |slot: u8| Seat {
            slot,
            kind: SeatKind::Ai,
            name: String::new(),
            colour: slot.saturating_add(1),
            ready: true,
        };
        Lobby {
            mode: PlayMode::AgainstAi,
            local_slot: Slot(0),
            state: LobbyState {
                layout: LayoutId::Duel as u8,
                settings: MatchSettings {
                    walls: WALLS_RANDOM,
                    draft_ban: false,
                    ai_builder: builders[0],
                },
                seats: vec![seat(0), seat(1)],
            },
            starting: None,
        }
    }

    /// Section 7.3, Hosting: the lobby of an online session this client
    /// hosts on `layout`: "the host in seat 0" under `name`, and every other
    /// seat of the layout empty. The match settings start as against the AI.
    /// A host who emptied the name field "is shown to others as "Player" and
    /// their seat number" (section 10.2), as a joiner is (R7.6).
    pub(super) fn hosted(name: &str, layout: LayoutId) -> Lobby {
        let mut seats = vec![Seat {
            slot: 0,
            kind: SeatKind::Person,
            name: name_in_seat(name, 0),
            colour: 1,
            ready: false,
        }];
        let count = u8::try_from(sim::data::layout(layout).seats.len()).unwrap_or(u8::MAX);
        seats.extend((1..count).map(empty));
        Lobby {
            mode: PlayMode::Online,
            local_slot: Slot(0),
            state: LobbyState {
                layout: layout as u8,
                settings: MatchSettings {
                    walls: WALLS_OFF,
                    draft_ban: false,
                    ai_builder: AiBuilder::Random,
                },
                seats,
            },
            starting: None,
        }
    }

    /// R7.6: the host seats a player who said `Hello`: "the lowest empty
    /// slot and the lowest free colour entry", then `Lobby`. "The name is
    /// trimmed and stripped of control characters ...; an empty name becomes
    /// "Player" and the slot number plus 1." `None` when no seat is empty,
    /// or when this is not a lobby this client hosts.
    pub(super) fn seat_joiner(&mut self, ctx: &mut Ctx<'_>, name: &str) -> Option<Slot> {
        if self.mode != PlayMode::Online || self.local_slot != Slot(0) {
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
        *seat = Seat {
            slot: slot.0,
            kind: SeatKind::Person,
            name: name_in_seat(name, slot.0),
            colour,
            ready: false,
        };
        self.say_lobby(ctx);
        Some(slot)
    }

    /// R7.6: "the lowest free colour entry": the lowest team entry no seat
    /// holds.
    fn lowest_free_colour(&self) -> Option<u8> {
        (1..=TEAM_ENTRIES).find(|entry| {
            !self
                .state
                .seats
                .iter()
                .any(|seat| seat.kind != SeatKind::Empty && seat.colour == *entry)
        })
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
    /// an AI's seat reads READY whatever happens (section 10.3). The new
    /// `Lobby` says it.
    ///
    /// The other seats' ready flags stay: the spec clears them for a change
    /// of a setting or of the layout (sections 7.3 and 16.5), and names
    /// neither here.
    fn add_ai(&mut self, ctx: &mut Ctx<'_>, slot: Slot) -> Result<(), Refusal> {
        if !self.hosts_online() {
            return Err(Refusal::NotNow);
        }
        let name = AI_NAMES
            .iter()
            .find(|name| !self.state.seats.iter().any(|seat| seat.name == **name))
            .ok_or(Refusal::NotNow)?;
        let colour = self.lowest_free_colour().ok_or(Refusal::NotNow)?;
        let seat = self
            .state
            .seats
            .iter_mut()
            .find(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Empty)
            .ok_or(Refusal::NotNow)?;
        *seat = Seat {
            slot: slot.0,
            kind: SeatKind::Ai,
            name: (*name).to_string(),
            colour,
            ready: true,
        };
        self.say_lobby(ctx);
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
        self.state.layout = layout as u8;
        let count = u8::try_from(sim::data::layout(layout).seats.len()).unwrap_or(u8::MAX);
        let mut held = std::mem::take(&mut self.state.seats);
        self.state.seats = (0..count)
            .map(
                |slot| match held.iter().position(|seat| seat.slot == slot) {
                    Some(index) => held.swap_remove(index),
                    None => empty(slot),
                },
            )
            .collect();
        if self.mode == PlayMode::AgainstAi {
            self.seat_ai_opponents(layout);
        }
        if !walls_setting_allowed(self.state.layout, self.state.settings.walls) {
            self.state.settings.walls = WALLS_OFF;
        }
        self.clear_ready();
        self.say_lobby(ctx);
        Ok(())
    }

    /// Section 16.4, against the AI with no network: every seat but the
    /// player's holds an AI. The AIs of a free-for-all or round robin take
    /// the made-up names "in slot order"; "a duel against the AI keeps 'AI
    /// opponent'", a seat with no name (section 4.3). Each takes the lowest
    /// free colour entry, in slot order.
    fn seat_ai_opponents(&mut self, layout: LayoutId) {
        let local = self.local_slot.0;
        for seat in &mut self.state.seats {
            if seat.slot != local {
                *seat = empty(seat.slot);
            }
        }
        let mut names = AI_NAMES.iter();
        for index in 0..self.state.seats.len() {
            let is_empty = |seat: &Seat| seat.kind == SeatKind::Empty;
            if !self.state.seats.get(index).is_some_and(is_empty) {
                continue;
            }
            let Some(colour) = self.lowest_free_colour() else {
                return;
            };
            let name = match layout {
                LayoutId::Duel => "",
                LayoutId::Test8 | LayoutId::Ffa4 | LayoutId::Rr8 => {
                    names.next().copied().unwrap_or_default()
                }
            };
            if let Some(seat) = self.state.seats.get_mut(index) {
                *seat = Seat {
                    slot: seat.slot,
                    kind: SeatKind::Ai,
                    name: name.to_string(),
                    colour,
                    ready: true,
                };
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

    /// Section 7.3: the lobby a joiner opens "on Welcome".
    pub(super) fn joined(welcome: &wire::Welcome) -> Lobby {
        Lobby {
            mode: PlayMode::Online,
            local_slot: Slot(welcome.your_slot),
            state: welcome.lobby.clone(),
            starting: None,
        }
    }

    /// The lobby a rematch returns to (R7.16): "the same seats, colours and
    /// settings and every ready cleared". The AI's seat reads READY whatever
    /// happens (section 10.3).
    pub(super) fn after_rematch(mode: PlayMode, local_slot: Slot, mut state: LobbyState) -> Lobby {
        for seat in &mut state.seats {
            seat.ready = seat.kind == SeatKind::Ai;
        }
        Lobby {
            mode,
            local_slot,
            state,
            starting: None,
        }
    }

    /// Whether this client owns the lobby: it is the host, or plays against
    /// the AI (section 7.3).
    pub(super) fn paces(&self) -> bool {
        self.mode == PlayMode::AgainstAi || self.local_slot == Slot(0)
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
        if !(1..=TEAM_ENTRIES).contains(&colour) {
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
    /// colour and ready go to the host as `SetColour` and `SetReady` and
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
            Command::SetMatchSettings(settings) => {
                // The host's edit; the walls setting is off, random or a
                // wall layout the lobby's layout allows (R16.1).
                if !self.paces() || !walls_setting_allowed(self.state.layout, settings.walls) {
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
            Command::Leave => return Ok(LobbyStep::Leave),
            _ => return Err(Refusal::NotNow),
        }
        Ok(LobbyStep::Stay)
    }
}
