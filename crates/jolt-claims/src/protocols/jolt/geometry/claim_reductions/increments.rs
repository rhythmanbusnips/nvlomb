// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use super::super::super::{JoltCommittedPolynomial, JoltOpeningId, JoltRelationId};

pub fn ram_inc_reduced() -> JoltOpeningId {
    JoltOpeningId::committed(
        JoltCommittedPolynomial::RamInc,
        JoltRelationId::IncClaimReduction,
    )
}

pub fn rd_inc_reduced() -> JoltOpeningId {
    JoltOpeningId::committed(
        JoltCommittedPolynomial::RdInc,
        JoltRelationId::IncClaimReduction,
    )
}
