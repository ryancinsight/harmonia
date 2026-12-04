//! Interface transfer contracts and static policies.

mod contract;
mod error;
mod identity;
mod index;
mod range;

pub use contract::Transfer;
pub use error::TransferError;
pub use identity::IdentityTransfer;
pub use index::IndexTransfer;
pub use range::RangeTransfer;

fn validate_scratch(expected: usize, actual: usize) -> Result<(), TransferError> {
    if expected == actual {
        Ok(())
    } else {
        Err(TransferError::Dimension { expected, actual })
    }
}
