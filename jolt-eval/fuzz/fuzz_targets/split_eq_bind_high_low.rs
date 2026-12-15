#![no_main]
// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use jolt_eval::invariant::split_eq_bind::SplitEqBindHighLowInvariant;
jolt_eval::fuzz_invariant!(SplitEqBindHighLowInvariant::default());
