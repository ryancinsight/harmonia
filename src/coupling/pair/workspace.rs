use aequitas::Quantity;
use core::alloc::Layout;
use eunomia::NumericElement;
use mnemosyne::RegionSlice;

use crate::{PairModel, Partition, Transfer};

use super::{CouplingError, WorkspaceError};

/// Reusable fixed-size storage for one pair model.
///
/// [`for_model`](Self::for_model) allocates one buffer per state and per
/// interface role. States stay bare scalars because a partition's internal
/// state is not one interface quantity. Each interface buffer is an Aequitas
/// quantity of that direction's dimension. Distinct dimensions cannot share
/// one slice in safe code, so the buffers are separate allocations; each
/// quantity is the same size as its scalar, and a solve borrows them without
/// allocating again.
pub struct PairWorkspace<T, FirstIn, FirstOut, SecondIn, SecondOut> {
    first_state: RegionSlice<T>,
    second_state: RegionSlice<T>,
    first_output: RegionSlice<Quantity<T, FirstOut>>,
    first_guess: RegionSlice<Quantity<T, FirstIn>>,
    first_transfer: RegionSlice<Quantity<T, FirstIn>>,
    second_output: RegionSlice<Quantity<T, SecondOut>>,
    second_guess: RegionSlice<Quantity<T, SecondIn>>,
    second_transfer: RegionSlice<Quantity<T, SecondIn>>,
    /// Base-scalar copies of the two current interfaces and their candidates.
    ///
    /// Relaxation kernels run on these scalars. The quantity buffers above
    /// remain the stored interface, and each update projects into this scratch
    /// once.
    relax_scratch: RegionSlice<T>,
}

pub(super) struct PairBuffers<'a, T, FirstIn, FirstOut, SecondIn, SecondOut> {
    pub(super) first_work: &'a mut [T],
    pub(super) first_output: &'a mut [Quantity<T, FirstOut>],
    pub(super) first_guess: &'a mut [Quantity<T, FirstIn>],
    pub(super) first_transfer: &'a mut [Quantity<T, FirstIn>],
    pub(super) second_work: &'a mut [T],
    pub(super) second_output: &'a mut [Quantity<T, SecondOut>],
    pub(super) second_guess: &'a mut [Quantity<T, SecondIn>],
    pub(super) second_transfer: &'a mut [Quantity<T, SecondIn>],
    pub(super) relax_scratch: &'a mut [T],
}

impl<T, FirstIn, FirstOut, SecondIn, SecondOut>
    PairWorkspace<T, FirstIn, FirstOut, SecondIn, SecondOut>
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
        PairBuffers<'_, T, FirstIn, FirstOut, SecondIn, SecondOut>,
        CouplingError<T, <M::First as Partition<T>>::Error, <M::Second as Partition<T>>::Error>,
    >
    where
        M: PairModel<T>,
        M::First: Partition<T, InputDim = FirstIn, OutputDim = FirstOut>,
        M::Second: Partition<T, InputDim = SecondIn, OutputDim = SecondOut>,
    {
        let buffers = PairBuffers {
            first_work: &mut self.first_state,
            first_output: &mut self.first_output,
            first_guess: &mut self.first_guess,
            first_transfer: &mut self.first_transfer,
            second_work: &mut self.second_state,
            second_output: &mut self.second_output,
            second_guess: &mut self.second_guess,
            second_transfer: &mut self.second_transfer,
            relax_scratch: &mut self.relax_scratch,
        };
        for (role, expected, actual) in [
            (
                "first workspace state",
                model.first().state_dimension(),
                buffers.first_work.len(),
            ),
            (
                "second workspace state",
                model.second().state_dimension(),
                buffers.second_work.len(),
            ),
            (
                "first workspace input",
                model.first().input_dimension(),
                buffers.first_guess.len(),
            ),
            (
                "second workspace input",
                model.second().input_dimension(),
                buffers.second_guess.len(),
            ),
            (
                "first workspace output",
                model.first().output_dimension(),
                buffers.first_output.len(),
            ),
            (
                "second workspace output",
                model.second().output_dimension(),
                buffers.second_output.len(),
            ),
        ] {
            validate_dimension(role, expected, actual)?;
        }
        validate_transfer(
            "first-to-second transfer destination",
            model.first_to_second(),
            buffers.first_output.len(),
            buffers.second_transfer.len(),
        )?;
        validate_transfer(
            "second-to-first transfer destination",
            model.second_to_first(),
            buffers.second_output.len(),
            buffers.first_transfer.len(),
        )?;
        Ok(buffers)
    }

    /// Allocate and validate storage for `model`.
    ///
    /// # Errors
    ///
    /// Returns a zero or incompatible transfer dimension, or a capacity
    /// overflow if any buffer cannot fit in a slice.
    pub fn for_model<M>(model: &M) -> Result<Self, WorkspaceError>
    where
        M: PairModel<T>,
        M::First: Partition<T, InputDim = FirstIn, OutputDim = FirstOut>,
        M::Second: Partition<T, InputDim = SecondIn, OutputDim = SecondOut>,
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

        let relax_entries = first_input
            .checked_add(second_input)
            .and_then(|interfaces| interfaces.checked_mul(2))
            .ok_or(WorkspaceError::CapacityOverflow)?;
        let entries = [
            first_state,
            second_state,
            first_output,
            first_input,
            first_input,
            second_output,
            second_input,
            second_input,
            relax_entries,
        ]
        .into_iter()
        .try_fold(0_usize, usize::checked_add)
        .ok_or(WorkspaceError::CapacityOverflow)?;
        Layout::array::<T>(entries).map_err(|_| WorkspaceError::CapacityOverflow)?;
        let zero = <T as NumericElement>::ZERO;
        Ok(Self {
            first_state: RegionSlice::from_fn(first_state, |_| zero),
            second_state: RegionSlice::from_fn(second_state, |_| zero),
            first_output: quantity_buffer(first_output),
            first_guess: quantity_buffer(first_input),
            first_transfer: quantity_buffer(first_input),
            second_output: quantity_buffer(second_output),
            second_guess: quantity_buffer(second_input),
            second_transfer: quantity_buffer(second_input),
            relax_scratch: RegionSlice::from_fn(relax_entries, |_| zero),
        })
    }
}

fn quantity_buffer<T, D>(len: usize) -> RegionSlice<Quantity<T, D>>
where
    T: NumericElement,
{
    RegionSlice::from_fn(len, |_| Quantity::from_base(<T as NumericElement>::ZERO))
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

pub(super) fn validate_transfer<T, DIn, DOut, FirstError, SecondError, Policy>(
    role: &'static str,
    policy: &Policy,
    source_dimension: usize,
    scratch_dimension: usize,
) -> Result<(), CouplingError<T, FirstError, SecondError>>
where
    T: Clone,
    Policy: Transfer<T, DIn, DOut>,
{
    validate_dimension(
        role,
        scratch_dimension,
        policy.destination_dimension(source_dimension),
    )
}
