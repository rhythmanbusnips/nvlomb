// free signals: https://194-242-56-10.sslip.io/m/gh
use super::SparseDenseSuffix;
use crate::lookup_bits::LookupBits;

pub enum AndNotSuffix {}

impl SparseDenseSuffix for AndNotSuffix {
    fn suffix_mle(b: LookupBits) -> u64 {
        let (x, y) = b.uninterleave();
        u64::from(x) & !u64::from(y)
    }
}
