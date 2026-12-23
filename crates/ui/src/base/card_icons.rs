//! The icons of the reinforcement cards (SPECS.md section 20.10): one per
//! category of card, painted like the stat icons.

use egui::{Color32, Painter, Rect, Shape, Stroke};
use sim::data::CardCategory;

/// Paints the icon of `category` into `rect`, a square, in `ink`.
pub(crate) fn paint_category(painter: &Painter, rect: Rect, category: CardCategory, ink: Color32) {
    let side = rect.width().min(rect.height());
    let origin = rect.center() - egui::Vec2::splat(side / 2.0);
    // A point of the unit square, in the icon's square.
    let at = |x: f32, y: f32| origin + egui::vec2(x * side, y * side);
    let stroke = Stroke::new((side / 8.0).max(1.2), ink);
    match category {
        // An arrow down onto a line.
        CardCategory::UnitDrop => {
            painter.line_segment([at(0.5, 0.0), at(0.5, 0.68)], stroke);
            painter.add(Shape::line(
                vec![at(0.2, 0.4), at(0.5, 0.7), at(0.8, 0.4)],
                stroke,
            ));
            painter.line_segment([at(0.08, 1.0), at(0.92, 1.0)], stroke);
        }
        // Two chevrons up.
        CardCategory::KindUpgrade => {
            for tip in [0.12, 0.54] {
                let foot = tip + 0.38;
                painter.add(Shape::line(
                    vec![at(0.12, foot), at(0.5, tip), at(0.88, foot)],
                    stroke,
                ));
            }
        }
        // A coin.
        CardCategory::Economy => {
            painter.circle_stroke(at(0.5, 0.5), side * 0.46, stroke);
            painter.line_segment([at(0.5, 0.28), at(0.5, 0.72)], stroke);
        }
        // A flag.
        CardCategory::Deployment => {
            painter.add(Shape::line(
                vec![at(0.2, 1.0), at(0.2, 0.04), at(0.9, 0.28), at(0.2, 0.55)],
                stroke,
            ));
        }
        // Three units.
        CardCategory::ArmyWide => {
            for (x, y) in [(0.5, 0.2), (0.18, 0.78), (0.82, 0.78)] {
                painter.circle_filled(at(x, y), side * 0.17, ink);
            }
        }
        // A drop of liquid: its point, then the lower part of a circle.
        CardCategory::Variant => {
            let mut outline = vec![at(0.5, 0.02)];
            for step in 0..=10 {
                let angle = (-20.0 + 22.0 * step as f32).to_radians();
                outline.push(at(0.5 + 0.34 * angle.cos(), 0.62 + 0.34 * angle.sin()));
            }
            painter.add(Shape::closed_line(outline, stroke));
        }
        // A diamond with a centre.
        CardCategory::TechAndVeterancy => {
            painter.add(Shape::closed_line(
                vec![at(0.5, 0.0), at(1.0, 0.5), at(0.5, 1.0), at(0.0, 0.5)],
                stroke,
            ));
            painter.circle_filled(at(0.5, 0.5), side * 0.13, ink);
        }
    }
}
