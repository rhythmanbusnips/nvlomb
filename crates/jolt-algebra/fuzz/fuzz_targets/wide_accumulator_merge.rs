#![no_main]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh

use jolt_algebra::{Fr, WideAccumulator};

#[path = "shared/wide_accumulator_merge.rs"]
mod target;
