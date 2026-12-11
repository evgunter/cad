//! **A pole against an arc is read on its distance to the arc's
//! circle**, not its height over the arc's plane: a small circle near a
//! pole puts a pole many bands clear of the circle within a band of its
//! plane, and the pole's side of the arc is still decided.
//!
//! Every length here is a multiple of the run's ε, so the rows hold on
//! every eps row.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::surf;
use crate::shared::tol::{band, eps};
use crate::shared::topo::edge;
use geom::Curve3;
use geom_brep::props::{LoopEdge, MaterialSign, boundary_material_sign, curved_face};
use geom_core::{Point3, Vec3};

const TAU: f64 = core::f64::consts::TAU;

/// The unit sphere's loop of a small circle of angular radius `beta`
/// whose cap holds the north pole `inset` inside its rim, the whole
/// circle less a gap of half-width `gap` (in metres along the rim)
/// about the pole's foot, closed across the gap by a great-circle arc.
/// The circle runs forward about its axis, so the cap is on its left.
fn notched_cap(beta: f64, inset: f64, gap: f64) -> Vec<LoopEdge<f64>> {
    let alpha = beta - inset;
    let axis = v3(alpha.sin(), 0.0, alpha.cos());
    let centre = p3(axis.x * beta.cos(), 0.0, axis.z * beta.cos());
    let rho = beta.sin();
    // Parameter zero at the pole's foot: from the cap's centre toward the pole.
    let u_ref = v3(-alpha.cos(), 0.0, alpha.sin());
    let circle = Curve3::circle(centre, axis, geom_core::Size::fixture(rho), u_ref);
    let g = gap / rho;
    let at = |t: f64| -> Point3<f64> {
        let v = axis.cross(u_ref);
        centre + (u_ref * t.cos() + v * t.sin()) * rho
    };
    let (a, b) = (at(g), at(TAU - g));
    let (oa, ob): (Vec3<f64>, Vec3<f64>) = (a - p3(0.0, 0.0, 0.0), b - p3(0.0, 0.0, 0.0));
    let across = ob.cross(oa).normalize();
    let chord = Curve3::circle(
        p3(0.0, 0.0, 0.0),
        across,
        geom_core::Size::fixture(1.0),
        ob,
    );
    let span = ob.cross(oa).norm().atan2(ob.dot(oa));
    vec![edge(circle, g, TAU - g, 0, 1), edge(chord, 0.0, span, 1, 0)]
}

/// **A notched small circle whose cap holds a pole a few bands inside
/// its rim** (the pole's height over the circle's plane is `ρ/R` of
/// that, inside the band): the north pole is left of the loop and the
/// south pole right of it, so the loop encodes no side, and the face
/// measures under either bit. Reading the north pole's circulation as
/// `+1` off the arc puts it right of the loop, 4π off, and the loop
/// would claim the cap as pole-free.
#[test]
fn a_pole_a_few_bands_inside_a_notched_small_circle_reads_its_side() {
    let e = eps();
    let edges = notched_cap(0.01, 50.0 * e, 20.0 * e);
    let sphere = surf::sphere(1.0);
    assert_eq!(
        boundary_material_sign(&sphere, &edges, band()),
        Ok(MaterialSign::Unencoded),
        "the poles lie on opposite sides of the loop"
    );
    for sense in [true, false] {
        let got = curved_face(&sphere, &edges, sense, band());
        assert!(got.is_ok(), "sense {sense}: the face measures, {got:?}");
    }
}
