//! **A block resting an ε off the oblique face a cut left on a cylinder.**
//! The cut's rim is an ellipse whose conic is read lying in the block's
//! lower face, so the rim's vertices are placed in that face with no margin
//! of their own: the pose bounds the conic, and a vertex stands off its
//! conic by its own gap. The two together put one a hair past the zero
//! band, at `1.0000002 ε`. The pose hangs on the last bits of the fixture's
//! spellings.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished, revolved_about_y_at};
use topo::{AtRestBody, Body, BooleanDecision, BooleanError, BooleanResult};

/// `b` turned about `x` by `ax`, then about `y` by `ay`, through `about`.
fn turned(b: &Body<f64>, about: Point3<f64>, (ax, ay): (f64, f64), tol: Tol) -> Body<f64> {
    let (s, c) = ax.sin_cos();
    let x = Mat3::from_cols(
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, c, s),
        Vec3::new(0.0, -s, c),
    );
    let (s, c) = ay.sin_cos();
    let y = Mat3::from_cols(
        Vec3::new(c, 0.0, -s),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(s, 0.0, c),
    );
    let pivot = about - Point3::origin();
    let m = y * x;
    let map = Affine3::from_parts(m, pivot - m * pivot);
    topo::transform_rigid(b, &geom_core::test_support::rigid(&map, tol)).expect("moves")
}

/// A cylinder about `y` of radius `r` and height `12r`, cut at the height
/// `6r` on its axis by a slab's lower face turned by `turn`.
fn cut_cylinder(turn: (f64, f64), r: f64, tol: Tol) -> AtRestBody<f64> {
    let corners = [(0.0, 0.0), (r, 0.0), (r, 12.0 * r), (0.0, 12.0 * r)];
    let cylinder = revolved_about_y_at(
        corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
        sweep::Revolution::Full,
        tol,
    );
    let slab = brick::<f64>(
        (-9.0 * r, 9.0 * r),
        (6.0 * r, 46.0 * r),
        (-9.0 * r, 9.0 * r),
        tol,
    );
    let slab = turned(&slab, Point3::new(0.0, 6.0 * r, 0.0), turn, tol);
    let cut = topo::subtract(
        &finished("the cylinder", cylinder, tol),
        &finished("the slab", slab, tol),
        tol,
    );
    let Ok(BooleanResult::Body(cut)) = cut else {
        panic!("the slab cuts the cylinder")
    };
    cut.body
}

/// A block of side `1.4r` by `0.7r`, turned as the cut is, its lower face
/// `gap·r` over the cut's.
fn block_over_the_cut(turn: (f64, f64), r: f64, gap: f64, tol: Tol) -> AtRestBody<f64> {
    let s = r * 0.7;
    let level = (6.0 + gap) * r;
    let block = brick::<f64>((-s, s), (level, level + s), (-s, s), tol);
    let block = turned(&block, Point3::new(0.0, 6.0 * r, 0.0), turn, tol);
    finished("the block", block, tol)
}

/// How far some vertex of `cut` stands from the plane of a face of
/// `block`, where one stands past the zero band and short of the escalate
/// edge.
fn in_band_of_a_face(cut: &AtRestBody<f64>, block: &AtRestBody<f64>, tol: Tol) -> Option<f64> {
    let band = Band::linear(tol).unwrap();
    let planes = block
        .faces()
        .filter_map(|(f, _)| match block.face(f).unwrap().surface() {
            Ok(&geom::Surface::Plane { frame, .. }) => Some((frame.origin(), frame.axis())),
            _ => None,
        });
    planes
        .flat_map(|(o, n)| {
            cut.vertices()
                .map(move |(_, v)| geom::plane_offset(o, n, *cut.get_point(v.point).unwrap()).abs())
        })
        .find(|&d| band.zero() < d && d < band.escalate())
}

/// **A rim vertex in the band of the face its conic lies in refuses typed**,
/// at a crossing beside it: radius 1, the cut turned 0.02 about `x`, the
/// block `1e-9` over it. A vertex stands in band of the block's face at
/// ε = 1e-9, which the row asserts before the union; where none does the
/// row stands down.
///
/// Red (a panic in `topo`'s `Held::check`) where the vertex is held on the
/// face as constructed there.
#[test]
fn a_block_an_epsilon_over_an_oblique_cut_refuses_the_union() {
    let tol = Tol::witness();
    let (turn, r, gap) = ((0.02, 0.0), 1.0, 1e-9);
    let cut = cut_cylinder(turn, r, tol);
    let block = block_over_the_cut(turn, r, gap, tol);
    if in_band_of_a_face(&cut, &block, tol).is_none() {
        assert!(
            tol.eps() != 1e-9,
            "a rim vertex stands in band of the block"
        );
        test_utils::vacuity::stood_down(
            "no vertex in band",
            "that a rim vertex in the band of the block's face refuses the union",
        );
        return;
    }
    let answer = topo::union(&cut, &block, tol);
    assert!(
        matches!(
            answer,
            Err(BooleanError::Escalated {
                decision: BooleanDecision::Crossing(_),
                ..
            })
        ),
        "the union escalates on the crossing: {answer:?}"
    );
}
