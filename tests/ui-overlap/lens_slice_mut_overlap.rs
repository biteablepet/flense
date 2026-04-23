//! Slice variant: mutable lens-slice with overlapping field byte ranges.

use flense::{
    Adapter,
    Field,
    LensSliceMut,
    LensesSliceMut as _,
};

enum A {}
impl Field for A {
    type Type = [u8; 4];
}

enum B {}
impl Field for B {
    type Type = [u8; 4];
}

#[repr(C)]
struct S {
    bytes: [u8; 8],
}

// SAFETY: A occupies bytes 0..4 of S
unsafe impl Adapter<A> for S {
    const OFFSET: usize = 0;
}
// SAFETY: B occupies bytes 2..6 of S, partially overlapping A
unsafe impl Adapter<B> for S {
    const OFFSET: usize = 2;
}

fn main() {
    let mut data = [S { bytes: [0; 8] }, S { bytes: [0; 8] }];
    let _l: LensSliceMut<'_, (A, B)> = (&mut data[..]).lens_slice_mut();
}
