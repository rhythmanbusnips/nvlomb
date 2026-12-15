#![no_main]
// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh

use jolt_algebra::bls12_381::{Fr, WideAccumulator};

#[path = "shared/wide_accumulator_fmadd.rs"]
mod target;
