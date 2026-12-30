//! **Two tall blocks side by side whose touching sides lean within ε build as
//! flush ones do**, assembled and then split across: the solids overlap by no
//! more than that anywhere, which is a tie, however tall the blocks are.
#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use sweep::test_support::{extruded, finished};
use topo::splitting::split;
use topo::{AtRestBody, SplitPart};

fn block(corners: &[(f64, f64)], height: f64) -> AtRestBody<f64> {
    let corners = corners.iter().map(|&(x, y)| Point2::new(x, y));
    let (plane, tol) = (SketchPlane::xy(), Tol::witness());
    let body = extruded(plane, vec![ProfileLoop::polygon(corners)], height, tol);
    finished("a block", body, tol)
}

/// The two blocks `height` tall in one body, their sides 0.5 wide on `x = 0`,
/// the second's leaning `lean` into the first at its far end, and the first's
/// side starting `before` ahead of the second's.
fn side_by_side(height: f64, before: f64, lean: f64, swapped: bool) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let first = [(-0.5, -before), (0.0, -before), (0.0, 0.5), (-0.5, 0.5)];
    let second = [(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (-lean, 0.5)];
    let mut blocks = [first, second];
    if swapped {
        blocks.reverse();
    }
    let mut both = topo::Assembled::<f64>::new();
    for corners in &blocks {
        both.graft_finished(&block(corners, height), None, tol)
            .expect("a solid");
    }
    topo::finish_assembled(both, tol).expect("two solids").body
}

/// Red where the gate reads the sides at the seam by their directions over the
/// blocks' height: at 20 tall, 0.9 ε is then 36; and where a gap in band
/// refuses: a side 12 ε clear at its end is 9.6 clear where the plane cuts it.
///
/// The assembly's own records are read back where the sides touch. *Not yet*
/// at the 12 ε gap: whether the two tops meet is not decided there, which the
/// finish and the split pass over
/// (`work/honeone/two-tops-with-a-gap-that-opens-past-the-band-finish-and-do-not-validate.md`).
#[test]
fn two_leaning_blocks_are_split_as_flush_ones() {
    let tol = Tol::witness();
    let across = Point3::new(0.0, 0.4, 0.0);
    let plane = topo::test_support::split_plane(across, Vec3::new(0.0, 1.0, 0.0), tol);
    for (height, before, lean, swapped) in [
        (20.0, 0.0, 0.9, false),
        (20.0, 0.0, 0.5, true),
        (20.0, 0.0, -0.9, false),
        (20.0, 1.0, 0.3, false),
        (60.0, 1.0, -0.3, true),
        (20.0, 0.0, -12.0, false),
        (20.0, 1.0, -12.0, true),
    ] {
        let pose = format!("{height} tall, {before} before, {lean} ε, {swapped}");
        let both = side_by_side(height, before, lean * tol.eps(), swapped);
        if lean > -1.0 && !both.records().rows().is_empty() {
            let census = both.validate_pseudomanifold(both.records(), tol);
            assert_eq!(census, Ok(()), "{pose}");
        }
        let halves = split(&both, &plane, tol).unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        for half in [halves.above, halves.below] {
            let SplitPart::Body(half) = half else {
                panic!("{pose}: a half on each side")
            };
            assert_eq!(half.solids().count(), 2, "{pose}");
        }
    }
}

/// **A narrow block beside a wide one assembles and splits as flush ones do**,
/// the lean within ε where the narrow one ends and past it farther along the
/// wide side, where nothing stands beside it.
#[test]
fn a_narrow_block_beside_a_wide_one_is_split_as_a_flush_one() {
    let tol = Tol::witness();
    let across = Point3::new(0.0, 0.4, 0.0);
    let plane = topo::test_support::split_plane(across, Vec3::new(0.0, 1.0, 0.0), tol);
    for (widths, swapped) in [
        ([0.5, 4.0], false),
        ([0.5, 4.0], true),
        ([4.0, 0.5], false),
        ([4.0, 0.5], true),
    ] {
        let pose = format!("{widths:?} wide, {swapped}");
        let [w0, w1] = widths;
        let slope = 0.9 * tol.eps() / 0.5;
        let first = [(-0.5, 0.0), (0.0, 0.0), (0.0, w0), (-0.5, w0)];
        let second = [(0.0, 0.0), (0.5, 0.0), (0.5, w1), (-slope * w1, w1)];
        let mut blocks = [first, second];
        if swapped {
            blocks.reverse();
        }
        let mut both = topo::Assembled::<f64>::new();
        for corners in &blocks {
            both.graft_finished(&block(corners, 20.0), None, tol)
                .expect("a solid");
        }
        let both = topo::finish_assembled(both, tol).expect("two solids").body;
        let halves = split(&both, &plane, tol).unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        for half in [halves.above, halves.below] {
            let SplitPart::Body(half) = half else {
                panic!("{pose}: a half on each side")
            };
            assert_eq!(half.solids().count(), 2, "{pose}");
        }
    }
}
