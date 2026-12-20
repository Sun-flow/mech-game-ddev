//! The stat icons of the info box and the shop's stat block (SPECS.md
//! section 10.5, "Icons"; UI16): one per stat, drawn here in the text
//! colour. A stat tech's tile shows the icon of the stat it changes.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};
use sim::Tech;

/// The side of a stat's icon, in points.
pub(super) const ICON_POINTS: f32 = 14.0;

/// A stat of the info box, in the order the box shows them (section 10.5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Stat {
    /// A heart.
    Hp,
    /// A blade.
    Damage,
    /// A dashed circle with a dot.
    Range,
    /// Three bars of rising length.
    Attacks,
    /// An arrow.
    MoveSpeed,
    /// A shield.
    Armour,
    /// Damage per second: the letters "DPS" in place of an icon (A171).
    Dps,
    /// A dot with two short lines trailing it (A172).
    ProjectileSpeed,
    /// A dashed circle crossed out.
    MinRange,
    /// A burst.
    Splash,
    /// A ring.
    BarrierRadius,
    /// A ring with a bar.
    BarrierHp,
}

/// The stat whose icon the tile of `tech` shows: the stat a stat tech
/// changes, the first of them where it changes two (R8.1); `None` for a
/// behaviour tech, whose tile shows two letters.
pub(super) fn tech_stat(tech: Tech) -> Option<Stat> {
    let stat = match tech {
        Tech::RangeBoost => Stat::Range,
        Tech::ArmourBoost => Stat::Armour,
        Tech::SplashBoost | Tech::BlastRadius | Tech::WideCanisters => Stat::Splash,
        Tech::HardenedFrame | Tech::Fortify => Stat::Hp,
        Tech::Overdrive => Stat::MoveSpeed,
        Tech::HighCaliber => Stat::Damage,
        Tech::RapidFire | Tech::Frenzy => Stat::Attacks,
        Tech::Stabilizer => Stat::MinRange,
        Tech::Barrier | Tech::ExpandBarrier => Stat::BarrierRadius,
        Tech::FortressMode => Stat::BarrierHp,
        _ => return None,
    };
    Some(stat)
}

/// Paints the icon of `stat` into `rect`, a square, in `ink`.
pub(super) fn paint(painter: &Painter, rect: Rect, stat: Stat, ink: Color32) {
    let side = rect.width().min(rect.height());
    let origin = rect.center() - egui::Vec2::splat(side / 2.0);
    // A point of the unit square, in the icon's square.
    let at = |x: f32, y: f32| origin + egui::vec2(x * side, y * side);
    let width = (side / 9.0).max(1.2);
    let stroke = Stroke::new(width, ink);
    let centre = at(0.5, 0.5);
    match stat {
        Stat::Hp => {
            painter.circle_filled(at(0.3, 0.34), side * 0.22, ink);
            painter.circle_filled(at(0.7, 0.34), side * 0.22, ink);
            painter.add(Shape::convex_polygon(
                vec![at(0.1, 0.44), at(0.9, 0.44), at(0.5, 0.92)],
                ink,
                Stroke::NONE,
            ));
        }
        Stat::Damage => {
            painter.line_segment(
                [at(0.3, 0.7), at(0.88, 0.12)],
                Stroke::new(width * 1.6, ink),
            );
            painter.line_segment([at(0.14, 0.52), at(0.48, 0.86)], stroke);
            painter.line_segment([at(0.1, 0.9), at(0.3, 0.7)], stroke);
        }
        Stat::Range => {
            dashed_circle(painter, centre, side * 0.42, stroke);
            painter.circle_filled(centre, side * 0.1, ink);
        }
        Stat::Attacks => {
            for (y, length) in [(0.22, 0.45), (0.5, 0.68), (0.78, 0.9)] {
                painter.line_segment([at(0.06, y), at(0.06 + length, y)], stroke);
            }
        }
        Stat::MoveSpeed => {
            painter.line_segment([at(0.08, 0.5), at(0.9, 0.5)], stroke);
            painter.line_segment([at(0.6, 0.22), at(0.9, 0.5)], stroke);
            painter.line_segment([at(0.6, 0.78), at(0.9, 0.5)], stroke);
        }
        Stat::Armour => {
            let outline = vec![
                at(0.5, 0.08),
                at(0.86, 0.22),
                at(0.86, 0.52),
                at(0.5, 0.92),
                at(0.14, 0.52),
                at(0.14, 0.22),
            ];
            painter.add(Shape::closed_line(outline, stroke));
        }
        // The letters are text, which the box and the stat block write.
        Stat::Dps => {}
        Stat::ProjectileSpeed => {
            painter.circle_filled(at(0.74, 0.5), side * 0.2, ink);
            painter.line_segment([at(0.06, 0.34), at(0.46, 0.34)], stroke);
            painter.line_segment([at(0.06, 0.66), at(0.46, 0.66)], stroke);
        }
        Stat::MinRange => {
            dashed_circle(painter, centre, side * 0.42, stroke);
            painter.line_segment([at(0.14, 0.86), at(0.86, 0.14)], stroke);
        }
        Stat::Splash => {
            for step in 0..8_u8 {
                let angle = f32::from(step) * std::f32::consts::FRAC_PI_4;
                let (sin, cos) = angle.sin_cos();
                let from = centre + egui::vec2(cos, sin) * side * 0.16;
                let to = centre + egui::vec2(cos, sin) * side * 0.46;
                painter.line_segment([from, to], stroke);
            }
        }
        Stat::BarrierRadius => {
            painter.circle_stroke(centre, side * 0.4, stroke);
        }
        Stat::BarrierHp => {
            painter.circle_stroke(centre, side * 0.4, stroke);
            painter.line_segment([at(0.3, 0.5), at(0.7, 0.5)], Stroke::new(width * 1.6, ink));
        }
    }
}

/// A circle of six dashes about `centre`.
fn dashed_circle(painter: &Painter, centre: Pos2, radius: f32, stroke: Stroke) {
    const DASHES: u8 = 6;
    const STEPS: u8 = 4;
    let dash = std::f32::consts::TAU / f32::from(DASHES);
    for index in 0..DASHES {
        let start = f32::from(index) * dash;
        let points: Vec<Pos2> = (0..=STEPS)
            .map(|step| {
                let angle = start + dash * 0.6 * f32::from(step) / f32::from(STEPS);
                centre + egui::vec2(angle.cos(), angle.sin()) * radius
            })
            .collect();
        painter.add(Shape::line(points, stroke));
    }
}
