use core::ptr::NonNull;

use crate::Field;

/// Adapts flattened tuples into [`Cons`] chains as a [`ConsSet`].
pub trait TupleSet: 'static + Sized {
    /// The same list but formed with [`ConsPtr`] chains.
    type ConsPtr: ConsSet;
    /// The same list but formed with [`ConsSlice`] chains.
    type ConsSlice: ConsSet;
}

/// Adapts [`Cons`] chains into flattened tuples as a [`TupleSet`].
pub trait ConsSet: Sized {
    type Head: Field;
    type Tail: ConsSet;

    type Tuple: TupleSet;

    #[inline]
    fn then_ptr<Next>(self, next: NonNull<Next::Type>) -> ConsPtr<Next, Self>
    where
        Next: Field,
    {
        ConsPtr(next, self)
    }

    #[inline]
    fn then_slice<Next>(self, next: (NonNull<Next::Type>, usize)) -> ConsSlice<Next, Self>
    where
        Next: Field,
    {
        ConsSlice(next, self)
    }
}

/// Terminates a list.
#[derive(Clone, Copy)]
pub struct Nil;

impl Field for Nil {
    type Type = Self;
}

pub trait Cons<Head, Tail> {}

/// List construction through concatenation of pointers.
pub struct ConsPtr<Head, Tail>(pub NonNull<Head::Type>, pub Tail)
where
    Head: Field;

// Manual Clone/Copy: the derive would generate `Head: Clone + Copy` bounds
// even though `Head` is never stored as a value.
impl<Head, Tail> Clone for ConsPtr<Head, Tail>
where
    Head: Field,
    Tail: Clone,
{
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0, self.1.clone())
    }
}
impl<Head, Tail> Copy for ConsPtr<Head, Tail>
where
    Head: Field,
    Tail: Copy,
{
}
impl<Head, Tail> Cons<Head, Tail> for ConsPtr<Head, Tail> where Head: Field {}

/// List construction through concatenation of pointers and strides.
pub struct ConsSlice<Head, Tail>(pub (NonNull<Head::Type>, usize), pub Tail)
where
    Head: Field;

// Manual Clone/Copy: see [`ConsPtr`]'s impls.
impl<Head, Tail> Clone for ConsSlice<Head, Tail>
where
    Head: Field,
    Tail: Clone,
{
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0, self.1.clone())
    }
}
impl<Head, Tail> Copy for ConsSlice<Head, Tail>
where
    Head: Field,
    Tail: Copy,
{
}
impl<Head, Tail> Cons<Head, Tail> for ConsSlice<Head, Tail> where Head: Field {}

/// Assists with compile-time set-inclusion tests.
///
/// `Index` is a unary number indicated by tuple nesting.
pub trait Contains<T, Index> {
    type Remainder: ConsSet;
}

// Base case, head of list is T
impl<T, Tail> Contains<T, ()> for ConsPtr<T, Tail>
where
    T: Field,
    Tail: ConsSet,
{
    type Remainder = Tail;
}
impl<T, Tail> Contains<T, ()> for ConsSlice<T, Tail>
where
    T: Field,
    Tail: ConsSet,
{
    type Remainder = Tail;
}

// Recursive case, tail contains T
impl<T, Index, Head, Tail> Contains<T, (Index,)> for ConsPtr<Head, Tail>
where
    Head: Field,
    Tail: Contains<T, Index>,
    ConsPtr<Head, Tail::Remainder>: ConsSet,
{
    type Remainder = ConsPtr<Head, Tail::Remainder>;
}
impl<T, Index, Head, Tail> Contains<T, (Index,)> for ConsSlice<Head, Tail>
where
    Head: Field,
    Tail: Contains<T, Index>,
    ConsSlice<Head, Tail::Remainder>: ConsSet,
{
    type Remainder = ConsSlice<Head, Tail::Remainder>;
}

/// Read the pointer cell for field `T` from a chain.
///
/// Implemented for both [`ConsPtr`] and [`ConsSlice`] chains, since both carry
/// a <code>[NonNull]<T::Type></code> per cell.
pub trait GetPtr<T, Index>: Contains<T, Index>
where
    T: Field,
{
    /// Return the pointer cell for `T`.
    fn get_ptr(&self) -> NonNull<T::Type>;
}

// Base case: head of a `ConsPtr` is `T`.
impl<T, Tail> GetPtr<T, ()> for ConsPtr<T, Tail>
where
    T: Field,
    Tail: ConsSet,
{
    #[inline]
    fn get_ptr(&self) -> NonNull<T::Type> {
        self.0
    }
}

// Base case: head of a `ConsSlice` is `T`.
impl<T, Tail> GetPtr<T, ()> for ConsSlice<T, Tail>
where
    T: Field,
    Tail: ConsSet,
{
    #[inline]
    fn get_ptr(&self) -> NonNull<T::Type> {
        self.0.0
    }
}

// Recursive case: tail of a `ConsPtr` contains `T`.
impl<T, Index, Head, Tail> GetPtr<T, (Index,)> for ConsPtr<Head, Tail>
where
    T: Field,
    Head: Field,
    Tail: GetPtr<T, Index>,
    ConsPtr<Head, <Tail as Contains<T, Index>>::Remainder>: ConsSet,
{
    #[inline]
    fn get_ptr(&self) -> NonNull<T::Type> {
        self.1.get_ptr()
    }
}

// Recursive case: tail of a `ConsSlice` contains `T`.
impl<T, Index, Head, Tail> GetPtr<T, (Index,)> for ConsSlice<Head, Tail>
where
    T: Field,
    Head: Field,
    Tail: GetPtr<T, Index>,
    ConsSlice<Head, <Tail as Contains<T, Index>>::Remainder>: ConsSet,
{
    #[inline]
    fn get_ptr(&self) -> NonNull<T::Type> {
        self.1.get_ptr()
    }
}

/// Read the per-element stride for field `T` from a [`ConsSlice`] chain.
///
/// Like [`GetPtr`] but specific to slice chains, which additionally carry a
/// `usize` stride per cell.
pub trait GetStride<T, Index>: Contains<T, Index>
where
    T: Field,
{
    /// Return the stride for `T` in bytes.
    fn get_stride(&self) -> usize;
}

// Base case: head of `Self` is `T`.
impl<T, Tail> GetStride<T, ()> for ConsSlice<T, Tail>
where
    T: Field,
    Tail: ConsSet,
{
    #[inline]
    fn get_stride(&self) -> usize {
        self.0.1
    }
}

// Recursive case: tail contains `T`.
impl<T, Index, Head, Tail> GetStride<T, (Index,)> for ConsSlice<Head, Tail>
where
    T: Field,
    Head: Field,
    Tail: GetStride<T, Index>,
    ConsSlice<Head, <Tail as Contains<T, Index>>::Remainder>: ConsSet,
{
    #[inline]
    fn get_stride(&self) -> usize {
        self.1.get_stride()
    }
}

/// Removes the field `T` from a [`ConsPtr`] chain by value.
///
/// Pointer-chain analogue of [`PluckSlice`].
pub trait PluckPtr<T, Index>: Sized
where
    T: Field,
{
    /// `Self` with the cell for `T` removed.
    type Remainder;

    /// Pull the cell for `T` out of `self`, returning its payload and the
    /// shortened chain.
    fn pluck_ptr(self) -> (NonNull<T::Type>, Self::Remainder);
}

// Base case: head of `Self` is `T`.
impl<T, Tail> PluckPtr<T, ()> for ConsPtr<T, Tail>
where
    T: Field,
{
    type Remainder = Tail;

    #[inline]
    fn pluck_ptr(self) -> (NonNull<T::Type>, Tail) {
        (self.0, self.1)
    }
}

// Recursive case: pluck from tail, rebuild head on top.
impl<T, Index, Head, Tail> PluckPtr<T, (Index,)> for ConsPtr<Head, Tail>
where
    T: Field,
    Head: Field,
    Tail: PluckPtr<T, Index>,
{
    type Remainder = ConsPtr<Head, <Tail as PluckPtr<T, Index>>::Remainder>;

    #[inline]
    fn pluck_ptr(self) -> (NonNull<T::Type>, Self::Remainder) {
        let (target, tail_remainder) = self.1.pluck_ptr();
        (target, ConsPtr(self.0, tail_remainder))
    }
}

/// Removes the field `T` from a [`ConsSlice`] chain by value.
///
/// `Index` is a unary number (tuple nesting) indicating the shrinking-list
/// position of `T` within `Self`. The associated `Remainder` is `Self` with the
/// cell for `T` excised, preserving the relative order of the remaining cells
/// (and crucially, their original pointer/stride payloads).
///
/// Combined with [`SculptSlice`], this lets us rebuild both the picked subset
/// and the leftover lens from a single chain of [`Contains`]-driven indices,
/// with no separate "original index" bookkeeping required: each cell's
/// `(NonNull, usize)` payload travels with it through plucks, so the runtime
/// values end up in their correct slots automatically.
pub trait PluckSlice<T, Index>: Sized
where
    T: Field,
{
    /// `Self` with the cell for `T` excised.
    type Remainder;

    /// Pull the cell for `T` out of `self`, returning its payload and the
    /// shortened chain.
    fn pluck_slice(self) -> ((NonNull<T::Type>, usize), Self::Remainder);
}

// Base case: head of `Self` is `T`.
impl<T, Tail> PluckSlice<T, ()> for ConsSlice<T, Tail>
where
    T: Field,
{
    type Remainder = Tail;

    #[inline]
    fn pluck_slice(self) -> ((NonNull<T::Type>, usize), Tail) {
        (self.0, self.1)
    }
}

// Recursive case: pluck from tail, rebuild head on top.
impl<T, Index, Head, Tail> PluckSlice<T, (Index,)> for ConsSlice<Head, Tail>
where
    T: Field,
    Head: Field,
    Tail: PluckSlice<T, Index>,
{
    type Remainder = ConsSlice<Head, <Tail as PluckSlice<T, Index>>::Remainder>;

    #[inline]
    fn pluck_slice(self) -> ((NonNull<T::Type>, usize), Self::Remainder) {
        let (target, tail_remainder) = self.1.pluck_slice();
        (target, ConsSlice(self.0, tail_remainder))
    }
}

/// Reshapes a [`ConsPtr`] chain into a target chain.
///
/// `Indices` is a tuple-nested list of unary indices, one per element of
/// `Target`, each giving the *shrinking-list* position of that element in the
/// chain at the corresponding recursion step. Drives a sequence of
/// [`PluckSlice`] operations.
///
/// Returns `(Target, Self::Remainder)`. The remainder preserves the original
/// relative order of cells not picked into `Target`.
pub trait SculptPtr<Target, Indices>: Sized {
    /// The remainder after extracting `Target`.
    type Remainder;

    /// Reshape self, returning the rebuilt target and the leftover.
    fn sculpt_ptr(self) -> (Target, Self::Remainder);
}

// Base case: empty target - everything is leftover.
impl<S> SculptPtr<Nil, ()> for S {
    type Remainder = S;

    #[inline]
    fn sculpt_ptr(self) -> (Nil, S) {
        (Nil, self)
    }
}

// Recursive case: pluck `THead` then sculpt `TTail` from the remainder.
impl<S, THead, TTail, IHead, ITail> SculptPtr<ConsPtr<THead, TTail>, (IHead, ITail)> for S
where
    THead: Field,
    S: PluckPtr<THead, IHead>,
    <S as PluckPtr<THead, IHead>>::Remainder: SculptPtr<TTail, ITail>,
{
    type Remainder =
        <<S as PluckPtr<THead, IHead>>::Remainder as SculptPtr<TTail, ITail>>::Remainder;

    #[inline]
    fn sculpt_ptr(self) -> (ConsPtr<THead, TTail>, Self::Remainder) {
        let (head_payload, after_pluck) = self.pluck_ptr();
        let (tail, leftover) = after_pluck.sculpt_ptr();
        (ConsPtr(head_payload, tail), leftover)
    }
}

/// Reshapes a [`ConsSlice`] chain into a target chain.
///
/// `Indices` is a tuple-nested list of unary indices, one per element of
/// `Target`, each giving the *shrinking-list* position of that element in the
/// chain at the corresponding recursion step. Drives a sequence of
/// [`PluckSlice`] operations.
///
/// Returns `(Target, Self::Remainder)`. The remainder preserves the original
/// relative order of cells not picked into `Target`.
pub trait SculptSlice<Target, Indices>: Sized {
    /// The remainder after extracting `Target`.
    type Remainder;

    /// Reshape self, returning the rebuilt target and the leftover.
    fn sculpt_slice(self) -> (Target, Self::Remainder);
}

// Base case: empty target - everything is leftover.
impl<S> SculptSlice<Nil, ()> for S {
    type Remainder = S;

    #[inline]
    fn sculpt_slice(self) -> (Nil, S) {
        (Nil, self)
    }
}

// Recursive case: pluck `THead` then sculpt `TTail` from the remainder.
impl<S, THead, TTail, IHead, ITail> SculptSlice<ConsSlice<THead, TTail>, (IHead, ITail)> for S
where
    THead: Field,
    S: PluckSlice<THead, IHead>,
    <S as PluckSlice<THead, IHead>>::Remainder: SculptSlice<TTail, ITail>,
{
    type Remainder =
        <<S as PluckSlice<THead, IHead>>::Remainder as SculptSlice<TTail, ITail>>::Remainder;

    #[inline]
    fn sculpt_slice(self) -> (ConsSlice<THead, TTail>, Self::Remainder) {
        let (head_payload, after_pluck) = self.pluck_slice();
        let (tail, leftover) = after_pluck.sculpt_slice();
        (ConsSlice(head_payload, tail), leftover)
    }
}

macro_rules! impl_lists {
    ($N:literal $(@ $($variant:ident),* $(,)?)?) => {
        impl$(<$($variant,)*>)? TupleSet for ($($($variant,)*)?)
        $(where $($variant: 'static + Field),*)?
        {
            type ConsPtr = impl_lists!(@cons @ ConsPtr => { $($($variant),*)? } => { } => { Nil });
            type ConsSlice = impl_lists!(@cons @ ConsSlice => { $($($variant),*)? } => { } => { Nil });
        }

        impl$(<$($variant,)*>)? ConsSet for impl_lists!(@cons @ ConsPtr => { $($($variant),*)? } => { } => { Nil })
        $(where $($variant: 'static + Field),*)?
        {
            type Head = impl_lists!(@head => { $($($variant,)*)? Nil });
            type Tail = impl_lists!(@tail @ ConsPtr => { $($($variant),*)? });

            type Tuple = ($($($variant,)*)?);
        }
        impl$(<$($variant,)*>)? ConsSet for impl_lists!(@cons @ ConsSlice => { $($($variant),*)? } => { } => { Nil })
        $(where $($variant: 'static + Field),*)?
        {
            type Head = impl_lists!(@head => { $($($variant,)*)? Nil });
            type Tail = impl_lists!(@tail @ ConsSlice => { $($($variant),*)? });

            type Tuple = ($($($variant,)*)?);
        }
    };

    (@head => { $head:tt $(, $tail:tt)* }) => {
        $head
    };
    (@tail @ $ty:ident => { $($head:tt $(, $tail:tt)*)? }) => {
        impl_lists!(@cons @ $ty => { $($($tail),*)? } => { } => { Nil })
    };

    (@cons @ $ty:ident => { } => { } => { $($repr:tt)* }) => {
        $($repr)*
    };
    (@cons @ $ty:ident => { $head:tt $(, $variant:tt)* } => { $($rev:tt),* } => { $($repr:tt)* }) => {
        impl_lists!(@cons @ $ty => { $($variant),* } => { $head $(, $rev)* } => { $($repr)* })
    };
    (@cons @ $ty:ident => {  } => { $head:tt $(, $rev:tt)* } => { $($repr:tt)* }) => {
        impl_lists!(@cons @ $ty => { } => { $($rev),* } => { $ty<$head, $($repr)*> })
    };
}

impl TupleSet for () {
    type ConsPtr = Nil;
    type ConsSlice = Nil;
}
impl ConsSet for Nil {
    type Head = Self;
    type Tail = Self;

    type Tuple = ();
}

impl_lists!(1 @ A);
impl_lists!(2 @ A, B);
impl_lists!(3 @ A, B, C);
impl_lists!(4 @ A, B, C, D);
impl_lists!(5 @ A, B, C, D, E);
impl_lists!(6 @ A, B, C, D, E, F);
impl_lists!(7 @ A, B, C, D, E, F, G);
impl_lists!(8 @ A, B, C, D, E, F, G, H);
impl_lists!(9 @ A, B, C, D, E, F, G, H, I);
impl_lists!(10 @ A, B, C, D, E, F, G, H, I, J);
impl_lists!(11 @ A, B, C, D, E, F, G, H, I, J, K);
impl_lists!(12 @ A, B, C, D, E, F, G, H, I, J, K, L);
impl_lists!(13 @ A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_lists!(14 @ A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_lists!(15 @ A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_lists!(16 @ A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);
