// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use super::*;

/// Lowers `AMOADD.D` through the shared doubleword AMO template.
///
/// The shared helper loads the old doubleword, stores `old + rs2`, and returns
/// the old value in `rd`.
pub(in crate::expand) fn expand_amoaddd(
    instruction: &SourceInstructionRow,
) -> Result<ExpandedInstructionSequence, ExpansionError> {
    super::shared::expand_amo_d(instruction, SourceInstructionKind::ADD)
}
