//! Coupling algorithm families.

mod pair;

pub use pair::{
    CouplingError, CouplingReport, InterfaceSample, PairComponents, PairConstructionError,
    PairIterationState, PairModel, PairObserver, PairWorkspace, PartitionedPair, WorkspaceError,
};
