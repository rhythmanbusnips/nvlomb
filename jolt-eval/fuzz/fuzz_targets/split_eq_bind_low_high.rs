#![no_main]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use jolt_eval::invariant::split_eq_bind::SplitEqBindLowHighInvariant;
jolt_eval::fuzz_invariant!(SplitEqBindLowHighInvariant::default());
