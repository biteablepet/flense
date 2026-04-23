//! Sanity-check pass test: a `LensMut` with no overlapping fields compiles.
//!
//! Beyond just verifying the happy path, this file's presence forces trybuild
//! to invoke `cargo build` (rather than `cargo check`) for the surrounding
//! suite, which is required because the field-disjointness check is enforced
//! by a `const { assert!(...) }` block. Post-monomorphization const errors
//! are not surfaced by `cargo check` (rust-lang/rust#99682).

use flense::{
    Adapter,
    Field,
    LensMut,
    LensesMut as _,
};

enum A {}
impl Field for A {
    type Type = u32;
}

enum B {}
impl Field for B {
    type Type = u32;
}

#[repr(C)]
struct S {
    a: u32,
    b: u32,
}

// SAFETY: A is at offset 0, size 4
unsafe impl Adapter<A> for S {
    const OFFSET: usize = 0;
}
// SAFETY: B is at offset 4, size 4 - disjoint from A
unsafe impl Adapter<B> for S {
    const OFFSET: usize = 4;
}

fn main() {
    let mut s = S { a: 0, b: 0 };
    let _l: LensMut<'_, (A, B)> = (&mut s).lens_mut();
}
