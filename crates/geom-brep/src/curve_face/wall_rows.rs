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
        let span = Span::new(&circle, whole);
        let left = |from| departure(ANY_READING, &span, from, &cylinder, band());
        let (start, stop) = (left(SpanEnd::Start), left(SpanEnd::Stop));
        assert!(matches!(start, Ok(Leaves::Below)), "{gap:e}: {start:?}");
        assert!(matches!(stop, Ok(Leaves::Above)), "{gap:e}: {stop:?}");
    }
}

/// **A nearly closed arc whose far end stands in the band's gap off the
/// surface refuses, from the end that meets it too**: the ends stand 15ε
/// apart, so the crossing reading's one window, over the far end, holds the
/// departure's own meeting as well, and nothing past that meeting is read.
/// The arc stands a unit and more off the plane, so `On` would be false.
/// Red where a window over the stretch's start leaves the stretch.
#[test]
fn a_window_over_the_departures_start_leaves_nothing_read() {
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
    assert!(
        matches!(
            left,
            Err(super::carrier_distance::DepartureRefusal::Cross(_))
        ),
        "{left:?}"
    );
}
