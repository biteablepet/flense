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

use core::{
    marker::PhantomData,
    ptr::{
        self,
        NonNull,
    },
};

use crate::type_lists::{
    ConsPtr,
    ConsSet,
    ConsSlice,
    GetPtr,
    GetStride,
    Nil,
    SculptPtr,
    SculptSlice,
    TupleSet,
};

#[cfg(test)]
extern crate std;

#[doc(hidden)]
pub mod type_lists;

pub mod prelude;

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

/// Reified lens.
pub struct Lens<'a, T>
where
    T: TupleSet,
{
    storage: T::ConsPtr,
    _phantom: PhantomData<&'a ()>,
}

impl<'a, T> Lens<'a, T>
where
    T: TupleSet,
{
    #[inline]
    const fn new(storage: T::ConsPtr) -> Self {
        Self {
            storage,
            _phantom: PhantomData,
        }
    }

    /// Split `self` into two lenses.
    ///
    /// `Lhs` is the tuple of fields that should appear in the left-hand
    /// returned lens; the right-hand lens contains the remaining fields.
    ///
    /// `Indices` is a single tuple-nested list of shrinking-list positions (one
    /// per element of `Lhs`) and should be inferred; pass `_` at the call site.
    #[expect(clippy::type_complexity, reason = "necessary type inference")]
    #[inline]
    pub fn split<Lhs, Indices>(
        self,
    ) -> (
        Lens<'a, Lhs>,
        Lens<'a, <<T::ConsPtr as SculptPtr<Lhs::ConsPtr, Indices>>::Remainder as ConsSet>::Tuple>,
    )
    where
        Lhs: TupleSet,
        T::ConsPtr: SculptPtr<Lhs::ConsPtr, Indices>,
        <T::ConsPtr as SculptPtr<Lhs::ConsPtr, Indices>>::Remainder: ConsSet<
            Tuple: TupleSet<ConsPtr = <T::ConsPtr as SculptPtr<Lhs::ConsPtr, Indices>>::Remainder>,
        >,
    {
        let (lhs_storage, rem_storage) = self.storage.sculpt_ptr();
        (
            Lens {
                storage: lhs_storage,
                _phantom: PhantomData,
            },
            Lens {
                storage: rem_storage,
                _phantom: PhantomData,
            },
        )
    }

    /// Returns a pointer to the first lensed element of a field.
    #[inline]
    pub fn as_ptr<Elt, Index>(&self) -> *const Elt::Type
    where
        Elt: Field + 'static,
        T::ConsPtr: GetPtr<Elt, Index>,
    {
        self.storage.get_ptr().as_ptr()
    }

    /// Returns a shared reference to the lensed field.
    #[expect(
        clippy::should_implement_trait,
        reason = "signature is generic over the field type, not interchangeable with `AsRef`"
    )]
    #[inline]
    #[must_use]
    pub fn as_ref<Elt, Index>(&self) -> &'a Elt::Type
    where
        Elt: Field + 'static,
        T::ConsPtr: GetPtr<Elt, Index>,
    {
        // SAFETY: `Adapter` guarantees the stored pointer is valid for reads
        // of `Elt::Type` and properly aligned. The lens borrows the source
        // for `'a` shared, so handing out `&'a Elt::Type` aliases nothing it
        // doesn't already alias.
        unsafe { &*self.storage.get_ptr().as_ptr() }
    }
}

/// Mutable reified lens.
pub struct LensMut<'a, T>
where
    T: TupleSet,
{
    storage: T::ConsPtr,
    _phantom: PhantomData<&'a ()>,
}

impl<'a, T> LensMut<'a, T>
where
    T: TupleSet,
{
    #[inline]
    const fn new(storage: T::ConsPtr) -> Self {
        Self {
            storage,
            _phantom: PhantomData,
        }
    }

    /// Split `self` into two mutable lenses.
    ///
    /// `Lhs` is the tuple of fields that should appear in the left-hand
    /// returned lens; the right-hand lens contains the remaining fields.
    ///
    /// `Indices` is a single tuple-nested list of shrinking-list positions (one
    /// per element of `Lhs`) and should be inferred; pass `_` at the call site.
    #[expect(clippy::type_complexity, reason = "help")]
    #[inline]
    pub fn split<Lhs, Indices>(
        self,
    ) -> (
        LensMut<'a, Lhs>,
        LensMut<
            'a,
            <<T::ConsPtr as SculptPtr<Lhs::ConsPtr, Indices>>::Remainder as ConsSet>::Tuple,
        >,
    )
    where
        Lhs: TupleSet,
        T::ConsPtr: SculptPtr<Lhs::ConsPtr, Indices>,
        <T::ConsPtr as SculptPtr<Lhs::ConsPtr, Indices>>::Remainder: ConsSet<
            Tuple: TupleSet<ConsPtr = <T::ConsPtr as SculptPtr<Lhs::ConsPtr, Indices>>::Remainder>,
        >,
    {
        let (lhs_storage, rem_storage) = self.storage.sculpt_ptr();
        (
            LensMut {
                storage: lhs_storage,
                _phantom: PhantomData,
            },
            LensMut {
                storage: rem_storage,
                _phantom: PhantomData,
            },
        )
    }

    /// Returns a pointer to the first lensed element of a field.
    #[inline]
    pub fn as_ptr<Elt, Index>(&self) -> *const Elt::Type
    where
        Elt: Field + 'static,
        T::ConsPtr: GetPtr<Elt, Index>,
    {
        self.storage.get_ptr().as_ptr()
    }

    /// Returns a mutable pointer to the first lensed element of a field.
    #[inline]
    pub fn as_mut_ptr<Elt, Index>(&mut self) -> *mut Elt::Type
    where
        Elt: Field + 'static,
        T::ConsPtr: GetPtr<Elt, Index>,
    {
        self.storage.get_ptr().as_ptr()
    }

    /// Returns a shared reference to the lensed field.
    #[expect(
        clippy::should_implement_trait,
        reason = "signature is generic over the field type, not interchangeable with `AsRef`"
    )]
    #[inline]
    #[must_use]
    pub fn as_ref<Elt, Index>(&self) -> &Elt::Type
    where
        Elt: Field + 'static,
        T::ConsPtr: GetPtr<Elt, Index>,
    {
        // SAFETY: `Adapter` guarantees the stored pointer is valid for reads
        // of `Elt::Type` and properly aligned. Tying the returned reference
        // to `&self` reborrows the lens shared for the call's lifetime, so
        // no `&mut Elt::Type` can coexist.
        unsafe { &*self.storage.get_ptr().as_ptr() }
    }

    /// Returns a unique reference to the lensed field.
    #[expect(
        clippy::should_implement_trait,
        reason = "signature is generic over the field type, not interchangeable with `AsMut`"
    )]
    #[inline]
    #[must_use]
    pub fn as_mut<Elt, Index>(&mut self) -> &mut Elt::Type
    where
        Elt: Field + 'static,
        T::ConsPtr: GetPtr<Elt, Index>,
    {
        // SAFETY: `Adapter` guarantees the stored pointer is valid for reads
        // and writes of `Elt::Type` and properly aligned. `&mut self`
        // reborrows the lens uniquely for the call's lifetime, so the
        // returned `&mut` cannot alias any other reference reachable through
        // the lens.
        unsafe { &mut *self.storage.get_ptr().as_ptr() }
    }
}

/// Reified lens into contiguous memory.
#[derive(Debug, PartialEq, Eq)]
pub struct LensSlice<'a, T>
where
    T: TupleSet,
{
    storage: T::ConsSlice,
    len: usize,
    _phantom: PhantomData<&'a ()>,
}

// Manual Clone/Copy: the derive would add `T: Clone + Copy` bounds even
// though `T` is purely a phantom type-set tag.
impl<T> Clone for LensSlice<'_, T>
where
    T: TupleSet,
    T::ConsSlice: Clone,
{
    #[inline]
    fn clone(&self) -> Self {
        Self {
            storage: self.storage.clone(),
            len: self.len,
            _phantom: PhantomData,
        }
    }
}
impl<T> Copy for LensSlice<'_, T>
where
    T: TupleSet,
    T::ConsSlice: Copy,
{
}

impl<'a, T> LensSlice<'a, T>
where
    T: TupleSet,
{
    #[inline]
    const fn new(storage: T::ConsSlice, len: usize) -> Self {
        Self {
            storage,
            len,
            _phantom: PhantomData,
        }
    }

    /// Split `self` into two lenses.
    ///
    /// `Lhs` is the tuple of fields that should appear in the left-hand
    /// returned lens; the right-hand lens contains the remaining fields.
    ///
    /// `Indices` is a single tuple-nested list of shrinking-list positions (one
    /// per element of `Lhs`) and should be inferred; pass `_` at the call site.
    #[expect(clippy::type_complexity, reason = "help")]
    #[inline]
    pub fn split<Lhs, Indices>(
        self,
    ) -> (
        LensSlice<'a, Lhs>,
        LensSlice<
            'a,
            <<T::ConsSlice as SculptSlice<Lhs::ConsSlice, Indices>>::Remainder as ConsSet>::Tuple,
        >,
    )
    where
        Lhs: TupleSet,
        T::ConsSlice: SculptSlice<Lhs::ConsSlice, Indices>,
        <T::ConsSlice as SculptSlice<Lhs::ConsSlice, Indices>>::Remainder: ConsSet<
            Tuple: TupleSet<
                ConsSlice = <T::ConsSlice as SculptSlice<Lhs::ConsSlice, Indices>>::Remainder,
            >,
        >,
    {
        let (lhs_storage, rem_storage) = self.storage.sculpt_slice();
        (
            LensSlice {
                storage: lhs_storage,
                len: self.len,
                _phantom: PhantomData,
            },
            LensSlice {
                storage: rem_storage,
                len: self.len,
                _phantom: PhantomData,
            },
        )
    }

    /// Returns a pointer to the first lensed element of a field.
    #[inline]
    pub fn as_ptr<Elt, Index>(&self) -> *const Elt::Type
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index>,
    {
        self.storage.get_ptr().as_ptr()
    }

    /// Returns a shared reference to the `i`-th lensed element of a field, or
    /// `None` if `i >= self.len()`.
    #[inline]
    #[must_use]
    pub fn get<Elt, Index>(&self, i: usize) -> Option<&'a Elt::Type>
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index> + GetStride<Elt, Index>,
    {
        if i < self.len {
            // SAFETY: `i < self.len` checked above.
            Some(unsafe { self.get_unchecked::<Elt, _>(i) })
        } else {
            None
        }
    }

    /// Returns a shared reference to the `i`-th lensed element of a field,
    /// without bounds checking.
    ///
    /// # Safety
    /// `i` must be `< self.len()`.
    #[inline]
    #[must_use]
    pub unsafe fn get_unchecked<Elt, Index>(&self, i: usize) -> &'a Elt::Type
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index> + GetStride<Elt, Index>,
    {
        let base: *const Elt::Type = self.storage.get_ptr().as_ptr();
        let stride = self.storage.get_stride();
        // SAFETY: By the caller's contract `i < self.len()`, so the offset
        // `stride * i` lands inside the original slice. `Adapter` guarantees
        // the resulting pointer is valid for reads of `Elt::Type` and
        // properly aligned. The lens holds a shared borrow of the source
        // for `'a`.
        unsafe { &*base.cast::<u8>().add(stride * i).cast::<Elt::Type>() }
    }

    /// Returns the number of lensed elements.
    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns the number of bytes between lensed elements of a field.
    #[inline]
    pub fn stride<Elt, Index>(&self) -> usize
    where
        Elt: Field + 'static,
        T::ConsSlice: GetStride<Elt, Index>,
    {
        self.storage.get_stride()
    }

    /// Returns `true` if the lens has a length of 0.
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// Mutable reified lens into contiguous memory.
#[derive(Debug, PartialEq, Eq)]
pub struct LensSliceMut<'a, T>
where
    T: TupleSet,
{
    storage: T::ConsSlice,
    len: usize,
    _phantom: PhantomData<&'a ()>,
}

impl<'a, T> LensSliceMut<'a, T>
where
    T: TupleSet,
{
    #[inline]
    const fn new(storage: T::ConsSlice, len: usize) -> Self {
        Self {
            storage,
            len,
            _phantom: PhantomData,
        }
    }

    /// Split `self` into two mutable slice lenses.
    ///
    /// `Lhs` is the tuple of fields that should appear in the left-hand
    /// returned lens; the right-hand lens contains the remaining fields.
    ///
    /// `Indices` is a single tuple-nested list of shrinking-list positions (one
    /// per element of `Lhs`) and should be inferred; pass `_` at the call site.
    #[expect(clippy::type_complexity, reason = "necessary type inference")]
    #[inline]
    pub fn split<Lhs, Indices>(
        self,
    ) -> (
        LensSliceMut<'a, Lhs>,
        LensSliceMut<
            'a,
            <<T::ConsSlice as SculptSlice<Lhs::ConsSlice, Indices>>::Remainder as ConsSet>::Tuple,
        >,
    )
    where
        Lhs: TupleSet,
        T::ConsSlice: SculptSlice<Lhs::ConsSlice, Indices>,
        <T::ConsSlice as SculptSlice<Lhs::ConsSlice, Indices>>::Remainder: ConsSet<
            Tuple: TupleSet<
                ConsSlice = <T::ConsSlice as SculptSlice<Lhs::ConsSlice, Indices>>::Remainder,
            >,
        >,
    {
        let (lhs_storage, rem_storage) = self.storage.sculpt_slice();
        (
            LensSliceMut {
                storage: lhs_storage,
                len: self.len,
                _phantom: PhantomData,
            },
            LensSliceMut {
                storage: rem_storage,
                len: self.len,
                _phantom: PhantomData,
            },
        )
    }

    /// Returns a pointer to the first lensed element of a field.
    #[inline]
    pub fn as_ptr<Elt, Index>(&self) -> *const Elt::Type
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index>,
    {
        self.storage.get_ptr().as_ptr()
    }

    /// Returns a mutable pointer to the first lensed element of a field.
    #[inline]
    pub fn as_mut_ptr<Elt, Index>(&mut self) -> *mut Elt::Type
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index>,
    {
        self.storage.get_ptr().as_ptr()
    }

    /// Returns a shared reference to the `i`-th lensed element of a field, or
    /// `None` if `i >= self.len()`.
    #[inline]
    #[must_use]
    pub fn get<Elt, Index>(&self, i: usize) -> Option<&Elt::Type>
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index> + GetStride<Elt, Index>,
    {
        if i < self.len {
            // SAFETY: `i < self.len` checked above.
            Some(unsafe { self.get_unchecked::<Elt, _>(i) })
        } else {
            None
        }
    }

    /// Returns a shared reference to the `i`-th lensed element of a field,
    /// without bounds checking.
    ///
    /// # Safety
    /// `i` must be `< self.len()`.
    #[inline]
    #[must_use]
    pub unsafe fn get_unchecked<Elt, Index>(&self, i: usize) -> &Elt::Type
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index> + GetStride<Elt, Index>,
    {
        let base: *const Elt::Type = self.storage.get_ptr().as_ptr();
        let stride = self.storage.get_stride();
        // SAFETY: By the caller's contract `i < self.len()`, so the offset
        // `stride * i` lands inside the original slice. `Adapter` guarantees
        // the resulting pointer is valid for reads of `Elt::Type` and
        // properly aligned. Tying the returned reference to `&self`
        // reborrows the lens shared for the call's lifetime, so no
        // `&mut Elt::Type` to the same field can coexist.
        unsafe { &*base.byte_add(stride * i) }
    }

    /// Returns a unique reference to the `i`-th lensed element of a field, or
    /// `None` if `i >= self.len()`.
    #[inline]
    #[must_use]
    pub fn get_mut<Elt, Index>(&mut self, i: usize) -> Option<&mut Elt::Type>
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index> + GetStride<Elt, Index>,
    {
        if i < self.len {
            // SAFETY: `i < self.len` checked above.
            Some(unsafe { self.get_mut_unchecked::<Elt, _>(i) })
        } else {
            None
        }
    }

    /// Returns a unique reference to the `i`-th lensed element of a field,
    /// without bounds checking.
    ///
    /// # Safety
    /// `i` must be `< self.len()`.
    #[inline]
    #[must_use]
    pub unsafe fn get_mut_unchecked<Elt, Index>(&mut self, i: usize) -> &mut Elt::Type
    where
        Elt: Field + 'static,
        T::ConsSlice: GetPtr<Elt, Index> + GetStride<Elt, Index>,
    {
        let base: *mut Elt::Type = self.storage.get_ptr().as_ptr();
        let stride = self.storage.get_stride();
        // SAFETY: By the caller's contract `i < self.len()`, so the offset
        // `stride * i` lands inside the original slice. `Adapter` guarantees
        // the resulting pointer is valid for reads and writes of `Elt::Type`
        // and properly aligned. `&mut self` reborrows the lens uniquely for
        // the call's lifetime, so the returned `&mut` cannot alias any
        // other reference reachable through the lens; the disjointness
        // check at construction rules out aliasing through other fields.
        unsafe { &mut *base.byte_add(stride * i) }
    }

    /// Returns the number of lensed elements.
    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns the number of bytes between lensed elements of a field.
    #[inline]
    pub fn stride<Elt, Index>(&self) -> usize
    where
        Elt: Field + 'static,
        T::ConsSlice: GetStride<Elt, Index>,
    {
        self.storage.get_stride()
    }

    /// Returns `true` if the lens has a length of 0.
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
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
