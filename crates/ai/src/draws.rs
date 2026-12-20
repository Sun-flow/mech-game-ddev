//! The AI's generator for one round (SPECS.md rule R8.31).

use protocol::hash::{MatchId, ai_seed};
use sim::{Rng, Slot};

/// R8.31: the separate xoshiro256++ generator the AI uses for one round.
///
/// It is public for the one caller outside a round plan, the sandbox, which
/// places its packs with [`find_position`](crate::find_position) from a
/// generator seeded with its own seed (section 13.7).
#[derive(Debug)]
pub struct Draws {
    rng: Rng,
}

impl Draws {
    /// A generator seeded with `seed` (R6.23), for a caller that is not an
    /// AI's round: the sandbox (section 13.7).
    pub fn from_seed(seed: u64) -> Draws {
        Draws {
            rng: Rng::from_seed(seed),
        }
    }

    /// R8.31: the generator of the AI in `slot` for `round`, seeded with
    /// `protocol`'s AI seed.
    pub(crate) fn for_round(match_id: &MatchId, round: u32, slot: Slot) -> Draws {
        Draws {
            rng: Rng::from_seed(ai_seed(match_id, round, slot.0)),
        }
    }

    /// `next value % n`, drawing one value; `None`, without a draw, when `n`
    /// is zero.
    pub(crate) fn below(&mut self, n: u64) -> Option<u64> {
        (n > 0).then(|| self.rng.next_u64() % n)
    }

    /// R8.31: "pick one of n at random": the entry at `next value % n` of
    /// `list`. A value is drawn also when n is 1; an empty list draws
    /// nothing and gives `None`.
    pub(crate) fn pick<T: Copy>(&mut self, list: &[T]) -> Option<T> {
        let n = u64::try_from(list.len()).ok()?;
        let index = usize::try_from(self.below(n)?).ok()?;
        list.get(index).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::Draws;
    use protocol::hash::{MatchId, ai_seed};
    use sim::{Rng, Slot};

    const MATCH: MatchId = MatchId([9; 16]);

    /// `sim`'s generator seeded as R8.31 says, for round 3 and slot 1.
    fn reference() -> Rng {
        Rng::from_seed(ai_seed(&MATCH, 3, 1))
    }

    fn draws() -> Draws {
        Draws::for_round(&MATCH, 3, Slot(1))
    }

    /// The next value itself: `next value % u64::MAX` is the value but for
    /// one value in 2 to the power 64, which the reference shares.
    fn next_of(draws: &mut Draws) -> Option<u64> {
        draws.below(u64::MAX)
    }

    #[test]
    fn r8_31_the_generator_is_seeded_with_the_ai_seed_of_the_round_and_slot() {
        let mut expected = reference();
        let mut draws = draws();
        for _ in 0..8 {
            assert_eq!(next_of(&mut draws), Some(expected.next_u64() % u64::MAX));
        }
    }

    #[test]
    fn r8_31_another_round_or_slot_is_another_generator() {
        let mut other_round = Draws::for_round(&MATCH, 4, Slot(1));
        let mut other_slot = Draws::for_round(&MATCH, 3, Slot(0));
        let first = reference().next_u64() % u64::MAX;
        assert_ne!(next_of(&mut other_round), Some(first));
        assert_ne!(next_of(&mut other_slot), Some(first));
    }

    #[test]
    fn r8_31_below_n_is_the_next_value_modulo_n() {
        let mut expected = reference();
        let mut draws = draws();
        for n in [1, 2, 13, 101, 1_661] {
            assert_eq!(draws.below(n), Some(expected.next_u64() % n));
        }
    }

    #[test]
    fn r8_31_pick_indexes_the_list_with_the_next_value_modulo_its_length() {
        let list = [10, 20, 30, 40, 50];
        let mut expected = reference();
        let mut draws = draws();
        for _ in 0..20 {
            let index = usize::try_from(expected.next_u64() % 5).expect("below 5");
            assert_eq!(draws.pick(&list), Some(list[index]));
        }
    }

    #[test]
    fn r8_31_a_value_is_drawn_also_when_n_is_1() {
        let mut expected = reference();
        expected.next_u64();
        let mut draws = draws();
        assert_eq!(draws.pick(&['x']), Some('x'));
        assert_eq!(next_of(&mut draws), Some(expected.next_u64() % u64::MAX));
    }

    #[test]
    fn nothing_is_drawn_from_an_empty_list_or_below_zero() {
        let mut expected = reference();
        let mut draws = draws();
        assert_eq!(draws.pick::<u8>(&[]), None);
        assert_eq!(draws.below(0), None);
        assert_eq!(next_of(&mut draws), Some(expected.next_u64() % u64::MAX));
    }
}
