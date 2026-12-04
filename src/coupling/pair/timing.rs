use eunomia::RealField;
use horae::{
    subcycling::{SubcycleError, SubcyclePlan},
    time::{Instant, StepSize, TimeError},
};

use crate::{Partition, Substep};

use super::CouplingError;

#[derive(Clone, Copy)]
pub(super) enum TimingError {
    Time(TimeError),
    Subcycle(SubcycleError),
}

impl<T, FirstError, SecondError> From<TimingError> for CouplingError<T, FirstError, SecondError> {
    fn from(error: TimingError) -> Self {
        match error {
            TimingError::Time(error) => Self::Time(error),
            TimingError::Subcycle(error) => Self::Subcycle(error),
        }
    }
}

/// Typed timing shared by all evaluations of one partition in a window.
#[derive(Clone, Copy)]
pub(super) struct WindowTiming<T> {
    step: StepSize<T>,
    endpoint: Instant<T>,
}

impl<T: RealField> WindowTiming<T> {
    pub(super) fn prepare<const SUBSTEPS: usize>(
        start: Instant<T>,
        window: StepSize<T>,
        endpoint: Result<Instant<T>, TimeError>,
    ) -> Result<Self, TimingError> {
        let plan = SubcyclePlan::<SUBSTEPS>::new().map_err(TimingError::Subcycle)?;
        let child = plan.child_step(window).map_err(TimingError::Subcycle)?;
        let endpoint = endpoint.map_err(TimingError::Time)?;
        let step = if SUBSTEPS == 1 {
            endpoint.duration_since(start).map_err(TimingError::Time)?
        } else {
            child
        };
        Ok(Self { step, endpoint })
    }

    pub(super) fn advance<P, FirstError, SecondError, const SUBSTEPS: usize>(
        self,
        partition: &mut P,
        start: Instant<T>,
        state: &mut [T],
        input: &[T],
        partition_error: impl Fn(P::Error) -> CouplingError<T, FirstError, SecondError>,
    ) -> Result<(), CouplingError<T, FirstError, SecondError>>
    where
        P: Partition<T>,
    {
        let mut cursor = start;
        for index in 0..SUBSTEPS {
            let size = if SUBSTEPS != 1 && index + 1 == SUBSTEPS {
                self.endpoint
                    .duration_since(cursor)
                    .map_err(CouplingError::Time)?
            } else {
                self.step
            };
            partition
                .advance(Substep::new(cursor, size, index, SUBSTEPS), state, input)
                .map_err(&partition_error)?;
            cursor = cursor.advance(size).map_err(CouplingError::Time)?;
        }
        Ok(())
    }
}
