// free signals: https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// RV64I LD: load doubleword (64 bits). Identity operation.
    Ld,
    circuit flags: [Load],
    instruction flags: [RightOperandIsRdWriteValue]
);
