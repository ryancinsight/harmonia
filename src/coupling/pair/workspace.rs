use alloc::{boxed::Box, vec};
use core::alloc::Layout;
use eunomia::NumericElement;

use crate::{PairModel, Partition, Transfer};

use super::{CouplingError, WorkspaceError};

/// Reusable fixed-size storage for one pair model.
///
/// [`for_model`](Self::for_model) allocates one backing slice. Window solves
/// borrow disjoint views of its state and interface buffers.
pub struct PairWorkspace<T> {
    storage: Box<[T]>,
    first_state: usize,
    first: InterfaceDimensions,
    second: InterfaceDimensions,
}

struct InterfaceDimensions {
    input: usize,
    output: usize,
}

pub(super) struct PartitionBuffers<'a, T> {
    pub(super) work: &'a mut [T],
    pub(super) output: &'a mut [T],
    pub(super) guess: &'a mut [T],
    pub(super) transfer: &'a mut [T],
}

impl InterfaceDimensions {
    fn storage_len(&self) -> Option<usize> {
        self.output.checked_add(self.input.checked_mul(2)?)
    }

    fn split<'a, T>(&self, storage: &'a mut [T]) -> ([&'a mut [T]; 3], &'a mut [T]) {
        let (output, storage) = storage.split_at_mut(self.output);
        let (guess, storage) = storage.split_at_mut(self.input);
        let (transfer, rest) = storage.split_at_mut(self.input);
        ([output, guess, transfer], rest)
    }
}

impl<'a, T> PartitionBuffers<'a, T> {
    fn new(work: &'a mut [T], [output, guess, transfer]: [&'a mut [T]; 3]) -> Self {
        Self {
            work,
            output,
            guess,
            transfer,
        }
    }
}

impl<T> PairWorkspace<T>
where
    T: NumericElement,
{
    #[expect(
        clippy::type_complexity,
        reason = "the error preserves both partition-specific failure types"
    )]
    pub(super) fn buffers_for_model<M>(
        &mut self,
        model: &M,
    ) -> Result<
        [PartitionBuffers<'_, T>; 2],
        CouplingError<T, <M::First as Partition<T>>::Error, <M::Second as Partition<T>>::Error>,
    >
    where
        M: PairModel<T>,
    {
        let (first_work, rest) = self.storage.split_at_mut(self.first_state);
        let (first_interface, rest) = self.first.split(rest);
        // Construction allocates the exact layout. The second state occupies
        // the remainder, so its length does not need a separate field.
        let (second_interface, second_work) = self.second.split(rest);
        let first = PartitionBuffers::new(first_work, first_interface);
        let second = PartitionBuffers::new(second_work, second_interface);
        for (role, expected, actual) in [
            (
                "first workspace state",
                model.first().state_dimension(),
                first.work.len(),
            ),
            (
                "second workspace state",
                model.second().state_dimension(),
                second.work.len(),
            ),
            (
                "first workspace input",
                model.first().input_dimension(),
                first.guess.len(),
            ),
            (
                "second workspace input",
                model.second().input_dimension(),
                second.guess.len(),
            ),
            (
                "first workspace output",
                model.first().output_dimension(),
                first.output.len(),
            ),
            (
                "second workspace output",
                model.second().output_dimension(),
                second.output.len(),
            ),
        ] {
            validate_dimension(role, expected, actual)?;
        }
        validate_transfer(
            "first-to-second transfer destination",
            model.first_to_second(),
            first.output.len(),
            second.transfer.len(),
        )?;
        validate_transfer(
            "second-to-first transfer destination",
            model.second_to_first(),
            second.output.len(),
            first.transfer.len(),
        )?;
        Ok([first, second])
    }

    /// Allocate and validate storage for `model`.
    ///
    /// # Errors
    ///
    /// Returns a zero or incompatible transfer dimension, or a capacity
    /// overflow if the combined layout cannot fit in a slice.
    pub fn for_model<M>(model: &M) -> Result<Self, WorkspaceError>
    where
        M: PairModel<T>,
    {
        let first_state = model.first().state_dimension();
        let second_state = model.second().state_dimension();
        let first_input = model.first().input_dimension();
        let second_input = model.second().input_dimension();
        let first_output = model.first().output_dimension();
        let second_output = model.second().output_dimension();

        for (role, dimension) in [
            ("first state", first_state),
            ("second state", second_state),
            ("first input", first_input),
            ("second input", second_input),
            ("first output", first_output),
            ("second output", second_output),
        ] {
            if dimension == 0 {
                return Err(WorkspaceError::ZeroDimension { role });
            }
        }

        let second_transfer = model.first_to_second().destination_dimension(first_output);
        if second_transfer != second_input {
            return Err(WorkspaceError::TransferDimension {
                role: "first-to-second transfer",
                transfer: second_transfer,
                input: second_input,
            });
        }
        let first_transfer = model.second_to_first().destination_dimension(second_output);
        if first_transfer != first_input {
            return Err(WorkspaceError::TransferDimension {
                role: "second-to-first transfer",
                transfer: first_transfer,
                input: first_input,
            });
        }

        let first = InterfaceDimensions {
            input: first_input,
            output: first_output,
        };
        let second = InterfaceDimensions {
            input: second_input,
            output: second_output,
        };
        let entries = first
            .storage_len()
            .zip(second.storage_len())
            .and_then(|(first, second)| {
                first
                    .checked_add(second)?
                    .checked_add(first_state)?
                    .checked_add(second_state)
            })
            .ok_or(WorkspaceError::CapacityOverflow)?;
        Layout::array::<T>(entries).map_err(|_| WorkspaceError::CapacityOverflow)?;
        Ok(Self {
            storage: vec![<T as NumericElement>::ZERO; entries].into_boxed_slice(),
            first_state,
            first,
            second,
        })
    }
}

pub(super) fn validate_dimension<T, FirstError, SecondError>(
    role: &'static str,
    expected: usize,
    actual: usize,
) -> Result<(), CouplingError<T, FirstError, SecondError>> {
    if expected == actual {
        Ok(())
    } else {
        Err(CouplingError::Dimension {
            role,
            expected,
            actual,
        })
    }
}

pub(super) fn validate_transfer<T, FirstError, SecondError, Policy>(
    role: &'static str,
    policy: &Policy,
    source_dimension: usize,
    scratch_dimension: usize,
) -> Result<(), CouplingError<T, FirstError, SecondError>>
where
    T: Clone,
    Policy: Transfer<T>,
{
    validate_dimension(
        role,
        scratch_dimension,
        policy.destination_dimension(source_dimension),
    )
}
