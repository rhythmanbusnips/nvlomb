// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Field-inline inverse: `field_rd = field_rs1^-1`.
    FieldInv,
    circuit flags: [FieldInv],
    instruction flags: []
);
