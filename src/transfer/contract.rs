use alloc::borrow::Cow;

use super::TransferError;

/// Borrow-preserving interface transfer.
///
/// A transfer may return the source slice directly or populate and borrow the
/// caller-owned scratch slice. The coupling loop therefore needs no implicit
/// allocation.
pub trait Transfer<T>
where
    T: Clone,
{
    /// Required destination dimension for `source_dimension`.
    fn destination_dimension(&self, source_dimension: usize) -> usize;

    /// Whether a coupling workspace must reserve destination-sized scratch.
    ///
    /// A transfer returning `false` must accept an empty scratch slice for
    /// every source it supports. The workspace checks this requirement
    /// before iteration and again immediately before each transfer.
    fn requires_scratch(&self) -> bool {
        true
    }

    /// Transfer `source` into a borrowed result.
    ///
    /// Unless [`requires_scratch`](Self::requires_scratch) returns `false`,
    /// scratch must have exactly the destination dimension. A successful
    /// result must always have the destination dimension.
    ///
    /// # Errors
    ///
    /// Returns a dimensional or value failure without allocating.
    fn transfer<'a>(
        &self,
        source: &'a [T],
        scratch: &'a mut [T],
    ) -> Result<Cow<'a, [T]>, TransferError>;
}
