#![no_main]
// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh

use jolt_algebra::bls12_381::Fr;

const MODULUS_HEX: &[u8] = b"73eda753299d7d483339d80809a1d80553bda402fffe5bfeffffffff00000001";

#[path = "shared/from_bytes.rs"]
mod target;
