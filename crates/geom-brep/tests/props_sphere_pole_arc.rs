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

/// [`notched_arc`] of angular radius `beta`, run forward with a notch
/// of half-width `gap`, closed
/// through the south pole: from each end of the
/// notch away from the cap to the equator, a fiftieth of a radian either
/// side of the meridian opposite the cap, then to the south pole. The
/// south pole is a vertex of the loop, so only the north pole reads a
/// side, and the loop is simple: its two components are the far side
/// and the cap joined through the notch to the corridor between the
/// two arcs out of it, which holds the north pole's foot.
fn keyhole(beta: f64, inset: f64, gap: f64) -> Vec<LoopEdge<f64>> {
    let (arc, from, to) = notched_arc(beta, inset, gap, true);
    let south = p3(0.0, 0.0, -1.0);
    let equator = |at: Point3<f64>| p3(-(0.02_f64.cos()), 0.02_f64.sin().copysign(at.y), 0.0);
    vec![
        arc,
        great_arc(to, equator(to), 1, 2),
        great_arc(equator(to), south, 2, 3),
        great_arc(south, equator(from), 3, 4),
        great_arc(equator(from), from, 4, 0),
    ]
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
        reads(&keyhole(0.01, 50.0 * eps(), 20.0 * eps())),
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

/// **A pole within the band of a notched small circle, beside the
/// notch, reads its side from the arc's chord**: its distance to the
/// circle is Zero, its foot is clear of the arc, so the arc's
/// circulation is unread and its image's sweep is read from its start
/// tangent and chord, under half a turn. The north pole lies in the
/// notch's mouth, joined to the cap and the corridor whichever side of
/// the circle it is on, so the face is the loop's right side. Read on
/// the span test asked of the pole itself rather than its foot, a pole
/// a hair off the circle reads on the arc, and the loop encodes no side.
#[test]
fn a_pole_in_band_of_a_notched_keyhole_reads_its_side_off_the_arc() {
    for inset in [0.5 * eps(), -0.5 * eps()] {
        assert_eq!(
            reads(&keyhole(0.01, inset, 15.0 * eps())),
            (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
            "inset {inset:e}: the north pole is left of the loop"
        );
    }
}

/// **A pole on a large circle whose notch is a few bands wide reads its
/// foot in the notch.** The arc spans a whole turn less `2·12ε/ρ`, so
/// whether the pole's foot is in its span is decided a few bands from
/// its ends, where the arc's direction from its midpoint moves by the
/// half-gap's sine per radian: read as the span's half-angle cosine
/// against the foot's, the sign is within the directions' rounding once
/// the half-gap's angle nears `√u` (at the finest ε rows), and the pole
/// reads on the arc. Read on the chord to the notch's midpoint, it is off
/// the arc and left of the loop.
#[test]
fn a_pole_in_a_narrow_notch_of_a_large_circle_reads_off_the_arc() {
    assert_eq!(
        reads(&keyhole(1.2, 0.0, 12.0 * eps())),
        (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
        "the north pole is left of the loop"
    );
}
