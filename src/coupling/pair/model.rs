use crate::{MatchesInterfaceDimensions, Partition, Relaxation, Transfer};

/// Associated-type bundle for one coupled partition pair.
///
/// The bundle prevents a chain of independent generic parameters while
/// retaining static dispatch for every constituent policy.
pub trait PairModel<T>
where
    T: Clone,
{
    /// First physics partition.
    type First: Partition<T>;
    /// Second physics partition.
    type Second: Partition<T>;
    /// First-output to second-input transfer.
    ///
    /// The transfer's dimensions are the first partition's output and the
    /// second partition's input, so a displacement cannot be supplied where a
    /// traction is required.
    type FirstToSecond: Transfer<
            T,
            <Self::First as Partition<T>>::OutputDim,
            <Self::Second as Partition<T>>::InputDim,
        >;
    /// Second-output to first-input transfer.
    type SecondToFirst: Transfer<
            T,
            <Self::Second as Partition<T>>::OutputDim,
            <Self::First as Partition<T>>::InputDim,
        >;
    /// Shared interface relaxation policy.
    ///
    /// The policy must accept the two incoming interface dimensions, so an
    /// Aitken tolerance for one quantity cannot be installed on another.
    type Relaxation: Relaxation<T>
        + MatchesInterfaceDimensions<
            <Self::First as Partition<T>>::InputDim,
            <Self::Second as Partition<T>>::InputDim,
        >;

    /// Borrow the first partition.
    fn first(&self) -> &Self::First;
    /// Mutably borrow the first partition.
    fn first_mut(&mut self) -> &mut Self::First;
    /// Borrow the second partition.
    fn second(&self) -> &Self::Second;
    /// Mutably borrow the second partition.
    fn second_mut(&mut self) -> &mut Self::Second;
    /// Borrow the first-to-second transfer.
    fn first_to_second(&self) -> &Self::FirstToSecond;
    /// Borrow the second-to-first transfer.
    fn second_to_first(&self) -> &Self::SecondToFirst;
    /// Mutably borrow the relaxation policy.
    fn relaxation_mut(&mut self) -> &mut Self::Relaxation;
}

/// Concrete statically dispatched partition-pair bundle.
///
/// The bundle's transfers must map each export onto the other partition's
/// input quantity. An identity transfer therefore cannot connect a pressure
/// export to a length input:
///
/// ```compile_fail
/// use aequitas::systems::si::dimensions::{Length, Pressure};
/// use aequitas::Quantity;
/// use core::convert::Infallible;
/// use core::marker::PhantomData;
/// use harmonia::{FullRelaxation, IdentityTransfer, PairComponents, PairWorkspace, Partition, Substep};
///
/// struct End<In, Out>(PhantomData<(In, Out)>);
///
/// impl<In, Out> Partition<f64> for End<In, Out> {
///     type InputDim = In;
///     type OutputDim = Out;
///     type Error = Infallible;
///     type Checkpoint = ();
///     fn checkpoint(&self) -> Self::Checkpoint {}
///     fn restore(&mut self, _checkpoint: &Self::Checkpoint) {}
///     fn state_dimension(&self) -> usize { 1 }
///     fn input_dimension(&self) -> usize { 1 }
///     fn output_dimension(&self) -> usize { 1 }
///     fn advance(
///         &mut self,
///         _substep: Substep<f64>,
///         _state: &mut [f64],
///         _input: &[Quantity<f64, In>],
///     ) -> Result<(), Self::Error> { Ok(()) }
///     fn export(
///         &self,
///         _state: &[f64],
///         _output: &mut [Quantity<f64, Out>],
///     ) -> Result<(), Self::Error> { Ok(()) }
/// }
///
/// let model = PairComponents::new(
///     End::<Length, Pressure>(PhantomData),
///     End::<Length, Pressure>(PhantomData),
///     IdentityTransfer,
///     IdentityTransfer,
///     FullRelaxation,
/// );
/// let _workspace = PairWorkspace::for_model(&model);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairComponents<First, Second, FirstToSecond, SecondToFirst, Relax> {
    first: First,
    second: Second,
    first_to_second: FirstToSecond,
    second_to_first: SecondToFirst,
    relaxation: Relax,
}

impl<First, Second, FirstToSecond, SecondToFirst, Relax>
    PairComponents<First, Second, FirstToSecond, SecondToFirst, Relax>
{
    /// Bundle two partitions, two directed transfers, and one relaxation
    /// policy.
    #[must_use]
    pub const fn new(
        first: First,
        second: Second,
        first_to_second: FirstToSecond,
        second_to_first: SecondToFirst,
        relaxation: Relax,
    ) -> Self {
        Self {
            first,
            second,
            first_to_second,
            second_to_first,
            relaxation,
        }
    }

    /// Consume the bundle and return its constituents.
    #[must_use]
    pub fn into_parts(self) -> (First, Second, FirstToSecond, SecondToFirst, Relax) {
        (
            self.first,
            self.second,
            self.first_to_second,
            self.second_to_first,
            self.relaxation,
        )
    }
}

impl<T, First, Second, FirstToSecond, SecondToFirst, Relax> PairModel<T>
    for PairComponents<First, Second, FirstToSecond, SecondToFirst, Relax>
where
    T: Clone,
    First: Partition<T>,
    Second: Partition<T>,
    FirstToSecond: Transfer<T, First::OutputDim, Second::InputDim>,
    SecondToFirst: Transfer<T, Second::OutputDim, First::InputDim>,
    Relax: Relaxation<T> + MatchesInterfaceDimensions<First::InputDim, Second::InputDim>,
{
    type First = First;
    type Second = Second;
    type FirstToSecond = FirstToSecond;
    type SecondToFirst = SecondToFirst;
    type Relaxation = Relax;

    #[inline]
    fn first(&self) -> &Self::First {
        &self.first
    }

    #[inline]
    fn first_mut(&mut self) -> &mut Self::First {
        &mut self.first
    }

    #[inline]
    fn second(&self) -> &Self::Second {
        &self.second
    }

    #[inline]
    fn second_mut(&mut self) -> &mut Self::Second {
        &mut self.second
    }

    #[inline]
    fn first_to_second(&self) -> &Self::FirstToSecond {
        &self.first_to_second
    }

    #[inline]
    fn second_to_first(&self) -> &Self::SecondToFirst {
        &self.second_to_first
    }

    #[inline]
    fn relaxation_mut(&mut self) -> &mut Self::Relaxation {
        &mut self.relaxation
    }
}
