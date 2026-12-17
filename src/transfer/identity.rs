use alloc::borrow::Cow;

use aequitas::Quantity;

use super::{Transfer, TransferError};

/// Zero-sized identity transfer.
///
/// The source and destination quantities share one dimension, so this policy
/// cannot feed a displacement interface from a traction export.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdentityTransfer;

impl<T, D> Transfer<T, D, D> for IdentityTransfer
where
    T: Clone,
{
    #[inline]
    fn destination_dimension(&self, source_dimension: usize) -> usize {
        source_dimension
    }

    #[inline]
    fn transfer<'a>(
        &self,
        source: &'a [Quantity<T, D>],
        scratch: &'a mut [Quantity<T, D>],
    ) -> Result<Cow<'a, [Quantity<T, D>]>, TransferError> {
        if scratch.len() != source.len() {
            return Err(TransferError::Dimension {
                expected: source.len(),
                actual: scratch.len(),
            });
        }
        Ok(Cow::Borrowed(source))
    }
}
