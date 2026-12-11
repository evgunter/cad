//! **A pole against an arc is read on its distance to the arc's
//! circle**, not its height over the arc's plane: on a small circle the
//! height is that distance times `ρ/R`, so a pole many bands clear of a
//! small circle near it is within a band of its plane, and its side of
//! the arc is still decided. Each loop below is a small circle of a
//! unit sphere, notched about the north pole's foot and closed across
//! the notch or through the south pole; the true side is the
//! construction's (which side of the circle the pole was put on, and
//! which way the circle runs).
//!
//! Every length here is a multiple of the run's ε, so the rows hold on
//! every eps row.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::surf;
use crate::shared::tol::{band, eps};
use crate::shared::topo::edge;
use geom::Curve3;
use geom_brep::props::{LoopEdge, MaterialSign, PropsError, boundary_material_sign, curved_face};
use geom_core::{Point3, Sign, Vec3};

const TAU: f64 = core::f64::consts::TAU;

/// The unit sphere's arc of a small circle of angular radius `beta`
/// whose rim passes `inset` from the north pole, the pole inside the cap
/// for a positive `inset` and outside it for a negative one: the whole
/// circle less a gap of half-width `gap` (in metres along the rim) about
/// the pole's foot, run forward about the circle's axis (the cap on its
/// left) or reversed. With its traversal's first and last points.
fn notched_arc(
    beta: f64,
    inset: f64,
    gap: f64,
    forward: bool,
) -> (LoopEdge<f64>, Point3<f64>, Point3<f64>) {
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
    if forward {
        (edge(circle, g, TAU - g, 0, 1), at(g), at(TAU - g))
    } else {
        (edge(circle, TAU - g, g, 0, 1), at(TAU - g), at(g))
    }
}

/// The great-circle arc of the unit sphere from `from` to `to`, the
/// shorter way.
fn great_arc(from: Point3<f64>, to: Point3<f64>, a: u32, b: u32) -> LoopEdge<f64> {
    let o = p3(0.0, 0.0, 0.0);
    let (f, t): (Vec3<f64>, Vec3<f64>) = (from - o, to - o);
    let axis = f.cross(t).normalize();
    let span = f.cross(t).norm().atan2(f.dot(t));
    edge(
        Curve3::circle(o, axis, geom_core::Size::fixture(1.0), f),
        0.0,
        span,
        a,
        b,
    )
}

/// [`notched_arc`] closed across its notch by a great-circle arc.
fn notched_cap(inset: f64, forward: bool) -> Vec<LoopEdge<f64>> {
    let (arc, from, to) = notched_arc(0.01, inset, 20.0 * eps(), forward);
    vec![arc, great_arc(to, from, 1, 0)]
}

/// [`notched_arc`] closed through the south pole, down one meridian and
/// up the other: the south pole is a vertex of the loop, so only the
/// north pole reads a side.
fn keyhole(inset: f64, forward: bool) -> Vec<LoopEdge<f64>> {
    let (arc, from, to) = notched_arc(0.01, inset, 20.0 * eps(), forward);
    let south = p3(0.0, 0.0, -1.0);
    vec![arc, great_arc(to, south, 1, 2), great_arc(south, from, 2, 0)]
}

/// The face's side as the loop encodes it, and whether each bit
/// measures.
fn reads(edges: &[LoopEdge<f64>]) -> (Result<MaterialSign, PropsError>, [bool; 2]) {
    let sphere = surf::sphere(1.0);
    (
        boundary_material_sign(&sphere, edges, band()),
        [true, false].map(|sense| curved_face(&sphere, edges, sense, band()).is_ok()),
    )
}

/// **A pole a few bands inside a notched small circle, beside the
/// notch, reads its side.** The north pole is left of the loop and the
/// south pole right of it, so the loop encodes no side and the face
/// measures under either bit. Read as on the arc (its height in band of
/// the plane, and the span test asked of a point off the circle), the
/// north pole is unread, and the south alone claims the cap as
/// pole-free.
#[test]
fn a_pole_inside_a_notched_small_circle_reads_its_side() {
    assert_eq!(
        reads(&notched_cap(50.0 * eps(), true)),
        (Ok(MaterialSign::Unencoded), [true, true]),
        "the poles lie on opposite sides of the loop"
    );
}

/// **The same pole, the notch closed through the south pole**: the
/// north pole is left of the loop, so the face is its right side and
/// the bit claiming the left (which holds the north pole off its
/// boundary) is refused. With the north pole unread the loop encodes no
/// side, and that bit is measured.
#[test]
fn a_pole_inside_a_notched_keyhole_refuses_the_bit_that_holds_it() {
    assert_eq!(
        reads(&keyhole(50.0 * eps(), true)),
        (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
        "the north pole is left of the loop"
    );
}

/// **A pole a few bands outside a reversed notched small circle reads
/// its side**: the circle runs with the cap on its right, so the north
/// pole is on the arc's left, and so is the south: the face is the
/// loop's right side. Its circulation, unread with its height in band,
/// is needed here (the pole is nearer the circle than the arc's ends by
/// less than `1/√2`); defaulted to `+1` it puts the north pole right of
/// the loop, 4π off, and the loop encodes no side.
#[test]
fn a_pole_outside_a_reversed_notched_small_circle_reads_its_side() {
    assert_eq!(
        reads(&notched_cap(-50.0 * eps(), false)),
        (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
        "both poles are left of the loop"
    );
}

/// **The same pole, the notch closed through the south pole**: the face
/// is the loop's right side. With the circulation defaulted to `+1` the
/// north pole reads right of the loop, the loop encodes the LEFT side,
/// and the bit that holds the north pole in its interior is measured
/// while the right one is refused.
#[test]
fn a_pole_outside_a_reversed_notched_keyhole_refuses_the_bit_that_holds_it() {
    assert_eq!(
        reads(&keyhole(-50.0 * eps(), false)),
        (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
        "the north pole is left of the loop"
    );
}
