//! Atlas partitioned multiphysics coupling orchestration.
//!
//! Harmonia owns coupling iteration, interface transfer, relaxation, and
//! transactional state exchange. Physics, time integration, and convergence
//! laws remain in their authoritative provider crates.

#![doc = include_str!("../README.md")]
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

// Mnemosyne ADR 0016 selects the owner by target, independently of crate features.
// Bare-metal applications supply the allocator used by Core's process policy.
#[cfg(not(target_os = "none"))]
use mnemosyne::RegionSlice;
#[cfg(target_os = "none")]
use mnemosyne_core::region::RegionSlice;

mod base;
mod rounding;

pub use base::InterfaceBase;

/// Coupling algorithms and reusable workspaces.
pub mod coupling;
/// Quantity-typed, geometry-validated physical-field exchange.
pub mod field;
/// Partition contracts and typed substeps.
pub mod partition;
/// Fixed-point relaxation policies.
pub mod relaxation;
/// Borrow-preserving interface transfer policies.
pub mod transfer;

pub use coupling::{
    CouplingError, CouplingReport, InterfaceSample, PairComponents, PairConstructionError,
    PairIterationState, PairModel, PairObserver, PairWorkspace, PartitionedPair, WorkspaceError,
};
pub use field::{
    ColumnMajor, FieldEnvelope, FieldError, FieldOrder, GridGeometry, GridPlacement, RowMajor,
};
pub use partition::{Partition, Substep};
pub use relaxation::{
    AitkenRelaxation, FixedRelaxation, FullRelaxation, InvalidAitkenRelaxation, InvalidRelaxation,
    MatchesInterfaceDimensions, Relaxation, RelaxationError,
};
pub use transfer::{IdentityTransfer, IndexTransfer, Transfer, TransferError};
