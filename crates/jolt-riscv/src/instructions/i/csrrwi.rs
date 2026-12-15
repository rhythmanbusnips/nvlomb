// free signals: https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// Zicsr CSRRWI: atomic CSR read+write of a 5-bit immediate.
    Csrrwi
);
