// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Assert that a field register is zero without modifying either register file.
    FieldAssertZero,
    circuit flags: [FieldAssertZero],
    instruction flags: []
);
