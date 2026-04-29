Purpose-oriented lensing for Rust.

<!-- [![crates.io](https://img.shields.io/crates/v/flense.svg)](https://crates.io/crates/flense) -->

`flense` has no macros in client code, which can help improve readability. Creating a lens is simple: `some_data.lens()`. Type inference drives the creation of the correct lens through a [`frunk`](https://crates.io/crate/frunk)-inspired series of types. A future goal is the creation of a derive macro which can help remove the need to manually specify adapter implementations, though they will always be possible to implement on any type.

Rather than focusing on accessing specific fields of specific structures, `flense` allows a sort of duck-typing for lenses, where you annotate purpose-oriented fields like `Position` or `Color` (or whatever you please!), then define how to adapt the data inside your structure into `flense`.

Other lensing libraries can only lense the original structure and its original fields. You can still achieve that with `flense` by creating a `Field` for each structure `field`.

<details>
<summary>Example of adapting positions in 3D space, like from a Vertex.</summary>

```rust
use flense::prelude::*;

// Some common fields you might wish to use. Maybe you're creating lenses for
// different data structures that might store position in other locations inside
// themselves, or your library wants to access something that is semantically a
// position but to use user-provided data types in processing without requiring
// allocations and transformations back and forth.
enum Position {}
impl Field for Position { type Type = [f32; 3]; }
enum ColorRgb {}
impl Field for ColorRgb { type Type = [u8; 3]; }
enum Normal {}
impl Field for Normal { type Type = [f32; 2]; }

// A plain old data type, defined anywhere - if it was defined outside your lib,
// you could wrap it in a #[repr(transparent)] wrapper and pierce through it.
#[derive(Clone, Copy, Default)]
struct Vertex {
    pub position: [f32; 3],
    pub color_rgb: [u8; 3],
    pub normal: [f32; 2],
}

// Fundamentally, the safety constraint on `Adapter` is: you must provide the
// offset, in bytes, from the beginning of the structure to the adapted field,
// which must be the exact type that is defined in the `Field`.
// In the future, a derive macro might allow annotating structure fields with
// `Field` to derive the correct offset automatically.
unsafe impl Adapter<Position> for Vertex {
    const OFFSET: usize = std::mem::offset_of!(Self, position);
}
unsafe impl Adapter<ColorRgb> for Vertex {
    const OFFSET: usize = std::mem::offset_of!(Self, color_rgb);
}
unsafe impl Adapter<Normal> for Vertex {
    const OFFSET: usize = std::mem::offset_of!(Self, normal);
}

// You can also implement reflexive Adapters; a blanket implementation cannot be
// provided as it would prevent other implementations, since a Field implemented
// remotely could change its type.
// In the future, a derive macro might provide this functionality.
unsafe impl Adapter<Position> for <Position as Field>::Type {
    const OFFSET: usize = 0;
}

// Somewhere else, possibly even provided in a library which is unaware of the
// concrete Vertex definition entirely.
fn compute_bounds<'a>(positions: impl LensesSlice<'a, (Position,)>) -> [f32; 3] {
    [0.0, 0.0, 0.0] // todo!()
}

// Or, you can avoid performing code generation of the body multiple times by
// separating the lens construction from its usage, though this may prevent
// optimizations like vectorization.
#[inline]
fn compute_bounds_outer<'a>(positions: impl LensesSlice<'a, (Position,)>) -> [f32; 3] {
    compute_bounds_inner(positions.lens_slice())
}
fn compute_bounds_inner(positions: LensSlice<(Position,)>) -> [f32; 3] {
    // This inner function has no generic parameters whatsoever, but the outer
    // function adapts any structure that can be lensed to provide a position!
    // This lets you reduce binary size by avoiding monomorphization for every
    // type that has a `Position`.
    [0.0, 0.0, 0.0] // todo!()
}

fn main() {
    let some_vertices = vec![Vertex::default(); 100];
    compute_bounds(&*some_vertices);
    compute_bounds_outer(&*some_vertices);

    let some_contiguous_data = &[[0.0f32, 0.0, 0.0]; 100][..];
    compute_bounds(some_contiguous_data);
    compute_bounds_outer(some_contiguous_data);
}
```
</details>

# Prior art, other lenses
`flense` was heavily inspired by some work I've done in creating a sound wrapper for `meshoptimizer` (which will eventually be published). In doing so, I explored concepts used in [`terrors`](https://crates.io/crate/terrors) and [`frunk`](https://crates.io/crate/frunk).

- [`grist_lens`](https://crates.io/crate/grist_lens) is another lens library which I saw the announcement of a few days before separating this one from my `meshoptimizer` wrapper, though I haven't used it. I did, however, read the author's [blog post](https://lambdalemon.gay/posts/grist-lens) going over the various lens options she has seen and used.
- [`lens-rs`](https://crates.io/crate/lens-rs)
- [`pl-lens`](https://crates.io/crate/pl-lens)
