//! "The nearest that passes", with the costly test asked last (SPECS.md rule
//! R6.5).

/// Of `candidates`, which come in ascending ID order, the one with the
/// smallest `distance` (a squared distance, R6.12) for which `test` gives a
/// value, with that value; the earlier candidate, so the lower ID, on a tie
/// (R6.5). `test` is the costly question (a wall test, a disc test): it is
/// asked only of a candidate strictly nearer than the best found so far, so
/// the cheap conditions belong in a `filter` on `candidates`.
///
/// Interception asks it for the nearest rocket in sight, a projectile and an
/// instant shot for the nearest barrier touched.
pub(crate) fn nearest_passing<C, R>(
    candidates: impl IntoIterator<Item = C>,
    distance: impl Fn(&C) -> i64,
    mut test: impl FnMut(&C) -> Option<R>,
) -> Option<(C, R)> {
    let mut nearest: Option<(i64, C, R)> = None;
    for candidate in candidates {
        let distance = distance(&candidate);
        if nearest.as_ref().is_some_and(|(best, ..)| distance >= *best) {
            continue;
        }
        if let Some(result) = test(&candidate) {
            nearest = Some((distance, candidate, result));
        }
    }
    nearest.map(|(_, candidate, result)| (candidate, result))
}

#[cfg(test)]
mod tests {
    use super::nearest_passing;

    #[test]
    fn the_nearest_that_passes_wins_and_the_earlier_one_on_a_tie() {
        // (name, distance, passes)
        let candidates = [
            ("a", 9, true),
            ("b", 4, false),
            ("c", 5, true),
            ("d", 5, true),
        ];
        let found = nearest_passing(
            candidates,
            |&(_, distance, _)| distance,
            |&(name, _, passes)| passes.then_some(name),
        );
        assert_eq!(found.map(|(_, name)| name), Some("c"));
    }

    #[test]
    fn the_test_is_not_asked_of_a_candidate_that_is_not_nearer() {
        let mut asked = 0;
        let found = nearest_passing(
            [3_i64, 7, 3, 2],
            |&distance| distance,
            |&distance| {
                asked += 1;
                Some(distance)
            },
        );
        assert_eq!(found, Some((2, 2)));
        assert_eq!(asked, 2);
    }

    #[test]
    fn nothing_passes() {
        let found = nearest_passing([1_i64, 2], |&d| d, |_| None::<()>);
        assert_eq!(found, None);
    }
}
