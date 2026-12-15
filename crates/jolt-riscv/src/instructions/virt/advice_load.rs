// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Virtual ADVICE_LOAD: advice-tape read.
    VirtualAdviceLoad,
    circuit flags: [Advice, WriteLookupOutputToRD],
    instruction flags: []
);
