//! The Seeder's canisters and the grounds they lay (SPECS.md rules R17.17 to
//! R17.21; A159), the grounds that cards create (R20.29, R20.30), and the
//! acid of a dead spawn (R21.17).
//!
//! A canister is a ground from the moment it is fired: [`canister`] has the
//! launch of step 6 and the count-down at the end of step 7, [`standing`]
//! what a ground does in step 4 to the units that stand on it, and [`cards`]
//! the grounds that a pulse, a shell, a dead Chaff or a dead spawn leaves.

mod canister;
mod cards;
mod standing;

pub(crate) use canister::count_down_grounds;
pub(crate) use canister::launch_canisters;
pub(crate) use canister::units_to_pick_from;
pub(crate) use cards::leave_acid;
pub(crate) use cards::leave_splash_ground;
pub(crate) use cards::leave_toxic_pool;
pub(crate) use standing::OnGround;
pub(crate) use standing::mark_units_on_grounds;
pub(crate) use standing::stand_on_acid;
pub(crate) use standing::stand_on_grounds;
