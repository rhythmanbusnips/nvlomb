// free signals: https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Zicsr CSRRCI: atomic CSR read+clear bits from a 5-bit immediate.
    Csrrci
);
