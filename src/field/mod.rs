//! Typed physical fields exchanged at multiphysics boundaries.

mod envelope;
mod error;
mod geometry;

pub use envelope::{ColumnMajor, FieldEnvelope, FieldOrder, RowMajor};
pub use error::FieldError;
pub use geometry::{GridGeometry, GridPlacement};
