//! A number that is one value for most kinds and another for some (A234).

use super::UnitKind;

/// A number of the data tables that may differ by kind: its usual value,
/// and the value of each kind that differs. A behaviour tech's number is
/// held this way where its kinds differ (A234), as a stat tech's changes
/// are held in its row (`changes_for_kind`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PerKind<T: 'static> {
    /// The value for every kind that `by_kind` does not name.
    usual: T,
    /// The kinds that differ, each with its value.
    by_kind: &'static [(UnitKind, T)],
}

impl<T: Copy> PerKind<T> {
    /// `usual` for every kind but those of `by_kind`, which have their own.
    pub(super) const fn new(usual: T, by_kind: &'static [(UnitKind, T)]) -> Self {
        Self { usual, by_kind }
    }

    /// The value for `kind`: the one `by_kind` gives that kind if it names
    /// it, else the usual one.
    pub fn of(&self, kind: UnitKind) -> T {
        self.by_kind
            .iter()
            .find(|(of, _)| *of == kind)
            .map_or(self.usual, |(_, value)| *value)
    }
}

#[cfg(test)]
mod tests {
    use super::PerKind;
    use crate::data::UnitKind;

    #[test]
    fn a234_an_exception_is_read_for_its_kind_and_the_usual_value_for_the_others() {
        let number = PerKind::new(4, &[(UnitKind::Sentinel, 2), (UnitKind::Seeder, 3)]);
        for kind in UnitKind::ALL {
            let expected = match kind {
                UnitKind::Sentinel => 2,
                UnitKind::Seeder => 3,
                _ => 4,
            };
            assert_eq!(number.of(kind), expected, "{kind:?}");
        }
    }

    #[test]
    fn a234_a_number_without_exceptions_is_its_usual_value_for_every_kind() {
        let number = PerKind::new(7, &[]);
        for kind in UnitKind::ALL {
            assert_eq!(number.of(kind), 7, "{kind:?}");
        }
    }
}
