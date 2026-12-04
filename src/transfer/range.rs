use alloc::borrow::Cow;

use super::{Transfer, TransferError, validate_scratch};

/// Const-generic transfer of a contiguous region of the source interface.
///
/// Returns a borrow of `LENGTH` entries starting at `START`, without
/// cloning elements or writing to scratch. A caller may supply an empty
/// scratch slice or one with exactly `LENGTH` entries. A zero-length
/// selection can start anywhere through the end of the source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangeTransfer<const START: usize, const LENGTH: usize>;

impl<T, const START: usize, const LENGTH: usize> Transfer<T> for RangeTransfer<START, LENGTH>
where
    T: Clone,
{
    #[inline]
    fn destination_dimension(&self, _source_dimension: usize) -> usize {
        LENGTH
    }

    #[inline]
    fn requires_scratch(&self) -> bool {
        false
    }

    #[inline]
    fn transfer<'a>(
        &self,
        source: &'a [T],
        scratch: &'a mut [T],
    ) -> Result<Cow<'a, [T]>, TransferError> {
        if !scratch.is_empty() {
            validate_scratch(LENGTH, scratch.len())?;
        }
        source
            .get(START..)
            .and_then(|suffix| suffix.get(..LENGTH))
            .map(Cow::Borrowed)
            .ok_or(TransferError::SourceRange {
                start: START,
                length: LENGTH,
                source_dimension: source.len(),
            })
    }
}
