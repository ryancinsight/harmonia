use aequitas::{Quantity, systems::si::quantities::Time};
use eunomia::RealField;
use horae::{
    subcycling::{SubcycleError, SubcyclePlan},
    time::{Instant, StepSize, TimeError},
};

use crate::{Partition, Substep};

use super::CouplingError;

/// Compact timing shared by fixed-point evaluations of one partition.
pub(super) struct WindowSchedule<T, const SUBSTEPS: usize> {
    span: StepSize<T>,
    endpoint: Instant<T>,
    ratio: u32,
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
        // Preserve the provider's explicit child-duration underflow error.
        plan.child_step(span).map_err(WindowStepError::Subcycle)?;
        let ratio = u32::try_from(plan.ratio())
            .map_err(|_| WindowStepError::Subcycle(SubcycleError::RatioTooLarge))?;
        let endpoint = endpoint.map_err(WindowStepError::Time)?;
        let span = endpoint
            .duration_since(start)
            .map_err(WindowStepError::Time)?;
        let schedule = Self {
            span,
            endpoint,
            ratio,
        };
        schedule.replay(partition, start, state, input)?;
        Ok(schedule)
    }

    #[inline]
    pub(super) fn replay<P: Partition<T>>(
        &self,
        partition: &mut P,
        start: Instant<T>,
        state: &mut [T],
        input: &[Quantity<T, P::InputDim>],
    ) -> Result<(), WindowStepError<P::Error>> {
        if SUBSTEPS == 1 {
            return partition
                .advance(Substep::new(start, self.span, 0, 1), state, input)
                .map_err(WindowStepError::Partition);
        }

        let mut cursor = start;
        let first = *start.as_time().as_base();
        let span = *self.span.as_time().as_base();
        let inverse_ratio = f64::from(self.ratio).recip();
        for (index, ordinal) in (0..SUBSTEPS).zip(1..=self.ratio) {
            let next = if ordinal == self.ratio {
                self.endpoint
            } else {
                // Round each boundary from the original start, never from
                // the previous rounded boundary. Sizes come from that grid.
                let fraction = T::from_f64(f64::from(ordinal) * inverse_ratio);
                Instant::new(Time::from_base(first + span * fraction))
                    .map_err(WindowStepError::Time)?
            };
            if next <= cursor {
                return Err(WindowStepError::Time(TimeError::NoProgress));
            }
            let size = next.duration_since(cursor).map_err(WindowStepError::Time)?;
            partition
                .advance(Substep::new(cursor, size, index, SUBSTEPS), state, input)
                .map_err(WindowStepError::Partition)?;
            cursor = next;
        }
        Ok(())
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
