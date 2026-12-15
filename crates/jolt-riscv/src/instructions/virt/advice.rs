// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Virtual ADVICE: runtime-provided advice value.
    VirtualAdvice,
    circuit flags: [Advice, WriteLookupOutputToRD],
    instruction flags: []
);
