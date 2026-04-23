//! Tests for [`LensSliceMut`].

#![allow(clippy::float_cmp)]

#[path = "./common.rs"]
mod common;

use assert2::assert;
use common::*;
use flense::prelude::*;

/// `LensSliceMut::split` - independent mutation through both halves, validated
/// under Miri's stacked borrows.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
#[test]
fn split_lens_slice_mut() {
    let mut verts = [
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
    {
        let lens: LensSliceMut<'_, (Normal, Other, Color, Position)> =
            verts.as_mut_slice().lens_slice_mut();
        let (mut lhs, mut rhs) = lens.split::<(Color, Other), _>();
        assert!(lhs.len() == 2);
        assert!(rhs.len() == 2);

        for i in 0..2 {
            *lhs.get_mut::<Color, _>(i).unwrap() = [100.0 + i as f32, 0.0, 0.0];
            *lhs.get_mut::<Other, _>(i).unwrap() = 0x1000 + i as u64;
            *rhs.get_mut::<Position, _>(i).unwrap() = [200.0 + i as f32, 0.0, 0.0];
            *rhs.get_mut::<Normal, _>(i).unwrap() = [i as u8, (i + 1) as u8];
        }
    }

    assert!(verts[0].color == [100.0, 0.0, 0.0]);
    assert!(verts[1].color == [101.0, 0.0, 0.0]);
    assert!(verts[0].other == 0x1000);
    assert!(verts[1].other == 0x1001);
    assert!(verts[0].position == [200.0, 0.0, 0.0]);
    assert!(verts[1].position == [201.0, 0.0, 0.0]);
    assert!(verts[0].normal == [0, 1]);
    assert!(verts[1].normal == [1, 2]);
}

#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
#[test]
fn lens_slice_mut_get_mut() {
    let mut verts = [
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
    {
        let mut lens: LensSliceMut<'_, (Normal, Other, Color, Position)> =
            verts.as_mut_slice().lens_slice_mut();
        for i in 0..2 {
            *lens.get_mut::<Position, _>(i).unwrap() = [200.0 + i as f32, 0.0, 0.0];
            *lens.get_mut::<Other, _>(i).unwrap() = 0x1000 + i as u64;
            *lens.get_mut::<Color, _>(i).unwrap() = [100.0 + i as f32, 0.0, 0.0];
            *lens.get_mut::<Normal, _>(i).unwrap() = [i as u8, (i + 1) as u8];
            // Shared accessors observe the just-written values.
            assert!(*lens.get::<Position, _>(i).unwrap() == [200.0 + i as f32, 0.0, 0.0]);
            assert!(*lens.get::<Color, _>(i).unwrap() == [100.0 + i as f32, 0.0, 0.0]);
        }
        assert!(lens.get_mut::<Position, _>(2).is_none());
        assert!(lens.get::<Position, _>(2).is_none());
    }
    assert!(verts[0].position == [200.0, 0.0, 0.0]);
    assert!(verts[1].position == [201.0, 0.0, 0.0]);
    assert!(verts[0].color == [100.0, 0.0, 0.0]);
    assert!(verts[1].color == [101.0, 0.0, 0.0]);
    assert!(verts[0].other == 0x1000);
    assert!(verts[1].other == 0x1001);
    assert!(verts[0].normal == [0, 1]);
    assert!(verts[1].normal == [1, 2]);
}
