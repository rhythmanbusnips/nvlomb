// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use super::shared::AccessWidth;
use super::*;

/// Lowers word store `SW` through the shared floor-addressed
/// read-modify-write of the containing doubleword.
pub(in crate::expand) fn expand_sw(
    instruction: &SourceInstructionRow,
) -> Result<ExpandedInstructionSequence, ExpansionError> {
    super::shared::expand_narrow_store(instruction, AccessWidth::Word)
}
