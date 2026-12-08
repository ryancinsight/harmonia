//! Validated grid-frame metadata.

use aequitas::systems::si::quantities::Length;
use eunomia::RealField;
use gaia_cartesian::{GridFrameError, OrthonormalGridFrame};

use super::FieldError;

/// Validated shape and coordinate frame for a Cartesian physical field.
///
/// `direction[row][column]` is the cosine of grid axis `row` with world axis
/// `column`. A grid displacement is mapped to world coordinates by multiplying
/// this matrix by the component-wise spacing-scaled index displacement. The
/// constructor validates every boundary value once, so consumers can exchange
/// borrowed values without repeating shape or frame checks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridGeometry<T, const RANK: usize> {
    frame: OrthonormalGridFrame<T, RANK>,
}

impl<T, const RANK: usize> GridGeometry<T, RANK>
where
    T: RealField,
{
    /// Validate and construct a grid geometry.
    ///
    /// Direction-cosine validation uses the bound
    /// `16 · RANK · ε_T`, where `ε_T` is [`RealField::EPSILON`]. The factor
    /// accounts for the two input roundings, one fused multiply-add per dot
    /// product term, and the diagonal reference rounding. This conservative
    /// bound is a construction-time validity threshold, not a numerical result
    /// tolerance.
    ///
    /// # Errors
    ///
    /// Returns a [`FieldError`] when the rank, extents, spacing, origin,
    /// direction matrix, or checked value-count product is invalid.
    pub fn try_new(
        shape: [usize; RANK],
        spacing: [Length<T>; RANK],
        origin: [Length<T>; RANK],
        direction: [[T; RANK]; RANK],
    ) -> Result<Self, FieldError> {
        OrthonormalGridFrame::try_new(shape, spacing, origin, direction)
            .map(|frame| Self { frame })
            .map_err(|error| match error {
                GridFrameError::ZeroRank => FieldError::ZeroRank,
                GridFrameError::ZeroExtent { axis } => FieldError::ZeroExtent { axis },
                GridFrameError::ShapeOverflow => FieldError::ShapeOverflow,
                GridFrameError::InvalidSpacing { axis } => FieldError::InvalidSpacing { axis },
                GridFrameError::NonFiniteOrigin { axis } => FieldError::NonFiniteOrigin { axis },
                GridFrameError::NonFiniteDirection { row, column } => {
                    FieldError::NonFiniteDirection { row, column }
                }
                GridFrameError::NonOrthonormalDirection { row, column } => {
                    FieldError::NonOrthonormalDirection { row, column }
                }
            })
    }

    /// Return the number of cells represented by the geometry.
    #[must_use]
    pub const fn value_count(&self) -> usize {
        self.frame.value_count()
    }

    /// Return the compile-time-rank grid extents.
    #[must_use]
    pub const fn shape(&self) -> &[usize; RANK] {
        self.frame.shape()
    }

    /// Return the positive spacing for each grid axis.
    #[must_use]
    pub const fn spacing(&self) -> &[Length<T>; RANK] {
        self.frame.spacing()
    }

    /// Return the finite world-space origin.
    #[must_use]
    pub const fn origin(&self) -> &[Length<T>; RANK] {
        self.frame.origin()
    }

    /// Return the validated direction-cosine matrix.
    #[must_use]
    pub const fn direction(&self) -> &[[T; RANK]; RANK] {
        self.frame.direction()
    }

    /// Validate that two fields use the same discrete frame.
    ///
    /// The comparison is exact because geometry metadata is a boundary
    /// contract: silently accepting a different frame would exchange values at
    /// the wrong physical locations. Numerical tolerances belong to the solver
    /// operating on the field values, not to this identity check.
    ///
    /// # Errors
    ///
    /// Returns the first mismatching frame component.
    pub fn validate_compatible(&self, other: &Self) -> Result<(), FieldError> {
        for (axis, (&expected, &actual)) in self.shape().iter().zip(other.shape()).enumerate() {
            if expected != actual {
                return Err(FieldError::ShapeMismatch {
                    axis,
                    expected,
                    actual,
                });
            }
        }
        for (axis, (expected, actual)) in self.spacing().iter().zip(other.spacing()).enumerate() {
            if expected != actual {
                return Err(FieldError::SpacingMismatch { axis });
            }
        }
        for (axis, (expected, actual)) in self.origin().iter().zip(other.origin()).enumerate() {
            if expected != actual {
                return Err(FieldError::OriginMismatch { axis });
            }
        }
        for (row, (expected_row, actual_row)) in
            self.direction().iter().zip(other.direction()).enumerate()
        {
            for (column, (&expected, &actual)) in expected_row.iter().zip(actual_row).enumerate() {
                if expected != actual {
                    return Err(FieldError::DirectionMismatch { row, column });
                }
            }
        }
        Ok(())
    }
}
