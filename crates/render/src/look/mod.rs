//! The look table (SPECS.md section 12.9): the only place that says how a
//! unit kind is drawn (UI8, UI9).
//!
//! This file belongs to the interface: the types of the table. Its rows, and
//! the geometry made from them, are in `rows.rs`.
//!
//! Changing a row, for example to point at a model later, changes nothing
//! outside this crate. That is why `ui` is not handed a shape to interpret:
//! it asks [`kind_mesh`] for triangles and paints those. The renderer also
//! asks for the shape's rim (section 12.6), [`rim_mesh`], and for what the
//! rim encloses, [`inside_rim_mesh`], where the team's pattern is drawn.

mod rows;

use sim::UnitKind;

pub use rows::inside_rim_mesh;
pub(crate) use rows::kind_edges;
pub use rows::kind_mesh;
pub use rows::look;
pub use rows::look_table;
pub use rows::proportions;
pub use rows::rim_mesh;
pub use rows::world_colours;

/// A colour as the spec's tables write it: `#E69F00`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rgb {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

impl Rgb {
    /// The colour of six hexadecimal digits: `Rgb::hex(0xE69F00)` is
    /// `#E69F00`. Bits above the lowest 24 are ignored.
    pub const fn hex(rgb: u32) -> Rgb {
        let [_, r, g, b] = rgb.to_be_bytes();
        Rgb { r, g, b }
    }
}

/// One triangle of a mesh: three corners, each (x, y), with x to the right
/// and y downward as on the screen and in the arena (section 12.5).
pub type Triangle = [[f32; 2]; 3];

/// The shapes of section 12.9, in the order of the table's rows. No two
/// kinds share a shape (UI8), and no two are the same shape turned: a shape
/// turns with its unit's facing, so a diamond would be a square on its
/// corner and an X a plus sign turned.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Shape {
    /// A triangle, pointing the way the unit faces (Striker).
    Triangle,
    /// A square (Sentinel).
    Square,
    /// A narrow diamond, its long axis the way the unit faces (Ranger).
    NarrowDiamond,
    /// A ring: a circle with a hollow centre (Scout).
    Ring,
    /// A hexagon (Bruiser).
    Hexagon,
    /// A pentagon (Artillery).
    Pentagon,
    /// A dot: a small filled circle (Chaff).
    Dot,
    /// A plus sign (Sniper).
    Plus,
    /// A chevron: an arrowhead (Skirmisher).
    Chevron,
    /// An octagon (Dragoon).
    Octagon,
    /// A five-pointed star (Berserker).
    Star,
    /// A trapezoid, wide side at the base (Shield).
    Trapezoid,
    /// Three arms, 120 degrees apart, one pointing the way the unit faces
    /// (Interceptor).
    ThreeArms,
    /// A ring with a filled centre: a filled circle inside a ring (Echo).
    RingedDot,
    /// A semicircle, its flat side at the back: the front half of a disc
    /// (Seeder).
    Semicircle,
    /// A hollow square with a filled circle at its centre (Summoner).
    FramedDot,
    /// A teardrop, its point the way the unit faces (Thrall).
    Teardrop,
}

impl Shape {
    /// The number of shapes: one per unit kind.
    pub const COUNT: usize = 17;

    /// Every shape in the order of the rows of section 12.9.
    pub const ALL: [Shape; Shape::COUNT] = [
        Shape::Triangle,
        Shape::Square,
        Shape::NarrowDiamond,
        Shape::Ring,
        Shape::Hexagon,
        Shape::Pentagon,
        Shape::Dot,
        Shape::Plus,
        Shape::Chevron,
        Shape::Octagon,
        Shape::Star,
        Shape::Trapezoid,
        Shape::ThreeArms,
        Shape::RingedDot,
        Shape::Semicircle,
        Shape::FramedDot,
        Shape::Teardrop,
    ];
}

/// One row of the look table: the columns Kind, Shape and Radius of section
/// 12.9.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LookRow {
    /// The kind.
    pub kind: UnitKind,
    /// Its shape.
    pub shape: Shape,
    /// Its radius in world units. The shape is drawn inside the circle of
    /// this radius, so size shows the radius; nothing enlarges a unit
    /// (section 10.13).
    pub radius: f32,
}

/// Section 12.9, "Proportions and times": the starting values the mockups
/// may change through this table. Lengths given "in r" are fractions of the
/// kind's radius.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Proportions {
    /// The length of the narrow diamond along the unit's facing, in r: 2, so
    /// its two long corners are on the circle of radius r.
    pub narrow_diamond_length: f32,
    /// The width of the narrow diamond across the unit's facing, in r:
    /// 11/10.
    pub narrow_diamond_width: f32,
    /// The radius of the ring's hole, in r: 1/2.
    pub ring_hole: f32,
    /// The radius of the filled circle at the Echo's centre, in r: 1/2.
    pub ringed_dot_centre: f32,
    /// The width of the ring round it, whose outer radius is r, in r: 1/6.
    pub ringed_dot_ring_width: f32,
    /// The radius of the filled circle at the Summoner's centre, in r: 1/3.
    pub framed_dot_centre: f32,
    /// The width of the square frame round it, whose corners are on the
    /// circle of radius r, in r: 1/6.
    pub framed_dot_frame_width: f32,
    /// The radius of the Thrall's round body, in r: 3/5. Its back touches
    /// the circle of radius r, and its point is on that circle at the front.
    pub teardrop_body: f32,
    /// The width of the arms of the plus sign and of the three-armed shape,
    /// in r: 1/3. Each arm reaches from the centre to the circle.
    pub arm_width: f32,
    /// The distance of the star's inner corners from the centre, in r: 1/2.
    pub star_inner: f32,
    /// The trapezoid's top as a fraction of its base: 1/2.
    pub trapezoid_top: f32,
    /// The health bar's width, in r: 2.
    pub health_bar_width: f32,
    /// The health bar's height, in r: 1/4.
    pub health_bar_height: f32,
    /// The health bar is never less than this many pixels high: 3.
    pub health_bar_min_px: f32,
    /// How far the health bar sits above the shape, in r: 1/2.
    pub health_bar_gap: f32,
    /// The width and the height of the poison mark and of the burn mark at
    /// the ends of the health bar, in heights of the bar: 2.
    pub status_mark: f32,
    /// How wide a level outline is round the unit's shape, in the radius the
    /// unit is drawn with, for silver, gold and ruby: 1/4, 5/16 and 3/8
    /// (A188, A189).
    pub level_outline: [f32; 3],
    /// A level outline is never less than this many logical pixels wide: 2.
    pub level_outline_min_px: f32,
    /// How long a splash ring is drawn, in milliseconds: 300.
    pub splash_ring_ms: u32,
    /// How long a death mark is drawn, in milliseconds: 600.
    pub death_mark_ms: u32,
    /// How long a unit's fill stays lightened after a hit, in milliseconds:
    /// 100 (section 10.6).
    pub hit_flash_ms: u32,
    /// How far a damage number rises during its life, in points: 12.
    pub damage_number_rise_points: f32,
    /// How long a damage number lives, in milliseconds: 600.
    pub damage_number_ms: u32,
    /// A damage number fades over this last part of its life, in
    /// milliseconds: 200.
    pub damage_number_fade_ms: u32,
    /// A projectile is never drawn smaller than this many pixels: 2.
    pub projectile_min_px: f32,
    /// A bullet is a dot of this radius, in world units: 2.
    pub bullet_radius: f32,
    /// A laser is a line this long along its direction, in world units: 12.
    pub laser_length: f32,
    /// A laser's width, in world units: 1.5.
    pub laser_width: f32,
    /// A rocket is a diamond this long, in world units: 8.
    pub rocket_length: f32,
    /// A rocket's width, in world units: 4.
    pub rocket_width: f32,
    /// A pulse is a ring of this radius, in world units: 4.
    pub pulse_radius: f32,
    /// A pulse is never drawn smaller than this many pixels: 3.
    pub pulse_min_px: f32,
    /// A canister in flight is a square this far across, in world units: 4.
    pub canister_size: f32,
    /// A canister is never drawn smaller than this many pixels: 3.
    pub canister_min_px: f32,
    /// The radius of the ring round a frozen unit, in r: 5/4.
    pub frozen_ring: f32,
    /// How large the dotted ring of a shrouded unit and the second outline
    /// of a bulked-up one are, in r: 3/2 (section 21.6).
    pub state_outline: f32,
    /// Those two are never less than this many logical pixels outside the
    /// circle of the unit's radius: 4.
    pub state_outline_min_px: f32,
    /// An instant shot is a line this wide, in pixels: 2 (R8.11).
    pub shot_line_px: f32,
    /// How long an instant shot's line is drawn, in milliseconds: 150.
    pub shot_line_ms: u32,
}

/// The opacity of a range circle's dashes (sections 10.5 and 10.6, A128).
pub const RANGE_OPACITY: f32 = 0.85;

/// The opacity of the fill of the ground within a minimum range: a quarter
/// (sections 10.5 and 10.6, A128).
pub const MIN_RANGE_FILL: f32 = 0.25;

/// The colours of the world. Section 12.12: "The world colours are every
/// colour `render` draws in the world with, apart from the team colours and
/// the pattern ink of section 12.6 and the theme colours named below
/// (Q212). They are held in `render`'s look table, not in the `ui` theme."
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorldColours {
    /// The arena ground: `#1B1E24`, the ground inside the arena.
    pub ground: Rgb,
    /// Outside the arena: `#14171C`, the view beyond the arena's edge,
    /// darker than the ground, as the mockups draw it (Q207).
    pub outside: Rgb,
    /// The arena edge: `#3A424E`, a line one pixel wide along the arena's
    /// boundary (Q207).
    pub arena_edge: Rgb,
    /// The grid: `#262B33`, the Build screen's optional grid (section 10.5).
    pub grid: Rgb,
    /// Light marks: `#E8ECF1`, health bars, splash rings, the arc of a
    /// barrier's HP, the cross on packs dragged onto an invalid spot, the
    /// edge of a wall, and the debug views' unit IDs and hit discs.
    pub light: Rgb,
    /// Debug, reachable cell: `#5AB0FF`, a cell of the distance field view
    /// (section 13.7) that a path reaches, more opaque the nearer it is to a
    /// source.
    pub debug_reachable: Rgb,
    /// Debug, unreached cell: `#FF5C8A`, a cell of the distance field view
    /// that no path reaches, or a blocked one.
    pub debug_unreached: Rgb,
    /// Debug, uniform grid: `#E8B84A`, the uniform grid view (section 13.7).
    pub debug_uniform_grid: Rgb,
    /// Walls: `#6B7686`.
    pub wall: Rgb,
    /// The deploy-zone line: `#8FA3B8`.
    pub deploy_zone_line: Rgb,
    /// The death mark, an X of the unit's size: `#A9B4C2` (section 12.9).
    pub death_mark: Rgb,
    /// Minimum range: `#FF4D4D`, the outline and see-through fill of the
    /// ground within a unit's minimum range, where it cannot fire (sections
    /// 10.5 and 10.6, A128).
    pub min_range: Rgb,
    /// Level, silver: `#B8C2CF`, the level outline of a unit of level 2 in
    /// battle (section 12.9, A188).
    pub level_silver: Rgb,
    /// Level, gold: `#FFE680`, the level outline of a unit of level 3.
    pub level_gold: Rgb,
    /// Level, ruby: `#E8274B`, the level outline of a unit of level 4 or
    /// more.
    pub level_ruby: Rgb,
    /// The ink a team's pattern is drawn in, inside the shape: `#14171C`
    /// (section 12.6).
    pub pattern_ink: Rgb,
}
