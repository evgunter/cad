//! **A contact is never dropped where the carrier's least speed bounds
//! nothing** ([`geom::carrier_speed::param_reach`]). A window is widened
//! by the band's escalation as a parameter, over the least speed, which a
//! spline's control net can put at zero or below: under a light weight,
//! and with no weight at all where the carrier turns back all but
//! stopped. Such a window is the whole span.
//!
//! The first carrier touches the surface at its ends, leaving it along
//! its tangent, so each end's contact is a window and no meeting. What is
//! within the band is read by an oracle of its own: the surface's residual
//! at the carrier's point, sampled ever closer to each end.
//!
//! A light carrier may keep to the surface from end to end within the band's
//! zero. That one lies in it, by the pose, and is one meeting, its whole span.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

use super::test_support_end_window::{bezier, ground};
use crate::curve_face::{CrossRefusal, Crossings, OnSpan, Pose, cross};
use crate::curve_pair::Span;

/// The band's zeros the rows are read at.
const ZEROS: [f64; 3] = [1e-6, 1e-9, 1e-12];

/// The weights: the first two leave the least speed positive.
const WEIGHTS: [[f64; 5]; 6] = [
    [1.0; 5],
    [0.01, 1.0, 1.0, 1.0, 0.01],
    [1e-4, 1.0, 1.0, 1.0, 1e-4],
    [1e-6, 1.0, 1.0, 1.0, 1e-6],
    [1e-6, 1.0, 1.0, 1.0, 1.0],
    [1e-6, 1e6, 1.0, 1e-6, 1e6],
];

/// The ends on the ground, each left along its tangent.
const BOTH: [f64; 5] = [0.0, 0.0, 0.3, 0.0, 0.0];
/// The start alone on the ground.
const START: [f64; 5] = [0.0, 0.0, 0.3, 0.4, 0.5];

fn band(zero: f64) -> Band {
    Band::new(zero, 10.0 * zero).unwrap()
}

/// A rigid motion: an orthonormal frame's axes and where it stands.
#[derive(Clone, Copy)]
struct Placed {
    axes: [Vec3<f64>; 3],
    at: Vec3<f64>,
}

impl Placed {
    const HOME: Self = Self {
        axes: [
            Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        ],
        at: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    };

    /// Slanted against every axis, standing at `at`.
    fn slanted(at: Vec3<f64>) -> Self {
        let z = Vec3::new(1.0, -2.0, 2.0) / 3.0;
        let x = Vec3::new(2.0, 2.0, 1.0) / 3.0;
        Self {
            axes: [x, z.cross(x), z],
            at,
        }
    }

    fn vec(&self, [x, y, z]: [f64; 3]) -> Vec3<f64> {
        self.axes[0] * x + self.axes[1] * y + self.axes[2] * z
    }

    fn point(&self, p: [f64; 3]) -> Point3<f64> {
        Point3::origin() + self.vec(p) + self.at
    }

    fn frame(&self, origin: [f64; 3], axis: [f64; 3], reference: [f64; 3]) -> geom::Frame<f64> {
        geom::Frame::new(self.point(origin), self.vec(axis), self.vec(reference))
    }
}

/// The cubic on uneven knots at the heights `z` over the ground, winding
/// in `x` and `y`, with the weights `w`, run back where `back`.
fn winding(z: [f64; 5], w: [f64; 5], back: bool, placed: &Placed) -> NurbsCurve3<f64> {
    let mut knots = vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0];
    let at = [[0.0, 0.0], [0.5, 1.0], [1.0, -0.4], [1.5, 0.8], [2.0, 0.1]];
    let mut net: Vec<_> = at
        .iter()
        .zip(z)
        .map(|(&[x, y], z)| placed.point([x, y, z]))
        .collect();
    let mut w = w.to_vec();
    if back {
        net.reverse();
        w.reverse();
        knots = knots.iter().rev().map(|k| 1.0 - k).collect();
    }
    NurbsCurve3::new(KnotVector::clamped(knots, 3).unwrap(), net, w).unwrap()
}

/// Every analytic surface, tangent to the ground at the origin from below
/// and `drop` lower.
fn partners(drop: f64, placed: &Placed) -> [(&'static str, Surface<f64>); 5] {
    let (x, z) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let radius = || geom::Radius::fixture(2.0, Tol::witness());
    let half: f64 = 0.5;
    [
        (
            "plane",
            Surface::Plane {
                frame: placed.frame([0.0, 0.0, -drop], z, x),
            },
        ),
        (
            "cylinder",
            Surface::Cylinder {
                frame: placed.frame([0.0, 0.0, -2.0 - drop], x, z),
                radius: radius(),
            },
        ),
        (
            "sphere",
            Surface::Sphere {
                frame: placed.frame([0.0, 0.0, -2.0 - drop], z, x),
                radius: radius(),
            },
        ),
        (
            "cone",
            Surface::Cone(geom::Cone::at_apex(
                placed.frame(
                    [-5.0, 0.0, -drop],
                    [half.cos(), 0.0, -half.sin()],
                    [half.sin(), 0.0, half.cos()],
                ),
                geom::ConeSlope::fixture_half_angle(half),
            )),
        ),
        (
            "torus",
            Surface::Torus {
                frame: placed.frame([0.0, 0.0, -2.7 - drop], x, z),
                ring: geom::RingTorus::fixture(2.0, 0.7, Tol::witness()),
            },
        ),
    ]
}

fn curve(net: NurbsCurve3<f64>) -> Curve3<f64> {
    Curve3::Nurbs(std::sync::Arc::new(net))
}

/// The least speed the carrier's net bounds.
fn floor(carrier: &Curve3<f64>) -> f64 {
    geom::carrier_speed::speed_inf(carrier).get()
}

type Answer = Result<Crossings<f64>, CrossRefusal<f64>>;

/// The parameters sampled: evenly, and ever closer to each end.
fn samples() -> impl Iterator<Item = f64> {
    let even = (0..=60).map(|k| f64::from(k) / 60.0);
    let near = (1..=32).map(|k| 10f64.powf(-f64::from(k) / 2.0));
    even.chain(near.flat_map(|d| [d, 1.0 - d]))
}

/// **Every sample within the band's zero of the surface is a found
/// meeting's or lies in a window**: a meeting's where no sample between
/// them stands past the escalation. The samples within the zero, counted.
fn holds_every_contact(
    label: &str,
    c: &Curve3<f64>,
    s: &Surface<f64>,
    got: &Answer,
    b: Band,
) -> usize {
    let off = |t: f64| crate::implicit_residual(s, c.eval(t)).abs();
    let (found, windows): (Vec<f64>, Vec<(f64, f64)>) = match got {
        Ok(read) => (
            read.meetings.iter().map(|m| m.place.value()).collect(),
            Vec::new(),
        ),
        Err(refusal) => (
            refusal.found.iter().map(|m| m.place.value()).collect(),
            refusal.windows.iter().map(|w| w.window).collect(),
        ),
    };
    let on: Vec<f64> = samples().filter(|&t| off(t) <= b.zero()).collect();
    for &t in &on {
        let joined =
            |m: f64| (0..=20).all(|k| off(t + (m - t) * f64::from(k) / 20.0) < b.escalate());
        assert!(
            windows.iter().any(|&(lo, hi)| lo <= t && t <= hi) || found.iter().any(|&m| joined(m)),
            "{label}: {t:e} is {:e} off the surface, and no meeting or window holds it: {got:?}",
            off(t)
        );
    }
    on.len()
}

/// Whether `c` lies in `s`, by its pose: then no sample stands past the band's
/// zero of it.
fn lies(c: &Curve3<f64>, s: &Surface<f64>, got: &Answer, b: Band) -> bool {
    let lies = matches!(got, Ok(read) if matches!(read.pose, Pose::Lies(_)));
    let off = |t: f64| crate::implicit_residual(s, c.eval(t)).abs();
    assert!(!lies || samples().all(|t| off(t) <= b.zero()), "{got:?}");
    lies
}

/// Whether a window of `got` holds `t`.
fn windowed(got: &Answer, t: f64) -> bool {
    matches!(got, Err(r) if r.windows.iter().any(|w| w.window.0 <= t && t <= w.window.1))
}

/// **An end on the surface that the carrier leaves along its tangent is
/// never dropped**, whatever the end weighs: both ends and one, either
/// way along, against a plane standing at `placed`, at each zero.
fn a_light_end_is_a_window_at(placed: &Placed) {
    for w in &WEIGHTS[2..] {
        let c = curve(winding(BOTH, *w, false, placed));
        assert!(
            floor(&c) < 0.0,
            "the premise: weights {w:?} leave no least speed"
        );
    }
    for (zero, w) in ZEROS.iter().flat_map(|&zero| WEIGHTS.map(|w| (zero, w))) {
        let b = band(zero);
        for (z, back) in [(BOTH, false), (BOTH, true), (START, false), (START, true)] {
            let c = curve(winding(z, w, back, placed));
            for (off, held) in [(0.0, true), (10.5, false)] {
                let [(_, plane), ..] = partners(off * zero, placed);
                let got = cross(&Span::new(&c, (0.0, 1.0)), &plane, b);
                let label = format!("zero {zero:e}, {w:?}, {z:?}, back {back}, {off}");
                if lies(&c, &plane, &got, b) {
                    assert!(held, "{label}: {got:?}");
                    continue;
                }
                let on = holds_every_contact(&label, &c, &plane, &got, b);
                assert_eq!(on > 0, held, "{label}");
                if !held {
                    assert!(
                        matches!(&got, Ok(read) if read.meetings.is_empty()),
                        "{label}: apart, and answered so: {got:?}"
                    );
                    continue;
                }
                let start = if back { 1.0 } else { 0.0 };
                assert!(windowed(&got, start), "{label}: {got:?}");
                assert_eq!(
                    windowed(&got, 1.0 - start),
                    z == BOTH || floor(&c) < 0.0,
                    "{label}: {got:?}"
                );
            }
        }
    }
}

#[test]
fn a_light_end_on_a_plane_is_a_window() {
    a_light_end_is_a_window_at(&Placed::HOME);
}

#[test]
fn a_light_end_on_a_slanted_plane_is_a_window() {
    a_light_end_is_a_window_at(&Placed::slanted(Vec3::zero()));
}

#[test]
fn a_light_end_on_a_plane_far_from_the_origin_is_a_window() {
    a_light_end_is_a_window_at(&Placed::slanted(Vec3::new(120.0, -75.0, 40.0)));
}

/// **At the band's edges**: an end just inside the zero, in the gap and
/// just inside the escalation is a window, and one past the escalation is
/// no meeting.
#[test]
fn a_light_end_at_the_bands_edges_is_a_window_until_the_escalation() {
    for (zero, w) in ZEROS.iter().flat_map(|&zero| WEIGHTS.map(|w| (zero, w))) {
        let c = curve(winding(BOTH, w, false, &Placed::HOME));
        for (off, held) in [
            (0.5, true),
            (0.99, true),
            (1.01, true),
            (9.9, true),
            (10.1, false),
        ] {
            let [(_, plane), ..] = partners(off * zero, &Placed::HOME);
            let got = cross(&Span::new(&c, (0.0, 1.0)), &plane, band(zero));
            let label = format!("zero {zero:e}, {w:?}, {off}: {got:?}");
            if lies(&c, &plane, &got, band(zero)) {
                assert!(held, "{label}");
                continue;
            }
            holds_every_contact(&label, &c, &plane, &got, band(zero));
            if held {
                assert!(windowed(&got, 0.0) && windowed(&got, 1.0), "{label}");
            } else {
                assert!(
                    matches!(&got, Ok(read) if read.meetings.is_empty()),
                    "{label}"
                );
            }
        }
    }
}

/// **Every partner alike**: the window is dropped or kept by the span
/// alone, whichever surface the composite is of.
#[test]
fn a_light_end_on_every_partner_is_a_window() {
    let weights = [WEIGHTS[0], WEIGHTS[5]];
    for (zero, w) in ZEROS.iter().flat_map(|&zero| weights.map(|w| (zero, w))) {
        for back in [false, true] {
            let c = curve(winding(BOTH, w, back, &Placed::HOME));
            let start = if back { 1.0 } else { 0.0 };
            for (name, s) in partners(0.0, &Placed::HOME) {
                let got = cross(&Span::new(&c, (0.0, 1.0)), &s, band(zero));
                let label = format!("{name}, zero {zero:e}, {w:?}, back {back}");
                if lies(&c, &s, &got, band(zero)) {
                    continue;
                }
                assert!(
                    holds_every_contact(&label, &c, &s, &got, band(zero)) > 0,
                    "{label}"
                );
                assert!(windowed(&got, start), "{label}: {got:?}");
                if floor(&c) < 0.0 {
                    let whole = matches!(&got, Err(r) if r.found.is_empty()
                        && matches!(r.windows[..], [ref w] if w.window == (0.0, 1.0)));
                    assert!(whole, "{label}: one window, the span: {got:?}");
                }
            }
        }
    }
}

/// **A curve along the plane within the band is never answered as meeting
/// it nowhere**: its net stands `lift` zeros up at the one control point
/// its neighbours outweigh, which leaves the curve under four millionths of
/// that. Its cover shows the first three within the zero, so the curve lies
/// in the plane; the last rises past the zero, inside the band, and the
/// contact at each end is a window.
#[test]
fn a_curve_within_the_band_all_along_lies_in_the_plane_or_is_refused() {
    let w = WEIGHTS[5];
    let lifts = [(2.0, true), (1e2, true), (1e4, true), (1e6, false)];
    for (zero, (lift, lies)) in ZEROS.iter().flat_map(|&z| lifts.map(|l| (z, l))) {
        let c = curve(winding(
            [0.0, 0.0, lift * zero, 0.0, 0.0],
            w,
            false,
            &Placed::HOME,
        ));
        let got = cross(&Span::new(&c, (0.0, 1.0)), &ground(), band(zero));
        let label = format!("zero {zero:e}, lift {lift:e}");
        let highest = samples().map(|t| c.eval(t).z.abs()).fold(0.0, f64::max);
        assert_eq!(highest <= zero, lies, "{label}: {highest:e} up");
        if lies {
            assert!(
                matches!(&got, Ok(read) if matches!(read.pose, Pose::Lies(_))),
                "{label}: {got:?}"
            );
            continue;
        }
        assert!(got.is_err(), "{label}: {got:?}");
        assert!(
            holds_every_contact(&label, &c, &ground(), &got, band(zero)) > 0,
            "{label}"
        );
    }
}

/// **The whole span's one window takes in all that was read on it**: a
/// fault is its why, whichever window came first, and a found meeting is
/// inside it and not beside it. A window alone widens to the span.
#[test]
fn a_fault_beside_a_light_end_is_the_whole_spans_why() {
    use crate::curve_face::{CrossWhy, Pose, Undecided};
    use crate::curve_pair::MeetFault;
    let c = curve(winding(BOTH, WEIGHTS[3], false, &Placed::HOME));
    let why = |fault| CrossWhy::Method {
        door: crate::curve_face::Door::SplineComposite,
        fault,
    };
    let unread = why(MeetFault::Unsettled(crate::roots::Unsettled::Tangency));
    let fault = why(MeetFault::Desync);
    let span = Span::new(&c, (0.0, 1.0));
    let near = crate::curve_face::widened(&span, (0.4, 0.5), band(1e-9));
    assert_eq!(near, (0.0, 1.0));
    let crossing = curve(winding(
        [0.0, 1.0, 1.0, 1.0, 0.0],
        WEIGHTS[0],
        false,
        &Placed::HOME,
    ));
    let read = cross(&Span::new(&crossing, (0.0, 1.0)), &ground(), band(1e-9)).unwrap();
    for whys in [[unread, fault], [fault, unread]] {
        let windows = [(0.0, 0.1), (0.9, 1.0)].into_iter().zip(whys);
        let windows = windows.map(|(window, why)| Undecided { window, why });
        let (refusal, sources) = crate::curve_face::cross::finish_tracked(
            &span,
            Pose::Apart,
            read.meetings.iter().map(|&m| (m, 0.5)).collect(),
            windows.collect(),
            band(1e-9),
        )
        .unwrap_err();
        let refusal = refusal.rests();
        let [ref whole] = refusal.windows[..] else {
            panic!("one window: {refusal:?}")
        };
        assert_eq!(whole.window, (0.0, 1.0));
        assert!(whole.why.fault().is_some(), "{whole:?}");
        assert_eq!(sources, [None]);
        assert!(refusal.found.is_empty(), "{refusal:?}");
    }
}

/// `(−3u², t/1000, u²)`, `u = t − 0.3`, of weights one: it turns back,
/// all but stopped, where it touches the ground, at `t = 0.3` alone.
fn hairpin() -> Curve3<f64> {
    curve(bezier(vec![
        Point3::new(-0.27, 0.0, 0.09),
        Point3::new(0.63, 5e-4, -0.21),
        Point3::new(-1.47, 1e-3, 0.49),
    ]))
}

/// **No weight is needed**: a polynomial hairpin has no least speed
/// either, and its touch inside the span is a window.
#[test]
fn a_hairpins_touch_is_a_window() {
    let c = hairpin();
    assert!(
        floor(&c) < 0.0,
        "the premise: a least speed of {}",
        floor(&c)
    );
    for zero in ZEROS {
        let got = cross(&Span::new(&c, (0.0, 1.0)), &ground(), band(zero));
        assert!(
            holds_every_contact("hairpin", &c, &ground(), &got, band(zero)) > 0,
            "zero {zero:e}"
        );
        assert!(windowed(&got, 0.3), "zero {zero:e}: {got:?}");
    }
}

/// **A closed cubic's edge reaches it with a loop that certifies**: the
/// loop's least speed is positive, so certification meters the edge's
/// span, and the clamped view that the edge is read on has none. The
/// view's touch inside the edge is a window.
#[test]
fn a_certified_loops_view_keeps_its_touch() {
    let through = [
        (0.95, 0.1),
        (0.35, 0.05),
        (-1.3, 0.0),
        (0.0, -0.1),
        (0.55, -0.1),
    ];
    let through = through.map(|(x, y)| Point3::new(x, y, 0.0));
    let lap = geom::PeriodicNurbs3::interpolate(&through).unwrap();
    let span = (0.15, 0.65);
    let of_loop = lap.speed_lower_bound().get();
    let c = curve(lap.clamped_view(span).unwrap());
    assert!(
        of_loop > 1e-3 && floor(&c) < 0.0,
        "loop {of_loop}, view {}",
        floor(&c)
    );
    // The view's one leftmost point, its lowest in `x`, by thirds.
    let (mut lo, mut hi) = span;
    for _ in 0..100 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if c.eval(a).x < c.eval(b).x {
            hi = b
        } else {
            lo = a
        }
    }
    let t = (lo + hi) / 2.0;
    let wall = Surface::Plane {
        frame: geom::Frame::new(c.eval(t), Vec3::unit_x(), Vec3::unit_y()),
    };
    for zero in ZEROS {
        let got = cross(&Span::new(&c, span), &wall, band(zero));
        assert!(windowed(&got, t), "zero {zero:e}: {got:?}");
    }
}

/// **A light end that crosses is still a meeting at the end**, with no
/// window: the least speed refuses nothing the walk settled.
#[test]
fn a_light_end_crossing_the_plane_is_the_ends() {
    for (zero, w) in ZEROS.iter().flat_map(|&zero| WEIGHTS.map(|w| (zero, w))) {
        let c = curve(winding([0.0, 1.0, 1.0, 1.0, 0.0], w, false, &Placed::HOME));
        let got = cross(&Span::new(&c, (0.0, 1.0)), &ground(), band(zero));
        let ends = got.as_ref().map(|read| {
            let at_end =
                |m: &&crate::curve_face::Meeting<f64>| !matches!(m.on_span, OnSpan::Inside);
            (
                read.meetings.iter().filter(at_end).count(),
                read.meetings.len(),
            )
        });
        assert!(matches!(ends, Ok((2, 2))), "zero {zero:e}, {w:?}: {got:?}");
    }
}

/// **The parameter a length spans is known only over a least speed shown
/// positive**, at `f64` and at `Interval`, where a floor whose enclosure
/// holds zero shows nothing.
#[test]
fn a_length_spans_a_parameter_only_over_a_least_speed() {
    let reach = |c: &Curve3<f64>| geom::carrier_speed::param_reach(c, 1.0);
    let steady = curve(winding(BOTH, WEIGHTS[0], false, &Placed::HOME));
    assert_eq!(reach(&steady), Some(1.0 / floor(&steady)));
    assert_eq!(
        geom::carrier_speed::param_reach(&steady, f64::INFINITY),
        None
    );
    assert_eq!(reach(&hairpin()), None);
    // Out and back along a line: the net's floor is negative or zero, and
    // a net of one point has no direction to read one along.
    let on = |x: f64| Point3::new(x, 0.0, 0.0);
    assert_eq!(reach(&curve(bezier(vec![on(0.0), on(1.0), on(0.0)]))), None);
    assert_eq!(reach(&curve(bezier(vec![on(0.0); 3]))), None);

    // The straight cubic from 0 to 1, each control point `half` wide.
    let wide = |half: f64| {
        use geom_core::Real as _;
        let point = Interval::from_f64;
        let net = bezier((0..4).map(|k| on(f64::from(k) / 3.0)).collect());
        let x = |at: f64| Interval::from_bounds(at - half, at + half);
        let control = net
            .control()
            .iter()
            .map(|p| Point3::new(x(p.x), point(0.0), point(0.0)));
        let knots = net.knot_values().fixture_at(point);
        let line = NurbsCurve3::new(knots, control.collect(), vec![point(1.0); 4]).unwrap();
        let line = Curve3::Nurbs(std::sync::Arc::new(line));
        geom::carrier_speed::param_reach(&line, point(1.0))
    };
    let reach = wide(1e-3).unwrap();
    assert!(reach.lo() <= 1.0 && 1.0 <= reach.hi(), "{reach:?}");
    assert!(
        wide(1.0).is_none(),
        "the enclosure holds a point standing still"
    );
}

/// The cubic whose coordinates are the polynomials of coefficients `x`,
/// `y` and `z`, constant first.
fn cubic(x: [f64; 4], y: [f64; 4], z: [f64; 4]) -> Curve3<f64> {
    let net = |[a, b, c, d]: [f64; 4]| {
        let third = 1.0 / 3.0;
        [a, a + third * b, a + third * (2.0 * b + c), a + b + c + d]
    };
    let (x, y, z) = (net(x), net(y), net(z));
    curve(bezier(
        (0..4).map(|k| Point3::new(x[k], y[k], z[k])).collect(),
    ))
}

/// **The price of no least speed**: a carrier that touches the ground at
/// `0.3` and crosses it at `0.8`. With a least speed the touch is a window
/// about itself and the crossing is found. With none, no parameter step is
/// known to hold the touch's meetings, so its window is the whole span,
/// and the refusal gives no meeting, the plain crossing included.
#[test]
fn a_touch_on_a_span_with_no_least_speed_refuses_the_whole_span() {
    let height = [-0.072, 0.57, -1.4, 1.0];
    let along = [0.0, 1e-3, 0.0, 0.0];
    let steady = cubic([0.0, 1.0, 0.0, 0.0], along, height);
    let stopping = cubic([-0.27, 1.8, -3.0, 0.0], along, height);
    assert!(floor(&steady) > 0.0 && floor(&stopping) < 0.0);
    for zero in ZEROS {
        let read = |c| match cross(&Span::new(c, (0.0, 1.0)), &ground(), band(zero)) {
            Err(refusal) => refusal,
            Ok(read) => panic!("zero {zero:e}: the touch is undecided: {read:?}"),
        };
        let held = read(&steady);
        assert!(
            matches!(&held.found[..], [m] if (m.place.value() - 0.8).abs() < 1e-3),
            "zero {zero:e}: {held:?}"
        );
        assert!(
            held.windows.iter().all(|w| w.window.1 < 0.8),
            "zero {zero:e}: {held:?}"
        );
        let whole = read(&stopping);
        assert!(whole.found.is_empty(), "zero {zero:e}: {whole:?}");
        assert!(
            whole.windows.iter().any(|w| w.window == (0.0, 1.0)),
            "zero {zero:e}: {whole:?}"
        );
    }
}

/// **A window is widened at the least speed**: a spline ten times slower
/// at its start than at its middle. The window at the start, widened by
/// the escalation, holds every parameter within that length of it. Red
/// where the length is taken to parameters at a greater speed.
#[test]
fn a_window_is_widened_at_the_least_speed() {
    let c = cubic([0.0, 0.1, 0.9, 0.0], [0.0; 4], [0.0; 4]);
    assert!(floor(&c) > 0.0);
    for zero in ZEROS {
        let b = band(zero);
        let (_, hi) = super::super::widened(&Span::new(&c, (0.0, 1.0)), (0.0, 0.0), b);
        assert!(
            c.eval(hi).x >= b.escalate(),
            "zero {zero:e}: widened to {hi:e}, {:e} along",
            c.eval(hi).x
        );
    }
}
