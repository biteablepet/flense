//! Partial overlap: field `B` starts mid-way through field `A`'s bytes.

use flense::{
    Adapter,
    Field,
    LensMut,
    LensesMut as _,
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
    let mut s = S { bytes: [0; 8] };
    let _l: LensMut<'_, (A, B)> = (&mut s).lens_mut();
}
