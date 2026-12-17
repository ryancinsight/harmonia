use super::RelaxationError;

/// Fixed-point update policy for a coupled interface pair.
///
/// The slices are canonical base scalars. Dimension agreement with the two
/// incoming interfaces is [`MatchesInterfaceDimensions`](super::MatchesInterfaceDimensions).
/// The coupling loop projects quantity-typed interfaces to these scalars once
/// per update and writes the base results back.
pub trait Relaxation<T> {
    /// Begin a coupling window with no history from an earlier window.
    ///
    /// Stateful policies reset the numerical history used to relate successive
    /// fixed-point iterations. Allocated workspace capacity may be retained.
    /// Stateless policies use this default no-op implementation.
    fn begin_window(&mut self) {}

    /// Update both current interfaces toward their candidates in place.
    ///
    /// The two interfaces are presented together so a stateful policy can
    /// derive one update from the complete coupled iteration and retain history
    /// across iterations within the current window. The implementation must
    /// update neither slice when it returns an error.
    ///
    /// # Errors
    ///
    /// Returns a dimension or value failure if the pair cannot be updated.
    fn update_pair(
        &mut self,
        first_current: &mut [T],
        first_candidate: &[T],
        second_current: &mut [T],
        second_candidate: &[T],
    ) -> Result<(), RelaxationError>;
}

/// Declares that a relaxation policy may update interfaces of these dimensions.
///
/// [`FullRelaxation`](super::FullRelaxation) and
/// [`FixedRelaxation`](super::FixedRelaxation) accept every dimension.
/// [`AitkenRelaxation`](super::AitkenRelaxation) accepts only the dimensions of
/// the tolerances passed to its constructor.
pub trait MatchesInterfaceDimensions<DFirst, DSecond> {}

impl<DFirst, DSecond> MatchesInterfaceDimensions<DFirst, DSecond> for super::FullRelaxation {}

impl<T, DFirst, DSecond> MatchesInterfaceDimensions<DFirst, DSecond> for super::FixedRelaxation<T> {}

impl<T, DFirst, DSecond> MatchesInterfaceDimensions<DFirst, DSecond>
    for super::AitkenRelaxation<T, DFirst, DSecond>
{
}
