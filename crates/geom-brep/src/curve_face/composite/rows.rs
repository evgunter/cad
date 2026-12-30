//! The curve × face table's ring-composite arm
//! ([`crate::curve_face::cross()`]) on Bézier and B-spline carriers
//! against a plane,
//! a cylinder and a sphere: clear, a pass within the band refusing, one
//! crossing, three crossings (the first and third of one sense), a
//! tangency, a crossing on a knot, a meeting at a crease, an in-band
//! apex and dip there, a crossing within the band of one and one away
//! from it, an end on the surface, a rational arc, a frame off
//! orthonormal, a degenerate frame, and the divisor's pointwise factor.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::CompositeRead;
use core::f64::consts::FRAC_1_SQRT_2;

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Vec3};

use super::test_support_end_window::ground;
use crate::curve_face::{CrossWhy, MeetingKind, OnSpan, cross};
use crate::curve_pair::{MeetFault, Span, SpanEnd};
use crate::roots::Unsettled;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// A non-rational carrier of `degree` on `knots`, its control points
/// `(x, 0, z)`.
fn spline(degree: usize, knots: &[f64], xz: &[(f64, f64)]) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(knots.to_vec(), degree).unwrap();
    let control = xz.iter().map(|&(x, z)| Point3::new(x, 0.0, z)).collect();
    NurbsCurve3::new(kv, control, vec![1.0; xz.len()]).unwrap()
}

/// A cubic Bézier over `x ∈ [0, 1]`, its control heights `z`.
fn cubic(z: [f64; 4]) -> NurbsCurve3<f64> {
    let x = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let xz: Vec<(f64, f64)> = x.into_iter().zip(z).collect();
    spline(3, &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], &xz)
}

/// What the arm's walk found of `carrier` over `[0, 1]` against the
/// ground: its one crossing's parameter and the bracket it closed on.
fn walked_crossing(carrier: &geom::Curve3<f64>) -> (f64, super::Bracket<f64>) {
    let span = Span::new(carrier, (0.0, 1.0));
    let walked = super::method(&span, &ground(), band());
    match (&walked.roots[..], &walked.held[..]) {
        (&[t], &[crate::curve_face::Held::Composite(bracket)]) => (t, bracket),
        _ => panic!("one crossing with its bracket: {walked:?}"),
    }
}

/// The crossings strictly inside the carrier's domain, ascending (a
/// meeting at an end is the end's), or the leading window's fault.
fn read(net: &NurbsCurve3<f64>, surface: &Surface<f64>) -> Result<Vec<f64>, MeetFault> {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    match cross(&Span::new(&carrier, net.domain()), surface, band()) {
        Ok(found) => Ok(found
            .meetings
            .iter()
            .filter_map(|m| match m.on_span {
                OnSpan::Inside => Some(m.place.value()),
                OnSpan::End(_) | OnSpan::Joined { .. } => None,
            })
            .collect()),
        Err(refusal) => match refusal.leading().why {
            CrossWhy::Method { fault, .. } => Err(fault),
            why => panic!("the arm's windows are its method's: {why:?}"),
        },
    }
}

/// Each crossing reads ON the surface, and the residual changes sign
/// across it; the signs it changes to, in order.
fn senses(net: &NurbsCurve3<f64>, surface: &Surface<f64>, roots: &[f64]) -> Vec<bool> {
    roots
        .iter()
        .map(|&t| {
            let on = crate::implicit_residual(surface, net.eval(t));
            assert!(on.abs() <= ZERO, "t {t}: {on} m off the surface");
            let (before, after) = (
                crate::implicit_residual(surface, net.eval(t - 1e-6)),
                crate::implicit_residual(surface, net.eval(t + 1e-6)),
            );
            assert!(
                before * after < 0.0,
                "t {t}: no sign change ({before}, {after})"
            );
            after > 0.0
        })
        .collect()
}

#[test]
fn a_carrier_above_the_plane_is_clear() {
    assert_eq!(
        read(&cubic([1.0, 2.0, 2.0, 1.0]), &ground()).unwrap(),
        vec![]
    );
    // Within the band of the plane at both ends only: those are the end
    // vertices' meetings, which the caller reads.
    assert_eq!(
        read(&cubic([1e-10, 1.0, 1.0, 1e-10]), &ground()).unwrap(),
        vec![]
    );
}

/// `z = (1 − 2t)² + lift` turns back from the plane at `t = ½`. Within the
/// band's zero either way it is one touch; in the band's gap it refuses,
/// rather than read a near pass as a miss or a dip as two crossings; past
/// it, it is a miss above and two crossings below.
///
/// Red where the turn is read at its sign alone, or by one side.
#[test]
fn a_pass_inside_the_span_is_read_against_the_band() {
    for (lift, want) in [
        (0.0, Some(1)),
        (0.3, Some(1)),
        (-0.3, Some(1)),
        (3.0, None),
        (-3.0, None),
        (30.0, Some(0)),
        (-30.0, Some(2)),
        (1e6, Some(0)),
        (-1e6, Some(2)),
    ] {
        let d = lift * ZERO;
        let net = spline(
            2,
            &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            &[(0.0, 1.0 + d), (0.5, -1.0 + d), (1.0, 1.0 + d)],
        );
        let got = read(&net, &ground());
        match want {
            Some(count) => assert!(
                matches!(&got, Ok(at) if at.len() == count),
                "{lift}: {got:?}"
            ),
            None => assert!(matches!(got, Err(MeetFault::Touch(_))), "{lift}: {got:?}"),
        }
    }
}

#[test]
fn a_carrier_rising_through_the_plane_crosses_once() {
    let net = cubic([-1.0, -0.5, 0.5, 1.0]);
    let roots = read(&net, &ground()).unwrap();
    assert_eq!(roots.len(), 1, "{roots:?}");
    assert!((roots[0] - 0.5).abs() < 1e-12, "{roots:?}");
    assert_eq!(senses(&net, &ground(), &roots), vec![true]);
}

/// Up, down and up again: three crossings, ascending, the first and the
/// third of one sense.
#[test]
fn three_crossings_come_in_order_two_of_one_sense() {
    let net = cubic([-1.0, 3.0, -3.0, 1.0]);
    let roots = read(&net, &ground()).unwrap();
    assert_eq!(roots.len(), 3, "{roots:?}");
    assert!(
        roots.windows(2).all(|w| w[0] < w[1]),
        "ascending: {roots:?}"
    );
    assert_eq!(senses(&net, &ground(), &roots), vec![true, false, true]);
}

/// `z = (1 − 2t)²` touches the plane at `t = ½` without crossing it: one
/// meeting, a touch, whose arc is every parameter within the band's
/// escalation and no more than a halving past it.
#[test]
fn a_tangency_is_one_touch() {
    let net = spline(
        2,
        &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        &[(0.0, 1.0), (0.5, -1.0), (1.0, 1.0)],
    );
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let got = cross(&Span::new(&carrier, (0.0, 1.0)), &ground(), band()).unwrap();
    let [touch] = got.meetings[..] else {
        panic!("one meeting: {got:?}");
    };
    let half = (10.0 * ZERO).sqrt() / 2.0;
    assert!(
        matches!(touch.kind, MeetingKind::Touch { arc: (lo, hi) }
            if (lo - (0.5 - half)).abs() < 1e-3 * half && (hi - (0.5 + half)).abs() < 1e-3 * half)
            && touch.on_span == OnSpan::Inside
            && (touch.place.value() - 0.5).abs() < 1e-12,
        "{touch:?}"
    );
}

/// A cubic B-spline whose controls are antisymmetric about its one
/// interior knot crosses the plane on that knot, where both pieces' rows
/// hold the zero at their shared end.
#[test]
fn a_crossing_on_a_knot_is_the_knots() {
    let net = spline(
        3,
        &[0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        &[
            (0.0, -1.0),
            (0.25, -1.0),
            (0.5, 0.0),
            (0.75, 1.0),
            (1.0, 1.0),
        ],
    );
    let roots = read(&net, &ground()).unwrap();
    assert_eq!(roots, vec![0.5]);
    assert_eq!(senses(&net, &ground(), &roots), vec![true]);
}

/// A span that ends on the plane a hair past a knot, or starts a hair short
/// of one, meets it at that end alone: the piece between the two has no side
/// of its own. *Red where* the walk reads that piece as one the carrier may
/// be tangent on. A carrier that turns back at the knot touches there once.
#[test]
fn a_span_that_ends_beside_a_knot_meets_at_its_end() {
    let knots = [0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let x = [0.0, 0.25, 0.5, 0.75, 1.0];
    let through = |z: [f64; 5]| {
        let xz: Vec<_> = x.into_iter().zip(z).collect();
        geom::Curve3::Nurbs(std::sync::Arc::new(spline(3, &knots, &xz)))
    };
    let rising = through([-1.0, -1.0, 0.0, 1.0, 1.0]);
    let level = |z: f64| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
    };
    // From a rounding past the knot to well past the band.
    for by in [
        f64::EPSILON,
        1e-3 * ZERO,
        0.3 * ZERO,
        ZERO,
        3.0 * ZERO,
        30.0 * ZERO,
    ] {
        for (span, want) in [
            ((0.0, 0.5 + by), SpanEnd::Stop),
            ((0.5 - by, 1.0), SpanEnd::Start),
        ] {
            let end = if want == SpanEnd::Start {
                span.0
            } else {
                span.1
            };
            let plane = level(geom::Curve3::eval(&rising, end).z);
            let found = cross(&Span::new(&rising, span), &plane, band())
                .unwrap_or_else(|e| panic!("{by:e}: {e:?}"));
            assert!(
                matches!(&found.meetings[..], [m] if matches!(m.on_span, OnSpan::End(e) if e == want)),
                "{by:e}: {:?}",
                found.meetings
            );
        }
    }
    let turning = through([-1.0, -0.5, 0.0, -0.5, -1.0]);
    let at_apex = level(geom::Curve3::eval(&turning, 0.5).z);
    let found = cross(&Span::new(&turning, (0.0, 1.0)), &at_apex, band()).unwrap();
    assert!(
        matches!(&found.meetings[..], [m] if matches!(
            (m.on_span, m.kind),
            (OnSpan::Inside, MeetingKind::Touch { arc }) if arc.0 < 0.5 && 0.5 < arc.1
        )),
        "{:?}",
        found.meetings
    );
}

/// A quadratic with a double interior knot: a crease at `t = ½`, where
/// the carrier turns from along `x` to along `y` and passes through
/// `z = 0` on the turn. A meeting there refuses; the plane `z = ½`, met
/// halfway along the second piece, is an ordinary crossing.
#[test]
fn a_meeting_at_a_crease_refuses_and_one_off_it_crosses() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, -1.0),
        Point3::new(0.5, 0.0, -0.5),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 0.5, 0.5),
        Point3::new(1.0, 1.0, 1.0),
    ];
    let net = NurbsCurve3::new(kv, control, vec![1.0; 5]).unwrap();
    let got = read(&net, &ground());
    assert!(
        matches!(got, Err(MeetFault::Unsettled(Unsettled::Crease))),
        "{got:?}"
    );
    let half = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()),
    };
    let roots = read(&net, &half).unwrap();
    assert_eq!(roots.len(), 1, "{roots:?}");
    assert!((roots[0] - 0.75).abs() < 1e-12, "{roots:?}");
}

/// A carrier leaving the plane from its start: the end is the end
/// vertex's meeting, not a crossing; dipping under first, it crosses once
/// more, inside.
#[test]
fn an_end_on_the_plane_is_not_a_crossing() {
    assert_eq!(
        read(&cubic([0.0, 1.0, 1.0, 1.0]), &ground()).unwrap(),
        vec![]
    );
    let net = cubic([0.0, -1.0, 1.0, 1.0]);
    let roots = read(&net, &ground()).unwrap();
    assert_eq!(roots.len(), 1, "{roots:?}");
    assert!(roots[0] > 0.1, "{roots:?}");
    assert_eq!(senses(&net, &ground(), &roots), vec![true]);
}

/// The unit quarter circle as a rational quadratic, against the plane
/// `x = y` (at 45°) and the unit cylinder about `x = 1` (at 60°).
#[test]
fn a_rational_arc_crosses_a_plane_and_a_cylinder() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
    ];
    let arc = NurbsCurve3::new(kv, control, vec![1.0, FRAC_1_SQRT_2, 1.0]).unwrap();
    let diagonal = Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0),
            Vec3::unit_z(),
        ),
    };
    let roots = read(&arc, &diagonal).unwrap();
    assert_eq!(roots.len(), 1, "{roots:?}");
    let p = arc.eval(roots[0]);
    assert!(
        (p.x - FRAC_1_SQRT_2).abs() < 1e-9 && (p.y - FRAC_1_SQRT_2).abs() < 1e-9,
        "{p:?}"
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(1.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let roots = read(&arc, &wall).unwrap();
    assert_eq!(roots.len(), 1, "{roots:?}");
    let p = arc.eval(roots[0]);
    assert!(
        (p.x - 0.5).abs() < 1e-9 && (p.y - 0.75f64.sqrt()).abs() < 1e-9,
        "{p:?}"
    );
    // The arc lies on the unit cylinder about the origin: the composite is
    // zero to rounding everywhere, which no cut reads a sign of.
    let own = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let got = read(&arc, &own);
    assert!(
        matches!(got, Err(MeetFault::Unsettled(Unsettled::Tangency))),
        "{got:?}"
    );
}

/// A non-rational cubic from inside a sphere to outside it, read through
/// the table ([`crate::curve_face::cross()`]), and only over the part of
/// its domain it is given: the crossing outside that part is not the
/// span's, and a span that starts on the sphere meets it at that end.
#[test]
fn a_cubic_leaves_a_sphere_through_the_door() {
    use crate::curve_face::{OnSpan, cross};
    use crate::curve_pair::{Span, SpanEnd};
    let net = cubic([0.0, 0.0, 0.0, 0.0]);
    let ball = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let read = |span| {
        cross(&Span::new(&carrier, span), &ball, band())
            .unwrap()
            .meetings
            .into_iter()
            .map(|m| (m.on_span, m.place.value()))
            .collect::<Vec<_>>()
    };
    let whole = read((0.0, 1.0));
    assert!(
        matches!(whole[..], [(OnSpan::Inside, t)] if (net.eval(t).x - 0.5).abs() < 1e-9),
        "{whole:?}"
    );
    assert!(read((0.0, 0.25)).is_empty());
    assert!(
        matches!(read((0.5, 1.0))[..], [(OnSpan::End(SpanEnd::Start), _)]),
        "the span's start on the sphere is its meeting at that end"
    );
}

/// A V at a crease whose apex stands above the plane by less than the
/// zero band: not definitely apart, so not clear, and the meeting is the
/// crease's.
#[test]
fn an_in_band_apex_at_a_crease_is_not_read_clear() {
    let got = read(&crease_v(1e-12), &ground());
    assert!(
        matches!(got, Err(MeetFault::Unsettled(Unsettled::Crease))),
        "{got:?}"
    );
}

/// The same V, its apex just below the plane: two crossings, each
/// within the band of the crease.
#[test]
fn an_in_band_dip_at_a_crease_refuses_crease() {
    let got = read(&crease_v(-1e-12), &ground());
    assert!(
        matches!(got, Err(MeetFault::Unsettled(Unsettled::Crease))),
        "{got:?}"
    );
}

/// A crossing within the band of a crease, not on it: the crease row's
/// plane lifted by `10⁻¹¹`, so the crossing sits on the second piece a
/// hair past the turn. It refuses as the crease's, read in metres from
/// the crease's point, not by the knot's value.
#[test]
fn a_crossing_within_band_of_a_crease_refuses() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, -1.0),
        Point3::new(0.5, 0.0, -0.5),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 0.5, 0.5),
        Point3::new(1.0, 1.0, 1.0),
    ];
    let net = NurbsCurve3::new(kv, control, vec![1.0; 5]).unwrap();
    let lifted = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1e-11), Vec3::unit_z(), Vec3::unit_x()),
    };
    let got = read(&net, &lifted);
    assert!(
        matches!(got, Err(MeetFault::Unsettled(Unsettled::Crease))),
        "{got:?}"
    );
}

/// A quadratic V with a crease at `t = ½`, its apex at `(1, 0, apex)`.
fn crease_v(apex: f64) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 1.0),
        Point3::new(0.5, 0.0, 0.5),
        Point3::new(1.0, 0.0, apex),
        Point3::new(1.5, 0.0, 0.5),
        Point3::new(2.0, 0.0, 1.0),
    ];
    NurbsCurve3::new(kv, control, vec![1.0; 5]).unwrap()
}

/// **The chart frame is formed from the axis, not read as stored.** The
/// radial terms take the frame as orthonormal. A reference direction off
/// square to a cylinder's axis, or a sphere's axis off unit length, by
/// far more than rounding so the effect stands above the band: a run
/// clear of each surface reads clear, where the stored frame would have
/// tilted or stretched it through the surface.
#[test]
fn a_frame_off_orthonormal_reads_the_surface_it_names() {
    let line = |from: Point3<f64>, to: Point3<f64>| {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        NurbsCurve3::new(kv, vec![from, to], vec![1.0; 2]).unwrap()
    };
    // Outside the unit cylinder at radius 1.05, along its axis.
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::new(1.0, 0.0, 0.1)),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let along = line(Point3::new(1.05, 0.0, -1.0), Point3::new(1.05, 0.0, 1.0));
    assert_eq!(read(&along, &wall).unwrap(), vec![], "outside the wall");
    // Inside the unit sphere, up its axis to 0.95.
    let ball = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.1), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let up = line(Point3::new(0.0, 0.0, 0.5), Point3::new(0.0, 0.0, 0.95));
    assert_eq!(read(&up, &ball).unwrap(), vec![], "inside the ball");
}

/// A spheroid's form at the point `(ρ, z)` of a meridian plane, and the
/// least distance from it to a sampled meridian, so never under the
/// distance by more than the step's square.
fn spheroid_form_and_distance((a, c): (f64, f64), rho: f64, z: f64) -> (f64, f64) {
    const STEPS: u32 = 4000;
    let distance = (0..=STEPS)
        .map(|k| {
            let (sin, cos) =
                (std::f64::consts::PI * (f64::from(k) / f64::from(STEPS) - 0.5)).sin_cos();
            (rho - a * cos).hypot(z - c * sin)
        })
        .fold(f64::INFINITY, f64::min);
    (rho * rho + (z * a / c).powi(2) - a * a, distance)
}

/// **The metering divisor is a factor of the form at each point**, not a
/// bound along a path to the surface: `|f(p)|` is at most `d(p)` times
/// the divisor at `p` itself, `d` the distance from the form's zero set. So the net's hull, which holds every point of the span, is
/// the region the divisor is read over, and a path from a point to its
/// foot that leaves the hull charges nothing. Read on a grid of points
/// in and well past each surface's band, against the closed-form
/// distances.
///
/// So is the walk's own divisor, read over a box, at least each of its
/// points' own; and on the convex kinds the distance that a part's form is
/// read back to (`Meters::over_at`) is at least the point's.
///
/// Mutants, on a spheroid: the walk's divisor without the squash, and the
/// distance read back without the stretch.
#[test]
fn the_divisor_is_a_pointwise_factor_of_the_form() {
    use crate::pcurve_cache::projected::Meters;
    let (r_cyl, r_ball, (big, small), alpha) = (1.0f64, 1.5f64, (2.0f64, 0.5f64), 0.6f64);
    let (sin, cos) = alpha.sin_cos();
    // The form `f` and the distance `d` at a point `(ρ, z)` of a meridian
    // plane.
    type Reading<'a> = &'a dyn Fn(f64, f64) -> (f64, f64);
    let (flat, long) = ((1.5f64, 0.4f64), (0.5f64, 1.6f64));
    let kinds: [(&str, Meters<f64>, Reading); 7] = [
        ("cylinder", Meters::Cylinder { radius: r_cyl }, &|rho, _| {
            (rho * rho - r_cyl * r_cyl, (rho - r_cyl).abs())
        }),
        ("sphere", Meters::Sphere { radius: r_ball }, &|rho, z| {
            let n = rho.hypot(z);
            (n * n - r_ball * r_ball, (n - r_ball).abs())
        }),
        (
            "flat spheroid",
            Meters::Spheroid {
                equatorial: flat.0,
                polar: flat.1,
            },
            &|rho, z| spheroid_form_and_distance(flat, rho, z),
        ),
        (
            "long spheroid",
            Meters::Spheroid {
                equatorial: long.0,
                polar: long.1,
            },
            &|rho, z| spheroid_form_and_distance(long, rho, z),
        ),
        (
            "cone",
            Meters::Cone {
                radius: 0.0,
                sin,
                cos,
                locus: crate::pcurve_cache::projected::Locus::Carrier,
            },
            &|rho, z| {
                let (one, other) = (rho * cos - z * sin, rho * cos + z * sin);
                (one * other, one.abs().min(other.abs()))
            },
        ),
        (
            "cone held at a circle",
            Meters::Cone {
                radius: 0.7,
                sin,
                cos,
                locus: crate::pcurve_cache::projected::Locus::Carrier,
            },
            &|rho, z| {
                let w = z * sin + 0.7 * cos;
                let (one, other) = (rho * cos - w, rho * cos + w);
                (one * other, one.abs().min(other.abs()))
            },
        ),
        (
            "torus",
            Meters::Torus {
                major: big,
                minor: small,
            },
            &|rho, z| {
                let (near, far) = ((rho - big).hypot(z), (rho + big).hypot(z));
                (
                    (near * near - small * small) * (far * far - small * small),
                    (near - small).abs().min((far - small).abs()),
                )
            },
        ),
    ];
    for (name, meters, form) in kinds {
        for i in 0..=40 {
            for j in 0..=40 {
                let (rho, z) = (f64::from(i) * 0.1, f64::from(j) * 0.1 - 2.0);
                let (f, d) = form(rho, z);
                let divisor = meters.divisor(Vec3::new(rho, 0.0, z));
                assert!(
                    f.abs() <= d * divisor * (1.0 + 1e-12) + 1e-12,
                    "{name} at (ρ {rho}, z {z}): |f| {} > d {d} · divisor {divisor}",
                    f.abs()
                );
                let corners = [[rho, 0.0, z], [0.5 * rho, 0.0, z - 0.3]];
                let over = super::walk::divisor(meters, corners.into_iter());
                assert!(
                    over >= divisor * (1.0 - 1e-12),
                    "{name} at (ρ {rho}, z {z}): the box's {over} under {divisor}"
                );
                if matches!(
                    meters,
                    Meters::Cylinder { .. } | Meters::Sphere { .. } | Meters::Spheroid { .. }
                ) {
                    let Ok::<_, core::convert::Infallible>(read) =
                        meters.over_at(f.abs(), rho, z, Ok);
                    // The searched distance is over by its steps' half.
                    assert!(
                        read >= d * (1.0 - 1e-5) - 1e-5,
                        "{name} at (ρ {rho}, z {z}): {read} under the distance {d}"
                    );
                }
            }
        }
    }
}

/// **A face whose frame describes no chart is refused as degenerate**,
/// not as an arm that could not form: a cylinder whose reference
/// direction runs along its axis has no radial plane to read.
#[test]
fn a_reference_direction_along_the_axis_is_a_degenerate_face() {
    let along = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_z()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let got = read(&cubic([-1.0, -0.5, 0.5, 1.0]), &along);
    assert!(
        matches!(got, Err(MeetFault::SurfaceUnread { .. })),
        "{got:?}"
    );
}

/// The rising line `z = 2t − 1` as a cubic over `[0, 1]`, at `Interval`,
/// each control height widened by `w` on either side: a family of
/// carriers whose crossings with `z = 0` spread over `w` about `t = ½`.
fn rising_family(w: f64) -> NurbsCurve3<Interval> {
    use geom_core::Real as _;
    let net = cubic([-1.0, -1.0 / 3.0, 1.0 / 3.0, 1.0]);
    let control = net
        .control()
        .iter()
        .map(|p| {
            Point3::new(
                Interval::from_f64(p.x),
                Interval::zero(),
                Interval::from_bounds(p.z - w, p.z + w),
            )
        })
        .collect();
    let knots = net.knot_values().fixture_at(Interval::from_f64);
    NurbsCurve3::new(knots, control, vec![Interval::one(); 4]).unwrap()
}

/// A stored crossing through the storing door
/// ([`crate::curve_face::StoresCrossing`]) at `Interval`: `candidate`
/// as the ring composite would propose it, read against the plane.
fn settled(
    net: &NurbsCurve3<Interval>,
    candidate: f64,
) -> Result<Interval, geom_core::solved::Unadmitted> {
    use crate::curve_face::{Proposal, StoreRefusal, StoresCrossing};
    use geom_core::Real as _;
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
    .fixture_at(geom_core::lift::Stated(|x| Interval::from_bounds(x, x)));
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let found = Proposal::stated_at(&carrier, Interval::from_bounds(candidate, candidate));
    let span = Span::new(&carrier, (Interval::zero(), Interval::one()));
    Interval::store(&found, span.carrier(), &plane, band())
        .map(|(t, _)| t)
        .map_err(|why| match why {
            StoreRefusal::Unadmitted(why) => why,
            why => panic!("the admitting side refuses by its check alone: {why:?}"),
        })
}

/// The door admits a crossing whose point reads on for the whole
/// family, as the one point the search proposed; refuses one whose
/// point reads definitely off by its row; and refuses at the door,
/// named, a family whose crossing spreads past the band about the
/// candidate.
#[test]
fn a_stored_crossing_is_admitted_by_its_check_at_interval() {
    use geom_core::solved::Unadmitted;
    use geom_core::test_support::RawEnds as _;
    let point = settled(&rising_family(0.0), 0.5);
    assert!(
        matches!(point, Ok(t) if t.lo() == 0.5 && t.hi() == 0.5),
        "a point family's crossing is the candidate, one point: {point:?}"
    );
    let off = settled(&rising_family(0.0), 0.25);
    assert!(
        matches!(
            off,
            Err(Unadmitted::Off {
                row,
                ..
            }) if row == CompositeRead::RootOn.erased()),
        "a candidate whose point reads definitely off the plane refuses by the door's row: {off:?}"
    );
    // Between the band's zero and its escalation: a door deciding
    // against a looser band would admit this family.
    let spread = settled(&rising_family(3.0 * ZERO), 0.5);
    assert!(
        matches!(spread, Err(Unadmitted::Undecided(d)) if d.predicate == CompositeRead::RootOn.erased()),
        "a family spread 3·zero about the candidate refuses at the door, named: {spread:?}"
    );
    let wide = settled(&rising_family(1e-6), 0.5);
    assert!(
        matches!(wide, Err(Unadmitted::Off { .. } | Unadmitted::Undecided(_))),
        "a family whose crossing spreads past the band refuses at the door: {wide:?}"
    );
}

/// **A ring composite crossing's reach is at least the carrier's length
/// over the bracket its walk closed on.** The carrier is the straight
/// segment from `(0, 0, −0.75)` to `(1.2, 0, 0.75)`, whose speed is
/// `|(1.2, 0, 1.5)|`, not one: the carrier's length over any parameter
/// interval is that speed times its width, exactly. The stored reach is
/// that length over the walk's bracket at least, and the speed bound the
/// walk read keeps it within a few float steps above.
///
/// Mutants: the mint's length halved, or read without the carrier's
/// speed (the reach falls under the arc).
#[test]
fn a_composite_crossings_reach_is_the_carriers_arc_over_its_bracket() {
    let net = spline(1, &[0.0, 0.0, 1.0, 1.0], &[(0.0, -0.75), (1.2, 0.75)]);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let speed = (1.2f64 * 1.2 + 1.5 * 1.5).sqrt();
    let (_, bracket) = walked_crossing(&carrier);
    let (lo, hi) = bracket.ends();
    let arc = speed * (hi - lo);
    assert!(arc > 0.0, "a crossing's bracket has width: {bracket:?}");
    let span = Span::new(&carrier, (0.0, 1.0));
    let walked = crate::curve_face::cross(&span, &ground(), band()).unwrap();
    let [meeting] = &walked.meetings[..] else {
        panic!("one meeting: {walked:?}");
    };
    let Ok(stored) = meeting.place.stored(&span, &ground(), band()) else {
        panic!("the door stores the search's own candidate");
    };
    let crate::curve_face::Candidates::Within(reach) = stored.into_parts().2 else {
        panic!("a searched crossing is stored with its reach");
    };
    assert!(
        arc * (1.0 - 1e-12) <= geom_core::test_support::metres_of(reach.along())
            && geom_core::test_support::metres_of(reach.along()) <= 1.01 * arc,
        "the reach {:e} is the carrier's length {arc:e} over [{lo}, {hi}]",
        geom_core::test_support::metres_of(reach.along())
    );
}

/// **One steep crossing is placed by the bracket its walk closed on.**
/// On the line `z = 10⁻²·(t − t*)`, `t* = 1 − 2·10⁻⁸`, posed steep (its
/// lever `L ÷ s` about a hundred against the box), three parameters each
/// read on the plane within the band's zero. Read each for itself, as a
/// closed form is, the table's placement
/// ([`crate::curve_face::cross::place`]) answers three ways by where the
/// point stands against the span's end: inside, in the end's escalation,
/// at the end. One crossing, three answers.
///
/// The walk closes the crossing on two adjacent scalars about `t*`, and
/// its reach is a float step, so the crossing reads inside: `t*` stands
/// twenty zero bands from the end, past its escalation. The other two
/// parameters lie outside that bracket and are no candidates of the
/// root: the door refuses them (`geom_core::solved::Unadmitted::Outside`).
/// The same crossing at the span's middle is inside.
#[test]
fn admissible_candidates_of_one_steep_crossing_place_one_way_or_refuse() {
    use crate::curve_face::cross::place;
    use crate::curve_face::{Held, Place, StoreRefusal};
    use crate::curve_pair::SpanEnd;
    let root = 1.0 - 2e-8;
    let z = |t: f64| 1e-2 * (t - root);
    let net = cubic([z(0.0), z(1.0 / 3.0), z(2.0 / 3.0), z(1.0)]);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let candidates = [root, 1.0 - 5e-9, 1.0 - 5e-10];
    for candidate in candidates {
        assert!(z(candidate).abs() <= ZERO, "{candidate} reads on the plane");
    }
    let (t, bracket) = walked_crossing(&carrier);
    let along = Held::Composite(bracket).along();
    let (lo, hi) = bracket.ends();
    assert!(
        matches!(bracket, super::Bracket::Crossing(_, super::Closing::Proved))
            && (hi == lo || hi == lo.next_up())
            && (lo - root).abs() < 1e-15
            && along.metres().unwrap_or(0.0) < 1e-6 * ZERO,
        "the walk closes on two adjacent scalars at the root, or one: {bracket:?}"
    );
    let apart = |_| super::super::carrier_distance::RunReading::Off;
    let at = |stop: f64, candidate: f64, reach: &[crate::curve_face::Along<f64>]| {
        let span = Span::new(&carrier, (0.0, stop));
        let placed = place(&span, &[candidate], reach, &apart, band());
        (placed.meetings, placed.refused)
    };
    let alone = candidates.map(|c| at(1.0, c, &[]));
    assert!(
        matches!(alone[0].0[..], [(t, OnSpan::Inside)] if t == root) && alone[0].1.is_empty(),
        "alone, a candidate past the escalation from the end is inside: {:?}",
        alone[0]
    );
    assert!(
        alone[1].0.is_empty() && alone[1].1.len() == 1,
        "alone, a candidate in the end's escalation is a window: {:?}",
        alone[1]
    );
    assert!(
        matches!(alone[2].0[..], [(_, OnSpan::End(SpanEnd::Stop))]) && alone[2].1.is_empty(),
        "alone, a candidate within the end's zero is the end's: {:?}",
        alone[2]
    );
    let (found, refused) = at(1.0, t, &[along]);
    assert!(
        matches!(found[..], [(_, OnSpan::Inside)]) && refused.is_empty(),
        "with the bracket as its reach, the walk's crossing is inside: {found:?} {refused:?}"
    );
    let span = Span::new(&carrier, (0.0, 1.0));
    let walked = crate::curve_face::cross(&span, &ground(), band()).unwrap();
    let [meeting] = &walked.meetings[..] else {
        panic!("one meeting: {walked:?}");
    };
    let Place::Proposed(found) = meeting.place else {
        panic!("a searched crossing is proposed");
    };
    // The search's own candidate is stored with the bracket's length for
    // its reach, and the scalars beside the bracket are no candidates.
    let Ok(stored) = meeting.place.stored(&span, &ground(), band()) else {
        panic!("the door stores the search's own candidate");
    };
    let crate::curve_face::Candidates::Within(reach) = stored.into_parts().2 else {
        panic!("a searched crossing is stored with its reach");
    };
    let along = Held::Composite(bracket).along();
    assert!(
        geom_core::test_support::metres_of(reach.along()).to_bits()
            == along.metres().unwrap_or(0.0).to_bits(),
        "the reach is the bracket's length: {} against {}",
        geom_core::test_support::metres_of(reach.along()),
        along.metres().unwrap_or(0.0)
    );
    let beside = [lo.next_down(), hi.next_up()];
    for candidate in candidates[1..].iter().chain(&beside) {
        let moved = Place::Proposed(found.moved_to(&carrier, *candidate));
        assert!(
            matches!(
                moved.stored(&span, &ground(), band()),
                Err(StoreRefusal::Unadmitted(
                    geom_core::solved::Unadmitted::Outside { .. }
                ))
            ),
            "{candidate} lies outside the bracket: no candidate of the root"
        );
    }
    // The same crossing at the span's middle.
    let z = |t: f64| 1e-2 * (t - 0.5);
    let net = cubic([z(0.0), z(1.0 / 3.0), z(2.0 / 3.0), z(1.0)]);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, (0.0, 1.0));
    let (t, bracket) = walked_crossing(&carrier);
    let placed = place(
        &span,
        &[t],
        &[Held::Composite(bracket).along()],
        &apart,
        band(),
    );
    assert!(
        matches!(placed.meetings[..], [(_, OnSpan::Inside)]) && placed.refused.is_empty(),
        "the ends are far past the reach: {:?} {:?}",
        placed.meetings,
        placed.refused
    );
}

/// **One shallow crossing is placed by its band bracket, or joined to
/// the end it cannot be told from.** On the line `z = 10⁻⁴·(t − t*)`,
/// posed shallow (its lever `L ÷ s` about ten thousand against the box),
/// the walk reads each side decided past the band, and its bracket is
/// about the band over the sine long, `10⁻⁴` of the span each way.
///
/// - At `t* = 1 − 2·10⁻⁷` the end's residual reads within the band: the
///   band cannot tell the crossing's change from the end's zero, so the
///   bracket keeps the end ([`super::Closing::Joined`]), its candidate a
///   point the residual reads ON, and the table joins the meeting to the
///   end by its run ([`OnSpan::Joined`]), never answering the end alone.
///   The storing door reads the end within the band and the other end
///   past it, as the walk did, and admits the candidate, with a reach
///   that covers the bracket (pinned from below).
/// - At `t* = 1 − 10⁻²`, a hundred brackets from the end, both sides are
///   decided past the band ([`super::Closing::Band`]): the bracket holds
///   `t*`, and with it as its reach the crossing reads inside. Two
///   parameters by the end lie outside it, and the door refuses them
///   (`geom_core::solved::Unadmitted::Outside`).
#[test]
fn one_shallow_crossing_is_placed_by_its_band_bracket_or_joined_to_its_end() {
    use crate::curve_face::cross::place;
    use crate::curve_face::{Held, Place, StoreRefusal};
    let line = |root: f64| {
        let z = move |t: f64| 1e-4 * (t - root);
        let net = cubic([z(0.0), z(1.0 / 3.0), z(2.0 / 3.0), z(1.0)]);
        (geom::Curve3::Nurbs(std::sync::Arc::new(net)), z)
    };
    // Within the band of the end: joined.
    let (carrier, z) = line(1.0 - 2e-7);
    let (t, bracket) = walked_crossing(&carrier);
    assert!(
        matches!(
            bracket,
            super::Bracket::Crossing(_, super::Closing::Joined { at_start: false })
        ) && bracket.ends().1 == 1.0
            && z(t).abs() <= ZERO,
        "the bracket keeps the end, its candidate ON: {t} {bracket:?}"
    );
    let span = Span::new(&carrier, (0.0, 1.0));
    let found = crate::curve_face::cross(&span, &ground(), band()).unwrap();
    assert!(
        matches!(&found.meetings[..], [m] if matches!(m.on_span, OnSpan::Joined { .. })),
        "the meeting is joined to the end by its run: {:?}",
        found.meetings
    );
    // The door reads the joined bracket as the walk did: the span end
    // decided within the band, the other end past it.
    let stored = found.meetings[0].place.stored(&span, &ground(), band());
    assert!(
        stored.is_ok(),
        "the door admits the joined bracket: {stored:?}"
    );
    // Its reach covers the bracket, from below: the line's speed is about
    // one, so the reach is at least half the bracket's length (a zero
    // reach is red).
    let (lo, hi) = bracket.ends();
    let (_, _, candidates) = stored.unwrap().into_parts();
    let crate::curve_face::Candidates::Within(reach) = candidates else {
        panic!("a searched crossing states its reach");
    };
    assert!(
        geom_core::test_support::metres_of(reach.along()) >= 0.5 * (hi - lo),
        "the joined bracket's reach covers it: {:e} for ({lo:e}, {hi:e})",
        geom_core::test_support::metres_of(reach.along())
    );
    // Past the band from the end: a band bracket inside.
    let root = 1.0 - 1e-2;
    let (carrier, z) = line(root);
    let (t, bracket) = walked_crossing(&carrier);
    let (lo, hi) = bracket.ends();
    assert!(
        matches!(bracket, super::Bracket::Crossing(_, super::Closing::Band))
            && lo <= root
            && root <= hi
            && z(lo) < -ZERO
            && z(hi) > ZERO,
        "the walk closes a band bracket about the root: {bracket:?}"
    );
    let span = Span::new(&carrier, (0.0, 1.0));
    let apart = |_| super::super::carrier_distance::RunReading::Off;
    let placed = place(
        &span,
        &[t],
        &[Held::Composite(bracket).along()],
        &apart,
        band(),
    );
    assert!(
        matches!(placed.meetings[..], [(_, OnSpan::Inside)]) && placed.refused.is_empty(),
        "with the bracket as its reach, the walk's crossing is inside: {:?} {:?}",
        placed.meetings,
        placed.refused
    );
    let found = crate::curve_face::cross(&span, &ground(), band()).unwrap();
    let [meeting] = &found.meetings[..] else {
        panic!("one meeting: {found:?}");
    };
    let Place::Proposed(proposal) = meeting.place else {
        panic!("a searched crossing is proposed");
    };
    for candidate in [1.0 - 5e-9, 1.0 - 5e-10] {
        let moved = Place::Proposed(proposal.moved_to(&carrier, candidate));
        assert!(
            matches!(
                moved.stored(&span, &ground(), band()),
                Err(StoreRefusal::Unadmitted(
                    geom_core::solved::Unadmitted::Outside { .. }
                ))
            ),
            "{candidate} lies outside the bracket: no candidate of the root"
        );
    }
}

/// **Two crossings are apart for every pair of their candidates, or
/// refuse.** Two candidates five escalations apart along a unit-speed
/// carrier, each read for itself, are two meetings in order. Placed with
/// a reach of a thousand zero bands each, their brackets overlap and
/// neither is found: a window over both. Two such crossings at `0.3` and `0.7` are two meetings.
#[test]
fn two_crossings_are_parted_for_every_candidate_or_refuse() {
    use crate::curve_face::Along;
    use crate::curve_face::cross::{PlaceWhy, place};
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(cubic([0.0; 4])));
    let span = Span::new(&carrier, (0.0, 1.0));
    let along = |t: f64| Along::stated(1e-6, (t - 1e-6, t + 1e-6));
    let apart = |_| super::super::carrier_distance::RunReading::Off;
    let (a, b) = (0.4, 0.4 + 5.0 * 10.0 * ZERO);
    let alone = place(&span, &[a, b], &[], &apart, band());
    assert!(
        matches!(
            alone.meetings[..],
            [(_, OnSpan::Inside), (_, OnSpan::Inside)]
        ) && alone.refused.is_empty(),
        "each read for itself: {:?} {:?}",
        alone.meetings,
        alone.refused
    );
    let every = place(&span, &[a, b], &[along(a), along(b)], &apart, band());
    assert!(
        every.meetings.is_empty() && matches!(every.refused[..], [(_, PlaceWhy::Reach, _)]),
        "within each other's reach: {:?} {:?}",
        every.meetings,
        every.refused
    );
    // One and a half reaches apart: within the two together, and past
    // either alone. Red where one of the two is dropped.
    let (a, b) = (0.4, 0.4 + 1.5e-6);
    let both = place(&span, &[a, b], &[along(a), along(b)], &apart, band());
    assert!(
        both.meetings.is_empty() && matches!(both.refused[..], [(_, PlaceWhy::Reach, _)]),
        "within both reaches together: {:?} {:?}",
        both.meetings,
        both.refused
    );
    let far = place(
        &span,
        &[0.3, 0.7],
        &[along(0.3), along(0.7)],
        &apart,
        band(),
    );
    assert!(
        matches!(far.meetings[..], [(_, OnSpan::Inside), (_, OnSpan::Inside)])
            && far.refused.is_empty(),
        "far past their reaches: {:?} {:?}",
        far.meetings,
        far.refused
    );
}

/// **A crossing clear of a crease by more than its bracket is read.** A
/// polyline with a crease at `t = ½` under the plane rises through it at
/// 80°, steep enough that the crease's own point is past the band from
/// the plane. The crossing's reach is the bracket its residual's sign
/// change was closed on, a float step, so a crossing `1.05` escalations
/// from the crease's point is apart from it at every candidate and read,
/// as one `1.5` escalations off is. (Read with the ON stretch, the band
/// over the sine, as its reach, the first was in the band's gap at some
/// candidate and refused.) The crossing stands where its model's root
/// does, past the escalation, so the reading is the model's.
#[test]
fn a_crossing_clear_of_a_crease_by_its_bracket_is_read() {
    let angle = 80.0f64.to_radians();
    let (sin, rise) = (angle.sin(), angle.tan());
    let creased = |escalations: f64| {
        let dip = -escalations * 10.0 * ZERO * sin;
        assert!(-dip > 10.0 * ZERO, "the crease is past the band: {dip}");
        spline(
            1,
            &[0.0, 0.0, 0.5, 1.0, 1.0],
            &[(0.0, -1.0), (0.5, dip), (1.0, dip + 0.5 * rise)],
        )
    };
    for escalations in [1.05, 1.5] {
        let clear = read(&creased(escalations), &ground());
        assert!(
            matches!(clear.as_deref(), Ok(&[t]) if t > 0.5),
            "{escalations} escalations: every candidate clear of the crease: {clear:?}"
        );
    }
}

/// **A steep crossing bracketed within the band's zero of an end that
/// reads ON is the end's meeting.** The line's zero (a slope of `10⁻²`,
/// posed steep) stands `10⁻¹³` inside the span's end, which is `10⁻¹⁵` m
/// over the plane: the form's sign at
/// the end is opposite its far side's, so the walk locates a crossing
/// inside the span. The end's own point reads ON and the crossing is
/// within the zero of it along the carrier, so the meeting is the end's,
/// at the end's own parameter, and not a crossing placed by the chord of
/// whichever parameter the halving closed on.
#[test]
fn a_crossing_bracketed_within_the_zero_of_an_end_on_the_plane_is_the_ends() {
    use crate::curve_face::Place;
    use crate::curve_pair::SpanEnd;
    let root = 1.0 - 1e-13;
    let z = |t: f64| 1e-2 * (t - root);
    assert!(z(1.0) > 0.0 && z(0.0) < 0.0, "the form changes sign inside");
    let net = cubic([z(0.0), z(1.0 / 3.0), z(2.0 / 3.0), z(1.0)]);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, (0.0, 1.0));
    let found = cross(&span, &ground(), band()).unwrap();
    assert!(
        matches!(
            found.meetings[..],
            [m] if matches!(m.on_span, OnSpan::End(SpanEnd::Stop))
                && matches!(m.place, Place::Proposed(at) if at.candidate() == 1.0)
        ),
        "the end's meeting, at the end: {:?}",
        found.meetings
    );
}

/// **A root past the span's end is placed by a bound on its chord, never
/// by its parameter.** The quadratic `x = −(t − 1)(t − 1.04)`,
/// `z = 1.2·10⁻⁸·(t − 1.04)` ends `4.8·10⁻¹⁰` m under the plane and
/// meets it, continued, at `t = 1.04`, a chord of `4.8·10⁻¹⁰` m from the
/// end along a curve that bends back. The parameter gap times the span's
/// least speed reads past the band, which would answer no meeting; the
/// arm answers the end's meeting or a window, never no meeting.
#[test]
fn a_continuation_that_bends_back_places_its_root_by_chord_not_parameter() {
    let (r, a) = (1.04_f64, 1.2e-8_f64);
    let xz = [
        (-r, -a * r),
        ((1.0 - r) / 2.0, -a * r + a / 2.0),
        (0.0, a * (1.0 - r)),
    ];
    let net = spline(2, &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0], &xz);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let found = cross(&Span::new(&carrier, net.domain()), &ground(), band());
    assert!(
        !matches!(&found, Ok(f) if f.meetings.is_empty()),
        "{found:?}"
    );
}
