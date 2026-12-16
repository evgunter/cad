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
//! Every length here is a multiple of the run's ε, so each row reads the
//! same pose on every eps row. One row pins the span test's sign near a
//! whole turn, which needs a notch whose angle is near `√u`: its sphere
//! grows with ε, up to the session box, so it pins the sign at ε 1e-9
//! and 1e-12 and only passes at 1e-6, where a circle wide enough would
//! leave the box.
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

/// [`notched_arc`] closed across its notch by a great-circle arc.
fn notched_cap(inset: f64, forward: bool) -> Vec<LoopEdge<f64>> {
    let (arc, from, to) = notched_arc(0.01, inset, 20.0 * eps(), forward);
    vec![arc, great(to, from, false, 1, 0)]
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
        great(to, equator(to), false, 1, 2),
        great(equator(to), south, false, 2, 3),
        great(south, equator(from), false, 3, 4),
        great(equator(from), from, false, 4, 0),
    ]
}

/// The face's side as the loop encodes it, and whether each bit
/// measures.
fn reads(edges: &[LoopEdge<f64>]) -> (Result<MaterialSign, PropsError>, [bool; 2]) {
    let sphere = surf::sphere(1.0);
    (
        boundary_material_sign(&sphere, edges, band()),
        [true, false].map(|sense| {
            curved_face(
                &sphere,
                edges,
                geom_brep::FaceSense::of_same_sense(sense),
                band(),
            )
            .is_ok()
        }),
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

/// **A pole within ε of a notched small circle, beside the notch, reads
/// its side from the arc's chord**: its distance to the circle is Zero
/// and its foot clear of the arc, so the arc's circulation is unread and
/// its image's sweep is read from its start tangent and chord. The north
/// pole lies in the notch's mouth, joined to the cap and the corridor
/// whichever side of the circle it is on, so the face is the loop's right
/// side. Read on the span test asked of the pole itself rather than its
/// foot, a pole a hair off the circle reads on the arc, and the loop
/// encodes no side.
#[test]
fn a_pole_within_eps_of_a_notched_keyholes_circle_reads_its_side_off_the_arc() {
    for inset in [0.5 * eps(), -0.5 * eps()] {
        assert_eq!(
            reads(&keyhole(0.01, inset, 15.0 * eps())),
            (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
            "inset {inset:e}: the north pole is left of the loop"
        );
    }
}

/// **A pole in band of a notched small circle and clear of the arc reads
/// its side**: its distance to the circle is in band, which leaves the
/// circulation unread rather than refusing, since its foot is clear of
/// the arc by more than the band and the arc stands from it no nearer.
#[test]
fn a_pole_in_band_of_a_notched_keyholes_circle_reads_its_side_off_the_arc() {
    for inset in [3.0 * eps(), -3.0 * eps()] {
        assert_eq!(
            reads(&keyhole(0.01, inset, 15.0 * eps())),
            (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
            "inset {inset:e}: the north pole is left of the loop"
        );
    }
}

/// **A pole on a large circle whose notch is a few bands wide reads its
/// foot in the notch.** On a sphere of `10¹⁰·ε` (at most 400 m), the arc
/// spans a whole turn less `2·12ε/ρ`, so whether the pole's foot is in
/// its span is decided a few bands from its ends, where the arc's
/// direction from its midpoint moves by the half-gap's sine per radian:
/// read as the span's half-angle cosine against the foot's, the sign is
/// within the directions' rounding, and the pole reads on the arc. Read
/// on the chord to the notch's midpoint, it is off the arc and left of
/// the loop.
#[test]
fn a_pole_in_a_narrow_notch_of_a_large_circle_reads_off_the_arc() {
    let r = (1e10 * eps()).min(400.0);
    let scaled: Vec<LoopEdge<f64>> = keyhole(1.2, 0.0, 12.0 * eps() / r)
        .into_iter()
        .map(|e| {
            let Curve3::Circle(c @ geom::Circle { .. }) = e.carrier else {
                unreachable!("a keyhole's edges are circles")
            };
            let f = c.frame();
            let origin = p3(0.0, 0.0, 0.0);
            let carrier = Curve3::circle(
                origin + (f.origin() - origin) * r,
                f.axis(),
                geom_core::Size::fixture(c.radius() * r),
                f.u_ref(),
            );
            LoopEdge::hand_built(carrier, e.t0, e.t1, e.forward, e.start, e.end)
        })
        .collect();
    let sphere = surf::sphere(r);
    assert_eq!(
        (
            boundary_material_sign(&sphere, &scaled, band()),
            [true, false].map(|sense| curved_face(
                &sphere,
                &scaled,
                geom_brep::FaceSense::of_same_sense(sense),
                band()
            )
            .is_ok()),
        ),
        (Ok(MaterialSign::Encoded(Sign::Negative)), [false, true]),
        "R = {r}: the north pole is left of the loop"
    );
}

fn on_unit(
    axis: Vec3<f64>,
    beta: f64,
    u_ref: Vec3<f64>,
) -> (Curve3<f64>, impl Fn(f64) -> Point3<f64>) {
    let centre = p3(
        axis.x * beta.cos(),
        axis.y * beta.cos(),
        axis.z * beta.cos(),
    );
    let v = axis.cross(u_ref);
    let rho = beta.sin();
    (
        Curve3::circle(centre, axis, geom_core::Size::fixture(rho), u_ref),
        move |t: f64| centre + (u_ref * t.cos() + v * t.sin()) * rho,
    )
}

fn angle(a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

/// The great-circle arc from `from` to `to`, the shorter way, or the longer.
fn great(from: Point3<f64>, to: Point3<f64>, long: bool, a: u32, b: u32) -> LoopEdge<f64> {
    let o = p3(0.0, 0.0, 0.0);
    let (f, t): (Vec3<f64>, Vec3<f64>) = (from - o, to - o);
    let axis = f.cross(t).normalize();
    let c = Curve3::circle(o, axis, geom_core::Size::fixture(1.0), f);
    if long {
        edge(c, 0.0, angle(f, t) - core::f64::consts::TAU, a, b)
    } else {
        edge(c, 0.0, angle(f, t), a, b)
    }
}

/// [`bulb_with`] at a gap of `77°` either side of `+x`, closed the long way.
fn bulb(u: f64) -> Vec<LoopEdge<f64>> {
    bulb_with(u, 77.0, true)
}

/// A bulb about the north pole of the unit sphere, in units of `u`
/// radians: an arc of the circle of angular radius `9u` about the point
/// `u` off the pole toward `−x`, all of it but `gap` degrees either side
/// of `+x`; from its ends, arcs of a circle about the point `2u` toward
/// `+x` out to `±35°`; from there two meridians to colatitude 1, joined
/// the long way round past the south pole, or the short way where `long`
/// is false. The pole is `8u` inside the first circle, and the face is
/// the side of the loop that holds neither pole where it is closed the
/// long way.
fn bulb_with(u: f64, gap: f64, long: bool) -> Vec<LoopEdge<f64>> {
    let o = p3(0.0, 0.0, 0.0);
    let g = gap.to_radians();
    let w = 35.0_f64.to_radians();
    let (c1, at1) = on_unit(
        v3(-u.sin(), 0.0, u.cos()),
        9.0 * u,
        v3(u.cos(), 0.0, u.sin()),
    );
    let vp = at1(g);
    let a2: Vec3<f64> = v3((2.0 * u).sin(), 0.0, (2.0 * u).cos());
    let u2: Vec3<f64> = v3((2.0 * u).cos(), 0.0, -(2.0 * u).sin());
    let b2 = angle(a2, vp - o);
    let (c2, at2) = on_unit(a2, b2, u2);
    let tp = (vp - o).dot(a2.cross(u2)).atan2((vp - o).dot(u2));
    let (wp, wm) = (at2(w), at2(-w));
    let far = |x: Point3<f64>| {
        let d: Vec3<f64> = v3(x.x, x.y, 0.0).normalize();
        p3(d.x * 1.0_f64.sin(), d.y * 1.0_f64.sin(), 1.0_f64.cos())
    };
    vec![
        edge(c1, core::f64::consts::TAU - g, g, 0, 1),
        edge(c2.clone(), tp, w, 1, 2),
        great(wp, far(wp), false, 2, 3),
        great(far(wp), far(wm), long, 3, 4),
        great(far(wm), wm, false, 4, 5),
        edge(c2, -w, -tp, 5, 0),
    ]
}

/// **A pole inside a small arc's circle, in band of the circle and clear
/// of the loop, reads its side.** At `u = 1.2ε` the north pole is `9.6ε`
/// inside the first arc's circle and `10.6ε` from the arc's ends: its
/// circulation is unread and the arc's sweep is read from its chord.
#[test]
fn a_pole_inside_a_small_arcs_circle_and_in_its_band_reads_its_side() {
    let edges = bulb(1.2 * eps());
    let sphere = surf::sphere(1.0);
    assert_eq!(
        boundary_material_sign(&sphere, &edges, band()),
        Ok(MaterialSign::Encoded(Sign::Positive)),
        "the face holds neither pole"
    );
    assert!(
        curved_face(&sphere, &edges, geom_brep::FaceSense::ALONG, band()).is_ok(),
        "measured under its bit"
    );
    assert_eq!(
        curved_face(&sphere, &edges, geom_brep::FaceSense::AGAINST, band()).map(|c| c.area),
        Err(PropsError::SenseContradicted)
    );
}

/// **A pole read off the arc at its foot, not at itself.** The bulb with
/// its first arc's gap `100°` either side of `+x` and closed the short
/// way: the north pole is within the band of that arc's circle, `11u`
/// from the loop, right of it, and the south pole is left of it, so the
/// loop encodes no side. Asked of the pole rather than its foot on the
/// circle, the span test reads the pole off the arc's circle as in its
/// span, the pole in band of the arc, unread; the south pole alone then
/// claims the face.
#[test]
fn a_pole_beside_a_small_arcs_circle_is_read_off_the_arc_at_its_foot() {
    let edges = bulb_with(1.2 * eps(), 100.0, false);
    let sphere = surf::sphere(1.0);
    assert_eq!(
        boundary_material_sign(&sphere, &edges, band()),
        Ok(MaterialSign::Unencoded),
        "the poles lie on opposite sides of the loop"
    );
}
