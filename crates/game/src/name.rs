//! The generated display name (SPECS.md sections 10.2 and 12.11).

use session::RandomSource;

#[cfg(test)]
mod tests;

/// "Player" and four digits, drawn from the random source: the name of a
/// first start, and of a start that found a name of more than 24 characters
/// in the settings file (Q74).
pub fn generated_name(random: &mut dyn RandomSource) -> String {
    let _ = random;
    todo!()
}
