//! SPECS.md section 10.2, "First run", and section 12.11 (Q74): a generated
//! display name is "Player" and four digits.

use session::RandomSource;

use super::generated_name;
use crate::random::test_support::{FixedBytes, Seeded};

fn is_generated_name(name: &str) -> bool {
    name.len() == 10
        && name.starts_with("Player")
        && name.chars().skip(6).all(|c| c.is_ascii_digit())
}

#[test]
fn the_name_is_player_and_four_digits() {
    let mut random = Seeded::new(1);
    for _ in 0..200 {
        let name = generated_name(&mut random);
        assert!(is_generated_name(&name), "{name:?}");
    }
}

#[test]
fn small_numbers_keep_their_leading_zeros() {
    // The two bytes 7, 0 are the number 7, least significant byte first.
    let mut random = FixedBytes::new(&[7, 0]);
    assert_eq!(generated_name(&mut random), "Player0007");
}

#[test]
fn the_digits_come_from_the_random_source() {
    // 0x04D2 is 1234.
    let mut random = FixedBytes::new(&[0xD2, 0x04]);
    assert_eq!(generated_name(&mut random), "Player1234");
    // 0x270F is 9999, the largest.
    let mut random = FixedBytes::new(&[0x0F, 0x27]);
    assert_eq!(generated_name(&mut random), "Player9999");
}

#[test]
fn every_four_digits_are_equally_likely() {
    // A draw of 60,000 or more would favour the low numbers if it were
    // folded in, so it is drawn again: 0xFFFF is skipped, 0x0001 is used.
    let mut random = FixedBytes::new(&[0xFF, 0xFF, 0x60, 0xEA, 0x01, 0x00]);
    assert_eq!(generated_name(&mut random), "Player0001");
}

#[test]
fn different_draws_give_different_names() {
    let mut random = Seeded::new(99);
    let names: std::collections::BTreeSet<String> =
        (0..50).map(|_| generated_name(&mut random)).collect();
    assert!(names.len() > 40, "{} distinct names of 50", names.len());
}

#[test]
fn the_seeded_source_repeats_itself() {
    let mut first = Seeded::new(5);
    let mut second = Seeded::new(5);
    let mut a = [0u8; 16];
    let mut b = [0u8; 16];
    first.fill(&mut a);
    second.fill(&mut b);
    assert_eq!(a, b);
}
