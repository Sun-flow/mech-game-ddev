//! The four categories of kinds (SPECS.md section 8.12).

use super::UnitKind;

/// The category of a kind (R8.33), which the AI's buying (R19.17, R19.18)
/// and the interface read.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Category {
    /// Sentinel, Bruiser, Dragoon.
    Frontline,
    /// Striker, Ranger, Artillery, Sniper, Echo.
    Ranged,
    /// Shield, Interceptor, Seeder.
    Support,
    /// Chaff, Skirmisher, Scout, Berserker.
    Swarm,
}

/// The category of `kind` (R8.33).
pub fn category(kind: UnitKind) -> Category {
    match kind {
        UnitKind::Sentinel | UnitKind::Bruiser | UnitKind::Dragoon => Category::Frontline,
        UnitKind::Striker
        | UnitKind::Ranger
        | UnitKind::Artillery
        | UnitKind::Sniper
        | UnitKind::Echo => Category::Ranged,
        UnitKind::Shield | UnitKind::Interceptor | UnitKind::Seeder => Category::Support,
        UnitKind::Chaff | UnitKind::Skirmisher | UnitKind::Scout | UnitKind::Berserker => {
            Category::Swarm
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_the_category_of_r8_33() {
        let expected = [
            (UnitKind::Striker, Category::Ranged),
            (UnitKind::Sentinel, Category::Frontline),
            (UnitKind::Ranger, Category::Ranged),
            (UnitKind::Scout, Category::Swarm),
            (UnitKind::Bruiser, Category::Frontline),
            (UnitKind::Artillery, Category::Ranged),
            (UnitKind::Chaff, Category::Swarm),
            (UnitKind::Sniper, Category::Ranged),
            (UnitKind::Skirmisher, Category::Swarm),
            (UnitKind::Dragoon, Category::Frontline),
            (UnitKind::Berserker, Category::Swarm),
            (UnitKind::Shield, Category::Support),
            (UnitKind::Interceptor, Category::Support),
            (UnitKind::Echo, Category::Ranged),
            (UnitKind::Seeder, Category::Support),
        ];
        for (kind, category_expected) in expected {
            assert_eq!(category(kind), category_expected, "{kind:?}");
        }
    }

    #[test]
    fn category_sizes_are_three_five_three_four() {
        let count = |wanted: Category| {
            UnitKind::ALL
                .iter()
                .filter(|kind| category(**kind) == wanted)
                .count()
        };
        assert_eq!(count(Category::Frontline), 3);
        assert_eq!(count(Category::Ranged), 5);
        assert_eq!(count(Category::Support), 3);
        assert_eq!(count(Category::Swarm), 4);
    }
}
