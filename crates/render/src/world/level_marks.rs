//! A pack's level above each of its units (section 12.9, A188): the level
//! diamonds of the Build screen and of the battle, and the Build screen's
//! level-up arrow. Both are upright on the screen and stand above the
//! health bar's place, whether or not a bar is drawn.

use sim::UnitKind;

use super::canvas::{Canvas, Rgba};
use super::digits::{number_size, paint_number};
use crate::look::{Rgb, Triangle, look, proportions, world_colours};

/// The most levels drawn as a row of diamonds; from the next on, one
/// diamond and the number (sections 10.5 and 12.9).
pub(super) const MOST_DIAMONDS: u32 = 5;
/// The space between the diamond and the number of a level above
/// [`MOST_DIAMONDS`], in logical pixels.
const NUMBER_GAP: f32 = 2.0;

/// Where a unit's marks stand, in physical pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    /// The unit's centre across the screen.
    x: f32,
    /// The line of the diamonds' lowest corners: one health bar's height
    /// above the top of the health bar's place.
    foot: f32,
    /// The health bar's height.
    bar: f32,
    /// A diamond's width and height.
    diamond: f32,
    /// The level-up arrow's width and height.
    arrow: f32,
}

impl Place {
    /// The place of the marks of a unit of `kind` at `centre`, in world
    /// units; `None` for a unit wholly outside the view.
    fn of(canvas: &Canvas, kind: UnitKind, centre: [f32; 2]) -> Option<Place> {
        let p = proportions();
        let radius = look(kind).radius * canvas.pixels_per_unit();
        let [x, y] = canvas.to_screen(centre);
        let bar = (p.health_bar_height * radius).max(p.health_bar_min_px);
        let bar_top = y - radius - p.health_bar_gap * radius - bar;
        let place = Place {
            x,
            foot: bar_top - bar,
            bar,
            diamond: (p.level_diamond * radius).max(p.level_diamond_min_px),
            arrow: (p.level_arrow * radius).max(p.level_arrow_min_px),
        };
        let reach = MOST_DIAMONDS as f32 * place.diamond + place.arrow;
        canvas.is_visible([x, place.foot], reach).then_some(place)
    }

    /// The top of the marks of `level`: of its diamonds or its number, and
    /// the foot itself at level 1, which shows none.
    fn top(&self, canvas: &Canvas, level: u32) -> f32 {
        match level {
            0 | 1 => self.foot,
            2..=MOST_DIAMONDS => self.foot - self.diamond,
            _ => self.foot - self.diamond.max(number_size(canvas, level)[1]),
        }
    }
}

/// Draws the level diamonds of a unit of `kind` at `centre` (world units)
/// whose level is `level`: nothing at level 1, a row of one diamond for
/// each level up to five, and from level 6 one diamond and the number.
pub(super) fn paint_level(canvas: &mut Canvas, kind: UnitKind, centre: [f32; 2], level: u32) {
    if level < 2 {
        return;
    }
    let Some(place) = Place::of(canvas, kind, centre) else {
        return;
    };
    let (size, middle) = (place.diamond, place.foot - place.diamond / 2.0);
    if level <= MOST_DIAMONDS {
        let first = place.x - size * (level - 1) as f32 / 2.0;
        for index in 0..level {
            paint_diamond(canvas, [first + size * index as f32, middle], size);
        }
        return;
    }
    let [number_width, number_height] = number_size(canvas, level);
    let gap = canvas.exact_px(NUMBER_GAP);
    let left = place.x - (size + gap + number_width) / 2.0;
    paint_diamond(canvas, [left + size / 2.0, middle], size);
    let number_centre = left + size + gap + number_width / 2.0;
    paint_number(
        canvas,
        level,
        [number_centre, place.foot - number_height],
        Rgba::opaque(world_colours().light),
    );
}

/// Draws the level-up arrow of a unit of `kind` at `centre` (world units)
/// whose level is `level`, in `colour`, the success colour: its foot one
/// health bar's height above the unit's diamonds or number, and at level 1
/// where the diamonds' lowest corners would be.
pub(super) fn paint_level_up(
    canvas: &mut Canvas,
    kind: UnitKind,
    centre: [f32; 2],
    level: u32,
    colour: Rgb,
) {
    let Some(place) = Place::of(canvas, kind, centre) else {
        return;
    };
    let foot = if level < 2 {
        place.foot
    } else {
        place.top(canvas, level) - place.bar
    };
    let (size, x) = (place.arrow, place.x);
    let (half, neck) = (size / 2.0, foot - size / 2.0);
    let head: Triangle = [[x, foot - size], [x - half, neck], [x + half, neck]];
    let shaft = size * proportions().level_arrow_shaft / 2.0;
    let edge = proportions().level_edge_px;
    let ink = Rgba::opaque(world_colours().pattern_ink);
    canvas.triangle(grown(head, edge), ink);
    canvas.screen_rect(x - shaft - edge, neck, x + shaft + edge, foot + edge, ink);
    let colour = Rgba::opaque(colour);
    canvas.triangle(head, colour);
    canvas.screen_rect(x - shaft, neck, x + shaft, foot, colour);
}

/// One level diamond `size` wide and high about `centre`, in the light
/// marks colour on a diamond in the ink colour 1 pixel larger all round.
fn paint_diamond(canvas: &mut Canvas, centre: [f32; 2], size: f32) {
    let half = size / 2.0;
    // An edge 1 pixel from a side at 45 degrees moves the corners out by
    // the square root of 2.
    let edge = proportions().level_edge_px * std::f32::consts::SQRT_2;
    canvas.quad(
        diamond(centre, half + edge),
        Rgba::opaque(world_colours().pattern_ink),
    );
    canvas.quad(diamond(centre, half), Rgba::opaque(world_colours().light));
}

/// The corners of a diamond about `centre` that reaches `half` each way.
fn diamond(centre: [f32; 2], half: f32) -> [[f32; 2]; 4] {
    let [x, y] = centre;
    [[x, y - half], [x + half, y], [x, y + half], [x - half, y]]
}

/// `triangle` with every side moved out by `by`: scaled about the centre
/// of the circle it encloses.
fn grown(triangle: Triangle, by: f32) -> Triangle {
    let [a, b, c] = triangle;
    let side = |p: [f32; 2], q: [f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
    let (la, lb, lc) = (side(b, c), side(c, a), side(a, b));
    let around = la + lb + lc;
    let twice_area = ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
    if around <= f32::EPSILON || twice_area <= f32::EPSILON {
        return triangle;
    }
    let centre = [
        (la * a[0] + lb * b[0] + lc * c[0]) / around,
        (la * a[1] + lb * b[1] + lc * c[1]) / around,
    ];
    let inner = twice_area / around;
    let scale = (inner + by) / inner;
    triangle.map(|p| {
        [
            centre[0] + (p[0] - centre[0]) * scale,
            centre[1] + (p[1] - centre[1]) * scale,
        ]
    })
}
