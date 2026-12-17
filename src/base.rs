//! Base-scalar projection for interface samples.
//!
//! Fixed-point kernels accumulate in the scalar `T`. An Aequitas
//! [`Quantity`](aequitas::Quantity) stores that scalar in the canonical base
//! unit of its dimension, so loading it is a field read rather than a unit
//! conversion. The real scalars Harmonia instantiates are already that base
//! value, which lets one kernel serve direct numerical tests and
//! quantity-typed interfaces.

use aequitas::Quantity;
use eunomia::{F32, F64, NumericElement};

/// Scalar carried by one interface sample.
///
/// [`crate::Relaxation`] projects through this trait so the arithmetic stays
/// on `T` whether a caller passes base scalars or quantities. The scalar
/// implementations cover every [`eunomia::RealField`] type.
pub trait InterfaceBase: Copy {
    /// Scalar stored by this sample.
    type Scalar: NumericElement;

    /// Read the canonical base scalar.
    fn load_base(&self) -> Self::Scalar;

    /// Write a canonical base scalar back into this sample.
    fn store_base(&mut self, value: Self::Scalar);
}

macro_rules! impl_interface_base {
    ($($scalar:ty),+ $(,)?) => {
        $(
            impl InterfaceBase for $scalar {
                type Scalar = $scalar;

                #[inline]
                fn load_base(&self) -> Self::Scalar {
                    *self
                }

                #[inline]
                fn store_base(&mut self, value: Self::Scalar) {
                    *self = value;
                }
            }
        )+
    };
}

impl_interface_base!(f32, f64, F32, F64);

impl<T, D> InterfaceBase for Quantity<T, D>
where
    T: NumericElement,
{
    type Scalar = T;

    #[inline]
    fn load_base(&self) -> Self::Scalar {
        *self.as_base()
    }

    #[inline]
    fn store_base(&mut self, value: Self::Scalar) {
        *self.as_base_mut() = value;
    }
}
