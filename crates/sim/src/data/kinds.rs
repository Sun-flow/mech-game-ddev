//! Unit kinds and projectile kinds (SPECS.md section 12.1).

use super::unit_stats;

/// A unit kind. Its number, 0 to 16, is its position in the table of section
/// 12.1; that number is what messages, files and the state digest carry. It
/// is the enum's value: `kind as u8`.
///
/// The first sixteen can be bought: each has a pack (domain rule 3), and a
/// plan, a ban and a shop name only these. The last, the Thrall, is a
/// spawned kind (R21.13): it exists only in a battle.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum UnitKind {
    /// Kind 0.
    Striker = 0,
    /// Kind 1.
    Sentinel = 1,
    /// Kind 2.
    Ranger = 2,
    /// Kind 3.
    Scout = 3,
    /// Kind 4.
    Bruiser = 4,
    /// Kind 5.
    Artillery = 5,
    /// Kind 6.
    Chaff = 6,
    /// Kind 7.
    Sniper = 7,
    /// Kind 8.
    Skirmisher = 8,
    /// Kind 9.
    Dragoon = 9,
    /// Kind 10.
    Berserker = 10,
    /// Kind 11.
    Shield = 11,
    /// Kind 12.
    Interceptor = 12,
    /// Kind 13 (A148).
    Echo = 13,
    /// Kind 14 (A159).
    Seeder = 14,
    /// Kind 15 (A216).
    Summoner = 15,
    /// Kind 16, the spawned kind a Summoner summons (R21.13). It has no
    /// pack: it is in [`UnitKind::EVERY`] and not in [`UnitKind::ALL`].
    Thrall = 16,
}

impl UnitKind {
    /// The number of kinds that can be bought: those with a pack (domain
    /// rule 3).
    pub const COUNT: usize = 16;

    /// The number of kinds of the battle state: those that can be bought
    /// and the spawned kind, the Thrall (R21.13).
    pub const TOTAL: usize = 17;

    /// Every kind that can be bought, in the order of section 12.1, so
    /// `ALL[n]` has number `n`. The Thrall is not one of them.
    pub const ALL: [UnitKind; UnitKind::COUNT] = [
        UnitKind::Striker,
        UnitKind::Sentinel,
        UnitKind::Ranger,
        UnitKind::Scout,
        UnitKind::Bruiser,
        UnitKind::Artillery,
        UnitKind::Chaff,
        UnitKind::Sniper,
        UnitKind::Skirmisher,
        UnitKind::Dragoon,
        UnitKind::Berserker,
        UnitKind::Shield,
        UnitKind::Interceptor,
        UnitKind::Echo,
        UnitKind::Seeder,
        UnitKind::Summoner,
    ];

    /// Every kind of the battle state in the order of section 12.1, so
    /// `EVERY[n]` has number `n`: [`UnitKind::ALL`], then the Thrall.
    pub const EVERY: [UnitKind; UnitKind::TOTAL] = [
        UnitKind::Striker,
        UnitKind::Sentinel,
        UnitKind::Ranger,
        UnitKind::Scout,
        UnitKind::Bruiser,
        UnitKind::Artillery,
        UnitKind::Chaff,
        UnitKind::Sniper,
        UnitKind::Skirmisher,
        UnitKind::Dragoon,
        UnitKind::Berserker,
        UnitKind::Shield,
        UnitKind::Interceptor,
        UnitKind::Echo,
        UnitKind::Seeder,
        UnitKind::Summoner,
        UnitKind::Thrall,
    ];

    /// Every kind's name from section 12.1 in lower case, as logs write it
    /// (section 13.2): the name of `kind` is `NAMES[kind as usize]`. These
    /// are fixed identifiers, not player-facing text.
    pub const NAMES: [&'static str; UnitKind::TOTAL] = [
        "striker",
        "sentinel",
        "ranger",
        "scout",
        "bruiser",
        "artillery",
        "chaff",
        "sniper",
        "skirmisher",
        "dragoon",
        "berserker",
        "shield",
        "interceptor",
        "echo",
        "seeder",
        "summoner",
        "thrall",
    ];

    /// The kind that can be bought with number `n`, or `None` when `n` is
    /// above 15: what a plan, a ban list and a stored purchase may name
    /// (R8.22, R8.29). The Thrall's 16 is `None` here.
    pub fn from_number(n: u8) -> Option<UnitKind> {
        UnitKind::ALL.get(usize::from(n)).copied()
    }

    /// The kind of the battle state with number `n`, or `None` when `n` is
    /// above 16: what a unit's `kind` field may hold (section 6.5).
    pub fn from_state_number(n: u8) -> Option<UnitKind> {
        UnitKind::EVERY.get(usize::from(n)).copied()
    }

    /// R21.13: whether the kind is a spawned kind, one with no pack: the
    /// Thrall.
    pub fn is_spawned_kind(self) -> bool {
        self == UnitKind::Thrall
    }

    /// R21.13: the kind whose techs a unit of this kind has its stats and
    /// its rules from: the Summoner for a Thrall, and itself for every other
    /// kind.
    pub fn tech_kind(self) -> UnitKind {
        if self == UnitKind::Thrall {
            UnitKind::Summoner
        } else {
            self
        }
    }

    /// R21.12: whether the kind summons where others attack: its projectile
    /// is "summon". It is never an attacker of R8.11.
    pub(crate) fn summons(self) -> bool {
        unit_stats(self).projectile == Some(ProjectileKind::Summon)
    }

    /// Whether the kind attacks in melee by its row: its projectile is "none"
    /// (section 8.1, domain rule 10). A unit's own answer, which Ranged
    /// Spawns changes for a Thrall, is [`crate::state::BattleState::projectile_of`].
    #[cfg(test)]
    pub(crate) fn is_melee(self) -> bool {
        unit_stats(self).projectile.is_none()
    }

    /// Whether the kind's attack is an instant shot: its projectile is
    /// "instant", and it creates no projectile (R8.11 sub-step 4).
    pub(crate) fn shoots_instantly(self) -> bool {
        unit_stats(self).projectile == Some(ProjectileKind::InstantShot)
    }

    /// Whether the kind's attack is a launch of canisters: its projectile
    /// is "canister", and it creates grounds and no projectile (R17.17).
    pub(crate) fn launches_canisters(self) -> bool {
        unit_stats(self).projectile == Some(ProjectileKind::Canister)
    }

    /// The kind's name from section 12.1 in lower case: its row of
    /// [`UnitKind::NAMES`]. The event log, the balance tool and the sandbox
    /// panel write a kind with it.
    pub fn name(self) -> &'static str {
        UnitKind::NAMES[self as usize]
    }
}

/// The kind of a projectile, with the number the battle state and its digest
/// carry (section 6.5): `kind as u8`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum ProjectileKind {
    /// Number 1.
    Bullet = 1,
    /// Number 2.
    Laser = 2,
    /// Number 3. Interceptors shoot rockets down (R8.7).
    Rocket = 3,
    /// Number 4, the Echo's shot. It is not a rocket, so Interceptors leave
    /// it alone (R8.7, A148).
    Pulse = 4,
    /// The unit table's "instant" (section 12.1): the attack lands at once
    /// and no projectile is created (R8.11), so no projectile of the battle
    /// state has this kind; its 0 is outside the numbers the state carries.
    InstantShot = 0,
    /// The unit table's "canister" (section 12.1): the Seeder's launch
    /// creates grounds and no projectile (R17.17, R17.18), so no projectile
    /// of the battle state has this kind either; its 5 is outside the
    /// numbers the state carries.
    Canister = 5,
    /// The unit table's "summon" (section 12.1): the Summoner attacks
    /// nothing and creates no projectile (R21.12), so no projectile of the
    /// battle state has this kind; its 6 is outside the numbers the state
    /// carries.
    Summon = 6,
}

#[cfg(test)]
mod tests {
    use super::*;

    const IN_NUMBER_ORDER: [UnitKind; 17] = [
        UnitKind::Striker,
        UnitKind::Sentinel,
        UnitKind::Ranger,
        UnitKind::Scout,
        UnitKind::Bruiser,
        UnitKind::Artillery,
        UnitKind::Chaff,
        UnitKind::Sniper,
        UnitKind::Skirmisher,
        UnitKind::Dragoon,
        UnitKind::Berserker,
        UnitKind::Shield,
        UnitKind::Interceptor,
        UnitKind::Echo,
        UnitKind::Seeder,
        UnitKind::Summoner,
        UnitKind::Thrall,
    ];

    #[test]
    fn from_number_covers_zero_to_fifteen_the_kinds_that_can_be_bought() {
        for (number, kind) in IN_NUMBER_ORDER.into_iter().enumerate().take(16) {
            let number = u8::try_from(number).unwrap();
            assert_eq!(UnitKind::from_number(number), Some(kind));
            assert_eq!(kind as u8, number);
        }
    }

    #[test]
    fn from_number_rejects_the_thrall_and_numbers_above_it() {
        assert_eq!(UnitKind::from_number(16), None);
        assert_eq!(UnitKind::from_number(17), None);
        assert_eq!(UnitKind::from_number(255), None);
    }

    #[test]
    fn from_state_number_covers_zero_to_sixteen() {
        for (number, kind) in IN_NUMBER_ORDER.into_iter().enumerate() {
            let number = u8::try_from(number).unwrap();
            assert_eq!(UnitKind::from_state_number(number), Some(kind));
            assert_eq!(kind as u8, number);
            assert_eq!(UnitKind::EVERY[usize::from(number)], kind);
        }
        assert_eq!(UnitKind::from_state_number(17), None);
        assert_eq!(UnitKind::from_state_number(255), None);
    }

    #[test]
    fn exactly_the_six_melee_rows_are_melee() {
        let melee = [
            UnitKind::Sentinel,
            UnitKind::Bruiser,
            UnitKind::Chaff,
            UnitKind::Berserker,
            UnitKind::Shield,
            UnitKind::Thrall,
        ];
        for kind in IN_NUMBER_ORDER {
            assert_eq!(kind.is_melee(), melee.contains(&kind), "{kind:?}");
        }
    }

    #[test]
    fn only_the_sniper_shoots_instantly_and_it_is_not_melee() {
        for kind in IN_NUMBER_ORDER {
            assert_eq!(
                kind.shoots_instantly(),
                kind == UnitKind::Sniper,
                "{kind:?}"
            );
        }
        assert!(!UnitKind::Sniper.is_melee());
    }

    #[test]
    fn the_echo_is_kind_13_named_echo_and_fires_the_pulse() {
        assert_eq!(UnitKind::Echo as u8, 13);
        assert_eq!(UnitKind::NAMES[13], "echo");
        assert_eq!(ProjectileKind::Pulse as u8, 4);
        assert_eq!(
            unit_stats(UnitKind::Echo).projectile,
            Some(ProjectileKind::Pulse)
        );
    }

    #[test]
    fn the_seeder_is_kind_14_named_seeder_and_launches_canisters() {
        assert_eq!(UnitKind::Seeder as u8, 14);
        assert_eq!(UnitKind::NAMES[14], "seeder");
        assert_eq!(
            unit_stats(UnitKind::Seeder).projectile,
            Some(ProjectileKind::Canister)
        );
        for kind in IN_NUMBER_ORDER {
            assert_eq!(
                kind.launches_canisters(),
                kind == UnitKind::Seeder,
                "{kind:?}"
            );
        }
        // It is ranged, and its attack is not an instant shot.
        assert!(!UnitKind::Seeder.is_melee());
        assert!(!UnitKind::Seeder.shoots_instantly());
    }

    /// R21.12 and R21.13: the Summoner is kind 15, the last that can be
    /// bought, and the Thrall kind 16, the spawned kind.
    #[test]
    fn the_summoner_is_kind_15_and_the_thrall_the_spawned_kind_16() {
        assert_eq!(UnitKind::Summoner as u8, 15);
        assert_eq!(UnitKind::Thrall as u8, 16);
        assert_eq!((UnitKind::COUNT, UnitKind::TOTAL), (16, 17));
        assert_eq!(UnitKind::NAMES[15], "summoner");
        assert_eq!(UnitKind::NAMES[16], "thrall");
        assert_eq!(UnitKind::Thrall.name(), "thrall");
        assert_eq!(UnitKind::ALL[15], UnitKind::Summoner);
        assert!(!UnitKind::ALL.contains(&UnitKind::Thrall));
        assert_eq!(UnitKind::EVERY[..16], UnitKind::ALL);
        assert_eq!(ProjectileKind::Summon as u8, 6);
        for kind in IN_NUMBER_ORDER {
            assert_eq!(kind.is_spawned_kind(), kind == UnitKind::Thrall, "{kind:?}");
            assert_eq!(kind.summons(), kind == UnitKind::Summoner, "{kind:?}");
        }
        // The Summoner is ranged by its row, and neither shoots nor launches.
        assert!(!UnitKind::Summoner.is_melee());
        assert!(!UnitKind::Summoner.shoots_instantly());
        assert!(!UnitKind::Summoner.launches_canisters());
    }
}
