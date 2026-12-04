//! Shared per-interface relaxation machinery.
//!
//! Full and fixed relaxation use the same dimension and finiteness scan,
//! preserving the order of errors and committing only after both interfaces
//! pass validation.

use eunomia::NumericElement;

use super::RelaxationError;

/// Reject an interface whose current and candidate slices differ in length.
///
/// # Errors
///
/// Returns [`RelaxationError::Dimension`] carrying both lengths.
pub(crate) fn validate_dimensions<T>(
    current: &[T],
    candidate: &[T],
) -> Result<(), RelaxationError> {
    if current.len() == candidate.len() {
        Ok(())
    } else {
        Err(RelaxationError::Dimension {
            current: current.len(),
            candidate: candidate.len(),
        })
    }
}

fn scan_slice<T, F>(
    current: &[T],
    candidate: &[T],
    index_offset: usize,
    step: &F,
    mut accept: impl FnMut(usize, T),
) -> Result<(), RelaxationError>
where
    T: NumericElement,
    F: Fn(T, T) -> T,
{
    validate_dimensions(current, candidate)?;
    for (index, (current_value, candidate_value)) in
        current.iter().zip(candidate.iter()).enumerate()
    {
        let updated = step(*current_value, *candidate_value);
        if !updated.is_finite() {
            return Err(RelaxationError::NonFinite {
                index: index_offset + index,
            });
        }
        accept(index, updated);
    }
    Ok(())
}

fn apply_slice<T, F>(current: &mut [T], candidate: &[T], step: &F)
where
    T: NumericElement,
    F: Fn(T, T) -> T,
{
    for (current_value, candidate_value) in current.iter_mut().zip(candidate.iter()) {
        *current_value = step(*current_value, *candidate_value);
    }
}

/// Validate and update both interfaces of a coupled pair through `step`.
///
/// Neither interface is mutated until both have passed the finiteness scan.
/// The reported index for the second interface is offset by the first length.
///
/// # Errors
///
/// Returns a dimension mismatch on either interface, or the absolute index of
/// the first non-finite update with the second interface offset past the first.
pub(crate) fn update_pair_slices<T, F>(
    first_current: &mut [T],
    first_candidate: &[T],
    second_current: &mut [T],
    second_candidate: &[T],
    step: F,
) -> Result<(), RelaxationError>
where
    T: NumericElement,
    F: Fn(T, T) -> T,
{
    scan_slice(first_current, first_candidate, 0, &step, |_, _| {})?;
    scan_slice(
        second_current,
        second_candidate,
        first_current.len(),
        &step,
        |_, _| {},
    )?;
    apply_slice(second_current, second_candidate, &step);
    apply_slice(first_current, first_candidate, &step);
    Ok(())
}

/// Stage small pairs on the stack to avoid evaluating expensive updates twice.
pub(super) fn update_pair_staged<const CAPACITY: usize, T, F>(
    first_current: &mut [T],
    first_candidate: &[T],
    second_current: &mut [T],
    second_candidate: &[T],
    step: F,
) -> Result<(), RelaxationError>
where
    T: NumericElement,
    F: Fn(T, T) -> T,
{
    let first_len = first_current.len();
    let len = first_len.saturating_add(second_current.len());
    if !(4..=CAPACITY).contains(&len) {
        return update_pair_slices(
            first_current,
            first_candidate,
            second_current,
            second_candidate,
            step,
        );
    }
    let mut scratch = [<T as NumericElement>::ZERO; CAPACITY];
    let (first, second) = scratch[..len].split_at_mut(first_len);
    scan_slice(first_current, first_candidate, 0, &step, |index, value| {
        first[index] = value;
    })?;
    scan_slice(
        second_current,
        second_candidate,
        first_len,
        &step,
        |index, value| {
            second[index] = value;
        },
    )?;
    second_current.copy_from_slice(second);
    first_current.copy_from_slice(first);
    Ok(())
}
