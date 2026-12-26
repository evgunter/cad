//! **A crossing of two neighbours past the corner they share refuses**, at
//! `f64` and over a box, wherever a span leaves it undecided.
//!
//! The corner is an end of both, so it touches, and an adjacent pair's touch
//! at its corner is discounted. A crossing that a span reads undecided is
//! settled by that end only where the crossing is the joint's own
//! (`profile::Gate::CrossingPastVertex`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Arc2, Decide, Interval, Point2, Real, Tol, Vec2};
use profile::{ContactKind, Profile, ProfileError, ProfileLoop, RawLoop, Segment, SketchPlane};

fn tol() -> Tol {
    Tol::witness()
}

/// What the second segment is.
#[derive(Clone, Copy, Debug)]
enum Leg {
    Line,
    /// An arc of this radius, turned toward the first arc's centre.
    Arc(f64),
}

/// Which way the second segment leaves the corner.
#[derive(Clone, Copy, Debug)]
enum Leaves {
    /// Back along the first arc, turned inward: it crosses that arc.
    Back,
    /// On past the first arc's end, turned inward: it crosses that arc's
    /// circle and not the arc.
    On,
}

/// A loop of an arc about the origin, a leg and a closing line. The arc has
/// radius `r` and runs `sweep` (counterclockwise) to the angle `end`; the
/// corner stands `off` outside its end; the leg is `length` long and leaves
/// at `turn` inside the arc's tangent. So the leg cuts the arc's circle at
/// about `off / turn` from the corner. Its own numbers are those of a corner
/// 0.7ε out, so a box of `off` moves the corner and not the leg's far end.
fn corner<T: Decide>(
    (r, end, sweep): (f64, f64, f64),
    off: T,
    (leg, leaves, turn, length): (Leg, Leaves, f64, f64),
) -> Profile<T> {
    let at = T::from_f64;
    let radial = |angle: f64| Vec2::new(at(angle).cos(), at(angle).sin());
    let origin = Point2::new(at(0.0), at(0.0));
    let out = |off: T| origin + radial(end) * at(r) + radial(end) * off;
    let (v, from) = (out(off), out(at(0.7 * tol().eps())));
    // The leg's heading, and the direction to its left or right that faces
    // the origin.
    let quarter = 0.25 * TAU;
    let (heading, inward) = match leaves {
        Leaves::Back => (end - quarter - turn, -1.0),
        Leaves::On => (end + quarter + turn, 1.0),
    };
    let (segment, b) = match leg {
        Leg::Line => (Segment::Line, from + radial(heading) * at(length)),
        Leg::Arc(radius) => {
            let centre = from + radial(heading + inward * quarter) * at(radius);
            let sweep = inward * length / radius;
            let b = centre - radial(heading + inward * quarter + sweep) * at(radius);
            let arc = Arc2 {
                centre,
                radius: at(radius),
                sweep: at(sweep),
            };
            (Segment::Arc(arc), b)
        }
    };
    let arc = Segment::Arc(Arc2 {
        centre: origin,
        radius: at(r),
        sweep: at(sweep),
    });
    let a = origin + radial(end - sweep) * at(r);
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new([
            (a, arc),
            (v, segment),
            (b, Segment::Line),
        ])],
    )
}

fn read<T: Decide>(profile: &Profile<T>) -> Result<(), ProfileError> {
    profile.validate(tol()).map(|_| ())
}

fn crosses(read: &Result<(), ProfileError>) -> bool {
    matches!(
        read,
        Err(ProfileError::NonSimple {
            kind: ContactKind::Crossing,
            ..
        })
    )
}

/// **A leg back over the arc it leaves refuses, however the box leaves the
/// crossing**: an arc of 0.8 rad on 1.5 m, its corner `off` outside it, and
/// a leg turned `t` inward and `t` long. It crosses the arc 17ε from
/// the corner at ε = 1e-6, and 25,000ε from it at the least ε. At `f64` the crossing is read, at
/// both ends of the box; over the box, however thin, the span's margin on
/// the leg is far wider than the band, and nothing else reports the
/// crossing.
#[test]
fn a_leg_back_over_its_arc_refuses_over_every_box() {
    let eps = tol().eps();
    let arc = (1.5, 0.7, 0.8);
    let mut wrong = Vec::new();
    for leg in [Leg::Line, Leg::Arc(0.5)] {
        for roots in [30.0, 300.0] {
            let t = roots * eps.sqrt();
            if 0.5 / t < 12.0 {
                // Within about the band of the corner the crossing is the
                // corner's own: the longer leg at the widest ε.
                continue;
            }
            let leg = (leg, Leaves::Back, t, t);
            for (lo, hi) in [(0.5, 0.9), (0.5, 0.5), (0.9, 0.9)] {
                let got = read(&corner(arc, Interval::from_bounds(lo * eps, hi * eps), leg));
                if got.is_ok() {
                    wrong.push(format!("{leg:?} over [{lo}, {hi}]ε"));
                }
                for off in [lo * eps, hi * eps] {
                    let got = read(&corner(arc, off, leg));
                    assert!(crosses(&got), "{leg:?} at {off:e}: {got:?}");
                }
            }
        }
    }
    assert!(wrong.is_empty(), "validates:\n{}", wrong.join("\n"));
}

/// An arc 0.083 rad short of a full turn on the unit circle, whose chordal
/// span reads 150ε along it as 3ε.
const NEARLY_ROUND: (f64, f64, f64) = (1.0, 0.7, 6.2);

/// **A leg back over a nearly round arc refuses at `f64` too**, a line and
/// an arc alike: it crosses the arc more than 60ε from their corner, where
/// the arc's compressed span reads it in band and the leg's own span holds
/// it.
#[test]
fn a_leg_back_over_a_nearly_round_arc_refuses() {
    let eps = tol().eps();
    let mut wrong = Vec::new();
    for leg in [
        (Leg::Line, Leaves::Back, 0.006, 0.006),
        (Leg::Arc(3.0), Leaves::Back, 0.008, 0.008),
    ] {
        if read(&corner(NEARLY_ROUND, 0.9 * eps, leg)).is_ok() {
            wrong.push(format!("{leg:?} at f64"));
        }
        for (lo, hi) in [(0.5, 0.9), (0.9, 0.9)] {
            let off = Interval::from_bounds(lo * eps, hi * eps);
            if read(&corner(NEARLY_ROUND, off, leg)).is_ok() {
                wrong.push(format!("{leg:?} over [{lo}, {hi}]ε"));
            }
        }
    }
    assert!(wrong.is_empty(), "validates:\n{}", wrong.join("\n"));
}

/// **A leg on past a nearly round arc's end validates**: it crosses the
/// arc's circle more than 80ε from their corner as well, in the arc's gap,
/// where the arc is not. At `f64` the arc's span reads that in band alike, and which
/// side of the corner the crossing lies on tells the two apart.
#[test]
fn a_leg_on_past_a_nearly_round_arcs_end_validates() {
    let off = 0.7 * tol().eps();
    for leg in [
        (Leg::Line, Leaves::On, 0.006, 0.006),
        (Leg::Arc(0.5), Leaves::On, 0.008, 0.008),
    ] {
        read(&corner(NEARLY_ROUND, off, leg)).unwrap_or_else(|e| panic!("{leg:?}: {e}"));
    }
}

/// **A short leg from a long arc validates over a thin box**, at an
/// ordinary corner. The box turns a 2 mm leg enough to move its line's foot
/// under a centre 10 m away by several ε. The candidate made from that foot
/// carries that, and the crossing read from the corner does not.
#[test]
fn a_short_leg_from_a_long_arc_validates_over_a_box() {
    let eps = tol().eps();
    let boxed = |x: f64| Interval::from_bounds(x - 1e-3 * eps, x + 1e-3 * eps);
    let (r, sweep, end) = (10.0, 0.5, 0.7_f64);
    let at = |angle: f64, r: f64| (r * angle.cos(), r * angle.sin());
    let v = at(end, r);
    let heading = end + 0.25 * TAU + 1.0;
    let b = (v.0 + 2e-3 * heading.cos(), v.1 + 2e-3 * heading.sin());
    let arc = Segment::Arc(Arc2 {
        centre: Point2::new(boxed(0.0), boxed(0.0)),
        radius: boxed(r),
        sweep: Interval::from_f64(sweep),
    });
    let pt = |(x, y): (f64, f64)| Point2::new(boxed(x), boxed(y));
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new([
            (pt(at(end - sweep, r)), arc),
            (pt(v), Segment::Line),
            (pt(b), Segment::Line),
        ])],
    );
    read(&profile).unwrap_or_else(|e| panic!("{e}"));
}
