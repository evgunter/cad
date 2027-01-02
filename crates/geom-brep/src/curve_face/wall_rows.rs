//! **A curve's side of a bound's wall, one row per wall kind**
//! ([`super::carrier_distance::departure_from_curve`],
//! [`super::carrier_distance::wall`]): each row reads a curve leaving the
//! vertex to each side of the bound and asserts the two answers are
//! opposite, the side the curve stands on.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Curve3;
use geom_core::{Band, Point3, Size, Vec3};

use super::carrier_distance::{ANY_READING, Leaves, departure, departure_from_curve, wall};
use crate::curve_pair::{Span, SpanEnd};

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

fn circle(centre: [f64; 3], axis: [f64; 3], u: [f64; 3]) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(centre[0], centre[1], centre[2]),
        Vec3::new(axis[0], axis[1], axis[2]),
        geom_core::Size::fixture(1.0),
        Vec3::new(u[0], u[1], u[2]),
    )
}

/// The side `curve` over `params` leaves its end `from` to, against
/// `bound`'s wall in the face with normal `n`.
fn side(
    curve: &Curve3<f64>,
    params: (f64, f64),
    from: SpanEnd,
    bound: &Curve3<f64>,
    n: Vec3<f64>,
) -> Leaves {
    departure_from_curve(
        // Any reading: the rows read the side, not what decided it.
        ANY_READING,
        &Span::new(curve, params),
        from,
        bound,
        n,
        band(),
    )
    .unwrap()
}

/// The kind of `bound`'s wall at `at` in the face with normal `n`.
fn kind(bound: &Curve3<f64>, n: Vec3<f64>, at: [f64; 3]) -> geom::SurfaceKind {
    wall(bound, n, Point3::new(at[0], at[1], at[2]), band())
        .unwrap()
        .kind()
}

/// The unit circle about the z axis through `(1, 0, 0)`, whole.
fn rim() -> Curve3<f64> {
    circle([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
}

/// A line's wall in a plane face is the plane through it holding the
/// face's normal: a line leaving to its left reads `Above`, to its right
/// `Below`, and so does an arc crossing it there.
#[test]
fn a_line_in_a_plane_face_reads_its_two_sides() {
    let n = Vec3::unit_z();
    let bound = line([0.0; 3], [1.0, 0.0, 0.0]);
    assert_eq!(kind(&bound, n, [0.0; 3]), geom::SurfaceKind::Plane);
    let left = line([0.0; 3], [1.0, 1.0, 0.0]);
    let right = line([0.0; 3], [1.0, -1.0, 0.0]);
    assert_eq!(
        side(&left, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Above
    );
    assert_eq!(
        side(&right, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Below
    );
    // Arcs of radius 1 through the vertex leaving along (0.8, ±0.6).
    let up = circle([-0.6, 0.8, 0.0], [0.0, 0.0, 1.0], [0.6, -0.8, 0.0]);
    let down = circle([-0.6, -0.8, 0.0], [0.0, 0.0, -1.0], [0.6, 0.8, 0.0]);
    assert_eq!(
        side(&up, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Above
    );
    assert_eq!(
        side(&down, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Below
    );
}

/// A circle in a plane face (its axis along the face's normal) has the
/// cylinder over it: a line leaving it outward reads `Above`, inward
/// `Below`, its second meeting with the circle past the stretch.
#[test]
fn a_circle_in_a_plane_face_reads_outside_and_inside() {
    let n = Vec3::unit_z();
    let bound = rim();
    assert_eq!(
        kind(&bound, n, [1.0, 0.0, 0.0]),
        geom::SurfaceKind::Cylinder
    );
    let out = line([1.0, 0.0, 0.0], [1.0, 0.3, 0.0]);
    let inward = line([1.0, 0.0, 0.0], [-1.0, 0.3, 0.0]);
    assert_eq!(
        side(&out, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Above
    );
    assert_eq!(
        side(&inward, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Below
    );
}

/// A rim on a cylinder face (its axis square to the face's normal) has
/// its own plane: a ruling leaving it up reads `Above` (along the rim's
/// axis), down `Below`. The cylinder over the rim is the face itself,
/// which reads neither.
#[test]
fn a_rim_on_a_cylinder_reads_a_ruling_up_and_down() {
    let n = Vec3::unit_x();
    let bound = rim();
    assert_eq!(kind(&bound, n, [1.0, 0.0, 0.0]), geom::SurfaceKind::Plane);
    let up = line([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let down = line([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    assert_eq!(
        side(&up, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Above
    );
    assert_eq!(
        side(&down, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Below
    );
}

/// An equator on a sphere has its own plane: a meridian leaving it up
/// reads `Above`, down `Below`, from either end of its span. The cylinder
/// over the equator is tangent to the sphere along it and reads neither.
#[test]
fn an_equator_on_a_sphere_reads_a_meridian_up_and_down() {
    let n = Vec3::unit_x();
    let bound = rim();
    // Through (1, 0, 0) at 0, rising with its parameter.
    let meridian = circle([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]);
    assert_eq!(
        side(&meridian, (0.0, 0.5), SpanEnd::Start, &bound, n),
        Leaves::Above
    );
    assert_eq!(
        side(&meridian, (-0.5, 0.0), SpanEnd::Stop, &bound, n),
        Leaves::Below
    );
}

/// A rim on a cone takes the squarer of its two walls: on a steep cone
/// (apex `(0, 0, 2)`) its own plane, a ruling toward the apex reading
/// `Above`; on a flat one (apex `(0, 0, 0.5)`) the cylinder over it, a
/// ruling toward the apex, inward, reading `Below`.
#[test]
fn a_rim_on_a_cone_takes_the_squarer_wall() {
    let bound = rim();
    let (at, p) = ([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    for (h, kind_is, toward_reads) in [
        (2.0, geom::SurfaceKind::Plane, Leaves::Above),
        (0.5, geom::SurfaceKind::Cylinder, Leaves::Below),
    ] {
        // The cone's normal at (1, 0, 0) is square to its ruling
        // (-1, 0, h) and to the rim.
        let n = Vec3::new(h, 0.0, 1.0).normalize();
        assert_eq!(kind(&bound, n, at), kind_is, "apex height {h}");
        let toward = line(p, [-1.0, 0.0, h]);
        let away = line(p, [1.0, 0.0, -h]);
        let (t, a) = (
            side(&toward, (0.0, 0.5), SpanEnd::Start, &bound, n),
            side(&away, (0.0, 0.5), SpanEnd::Start, &bound, n),
        );
        assert_eq!(t, toward_reads, "apex height {h}");
        assert_ne!(t, a, "apex height {h}");
    }
}

/// **A wall's second meeting with the face is past the departure**: a
/// ruling's wall, the plane through it holding the cylinder's normal,
/// holds the axis and meets the cylinder again at the opposite ruling. A
/// rim leaving the ruling reads the side it leaves to, whether its span
/// ends short of that ruling or runs three quarters round past it.
#[test]
fn a_rim_past_its_rulings_second_meeting_reads_the_side_it_leaves_to() {
    let n = Vec3::unit_x();
    let bound = line([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let r = rim();
    let short = side(&r, (0.0, 0.5), SpanEnd::Start, &bound, n);
    let long = side(&r, (0.0, 1.5 * PI), SpanEnd::Start, &bound, n);
    assert_eq!(short, long, "short {short:?} long {long:?}");
}

/// **The same past a torus parallel's plane**: a parallel `θ = 0.2` off
/// the outer equator of the torus `R = 10`, `r = 1` takes its own plane
/// (the squarer wall), which meets the torus again at the inner parallel
/// across the tube. A meridian leaving it upward reads the side it leaves
/// to, whether its span ends short of the inner parallel or runs past it.
#[test]
fn a_meridian_past_a_torus_parallels_second_meeting_reads_the_side_it_leaves_to() {
    let theta: f64 = 0.2;
    let (s, c) = (theta.sin(), theta.cos());
    let n = Vec3::new(c, 0.0, s);
    let bound = Curve3::circle(
        Point3::new(0.0, 0.0, s),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(10.0 + c),
        Vec3::new(1.0, 0.0, 0.0),
    );
    assert_eq!(
        kind(&bound, n, [10.0 + c, 0.0, s]),
        geom::SurfaceKind::Plane
    );
    let meridian = circle([10.0, 0.0, 0.0], [0.0, -1.0, 0.0], [c, 0.0, s]);
    let short = side(&meridian, (0.0, 0.5), SpanEnd::Start, &bound, n);
    let long = side(&meridian, (0.0, 3.5), SpanEnd::Start, &bound, n);
    assert_eq!(short, Leaves::Above);
    assert_eq!(long, Leaves::Above, "past the inner parallel");
}

/// An arc through the origin tangent to the x axis there, turned `tilt`
/// about it and curving down with curvature `k`, over `length`.
fn arc(tilt: f64, k: f64, length: f64) -> (Curve3<f64>, (f64, f64)) {
    let r = 1.0 / k;
    let centre = Point3::new(r * tilt.sin(), -r * tilt.cos(), 0.0);
    let to_origin = (Point3::origin() - centre).normalize();
    let axis = Vec3::new(0.0, 0.0, -1.0);
    let carrier = Curve3::circle(centre, axis, geom_core::Size::fixture(r), to_origin);
    (carrier, (0.0, length * k))
}

/// The same leaving, on the ellipse of semi-axes 1 along the tangent and
/// `k` down: its curvature at the origin is `k`.
fn ellipse(tilt: f64, k: f64, turn: f64) -> (Curve3<f64>, (f64, f64)) {
    let up = Vec3::new(-tilt.sin(), tilt.cos(), 0.0);
    let frame = geom::Frame::new(Point3::origin() - up * k, Vec3::new(0.0, 0.0, -1.0), up);
    let size = geom_core::Size::fixture;
    (
        Curve3::Ellipse(geom::Ellipse::new(frame, size(k), size(1.0))),
        (0.0, turn),
    )
}

/// The same leaving, on the parabola `y = tilt·x − k·x²/2` over
/// `0 ≤ x ≤ length`, a spline.
fn parabola(tilt: f64, k: f64, length: f64) -> (Curve3<f64>, (f64, f64)) {
    let knots =
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::origin(),
        Point3::new(length / 2.0, tilt * length / 2.0, 0.0),
        Point3::new(length, tilt * length - k * length * length / 2.0, 0.0),
    ];
    let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap();
    (Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0))
}

/// **A departure answers no side past a stretch that stands off the other
/// way in the band**: a curve leaving a tangent bound tilted to one side
/// and bending to the other stands `tilt²/(2·Δκ)` off on the side it
/// tilts to before it comes back. Where that is under the band's zero, the
/// side is the one it then goes to. Where it is `2.5ε` it is neither on
/// the bound nor clear of it, and the departure refuses, whichever kind
/// the curve is.
#[test]
fn a_stretch_in_band_on_the_other_side_is_not_stepped_over() {
    let n = Vec3::unit_z();
    let x_axis = line([0.0; 3], [1.0, 0.0, 0.0]);
    let (circle_1, _) = arc(0.0, 1.0, 0.9);
    type Leaving = fn(f64) -> (Curve3<f64>, (f64, f64));
    // Each bends half a unit of curvature off its bound: the ellipse
    // less than the unit circle (it goes above), the splines more than
    // the line and the circle (they go below).
    let pairs: [(&str, Leaving, &Curve3<f64>, f64, bool); 3] = [
        (
            "ellipse off a circle",
            |t| ellipse(t, 0.5, 0.8),
            &circle_1,
            -1.0,
            true,
        ),
        (
            "spline off a line",
            |t| parabola(t, 0.5, 0.9),
            &x_axis,
            1.0,
            false,
        ),
        (
            "spline off a circle",
            |t| parabola(t, 1.5, 0.9),
            &circle_1,
            1.0,
            false,
        ),
    ];
    let mut answered = Vec::new();
    for (name, leaving, bound, toward, above) in pairs {
        // The peak on the tilt's side is `tilt²`, the relative curvature
        // being a half.
        let read = |peak: f64| {
            let (curve, params) = leaving(toward * peak.sqrt());
            departure_from_curve(
                ANY_READING,
                &Span::new(&curve, params),
                SpanEnd::Start,
                bound,
                n,
                band(),
            )
        };
        let up = |leaves| match leaves {
            Leaves::Above => Some(true),
            Leaves::Below => Some(false),
            Leaves::On => None,
        };
        for peak in [1e-12, 0.25e-9, 0.8e-9] {
            let side = read(peak).unwrap();
            assert_eq!(up(side), Some(above), "{name}, {peak:e} off first");
        }
        for peak in [2.5e-9, 6e-9] {
            if let Ok(side) = read(peak) {
                answered.push(format!("{name}, {peak:e} off first: {side:?}"));
            }
        }
        // Past the band on the tilt's side, that is where it first stands
        // clear.
        let side = read(1e-7).unwrap();
        assert_eq!(up(side), Some(!above), "{name}, 1e-7 off first");
    }
    assert!(answered.is_empty(), "{answered:#?}");
}

/// **A closed span leaves its one vertex to the side it stands on there,
/// from its start or its stop**: a circle through a point of the plane,
/// its first part above it and a longer one below, stored turning each
/// way. Its other crossing lies `2·tilt` of a turn's angle on, so a
/// stretch read past it has its middle below.
#[test]
fn a_closed_span_leaves_its_vertex_to_one_side_from_either_end() {
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let mut wrong = Vec::new();
    for k in 0..200 {
        let tilt = 0.05 + 0.005 * f64::from(k);
        // From the circle's centre to its vertex, and the way it leaves.
        let out = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
        let along = Vec3::new(tilt.cos(), 0.0, tilt.sin());
        let at = Point3::new(0.3, 0.0, 0.0);
        for (axis, params, from) in [
            (
                out.cross(along),
                (0.0, std::f64::consts::TAU),
                SpanEnd::Start,
            ),
            (
                along.cross(out),
                (-std::f64::consts::TAU, 0.0),
                SpanEnd::Stop,
            ),
            (
                along.cross(out),
                (0.0, std::f64::consts::TAU),
                SpanEnd::Stop,
            ),
        ] {
            let carrier = Curve3::circle(at - out * 0.5, axis, Size::fixture(0.5), out);
            let left = departure(
                ANY_READING,
                &Span::new(&carrier, params),
                from,
                &plane,
                band(),
            );
            if !matches!(left, Ok(Leaves::Above)) {
                wrong.push((tilt, from, params.0, left));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of 600: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );
}

/// A circle of radius 1.5 across the unit cylinder about the y axis, in a
/// plane along that axis: it leaves its vertex across one ruling, and at
/// its far side stands `gap` past the opposite one.
fn across_a_ruling_and_near_the_other(gap: f64) -> (geom::Surface<f64>, Curve3<f64>) {
    let cylinder = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let r = 1.5f64;
    let centre = Point3::new(r - 1.0 + gap, 0.0, 0.0);
    let across = 1.0 - centre.x;
    let out = Vec3::new(across, (r * r - across * across).sqrt(), 0.0).normalize();
    let circle = Curve3::circle(centre, Vec3::unit_z(), Size::fixture(r), out);
    (cylinder, circle)
}

/// **A tangency elsewhere on a closed span leaves both its ends a side**:
/// the crossing reading refuses the touch and has the joint's meeting,
/// named at one end.
#[test]
fn a_closed_span_that_touches_elsewhere_has_a_side_at_both_ends() {
    let (cylinder, circle) = across_a_ruling_and_near_the_other(0.0);
    let span = Span::new(&circle, (0.0, std::f64::consts::TAU));
    let left = |from| departure(ANY_READING, &span, from, &cylinder, band());
    let (start, stop) = (left(SpanEnd::Start), left(SpanEnd::Stop));
    assert!(matches!(start, Ok(Leaves::Below)), "{start:?}");
    assert!(matches!(stop, Ok(Leaves::Above)), "{stop:?}");
}

/// **A near miss in the band elsewhere on a closed span leaves both its
/// ends a side**: the crossing reading refuses the miss in a window of its
/// own, and the stretch from either end to that window has a side.
#[test]
fn a_closed_span_in_band_elsewhere_has_a_side_at_both_ends() {
    let whole = (0.0, std::f64::consts::TAU);
    for gap in [5.0 * ZERO, -5.0 * ZERO] {
        let (cylinder, circle) = across_a_ruling_and_near_the_other(gap);
        for (from, side) in [
            (SpanEnd::Start, Leaves::Below),
            (SpanEnd::Stop, Leaves::Above),
        ] {
            let left = departure(
                ANY_READING,
                &Span::new(&circle, whole),
                from,
                &cylinder,
                band(),
            );
            assert!(
                left.is_ok_and(|got| got == side),
                "{gap:e}, from its {from:?}: {left:?}"
            );
        }
    }
}

/// **A line or a circle out of a point of a cone or a torus leaves to the
/// side it first stands clear on**: off either nappe or any part of the
/// tube, at any tilt off the tangent plane, bent either way, held to its
/// distance from the surface read densely along it.
#[test]
fn a_departure_off_a_cone_or_a_torus_is_its_height_over_it() {
    use test_utils::fuzz;
    let mut rng = fuzz::start("a_departure_off_a_cone_or_a_torus_is_its_height_over_it");
    let (mut answered, mut wrong) = (0, Vec::new());
    let cases = fuzz::scaled(400);
    for case in 0..cases {
        let sign = |rng: &mut fuzz::Rng| if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let alpha = rng.range(0.1, 1.4);
        let (s, c) = alpha.sin_cos();
        let slant = rng.log_uniform(0.05, 20.0) * sign(&mut rng);
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let ring = slant.abs();
        let tube = ring * rng.range(0.05, 0.95);
        let on_a_cone = rng.below(2) == 0;
        let (surface, at, up, ruling) = if on_a_cone {
            let at = Point3::new(s * ring, 0.0, c * slant);
            let cone = geom::Surface::Cone {
                frame,
                half_angle: geom::HalfAngle::fixture(alpha),
            };
            let up = Vec3::new(c, 0.0, -s * slant.signum());
            (cone, at, up, (at - Point3::origin()).normalize())
        } else {
            let (sv, cv) = rng.range(-PI, PI).sin_cos();
            let torus = geom::Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(ring, tube, geom_core::Tol::witness()),
            };
            let at = Point3::new(ring + tube * cv, 0.0, tube * sv);
            (torus, at, Vec3::new(cv, 0.0, sv), Vec3::new(-sv, 0.0, cv))
        };
        let spin = rng.range(-PI, PI);
        let tilt = match rng.below(3) {
            0 => 0.0,
            1 => rng.log_uniform(1e-9, 1.0) * sign(&mut rng),
            _ => rng.range(-1.5, 1.5),
        };
        let flat = ruling * spin.cos() + up.cross(ruling) * spin.sin();
        let ahead = flat * tilt.cos() + up * tilt.sin();
        let reach = rng.log_uniform(0.01, 3.0) * slant.abs();
        let (carrier, params) = if rng.below(2) == 0 {
            let dir = geom_core::UnitVec3::squared(ahead);
            (Curve3::line(at, dir), (0.0, reach))
        } else {
            let r = rng.log_uniform(0.05, 20.0) * slant.abs();
            let turn = rng.range(-PI, PI);
            let across = ahead.cross(up).normalize();
            let inward = across * turn.cos() + ahead.cross(across) * turn.sin();
            let axis = (-inward).cross(ahead);
            let carrier = Curve3::circle(at + inward * r, axis, Size::fixture(r), -inward);
            (carrier, (0.0, (reach / r).min(6.0)))
        };
        let height = |t: f64| {
            let q = carrier.eval(t);
            if on_a_cone {
                q.x.hypot(q.y) * c - q.z.abs() * s
            } else {
                (q.x.hypot(q.y) - ring).hypot(q.z) - tube
            }
        };
        let first = (1..=40_000)
            .map(|k| height(params.1 * (f64::from(k) / 40_000.0).powi(2)))
            .find(|h| h.abs() > 10.0 * ZERO);
        let left = departure(
            ANY_READING,
            &Span::new(&carrier, params),
            SpanEnd::Start,
            &surface,
            band(),
        );
        let side = match left {
            Ok(Leaves::Above) => Some(1.0),
            Ok(Leaves::Below) => Some(-1.0),
            Ok(Leaves::On) => None,
            Err(_) => continue,
        };
        answered += 1;
        let fits = match (side, first) {
            (Some(side), Some(first)) => side * first > 0.0,
            // Past the band between two samples, at the far end or not at all.
            (Some(_), None) => true,
            (None, first) => first.is_none(),
        };
        if !fits {
            wrong.push(format!(
                "{} case {case}: {left:?}, first {first:?}, {alpha} {slant} {tilt} {carrier:?}",
                fuzz::replay()
            ));
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    assert!(10 * answered > 9 * cases, "{answered} of {cases} answered");
}

/// **What a conic dips below its end's height is bounded by its harmonic**:
/// a circle or an ellipse out of a point of a plane, and a circle out of a
/// point of a sphere, near its tangent plane, bending to either side. The
/// bound holds the deepest point of the whole curve, and is within twice it.
#[test]
fn a_dip_past_a_tangent_end_is_its_harmonics() {
    use super::carrier_distance::{dips, height};
    use geom_core::NonzeroSign;
    use test_utils::fuzz;
    let mut rng = fuzz::start("a_dip_past_a_tangent_end_is_its_harmonics");
    let mut read = 0;
    let cases = fuzz::scaled(80);
    for case in 0..cases {
        let radius = rng.log_uniform(0.1, 10.0);
        let sphere = rng.below(2) == 0;
        let frame = geom::Frame::new(
            Point3::new(0.0, 0.0, -radius),
            Vec3::unit_z(),
            Vec3::unit_x(),
        );
        let surface = if sphere {
            geom::Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            }
        } else {
            geom::Surface::Plane {
                frame: frame.with_origin(Point3::origin()),
            }
        };
        // Out of the origin along +x but for `tilt`, bending toward `out`.
        let tilt = rng.log_uniform(1e-6, 1e-2) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let turn = rng.range(-1.4, 1.4) + if rng.below(2) == 0 { 0.0 } else { PI };
        let ahead = Vec3::new(tilt.cos(), 0.0, tilt.sin());
        let out = ahead.cross(Vec3::unit_y()) * -turn.cos() + Vec3::unit_y() * turn.sin();
        let a = rng.log_uniform(0.1, 10.0);
        let centre = Point3::origin() + out * a;
        let (axis, size) = ((-out).cross(ahead), Size::fixture);
        let carrier = if sphere || rng.below(2) == 0 {
            Curve3::circle(centre, axis, size(a), -out)
        } else {
            let b = a * rng.range(0.2, 0.95);
            Curve3::ellipse(centre, axis, size(a), size(b), -out).unwrap()
        };
        let over = |t: f64| height(&surface, carrier.eval(t)).unwrap().0;
        // An end shown to stand off is no end on the surface.
        for side in [NonzeroSign::Positive, NonzeroSign::Negative] {
            let lifted = carrier
                .translated(Vec3::unit_z() * side.unit::<f64>() * -1e-3)
                .unwrap();
            assert_eq!(
                dips(&surface, &lifted, 0.0, side, 1e-4),
                None,
                "case {case}"
            );
        }
        for side in [NonzeroSign::Positive, NonzeroSign::Negative] {
            let Some(most) = dips(&surface, &carrier, 0.0, side, f64::INFINITY) else {
                continue;
            };
            // Finest by the end, where a slight tilt dips.
            let deepest = (0..=2_000)
                .map(|k| PI * 10_f64.powf(-f64::from(k) / 250.0))
                .flat_map(|t| [t, -t])
                .map(|t| -over(t) * side.unit::<f64>())
                .fold(0.0, f64::max);
            // A sphere's is over twice its radius near it, and the bound's
            // over once.
            let loose = if sphere { 2.3 } else { 1.1 };
            let step = 1e-4 * deepest + 1e-12;
            assert!(
                deepest <= most + step,
                "case {case} {side:?}: {deepest:e} past {most:e}"
            );
            if most < 1e-4 * a.min(radius) {
                read += 1;
                assert!(
                    most <= loose * deepest + step,
                    "case {case} {side:?}: {most:e} for {deepest:e}"
                );
            }
        }
    }
    assert!(read * 4 >= cases, "{read} of {cases} near a tie");
}

/// **What a piece's distance moves by is bounded by its rates at the
/// middle**, off every surface that has them, from within a radius of it on
/// either side: no point of the piece is past the range, and where the piece
/// is short the range is closer than the two bends' own.
#[test]
fn a_piece_is_bounded_by_its_distances_rates() {
    use super::carrier_distance::{by_its_rates, height};
    use test_utils::fuzz;
    let mut rng = fuzz::start("a_piece_is_bounded_by_its_distances_rates");
    let (cases, mut read) = (fuzz::scaled(400), 0);
    for case in 0..cases {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let size = rng.log_uniform(0.1, 10.0);
        let tol = geom_core::Tol::witness();
        let surface = match case % 5 {
            0 => geom::Surface::Plane { frame },
            1 => geom::Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(size, tol),
            },
            2 => geom::Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(size, tol),
            },
            3 => geom::Surface::Cone {
                frame,
                half_angle: geom::HalfAngle::fixture(rng.range(0.1, 1.4)),
            },
            _ => geom::Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(size * rng.range(1.2, 4.0), size, tol),
            },
        };
        let mut way = || {
            Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            )
            .normalize()
        };
        let (at, axis, toward) = (way(), way(), way());
        let toward = toward.cross(axis).normalize();
        let centre = Point3::origin() + at * (size * rng.range(0.5, 4.0));
        let a = rng.log_uniform(0.1, 10.0);
        let carrier = Curve3::circle(centre, axis, Size::fixture(a), toward);
        let mid = rng.range(0.0, 6.0);
        let half = rng.log_uniform(1e-5, 0.3);
        let (point, rate) = (carrier.eval(mid), carrier.deriv(mid));
        let piece = (mid - half, mid + half);
        let Some((low, high)) = by_its_rates(&surface, &carrier, (point, rate), piece) else {
            continue;
        };
        read += 1;
        let here = height(&surface, point).unwrap().0;
        let slack = 1e-14 * (1.0 + size + a) * 10.0;
        for k in -20..=20 {
            let t = mid + half * f64::from(k) / 20.0;
            let moved = height(&surface, carrier.eval(t)).unwrap().0 - here;
            assert!(
                low - slack <= moved && moved <= high + slack,
                "case {case}: {moved:e} past ({low:e}, {high:e}) on {surface:?}, {carrier:?}"
            );
        }
    }
    assert!(read * 2 >= cases, "{read} of {cases}");
}

/// **An elbow's seam leaves another elbow's wall at the least band too**,
/// where the two bend alike but for a hair: turned `δ` about the rim's
/// normal, so the two part by no more than some `δ` of their bends.
#[test]
fn an_arc_along_a_bend_leaves_it_at_the_least_band() {
    use super::carrier_distance::height;
    for eps in [1e-6, 1e-9, 1.37e-12_f64] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for tube in [1.0, 0.6] {
            let bend = 3.0;
            let torus = geom::Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.0, bend, 0.0),
                    Vec3::unit_x(),
                    Vec3::unit_z(),
                ),
                ring: geom::RingTorus::fixture(bend, tube, geom_core::Tol::witness()),
            };
            for delta in [0.1, 0.3, 1.0].map(|share: f64| share * eps.sqrt()) {
                for round in [0.0, 1.0, 2.5, 4.0, 5.5_f64] {
                    // The line the arc turns about, and the way to it.
                    let way = Vec3::new(-delta.sin(), delta.cos(), 0.0);
                    let end = Point3::new(tube * round.cos(), tube * round.sin(), 0.0);
                    let a = bend - (end - Point3::origin()).dot(way);
                    let axis = (-way).cross(Vec3::unit_z());
                    let arc = Curve3::circle(end + way * a, axis, Size::fixture(a), -way);
                    let span = Span::new(&arc, (0.0, 1.0));
                    let over = |t: f64| height(&torus, arc.eval(t)).unwrap().0;
                    let far = (1..=1000)
                        .map(|k| over(f64::from(k) / 1000.0))
                        .find(|off| off.abs() > 10.0 * eps);
                    let side = if far.unwrap() > 0.0 {
                        Leaves::Above
                    } else {
                        Leaves::Below
                    };
                    let left = departure(ANY_READING, &span, SpanEnd::Start, &torus, band);
                    assert!(
                        matches!(left, Ok(left) if left == side),
                        "ε {eps:e}, tube {tube}, δ {delta:e}, round {round}: {left:?}"
                    );
                }
            }
        }
    }
}

/// **An elbow's seam that all but rides a pipe's wall leaves it at the
/// least band too**: the arc turns in a plane `δ` off the wall's tangent
/// plane, so it runs on the wall to fourth order, dips inside by `δ²/2` and
/// stands clear only thousands of the walk's pieces on.
#[test]
fn an_arc_near_its_neutral_point_leaves_a_wall_at_the_least_band() {
    for eps in [1e-6, 1e-9, 1.37e-12_f64] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for radius in [1.0, 0.6] {
            let cylinder = geom::Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            };
            for delta in [30.0 * eps, 0.1 * eps.sqrt(), 0.3 * eps.sqrt()] {
                let out = Vec3::new(-delta.sin(), delta.cos(), 0.0);
                let a = 3.0 + radius * delta.sin();
                let end = Point3::new(radius, 0.0, 0.0);
                let axis = (-out).cross(Vec3::unit_z());
                let arc = Curve3::circle(end + out * a, axis, Size::fixture(a), -out);
                let span = Span::new(&arc, (0.0, PI / 2.0));
                let left = departure(ANY_READING, &span, SpanEnd::Start, &cylinder, band);
                assert!(
                    matches!(left, Ok(Leaves::Above)),
                    "ε {eps:e}, radius {radius}, δ {delta:e}: {left:?}"
                );
            }
        }
    }
}

/// **A length read as a cone's reach over a run is no more than any point
/// of the run has**: off either nappe, a run long or short beside its
/// distance from the apex.
#[test]
fn a_cones_reach_over_a_run_is_no_more_than_at_any_point_of_it() {
    use super::carrier_distance::{MedialDistance, cone_reach};
    use test_utils::fuzz;
    let mut rng = fuzz::start("a_cones_reach_over_a_run_is_no_more_than_at_any_point_of_it");
    let mut positive = 0;
    let cases = fuzz::scaled(300);
    for case in 0..cases {
        let alpha = rng.range(0.1, 1.4);
        let cone = geom::Surface::Cone {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let from = Point3::new(rng.range(-2.0, 2.0), 0.0, rng.range(-2.0, 2.0));
        let mut to = || rng.range(-1.0, 1.0);
        let ahead = geom_core::UnitVec3::squared(Vec3::new(to(), to(), to()));
        let length = rng.log_uniform(1e-3, 2.0);
        let line = Curve3::line(from, ahead);
        let Some(MedialDistance::Bounded(read)) = cone_reach(&cone, &line, (0.0, length), band())
        else {
            panic!("case {case}: a cone has a reach");
        };
        // The distances from a point's foot on the surface to the axis along
        // the normal and to the plane through the apex square to it.
        let least = (0..=200)
            .map(|k| line.eval(length * f64::from(k) / 200.0) - Point3::origin())
            .map(|q| q.x.hypot(q.y) * q.z.abs() / q.norm())
            .fold(f64::INFINITY, f64::min);
        assert!(read <= least, "case {case}: {read:e} past {least:e}");
        positive += usize::from(read > 0.0);
    }
    assert!(positive * 4 >= cases, "{positive} of {cases} bounded");
}

/// **An edge whose end is enclosed no closer than the band's zero leaves to
/// the side it bends to**: a circle out of a point of a plane or of a ball,
/// tangent there, over an enclosure wider than the zero.
#[test]
fn an_end_enclosed_past_the_zero_leaves_by_its_harmonic() {
    use geom_core::Interval;
    let f = <Interval as geom_core::Real>::from_f64;
    let v = |x: f64, y: f64, z: f64| Vec3::new(f(x), f(y), f(z));
    let fine = Band::new(1e-12, 1e-11).unwrap();
    let blur = Interval::from_bounds(-1.3e-12, 1.3e-12);
    let frame = |down: f64| {
        geom::Frame::new(
            Point3::new(f(0.0), f(0.0), f(-down)),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 0.0),
        )
    };
    let plane = geom::Surface::Plane { frame: frame(0.0) };
    let ball = geom::Surface::Sphere {
        frame: frame(1.0),
        radius: geom::Radius::fixture(f(1.0), geom_core::Tol::witness()),
    };
    for (surface, bend, side) in [
        (&plane, 0.5_f64, Leaves::Above),
        (&plane, -0.5, Leaves::Below),
        (&ball, 0.5, Leaves::Above),
        (&ball, -0.5, Leaves::Below),
    ] {
        let circle = Curve3::circle(
            Point3::new(f(0.0), f(0.0), f(bend) + blur),
            v(0.0, -bend.signum(), 0.0),
            Size::fixture(f(0.5)),
            v(0.0, 0.0, -bend.signum()),
        );
        let span = Span::new(&circle, (f(0.0), f(1.0)));
        let left = departure(ANY_READING, &span, SpanEnd::Start, surface, fine);
        assert!(
            left.as_ref().is_ok_and(|got| *got == side),
            "{bend} off {:?}: {left:?}",
            surface.kind()
        );
    }
}

/// **A nearly closed arc whose far end stands in the band's gap off the
/// surface leaves the end that meets it by a point known clear**: the ends
/// stand 15ε apart, so the crossing reading's one window, over the far end,
/// holds the departure's own meeting as well, and no stretch past that
/// meeting is known to hold no other. The arc up to the known point is shown
/// on its side or Zero, which needs no such stretch. The arc stands a unit
/// and more off the plane, so `On` would be false.
#[test]
fn a_window_over_the_departures_start_leaves_by_a_known_point() {
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let (s, c) = 0.3f64.sin_cos();
    let ahead = Vec3::new(c, 0.0, s);
    let out = Vec3::new(s, 0.0, -c);
    let circle = Curve3::circle(
        Point3::origin() - out,
        out.cross(ahead),
        Size::fixture(1.0),
        out,
    );
    let span = Span::new(&circle, (0.0, std::f64::consts::TAU - 15.0 * ZERO));
    let left = departure(ANY_READING, &span, SpanEnd::Start, &plane, band());
    assert!(matches!(left, Ok(Leaves::Above)), "{left:?}");
}
