//! Tests for [`LensSlice`].

#![allow(clippy::float_cmp)]

#[path = "./common.rs"]
mod common;

use std::slice;

use assert2::assert;
use common::*;
use flense::prelude::*;

#[test]
fn lens_can_lens() {
    fn use_lens<'a>(original: &'a Vertex, lens: LensSlice<'a, (Normal, Other, Color, Position)>) {
        let (lhs, rhs) = lens.split::<(Position,), _>();
        assert!(lhs.get::<Position, _>(0).unwrap() == &original.position);
        assert!(rhs.get::<Color, _>(0).unwrap() == &original.color);
        assert!(rhs.get::<Normal, _>(0).unwrap() == &original.normal);
    }

    let some_vertex = Vertex {
        position: [1.0, 2.0, 3.0],
        color: [4.0, 5.0, 6.0],
        normal: [7, 8],
        other: !0,
    };
    let some_vertex_slice = slice::from_ref(&some_vertex);

    use_lens(&some_vertex, some_vertex_slice.lens_slice());
}

/// Splitting off the *last* element of the source list (deepest `PluckSlice`
/// recursion). Mirrors `lens_can_lens` but exercised here against multiple
/// slice elements to also verify strides survive the split.
#[test]
fn split_last_element() {
    let verts = [
        Vertex {
            position: [1.0, 2.0, 3.0],
            color: [4.0, 5.0, 6.0],
            normal: [7, 8],
            other: 0xAA,
        },
        Vertex {
            position: [10., 20., 30.],
            color: [40., 50., 60.],
            normal: [70, 80],
            other: 0xBB,
        },
    ];
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.as_slice().lens_slice();
    let (lhs, rhs) = lens.split::<(Position,), _>();

    for (i, v) in verts.iter().enumerate() {
        assert!(lhs.get::<Position, _>(i).unwrap() == &v.position);
        assert!(rhs.get::<Color, _>(i).unwrap() == &v.color);
        assert!(rhs.get::<Normal, _>(i).unwrap() == &v.normal);
        assert!(rhs.get::<Other, _>(i).unwrap() == &v.other);
    }

    assert!(lhs.len() == 2);
    assert!(rhs.len() == 2);
}

/// Splitting off the *first* element (base-case `PluckSlice` path).
#[test]
fn split_first_element() {
    let verts = [
        Vertex {
            position: [1.0, 2.0, 3.0],
            color: [4.0, 5.0, 6.0],
            normal: [7, 8],
            other: 0xAA,
        },
        Vertex {
            position: [10., 20., 30.],
            color: [40., 50., 60.],
            normal: [70, 80],
            other: 0xBB,
        },
    ];
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.as_slice().lens_slice();
    let (lhs, rhs) = lens.split::<(Normal,), _>();

    for (i, v) in verts.iter().enumerate() {
        assert!(lhs.get::<Normal, _>(i).unwrap() == &v.normal);
        assert!(rhs.get::<Other, _>(i).unwrap() == &v.other);
        assert!(rhs.get::<Color, _>(i).unwrap() == &v.color);
        assert!(rhs.get::<Position, _>(i).unwrap() == &v.position);
    }
}

/// Splitting with a multi-element `Lhs` whose elements are *not* contiguous in
/// the source. This prevents a regression - two elements were required to
/// expose the shrinking-vs-original index confusion.
#[test]
fn split_multi_element_non_contiguous() {
    let verts = [
        Vertex {
            position: [1.0, 2.0, 3.0],
            color: [4.0, 5.0, 6.0],
            normal: [7, 8],
            other: 0xAA,
        },
        Vertex {
            position: [10., 20., 30.],
            color: [40., 50., 60.],
            normal: [70, 80],
            other: 0xBB,
        },
        Vertex {
            position: [100., 200., 300.],
            color: [400., 500., 600.],
            normal: [9, 10],
            other: 0xCC,
        },
    ];
    // Source order: (Normal, Other, Color, Position)
    // Lhs: (Other, Position) - picks indices 1 and 3.
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.as_slice().lens_slice();
    let (lhs, rhs) = lens.split::<(Other, Position), _>();

    for (i, v) in verts.iter().enumerate() {
        assert!(lhs.get::<Other, _>(i).unwrap() == &v.other);
        assert!(lhs.get::<Position, _>(i).unwrap() == &v.position);
        assert!(rhs.get::<Normal, _>(i).unwrap() == &v.normal);
        assert!(rhs.get::<Color, _>(i).unwrap() == &v.color);
    }
}

/// Reordered `Lhs`: order in `Lhs` differs from the source order. Verifies that
/// the picked side respects `Lhs` order, not source order.
#[test]
fn split_reordered_lhs() {
    let v = Vertex {
        position: [1.0, 2.0, 3.0],
        color: [4.0, 5.0, 6.0],
        normal: [7, 8],
        other: 0xAA,
    };
    let verts = slice::from_ref(&v);
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.lens_slice();
    let (lhs, rhs) = lens.split::<(Position, Normal), _>();

    // Both fields should still resolve to the right pointer regardless of
    // the order they were requested in.
    assert!(lhs.get::<Position, _>(0).unwrap() == &v.position);
    assert!(lhs.get::<Normal, _>(0).unwrap() == &v.normal);
    assert!(rhs.get::<Other, _>(0).unwrap() == &v.other);
    assert!(rhs.get::<Color, _>(0).unwrap() == &v.color);
}

/// Empty `Lhs`: remainder should be the entire input list. Exercises the
/// `SculptSlice<Nil, ()>` base case.
#[test]
fn split_empty_lhs() {
    let v = Vertex {
        position: [1.0, 2.0, 3.0],
        color: [4.0, 5.0, 6.0],
        normal: [7, 8],
        other: 0xAA,
    };
    let verts = slice::from_ref(&v);
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.lens_slice();
    let (_lhs, rhs): (LensSlice<'_, ()>, _) = lens.split::<(), _>();

    // Remainder should still expose every original field.
    assert!(rhs.get::<Normal, _>(0).unwrap() == &v.normal);
    assert!(rhs.get::<Other, _>(0).unwrap() == &v.other);
    assert!(rhs.get::<Color, _>(0).unwrap() == &v.color);
    assert!(rhs.get::<Position, _>(0).unwrap() == &v.position);
}

/// Full `Lhs`: remainder is empty. Verifies all four cells survive a
/// reorder-and-pick-everything round trip.
#[expect(clippy::type_complexity)]
#[test]
fn split_full_lhs() {
    let v = Vertex {
        position: [1.0, 2.0, 3.0],
        color: [4.0, 5.0, 6.0],
        normal: [7, 8],
        other: 0xAA,
    };
    let verts = slice::from_ref(&v);
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.lens_slice();
    // Pick everything in a different order than the source.
    let (lhs, _rhs): (
        LensSlice<'_, (Position, Color, Other, Normal)>,
        LensSlice<'_, ()>,
    ) = lens.split::<(Position, Color, Other, Normal), _>();

    assert!(lhs.get::<Position, _>(0).unwrap() == &v.position);
    assert!(lhs.get::<Color, _>(0).unwrap() == &v.color);
    assert!(lhs.get::<Other, _>(0).unwrap() == &v.other);
    assert!(lhs.get::<Normal, _>(0).unwrap() == &v.normal);
}

/// Chained splits: split, then split the remainder again. Verifies the
/// remainder is a fully-functional lens type (its `T` is the correct `TupleSet`
/// whose `ConsSlice` matches the remainder storage).
#[test]
fn split_chained() {
    let v = Vertex {
        position: [1.0, 2.0, 3.0],
        color: [4.0, 5.0, 6.0],
        normal: [7, 8],
        other: 0xAA,
    };
    let verts = slice::from_ref(&v);
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.lens_slice();

    let (a, rest1) = lens.split::<(Color,), _>();
    // After picking Color, remainder is (Normal, Other, Position).
    let (b, rest2) = rest1.split::<(Other,), _>();
    // After picking Other, remainder is (Normal, Position).

    assert!(a.get::<Color, _>(0).unwrap() == &v.color);
    assert!(b.get::<Other, _>(0).unwrap() == &v.other);
    assert!(rest2.get::<Normal, _>(0).unwrap() == &v.normal);
    assert!(rest2.get::<Position, _>(0).unwrap() == &v.position);
}

/// Strides survive the split unchanged: a picked or leftover field's stride
/// equals the original `size_of::<Vertex>()`, regardless of how far the cell
/// was moved through plucks.
#[test]
fn split_preserves_stride() {
    let verts = [Vertex::default(); 3];
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.as_slice().lens_slice();
    let (lhs, rhs) = lens.split::<(Other, Position), _>();

    let stride = size_of::<Vertex>();
    assert!(lhs.stride::<Other, _>() == stride);
    assert!(lhs.stride::<Position, _>() == stride);
    assert!(rhs.stride::<Normal, _>() == stride);
    assert!(rhs.stride::<Color, _>() == stride);
}

/// Permutes the `Lhs` tuple across every ordering of a 3-element pick from a
/// 4-element source list. With four `Vertex` fields of differing sizes
/// (`Position`/`Color` = 12 bytes, `Other` = 8 bytes, `Normal` = 2 bytes), any
/// off-by-one in [`PluckSlice`]/[`SculptSlice`] would route a
/// `NonNull<F::Type>` from one cell into another cell's slot. The
/// mismatched-size read would then either trip Miri's out-of-bounds detection
/// or yield wrong values that fail the equality assertions.
#[test]
fn split_permuted_lhs_size_mismatch() {
    let v = Vertex {
        position: [1.0, 2.0, 3.0],
        color: [4.0, 5.0, 6.0],
        normal: [7, 8],
        other: 0xDEAD_BEEF_CAFE_BABE,
    };
    let verts = slice::from_ref(&v);
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.lens_slice();

    // Helper macro: pick `Lhs`, assert every original field reads back
    // correctly through whichever side ended up holding it.
    macro_rules! check_split {
        ($lens:expr, ($($lhs:ident),+ $(,)?), in_lhs: [$($l_field:ident: $l_expr:expr),* $(,)?], in_rhs: [$($r_field:ident: $r_expr:expr),* $(,)?] $(,)?) => {{
            let (lhs, rhs) = $lens.split::<($($lhs,)+), _>();
            $(
                assert!(lhs.get::<$l_field, _>(0).unwrap() == &$l_expr);
            )*
            $(
                assert!(rhs.get::<$r_field, _>(0).unwrap() == &$r_expr);
            )*
        }};
    }

    // 1-element picks placed at each cell of the source.
    check_split!(lens, (Normal),
        in_lhs:  [Normal: v.normal],
        in_rhs:  [Other: v.other, Color: v.color, Position: v.position]);
    check_split!(lens, (Other),
        in_lhs:  [Other: v.other],
        in_rhs:  [Normal: v.normal, Color: v.color, Position: v.position]);
    check_split!(lens, (Color),
        in_lhs:  [Color: v.color],
        in_rhs:  [Normal: v.normal, Other: v.other, Position: v.position]);
    check_split!(lens, (Position),
        in_lhs:  [Position: v.position],
        in_rhs:  [Normal: v.normal, Other: v.other, Color: v.color]);

    // 2-element picks: 6 unordered pairs * 2 orderings = 12. A wrong
    // pluck would swap a 2-byte `Normal` cell with a 12-byte
    // `Position`/`Color` cell, etc.
    check_split!(lens, (Normal, Other),
        in_lhs:  [Normal: v.normal, Other: v.other],
        in_rhs:  [Color: v.color, Position: v.position]);
    check_split!(lens, (Other, Normal),
        in_lhs:  [Other: v.other, Normal: v.normal],
        in_rhs:  [Color: v.color, Position: v.position]);
    check_split!(lens, (Normal, Position),
        in_lhs:  [Normal: v.normal, Position: v.position],
        in_rhs:  [Other: v.other, Color: v.color]);
    check_split!(lens, (Position, Normal),
        in_lhs:  [Position: v.position, Normal: v.normal],
        in_rhs:  [Other: v.other, Color: v.color]);
    check_split!(lens, (Color, Other),
        in_lhs:  [Color: v.color, Other: v.other],
        in_rhs:  [Normal: v.normal, Position: v.position]);
    check_split!(lens, (Other, Color),
        in_lhs:  [Other: v.other, Color: v.color],
        in_rhs:  [Normal: v.normal, Position: v.position]);
    check_split!(lens, (Color, Position),
        in_lhs:  [Color: v.color, Position: v.position],
        in_rhs:  [Normal: v.normal, Other: v.other]);
    check_split!(lens, (Position, Color),
        in_lhs:  [Position: v.position, Color: v.color],
        in_rhs:  [Normal: v.normal, Other: v.other]);
    check_split!(lens, (Normal, Color),
        in_lhs:  [Normal: v.normal, Color: v.color],
        in_rhs:  [Other: v.other, Position: v.position]);
    check_split!(lens, (Color, Normal),
        in_lhs:  [Color: v.color, Normal: v.normal],
        in_rhs:  [Other: v.other, Position: v.position]);
    check_split!(lens, (Other, Position),
        in_lhs:  [Other: v.other, Position: v.position],
        in_rhs:  [Normal: v.normal, Color: v.color]);
    check_split!(lens, (Position, Other),
        in_lhs:  [Position: v.position, Other: v.other],
        in_rhs:  [Normal: v.normal, Color: v.color]);

    // 3-element picks: a few orderings to make sure the third pluck
    // also lands correctly. Particularly, picking `Normal` last
    // exercises a deep recursion that previously hit a bug.
    check_split!(lens, (Position, Color, Normal),
        in_lhs:  [Position: v.position, Color: v.color, Normal: v.normal],
        in_rhs:  [Other: v.other]);
    check_split!(lens, (Other, Position, Normal),
        in_lhs:  [Other: v.other, Position: v.position, Normal: v.normal],
        in_rhs:  [Color: v.color]);
    check_split!(lens, (Normal, Position, Color),
        in_lhs:  [Normal: v.normal, Position: v.position, Color: v.color],
        in_rhs:  [Other: v.other]);
    check_split!(lens, (Color, Normal, Other),
        in_lhs:  [Color: v.color, Normal: v.normal, Other: v.other],
        in_rhs:  [Position: v.position]);
}

#[test]
fn lens_slice_get() {
    let verts = [
        Vertex {
            position: [1.0, 2.0, 3.0],
            color: [4.0, 5.0, 6.0],
            normal: [7, 8],
            other: 0xAA,
        },
        Vertex {
            position: [10., 20., 30.],
            color: [40., 50., 60.],
            normal: [70, 80],
            other: 0xBB,
        },
        Vertex {
            position: [100., 200., 300.],
            color: [400., 500., 600.],
            normal: [9, 10],
            other: 0xCC,
        },
    ];
    let lens: LensSlice<'_, (Normal, Other, Color, Position)> = verts.as_slice().lens_slice();

    for (i, v) in verts.iter().enumerate() {
        assert!(*lens.get::<Position, _>(i).unwrap() == v.position);
        assert!(*lens.get::<Color, _>(i).unwrap() == v.color);
        assert!(*lens.get::<Normal, _>(i).unwrap() == v.normal);
        assert!(*lens.get::<Other, _>(i).unwrap() == v.other);
    }
    assert!(lens.get::<Position, _>(verts.len()).is_none());
}
