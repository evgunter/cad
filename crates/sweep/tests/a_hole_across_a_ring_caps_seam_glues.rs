//! **A hole across a ring's seam glues in every order it is cut.** A block
//! has a ring's cap taken out of it, and a post that crosses the cap's seam.
//! Cap first, the pieces of the cap's wall glue over the seam and the post
//! cuts one face. Post first, the pieces go round the post's hole, and the
//! last edge between them has both its sides on one face, as the edge that
//! keeps a closed wall's period open has. The merge tells the two apart by
//! the loops that the kill leaves: a hole's lie in one lift of the chart, a
//! closed wall's wind (`topo::merge_faces`' `Doubled::RoundAHole`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::test_support::{brick, finished};
use topo::AtRestBody;

use crate::germ_plane_torus_frame::torus;

type Box3 = [(f64, f64); 3];

fn block([x, y, z]: Box3) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished("a block", brick::<f64>(x, y, z, tol), tol)
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    topo::subtract(a, b, Tol::witness())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone()
}

/// Faces, edges and vertices.
fn cells(b: &AtRestBody<f64>) -> [usize; 3] {
    [b.faces().count(), b.edges().count(), b.vertices().count()]
}

fn volume(b: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let read = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (read.volume, read.volume_pad)
}

/// The ring's cap: `torus(1, 0.3)` about `y`, its seam at `z = 0`, less
/// `x < 0.8`.
fn cap() -> AtRestBody<f64> {
    less(
        &torus(1.0, 0.3),
        &block([(-3.0, 0.8), (-1.0, 1.0), (-3.0, 3.0)]),
    )
}

/// **A block less a ring's cap and a post across its seam has the same cells
/// in both orders**, and one volume: the row's first post, the block cut
/// below the ring's middle, and a slab whose top lies just under the
/// block's. *Breaks if* a whole run on a torus is refused at the last edge
/// round a hole: post first then leaves 13, 12 and 19 faces, with more edges.
#[test]
fn a_block_less_a_ring_cap_and_a_post_has_one_result_in_both_orders() {
    let cap = cap();
    for (post, top, want) in [
        ([(0.9, 1.0), (-2.0, 2.0), (-0.2, 0.2)], 0.05, [12, 27, 18]),
        ([(0.9, 1.0), (-2.0, 2.0), (-0.2, 0.2)], -0.1, [12, 27, 18]),
        ([(0.6, 1.4), (-0.1, 0.02), (-0.9, 0.9)], 0.05, [18, 39, 26]),
    ] {
        let slab = block([(0.5, 3.0), (-1.0, top), (-2.0, 2.0)]);
        let tool = block(post);
        let cap_first = less(&less(&slab, &cap), &tool);
        let post_first = less(&less(&slab, &tool), &cap);
        let what = format!("the post {post:?}, the block's top at {top}");
        assert_eq!(cells(&cap_first), want, "{what}, the cap first");
        assert_eq!(cells(&post_first), want, "{what}, the post first");
        let ((a, da), (b, db)) = (volume(&cap_first), volume(&post_first));
        assert!(
            (a - b).abs() <= da + db,
            "{what}: {a} ± {da} and {b} ± {db}"
        );
    }
}

/// A rod of radius 1 about `z`, `0 ≤ z ≤ 2`, its wall two halves that meet
/// at `y = 0`.
fn rod() -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "the rod",
        sweep::test_support::prism_on(
            profile::SketchPlane::xy(),
            vec![
                (geom_core::Point2::new(1.0, 0.0), 1.0),
                (geom_core::Point2::new(-1.0, 0.0), 1.0),
            ],
            2.0,
            tol,
        ),
        tol,
    )
}

fn walls(b: &AtRestBody<f64>) -> usize {
    b.faces()
        .filter(|&(f, _)| matches!(b.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
        .count()
}

/// **Half a rod with a pocket across the seam of its wall has one wall in
/// both orders**, the cylinder's row of the same rule.
#[test]
fn half_a_rod_with_a_pocket_across_its_seam_has_one_wall_in_both_orders() {
    let pocket = block([(0.5, 2.0), (-0.2, 0.2), (0.5, 1.5)]);
    let half = block([(-2.0, 0.2), (-2.0, 2.0), (-1.0, 3.0)]);
    let half_first = less(&less(&rod(), &half), &pocket);
    let pocket_first = less(&less(&rod(), &pocket), &half);
    assert_eq!(walls(&half_first), 1, "the half first");
    assert_eq!(walls(&pocket_first), 1, "the pocket first");
    assert_eq!(cells(&half_first), cells(&pocket_first));
}

/// **A closed wall keeps its two pieces though a pocket crosses one of the
/// cuts between them**: the other cut keeps its period open.
#[test]
fn a_closed_wall_with_a_pocket_across_a_seam_keeps_both_pieces() {
    let pocket = block([(0.5, 2.0), (-0.2, 0.2), (0.5, 1.5)]);
    assert_eq!(walls(&less(&rod(), &pocket)), 2);
}

/// **A wall of two bands that each close on themselves keeps both**: a groove
/// that a ring cuts in a block's face is the ring's two bands, each with the
/// ring's seam in it and the ring's circle between them. That circle is the
/// author's, and no hole is anywhere near. *Breaks if* a run is glued round
/// its faces' own seams.
#[test]
fn a_ring_groove_keeps_its_two_bands() {
    let slab = block([(-3.0, 3.0), (0.1, 1.0), (-3.0, 3.0)]);
    let groove = less(&slab, &torus(1.0, 0.3));
    let bands = groove
        .faces()
        .filter(|&(f, _)| matches!(groove.face_surface(f), Ok(geom::Surface::Torus { .. })))
        .count();
    assert_eq!(bands, 2);
}
