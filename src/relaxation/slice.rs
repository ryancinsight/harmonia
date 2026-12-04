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

fn scan_slice<T>(
    current: &[T],
    candidate: &[T],
    index_offset: usize,
    update: &impl Fn(T, T) -> Option<T>,
    mut accept: impl FnMut(usize, T),
) -> Result<(), RelaxationError>
where
    T: Copy,
{
    validate_dimensions(current, candidate)?;
    for (index, (current_value, candidate_value)) in
        current.iter().zip(candidate.iter()).enumerate()
    {
        let Some(updated) = update(*current_value, *candidate_value) else {
            return Err(RelaxationError::NonFinite {
                index: index_offset + index,
            });
        };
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

fn validate_pair<T: Copy>(
    first_current: &[T],
    first_candidate: &[T],
    second_current: &[T],
    second_candidate: &[T],
    update: &impl Fn(T, T) -> Option<T>,
) -> Result<(), RelaxationError> {
    scan_slice(first_current, first_candidate, 0, update, |_, _| {})?;
    scan_slice(
        second_current,
        second_candidate,
        first_current.len(),
        update,
        |_, _| {},
    )
}

/// Copy both candidates after validation. Unit fixed relaxation also checks
/// the old values, while full relaxation only checks the candidates.
pub(super) fn copy_pair_slices<const CHECK_CURRENT: bool, T: NumericElement>(
    first_current: &mut [T],
    first_candidate: &[T],
    second_current: &mut [T],
    second_candidate: &[T],
) -> Result<(), RelaxationError> {
    validate_pair(
        first_current,
        first_candidate,
        second_current,
        second_candidate,
        &|current: T, candidate| {
            ((!CHECK_CURRENT || current.is_finite()) && candidate.is_finite()).then_some(candidate)
        },
    )?;
    second_current.copy_from_slice(second_candidate);
    first_current.copy_from_slice(first_candidate);
    Ok(())
}

fn checked_update<T: NumericElement>(updated: T) -> Option<T> {
    updated.is_finite().then_some(updated)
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
    validate_pair(
        first_current,
        first_candidate,
        second_current,
        second_candidate,
        &|current, candidate| checked_update(step(current, candidate)),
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
    let update = |current, candidate| checked_update(step(current, candidate));
    scan_slice(
        first_current,
        first_candidate,
        0,
        &update,
        |index, value| {
            first[index] = value;
        },
    )?;
    scan_slice(
        second_current,
        second_candidate,
        first_len,
        &update,
        |index, value| {
            second[index] = value;
        },
    )?;
    second_current.copy_from_slice(second);
    first_current.copy_from_slice(first);
    Ok(())
}
