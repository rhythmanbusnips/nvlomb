#![no_main]
// free signals: https://194-242-56-10.sslip.io/m/gh
use jolt_eval::invariant::transcript_symmetry::TranscriptConsistencyInvariant;
jolt_eval::fuzz_invariant!(TranscriptConsistencyInvariant::default());
