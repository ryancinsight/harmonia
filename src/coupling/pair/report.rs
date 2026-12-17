use athena_core::NoObserver;

/// One interface's unrelaxed defect and the threshold it was judged against.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterfaceSample<T> {
    /// Euclidean norm of this interface's unrelaxed fixed-point defect.
    pub residual_norm: T,
    /// Athena threshold computed from this interface's candidate norm.
    pub threshold: T,
}

impl<T> InterfaceSample<T> {
    pub(crate) const fn new(residual_norm: T, threshold: T) -> Self {
        Self {
            residual_norm,
            threshold,
        }
    }
}

/// Successful coupling-window outcome.
///
/// Convergence requires every interface to meet its own criterion. The two
/// samples are therefore not a single mixed-dimension norm.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CouplingReport<T> {
    /// Completed fixed-point iterations.
    pub iterations: usize,
    /// First partition's incoming interface.
    pub first: InterfaceSample<T>,
    /// Second partition's incoming interface.
    pub second: InterfaceSample<T>,
    /// First-partition substeps per fixed-point iteration.
    pub first_substeps: usize,
    /// Second-partition substeps per fixed-point iteration.
    pub second_substeps: usize,
}

impl<T> CouplingReport<T> {
    pub(crate) const fn new(
        iterations: usize,
        first: InterfaceSample<T>,
        second: InterfaceSample<T>,
        first_substeps: usize,
        second_substeps: usize,
    ) -> Self {
        Self {
            iterations,
            first,
            second,
            first_substeps,
            second_substeps,
        }
    }
}

/// Both interface samples at one convergence check.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairIterationState<T> {
    /// One-based iteration number.
    pub iteration: usize,
    /// First partition's incoming interface.
    pub first: InterfaceSample<T>,
    /// Second partition's incoming interface.
    pub second: InterfaceSample<T>,
}

impl<T> PairIterationState<T> {
    pub(crate) const fn new(
        iteration: usize,
        first: InterfaceSample<T>,
        second: InterfaceSample<T>,
    ) -> Self {
        Self {
            iteration,
            first,
            second,
        }
    }
}

/// Observer for the two interface residuals of one coupling iteration.
///
/// Athena still owns the scalar convergence policy. Harmonia reports one
/// sample per interface because those residuals are not the same quantity.
pub trait PairObserver<T> {
    /// Observe one scheduled convergence check.
    fn observe(&mut self, state: PairIterationState<T>);
}

impl<T> PairObserver<T> for NoObserver {
    #[inline]
    fn observe(&mut self, _state: PairIterationState<T>) {}
}
