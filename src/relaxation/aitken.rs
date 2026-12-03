use alloc::vec::Vec;

use eunomia::{NumericElement, RealField};

use super::{InvalidAitkenRelaxation, Relaxation, RelaxationError, slice::validate_dimensions};

/// Stateful componentwise Aitken \(\Delta^2\) relaxation for a coupled pair.
///
/// The policy stacks both interface residuals into one history vector. Each
/// window starts with unit relaxation clamped to the configured bounds. Later
/// updates use the Irons--Tuck componentwise secant estimate
/// \(\omega_i=-\omega_{i,k-1}r_{i,k-1}/(r_{i,k}-r_{i,k-1})\), retaining the
/// previous factor when the residual difference is within the configured
/// tolerance. Every factor is clamped to the configured interval.
#[derive(Clone, Debug)]
pub struct AitkenRelaxation<T> {
    parameters: Parameters<T>,
    history: Vec<Component<T>>,
    pending: Vec<Component<T>>,
}

#[derive(Clone, Copy, Debug)]
struct Parameters<T> {
    minimum: T,
    maximum: T,
    residual_tolerance: T,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Component<T> {
    residual: T,
    factor: T,
}

impl<T> AitkenRelaxation<T>
where
    T: RealField,
{
    /// Construct a bounded Aitken policy.
    ///
    /// `minimum` and `maximum` bound every computed relaxation factor, and
    /// `residual_tolerance` determines when a component's secant denominator
    /// is treated as numerically indistinguishable from zero. All three
    /// values are interpreted in the native precision of `T`.
    ///
    /// # Errors
    ///
    /// Returns a typed configuration error when a bound or tolerance is
    /// non-finite, non-positive where required, or ordered incorrectly.
    pub fn new(
        minimum: T,
        maximum: T,
        residual_tolerance: T,
    ) -> Result<Self, InvalidAitkenRelaxation> {
        if !minimum.is_finite() || !maximum.is_finite() {
            return Err(InvalidAitkenRelaxation::NonFiniteBound);
        }
        if minimum <= <T as NumericElement>::ZERO {
            return Err(InvalidAitkenRelaxation::NonPositiveMinimum);
        }
        if maximum < minimum {
            return Err(InvalidAitkenRelaxation::MaximumBelowMinimum);
        }
        if !residual_tolerance.is_finite() {
            return Err(InvalidAitkenRelaxation::NonFiniteTolerance);
        }
        if residual_tolerance <= <T as NumericElement>::ZERO {
            return Err(InvalidAitkenRelaxation::NonPositiveTolerance);
        }

        Ok(Self {
            parameters: Parameters {
                minimum,
                maximum,
                residual_tolerance,
            },
            history: Vec::new(),
            pending: Vec::new(),
        })
    }

    /// Lower bound applied to every computed relaxation factor.
    #[must_use]
    pub const fn minimum(&self) -> T {
        self.parameters.minimum
    }

    /// Upper bound applied to every computed relaxation factor.
    #[must_use]
    pub const fn maximum(&self) -> T {
        self.parameters.maximum
    }

    /// Small-denominator threshold for the residual secant estimate.
    #[must_use]
    pub const fn residual_tolerance(&self) -> T {
        self.parameters.residual_tolerance
    }
}

impl<T: RealField> Parameters<T> {
    fn factor_for(self, previous: Component<T>, residual: T) -> Option<T> {
        let difference = residual - previous.residual;
        let factor = if difference.abs() <= self.residual_tolerance {
            previous.factor
        } else {
            // An overflowing difference joins opposite-sign finite residuals.
            // Halving both is exact here and bounds their difference by MAX.
            // Its original magnitude exceeds every finite tolerance, so the
            // absolute-policy comparison above must precede this scaling.
            let (denominator, denominator_shift) = if difference.is_finite() {
                (difference, 0)
            } else {
                let half = T::from_f64(0.5);
                (residual * half - previous.residual * half, 1)
            };
            let raw = scaled_secant(
                previous.factor,
                previous.residual,
                denominator,
                denominator_shift,
            )?;
            if !raw.is_finite() {
                return None;
            }
            self.clamp_factor(raw)
        };
        Some(factor)
    }

    fn clamp_factor(self, value: T) -> T {
        value.min_scalar(self.maximum).max_scalar(self.minimum)
    }
}

fn prepare_pair<T, F>(
    interfaces: [(&[T], &[T]); 2],
    mut pending: &mut [Component<T>],
    factor_for: F,
) -> Result<(), RelaxationError>
where
    T: RealField,
    F: Fn(usize, T) -> Option<T>,
{
    let mut offset = 0;
    for (current, candidate) in interfaces {
        let (staged, rest) = pending.split_at_mut(current.len());
        for (index, ((&current, &candidate), component)) in
            current.iter().zip(candidate).zip(staged).enumerate()
        {
            let index = offset + index;
            let error = RelaxationError::NonFinite { index };
            if !current.is_finite() || !candidate.is_finite() {
                return Err(error);
            }
            let residual = candidate - current;
            if !residual.is_finite() {
                return Err(error);
            }
            let factor = factor_for(index, residual).ok_or(error)?;
            if !factor.scalar_fmadd(residual, current).is_finite() {
                return Err(error);
            }
            *component = Component { residual, factor };
        }
        offset += current.len();
        pending = rest;
    }
    Ok(())
}

fn apply_slice<T: RealField>(current: &mut [T], history: &[Component<T>]) {
    for (value, component) in current.iter_mut().zip(history) {
        *value = component.factor.scalar_fmadd(component.residual, *value);
    }
}

/// Evaluate `-factor * residual / (denominator * 2^denominator_shift)`.
///
/// Separate the binary exponents before multiplying: each nonzero mantissa
/// has magnitude in [1, 2), the product is in [1, 4), and the quotient is in
/// (1/2, 4). Thus neither the product nor division loses its range before the
/// final scaling. FMA retains the product and division rounding residuals so
/// cancellation near MAX cannot turn a finite factor into a false infinity.
/// The final scaling keeps genuine factor overflow visible to the caller.
/// All arithmetic, including the rounding correction, stays in `T`.
fn scaled_secant<T: RealField>(
    factor: T,
    residual: T,
    denominator: T,
    denominator_shift: i32,
) -> Option<T> {
    if residual == <T as NumericElement>::ZERO {
        return Some(<T as NumericElement>::ZERO);
    }
    let factor_exponent = factor.binary_exponent()?;
    let residual_exponent = residual.binary_exponent()?;
    let denominator_exponent = denominator.binary_exponent()?;
    let factor = factor.scale_binary(-factor_exponent);
    let residual = residual.scale_binary(-residual_exponent);
    let denominator = denominator.scale_binary(-denominator_exponent);
    let product = factor * residual;
    let product_error = factor.scalar_fmadd(residual, -product);
    let quotient = product / denominator;
    let correction = ((-quotient).scalar_fmadd(denominator, product) + product_error) / denominator;
    let exponent = factor_exponent + residual_exponent - denominator_exponent - denominator_shift;
    Some(-(quotient + correction).scale_binary(exponent))
}

impl<T> Relaxation<T> for AitkenRelaxation<T>
where
    T: RealField,
{
    fn begin_window(&mut self) {
        self.history.clear();
    }

    fn update_pair(
        &mut self,
        first_current: &mut [T],
        first_candidate: &[T],
        second_current: &mut [T],
        second_candidate: &[T],
    ) -> Result<(), RelaxationError> {
        validate_dimensions(first_current, first_candidate)?;
        validate_dimensions(second_current, second_candidate)?;

        let first_len = first_current.len();
        let total_len = first_len + second_current.len();
        let zero = <T as NumericElement>::ZERO;
        self.pending.resize(
            total_len,
            Component {
                residual: zero,
                factor: zero,
            },
        );
        let interfaces = [
            (&*first_current, first_candidate),
            (&*second_current, second_candidate),
        ];
        let parameters = self.parameters;
        if self.history.len() == total_len {
            let history = &self.history;
            prepare_pair(interfaces, &mut self.pending, |index, residual| {
                parameters.factor_for(history[index], residual)
            })?;
        } else {
            let initial_factor = parameters.clamp_factor(<T as NumericElement>::ONE);
            prepare_pair(interfaces, &mut self.pending, |_, _| Some(initial_factor))?;
        }

        // A rejected update leaves caller values and the last accepted history intact.
        core::mem::swap(&mut self.history, &mut self.pending);
        let (first_history, second_history) = self.history.split_at(first_len);
        apply_slice(first_current, first_history);
        apply_slice(second_current, second_history);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{AitkenRelaxation, Component, Relaxation, RelaxationError, scaled_secant};
    use eunomia::{NumericElement, RealField};

    fn check_cancelled_factors<T: RealField>(maximum: T, smallest: T) {
        let one = <T as NumericElement>::ONE;
        let half = T::from_f64(0.5);
        for factor in [smallest, half, one, maximum] {
            for residual in [smallest, half, one, maximum] {
                // The exact rational oracle cancels equal operands. Neither
                // product overflow nor a subnormal product may change it.
                assert_eq!(scaled_secant(factor, residual, -residual, 0), Some(factor));
                assert_eq!(scaled_secant(factor, residual, residual, 0), Some(-factor));
            }
        }
        // Sweep non-power mantissas at MAX, where uncorrected multiplication
        // and division can round an exact cancellation up to infinity.
        for numerator in 128..256 {
            let residual = T::from_integer(numerator) / T::from_f64(128.0);
            assert_eq!(
                scaled_secant(maximum, residual, -residual, 0),
                Some(maximum)
            );
        }
    }

    #[test]
    fn mantissa_cancellation_preserves_large_and_subnormal_factors() {
        check_cancelled_factors(f32::MAX, f32::from_bits(1));
        check_cancelled_factors(f64::MAX, f64::from_bits(1));
    }

    fn check_nonfinite_factor<T: RealField>(maximum: T, smallest: T) {
        let zero = <T as NumericElement>::ZERO;
        let one = <T as NumericElement>::ONE;
        let half = T::from_f64(0.5);
        let mut policy =
            AitkenRelaxation::new(one, maximum, smallest).expect("finite positive bounds");
        let previous = Component {
            residual: one,
            factor: maximum,
        };
        policy.history = alloc::vec![previous];
        let mut current = [zero];
        let mut other = [];
        // -MAX * 1 / (1/2 - 1) is genuinely out of range. Failure must
        // preserve both the caller's value and the last successful history.
        assert_eq!(
            policy.update_pair(&mut current, &[half], &mut other, &[]),
            Err(RelaxationError::NonFinite { index: 0 })
        );
        assert_eq!(current, [zero]);
        assert_eq!(policy.history, [previous]);
        policy
            .update_pair(&mut current, &[zero], &mut other, &[])
            .expect("the same history gives a finite factor MAX for a zero residual");
        assert_eq!(current, [zero]);
        assert_eq!(
            policy.history,
            [Component {
                residual: zero,
                factor: maximum
            }]
        );
    }

    #[test]
    fn genuine_factor_overflow_keeps_the_transaction_and_error_contract() {
        check_nonfinite_factor(f32::MAX, f32::from_bits(1));
        check_nonfinite_factor(f64::MAX, f64::from_bits(1));
    }
}
