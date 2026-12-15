// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use crate::jolt_instruction;

jolt_instruction!(
    /// RV64I LW: load word (32 bits), sign-extended to 64 bits.
    Lw,
    circuit flags: [Load],
    instruction flags: []
);
