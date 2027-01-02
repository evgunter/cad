//! **A loft tangent to a cylinder's rim at a point**: the bottle's
//! annulus lofted through [`STATIONS`] copies placed along the bottle's
//! spine, standing on the neck's top rim. The scene's own loop is a sweep,
//! and exact (`demo_tour::klein`); this one keeps the walls that a loft
//! along a bent path has, for the rows that need them:
//!
//! - they are rational spline walls, cut at their sections' sub-arc joints;
//! - the loft leaves the rim 1.72° off the neck's axis, so a side of a wall
//!   is tangent to the neck's cylinder at one point of the rim, and touches
//!   the cylinder's surface again about 6 cm up, past the neck's face.

use demo_tour::booleans::finished;
use demo_tour::klein::{RI, RLOOP, RO, ZTOP, ZTUBE};
use demo_tour::scalar::{Scalar, frame_across};
use pncad::authoring::p2;
use pncad::geom::NurbsCurve3;
use pncad::geom_core::{KnotVector, Point3, Tol};
use pncad::prelude::{ConstructedLoop, circle};
use pncad::profile::SketchPlane;
use pncad::sweep::{LoftError, LoftMatch, loft_body, sweep_places};
use pncad::topo::{AtRestBody, Body, LeafBody as _};

/// The copies along the spine, and the loft's degree through them: the
/// pair that puts the second touch where the module docs say. At v-degree 2
/// the loft leans the other way, and touches the cylinder once.
const STATIONS: usize = 12;
const V_DEGREE: usize = 3;

/// The bottle's spine over the top: its two tangent arcs as four rational
/// quarter arcs (degree 2, weights 1, √½, 1), so its end tangents are
/// exactly +z and −z.
pub fn exact_spine() -> NurbsCurve3<f64> {
    let (top_c, tube_c) = ((RLOOP, ZTOP), (RLOOP, ZTUBE));
    // The quarter points, written as the numbers they are, so the end
    // tangents carry no trig residue.
    let on = [
        (0.0, ZTOP),
        (RLOOP, ZTOP + RLOOP),
        (2.0 * RLOOP, ZTOP),
        (RLOOP, ZTOP - RLOOP),
        (0.0, ZTUBE),
    ];
    // A quarter arc's middle control point is the corner of the square
    // its two ends and its centre span.
    let corner = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (a.0 + b.0 - c.0, a.1 + b.1 - c.1);
    let centres = [top_c, top_c, top_c, tube_c];
    let mut ctrl = vec![on[0]];
    for k in 0..4 {
        ctrl.push(corner(on[k], on[k + 1], centres[k]));
        ctrl.push(on[k + 1]);
    }
    let w = core::f64::consts::FRAC_1_SQRT_2;
    NurbsCurve3::new(
        KnotVector::clamped(vec![0., 0., 0., 1., 1., 2., 2., 3., 3., 4., 4., 4.], 2)
            .expect("four quarter-arc spans"),
        ctrl.into_iter()
            .map(|(x, z)| Point3::new(x, 0.0, z))
            .collect(),
        vec![1., w, 1., w, 1., w, 1., w, 1.],
    )
    .expect("the exact spine is a valid NURBS")
}

/// `section` lofted along `spine` through `stations` copies at v-degree
/// `v_degree`, placed from the world frame at the spine's start turned onto
/// its start tangent ([`frame_across`]). The spine is `f64` data, so its start point and tangent are constants
/// and enter `S` as such; the section is drawn at `S`.
pub fn lofted_loop<S: Scalar>(
    spine: &NurbsCurve3<f64>,
    section: &[ConstructedLoop<S>],
    stations: usize,
    v_degree: usize,
    tol: Tol,
) -> Result<Body<S>, LoftError> {
    let (t0, _) = spine.domain();
    let (start, tangent) = spine.ders1(t0);
    // from_f64: owed(sweep-body-makes-every-caller-derive-its-start-frame) — the start point and
    //   tangent of an f64 path, constants as the path is
    let place = frame_across(start.map(S::from_f64), tangent.map(S::from_f64), tol);
    let places = sweep_places(SketchPlane::from_frame(place), spine, stations, tol)
        .map_err(LoftError::Skin)?;
    let sections = vec![section.to_vec(); stations];
    loft_body::<S>(&sections, &places, &LoftMatch::InOrder, v_degree, tol)
        .map(|l| l.body.into_body())
}

/// The loft, finished.
pub fn rim_tangent_loft<S: Scalar>(tol: Tol) -> AtRestBody<S> {
    annulus_loft(STATIONS, V_DEGREE, tol)
}

/// The bottle's annulus lofted along its spine through `stations` copies at
/// v-degree `v_degree`, finished.
pub fn annulus_loft<S: Scalar>(stations: usize, v_degree: usize, tol: Tol) -> AtRestBody<S> {
    // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — the bottle's radii,
    //   entered at the row's scalar
    let ring = [RO, RI].map(|r| {
        circle(p2(0.0, 0.0), S::from_f64(r), tol)
            .expect("a wall")
            .into()
    });
    let body = lofted_loop::<S>(&exact_spine(), &ring, stations, v_degree, tol)
        .expect("the annulus lofts along the spine");
    finished("the loft", body, tol)
}
