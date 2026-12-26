//! **A crossing that closes a lobe within the tolerance is the corner's own,
//! however far along the segments it stands.**
//!
//! A leg back over the arc it leaves, from a corner under ε off that arc,
//! crosses it at about ε over the turn. The two part by less than ε on the
//! way, so near the corner they share they are within the band, and how far
//! that runs is not measured (`[topology.census]`). Where a span leaves the
//! crossing undecided, the corner settles it and the loop validates. *Not
//! yet* where the span decides: there it reads a crossing
//! (`work/ovoid/a-crossing-past-a-boxed-corner-validates-for-a-circles-arc.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Arc2, Decide, Interval, Point2, Real, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

/// A loop of an arc of radius `r` about the origin, swept counterclockwise
/// through `sweep` to the angle 0.7, a leg back over it and a closing line.
/// The corner stands `off` outside the arc's end. The leg is `turn` long and
/// heads `turn` inside the arc's tangent; its far end is that of a leg from
/// 0.7ε out, so a box of `off` moves the corner alone.
fn leg_back<T: Decide>(r: f64, sweep: f64, off: T, turn: f64) -> Profile<T> {
    let (at, end) = (T::from_f64, 0.7);
    let radial = |angle: f64| Vec2::new(at(angle).cos(), at(angle).sin());
    let origin = Point2::new(at(0.0), at(0.0));
    let out = |off: T| origin + radial(end) * at(r) + radial(end) * off;
    let far = out(at(0.7 * Tol::witness().eps())) + radial(end - 0.25 * TAU - turn) * at(turn);
    let arc = Segment::Arc(Arc2 {
        centre: origin,
        radius: at(r),
        sweep: at(sweep),
    });
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new([
            (origin + radial(end - sweep) * at(r), arc),
            (out(off), Segment::Line),
            (far, Segment::Line),
        ])],
    )
}

/// The corner is a box from 0.5ε to 0.9ε off an arc of 0.8 rad on 1.5 m, so
/// the crossing lies from 16ε to 30ε from it at ε = 1e-6, and from 1,400ε to
/// 2,600ε at the least ε. The leg's span reads it undecided over that box,
/// and at no member is the lobe deeper than 0.9ε.
#[test]
fn a_shallow_crossing_beside_a_boxed_corner_validates() {
    let eps = Tol::witness().eps();
    let roots = if eps > 1e-7 { 30.0 } else { 300.0 };
    let off = Interval::from_bounds(0.5 * eps, 0.9 * eps);
    leg_back(1.5, 0.8, off, roots * eps.sqrt())
        .validate(Tol::witness())
        .unwrap_or_else(|e| panic!("{e}"));
}

/// The arc is 0.083 rad short of a full turn on the unit circle, so its
/// span reads the crossing 150ε along it as 3ε, in band. The lobe is 0.9ε
/// deep.
#[test]
fn a_shallow_crossing_on_a_nearly_round_arc_validates() {
    let off = 0.9 * Tol::witness().eps();
    leg_back(1.0, 6.2, off, 0.006)
        .validate(Tol::witness())
        .unwrap_or_else(|e| panic!("{e}"));
}
