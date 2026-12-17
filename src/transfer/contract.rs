use alloc::borrow::Cow;

use aequitas::Quantity;

use super::TransferError;

/// Borrow-preserving interface transfer.
///
/// `DIn` is the quantity dimension of the source interface and `DOut` is the
/// dimension written for the receiving partition. A transfer may return the
/// source slice directly only when those dimensions are the same, or populate
/// and borrow the caller-owned scratch slice. The coupling loop therefore
/// needs no implicit allocation.
pub trait Transfer<T, DIn, DOut = DIn>
where
    T: Clone,
{
    /// Required destination dimension for `source_dimension`.
    fn destination_dimension(&self, source_dimension: usize) -> usize;

    /// Transfer `source` into a borrowed result.
    ///
    /// The caller must provide scratch storage with exactly the destination
    /// dimension, even when an implementation can return a borrowed source
    /// directly. A successful result must have that same dimension. This keeps
    /// every transfer boundary validated consistently.
    ///
    /// # Errors
    ///
    /// Returns a dimensional or value failure without allocating.
    fn transfer<'a>(
        &self,
        source: &'a [Quantity<T, DIn>],
        scratch: &'a mut [Quantity<T, DOut>],
    ) -> Result<Cow<'a, [Quantity<T, DOut>]>, TransferError>;
}
