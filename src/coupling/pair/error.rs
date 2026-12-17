use core::fmt;

use horae::{subcycling::SubcycleError, time::TimeError};

use super::report::InterfaceSample;
use crate::{RelaxationError, TransferError};

/// Invalid pair-workspace construction.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceError {
    /// A partition reported a zero-sized state or interface.
    ZeroDimension {
        /// Dimension role.
        role: &'static str,
    },
    /// A transfer's destination does not match the receiving partition input.
    TransferDimension {
        /// Directed transfer role.
        role: &'static str,
        /// Transfer destination entries.
        transfer: usize,
        /// Receiving input entries.
        input: usize,
    },
    /// The combined state and interface buffers cannot fit in one slice.
    CapacityOverflow,
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroDimension { role } => {
                write!(formatter, "{role} dimension must be positive")
            }
            Self::TransferDimension {
                role,
                transfer,
                input,
            } => write!(
                formatter,
                "{role} destination dimension {transfer} does not match receiving input {input}"
            ),
            Self::CapacityOverflow => formatter.write_str("pair workspace capacity overflow"),
        }
    }
}

impl core::error::Error for WorkspaceError {}

/// Pair-construction failure.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairConstructionError {
    /// Workspace dimensions are invalid.
    Workspace(WorkspaceError),
    /// A const-generic subcycle plan is invalid.
    Subcycle(SubcycleError),
}

impl fmt::Display for PairConstructionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Workspace(error) => write!(formatter, "invalid pair workspace: {error}"),
            Self::Subcycle(error) => write!(formatter, "invalid pair subcycle plan: {error}"),
        }
    }
}

impl core::error::Error for PairConstructionError {}

/// Transactional pair-coupling failure.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum CouplingError<T, FirstError, SecondError> {
    /// A caller slice, workspace, or transfer result has an incompatible dimension.
    Dimension {
        /// Role of the incompatible dimension.
        role: &'static str,
        /// Required entries.
        expected: usize,
        /// Supplied entries.
        actual: usize,
    },
    /// Typed time construction or advancement failed.
    Time(TimeError),
    /// Const-generic subcycle plan or child step is invalid.
    Subcycle(SubcycleError),
    /// Directed interface transfer failed.
    Transfer(TransferError),
    /// Interface relaxation failed.
    Relaxation(RelaxationError),
    /// First partition failed.
    First(FirstError),
    /// Second partition failed.
    Second(SecondError),
    /// A fixed-point metric became non-finite.
    NonFiniteMetric,
    /// The two policies do not share one iteration schedule.
    ///
    /// Absolute and relative tolerances may differ. The iteration budget and
    /// the check interval are properties of the shared loop, so they must
    /// match.
    PolicySchedule {
        /// Iterations allowed by the first policy.
        first_iterations: usize,
        /// Iterations allowed by the second policy.
        second_iterations: usize,
        /// Check interval of the first policy.
        first_interval: usize,
        /// Check interval of the second policy.
        second_interval: usize,
    },
    /// Athena's iteration budget was exhausted without convergence.
    NotConverged {
        /// Completed fixed-point iterations.
        iterations: usize,
        /// First interface's final checked defect.
        first: InterfaceSample<T>,
        /// Second interface's final checked defect.
        second: InterfaceSample<T>,
    },
}

impl<T, FirstError, SecondError> fmt::Display for CouplingError<T, FirstError, SecondError>
where
    T: fmt::Display,
    FirstError: fmt::Display,
    SecondError: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dimension {
                role,
                expected,
                actual,
            } => write!(
                formatter,
                "{role} dimension mismatch: expected {expected}, received {actual}"
            ),
            Self::Time(error) => write!(formatter, "coupling time failure: {error}"),
            Self::Subcycle(error) => write!(formatter, "coupling subcycle failure: {error}"),
            Self::Transfer(error) => write!(formatter, "coupling transfer failure: {error}"),
            Self::Relaxation(error) => write!(formatter, "coupling relaxation failure: {error}"),
            Self::First(error) => write!(formatter, "first partition failed: {error}"),
            Self::Second(error) => write!(formatter, "second partition failed: {error}"),
            Self::NonFiniteMetric => formatter.write_str("coupling metric became non-finite"),
            Self::PolicySchedule {
                first_iterations,
                second_iterations,
                first_interval,
                second_interval,
            } => write!(
                formatter,
                "coupling policies disagree on the iteration schedule: {first_iterations} iterations every {first_interval} versus {second_iterations} iterations every {second_interval}"
            ),
            Self::NotConverged {
                iterations,
                first,
                second,
            } => write!(
                formatter,
                "coupling did not converge in {iterations} iterations: first residual {}, threshold {}; second residual {}, threshold {}",
                first.residual_norm, first.threshold, second.residual_norm, second.threshold
            ),
        }
    }
}

impl<T, FirstError, SecondError> core::error::Error for CouplingError<T, FirstError, SecondError>
where
    T: fmt::Debug + fmt::Display,
    FirstError: fmt::Debug + fmt::Display,
    SecondError: fmt::Debug + fmt::Display,
{
}
