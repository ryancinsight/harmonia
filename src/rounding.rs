use eunomia::RealField;

/// Recover the low component of a rounded finite sum using `TwoSum`.
#[inline]
pub(crate) fn sum_error<T: RealField>(left: T, right: T, sum: T) -> T {
    let virtual_right = sum - left;
    (left - (sum - virtual_right)) + (right - virtual_right)
}

#[inline]
pub(crate) fn two_sum<T: RealField>(left: T, right: T) -> (T, T) {
    let sum = left + right;
    (sum, sum_error(left, right, sum))
}
