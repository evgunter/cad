//! [`super::route`] on every kind pair, and [`super::boundary`] on a
//! quarter disc's boundary (two lines and a quarter arc in `z = 0`): a
//! shared run, a run longer than its boundary edge, a crossing, an end
//! on the rim, a far span, and a vertex in the band's gap.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use geom::{Curve3, CurveKind, SurfaceKind};
use geom_core::{Band, Point3, Vec3};

use super::{Boundary, BoundaryRefusal, Door, OnBoundary, boundary, route};
use crate::curve_pair::{Hit, Span};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn line(origin: [f64; 3], dir: [f64; 3]) -> Curve3<f64> {
    let [x, y, z] = dir;
    Curve3::line(
        Point3::new(origin[0], origin[1], origin[2]),
        geom_core::UnitVec3::squared(Vec3::new(x, y, z)),
    )
}

/// The unit circle about the origin in `z = 0`, wound about `axis`.
fn unit_circle(axis: Vec3<f64>) -> Curve3<f64> {
    Curve3::circle(
        Point3::origin(),
        axis,
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    )
}

/// The quarter disc's boundary carriers, in walk order: the `x` axis
/// from the origin, the arc to `(0, 1)`, and the `y` axis back.
fn rim() -> [Curve3<f64>; 3] {
    [
        line([0.0; 3], [1.0, 0.0, 0.0]),
        unit_circle(Vec3::unit_z()),
        line([0.0, 1.0, 0.0], [0.0, -1.0, 0.0]),
    ]
}

/// [`boundary`] of `span` against [`rim`].
fn read(carrier: &Curve3<f64>, params: (f64, f64)) -> Result<Boundary<f64>, BoundaryRefusal> {
    let rim = rim();
    let spans = [(0.0, 1.0), (0.0, FRAC_PI_2), (0.0, 1.0)];
    let edges: Vec<_> = rim
        .iter()
        .zip(spans)
        .map(|(c, (t0, t1))| (c.eval(t0), Span::new(c, (t0, t1))))
        .collect();
    boundary(&Span::new(carrier, params), &edges, &[], band())
}

/// **Every kind pair has a door**, and the ones not built say so. The
/// table is the claim: a door moved or built changes a row here.
#[test]
fn every_kind_pair_routes_to_its_door() {
    use CurveKind::{Circle, Ellipse, Line, Nurbs, Spiric};
    use SurfaceKind::{Approx, Cone, Cylinder, Plane, Sphere, Spindle, Torus};
    let curves = [Line, Circle, Ellipse, Spiric, Nurbs];
    let surfaces = SurfaceKind::ALL;
    for c in curves {
        for s in surfaces {
            let want = match (c, s) {
                (_, Spindle) => (Door::Sheet, false),
                (Spiric, SurfaceKind::Nurbs | Approx) => (Door::SplineFace, false),
                (_, SurfaceKind::Nurbs | Approx) => (Door::SplineFace, true),
                (Spiric, Plane) => (Door::SpiricPlane, true),
                (Spiric, _) => (Door::Spiric, false),
                (Nurbs, _) => (Door::SplineComposite, true),
                (_, Plane) => (Door::PlaneCrossing, true),
                (Line, _) => (Door::LineRoots, true),
                (_, Torus) => (Door::ConicTorus, true),
                (_, Cylinder | Cone | Sphere) => (Door::ConicQuadric, true),
            };
            let got = route(c, s);
            assert_eq!((got.door, got.implemented), want, "{c:?} × {s:?}: {got:?}");
            assert!(!got.note.is_empty(), "{c:?} × {s:?} names its door");
        }
    }
}

/// **A span along a boundary edge is a shared run**, in either sense,
/// decided by the curve-pair reading alone.
#[test]
fn an_arc_on_the_rim_lies_along_it() {
    let along = read(&unit_circle(Vec3::unit_z()), (0.0, FRAC_PI_2));
    assert!(
        matches!(along, Ok(Boundary::Along { edge: 1 })),
        "same sense: {along:?}"
    );
    let reversed = read(&unit_circle(-Vec3::unit_z()), (-FRAC_PI_2, 0.0));
    assert!(
        matches!(reversed, Ok(Boundary::Along { edge: 1 })),
        "reversed: {reversed:?}"
    );
}

/// **The rest of the rim's circle is no run along the rim**: it shares
/// the arc's two ends and nothing between them.
#[test]
fn the_rest_of_the_rims_circle_does_not_lie_along_it() {
    let rest = read(&unit_circle(Vec3::unit_z()), (FRAC_PI_2, 2.0 * PI));
    assert!(matches!(rest, Ok(Boundary::Clear)), "{rest:?}");
}

/// **A run that ends inside the span meets the boundary at that end**,
/// the vertex where the boundary leaves the span's carrier.
#[test]
fn a_run_shorter_than_the_span_meets_at_its_vertex() {
    match read(&unit_circle(Vec3::unit_z()), (0.0, PI)).unwrap() {
        Boundary::Meets { t, point, at } => {
            assert!(
                matches!(at, OnBoundary::Vertex(2)),
                "the vertex is the third edge's start, which splits no boundary edge: {at:?}"
            );
            assert!((t - FRAC_PI_2).abs() < 1e-12, "at the corner: {t}");
            assert!((point - Point3::new(0.0, 1.0, 0.0)).norm() < 1e-12);
        }
        other => panic!("a run ending inside the span: {other:?}"),
    }
}

/// **A span crossing a boundary edge meets it there.**
#[test]
fn a_line_across_the_rim_meets_it() {
    let x = 0.75_f64.sqrt();
    match read(&line([0.5, 0.5, 0.0], [1.0, 0.0, 0.0]), (0.0, 1.5)).unwrap() {
        Boundary::Meets { t, at, .. } => {
            let OnBoundary::Edge(1, on_edge) = at else {
                panic!("the arc: {at:?}")
            };
            assert!((t - (x - 0.5)).abs() < 1e-12, "at the arc: {t}");
            // `(√0.75, 0.5)` is the arc's azimuth π/6: the meeting names
            // where on the boundary edge it put the point.
            let Hit::On { t: s, .. } = on_edge else {
                panic!("a meeting inside the arc holds its parameter there: {on_edge:?}")
            };
            assert!((s - PI / 6.0).abs() < 1e-12, "on the arc: {s}");
        }
        other => panic!("a line across the arc: {other:?}"),
    }
}

/// **A lone vertex is boundary too**: a span through one meets the
/// boundary there, and one past it is clear.
#[test]
fn a_span_through_a_lone_vertex_meets_it() {
    let rim = rim();
    let edges: Vec<_> = rim
        .iter()
        .zip([(0.0, 1.0), (0.0, FRAC_PI_2), (0.0, 1.0)])
        .map(|(c, (t0, t1))| (c.eval(t0), Span::new(c, (t0, t1))))
        .collect();
    let lone = [Point3::new(0.25, 0.5, 0.0)];
    let across = line([0.0, 0.5, 0.0], [1.0, 0.0, 0.0]);
    match boundary(&Span::new(&across, (0.1, 0.5)), &edges, &lone, band()) {
        Ok(Boundary::Meets {
            t,
            at: OnBoundary::Lone(0),
            ..
        }) => assert!((t - 0.25).abs() < 1e-12, "at the lone vertex: {t}"),
        other => panic!("a span through a lone vertex: {other:?}"),
    }
    let past = line([0.0, 0.25, 0.0], [1.0, 0.0, 0.0]);
    let got = boundary(&Span::new(&past, (0.1, 0.5)), &edges, &lone, band());
    assert!(
        matches!(got, Ok(Boundary::Clear)),
        "a span past it: {got:?}"
    );
}

/// **An end on the rim is no meeting inside the span**: the boundary
/// leaves the span's interior to the interior door, as it does a span
/// that comes nowhere near.
#[test]
fn an_end_on_the_rim_and_a_far_span_are_clear() {
    let rising = line([0.6, 0.8, 0.0], [0.0, 0.0, 1.0]);
    let end = read(&rising, (0.0, 1.0));
    assert!(
        matches!(end, Ok(Boundary::Clear)),
        "end on the rim: {end:?}"
    );
    let far = line([5.0, 5.0, 1.0], [1.0, 0.0, 0.0]);
    let far = read(&far, (0.0, 1.0));
    assert!(matches!(far, Ok(Boundary::Clear)), "far: {far:?}");
}

/// **A boundary vertex in the band's gap escalates, and never prunes**:
/// a line through the corner `(0, 1)` but for three zero bands, outside
/// the disc either way. The meeting reading of the edge arriving there
/// reads its end in the gap of the line first (`geom::CarrierRead::Gap`), a
/// decision of the meeting.
#[test]
fn a_corner_in_the_gap_escalates() {
    let off = 3.0 * ZERO * FRAC_1_SQRT_2;
    let grazing = line([-off, 1.0 + off, 0.0], [1.0, 1.0, 0.0]);
    match read(&grazing, (-1.0, 1.0)) {
        Err(BoundaryRefusal::Met(crate::curve_pair::MeetKind::Escalated(diag))) => {
            assert_eq!(diag.predicate, Some(geom::CarrierRead::Gap.key()));
        }
        other => panic!("a corner in the gap: {other:?}"),
    }
}

/// **The located pass locates what [`read`] refuses**: the line grazing
/// the corner `(0, 1)` leaves each member it cannot read undecided over
/// a window of the span that holds the corner's foot, the vertex's
/// within the escalation of it; and [`super::read`] refuses with the
/// first of them. Red where a window misses the foot (a meeting outside
/// it would be lost) or the vertex's spans the whole line.
#[test]
fn a_corner_in_the_gap_is_undecided_over_a_window_holding_it() {
    let off = 3.0 * ZERO * FRAC_1_SQRT_2;
    let grazing = line([-off, 1.0 + off, 0.0], [1.0, 1.0, 0.0]);
    let rim = rim();
    let edges: Vec<_> = rim
        .iter()
        .zip([(0.0, 1.0), (0.0, FRAC_PI_2), (0.0, 1.0)])
        .map(|(c, (t0, t1))| (c.eval(t0), Span::new(c, (t0, t1))))
        .collect();
    let span = Span::new(&grazing, (-1.0, 1.0));
    let located = super::located(&span, &edges, &[], band());
    let geom::Nearest::At(foot) = grazing.nearest(Point3::new(0.0, 1.0, 0.0), 0.0) else {
        unreachable!("a line's foot is its projection")
    };
    assert!(!located.undecided.is_empty(), "the corner is refused");
    for u in &located.undecided {
        let (lo, hi) = u.window;
        assert!(
            -1.0 <= lo && lo <= foot && foot <= hi && hi <= 1.0,
            "{u:?} holds the corner's foot {foot}"
        );
    }
    let corner = located
        .undecided
        .iter()
        .map(|u| u.window.1 - u.window.0)
        .fold(f64::INFINITY, f64::min);
    assert!(
        corner <= 2.0 * band().escalate() + 1e-15,
        "the narrowest window is the vertex's: {corner}"
    );
    match super::read(&span, &edges, &[], band()) {
        Err(BoundaryRefusal::Met(crate::curve_pair::MeetKind::Escalated(diag))) => {
            assert!(matches!(
                located.undecided[0].why,
                BoundaryRefusal::Met(crate::curve_pair::MeetKind::Escalated(first))
                    if first.predicate == diag.predicate
            ));
        }
        other => panic!("read refuses with the first: {other:?}"),
    }
}

/// **A boundary vertex within the band of a thin ellipse meets it.** An
/// ellipse of semi-axes `a/b` from 100 to 999 (inside the session box),
/// and a boundary edge
/// starting half the band's zero off it along its in-plane normal, at
/// three parameters across the span, and leaving along that normal: the
/// pass reads a meeting there, at the vertex's own parameter. Both of its
/// readings find it (the vertex reading, and the meeting reading's end
/// candidate), each at the point's foot on the ellipse; an angle read as
/// the point's unit-coordinate image (`param_near`) would put it about
/// `(1 + a/b)` times further off, which the band decides off.
#[test]
fn a_vertex_in_the_band_of_a_thin_ellipse_is_on_it() {
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    let z = band.zero();
    for ratio in [100.0, 999.0] {
        let thin = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.2, -0.1, 0.4), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(ratio),
            geom_core::Size::fixture(1.0),
        ));
        let swept = Span::new(&thin, (0.5, 2.5));
        for t in [0.9, 1.3, 2.1] {
            let (p, d) = thin.ders1(t);
            let normal = Vec3::unit_z().cross(d).normalize();
            let vertex = p + normal * (0.5 * z);
            let leaving = Curve3::Line(geom::Line {
                origin: vertex,
                dir: geom::stated_direction(normal),
            });
            let edges = [(vertex, Span::new(&leaving, (0.0, 1.0)))];
            match boundary(&swept, &edges, &[], band) {
                Ok(Boundary::Meets {
                    t: at,
                    at: OnBoundary::Vertex(0) | OnBoundary::Edge(0, _),
                    ..
                }) => {
                    assert!((at - t).abs() < 1e-6, "{ratio} at {t}: {at}");
                }
                other => panic!("{ratio} at {t}: {other:?}"),
            }
        }
    }
}

/// **A thin ellipse past the session box reads a vertex in its band
/// conservatively**: the row above's ellipse at `a/b = 1000` reaches
/// 1000.2 m from the origin, so its foot, on the pass's band-only path,
/// is posed against the box standing in for the run's rounding reach
/// `R`, and shallow (`geom::one_foot`): its reach is about twice the
/// escalation, and the vertex half a zero off is read as the straddle of
/// gap and reach, not met. Posed against `R` it is steep and met; `R` is
/// owed to this path
/// (`work/scalar/the-run-s-rounding-reach-reaches-the-band-only-foot-readers.md`).
#[test]
fn a_vertex_in_the_band_of_a_thin_ellipse_past_the_box_is_read_conservatively() {
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    let z = band.zero();
    let thin = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.2, -0.1, 0.4), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(1e3),
        geom_core::Size::fixture(1.0),
    ));
    let swept = Span::new(&thin, (0.5, 2.5));
    let (p, d) = thin.ders1(1.3);
    let normal = Vec3::unit_z().cross(d).normalize();
    let vertex = p + normal * (0.5 * z);
    let leaving = Curve3::Line(geom::Line {
        origin: vertex,
        dir: geom::stated_direction(normal),
    });
    let edges = [(vertex, Span::new(&leaving, (0.0, 1.0)))];
    let read = boundary(&swept, &edges, &[], band);
    assert!(
        !matches!(read, Ok(Boundary::Meets { .. })),
        "past the box, the band-only pass does not meet it: {read:?}"
    );
}

/// Review r2: zero-length-overlap poses are not runs.
mod review_r2 {
    use super::*;

    fn ellipse(axis: Vec3<f64>) -> Curve3<f64> {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), axis, Vec3::unit_x()),
            geom_core::Size::fixture(3.0),
            geom_core::Size::fixture(1.0),
        ))
    }

    /// An elliptic arc's boundary: the arc, then its chord back.
    fn read_ellipse(
        carrier: &Curve3<f64>,
        params: (f64, f64),
        endless: bool,
    ) -> Result<Boundary<f64>, BoundaryRefusal> {
        let e = ellipse(Vec3::unit_z());
        let (a, b) = (e.eval(0.3), e.eval(2.0));
        let chord = line([b.x, b.y, b.z], [a.x - b.x, a.y - b.y, 0.0]);
        let edges = [
            (a, Span::new(&e, (0.3, 2.0))),
            (b, Span::new(&chord, (0.0, (a - b).norm()))),
        ];
        let mut s = Span::new(carrier, params);
        if endless {
            s = s.endless();
        }
        boundary(&s, &edges, &[], band())
    }

    #[test]
    fn the_rest_of_an_ellipse_is_not_along_its_arc() {
        for axis in [Vec3::unit_z(), -Vec3::unit_z()] {
            let e = ellipse(axis);
            // The complement of (0.3, 2.0) on the same point set.
            let params = if axis.z > 0.0 {
                (2.0, 0.3 + 2.0 * PI)
            } else {
                (-0.3, 2.0 * PI - 2.0)
            };
            let got = read_ellipse(&e, params, false);
            assert!(matches!(got, Ok(Boundary::Clear)), "{axis:?}: {got:?}");
        }
    }

    #[test]
    fn an_elliptic_arc_on_its_own_rim_is_along() {
        let got = read_ellipse(&ellipse(Vec3::unit_z()), (0.3, 2.0), false);
        assert!(matches!(got, Ok(Boundary::Along { edge: 0 })), "{got:?}");
        let got = read_ellipse(&ellipse(Vec3::unit_z()), (0.5, 1.5), false);
        assert!(matches!(got, Ok(Boundary::Along { edge: 0 })), "{got:?}");
    }

    /// The whole ellipse, closed at 2.0 (a vertex of the rim): meets at
    /// the other rim vertex.
    #[test]
    fn a_closed_ellipse_through_the_rim_meets_at_its_far_vertex() {
        let got = read_ellipse(&ellipse(Vec3::unit_z()), (2.0, 2.0 + 2.0 * PI), false);
        assert!(
            matches!(
                got,
                Ok(Boundary::Meets {
                    at: OnBoundary::Vertex(0) | OnBoundary::Edge(0, _),
                    ..
                })
            ),
            "{got:?}"
        );
        let got = read_ellipse(&ellipse(Vec3::unit_z()), (2.0, 2.0 + 2.0 * PI), true);
        assert!(
            matches!(got, Ok(Boundary::Meets { .. })),
            "endless: {got:?}"
        );
    }

    /// Collinear segments touching end to end share no run.
    #[test]
    fn collinear_segments_touching_end_to_end_are_clear() {
        let got = read(&line([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), (0.0, 1.0));
        assert!(matches!(got, Ok(Boundary::Clear)), "{got:?}");
        let got = read(&line([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), (0.0, 1.0));
        assert!(matches!(got, Ok(Boundary::Clear)), "{got:?}");
    }

    /// The rim's own circle as an endless span: it is the arc's carrier
    /// and passes the rim's two arc vertices inside itself.
    #[test]
    fn an_endless_circle_meets_the_rim_at_a_vertex() {
        let c = unit_circle(Vec3::unit_z());
        let got = read(&c, (0.0, 2.0 * PI));
        assert!(matches!(got, Ok(Boundary::Meets { .. })), "closed: {got:?}");
        let rim = rim();
        let spans = [(0.0, 1.0), (0.0, FRAC_PI_2), (0.0, 1.0)];
        let edges: Vec<_> = rim
            .iter()
            .zip(spans)
            .map(|(c, (t0, t1))| (c.eval(t0), Span::new(c, (t0, t1))))
            .collect();
        let got = boundary(
            &Span::new(&c, (0.0, 2.0 * PI)).endless(),
            &edges,
            &[],
            band(),
        );
        assert!(
            matches!(got, Ok(Boundary::Meets { .. })),
            "endless: {got:?}"
        );
    }

    /// A line lying on the x axis rim edge but running past both ends
    /// meets at the corner it passes inside itself.
    #[test]
    fn a_line_longer_than_its_rim_edge_meets_at_the_far_corner() {
        let got = read(&line([-0.5, 0.0, 0.0], [1.0, 0.0, 0.0]), (0.0, 2.0));
        assert!(matches!(got, Ok(Boundary::Meets { .. })), "{got:?}");
    }

    /// A circle-as-ellipse (equal semi-axes) arc on the rim's arc.
    #[test]
    fn a_round_ellipse_on_the_rim_arc() {
        let round = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(1.0),
        ));
        let along = read(&round, (0.2, 1.2));
        let rest = read(&round, (FRAC_PI_2, 2.0 * PI));
        eprintln!("round along {along:?}; rest {rest:?}");
        assert!(!matches!(rest, Ok(Boundary::Along { .. })), "{rest:?}");
    }
}

/// **A vertex between two boundary edges the span runs along is found
/// by the vertex reading alone.** The boundary's rim is two arcs of one
/// circle, `[0, ½]` and `[½, π/2]`, and the span is the whole of
/// `[0, π/2]`: each arc shares a run with it, and the meeting reading
/// gives a shared pose no point, so only the second arc's start vertex,
/// read on the span, puts the joint at `t = ½`. Read `Along` without it,
/// and the joint vertex of the face's body is never recorded on the
/// span.
#[test]
fn a_joint_between_two_runs_meets_the_span() {
    let circle = unit_circle(Vec3::unit_z());
    let [x_axis, _, y_axis] = rim();
    let edges = [
        (x_axis.eval(0.0), Span::new(&x_axis, (0.0, 1.0))),
        (circle.eval(0.0), Span::new(&circle, (0.0, 0.5))),
        (circle.eval(0.5), Span::new(&circle, (0.5, FRAC_PI_2))),
        (y_axis.eval(0.0), Span::new(&y_axis, (0.0, 1.0))),
    ];
    match boundary(&Span::new(&circle, (0.0, FRAC_PI_2)), &edges, &[], band()) {
        Ok(Boundary::Meets {
            t,
            at: OnBoundary::Vertex(2) | OnBoundary::Edge(2, _),
            ..
        }) => {
            assert!((t - 0.5).abs() < 1e-12, "at the joint: {t}");
        }
        other => panic!("two runs and their joint: {other:?}"),
    }
}

/// **Every K name decided in `curve_face.rs` or under `curve_face/`
/// carries a listed prefix, and every listed prefix is decided there**
/// ([`super::TABLE_K_PREFIX`], [`super::DOOR_K_PREFIXES`]). A door renamed, or a name added under a
/// prefix the list does not hold, reds the first half; a prefix whose
/// door moved away or was renamed reds the second; a
/// `curve_face_pose_*` row decided outside `curve_face/pose.rs`, a door
/// deciding a class, reds the third. The census reader is
/// `test_utils::source::predicate_census`; a name the doors hand in from
/// a caller (`circle_roots`' rows) is an indirect site, listed here so a
/// new one reds.
#[test]
fn every_door_name_carries_a_listed_prefix() {
    use test_utils::source::{NameCarrier, predicate_census};
    let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
    let carriers = [
        NameCarrier::Call("HalfAngleRows"),
        NameCarrier::Call("QuarticRows"),
        NameCarrier::Call("SubdivisionRows"),
        NameCarrier::Const("PAST_THE_BAND"),
        NameCarrier::Const("AT_THE_END"),
        NameCarrier::Const("AT_CREASE"),
        NameCarrier::Const("ROOT_ON"),
        NameCarrier::Const("STRETCH"),
        NameCarrier::Const("PAST_THE_END"),
        NameCarrier::Const("CONE_APEX"),
        NameCarrier::Const("CONE_DEFLATED_CLEAR"),
        NameCarrier::Const("CONE_DEFLATED_DEPTH"),
        NameCarrier::Const("CONE_DEFLATED_SIDE"),
        NameCarrier::Const("CONE_ROOT_SLACK"),
        NameCarrier::Const("END_ROOT_ORDER"),
        NameCarrier::Const("END_ROOT_SPREAD"),
        NameCarrier::Const("END_ROOT_WINDOW_CLEAR"),
        NameCarrier::Const("END_ROOT_RIM_CARRIER"),
        NameCarrier::Const("OVAL_IN_BAND"),
        NameCarrier::Const("OVAL_SIDE"),
        NameCarrier::Call("spread_readings"),
        NameCarrier::Call("rounded_readings"),
        NameCarrier::Call("harmonic_roots_as"),
        NameCarrier::Call("constant_residual_as"),
        NameCarrier::Call("plane_conic_offset_as"),
        NameCarrier::Call("lane_first_as"),
        NameCarrier::Call("harmonic_constant_as"),
        NameCarrier::Call("circle_torus_shape_as"),
        NameCarrier::Call("gap_as"),
        NameCarrier::Call("apart_as"),
        NameCarrier::Const("END_REACH"),
        NameCarrier::Call("one_side_as"),
        NameCarrier::Call("side_as"),
        NameCarrier::Const("NARROW_CLEAR"),
        NameCarrier::Const("NARROW_WINDING"),
        NameCarrier::Const("WINDING"),
    ];
    let (table, doors) = (
        predicate_census(&src.join("curve_face.rs"), &carriers),
        predicate_census(&src.join("curve_face"), &carriers),
    );
    assert!(
        table.indirect.is_empty()
            && table.consts.is_empty()
            && table.unreadable.is_empty()
            && table.unwalked.is_empty(),
        "curve_face.rs holds a site the census could not read: {table:?}"
    );
    assert!(
        table
            .names
            .iter()
            .any(|n| n.starts_with(super::TABLE_K_PREFIX)),
        "the table's prefix is decided nowhere in curve_face.rs: {:?}",
        table.names
    );
    let mut census = doors;
    census.names.extend(table.names);
    assert!(
        census.unreadable.is_empty() && census.unwalked.is_empty(),
        "sites the census could not read: {:?} {:?}",
        census.unreadable,
        census.unwalked
    );
    // The sites whose name is not a literal there: the first harmonic's
    // root slack, which its door names, and the carriers' own bodies
    // (`row`; the closed forms the pose and the within-band reader each
    // decide under their own names). A new one is a name this row cannot see, so it reds until
    // it is read or listed.
    let indirect: Vec<&str> = census.indirect.iter().map(String::as_str).collect();
    assert_eq!(
        indirect,
        [
            "circle_roots.rs: harmonic_roots_as: root_slack",
            "cross.rs: decide_every: row",
            "line_patch.rs: one_side_as: name",
            "line_patch.rs: side_as: name",
            "pose.rs: circle_torus_shape_as: constant",
            "pose.rs: circle_torus_shape_as: meridian",
            "pose.rs: circle_torus_shape_as: offset",
            "pose.rs: circle_torus_shape_as: tilt",
            "pose.rs: harmonic_constant_as: coaxial",
            "pose.rs: harmonic_constant_as: constant",
            "pose.rs: harmonic_constant_as: noise_row",
            "pose.rs: harmonic_constant_as: reach_row",
            "pose.rs: lane_first_as: second_harmonic",
            "pose.rs: plane_conic_offset_as: parallel",
            "pose.rs: spiric_plane: name",
            "spline_face.rs: settle: row",
        ],
        "the census's indirect sites"
    );
    // The sites whose name is a declared const, each read out of its
    // carrier above.
    assert_eq!(
        census.consts.iter().map(String::as_str).collect::<Vec<_>>(),
        [
            "composite/walk.rs: AT_CREASE",
            "composite/walk.rs: BRACKET_BAND",
            "composite/walk.rs: PAST_THE_BAND",
            "composite/walk.rs: ROOT_ON",
            "composite/walk.rs: STRETCH",
            "conic_quadric.rs: CONE_APEX",
            "conic_quadric.rs: CONE_DEFLATED_CLEAR",
            "conic_quadric.rs: CONE_DEFLATED_DEPTH",
            "conic_quadric.rs: CONE_DEFLATED_SIDE",
            "conic_quadric.rs: CONE_ROOT_SLACK",
            "cross.rs: END_REACH",
            "end_root.rs: END_ROOT_ORDER",
            "end_root.rs: END_ROOT_RIM_CARRIER",
            "end_root.rs: END_ROOT_WINDOW_CLEAR",
            "line_patch.rs: NARROW",
            "line_patch.rs: NARROW_CLEAR",
            "line_patch.rs: NARROW_WINDING",
            "line_patch.rs: PAST_THE_BAND",
            "line_patch.rs: PAST_THE_END",
            "line_patch.rs: WINDING",
            "spiric_plane.rs: OVAL_IN_BAND",
            "spiric_plane.rs: OVAL_SIDE",
            "spline_face.rs: AT_THE_END",
            "spline_face.rs: PAST_THE_BAND",
            "spline_face.rs: PAST_THE_END",
        ],
        "the census's const sites"
    );
    let outside: Vec<&String> = census
        .names
        .iter()
        .filter(|n| !super::decided_by_curve_face(n))
        .collect();
    assert!(
        outside.is_empty(),
        "names decided in curve_face outside every listed prefix: {outside:?}"
    );
    // The registry's subdivision bundles the doors under curve_face/ walk
    // under (`crate::rows`): decided by the walk on the door's behalf.
    let walked: Vec<&str> = [crate::rows::CIRCLE_TORUS, crate::rows::ELLIPSE_TORUS]
        .iter()
        .flat_map(|rows| [rows.clear(), rows.monotone(), rows.side(), rows.width()])
        .collect();
    for (door, prefix) in super::DOOR_K_PREFIXES {
        assert!(
            census.names.iter().any(|n| n.starts_with(prefix))
                || walked.iter().any(|n| n.starts_with(prefix)),
            "{door:?}'s prefix {prefix} is decided nowhere under curve_face/"
        );
    }
    // The pose's rows are decided in the pose's module and nowhere else:
    // no door decides a class.
    let pose = predicate_census(&src.join("curve_face/pose.rs"), &carriers);
    assert!(
        pose.names.iter().any(|n| n.starts_with(POSE_PREFIX)),
        "the pose decides no {POSE_PREFIX} row: {:?}",
        pose.names
    );
    let mut stack = vec![src.join("curve_face"), src.join("curve_face.rs")];
    let mut elsewhere = Vec::new();
    while let Some(path) = stack.pop() {
        if path.is_dir() {
            stack.extend(
                std::fs::read_dir(&path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
            continue;
        }
        if path.extension().is_none_or(|e| e != "rs") || path.ends_with("curve_face/pose.rs") {
            continue;
        }
        let here = predicate_census(&path, &carriers);
        elsewhere.extend(
            here.names
                .into_iter()
                .filter(|n| n.starts_with(POSE_PREFIX))
                .map(|n| format!("{}: {n}", path.display())),
        );
    }
    assert!(
        elsewhere.is_empty(),
        "pose rows decided outside the pose: {elsewhere:?}"
    );
}

/// **Choosing how much of a span to read about a crossing leaves no record
/// at all** ([`super::Stored::part_about`], ledger row F60): a line crosses
/// `z = 0` at a sine of `3/5`, and the points asked halve toward the
/// crossing, so some of them stand in the band's gap whatever the band. No
/// verdict, escalation or mark reaches the node's frame, and no decision the
/// symbolic layer's log. The same points asked on the record leave both, an
/// undecided one among them.
///
/// Mutant: the search run under `k_stats::detached` alone, red on the
/// symbolic log.
#[test]
fn choosing_a_crossings_part_leaves_no_record() {
    use geom_core::k_stats::Bracket;
    use geom_core::sym::{revalue::record, with_session};
    use geom_core::{Real, Sym, SymBudget, Tol};
    type S = Sym<f64>;
    let band = Band::linear(Tol::witness()).unwrap();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let end = 0.3;
    let _ = with_session(budget, || {
        let carrier: Curve3<S> = Curve3::line(
            Point3::origin(),
            geom::stated_direction(Vec3::new(0.8, 0.0, 0.6)),
        )
        .fixture_at(geom_core::lift::Embed);
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::<S>::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let span = Span::new(&carrier, (S::zero(), S::from_f64(end)));
        let stored = super::Stored::solved(S::zero(), Point3::origin());

        let frame = Bracket::open();
        let (part, logged) = record(|| stored.part_about(&span, &plane, band));
        let framed = frame.finish();
        assert!(
            0.0 < part.1.value() && part.1.value() < end,
            "a point short of the span's end is the part's: {}",
            part.1.value()
        );
        assert!(
            logged.is_empty(),
            "the symbolic log holds a probe: {:?}",
            logged.iter().map(|d| d.predicate).collect::<Vec<_>>()
        );
        assert!(
            framed.verdicts.is_empty() && framed.escalations.is_empty() && framed.marks.is_empty(),
            "the node's frame holds a probe: {framed:?}"
        );

        let frame = Bracket::open();
        let ((), logged) = record(|| {
            let mut s = end;
            while s > 0.1 * band.zero() {
                let q = span.carrier().eval(S::from_f64(s));
                let _ = super::carrier_distance::off(&plane, q, band);
                s *= 0.5;
            }
        });
        assert!(
            !frame.finish().escalations.is_empty() && logged.iter().any(|d| d.sign.is_none()),
            "asked on the record, a probe is left undecided on both"
        );
    });
}

/// The pose's rows' prefix: the table's own ([`super::TABLE_K_PREFIX`]),
/// named for the module that decides them.
const POSE_PREFIX: &str = "curve_face_pose_";
