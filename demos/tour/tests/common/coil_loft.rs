//! **A wire lofted along six turns of a helix**: 193 copies of its section,
//! each normal to the helix, at v-degree 3. The project box's spring is a
//! screw (`demo_tour::projectbox`); this keeps the walls that a loft along a
//! long turn has, for the rows that need them.

use core::f64::consts::TAU;

use demo_tour::scalar::frame_across;
use pncad::geom::NurbsCurve3;
use pncad::geom_core::{Point3, Tol};
use pncad::prelude::ConstructedLoop;
use pncad::profile::SketchPlane;
use pncad::sweep::{LoftMatch, loft_body, sweep_places};
use pncad::topo::AtRestBody;

/// The wire's half-side, or its radius where it is round (m).
pub const WIRE_H: f64 = 0.025;
/// The helix's radius, its rise for each turn (m), and its turns.
const RADIUS: f64 = 0.14;
const PITCH: f64 = 0.08;
const TURNS: u32 = 6;
/// The helix's exact points for each turn, and the copies of the section.
const PER_TURN: u32 = 32;

/// `wire`, drawn about the origin, lofted along the helix.
pub fn coil_loft(wire: ConstructedLoop<f64>, tol: Tol) -> AtRestBody<f64> {
    let n = TURNS * PER_TURN;
    let points: Vec<Point3<f64>> = (0..=n)
        .map(|k| {
            let turn = f64::from(k) / f64::from(PER_TURN);
            let a = TAU * turn;
            Point3::new(RADIUS * a.cos(), RADIUS * a.sin(), PITCH * turn)
        })
        .collect();
    let path = NurbsCurve3::interpolate(&points, 3).expect("the helix interpolates");
    let (start, tangent) = path.ders1(path.domain().0);
    let place = SketchPlane::from_frame(frame_across(start, tangent, tol));
    let places = sweep_places(place, &path, points.len(), tol).expect("the helix carries a frame");
    let sections = vec![vec![wire]; points.len()];
    loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 3, tol)
        .expect("the coil lofts")
        .body
}
