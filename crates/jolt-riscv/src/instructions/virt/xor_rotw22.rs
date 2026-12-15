// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Virtual XOR then rotate right word by 22 bits.
    VirtualXorRotW22,
    circuit flags: [WriteLookupOutputToRD],
    instruction flags: [LeftOperandIsRs1Value, RightOperandIsRs2Value]
);
