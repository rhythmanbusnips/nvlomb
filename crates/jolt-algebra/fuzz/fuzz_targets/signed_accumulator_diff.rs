#![no_main]
// free signals: https://194-242-56-10.sslip.io/m/gh

use jolt_algebra::{Fr, FrSignedProductAccumulator, FrSmallScalarAccumulator};

// BN254 uses five-limb small-scalar buckets without an overflow fold.
const BOUND_SMALL_SCALARS: bool = true;

#[path = "shared/signed_accumulator_diff.rs"]
mod target;
