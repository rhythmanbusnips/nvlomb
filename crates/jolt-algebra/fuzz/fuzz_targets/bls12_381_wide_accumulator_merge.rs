#![no_main]
// free signals: https://194-242-56-10.sslip.io/m/gh

use jolt_algebra::bls12_381::{Fr, WideAccumulator};

#[path = "shared/wide_accumulator_merge.rs"]
mod target;
