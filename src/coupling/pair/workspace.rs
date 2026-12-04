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
    first: PartitionDimensions,
    second: PartitionDimensions,
    needs_scratch: [bool; 2],
}

struct PartitionDimensions {
    state: usize,
    input: usize,
    output: usize,
}

#[derive(Clone, Copy)]
pub(super) struct TransferRoles {
    destination: &'static str,
    scratch: &'static str,
    pub(super) result: &'static str,
}

pub(super) const FIRST_TO_SECOND: TransferRoles = TransferRoles {
    destination: "first-to-second transfer destination",
    scratch: "first-to-second transfer scratch",
    result: "first-to-second transfer result",
};

pub(super) const SECOND_TO_FIRST: TransferRoles = TransferRoles {
    destination: "second-to-first transfer destination",
    scratch: "second-to-first transfer scratch",
    result: "second-to-first transfer result",
};

pub(super) struct PartitionBuffers<'a, T> {
    pub(super) work: &'a mut [T],
    pub(super) output: &'a mut [T],
    pub(super) guess: &'a mut [T],
    pub(super) transfer: &'a mut [T],
}

impl PartitionDimensions {
    fn storage_len(&self, scratch: usize) -> Option<usize> {
        self.state
            .checked_add(self.output)?
            .checked_add(self.input)?
            .checked_add(scratch)
    }

    fn split<'a, T>(
        &self,
        storage: &'a mut [T],
        scratch: usize,
    ) -> (PartitionBuffers<'a, T>, &'a mut [T]) {
        let (work, storage) = storage.split_at_mut(self.state);
        let (output, storage) = storage.split_at_mut(self.output);
        let (guess, storage) = storage.split_at_mut(self.input);
        let (transfer, rest) = storage.split_at_mut(scratch);
        (
            PartitionBuffers {
                work,
                output,
                guess,
                transfer,
            },
            rest,
        )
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
    pub(super) fn validate_for_model<M>(
        &self,
        model: &M,
    ) -> Result<
        (),
        CouplingError<T, <M::First as Partition<T>>::Error, <M::Second as Partition<T>>::Error>,
    >
    where
        M: PairModel<T>,
    {
        for (role, expected, actual) in [
            (
                "first workspace state",
                model.first().state_dimension(),
                self.first.state,
            ),
            (
                "second workspace state",
                model.second().state_dimension(),
                self.second.state,
            ),
            (
                "first workspace input",
                model.first().input_dimension(),
                self.first.input,
            ),
            (
                "second workspace input",
                model.second().input_dimension(),
                self.second.input,
            ),
            (
                "first workspace output",
                model.first().output_dimension(),
                self.first.output,
            ),
            (
                "second workspace output",
                model.second().output_dimension(),
                self.second.output,
            ),
        ] {
            validate_dimension(role, expected, actual)?;
        }
        validate_transfer(
            FIRST_TO_SECOND,
            model.first_to_second(),
            self.first.output,
            self.second.input,
            scratch_dimension(self.needs_scratch[1], self.second.input),
        )?;
        validate_transfer(
            SECOND_TO_FIRST,
            model.second_to_first(),
            self.second.output,
            self.first.input,
            scratch_dimension(self.needs_scratch[0], self.first.input),
        )?;
        Ok(())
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

        let first_to_second = model.first_to_second();
        let second_transfer = first_to_second.destination_dimension(first_output);
        if second_transfer != second_input {
            return Err(WorkspaceError::TransferDimension {
                role: "first-to-second transfer",
                transfer: second_transfer,
                input: second_input,
            });
        }
        let second_to_first = model.second_to_first();
        let first_transfer = second_to_first.destination_dimension(second_output);
        if first_transfer != first_input {
            return Err(WorkspaceError::TransferDimension {
                role: "second-to-first transfer",
                transfer: first_transfer,
                input: first_input,
            });
        }

        let first = PartitionDimensions {
            state: first_state,
            input: first_input,
            output: first_output,
        };
        let second = PartitionDimensions {
            state: second_state,
            input: second_input,
            output: second_output,
        };
        let needs_scratch = [
            second_to_first.requires_scratch(),
            first_to_second.requires_scratch(),
        ];
        let entries = first
            .storage_len(scratch_dimension(needs_scratch[0], first_input))
            .zip(second.storage_len(scratch_dimension(needs_scratch[1], second_input)))
            .and_then(|(first, second)| first.checked_add(second))
            .ok_or(WorkspaceError::CapacityOverflow)?;
        Layout::array::<T>(entries).map_err(|_| WorkspaceError::CapacityOverflow)?;
        Ok(Self {
            storage: vec![<T as NumericElement>::ZERO; entries].into_boxed_slice(),
            first,
            second,
            needs_scratch,
        })
    }

    pub(super) fn buffers(&mut self) -> [PartitionBuffers<'_, T>; 2] {
        let (first, rest) = self.first.split(
            &mut self.storage,
            scratch_dimension(self.needs_scratch[0], self.first.input),
        );
        let (second, _) = self.second.split(
            rest,
            scratch_dimension(self.needs_scratch[1], self.second.input),
        );
        [first, second]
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
    roles: TransferRoles,
    policy: &Policy,
    source_dimension: usize,
    destination_dimension: usize,
    scratch_capacity: usize,
) -> Result<usize, CouplingError<T, FirstError, SecondError>>
where
    T: Clone,
    Policy: Transfer<T>,
{
    validate_dimension(
        roles.destination,
        destination_dimension,
        policy.destination_dimension(source_dimension),
    )?;
    let required = scratch_dimension(policy.requires_scratch(), destination_dimension);
    if required > scratch_capacity {
        return Err(CouplingError::Dimension {
            role: roles.scratch,
            expected: required,
            actual: scratch_capacity,
        });
    }
    Ok(required)
}

fn scratch_dimension(requires_scratch: bool, destination_dimension: usize) -> usize {
    if requires_scratch {
        destination_dimension
    } else {
        0
    }
}
