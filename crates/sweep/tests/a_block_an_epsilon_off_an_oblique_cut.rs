//! **A block an ε off the face, or the seam, that lies along its own.**
//! The curve there is read lying in the block's face: the ellipse of an
//! oblique cut's rim by its conic, a loft's swaying seam by its net. The
//! curve's ends are placed in that face with no margin of their own, since
//! the pose bounds the curve, and a vertex stands off it by its own gap.
//! The two together put one a hair past the zero band. Each pose hangs on
//! the last bits of the fixture's spellings, so each row checks that a
//! vertex stands there before it asks for the union.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _};
use sweep::test_support::{brick, finished, prism_at, revolved_about_y_at, stacked_at};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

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

/// How far some vertex of `body` stands from the plane of a face of
/// `block`, where one stands past the zero band and short of the escalate
/// edge.
fn in_band_of_a_face(body: &AtRestBody<f64>, block: &AtRestBody<f64>, tol: Tol) -> Option<f64> {
    let band = Band::linear(tol).unwrap();
    let planes = block
        .faces()
        .filter_map(|(f, _)| match block.face(f).unwrap().surface() {
            Ok(&geom::Surface::Plane { frame, .. }) => Some((frame.origin(), frame.axis())),
            _ => None,
        });
    planes
        .flat_map(|(o, n)| {
            body.vertices().map(move |(_, v)| {
                geom::plane_offset(o, n, *body.get_point(v.point).unwrap()).abs()
            })
        })
        .find(|&d| band.zero() < d && d < band.escalate())
}

/// **A rim vertex in the band of the face its conic lies in refuses
/// typed**: radius 1, the block `ε` over the cut, at a turn whose rounding
/// puts a vertex past the zero band. Which reading
/// refuses differs by ε.
///
/// Red (a panic in `topo`'s `Held::check`) where the vertex is held on the
/// face as constructed there.
#[test]
fn a_block_an_epsilon_over_an_oblique_cut_refuses_the_union() {
    let tol = Tol::witness();
    let turn = if tol.eps() == 1e-6 {
        (0.6, 2.2)
    } else {
        (0.02, 0.3)
    };
    let cut = cut_cylinder(turn, 1.0, tol);
    let block = block_over_the_cut(turn, 1.0, tol.eps(), tol);
    if in_band_of_a_face(&cut, &block, tol).is_none() {
        test_utils::vacuity::stood_down(
            "no vertex in band",
            "that a rim vertex in the band of the block's face refuses the union",
        );
        return;
    }
    let answer = topo::union(&cut, &block, tol);
    assert!(
        matches!(answer, Err(BooleanError::Escalated { .. })),
        "the union escalates: {answer:?}"
    );
}

/// A square loft over `z` in `0..2` whose corner at `(1, 1)` sways by
/// `0.3` along `(1, -1)` at mid-height: that corner's seam is a spline
/// lying in the plane `x + y = 2`.
fn swaying_loft(tol: Tol) -> AtRestBody<f64> {
    let section = |d: f64| {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0 + d, 1.0 - d), (-1.0, 1.0)];
        vec![ProfileLoop::polygon(
            corners.map(|(x, y)| Point2::new(x, y)),
        )]
    };
    let sections = [section(0.0), section(0.3), section(0.0)];
    let lofted = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    );
    finished("the loft", lofted.expect("skins").body.into_body(), tol)
}

/// A block over `x + y = 2`, `z` in `-1..3`, turned about the line through
/// `(1, 1, 0)` along `(-1, 1, 0)`: its face meets the seam's lower end and
/// stands `rise` over the upper one.
fn leaning_block(rise: f64, tol: Tol) -> AtRestBody<f64> {
    let r = 0.5f64.sqrt();
    let at = |along: f64, up: f64| {
        let (x, y) = (1.0 + r * (up + along), 1.0 + r * (up - along));
        (Point2::new(x, y), 0.0)
    };
    let outline = vec![at(-1.5, 1.0), at(1.5, 1.0), at(1.5, 0.0), at(-1.5, 0.0)];
    let block = finished("the block", prism_at(outline, -1.0, 4.0, tol), tol);
    let axis = Vec3::new(-r, r, 0.0);
    let lean = Affine3::rotation_about_axis(Point3::new(1.0, 1.0, 0.0), axis, 0.5 * rise);
    let lean = geom_core::test_support::rigid(&lean, tol);
    let block = topo::transform_rigid(&block, &lean).unwrap();
    finished("the leaning block", block, tol)
}

/// **A spline seam's end in the band of the face the seam lies in refuses
/// typed.** The pose puts the end there at ε = 1e-9; at 1e-6 and 1e-12 it
/// reads in the zero band, and the row stands down.
///
/// Red (a panic in `topo`'s `Held::check`) where the end is held on the
/// face as constructed there.
#[test]
fn a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed() {
    let tol = Tol::witness();
    let (loft, block) = (
        swaying_loft(tol),
        leaning_block(0.999_999_97 * tol.eps(), tol),
    );
    if in_band_of_a_face(&loft, &block, tol).is_none() {
        test_utils::vacuity::stood_down(
            "no vertex in band",
            "that a spline seam's end in the band of the block's face refuses the union",
        );
        return;
    }
    let answer = topo::union(&loft, &block, tol);
    assert!(
        matches!(answer, Err(BooleanError::Escalated { .. })),
        "the union escalates: {answer:?}"
    );
}
