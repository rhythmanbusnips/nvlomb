// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Virtual XOR then rotate right by 16 bits.
    VirtualXorRot16,
    circuit flags: [WriteLookupOutputToRD],
    instruction flags: [LeftOperandIsRs1Value, RightOperandIsRs2Value]
);
