//! The generated display name (SPECS.md sections 10.2 and 12.11).

use session::RandomSource;

#[cfg(test)]
mod tests;

/// "Player" and four digits, drawn from the random source: the name of a
/// first start, and of a start that found a name of more than 24 characters
/// in the settings file (Q74).
pub fn generated_name(random: &mut dyn RandomSource) -> String {
    format!("Player{:04}", four_digits(random))
}

/// A number from 0 to 9,999, each equally likely: a draw of two bytes is
/// one of 65,536 numbers, so the 5,536 highest are drawn again.
fn four_digits(random: &mut dyn RandomSource) -> u16 {
    const NUMBERS: u16 = 10_000;
    const FAIR_DRAWS: u16 = (u16::MAX / NUMBERS) * NUMBERS;
    loop {
        let mut bytes = [0u8; 2];
        random.fill(&mut bytes);
        let draw = u16::from_le_bytes(bytes);
        if draw < FAIR_DRAWS {
            return draw % NUMBERS;
        }
    }
}
