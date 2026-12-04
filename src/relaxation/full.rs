use eunomia::NumericElement;

use super::{Relaxation, RelaxationError, slice::copy_pair_slices};

/// Zero-sized full fixed-point update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FullRelaxation;

impl<T> Relaxation<T> for FullRelaxation
where
    T: NumericElement,
{
    fn update_pair(
        &mut self,
        first_current: &mut [T],
        first_candidate: &[T],
        second_current: &mut [T],
        second_candidate: &[T],
    ) -> Result<(), RelaxationError> {
        copy_pair_slices::<false, _>(
            first_current,
            first_candidate,
            second_current,
            second_candidate,
        )
    }
}
