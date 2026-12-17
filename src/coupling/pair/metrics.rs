use eunomia::{NumericElement, RealField};

use crate::InterfaceBase;
use crate::rounding::two_sum;

/// Per-interface Euclidean norms of the unrelaxed defect and candidate.
///
/// Each interface is scaled by its own maximum. A value on one interface
/// therefore cannot change the other's norm or hide a non-finite component.
pub(super) fn pair_metrics<T, SFirst, SSecond>(
    first_current: &[SFirst],
    first_candidate: &[SFirst],
    second_current: &[SSecond],
    second_candidate: &[SSecond],
) -> Option<[(T, T); 2]>
where
    T: RealField,
    SFirst: InterfaceBase<Scalar = T>,
    SSecond: InterfaceBase<Scalar = T>,
{
    Some([
        interface_metrics(first_current, first_candidate)?,
        interface_metrics(second_current, second_candidate)?,
    ])
}

fn interface_metrics<T, S>(current: &[S], candidate: &[S]) -> Option<(T, T)>
where
    T: RealField,
    S: InterfaceBase<Scalar = T>,
{
    debug_assert_eq!(current.len(), candidate.len());
    let pairs = || {
        current
            .iter()
            .zip(candidate)
            .map(|(current, candidate)| (current.load_base(), candidate.load_base()))
    };
    let zero = <T as NumericElement>::ZERO;
    let mut defect_scale = zero;
    let mut candidate_scale = zero;
    for (current, candidate) in pairs() {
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
        (false, false) => accumulate_pair::<_, true, true>(pairs(), defect_scale, candidate_scale),
        (false, true) => accumulate_pair::<_, true, false>(pairs(), defect_scale, candidate_scale),
        (true, false) => accumulate_pair::<_, false, true>(pairs(), defect_scale, candidate_scale),
        (true, true) => Some((zero, zero)),
    }
}

fn accumulate_pair<T: RealField, const DEFECT: bool, const CANDIDATE: bool>(
    pairs: impl Iterator<Item = (T, T)>,
    defect_scale: T,
    candidate_scale: T,
) -> Option<(T, T)> {
    let mut defect = ScaledNorm::new(defect_scale);
    let mut candidate_norm = ScaledNorm::new(candidate_scale);
    for (current, candidate) in pairs {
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
    fn zero_candidate_retains_a_subnormal_defect_on_each_interface() {
        let unit = f32::from_bits(1);
        let norms = pair_metrics(
            &[3.0 * unit, -4.0 * unit],
            &[0.0; 2],
            &[12.0 * unit],
            &[-0.0],
        );
        assert_eq!(
            norms.map(
                |[
                    (first_defect, first_candidate),
                    (second_defect, second_candidate),
                ]| (
                    first_defect.to_bits(),
                    first_candidate.to_bits(),
                    second_defect.to_bits(),
                    second_candidate.to_bits(),
                )
            ),
            Some((5, 0, 12, 0)),
        );
        // The 3-4-12 triple still produces 13 when it is one quantity.
        let norms = pair_metrics(
            &[3.0 * unit, -4.0 * unit, 12.0 * unit],
            &[0.0_f32; 3],
            &[0.0_f32],
            &[0.0_f32],
        );
        assert_eq!(
            norms.map(|[(defect, candidate), _]| (defect.to_bits(), candidate.to_bits())),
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
        let [
            (first_defect, first_candidate),
            (second_defect, second_candidate),
        ] = pair_metrics(&[3.0_f32], &[6.0_f32], &[4.0_f32, -4.0], &[0.0_f32, 8.0])
            .expect("the norm inputs are finite");
        assert_eq!(first_defect.to_bits(), 3.0_f32.to_bits());
        assert_eq!(first_candidate.to_bits(), 6.0_f32.to_bits());
        assert_eq!(second_defect.to_bits(), 4.0_f32.hypot(12.0).to_bits());
        assert_eq!(second_candidate.to_bits(), 8.0_f32.to_bits());
        let [
            (first_defect, first_candidate),
            (second_defect, second_candidate),
        ] = pair_metrics(&[3.0_f32], &[0.0_f32], &[-4.0_f32, 12.0], &[0.0_f32, -0.0])
            .expect("a zero candidate norm leaves the defect measurable");
        assert_eq!(first_defect.to_bits(), 3.0_f32.to_bits());
        assert_eq!(first_candidate.to_bits(), 0.0_f32.to_bits());
        assert_eq!(second_defect.to_bits(), 4.0_f32.hypot(12.0).to_bits());
        assert_eq!(second_candidate.to_bits(), 0.0_f32.to_bits());
    }

    #[test]
    fn each_interface_matches_a_scaled_pythagorean_oracle() {
        for unit in [2.0_f64.powi(-600), 1.0, 2.0_f64.powi(600)] {
            for coefficients in [[3.0, -4.0, 12.0], [12.0, -4.0, 3.0]] {
                let candidate = coefficients.map(|value| value * unit);
                let [(residual, norm), (other_residual, other_norm)] =
                    pair_metrics(&candidate, &candidate, &[0.0], &[0.0])
                        .expect("the 3-4-12-13 norm is finite at this scale");
                // Four rounded operations along each scaled contribution and
                // the final square root/product permit eight relative epsilons.
                assert!((norm / unit - 13.0).abs() <= 8.0 * f64::EPSILON * 13.0);
                assert_eq!(residual.to_bits(), 0.0_f64.to_bits());
                assert_eq!(other_residual.to_bits(), 0.0_f64.to_bits());
                assert_eq!(other_norm.to_bits(), 0.0_f64.to_bits());
                let [(residual, norm), _] =
                    pair_metrics(&[0.0; 3], &candidate, &[0.0], &[0.0]).expect("finite defect");
                assert_eq!(residual.to_bits(), norm.to_bits());
            }
        }
        assert_eq!(
            pair_metrics(&[-0.0], &[0.0], &[0.0], &[-0.0]),
            Some([(0.0, 0.0), (0.0, 0.0)])
        );
    }

    #[test]
    fn quantity_samples_match_the_raw_interface_norms() {
        use aequitas::systems::si::quantities::{Length, Pressure};

        let pressure_current = [Pressure::from_base(3.0_f64), Pressure::from_base(-4.0)];
        let pressure_candidate = [Pressure::from_base(0.0), Pressure::from_base(0.0)];
        let length_current = [Length::from_base(12.0_f64)];
        let length_candidate = [Length::from_base(0.0)];
        let typed = pair_metrics(
            &pressure_current,
            &pressure_candidate,
            &length_current,
            &length_candidate,
        );
        let raw = pair_metrics(&[3.0_f64, -4.0], &[0.0, 0.0], &[12.0], &[0.0]);
        assert_eq!(
            typed.map(|samples| samples
                .map(|(defect, candidate)| (defect.to_bits(), candidate.to_bits()))),
            raw.map(|samples| samples
                .map(|(defect, candidate)| (defect.to_bits(), candidate.to_bits())))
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
        // Two finite maxima on different interfaces stay finite. Two maxima
        // of one interface still overflow that interface's own norm.
        let separate = pair_metrics(&[f64::MAX], &[f64::MAX], &[f64::MAX], &[f64::MAX])
            .expect("each one-component maximum is finite");
        assert_eq!(separate[0].0.to_bits(), 0.0_f64.to_bits());
        assert_eq!(separate[0].1.to_bits(), f64::MAX.to_bits());
        assert_eq!(separate[1].1.to_bits(), f64::MAX.to_bits());
        assert_eq!(
            pair_metrics(&[f64::MAX, f64::MAX], &[f64::MAX, f64::MAX], &[0.0], &[0.0]),
            None
        );
        let separate_defects = pair_metrics(&[f64::MAX], &[0.0], &[f64::MAX], &[0.0])
            .expect("one finite maximum on each interface stays measurable");
        assert_eq!(separate_defects[0].0.to_bits(), f64::MAX.to_bits());
        assert_eq!(separate_defects[1].0.to_bits(), f64::MAX.to_bits());
        assert_eq!(separate_defects[0].1.to_bits(), 0.0_f64.to_bits());
        assert_eq!(separate_defects[1].1.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn one_interface_preserves_the_near_maximum_norm_boundary() {
        // x has exponent MAX_EXP-2 and y has exponent MAX_EXP. Their stacked
        // square sits just inside f64::MAX; the next y overflows. The
        // certificate is exact in integer significands and is evaluated on
        // one interface, which is the only place those components share a
        // dimension.
        let x = f64::from_bits(0x7fca_e147_ae14_7adc);
        let y = f64::from_bits(0x7fef_4954_6ab6_de35);
        let y_past = f64::from_bits(0x7fef_4954_6ab6_de36);
        let [(defect, norm), _] = pair_metrics(&[0.0, 0.0], &[x, y], &[0.0], &[0.0])
            .expect("the certified pair is finite");
        assert_eq!(defect.to_bits(), f64::MAX.to_bits());
        assert_eq!(norm.to_bits(), f64::MAX.to_bits());
        assert_eq!(
            pair_metrics(&[0.0, 0.0], &[x, y_past], &[1.0], &[1.0]),
            None
        );
    }
}
