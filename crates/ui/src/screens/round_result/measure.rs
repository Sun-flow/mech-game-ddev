//! The measure switch (SPECS.md section 10.7, R18.14; Q437): the row of
//! three choices, "Dealt", "Soaked" and "Kills", above "Damage this round"
//! on the Round result screen and above "Damage by unit kind" on Game over
//! (section 10.8), and the chosen measure of a pack's and a row's
//! statistics (section 8.8, UN15).
//!
//! `session` ranks the rows by the damage dealt; a screen ranks them again
//! by the chosen measure with [`ranked`], "with the same tie rule".

use egui::{Id, Ui};
use session::view::{DamageRow, PackDamage};

use super::MEASURES;
use crate::base::context::text;
use crate::base::controls::choice_button;
use crate::base::focus::{Group, GroupAxis};
use crate::base::pieces::{raw_sum, thousands};
use crate::base::theme::ITEM_SPACING_POINTS;

/// One of the statistics a pack has for a round or for the match (section
/// 8.8): what the measure switch chooses between, and what a best pack is
/// best at (section 10.8).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub(crate) enum Measure {
    /// Damage dealt. The switch starts here.
    #[default]
    Dealt,
    /// Damage soaked.
    Soaked,
    /// Kills.
    Kills,
}

impl Measure {
    /// The three, in the switch's order.
    pub(crate) const ALL: [Measure; 3] = [Measure::Dealt, Measure::Soaked, Measure::Kills];

    /// The measure's place in the switch and in the lists of texts.
    pub(crate) fn index(self) -> usize {
        match self {
            Measure::Dealt => 0,
            Measure::Soaked => 1,
            Measure::Kills => 2,
        }
    }

    /// The measure's choice in the switch: "Dealt", "Soaked" or "Kills".
    pub(crate) fn choice(self) -> &'static str {
        text(&MEASURES[self.index()])
    }

    /// One pack's value: a raw `Fx` sum of damage, or a count of kills.
    pub(crate) fn of_pack(self, part: &PackDamage) -> i64 {
        match self {
            Measure::Dealt => part.damage_dealt,
            Measure::Soaked => part.damage_soaked,
            Measure::Kills => i64::from(part.kills),
        }
    }

    /// A row's value: the sum of its packs'.
    pub(crate) fn of_row(self, row: &DamageRow) -> i64 {
        row.packs.iter().map(|part| self.of_pack(part)).sum()
    }

    /// A value as the charts write it: damage rounded down to whole points,
    /// "kills as whole numbers".
    pub(crate) fn words(self, value: i64) -> String {
        match self {
            Measure::Dealt | Measure::Soaked => raw_sum(value),
            Measure::Kills => thousands(value),
        }
    }
}

/// Section 10.7: the rows "ranked by" the measure, highest first, "with the
/// same tie rule": "on a tie the lower slot first, then the order of
/// section 12.1". "Every kind fielded keeps its row, also with a measure of
/// 0."
pub(crate) fn ranked(rows: &[DamageRow], measure: Measure) -> Vec<DamageRow> {
    let mut rows = rows.to_vec();
    rows.sort_by(|a, b| {
        measure
            .of_row(b)
            .cmp(&measure.of_row(a))
            .then(a.owner.0.cmp(&b.owner.0))
            .then((a.kind as u8).cmp(&(b.kind as u8)))
    });
    rows
}

/// What a screen keeps of its measure switch from one frame to the next:
/// the choice, which is also where the keys are. A new one is on "Dealt".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct MeasureSwitch {
    group: Group,
}

impl MeasureSwitch {
    /// A switch on `measure`, as a screen leaves it when it closes.
    #[cfg(test)]
    pub(crate) fn on(measure: Measure) -> MeasureSwitch {
        MeasureSwitch {
            group: Group::starting_at(measure.index()),
        }
    }

    /// The chosen measure.
    pub(crate) fn chosen(&self) -> Measure {
        Measure::ALL
            .get(self.group.current())
            .copied()
            .unwrap_or_default()
    }

    /// Section 10.7: the switch, "one stop in the Tab order", "whose Left
    /// and Right keys choose; a click chooses too". Returns the chosen
    /// measure.
    pub(crate) fn show(&mut self, ui: &mut Ui) -> Measure {
        let chosen = self.chosen();
        let count = Measure::ALL.len();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = ITEM_SPACING_POINTS / 2.0;
            for measure in Measure::ALL {
                let index = measure.index();
                self.group
                    .item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
                        choice_button(
                            ui,
                            sense,
                            choice_id(measure),
                            measure.choice(),
                            measure == chosen,
                        )
                    });
            }
        });
        self.chosen()
    }
}

/// The ID of a choice of the switch. One screen shows one switch.
fn choice_id(measure: Measure) -> Id {
    Id::unique(("measure_switch", measure.index()))
}
