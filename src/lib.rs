#![cfg_attr(doc, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")))]
//!
//! # no-std
//! This crate is no-std and no-alloc.
//!
//! # unsafe
//! Several traits in this crate are unsafe, like [`Adapter`]. If they are
//! implemented incorrectly, you will cause memory unsafety.

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(test)]
extern crate std;

mod lens;
#[doc(hidden)]
mod type_lists;

pub use lens::{
    Lens,
    LensMut,
    LensSlice,
    LensSliceMut,
};
pub mod prelude;

use core::ptr::{
    self,
    NonNull,
};

use crate::type_lists::{
    ConsPtr,
    ConsSlice,
    Nil,
    TupleSet,
};

/// A field that can be lensed.
pub trait Field {
    /// The type that this field points to.
    type Type;
}

/// Defines the position at which a [`Field`] can be accessed in `self`.
///
/// # Safety
/// 1. `(self.as_ptr()).byte_add(Self::OFFSET).cast::<F::Type>()` must point to
///    a valid instance of `F::Type` inside `self`.
pub unsafe trait Adapter<F>: Sized
where
    F: Field,
{
    /// The byte offset of the <code>[F](Field)::Type</code> in `self`.
    const OFFSET: usize;
}

/// Access for a set of [`Field`] through a [`Lens`].
pub trait Lenses<'a, T>
where
    T: TupleSet,
{
    /// Create a [`Lens`] to access the fields.
    fn lens(self) -> Lens<'a, T>;
}

/// Access for a set of [`Field`] through a [`LensMut`].
pub trait LensesMut<'a, T>
where
    T: TupleSet,
{
    /// Create a [`LensMut`] to access the fields.
    fn lens_mut(self) -> LensMut<'a, T>;
}

/// Access for a slice to a set of [`Field`] through a [`LensSlice`].
pub trait LensesSlice<'a, T>
where
    T: TupleSet,
{
    /// Create a [`LensSlice`] to access the fields.
    fn lens_slice(self) -> LensSlice<'a, T>;
}

/// Mutable access for a slice of [`Field`] through a [`LensSliceMut`].
pub trait LensesSliceMut<'a, T>
where
    T: TupleSet,
{
    /// Create a [`LensSliceMut`] to mutably access the value.
    fn lens_slice_mut(self) -> LensSliceMut<'a, T>;
}

macro_rules! impl_lenses {
    ($($ty:ident),+ $(,)?) => {
        impl<'a, T, $($ty),+> Lenses<'a, ($($ty,)+)> for &'a T
        where
            T: $(Adapter<$ty> +)+,
            $($ty: 'static + Field),+
        {
            #[inline]
            fn lens(self) -> Lens<'a, ($($ty,)+)> {
                let base: *const T = ptr::from_ref(self);
                Lens::new(
                    impl_lenses!(
                        @nest @ ConsPtr => { $(
                            // SAFETY: If `Adapter` is implemented correctly
                            // these adds on the base pointer produce correct
                            // pointers into self.
                            unsafe {
                                NonNull::new_unchecked(
                                    base
                                        .byte_add(<T as Adapter<$ty>>::OFFSET)
                                        .cast_mut()
                                        .cast()
                                )
                            }
                        ),+} => { } => { Nil }
                    )
                )
            }
        }

        impl<'a, T, $($ty),+> LensesMut<'a, ($($ty,)+)> for &'a mut T
        where
            T: $(Adapter<$ty> +)+,
            $($ty: 'static + Field),+
        {
            #[inline]
            fn lens_mut(self) -> LensMut<'a, ($($ty,)+)> {
                const {
                    assert!(
                        $crate::ranges_disjoint(&[$((
                            <T as Adapter<$ty>>::OFFSET,
                            size_of::<<$ty as Field>::Type>(),
                        )),+]),
                        "flense: fields in a `LensMut` must not alias overlapping bytes",
                    );
                }
                // Take the unique retag exactly once. Calling
                // `ptr::from_mut(self)` per field would invalidate every
                // earlier retag under stacked borrows, leaving all but the
                // last field pointer dangling.
                let base: *mut T = ptr::from_mut(self);
                LensMut::new(
                    impl_lenses!(
                        @nest @ ConsPtr => { $(
                            // SAFETY: If `Adapter` is implemented correctly
                            // these adds on the base pointer produce correct
                            // pointers into self. Field byte ranges are
                            // verified disjoint by the const block above.
                            unsafe {
                                NonNull::new_unchecked(
                                    base
                                        .byte_add(<T as Adapter<$ty>>::OFFSET)
                                        .cast()
                                )
                            }
                        ),+} => { } => { Nil }
                    )
                )
            }
        }

        impl<'a, T, $($ty),+> LensesSlice<'a, ($($ty,)+)> for &'a [T]
        where
            T: $(Adapter<$ty> +)+,
            $($ty: 'static + Field),+
        {
            #[inline]
            fn lens_slice(self) -> LensSlice<'a, ($($ty,)+)> {
                let base: *const T = self.as_ptr();
                let len = self.len();
                LensSlice::new(
                    impl_lenses!(
                        @nest @ ConsSlice => { $((
                            // SAFETY: If `Adapter` is implemented correctly
                            // these adds on the base pointer produce correct
                            // pointers into self.
                            unsafe {
                                NonNull::new_unchecked(
                                    base
                                        .byte_add(<T as Adapter<$ty>>::OFFSET)
                                        .cast_mut()
                                        .cast()
                                )
                            },
                            size_of::<T>()
                        )),+} => { } => { Nil }
                    ),
                    len,
                )
            }
        }

        impl<'a, T, $($ty),+> LensesSliceMut<'a, ($($ty,)+)> for &'a mut [T]
        where
            T: $(Adapter<$ty> +)+,
            $($ty: 'static + Field),+
        {
            #[inline]
            fn lens_slice_mut(self) -> LensSliceMut<'a, ($($ty,)+)> {
                const {
                    assert!(
                        $crate::ranges_disjoint(&[$((
                            <T as Adapter<$ty>>::OFFSET,
                            size_of::<<$ty as Field>::Type>(),
                        )),+]),
                        "flense: fields in a `LensSliceMut` must not alias overlapping bytes",
                    );
                }
                // Take the unique retag of the slice exactly once; see the
                // matching comment in `lens_mut`.
                let len = self.len();
                let base: *mut T = self.as_mut_ptr();
                LensSliceMut::new(
                    impl_lenses!(
                        @nest @ ConsSlice => { $((
                            // SAFETY: If `Adapter` is implemented correctly
                            // these adds on the base pointer produce correct
                            // pointers into self. Field byte ranges are
                            // verified disjoint by the const block above.
                            unsafe {
                                NonNull::new_unchecked(
                                    base
                                        .byte_add(<T as Adapter<$ty>>::OFFSET)
                                        .cast()
                                )
                            },
                            size_of::<T>()
                        )),+} => { } => { Nil }
                    ),
                    len,
                )
            }
        }
    };

    (@nest @ $ty:ident => { } => { } => { $($repr:tt)* }) => {
        $($repr)*
    };
    (@nest @ $ty:ident => { } => { $head:expr $(, $rev:expr)* } => { $($repr:tt)* }) => {
        impl_lenses!(@nest @ $ty => { } => { $($rev),* } => { $ty($head, $($repr)*) })
    };
    (@nest @ $ty:ident => { $head:expr $(, $items:expr)* } => { $($rev:expr),* } => { $($repr:tt)* }) => {
        impl_lenses!(@nest @ $ty => { $($items),* } => { $head $(, $rev)* } => { $($repr)* })
    }
}

impl_lenses!(A);
impl_lenses!(A, B);
impl_lenses!(A, B, C);
impl_lenses!(A, B, C, D);
impl_lenses!(A, B, C, D, E);
impl_lenses!(A, B, C, D, E, F);
impl_lenses!(A, B, C, D, E, F, G);
impl_lenses!(A, B, C, D, E, F, G, H);
impl_lenses!(A, B, C, D, E, F, G, H, I);
impl_lenses!(A, B, C, D, E, F, G, H, I, J);
impl_lenses!(A, B, C, D, E, F, G, H, I, J, K);
impl_lenses!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_lenses!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_lenses!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_lenses!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_lenses!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

/// Compile-time check that no two `(offset, size)` byte ranges overlap.
///
/// Used by the [`LensesMut`] and [`LensesSliceMut`] impls to reject
/// constructing a mutable lens whose fields would alias the same bytes, which
/// would be undefined behavior the moment two `&mut` were taken.
///
/// Returns `true` when all ranges are pairwise disjoint.
#[doc(hidden)]
#[must_use]
#[allow(
    clippy::indexing_slicing,
    reason = "indices are bounded by N at every site"
)]
pub const fn ranges_disjoint<const N: usize>(ranges: &[(usize, usize); N]) -> bool {
    let mut i = 0;
    while i < N {
        let (a_off, a_size) = ranges[i];
        let a_end = a_off + a_size;
        let mut j = i + 1;
        while j < N {
            let (b_off, b_size) = ranges[j];
            let b_end = b_off + b_size;
            // Two half-open ranges [a_off, a_end) and [b_off, b_end) overlap
            // iff a_off < b_end && b_off < a_end.
            if a_off < b_end && b_off < a_end {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    true
}
