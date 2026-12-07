use eunomia::{NumericElement, RealField};

use crate::rounding::two_sum;

/// Native-precision Euclidean norms of the unrelaxed defect and candidate.
pub(super) fn pair_metrics<T: RealField>(
    first_current: &[T],
    first_candidate: &[T],
    second_current: &[T],
    second_candidate: &[T],
) -> Option<(T, T)> {
    debug_assert_eq!(first_current.len(), first_candidate.len());
    debug_assert_eq!(second_current.len(), second_candidate.len());

    let pairs = first_current
        .iter()
        .zip(first_candidate)
        .chain(second_current.iter().zip(second_candidate));
    let zero = <T as NumericElement>::ZERO;
    let mut defect_scale = zero;
    let mut candidate_scale = zero;
    for (&current, &candidate) in pairs.clone() {
        let defect = candidate - current;
        if !defect.is_finite() || !candidate.is_finite() {
            return None;
        }
        defect_scale = defect_scale.max_scalar(defect.abs());
        candidate_scale = candidate_scale.max_scalar(candidate.abs());
    }

    // Select zero scales before the hot loop so it contains no per-component
    // checks for degenerate norms or division by zero.
    match (defect_scale == zero, candidate_scale == zero) {
        (false, false) => accumulate_pair::<_, true, true>(pairs, defect_scale, candidate_scale),
        (false, true) => accumulate_pair::<_, true, false>(pairs, defect_scale, candidate_scale),
        (true, false) => accumulate_pair::<_, false, true>(pairs, defect_scale, candidate_scale),
        (true, true) => Some((zero, zero)),
    }
}

fn accumulate_pair<'a, T: RealField + 'a, const DEFECT: bool, const CANDIDATE: bool>(
    pairs: impl Iterator<Item = (&'a T, &'a T)>,
    defect_scale: T,
    candidate_scale: T,
) -> Option<(T, T)> {
    let mut defect = ScaledNorm::new(defect_scale);
    let mut candidate_norm = ScaledNorm::new(candidate_scale);
    for (&current, &candidate) in pairs {
        if DEFECT {
            defect.add((candidate - current).abs());
        }
        if CANDIDATE {
            candidate_norm.add(candidate.abs());
        }
    }
    Some((defect.finish()?, candidate_norm.finish()?))
}

/// Normalize by the largest magnitude, retaining rounding residuals in `T`.
///
/// A maximum contributes exactly one to the scaled sum, so a nonzero norm
/// survives even when all unscaled squares would underflow. Ratios are at
/// most one; the sum is bounded by the addressable component count for the
/// supported f32/f64 fields. FMA recovers division/product residuals, and a
/// two-component sum retains low-order contributions through the reduction.
///
/// Correct the square root and its product before restoring a factor of two
/// for large scales. This keeps a rounded intermediate from overflowing when
/// the corrected norm is still finite. All arithmetic stays in `T`: the two
/// components store a rounding residual, not values in a wider scalar type.
struct ScaledNorm<T> {
    scale: T,
    sum: CompensatedSum<T>,
}

impl<T: RealField> ScaledNorm<T> {
    fn new(scale: T) -> Self {
        let zero = <T as NumericElement>::ZERO;
        Self {
            scale,
            sum: CompensatedSum {
                high: zero,
                low: zero,
            },
        }
    }

    fn add(&mut self, magnitude: T) {
        // A normalized maximum contributes one exactly. Repeated maxima
        // on uniform interfaces can skip division and FMA as well.
        if magnitude == self.scale {
            self.sum
                .add(<T as NumericElement>::ONE, <T as NumericElement>::ZERO);
            return;
        }
        // The compensated sum is already normalized. A zero adds neither
        // a squared magnitude nor a rounding residual.
        if magnitude == <T as NumericElement>::ZERO {
            return;
        }
        let ratio = magnitude / self.scale;
        let ratio_error = (-ratio).scalar_fmadd(self.scale, magnitude) / self.scale;
        let square = ratio * ratio;
        let square_error = ratio.scalar_fmadd(ratio, -square)
            + ((ratio + ratio) * ratio_error + ratio_error * ratio_error);
        self.sum.add(square, square_error);
    }

    fn finish(self) -> Option<T> {
        let zero = <T as NumericElement>::ZERO;
        if self.scale == zero {
            return Some(zero);
        }
        let one = <T as NumericElement>::ONE;
        let two = one + one;
        let root = self.sum.high.sqrt();
        let root_error = ((-root).scalar_fmadd(root, self.sum.high) + self.sum.low) / (two * root);
        // Below one, scaling by a half could erase a minimum subnormal. Above
        // one, it is exact and makes room for the rounding correction near MAX.
        let factor = if self.scale > one { one / two } else { one };
        let reduced_scale = self.scale * factor;
        let product = reduced_scale * root;
        if !product.is_finite() {
            return None;
        }
        let product_error = reduced_scale.scalar_fmadd(root, -product) + reduced_scale * root_error;
        let norm = (product + product_error) / factor;
        norm.is_finite().then_some(norm)
    }
}

struct CompensatedSum<T> {
    high: T,
    low: T,
}

impl<T: RealField> CompensatedSum<T> {
    /// `TwoSum` recovers the addition residual; renormalize the carried tail.
    fn add(&mut self, high: T, low: T) {
        let (sum, error) = two_sum(self.high, high);
        let tail = (self.low + low) + error;
        self.high = sum + tail;
        self.low = tail - (self.high - sum);
    }
}

#[cfg(test)]
mod tests {
    use super::{ScaledNorm, pair_metrics};

    #[test]
    fn zero_candidate_retains_a_subnormal_defect_across_uneven_interfaces() {
        let unit = f32::from_bits(1);
        let norms = pair_metrics(
            &[3.0 * unit, -4.0 * unit],
            &[0.0; 2],
            &[12.0 * unit],
            &[-0.0],
        );
        assert_eq!(
            norms.map(|(defect, candidate)| (defect.to_bits(), candidate.to_bits())),
            Some((13, 0)),
        );
    }

    #[test]
    fn sparse_terms_preserve_the_compensated_tail() {
        let mut sparse = ScaledNorm::new(1.0_f64);
        let mut reference = ScaledNorm::new(1.0_f64);
        for magnitude in [1.0, 2.0_f64.powi(-30), 0.3, f64::from_bits(1), 0.7] {
            sparse.add(magnitude);
            reference.add(magnitude);
            for zero in [0.0_f64, -0.0] {
                sparse.add(zero.abs());
                reference.sum.add(0.0, 0.0);
                assert_eq!(sparse.sum.high.to_bits(), reference.sum.high.to_bits());
                assert_eq!(sparse.sum.low.to_bits(), reference.sum.low.to_bits());
            }
        }
        assert_eq!(
            sparse.finish().map(f64::to_bits),
            reference.finish().map(f64::to_bits)
        );
    }

    #[test]
    fn asymmetric_interfaces_produce_independent_norms() {
        // The defect is [3, -4, 12] while the candidate is [6, 0, 8].
        let (defect, candidate) = pair_metrics(&[3.0_f32], &[6.0], &[4.0, -4.0], &[0.0, 8.0])
            .expect("the norm inputs are finite");
        assert_eq!(
            (defect.to_bits(), candidate.to_bits()),
            (13.0_f32.to_bits(), 10.0_f32.to_bits())
        );
        let (defect, candidate) = pair_metrics(&[3.0_f32], &[0.0], &[-4.0, 12.0], &[0.0, -0.0])
            .expect("a zero candidate norm leaves the defect measurable");
        assert_eq!(
            (defect.to_bits(), candidate.to_bits()),
            (13.0_f32.to_bits(), 0.0_f32.to_bits())
        );
    }

    #[test]
    fn combined_interfaces_match_a_scaled_pythagorean_oracle() {
        for unit in [2.0_f64.powi(-600), 1.0, 2.0_f64.powi(600)] {
            for coefficients in [[3.0, -4.0, 12.0], [12.0, -4.0, 3.0]] {
                let candidate = coefficients.map(|value| value * unit);
                let (residual, norm) =
                    pair_metrics(&[0.0; 2], &candidate[..2], &[0.0], &candidate[2..])
                        .expect("the 3-4-12-13 norm is finite at this scale");
                // Four rounded operations along each scaled contribution and
                // the final square root/product permit eight relative epsilons.
                assert!((norm / unit - 13.0).abs() <= 8.0 * f64::EPSILON * 13.0);
                assert_eq!(residual.to_bits(), norm.to_bits());
                assert_eq!(
                    pair_metrics(
                        &candidate[..2],
                        &candidate[..2],
                        &candidate[2..],
                        &candidate[2..]
                    ),
                    Some((0.0, norm))
                );
            }
        }
        assert_eq!(
            pair_metrics(&[-0.0], &[0.0], &[0.0], &[-0.0]),
            Some((0.0, 0.0))
        );
    }

    #[test]
    fn subtraction_overflow_and_nonfinite_inputs_are_rejected() {
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(pair_metrics(&[invalid], &[1.0], &[0.0], &[0.0]), None);
            assert_eq!(pair_metrics(&[0.0], &[0.0], &[1.0], &[invalid]), None);
        }
        assert_eq!(
            pair_metrics(&[-f64::MAX], &[f64::MAX], &[0.0], &[0.0]),
            None
        );
        assert_eq!(
            pair_metrics(&[f64::MAX], &[f64::MAX], &[f64::MAX], &[f64::MAX]),
            None
        );
        assert_eq!(pair_metrics(&[f64::MAX], &[0.0], &[f64::MAX], &[0.0]), None);
    }
}
