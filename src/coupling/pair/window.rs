use aequitas::Quantity;
use eunomia::RealField;
use horae::{
    subcycling::{SubcycleError, SubcyclePlan},
    time::{Instant, StepSize, TimeError},
};

use crate::{Partition, Substep};

use super::CouplingError;

/// Validated timing shared by the fixed-point evaluations of one partition.
pub(super) struct WindowSchedule<T, const SUBSTEPS: usize> {
    child: StepSize<T>,
    last: StepSize<T>,
}

impl<T: RealField, const SUBSTEPS: usize> WindowSchedule<T, SUBSTEPS> {
    #[inline]
    pub(super) fn prepare<P: Partition<T>>(
        partition: &mut P,
        start: Instant<T>,
        span: StepSize<T>,
        endpoint: Result<Instant<T>, TimeError>,
        state: &mut [T],
        input: &[Quantity<T, P::InputDim>],
    ) -> Result<Self, WindowStepError<P::Error>> {
        let plan = SubcyclePlan::<SUBSTEPS>::new().map_err(WindowStepError::Subcycle)?;
        let child = plan.child_step(span).map_err(WindowStepError::Subcycle)?;
        let endpoint = endpoint.map_err(WindowStepError::Time)?;
        let cursor = Self::advance_regular(partition, start, child, state, input)?;
        let last = endpoint
            .duration_since(cursor)
            .map_err(WindowStepError::Time)?;
        // Validate the clock before the callback. Replay uses the same
        // cursor and size, so it can reuse this successful check.
        cursor.advance(last).map_err(WindowStepError::Time)?;
        Self::advance_final(partition, cursor, last, state, input)?;
        Ok(Self { child, last })
    }

    #[inline]
    pub(super) fn replay<P: Partition<T>>(
        &self,
        partition: &mut P,
        start: Instant<T>,
        state: &mut [T],
        input: &[Quantity<T, P::InputDim>],
    ) -> Result<(), WindowStepError<P::Error>> {
        let cursor = Self::advance_regular(partition, start, self.child, state, input)?;
        Self::advance_final(partition, cursor, self.last, state, input)
    }

    fn advance_regular<P: Partition<T>>(
        partition: &mut P,
        mut cursor: Instant<T>,
        child: StepSize<T>,
        state: &mut [T],
        input: &[Quantity<T, P::InputDim>],
    ) -> Result<Instant<T>, WindowStepError<P::Error>> {
        for index in 0..SUBSTEPS.saturating_sub(1) {
            let next = cursor.advance(child).map_err(WindowStepError::Time)?;
            partition
                .advance(Substep::new(cursor, child, index, SUBSTEPS), state, input)
                .map_err(WindowStepError::Partition)?;
            cursor = next;
        }
        Ok(cursor)
    }

    fn advance_final<P: Partition<T>>(
        partition: &mut P,
        cursor: Instant<T>,
        last: StepSize<T>,
        state: &mut [T],
        input: &[Quantity<T, P::InputDim>],
    ) -> Result<(), WindowStepError<P::Error>> {
        let final_index = SUBSTEPS.saturating_sub(1);
        partition
            .advance(
                Substep::new(cursor, last, final_index, SUBSTEPS),
                state,
                input,
            )
            .map_err(WindowStepError::Partition)
    }
}

pub(super) enum WindowStepError<E> {
    Time(TimeError),
    Subcycle(SubcycleError),
    Partition(E),
}

impl<E> WindowStepError<E> {
    pub(super) fn into_coupling<T, FirstError, SecondError>(
        self,
        wrap: fn(E) -> CouplingError<T, FirstError, SecondError>,
    ) -> CouplingError<T, FirstError, SecondError> {
        match self {
            Self::Time(error) => CouplingError::Time(error),
            Self::Subcycle(error) => CouplingError::Subcycle(error),
            Self::Partition(error) => wrap(error),
        }
    }
}
