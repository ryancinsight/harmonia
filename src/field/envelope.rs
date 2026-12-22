//! Borrowed, quantity-typed field values.

use core::marker::PhantomData;

use aequitas::Quantity;
use eunomia::RealField;
use horae::time::Instant;

use super::{FieldError, GridGeometry};

mod sealed {
    pub trait Sealed {}
}

/// Dense contiguous order admitted at the physical-field exchange boundary.
///
/// The only supported orders are [`RowMajor`] and [`ColumnMajor`]. This is
/// an exchange declaration, not a general strided-array layout or indexer.
pub trait FieldOrder: sealed::Sealed + Copy + core::fmt::Debug + Eq {}

/// C-contiguous field order: the last axis of `shape` varies fastest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RowMajor;

impl sealed::Sealed for RowMajor {}
impl FieldOrder for RowMajor {}

/// Fortran-contiguous field order: the first axis of `shape` varies fastest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColumnMajor;

impl sealed::Sealed for ColumnMajor {}
impl FieldOrder for ColumnMajor {}

/// Borrowed physical values with a validated frame, compile-time quantity
/// dimension, and compile-time dense address order.
///
/// The slice is borrowed exactly as supplied by the caller. Construction does
/// not allocate or copy values. The dimension parameter `D` is the Aequitas
/// quantity dimension, so an API accepting one physical quantity cannot receive
/// another quantity merely because both use the same scalar representation.
/// The order parameter `L` fixes how slots correspond to geometry axes. For
/// shape `[n0, n1]`, [`RowMajor`] uses slot `i * n1 + j`, and
/// [`ColumnMajor`] uses `j * n0 + i`. For higher ranks the same convention
/// extends across all axes. Non-contiguous or strided storage must be converted
/// by the caller before wrapping. The caller must declare the actual order of
/// the borrowed data; values themselves cannot prove a layout.
///
/// Field exchange rejects different order declarations at compile time:
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::Intensity;
/// use harmonia::{ColumnMajor, FieldEnvelope, GridGeometry, RowMajor};
/// use horae::time::Instant;
///
/// fn compare(
///     row: &[Intensity<f64>],
///     column: &[Intensity<f64>],
///     geometry: GridGeometry<f64, 2>,
///     time: Instant<f64>,
/// ) {
///     let row = FieldEnvelope::try_new(row, geometry, time, RowMajor).unwrap();
///     let column = FieldEnvelope::try_new(column, geometry, time, ColumnMajor).unwrap();
///     let _ = row.validate_compatible(&column);
/// }
/// ```
///
/// ```compile_fail
/// use aequitas::systems::si::{dimensions, quantities::Intensity};
/// use harmonia::{FieldEnvelope, GridGeometry, RowMajor};
/// use horae::time::Instant;
/// use aequitas::systems::si::quantities::{Length, Time};
///
/// fn accepts_power<'a>(
///     field: FieldEnvelope<'a, f64, dimensions::VolumetricPowerDensity, 1, RowMajor>,
/// ) {
///     let _ = field;
/// }
///
/// fn pass_intensity<'a>(values: &'a [Intensity<f64>]) {
///     let geometry = GridGeometry::try_new(
///         [1],
///         harmonia::GridPlacement {
///             spacing: [Length::from_base(1.0)],
///             origin: [Length::from_base(0.0)],
///         },
///         [[1.0]],
///     ).unwrap();
///     let time = Instant::new(Time::from_base(0.0)).unwrap();
///     let intensity = FieldEnvelope::try_new(values, geometry, time, RowMajor).unwrap();
///     accepts_power(intensity);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldEnvelope<'a, T, D, const RANK: usize, L: FieldOrder> {
    values: &'a [Quantity<T, D>],
    geometry: GridGeometry<T, RANK>,
    time: Instant<T>,
    order: PhantomData<L>,
}

impl<'a, T, D, const RANK: usize, L: FieldOrder> FieldEnvelope<'a, T, D, RANK, L>
where
    T: RealField,
{
    /// Validate and construct a borrowed physical-field envelope.
    ///
    /// The required order marker declares the actual contiguous storage order.
    /// It is not inferred from the grid and does not rearrange the values.
    ///
    /// ```compile_fail,E0061
    /// use aequitas::systems::si::quantities::Intensity;
    /// use harmonia::{FieldEnvelope, GridGeometry};
    /// use horae::time::Instant;
    ///
    /// fn omitted_order(
    ///     values: &[Intensity<f64>],
    ///     geometry: GridGeometry<f64, 2>,
    ///     time: Instant<f64>,
    /// ) {
    ///     let _ = FieldEnvelope::try_new(values, geometry, time);
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`FieldError::ValueCount`] when the borrowed slice does not
    /// contain exactly one value per geometry cell.
    pub fn try_new(
        values: &'a [Quantity<T, D>],
        geometry: GridGeometry<T, RANK>,
        time: Instant<T>,
        _order: L,
    ) -> Result<Self, FieldError> {
        let actual = values.len();
        let expected = geometry.value_count();
        if actual != expected {
            return Err(FieldError::ValueCount { expected, actual });
        }
        Ok(Self {
            values,
            geometry,
            time,
            order: PhantomData,
        })
    }

    /// Return the borrowed quantity-typed values without allocation.
    #[must_use]
    pub const fn values(&self) -> &'a [Quantity<T, D>] {
        self.values
    }

    /// Return the validated spatial geometry.
    #[must_use]
    pub const fn geometry(&self) -> &GridGeometry<T, RANK> {
        &self.geometry
    }

    /// Return the simulation instant associated with the values.
    #[must_use]
    pub const fn time(&self) -> Instant<T>
    where
        T: Copy,
    {
        self.time
    }

    /// Validate frame and time compatibility with another quantity-typed field
    /// of the same declared contiguous order.
    ///
    /// `U` is independent of `D`, so this method can validate the spatial and
    /// temporal parts of an exchange while the field type itself continues to
    /// enforce both quantity dimensions and storage order at compile time.
    ///
    /// # Errors
    ///
    /// Returns the first geometry or time mismatch.
    pub fn validate_compatible<U>(
        &self,
        other: &FieldEnvelope<'_, T, U, RANK, L>,
    ) -> Result<(), FieldError>
    where
        T: PartialEq,
    {
        self.geometry.validate_compatible(&other.geometry)?;
        if self.time != other.time {
            return Err(FieldError::TimeMismatch);
        }
        Ok(())
    }
}
