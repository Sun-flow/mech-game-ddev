//! The ten digit shapes the debug view of unit IDs is written with (section
//! 13.7): this crate draws no text. Each digit is made of the seven
//! segments of a calculator's display.

use super::canvas::{Canvas, Rgba};

/// A digit's width, in logical pixels.
const WIDTH: f32 = 6.0;
/// A digit's height, in logical pixels.
const HEIGHT: f32 = 10.0;
/// A segment's thickness, in logical pixels.
const STROKE: f32 = 1.5;
/// The space between neighbouring digits, in logical pixels.
const SPACE: f32 = 2.0;

/// Which segments each digit lights, as bits in the order of [`segments`].
const DIGITS: [u8; 10] = [
    0b011_1111, // 0
    0b000_0110, // 1
    0b101_1011, // 2
    0b100_1111, // 3
    0b110_0110, // 4
    0b110_1101, // 5
    0b111_1101, // 6
    0b000_0111, // 7
    0b111_1111, // 8
    0b110_1111, // 9
];

/// The segments of digit `digit` (0 to 9; any other is drawn as 8), in the
/// order top, upper right, lower right, bottom, lower left, upper left,
/// middle.
pub(super) fn segments(digit: u8) -> [bool; 7] {
    let bits = DIGITS.get(usize::from(digit)).copied().unwrap_or(DIGITS[8]);
    std::array::from_fn(|k| bits & (1 << k) != 0)
}

/// Each segment as a rectangle within a digit of width `w`, height `h` and
/// stroke `t`: left, top, right, bottom.
fn segment_rects(w: f32, h: f32, t: f32) -> [[f32; 4]; 7] {
    let middle = h / 2.0;
    [
        [0.0, 0.0, w, t],
        [w - t, 0.0, w, middle],
        [w - t, middle, w, h],
        [0.0, h - t, w, h],
        [0.0, middle, t, h],
        [0.0, 0.0, t, middle],
        [0.0, middle - t / 2.0, w, middle + t / 2.0],
    ]
}

/// The decimal digits of `number`, most significant first.
fn decimal_digits(number: u32) -> Vec<u8> {
    number
        .to_string()
        .bytes()
        .map(|digit| digit - b'0')
        .collect()
}

/// The width and the height `number` is written in, in physical pixels.
pub(super) fn number_size(canvas: &Canvas, number: u32) -> [f32; 2] {
    let (w, space) = (canvas.exact_px(WIDTH), canvas.exact_px(SPACE));
    let digits = decimal_digits(number).len() as f32;
    [digits * (w + space) - space, canvas.exact_px(HEIGHT)]
}

/// Writes `number` in decimal, centred on `top_centre` (physical pixels),
/// its top there, upright on the screen.
pub(super) fn paint_number(canvas: &mut Canvas, number: u32, top_centre: [f32; 2], colour: Rgba) {
    let (w, h, t, space) = (
        canvas.exact_px(WIDTH),
        canvas.exact_px(HEIGHT),
        canvas.px(STROKE),
        canvas.exact_px(SPACE),
    );
    let digits = decimal_digits(number);
    let total = digits.len() as f32 * (w + space) - space;
    let rects = segment_rects(w, h, t);
    for (k, digit) in digits.into_iter().enumerate() {
        let left = top_centre[0] - total / 2.0 + k as f32 * (w + space);
        let lit = segments(digit);
        for (rect, _) in rects.iter().zip(lit).filter(|(_, on)| *on) {
            let [x0, y0, x1, y1] = [
                left + rect[0],
                top_centre[1] + rect[1],
                left + rect[2],
                top_centre[1] + rect[3],
            ];
            canvas.quad([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], colour);
        }
    }
}
