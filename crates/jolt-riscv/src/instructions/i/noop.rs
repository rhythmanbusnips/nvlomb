// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// No-operation pseudo-instruction.
    Noop,
    circuit flags: [],
    instruction flags: [IsNoop]
);
