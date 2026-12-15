#![no_main]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use jolt_eval::invariant::field_mul_scalar::FieldMulScalarInvariant;
jolt_eval::fuzz_invariant!(FieldMulScalarInvariant::default());
