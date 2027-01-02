//! **The storing door's rows** ([`super::StoresCrossing`]): a searched
//! crossing stored at `Dual64` keeps the `f64` build's bits and carries
//! the tangent of the equation it solves, and a side of the door that is
//! not built refuses typed.
//!
//! Each row moves one datum of the surface (a plane's height, a
//! cylinder's radius, a torus's tube radius) and reads the stored
//! parameter's tangent against two oracles, neither the door's own
//! arithmetic:
//!
//! - **a closed form**: the crossing solves `g(t) = p`, `g` the carrier's
//!   height over the plane or its distance from the axis or the tube's
//!   centre circle, so `dt/dp = 1/g′(t)`, with `g′` written out here from
//!   the fixture's own numbers;
//! - **finite differences** of the `f64` build's stored parameter at
//!   `p ± δ`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Dual64, Point3, Vec3};

use super::{Candidates, OnSpan, Place, Proposal, StoreRefusal, StoresCrossing, cross};
use crate::curve_pair::Span;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// `x` at `Dual64`: the variable where it is the row's moved `datum`, a
/// constant otherwise. Each fixture's datum is a number none of its other
/// scalars holds.
fn seeded(datum: f64) -> impl Fn(f64) -> Dual64 {
    move |x| {
        if x.to_bits() == datum.to_bits() {
            Dual64::variable(x)
        } else {
            Dual64::constant(x)
        }
    }
}

/// The one crossing strictly inside `span`, as a body stores it, and
/// whether the table proposed it.
fn stored<T: crate::ScalarLanes + StoresCrossing>(
    carrier: &Curve3<T>,
    span: (T, T),
    surface: &Surface<T>,
) -> (T, bool) {
    let span = Span::new(carrier, span);
    let found = cross(&span, surface, band()).expect("the crossing reads");
    let inside: Vec<_> = found
        .meetings
        .iter()
        .filter(|m| matches!(m.on_span, OnSpan::Inside))
        .collect();
    let [m] = inside[..] else {
        panic!("one crossing inside the span: {:?}", found.meetings);
    };
    let (t, _, _) = m
        .place
        .stored(&span, surface, band())
        .expect("the door")
        .into_parts();
    (t, matches!(m.place, Place::Proposed(_)))
}

/// The row's reading: the fixture `(carrier, span, surface)` built at
/// `f64` with the datum at `p`, stored at `Dual64` with the datum the
/// variable and at `f64` on either side of it.
struct Lifted {
    /// The `Dual64` build's stored parameter.
    dual: Dual64,
    /// The `f64` build's.
    base: f64,
    /// The central difference of the `f64` build's over `p ± δ`.
    difference: f64,
}

fn lifted(p: f64, build: impl Fn(f64) -> (Curve3<f64>, (f64, f64), Surface<f64>)) -> Lifted {
    let (carrier, span, surface) = build(p);
    let (base, proposed) = stored(&carrier, span, &surface);
    assert!(proposed, "the row reads a searched door");
    let lift = seeded(p);
    let (dual, _) = stored(
        &carrier.fixture_at(geom_core::lift::Stated(&lift)),
        (lift(span.0), lift(span.1)),
        &surface.fixture_at(geom_core::lift::Stated(&lift)),
    );
    let delta = 1e-6;
    let at = |q: f64| {
        let (carrier, span, surface) = build(q);
        stored(&carrier, span, &surface).0
    };
    Lifted {
        dual,
        base,
        difference: (at(p + delta) - at(p - delta)) / (2.0 * delta),
    }
}

impl Lifted {
    /// The stored value is the base build's, bit for bit, and its tangent
    /// is `want`, the closed form, and the finite difference.
    fn check(&self, label: &str, want: f64) {
        assert_eq!(
            self.dual.value.to_bits(),
            self.base.to_bits(),
            "{label}: the dual keeps the base build's bits"
        );
        assert!(
            (self.dual.deriv - want).abs() <= 1e-9 * want.abs(),
            "{label}: the stored tangent {} against the closed form {want}",
            self.dual.deriv
        );
        assert!(
            (self.dual.deriv - self.difference).abs() <= 1e-6 * want.abs(),
            "{label}: the stored tangent {} against the finite difference {}",
            self.dual.deriv,
            self.difference
        );
        assert!(
            want.abs() > 0.1,
            "{label}: the row moves its crossing: {want}"
        );
    }
}

/// The cubic Bézier `(t, 0.3t², z(t))`, `z` on the heights `Z`: its
/// control points are `(k/3, …)`, so `x = t`.
const Z: [f64; 4] = [-0.7, 0.4, -0.1, 1.1];

fn cubic() -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    // `y = 0.3t²` as a cubic: heights `0, 0, 0.1, 0.3`.
    let y = [0.0, 0.0, 0.1, 0.3];
    let control = (0..4)
        .map(|k| Point3::new(f64::from(k as u8) / 3.0, y[k], Z[k]))
        .collect();
    NurbsCurve3::new(kv, control, vec![1.0; 4]).unwrap()
}

/// The cubic's point and derivative at `t`, from its Bernstein form.
fn cubic_at(t: f64) -> (Point3<f64>, Vec3<f64>) {
    let s = 1.0 - t;
    let z = Z[0] * s * s * s + 3.0 * Z[1] * s * s * t + 3.0 * Z[2] * s * t * t + Z[3] * t * t * t;
    let dz = 3.0 * ((Z[1] - Z[0]) * s * s + 2.0 * (Z[2] - Z[1]) * s * t + (Z[3] - Z[2]) * t * t);
    (Point3::new(t, 0.3 * t * t, z), Vec3::new(1.0, 0.6 * t, dz))
}

fn spline() -> Curve3<f64> {
    Curve3::Nurbs(std::sync::Arc::new(cubic()))
}

/// **A spline edge across a plane whose height is the variable.** The
/// plane passes through `o = (0.1, −0.2, h)` with a leaning normal `n`:
/// the crossing solves `(C(t) − o)·n = 0`, whose `h`-derivative is
/// `−n_z`, so `dt/dh = n_z/(C′(t)·n)`.
#[test]
fn a_spline_crossing_of_a_rising_plane_is_stored_with_its_own_tangent() {
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let h = 0.537_109_375;
    let o = |h: f64| Point3::new(0.1, -0.2, h);
    let read = lifted(h, |h| {
        (
            spline(),
            (0.5, 1.0),
            Surface::Plane {
                frame: geom::Frame::new(o(h), n, n.cross(Vec3::unit_x()).normalize()),
            },
        )
    });
    let (point, tangent) = cubic_at(read.base);
    assert!(
        (point - o(h)).dot(n).abs() < 1e-9,
        "the oracle's crossing is on the plane"
    );
    read.check("a spline across a plane", n.z / tangent.dot(n));
}

/// The distance of `q` from the `z` axis through `o`, and its gradient.
fn from_axis(q: Point3<f64>, o: Point3<f64>) -> (f64, Vec3<f64>) {
    let w = Vec3::new(q.x - o.x, q.y - o.y, 0.0);
    (w.norm(), w / w.norm())
}

/// **A spline edge leaving a cylinder whose radius is the variable**:
/// the crossing solves `ρ(C(t)) = r`, so `dt/dr = 1/(∇ρ·C′(t))`.
#[test]
fn a_spline_crossing_of_a_growing_cylinder_is_stored_with_its_own_tangent() {
    let o = Point3::new(0.1, -0.2, 0.0);
    let r = 0.661_132_812_5;
    let read = lifted(r, |r| {
        (
            spline(),
            (0.0, 1.0),
            Surface::Cylinder {
                frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            },
        )
    });
    let (point, tangent) = cubic_at(read.base);
    let (rho, grad) = from_axis(point, o);
    assert!(
        (rho - r).abs() < 1e-9,
        "the oracle's crossing is on the wall"
    );
    read.check("a spline across a cylinder", 1.0 / grad.dot(tangent));
}

/// A point of a curve and its derivative there.
type Jet = (Point3<f64>, Vec3<f64>);

/// A circle of radius `1.3` about `c`, in the plane spanned by `u` and
/// `v`, leaning out of every plane the fixtures' axes name.
fn leaning_circle() -> (Curve3<f64>, impl Fn(f64) -> Jet) {
    let c = Point3::new(0.4, 0.1, 0.2);
    let axis = Vec3::new(0.3, -0.5, 1.0);
    let axis = axis / axis.norm();
    let u = axis.cross(Vec3::unit_y()).normalize();
    let v = axis.cross(u);
    let radius = 1.3;
    (
        Curve3::circle(c, axis, geom_core::Size::fixture(radius), u),
        move |theta: f64| {
            let (s, co) = theta.sin_cos();
            (c + (u * co + v * s) * radius, (v * co - u * s) * radius)
        },
    )
}

/// **A circle across a cylinder on the general lane, the radius the
/// variable.** The circle's plane is square to nothing of the
/// cylinder's, so its residual carries a second harmonic and its roots
/// are bisected: `dθ/dr = 1/(∇ρ·P′(θ))`. The row
/// `a-bisected-conic-crossing-is-stored-at-a-dual-with-its-brackets-tangent`
/// names this reading: a bracket's tangent here is zero.
#[test]
fn a_circles_bisected_crossing_of_a_cylinder_is_stored_with_its_own_tangent() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let r = 0.912_109_375;
    let (circle, at) = leaning_circle();
    let read = lifted(r, |r| {
        (
            circle.clone(),
            (0.3, 2.0),
            Surface::Cylinder {
                frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            },
        )
    });
    let (point, tangent) = at(read.base);
    let (rho, grad) = from_axis(point, o);
    assert!(
        (rho - r).abs() < 1e-9,
        "the oracle's crossing is on the wall"
    );
    read.check("a circle across a cylinder", 1.0 / grad.dot(tangent));
}

/// **A conic's touch of a round wall is stored with the tangent of the point
/// where its distance turns**, its centre the variable, moved across the wall's
/// radius there: a circle and an ellipse with a vertex on the wall, from inside.
/// With `θ` from that vertex and `p` from the axis the distance turns where
/// `−aθ(c + a) + b·p + b²θ = 0`, so `dθ/dp = b/(a(c + a) − b²)`.
#[test]
fn a_conics_touch_of_a_wall_is_stored_with_its_own_tangent() {
    let along = 0.25_f64;
    for (a, b) in [(0.4, 0.4), (0.4, 0.3)] {
        let read = lifted(along, |p| {
            let centre = Point3::new(0.6, p, 0.0);
            let frame = geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
            let (long, short) = (geom_core::Size::fixture(a), geom_core::Size::fixture(b));
            let conic = if a.to_bits() == b.to_bits() {
                Curve3::Circle(geom::Circle::new(frame, long))
            } else {
                Curve3::Ellipse(geom::Ellipse::new(frame, long, short))
            };
            // The axis is level with the centre, by a number that is not the datum.
            let axis = Point3::new(0.0, along.next_up(), 0.0);
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(axis, Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            };
            (conic, (-0.5, 0.7), wall)
        });
        read.check("a touch of a wall", b / (a - b * b));
    }
}

/// **A circle across a torus, the tube's radius the variable.** The
/// crossing solves `d(P(θ)) = r`, `d` the distance from the tube's centre
/// circle (radius `R` about `z` through the origin):
/// `d = √((ρ − R)² + z²)`, `∇d = ((ρ − R)·ρ̂ + z·ẑ)/d`.
#[test]
fn a_circles_crossing_of_a_torus_is_stored_with_its_own_tangent() {
    let (major, r) = (1.5, 0.438_476_562_5);
    let (circle, at) = leaning_circle();
    let tube = |theta: f64| {
        let (point, _) = at(theta);
        let (rho, _) = from_axis(point, Point3::origin());
        ((rho - major).powi(2) + point.z * point.z).sqrt()
    };
    // The oracle's first crossing of the tube round the circle, on a
    // one-degree grid, and a span about it that holds no other.
    let step = core::f64::consts::PI / 180.0;
    let k = (0..360)
        .find(|&k| {
            let (a, b) = (f64::from(k) * step, f64::from(k + 1) * step);
            (tube(a) - r) * (tube(b) - r) < 0.0
        })
        .expect("the circle crosses the tube");
    let span = (f64::from(k - 8) * step, f64::from(k + 9) * step);
    assert_eq!(
        (k - 8..k + 9)
            .filter(|&j| {
                let (a, b) = (f64::from(j) * step, f64::from(j + 1) * step);
                (tube(a) - r) * (tube(b) - r) < 0.0
            })
            .count(),
        1,
        "the span holds the one crossing"
    );
    let read = lifted(r, |r| {
        (
            circle.clone(),
            span,
            Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(major, r, geom_core::Tol::witness()),
            },
        )
    });
    let (point, tangent) = at(read.base);
    let (rho, radial) = from_axis(point, Point3::origin());
    let d = ((rho - major).powi(2) + point.z * point.z).sqrt();
    assert!((d - r).abs() < 1e-9, "the oracle's crossing is on the tube");
    let grad = (radial * (rho - major) + Vec3::unit_z() * point.z) / d;
    read.check("a circle across a torus", 1.0 / grad.dot(tangent));
}

/// **A line's crossing of a spline chart is not stored at a dual**: that
/// side of the door is not built, and it says so by type, naming the door
/// and the scalar. The `f64` side admits the same crossing.
#[test]
fn a_lines_crossing_of_a_spline_chart_at_a_dual_refuses_as_not_built() {
    use geom_core::spline::KnotVector as Knots;
    let knots = || Knots::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    // A biquadratic bump over `[0, 1]²`, off every symmetry.
    let heights = [[0.0, 0.2, 0.1], [0.3, 0.6, 0.2], [0.1, 0.4, 0.0]];
    // Row-major, `u` the outer index.
    let control: Vec<Point3<f64>> = (0..3)
        .flat_map(|i| {
            (0..3).map(move |j| {
                Point3::new(
                    0.5 * f64::from(i as u8),
                    0.5 * f64::from(j as u8) + 0.05 * f64::from(i as u8),
                    heights[i][j],
                )
            })
        })
        .collect();
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap();
    let surface = Surface::Nurbs(std::sync::Arc::new(chart));
    let line = Curve3::line(
        Point3::new(0.37, 0.52, 1.0),
        geom::stated_direction(Vec3::new(0.1, -0.05, -1.0).normalize()),
    );
    let span = (0.0, 2.0);
    let (_, proposed) = stored(&line, span, &surface);
    assert!(proposed, "the line arm proposes its crossing");
    let lift = |x: f64| Dual64::constant(x);
    let (carrier, surface) = (
        line.fixture_at(geom_core::lift::Stated(&lift)),
        surface.fixture_at(geom_core::lift::Stated(&lift)),
    );
    let on = Span::new(&carrier, (lift(span.0), lift(span.1)));
    let found = cross(&on, &surface, band()).expect("a dual reads the base build's meetings");
    let [m] = found.meetings[..] else {
        panic!("one crossing: {:?}", found.meetings);
    };
    match m.place.stored(&on, &surface, band()) {
        Err(StoreRefusal::NotBuilt {
            door: super::Door::SplineFace,
            scalar,
        }) => assert_eq!(scalar, "dual", "the scalar is named"),
        other => panic!("the dual side of the chart door is not built: {other:?}"),
    }
}

/// **A conic or a spline span against a spline face is an unbuilt route
/// in `cross`**, over the whole span, naming its row.
#[test]
fn a_conic_or_a_spline_against_a_spline_face_is_unbuilt_in_cross() {
    use geom_core::spline::KnotVector as Knots;
    let knots = || Knots::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.1),
        Point3::new(1.0, 0.0, 0.2),
        Point3::new(1.0, 1.0, 0.0),
    ];
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 4]).unwrap();
    let surface = Surface::Nurbs(std::sync::Arc::new(chart));
    let (circle, _) = leaning_circle();
    for (label, carrier, span) in [
        ("a circle", circle, (0.0, 1.0)),
        ("a spline", spline(), (0.0, 1.0)),
    ] {
        let refusal =
            cross(&Span::new(&carrier, span), &surface, band()).expect_err("no crossing reading");
        let [w] = &refusal.windows[..] else {
            panic!("{label}: one window: {:?}", refusal.windows);
        };
        assert!(
            matches!(
                w.why,
                super::CrossWhy::Pose(super::PoseRefusal::Unbuilt(route))
                    if route == super::pose::CONIC_OR_SPLINE_ON_A_SPLINE_FACE
                        && route.note.contains("cross-answers-a-spline-arm-with-a-whole-span-window")
            ) && w.window == span,
            "{label}: {w:?}"
        );
    }
}

/// **A line's crossing of a spline chart is stored ON the chart, inside
/// the bracket its search closed on, with that bracket's length for its
/// reach.** The chart is the saddle `z = 0.6·x·y`, so the oracle is that
/// equation and not the door's foot. The walk closes on the crossing far
/// inside the band's zero, so the bracket's middle reads ON as it is: the
/// door stores it unmoved, and the reach it states is the line's length
/// over the bracket.
#[test]
fn a_lines_crossing_of_a_spline_chart_is_stored_on_the_chart_within_its_bracket() {
    use geom_core::spline::KnotVector as Knots;
    let knots = || Knots::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.6),
    ];
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 4]).unwrap();
    let surface = Surface::Nurbs(std::sync::Arc::new(chart));
    for (k, lean) in [(0.0, 0.0), (0.21, -0.13), (-0.3, 0.2), (0.25, 0.3)]
        .into_iter()
        .enumerate()
    {
        #[allow(clippy::cast_precision_loss)]
        let from = Point3::new(0.43 + 0.03 * k as f64, 0.58 - 0.05 * k as f64, -1.0);
        let line = Curve3::line(
            from,
            geom::stated_direction(Vec3::new(lean.0, lean.1, 1.0).normalize()),
        );
        let span = Span::new(&line, (0.0, 2.5));
        let found = cross(&span, &surface, band()).expect("the crossing reads");
        let [m] = found.meetings[..] else {
            panic!("{lean:?}: one crossing: {:?}", found.meetings);
        };
        let Place::Proposed(proposal) = m.place else {
            panic!("{lean:?}: the line arm proposes its crossing");
        };
        let off = |t: f64| {
            let p = line.eval(t);
            (p.z - 0.6 * p.x * p.y).abs()
        };
        let (t, _, bounded) = m
            .place
            .stored(&span, &surface, band())
            .expect("the door")
            .into_parts();
        let (lo, hi) = proposal.bracket();
        assert!(lo <= t && t <= hi, "{lean:?}: {t} within [{lo}, {hi}]");
        assert!(
            t.to_bits() == proposal.candidate().to_bits(),
            "{lean:?}: the candidate is stored as it was proposed"
        );
        assert!(off(t) <= band().zero(), "{lean:?}: stored {} off", off(t));
        let Candidates::Within(reach) = bounded else {
            panic!("{lean:?}: a searched crossing is stored with its reach: {bounded:?}");
        };
        assert!(
            hi - lo <= geom_core::test_support::metres_of(reach.along())
                && geom_core::test_support::metres_of(reach.along()) <= (hi - lo).next_up()
                && geom_core::test_support::metres_of(reach.along()) < 1e-3 * band().zero(),
            "{lean:?}: the reach is the bracket's length, far inside the zero: {} over [{lo}, {hi}]",
            geom_core::test_support::metres_of(reach.along())
        );
    }
}

/// **Two sheets within the band of each other are told apart by their
/// brackets.** A creased chart whose third segment, the plane `y = d`
/// with `d` half the band's zero, passes within the band of the line's
/// crossing of its first, the plane `z = 0`. The line leans toward the
/// third segment at a slope `s`, so it crosses that one `d/s`, ten
/// escalations, further on. At the first crossing's candidate the nearest
/// point of the chart is the third segment's. Each crossing's bracket is
/// closed on far inside the band's zero, so the two stand apart by their
/// brackets, the stored parameter is the first crossing's own candidate,
/// where it reads ON, and the two crossings stay two.
#[test]
fn a_candidate_beside_another_sheet_is_stored_within_its_own_bracket() {
    use geom_core::spline::KnotVector as Knots;
    let b = band();
    let d = 0.5 * b.zero();
    let rows = [(-1.0, 0.0), (1.0, 0.0), (d, -1.0), (d, 1.0)];
    let control: Vec<Point3<f64>> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|x| rows.iter().map(move |&(y, z)| Point3::new(x, y, z)))
        .collect();
    let chart = geom::NurbsSurface::new(
        Knots::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        Knots::clamped(vec![0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 8],
    )
    .unwrap();
    let surface = Surface::Nurbs(std::sync::Arc::new(chart));
    let s = d / (10.0 * b.escalate());
    let dir = Vec3::new(0.0, s, 1.0).normalize();
    let from = Point3::new(0.13, 0.0, 0.0) - dir * 0.5;
    let line = Curve3::line(from, geom::stated_direction(dir));
    let span = Span::new(&line, (0.0, 1.0));
    let found = cross(&span, &surface, b).expect("the crossings read");
    let [first, second] = found.meetings[..] else {
        panic!("two crossings: {:?}", found.meetings);
    };
    let (Place::Proposed(near), Place::Proposed(far)) = (first.place, second.place) else {
        panic!("the line arm proposes its crossings");
    };
    // The oracle's crossings: `z = 0` at the line's middle, and `y = d` a
    // height `d/s` further up it.
    let (at_first, at_second) = (0.5, 0.5 + (d / s) * (1.0 + s * s).sqrt());
    // The oracle is itself rounded, so it is held to the bracket within
    // a millionth of the band's zero.
    let slack = 1e-6 * b.zero();
    for (label, found, at) in [("first", near, at_first), ("second", far, at_second)] {
        let (lo, hi) = found.bracket();
        assert!(
            lo - slack <= at && at <= hi + slack,
            "the {label} crossing, {at}, in [{lo}, {hi}]"
        );
        assert!(
            hi - lo < 1e-3 * b.zero(),
            "the {label} crossing's bracket is far inside the zero: [{lo}, {hi}]"
        );
    }
    assert!(
        near.bracket().1 + b.escalate() < far.bracket().0,
        "the two brackets stand apart past the band"
    );
    let (t, p, _) = first
        .place
        .stored(&span, &surface, b)
        .expect("the door")
        .into_parts();
    let (lo, hi) = near.bracket();
    assert!(lo <= t && t <= hi, "{t} within [{lo}, {hi}]");
    // ON the chart: within the band's zero of one of its two planes here.
    let off = p.z.abs().min((p.y - d).abs());
    assert!(off <= b.zero(), "the stored point is {off:e} off the chart");
}

/// **A candidate off the chart refuses, and the door moves none.** The
/// chart is the saddle over `[0, 1]²`; the line is the vertical
/// `x = 1.2`, a fifth from the chart everywhere, so no candidate on it
/// reads ON. Each is refused as it was proposed: the check is run on the
/// search's candidate, and the door takes no step of its own toward the
/// chart.
#[test]
fn a_candidate_off_the_chart_refuses_unmoved() {
    use geom_core::spline::KnotVector as Knots;
    let knots = || Knots::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.6),
    ];
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 4]).unwrap();
    let surface = Surface::Nurbs(std::sync::Arc::new(chart));
    let line = Curve3::line(
        Point3::new(1.2, 0.5, -1.0),
        geom::stated_direction(Vec3::unit_z()),
    );
    let span = Span::new(&line, (0.0, 2.5));
    for stated in [0.3, 0.6, 0.9, 1.5] {
        let found = Proposal::stated(
            &line,
            stated,
            super::Door::SplineFace,
            super::Held::Advance(super::line_patch::Advance::stated(0.0, 2.5)),
        );
        match Place::Proposed(found).stored(&span, &surface, band()) {
            Err(StoreRefusal::Unadmitted(geom_core::solved::Unadmitted::Off {
                candidate, ..
            })) => assert!(
                candidate.to_bits() == stated.to_bits(),
                "{stated}: the candidate refused is the one proposed, not {candidate}"
            ),
            other => panic!("{stated}: a candidate a fifth off the chart refuses: {other:?}"),
        }
    }
}

/// **A spline edge whose own control height is the variable**, against a
/// fixed plane: the lift's `∂F/∂p` is read off the carrier, not only the
/// surface. The cubic's third control height `p` moves its points by
/// `3(1 − t)t²` along `z`, so with the plane `(x − o)·n = 0` the crossing
/// solves `F(t, p) = (C(t; p) − o)·n = 0` and
/// `dt/dp = −3(1 − t)t²·n_z / (C′(t)·n)`.
#[test]
fn a_spline_crossing_whose_own_control_point_moves_is_stored_with_its_own_tangent() {
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let o = Point3::new(0.1, -0.2, 0.537_109_375);
    let p = -0.109_375;
    let with = |p: f64| {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let (y, z) = ([0.0, 0.0, 0.1, 0.3], [Z[0], Z[1], p, Z[3]]);
        let control = (0..4)
            .map(|k| Point3::new(f64::from(k as u8) / 3.0, y[k], z[k]))
            .collect();
        Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(kv, control, vec![1.0; 4]).unwrap(),
        ))
    };
    let read = lifted(p, |p| {
        (
            with(p),
            (0.5, 1.0),
            Surface::Plane {
                frame: geom::Frame::new(o, n, n.cross(Vec3::unit_x()).normalize()),
            },
        )
    });
    // The cubic's point and derivative at the crossing, its third height
    // `p`.
    let t = read.base;
    let s = 1.0 - t;
    let z = [Z[0], Z[1], p, Z[3]];
    let at = Point3::new(
        t,
        0.3 * t * t,
        z[0] * s * s * s + 3.0 * z[1] * s * s * t + 3.0 * z[2] * s * t * t + z[3] * t * t * t,
    );
    let dz = 3.0 * ((z[1] - z[0]) * s * s + 2.0 * (z[2] - z[1]) * s * t + (z[3] - z[2]) * t * t);
    let tangent = Vec3::new(1.0, 0.6 * t, dz);
    assert!(
        (at - o).dot(n).abs() < 1e-9,
        "the oracle's crossing is on the plane"
    );
    read.check(
        "a spline whose own height moves",
        -3.0 * s * t * t * n.z / tangent.dot(n),
    );
}

/// **A slope that reads zero, or straddles zero, stores no tangent**:
/// it refuses typed ([`StoreRefusal::FlatSlope`]) rather than dividing by
/// it. The line `(t, 0.2, 0)` lies along the plane `z = 0`, so its
/// residual's slope is exactly zero at `Dual64`; at `Dual<Interval>`,
/// the same run as a flat spline whose control points are widened by
/// `10⁻¹¹`, below the band's zero, the base admits its candidate and its
/// rise straddles zero. Red with the slope divided by unread.
#[test]
fn a_flat_or_straddling_slope_refuses_its_lift() {
    use geom_core::{DualInterval, Interval};
    let line = Curve3::line(
        Point3::new(0.0, 0.2, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    );
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let lift = Dual64::constant;
    let (carrier, surface) = (
        line.fixture_at(geom_core::lift::Stated(&lift)),
        plane.fixture_at(geom_core::lift::Stated(&lift)),
    );
    let found = Proposal::stated_at(&carrier, lift(0.5));
    let span = Span::new(&carrier, (lift(0.0), lift(1.0)));
    let got = Place::Proposed(found).stored(&span, &surface, band());
    assert!(
        matches!(got, Err(StoreRefusal::FlatSlope(None))),
        "a slope of zero: {got:?}"
    );
    // The same run as a flat degree-one spline, its control points
    // widened; the plane lifted exactly.
    let flat = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point3::new(0.0, 0.2, 0.0), Point3::new(1.0, 0.2, 0.0)],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    let wide = |x: f64| DualInterval::constant(Interval::from_bounds(x - 1e-11, x + 1e-11));
    let exact = |x: f64| DualInterval::constant(Interval::from_bounds(x, x));
    let (carrier, surface) = (
        flat.fixture_at(geom_core::lift::Stated(&wide)),
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(exact(0.0), exact(0.0), exact(0.0)),
                Vec3::new(exact(0.0), exact(0.0), exact(1.0)),
                Vec3::new(exact(1.0), exact(0.0), exact(0.0)),
            ),
        },
    );
    let found = Proposal::stated_at(&carrier, wide(0.5));
    let span = Span::new(&carrier, (wide(0.0), wide(1.0)));
    let got = Place::Proposed(found).stored(&span, &surface, band());
    assert!(
        matches!(got, Err(StoreRefusal::FlatSlope(Some(_)))),
        "a slope straddling zero: {got:?}"
    );
}

/// **A slope is read by its sign, not held against the band in metres**:
/// a line at 45° to the plane `z = h`, as a degree-one spline whose knots
/// run over `[0, 10¹⁰]`, rises `2·10⁻¹⁰` m per parameter unit, below the
/// band's zero. Its crossing at `t = L(h + 1)/2` is stored at `Dual64`
/// with `dt/dh = L/2`, as the `f64` build stores it, against the closed
/// form and finite differences.
#[test]
fn a_slope_reparameterized_below_the_band_still_lifts() {
    let long = 1e10;
    let h = 0.137_5;
    let read = lifted(h, |h| {
        (
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(
                    KnotVector::clamped(vec![0.0, 0.0, long, long], 1).unwrap(),
                    vec![Point3::new(-1.0, 0.0, -1.0), Point3::new(1.0, 0.0, 1.0)],
                    vec![1.0; 2],
                )
                .unwrap(),
            )),
            (0.0, long),
            Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x()),
            },
        )
    });
    assert!(
        (read.base - long * (h + 1.0) / 2.0).abs() <= 1e-6 * long,
        "the f64 build stores the crossing: {}",
        read.base
    );
    read.check("a reparameterized line across a plane", long / 2.0);
}

/// **A bisected conic root is checked at `f64` before it is stored**, by
/// each part of its check. [`leaning_circle`] crosses the cylinder
/// through its point at `0.3` once between `0.25` and `0.95`. Stated with
/// that bracket, the candidate at `0.3` is admitted, and one at `0.9`,
/// inside the bracket and off the cylinder, refuses as read off it. A
/// candidate outside its bracket refuses as no candidate of the root,
/// though its point reads ON; and a bracket whose two ends read one side
/// of the wall refuses as holding no sign change, before any candidate
/// is read against it. The oracle is the
/// circle's own distance from the axis.
#[test]
fn a_bisected_conic_root_off_its_surface_refuses_at_f64() {
    let (circle, jet) = leaning_circle();
    let o = Point3::new(0.1, -0.2, 0.0);
    let (rho, _) = from_axis(jet(0.3).0, o);
    let side = |t: f64| from_axis(jet(t).0, o).0 - rho;
    assert!(side(0.9).abs() > 1e-3, "the far candidate is off the wall");
    assert!(
        side(0.25) * side(0.95) < 0.0 && side(0.5) * side(0.95) > 0.0,
        "one crossing between the bracket's ends, before the middle"
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(rho, geom_core::Tol::witness()),
    };
    let span = Span::new(&circle, (0.0, 1.0));
    let store = |t: f64, (lo, hi): (f64, f64)| {
        Place::Proposed(Proposal::stated(
            &circle,
            t,
            super::Door::ConicQuadric,
            super::Held::Bisected(crate::half_angle::Bisected::stated(lo, hi, 1.3)),
        ))
        .stored(&span, &wall, band())
    };
    let whole = (0.25, 0.95);
    assert!(
        store(0.3, whole).is_ok(),
        "on the wall: {:?}",
        store(0.3, whole)
    );
    assert!(
        matches!(
            store(0.9, whole),
            Err(StoreRefusal::Unadmitted(
                geom_core::solved::Unadmitted::Off { .. }
            ))
        ),
        "off the wall: {:?}",
        store(0.9, whole)
    );
    // A bracket that shows the sign change, closed a picometre past the
    // crossing, and a candidate ten picometres past it: on the wall, and
    // outside the bracket.
    let (near, beside) = ((0.25, 0.3 + 1e-12), 0.3 + 1e-11);
    assert!(
        side(near.0) * side(near.1) < 0.0 && side(beside).abs() < 0.1 * band().zero(),
        "the bracket shows the change and the candidate reads on the wall"
    );
    assert!(
        matches!(
            store(beside, near),
            Err(StoreRefusal::Unadmitted(geom_core::solved::Unadmitted::Outside { candidate, over, .. }))
                if candidate.to_bits() == beside.to_bits() && over == near
        ),
        "on the wall and outside its bracket: {:?}",
        store(beside, near)
    );
    assert!(
        matches!(
            store(0.6, (0.5, 0.95)),
            Err(StoreRefusal::Unbracketed(None))
        ),
        "a bracket with no sign change: {:?}",
        store(0.6, (0.5, 0.95))
    );
}

/// **A proposal prints its value channel alone**: at `Dual64` the
/// search's iterate carries a tangent, which no reader is handed, and its
/// `Debug` shows the candidate and none of it.
#[test]
fn a_proposal_prints_no_tangent() {
    let lift = Dual64::constant;
    let line = Curve3::line(
        Point3::new(0.0, 0.2, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    )
    .fixture_at(geom_core::lift::Stated(&lift));
    let found = Proposal::stated_at(&line, Dual64::variable(0.25));
    let shown = format!("{found:?}");
    assert!(
        shown.contains("candidate: 0.25") && !shown.contains("deriv"),
        "{shown}"
    );
}

/// The leaning plane of
/// [`a_spline_crossing_of_a_rising_plane_is_stored_with_its_own_tangent`]
/// and the cubic, every number embedded at `T` (the plane's frame built
/// there, as a frame read at an enclosure is not carried), and the door's
/// answer for a candidate at `t` proposed by the composite's search.
fn on_the_plane<T: crate::ScalarLanes + StoresCrossing>()
-> impl Fn(f64) -> Result<(T, super::Candidates), StoreRefusal> {
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let at = |v: Vec3<f64>| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(
                T::from_f64(0.1),
                T::from_f64(-0.2),
                T::from_f64(0.537_109_375),
            ),
            at(n),
            at(n.cross(Vec3::unit_x()).normalize()),
        ),
    };
    let carrier = spline().fixture_at(geom_core::lift::Embed);
    move |t| {
        let span = Span::new(&carrier, (T::from_f64(0.5), T::from_f64(1.0)));
        let found = Proposal::stated_at(&carrier, T::from_f64(t));
        Place::Proposed(found)
            .stored(&span, &plane, band())
            .map(|stored| {
                let (t, _, bounded) = stored.into_parts();
                (t, bounded)
            })
    }
}

/// **A dual refuses exactly where its base refuses, on the same value
/// bits**: a candidate planted off the plane (`0.9`) refuses as read off
/// it at `f64`, `Dual64`, `Interval` and `Dual<Interval>`, and the root
/// the `f64` search finds is stored at each, a dual's value the base's
/// bit for bit with the base's reach. Red with a dual side that keeps the candidate
/// without the base's check: the planted one is stored there. Planted
/// `10⁻³` off, the plant cannot see a looser band; the reach equality
/// beside it does (its `across` is the band's zero), and
/// [`a_dual_answers_every_planted_candidate_as_its_base_does`] plants in
/// the band's gap and just past it.
#[test]
fn a_dual_refuses_a_planted_candidate_where_its_base_refuses() {
    use geom_core::solved::Unadmitted;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{DualInterval, Interval};
    let off = |got: Result<(), StoreRefusal>| {
        matches!(got, Err(StoreRefusal::Unadmitted(Unadmitted::Off { .. })))
    };
    let (plain, dual) = (on_the_plane::<f64>(), on_the_plane::<Dual64>());
    let (enclosed, dual_enclosed) = (on_the_plane::<Interval>(), on_the_plane::<DualInterval>());
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let o = Point3::new(0.1, -0.2, 0.537_109_375);
    let (root, _) = stored(
        &spline(),
        (0.5, 1.0),
        &Surface::Plane {
            frame: geom::Frame::new(o, n, n.cross(Vec3::unit_x()).normalize()),
        },
    );
    assert!(
        (cubic_at(0.9).0 - o).dot(n).abs() > 1e-3,
        "the planted candidate is off the plane"
    );
    assert!(
        off(plain(0.9).map(drop)),
        "f64, off the plane: {:?}",
        plain(0.9)
    );
    assert!(
        off(dual(0.9).map(drop)),
        "Dual64, off the plane: {:?}",
        dual(0.9)
    );
    assert!(
        off(enclosed(0.9).map(drop)),
        "Interval, off the plane: {:?}",
        enclosed(0.9)
    );
    assert!(
        off(dual_enclosed(0.9).map(drop)),
        "Dual<Interval>, off the plane: {:?}",
        dual_enclosed(0.9)
    );
    let (base, lifted) = (plain(root).unwrap(), dual(root).unwrap());
    assert_eq!(
        lifted.0.value.to_bits(),
        base.0.to_bits(),
        "Dual64 keeps the base's bits"
    );
    assert_eq!(lifted.1, base.1, "Dual64 keeps the base's reach");
    let (base, lifted) = (enclosed(root).unwrap(), dual_enclosed(root).unwrap());
    assert_eq!(
        (lifted.0.value.lo().to_bits(), lifted.0.value.hi().to_bits()),
        (base.0.lo().to_bits(), base.0.hi().to_bits()),
        "Dual<Interval> keeps the base's bits"
    );
    assert_eq!(lifted.1, base.1, "Dual<Interval> keeps the base's reach");
}

/// **The reach a dual keeps is the one its base admits with**: a spline
/// crossing of [`a_spline_crossing_of_a_rising_plane_is_stored_with_its_own_tangent`]'s
/// plane proposed with a reach its door stated, stored at `Dual64` with
/// the base's reach, and one whose stated reach is poison refused as
/// unbounded at both, where it bounds nothing. Red with a dual that hands
/// the search's statement on unread (the poisoned one is stored there),
/// or that keeps no reach (`Unbounded`).
#[test]
fn a_dual_keeps_the_reach_its_base_admits_with() {
    use geom_core::solved::Unadmitted;
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let o = Point3::new(0.1, -0.2, 0.537_109_375);
    let plane = Surface::Plane {
        frame: geom::Frame::new(o, n, n.cross(Vec3::unit_x()).normalize()),
    };
    let (base, _) = stored(&spline(), (0.5, 1.0), &plane);
    let at = |speed: f64, lift: &dyn Fn(f64) -> Dual64| {
        let (carrier, surface) = (
            spline().fixture_at(geom_core::lift::Stated(lift)),
            plane.fixture_at(geom_core::lift::Stated(lift)),
        );
        let along = super::composite::Bracket::stated(lift(0.5), lift(1.0), lift(speed));
        let found = Proposal::stated_within(&carrier, lift(base), along);
        let span = Span::new(&carrier, (lift(0.5), lift(1.0)));
        Place::Proposed(found)
            .stored(&span, &surface, band())
            .map(|s| s.into_parts().2)
    };
    let plain = |speed: f64| {
        let along = super::composite::Bracket::stated(0.5, 1.0, speed);
        let carrier = spline();
        let found = Proposal::stated_within(&carrier, base, along);
        Place::Proposed(found)
            .stored(&Span::new(&carrier, (0.5, 1.0)), &plane, band())
            .map(|s| s.into_parts().2)
    };
    let lift = |x: f64| Dual64::constant(x);
    let (kept, admitted) = (at(3e-9, &lift).unwrap(), plain(3e-9).unwrap());
    assert!(
        matches!(admitted, super::Candidates::Within(_)),
        "the base admits within a reach: {admitted:?}"
    );
    assert_eq!(kept, admitted, "the dual keeps the base's reach");
    let unbounded = |got: Result<super::Candidates, StoreRefusal>| {
        matches!(
            got,
            Err(StoreRefusal::Unadmitted(Unadmitted::Unbounded { .. }))
        )
    };
    assert!(
        unbounded(plain(f64::NAN)),
        "f64, a poisoned reach: {:?}",
        plain(f64::NAN)
    );
    assert!(
        unbounded(at(f64::NAN, &lift)),
        "Dual64, a poisoned reach: {:?}",
        at(f64::NAN, &lift)
    );
}

/// **Where the base moves the value, the tangent is read at the moved
/// value**: at `Dual<Interval>` the search's iterate is an enclosure
/// about the root `10⁻⁷` wide, and the base's side admits one point for
/// the family, its middle. The dual keeps the `Interval` build's point,
/// bit for bit, not the iterate, and its tangent is the closed form and
/// the `f64` build's finite difference, as
/// [`a_spline_crossing_of_a_rising_plane_is_stored_with_its_own_tangent`]
/// reads them. Red with the iterate kept as the value (its width), or
/// the tangent read at it.
#[test]
fn a_moved_value_at_a_dual_interval_carries_its_own_tangent() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{DualInterval, Interval};
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let h = 0.537_109_375;
    let o = |h: f64| Point3::new(0.1, -0.2, h);
    let build = |h: f64| {
        (
            spline(),
            (0.5, 1.0),
            Surface::Plane {
                frame: geom::Frame::new(o(h), n, n.cross(Vec3::unit_x()).normalize()),
            },
        )
    };
    let read = lifted(h, build);
    let point = |x: f64| Interval::from_bounds(x, x);
    let lift = |x: f64| {
        let d = if x.to_bits() == h.to_bits() { 1.0 } else { 0.0 };
        DualInterval::new(point(x), point(d))
    };
    let (carrier, span, surface) = build(h);
    let constant = |x: f64| DualInterval::constant(point(x));
    let frame = |v: Vec3<f64>| Vec3::new(constant(v.x), constant(v.y), constant(v.z));
    let rising = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(constant(0.1), constant(-0.2), lift(h)),
            frame(n),
            frame(n.cross(Vec3::unit_x()).normalize()),
        ),
    };
    let wide = |t: f64| Interval::from_bounds(t - 5e-8, t + 5e-8);
    let enclosed = {
        let carrier = carrier.fixture_at(geom_core::lift::Embed);
        let surface = surface.fixture_at(geom_core::lift::Embed);
        let t = wide(read.base);
        let held = super::composite::Bracket::stated(point(t.lo()), point(t.hi()), point(0.0));
        let found = Proposal::stated_within(&carrier, t, held);
        Place::Proposed(found)
            .stored(
                &Span::new(&carrier, (point(span.0), point(span.1))),
                &surface,
                band(),
            )
            .expect("the Interval build admits its point")
            .into_parts()
            .0
    };
    let (carrier, surface) = (carrier.fixture_at(geom_core::lift::Embed), rising);
    let t = wide(read.base);
    let held = super::composite::Bracket::stated(constant(t.lo()), constant(t.hi()), constant(0.0));
    let found = Proposal::stated_within(&carrier, DualInterval::constant(t), held);
    let dual = Place::Proposed(found)
        .stored(
            &Span::new(&carrier, (constant(span.0), constant(span.1))),
            &surface,
            band(),
        )
        .expect("the dual stores the base's point")
        .into_parts()
        .0;
    assert_eq!(
        (dual.value.lo().to_bits(), dual.value.hi().to_bits()),
        (enclosed.lo().to_bits(), enclosed.hi().to_bits()),
        "the dual keeps the Interval build's point"
    );
    assert!(
        dual.value.hi() - dual.value.lo() < 1e-12,
        "the value is the admitted point, not the iterate: {:?}",
        dual.value
    );
    let (_, tangent) = cubic_at(read.base);
    let want = n.z / tangent.dot(n);
    assert!(
        dual.deriv.hi() - dual.deriv.lo() <= 1e-9 * want.abs(),
        "the tangent is read at the admitted point, not across the iterate: {:?}",
        dual.deriv
    );
    let got = 0.5 * (dual.deriv.lo() + dual.deriv.hi());
    assert!(
        (got - want).abs() <= 1e-9 * want.abs(),
        "the stored tangent {got} against the closed form {want}"
    );
    assert!(
        (got - read.difference).abs() <= 1e-6 * want.abs(),
        "the stored tangent {got} against the finite difference {}",
        read.difference
    );
}

/// What the door answers for one proposal, as a line two scalars'
/// answers are compared by: the stored value's bits with what bounds its
/// other candidates, or the refusal as it prints.
fn answer<T: crate::ScalarLanes + StoresCrossing>(
    got: Result<super::Stored<T>, StoreRefusal>,
) -> String
where
    T::Value: core::fmt::Debug,
{
    match got {
        // On its value channel: an `f64`'s `Debug` round-trips its bits
        // (a NaN's payload aside), and an `Interval`'s prints both ends.
        Ok(stored) => {
            let (t, _, bounded) = stored.into_parts();
            format!("stored {:?} {:?}", t.without_tangent(), bounded)
        }
        Err(why) => format!("refused {why:?}"),
    }
}

/// A fixture at `T`: the carrier, the span's parameters and the surface.
type Fixture<T> = (Curve3<T>, (T, T), Surface<T>);

/// The door's answers at `T` for the fixture's one searched crossing: as
/// its search proposed it, and with the candidate moved by each of
/// `offsets` inside the same bracket (`Proposal::moved_to`). The search's
/// own proposal is printed first, on the value channel. The moves are
/// about `at`, the middle of the search's candidate at the base scalar
/// ([`candidate`]), which a dual's search proposes bit for bit (the first
/// line, compared).
fn answers<T: crate::ScalarLanes + StoresCrossing>(
    (carrier, span, surface): &Fixture<T>,
    at: f64,
    offsets: &[f64],
) -> Vec<String>
where
    T::Value: core::fmt::Debug,
{
    let span = Span::new(carrier, *span);
    let Ok(found) = cross(&span, surface, band()) else {
        return vec!["the search refused".to_owned()];
    };
    let inside: Vec<_> = found
        .meetings
        .iter()
        .filter(|m| matches!(m.on_span, OnSpan::Inside))
        .collect();
    let [m] = inside[..] else {
        return vec![format!("{} crossings inside", inside.len())];
    };
    let Place::Proposed(found) = m.place else {
        panic!("the fixture's crossing is searched");
    };
    let mut lines = vec![format!("{found:?}")];
    lines.push(answer(m.place.stored(&span, surface, band())));
    lines.extend(offsets.iter().map(|d| {
        let moved = found.moved_to(carrier, T::from_f64(at + d));
        answer(Place::Proposed(moved).stored(&span, surface, band()))
    }));
    lines
}

/// The candidate the fixture's search proposes for its one crossing
/// inside the span, on the value channel; `None` where there is not one.
fn candidate<T: crate::ScalarLanes + StoresCrossing>(
    (carrier, span, surface): &Fixture<T>,
) -> Option<T::Value> {
    let span = Span::new(carrier, *span);
    let found = cross(&span, surface, band()).ok()?;
    let inside: Vec<_> = found
        .meetings
        .iter()
        .filter(|m| matches!(m.on_span, OnSpan::Inside))
        .collect();
    match inside[..] {
        [m] => match &m.place {
            Place::Proposed(found) => Some(found.candidate()),
            Place::Solved { .. } => None,
        },
        _ => None,
    }
}

/// A fixture at `U`, every number through `lift`.
fn at_scalar<T: geom_core::Real, U: geom_core::Real>(
    (carrier, span, surface): &Fixture<T>,
    lift: &dyn Fn(T) -> U,
) -> Fixture<U> {
    (
        carrier.fixture_at(geom_core::lift::Stated(lift)),
        (lift(span.0), lift(span.1)),
        surface.fixture_at(geom_core::lift::Stated(lift)),
    )
}

/// A dual's answer may differ from its base's only by the dual side's
/// own two refusals, each made after the base admitted.
fn as_the_base(label: &str, base: &[String], dual: &[String]) {
    assert_eq!(base.len(), dual.len(), "{label}: {base:?} against {dual:?}");
    for (k, (b, d)) in base.iter().zip(dual).enumerate() {
        let own = d.starts_with("refused FlatSlope") || d.starts_with("refused NotBuilt");
        assert!(
            b == d || (own && b.starts_with("stored")),
            "{label}, answer {k}: the base's\n  {b}\nthe dual's\n  {d}"
        );
    }
}

/// The searched fixtures the differential reads: the cubic through the
/// leaning plane and out of a cylinder (the ring composite), and the
/// leaning circle across a cylinder and a torus (a bisected conic).
fn searched() -> Vec<(&'static str, f64, Fixture<f64>)> {
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let (h, r, wall, tube) = (
        0.537_109_375,
        0.661_132_812_5,
        0.912_109_375,
        0.438_476_562_5,
    );
    let (circle, at) = leaning_circle();
    let z = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    // The tube's first crossing round the circle, on a one-degree grid.
    let off = |theta: f64| {
        let (point, _) = at(theta);
        let (rho, _) = from_axis(point, Point3::origin());
        ((rho - 1.5).powi(2) + point.z * point.z).sqrt() - tube
    };
    let step = core::f64::consts::PI / 180.0;
    let k = (0..360)
        .find(|&k| off(f64::from(k) * step) * off(f64::from(k + 1) * step) < 0.0)
        .expect("the circle crosses the tube");
    let about = (f64::from(k - 8) * step, f64::from(k + 9) * step);
    vec![
        (
            "a spline through a plane",
            h,
            (
                spline(),
                (0.5, 1.0),
                Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(0.1, -0.2, h),
                        n,
                        n.cross(Vec3::unit_x()).normalize(),
                    ),
                },
            ),
        ),
        (
            "a spline out of a cylinder",
            r,
            (
                spline(),
                (0.0, 1.0),
                Surface::Cylinder {
                    frame: geom::Frame::new(
                        Point3::new(0.1, -0.2, 0.0),
                        Vec3::unit_z(),
                        Vec3::unit_x(),
                    ),
                    radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                },
            ),
        ),
        (
            "a circle across a cylinder",
            wall,
            (
                circle.clone(),
                (0.3, 2.0),
                Surface::Cylinder {
                    frame: z,
                    radius: geom::Radius::fixture(wall, geom_core::Tol::witness()),
                },
            ),
        ),
        (
            "a circle across a torus",
            tube,
            (
                circle,
                about,
                Surface::Torus {
                    frame: z,
                    ring: geom::RingTorus::fixture(1.5, tube, geom_core::Tol::witness()),
                },
            ),
        ),
    ]
}

/// The candidate's moves the differential plants: inside the band's
/// zero, in its gap, past it, and far off the surface, each way.
const MOVES: [f64; 18] = [
    1e-13, -1e-13, 1e-11, -1e-11, 3e-10, -3e-10, 1e-9, -1e-9, 3e-9, -3e-9, 1e-8, -1e-8, 3e-8,
    -3e-8, 1e-6, -1e-6, 1e-3, -1e-3,
];

/// **A dual answers as its base answers, proposal for proposal**: each
/// searched fixture's crossing as its own search proposes it at the
/// scalar, and with the candidate planted `10⁻¹³` to `10⁻³` either way
/// (on the surface, in the band's gap, off it, outside a bisected
/// bracket), is stored or refused at `Dual64` exactly as at `f64` and at
/// `Dual<Interval>` exactly as at `Interval` (point enclosures, and the
/// datum `10⁻¹²` either way): the same value bits, the same reach, the same refusal
/// with the same payload. The search's proposal prints the same at a
/// dual as at its base, so the bracket the base's side reads is the one
/// the base's own search closes on. The fixture's datum is the dual's
/// variable. Red with a dual side that keeps a candidate its base
/// refuses, that answers a base's refusal with another, that drops the
/// reach, or that admits at another band.
#[test]
fn a_dual_answers_every_planted_candidate_as_its_base_does() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{DualInterval, Interval};
    let mut stored_at_a_dual = 0;
    let mut refused_with_the_base = 0;
    for (label, datum, fixture) in searched() {
        let at = candidate(&fixture).unwrap_or(f64::NAN);
        let plain = answers(&fixture, at, &MOVES);
        let dual = answers(&at_scalar(&fixture, &seeded(datum)), at, &MOVES);
        as_the_base(label, &plain, &dual);
        assert!(
            plain[1].starts_with("stored") && dual[1].starts_with("stored"),
            "{label}: the search's own proposal is stored: {} / {}",
            plain[1],
            dual[1]
        );
        for width in [0.0, 1e-12] {
            // The enclosure build, and the dual over it: the datum, the
            // one number about `datum`, is the variable.
            let fat = |x: f64| {
                let w = if x.to_bits() == datum.to_bits() {
                    width
                } else {
                    0.0
                };
                Interval::from_bounds(x - w, x + w)
            };
            let moving = |x: Interval| {
                let is_datum = x.lo() <= datum && datum <= x.hi() && x.hi() - x.lo() <= 4e-12;
                let d = if is_datum { 1.0 } else { 0.0 };
                DualInterval::new(x, Interval::from_bounds(d, d))
            };
            let enclosed = at_scalar(&fixture, &fat);
            let at = candidate(&enclosed).map_or(f64::NAN, |c| geom::bracket_mid((c.lo(), c.hi())));
            let dual_enclosed = answers(&at_scalar(&enclosed, &moving), at, &MOVES);
            let enclosed = answers(&enclosed, at, &MOVES);
            as_the_base(label, &enclosed, &dual_enclosed);
            for line in dual_enclosed.iter().skip(1).chain(dual.iter().skip(1)) {
                stored_at_a_dual += usize::from(line.starts_with("stored"));
                refused_with_the_base += usize::from(line.starts_with("refused Unadmitted"));
            }
        }
    }
    assert!(
        stored_at_a_dual >= 8 && refused_with_the_base >= 8,
        "the differential reaches both answers at a dual: {stored_at_a_dual} stored, \
         {refused_with_the_base} refused"
    );
}

/// **A circle across a cone, the circle's own centre the variable.** The
/// crossing solves `G(P(θ; c)) = 0`, `G = ρ·cos α − z·sin α` the cone's
/// distance from its `z > 0` nappe (apex at the origin, axis `z`), so
/// with the centre's height `c_z` moved `dθ/dc_z = sin α/(∇G·P′(θ))`,
/// `∇G = ρ̂·cos α − ẑ·sin α`: the derivative enters through the carrier,
/// which the door reads at the admitted value held fixed. Red with the
/// carrier read on its value channel there (the tangent is zero), or
/// with the slope's sign turned.
#[test]
fn a_circles_crossing_of_a_cone_is_stored_with_the_tangent_of_its_moving_centre() {
    let alpha: f64 = 1.2;
    let height = 0.217_773_437_5;
    let axis = Vec3::new(0.3, -0.5, 1.0);
    let axis = axis / axis.norm();
    let u = axis.cross(Vec3::unit_y()).normalize();
    let v = axis.cross(u);
    let radius = 1.3;
    let at = |h: f64, theta: f64| {
        let (s, co) = theta.sin_cos();
        let c = Point3::new(0.4, 0.1, h);
        (c + (u * co + v * s) * radius, (v * co - u * s) * radius)
    };
    let off = |h: f64, theta: f64| {
        let (point, _) = at(h, theta);
        let (rho, _) = from_axis(point, Point3::origin());
        rho * alpha.cos() - point.z * alpha.sin()
    };
    // The oracle's first crossing of the nappe round the circle above
    // the apex, on a one-degree grid, and a span about it.
    let step = core::f64::consts::PI / 180.0;
    let k = (8..352)
        .find(|&k| {
            let (a, b) = (f64::from(k) * step, f64::from(k + 1) * step);
            off(height, a) * off(height, b) < 0.0 && at(height, a).0.z > 0.2
        })
        .expect("the circle crosses the nappe");
    let span = (f64::from(k - 8) * step, f64::from(k + 9) * step);
    assert_eq!(
        (k - 8..k + 9)
            .filter(|&j| {
                let (a, b) = (f64::from(j) * step, f64::from(j + 1) * step);
                off(height, a) * off(height, b) < 0.0
            })
            .count(),
        1,
        "the span holds the one crossing"
    );
    let read = lifted(height, |h| {
        (
            Curve3::circle(
                Point3::new(0.4, 0.1, h),
                axis,
                geom_core::Size::fixture(radius),
                u,
            ),
            span,
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(alpha),
            )),
        )
    });
    let (point, tangent) = at(height, read.base);
    let (_, radial) = from_axis(point, Point3::origin());
    assert!(
        off(height, read.base).abs() < 1e-9,
        "the oracle's crossing is on the nappe"
    );
    let grad = radial * alpha.cos() - Vec3::unit_z() * alpha.sin();
    read.check("a circle across a cone", alpha.sin() / grad.dot(tangent));
}

/// **The search's iterate lends the stored tangent nothing**: the
/// rising plane's crossing proposed with an iterate that carries a
/// tangent of its own (`7`, as a bracket's end might) is stored with the
/// tangent of the equation, the closed form `n_z/(C′(t)·n)`, as the same
/// proposal with a constant iterate is. Red with the residual read at the
/// iterate as it is (its tangent rides into `∂F/∂p`: the stored tangent
/// is `7` short).
#[test]
fn an_iterates_own_tangent_does_not_reach_the_stored_tangent() {
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let h = 0.537_109_375;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.1, -0.2, h),
            n,
            n.cross(Vec3::unit_x()).normalize(),
        ),
    };
    let (base, _) = stored(&spline(), (0.5, 1.0), &plane);
    let lift = seeded(h);
    let carrier = spline().fixture_at(geom_core::lift::Stated(&lift));
    let surface = plane.fixture_at(geom_core::lift::Stated(&lift));
    let span = Span::new(&carrier, (lift(0.5), lift(1.0)));
    let store = |iterate: Dual64| {
        let (t, _, _) = Place::Proposed(Proposal::stated_at(&carrier, iterate))
            .stored(&span, &surface, band())
            .expect("the door")
            .into_parts();
        t
    };
    let (carried, constant) = (store(Dual64::new(base, 7.0)), store(Dual64::constant(base)));
    let (_, tangent) = cubic_at(base);
    let want = n.z / tangent.dot(n);
    assert_eq!(carried.value.to_bits(), base.to_bits(), "the base's bits");
    assert_eq!(
        carried.deriv.to_bits(),
        constant.deriv.to_bits(),
        "the iterate's tangent changes nothing stored"
    );
    assert!(
        (carried.deriv - want).abs() <= 1e-9 * want.abs(),
        "the stored tangent {} against the closed form {want}",
        carried.deriv
    );
}

/// **A crossing stored at four slots carries each slot's own tangent**:
/// the rising plane's row with the plane's height seeded in slot 2 and a
/// second number of the fixture (the plane's origin `x`, which the
/// cubic's `y` heights hold too) in slot 0. The stored parameter's value
/// is the one-slot build's, bit for bit, and each slot's tangent is the
/// one-slot build's seeded on that slot's number alone; the slots that
/// carry nothing read what the unseeded one-slot build reads. Red under
/// a lift that gives every slot the first slot's `∂F/∂p`.
#[test]
fn a_crossing_stored_at_four_slots_carries_each_slots_one_slot_tangent() {
    use geom_core::TangentSlot;
    let n = Vec3::new(0.2, -0.1, 1.0);
    let n = n / n.norm();
    let (h, x) = (0.537_109_375, 0.1);
    let carrier = spline();
    let span = (0.5, 1.0);
    let surface = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(x, -0.2, h),
            n,
            n.cross(Vec3::unit_x()).normalize(),
        ),
    };
    // The one-slot build seeded on `datum` alone (on nothing, for none).
    let one = |datum: Option<f64>| {
        let lift = move |v: f64| match datum {
            Some(d) if v.to_bits() == d.to_bits() => Dual64::variable(v),
            _ => Dual64::constant(v),
        };
        stored(
            &carrier.fixture_at(geom_core::lift::Stated(&lift)),
            (lift(span.0), lift(span.1)),
            &surface.fixture_at(geom_core::lift::Stated(&lift)),
        )
        .0
    };
    let lift = |v: f64| {
        if v.to_bits() == h.to_bits() {
            geom_core::Dual64x4::seeded(v, TangentSlot(2)).unwrap()
        } else if v.to_bits() == x.to_bits() {
            geom_core::Dual64x4::seeded(v, TangentSlot(0)).unwrap()
        } else {
            geom_core::Dual64x4::still(v)
        }
    };
    let (many, proposed) = stored(
        &carrier.fixture_at(geom_core::lift::Stated(&lift)),
        (lift(span.0), lift(span.1)),
        &surface.fixture_at(geom_core::lift::Stated(&lift)),
    );
    assert!(proposed, "the row reads a searched door");
    let want = [one(Some(x)), one(None), one(Some(h)), one(None)];
    assert!(
        want[0].deriv != 0.0 && want[2].deriv != 0.0 && want[0].deriv != want[2].deriv,
        "the two seeded slots move the crossing, each its own way: {want:?}"
    );
    for (slot, want) in want.iter().enumerate() {
        assert_eq!(
            (
                many.value.to_bits(),
                many.slot(TangentSlot(slot)).unwrap().to_bits()
            ),
            (want.value.to_bits(), want.deriv.to_bits()),
            "slot {slot}"
        );
    }
}
