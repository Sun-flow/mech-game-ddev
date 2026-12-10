//! The theme (SPECS.md sections 10.13, 11 and 12.12): the interface's
//! colours, type sizes and spacing, set on the interface library's context.
//!
//! Owned by package 12, which writes the rest of this file: the type sizes,
//! the spacing, and setting the theme on the context. The table of colours,
//! [`COLOURS`], belongs to the interface: its values are those of section
//! 12.12, a test compares them, and a colour changes only together with
//! that section.

use render::look::Rgb;

/// The theme's colours: the table of section 12.12. Every pair used for
/// text or for a control passes the contrast rules of section 11; the
/// automated check computes them from this table (R11.8).
///
/// The world's own colours (the arena ground, walls, the deploy-zone line,
/// the death mark) are not here but in `render`'s look table. Where the
/// world is drawn in a colour of the theme (section 10.5: the mark of a
/// pack that can still be moved in the success colour, an invalid ghost in
/// the warning colour), `game` hands `render` the colour from this table
/// with the frame.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Colours {
    /// The background: `#14171C`.
    pub background: Rgb,
    /// A panel: `#1E232B`.
    pub panel: Rgb,
    /// A raised control: `#2A313B`.
    pub raised: Rgb,
    /// Text: `#E8ECF1`.
    pub text: Rgb,
    /// Muted text: `#A9B4C2`.
    pub muted_text: Rgb,
    /// Accent (links, the primary button's fill, the invite code and its
    /// underline): `#5AB0FF`.
    pub accent: Rgb,
    /// The focus ring: `#FFD23F`.
    pub focus_ring: Rgb,
    /// Warning and error: `#FF8A80`.
    pub warning: Rgb,
    /// Success: `#7BD88F`.
    pub success: Rgb,
    /// Text on the accent fill: `#14171C`.
    pub text_on_accent: Rgb,
    /// The tier stripes of the shop (section 10.5), for tiers 1, 2 and 3:
    /// the muted text colour, the accent colour and `#E8B84A`.
    pub tier_stripes: [Rgb; 3],
}

impl Colours {
    /// The stripe of a shop item of `tier` (section 12.2: 1 to 3), or `None`
    /// for a number that is not a tier.
    pub fn tier_stripe(&self, tier: u32) -> Option<Rgb> {
        let index = usize::try_from(tier.checked_sub(1)?).ok()?;
        self.tier_stripes.get(index).copied()
    }
}

/// Muted text, which is also the stripe of tier 1.
const MUTED_TEXT: Rgb = Rgb::hex(0xA9B4C2);

/// The accent, which is also the stripe of tier 2.
const ACCENT: Rgb = Rgb::hex(0x5AB0FF);

/// The table of section 12.12.
pub const COLOURS: Colours = Colours {
    background: Rgb::hex(0x14171C),
    panel: Rgb::hex(0x1E232B),
    raised: Rgb::hex(0x2A313B),
    text: Rgb::hex(0xE8ECF1),
    muted_text: MUTED_TEXT,
    accent: ACCENT,
    focus_ring: Rgb::hex(0xFFD23F),
    warning: Rgb::hex(0xFF8A80),
    success: Rgb::hex(0x7BD88F),
    text_on_accent: Rgb::hex(0x14171C),
    tier_stripes: [MUTED_TEXT, ACCENT, Rgb::hex(0xE8B84A)],
};
