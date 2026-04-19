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

/// Access for a [`Field`] through a [`Lens`].
pub trait Lenses<F>
where
    F: Field,
{
    /// Create a [`Lens`] to access the value.
    fn lens<'a>(&'a self) -> impl Lens<F::Type> + 'a
    where
        F::Type: 'a;
}

/// Mutable access for a [`Field`] through a [`LensMut`].
pub trait LensesMut<F>
where
    F: Field,
{
    /// Create a [`LensMut`] to mutably access the value.
    fn lens_mut<'a>(&'a mut self) -> impl LensMut<F::Type> + 'a
    where
        F::Type: 'a;
}

/// Lens into contiguous memory to access type `T`.
pub trait Lens<T> {
    /// Pointer to the first lensed element.
    fn ptr(&self) -> *const T;
    /// Number of lensed elements.
    fn count(&self) -> usize;
    /// Number of bytes between lensed elements.
    fn stride(&self) -> usize;
}

impl<F, A> Lenses<F> for [A]
where
    F: Field,
    A: Adapter<F>,
{
    #[inline]
    fn lens<'a>(&'a self) -> impl Lens<F::Type> + 'a
    where
        F::Type: 'a,
    {
        private::Lensing {
            // SAFETY: If the invariants of `Adapter` are upheld, then this offset will
            // produce a pointer to the memory of the first value.
            ptr: unsafe { self.as_ptr().byte_add(A::OFFSET) }.cast(),
            count: self.len(),
            stride: size_of::<A>(),
        }
    }
}

/// Mutable lens into contiguous memory to access type `T`.
pub trait LensMut<T>: Lens<T> {
    /// Mutable pointer to the first lensed element.
    fn mut_ptr(&self) -> *mut T;
}

impl<F, A> LensesMut<F> for [A]
where
    F: Field,
    A: Adapter<F>,
{
    #[inline]
    fn lens_mut<'a>(&'a mut self) -> impl LensMut<F::Type> + 'a
    where
        F::Type: 'a,
    {
        private::LensingMut {
            // SAFETY: If the invariants of `Adapter` are upheld, then this offset will
            // produce a pointer to the memory of the first value.
            ptr: unsafe { self.as_mut_ptr().byte_add(A::OFFSET) }.cast(),
            count: self.len(),
            stride: size_of::<A>(),
        }
    }
}

mod private {
    use super::{
        Lens,
        LensMut,
    };

    /// Lens to a Rust field.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Lensing<T> {
        pub ptr: *const T,
        pub count: usize,
        pub stride: usize,
    }

    impl<T> Lens<T> for Lensing<T> {
        #[inline]
        fn ptr(&self) -> *const T {
            self.ptr
        }
        #[inline]
        fn count(&self) -> usize {
            self.count
        }
        #[inline]
        fn stride(&self) -> usize {
            self.stride
        }
    }

    /// Mutable lens to a Rust field.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct LensingMut<T> {
        pub ptr: *mut T,
        pub count: usize,
        pub stride: usize,
    }

    impl<T> Lens<T> for LensingMut<T> {
        #[inline]
        fn ptr(&self) -> *const T {
            self.ptr
        }
        #[inline]
        fn count(&self) -> usize {
            self.count
        }
        #[inline]
        fn stride(&self) -> usize {
            self.stride
        }
    }

    impl<T> LensMut<T> for LensingMut<T> {
        #[inline]
        fn mut_ptr(&self) -> *mut T {
            self.ptr
        }
    }
}
