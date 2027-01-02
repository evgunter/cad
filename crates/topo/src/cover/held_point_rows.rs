//! **A point a cover holds is read on it**: the distance
//! [`super::holds_points`] decides on ([`super::HoldsBy::off`]), on each
//! kind of cover it is asked of. It is read bare, so what it is off by is
//! its rounding, which the admission floor holds (the geom-core README,
//! "Float rounding"), and a point past the band's zero off its surface is
//! not held, wherever the two stand.

use geom::cover::{Cover, ParamWindow};
use geom::{Frame, Surface};
use geom_core::spline::SpanLocate;
use geom_core::test_support::RawEnds;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};
use test_utils::admission::{Draw, Held, Reading, at_corners, family, in_the_box, up_to_the_box};

use crate::admission_family_rows::{admits, floor};

/// A cover a face is read by: a plane's hull of its boundary, a wall and a
/// frustum cut off at their ends, a whole sphere and torus, and a window of
/// each.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Hull,
    Disc,
    Wall,
    Frustum,
    Sphere,
    Torus,
    SphereWindow,
    TorusWindow,
}

const KINDS: [Kind; 8] = [
    Kind::Hull,
    Kind::Disc,
    Kind::Wall,
    Kind::Frustum,
    Kind::Sphere,
    Kind::Torus,
    Kind::SphereWindow,
    Kind::TorusWindow,
];

/// The stated data of a draw: a frame, two lengths, and a point of the
/// region where it ends, all at `f64`.
struct Stated {
    frame: Frame<f64>,
    lengths: (f64, f64),
    /// The azimuth and the latitude of [`Self::on`].
    at: (f64, f64),
    on: Point3<f64>,
}

fn stated(kind: Kind, d: &Draw) -> Stated {
    let axis = Vec3::new(d.a[0], d.a[1], d.a[2]);
    let frame = Frame::new(
        Point3::new(d.p[0], d.p[1], d.p[2]),
        axis,
        axis.orthonormal_basis().0,
    );
    let (r, l) = (d.lengths[0], d.lengths[1]);
    let turn = f64::atan2(d.b[1], d.b[0]);
    let tilt = f64::atan2(d.cs.1, d.cs.0.abs());
    let out = frame.u_ref() * turn.cos() + frame.v_ref() * turn.sin();
    let way = out * tilt.cos() + axis * tilt.sin();
    let on = frame.origin()
        + match kind {
            Kind::Hull | Kind::Disc => out * r,
            Kind::Wall => out * r + axis * l,
            Kind::Frustum => out * (0.6 * l) + axis * (0.8 * l),
            Kind::Sphere | Kind::SphereWindow => way * r,
            Kind::Torus | Kind::TorusWindow => out * (r + l) + way * r,
        };
    Stated {
        frame,
        lengths: (r, l),
        at: (turn, tilt),
        on,
    }
}

/// The cover, at `T`.
fn cover<T: SpanLocate>(kind: Kind, s: &Stated) -> Cover<T> {
    let x = T::from_f64;
    let point = |p: Point3<f64>| Point3::new(x(p.x), x(p.y), x(p.z));
    let frame = s.frame.fixture_at(x);
    let (r, l) = (x(s.lengths.0), x(s.lengths.1));
    let (turn, tilt) = s.at;
    let window = |end: f64| ParamWindow::new(x(end - 0.5), x(end));
    let origin = s.frame.origin();
    let ends = Cover::points(vec![point(origin), point(s.on)]).unwrap();
    match kind {
        Kind::Hull => {
            let far = s.on + s.frame.axis() * s.lengths.1;
            let held = vec![point(s.on), point(origin), point(far)];
            Cover::points(held).unwrap().convex()
        }
        Kind::Disc => Cover::arc(&frame, (r, r), window(turn)).unwrap().convex(),
        Kind::Wall => Cover::wall(&frame, r, &ends).unwrap(),
        Kind::Frustum => Cover::cone(&frame, geom::ConeSlope::fixture(x(0.75)), &ends).unwrap(),
        Kind::Sphere => Cover::sphere(&frame, r).unwrap(),
        Kind::Torus => Cover::torus(&frame, r + l, r).unwrap(),
        Kind::SphereWindow => {
            Cover::patch(&frame, (T::zero(), r), window(turn), window(tilt)).unwrap()
        }
        Kind::TorusWindow => Cover::patch(&frame, (r + l, r), window(turn), window(tilt)).unwrap(),
    }
}

/// How far the cover stands off its own point, as the site reads it.
fn stands<T: SpanLocate>(kind: Kind, s: &Stated) -> T {
    let x = T::from_f64;
    let on = Point3::new(x(s.on.x), x(s.on.y), x(s.on.z));
    super::HoldsBy::Cover(&cover(kind, s)).off(on)
}

/// **How far the point truly stands off the region, at most**: its distance
/// from the point of the region at its azimuth and latitude, enclosed.
fn truly(kind: Kind, s: &Stated) -> f64 {
    let x = <Interval as Real>::from_f64;
    let frame = s.frame.fixture_at(x);
    let (r, l) = (x(s.lengths.0), x(s.lengths.1));
    let (sin, cos) = x(s.at.0).sin_cos();
    let (up, across) = x(s.at.1).sin_cos();
    let (out, axis) = (frame.u_ref() * cos + frame.v_ref() * sin, frame.axis());
    let way = out * across + axis * up;
    let from = match kind {
        // The hull is of the point itself.
        Kind::Hull => return 0.0,
        Kind::Disc => out * r,
        Kind::Wall => out * r + axis * l,
        Kind::Frustum => out * (x(0.6) * l) + axis * (x(0.8) * l),
        Kind::Sphere | Kind::SphereWindow => way * r,
        Kind::Torus | Kind::TorusWindow => out * (r + l) + way * r,
    };
    let on = Point3::new(x(s.on.x), x(s.on.y), x(s.on.z));
    (on - (frame.origin() + from)).norm().hi()
}

/// **A cover stands off its own point by no more than the floor**, on each
/// kind, at the corners of the box the session-box door admits and anywhere
/// in it: the reading is within the floor of the point's true distance,
/// which lies between zero and [`truly`]. The reading's own enclosure is not
/// the measure: a torus's takes its frame's deviation from a unit frame
/// twice over, and is wider than the floor where the reading is not off by
/// a fifth of it.
#[test]
fn a_cover_stands_off_its_own_point_within_the_floor() {
    let f = floor();
    let lengths = |rng: &mut test_utils::fuzz::Rng| {
        [rng.log_uniform(1e-3, 1e2), rng.log_uniform(1e-3, 1e2), 0.0]
    };
    let radii = |[r, l, _]: [f64; 3]| [2.0 * r + l, 0.0];
    for kind in KINDS {
        let read = |d: &Draw| {
            let s = stated(kind, d);
            vec![Reading {
                value: stands::<f64>(kind, &s),
                lo: 0.0,
                hi: truly(kind, &s),
            }]
        };
        family(
            &f,
            &format!("holds_points on a {kind:?}"),
            Held::ToTheBudget,
            lengths,
            |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
            read,
        );
        family(
            &f,
            &format!("holds_points on a {kind:?} in the box"),
            Held::ToTheBudget,
            up_to_the_box(lengths),
            |rng, l| in_the_box(&f, &admits, rng, l, radii(l)),
            read,
        );
    }
}

/// **A point past the band's zero off its sphere is not held in silence**,
/// a zero and a half to three zeros off, near the origin and out where a
/// coordinate's own rounding is a share of the zero: it stands in the band's
/// gap, and its question is left on the record. *Breaks if* the distance is
/// moved toward zero by a rounding charged at the point's own size: the
/// farthest ball then holds a point three zeros off it, and the cover kept
/// for a bound from above is short of it by as much.
#[test]
fn a_point_past_the_zero_off_its_sphere_is_not_held_in_silence() {
    let band = Band::linear(Tol::witness()).unwrap();
    let extent = floor().extent;
    for (centre, r) in [(0.0, 0.3), (0.69, 0.3), (0.1, 0.89)] {
        let centre = Point3::new(centre, centre, centre);
        let centre = Point3::origin() + (centre - Point3::origin()) * extent;
        let frame = Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
        let radius = geom::Radius::fixture(r * extent, Tol::witness());
        let sphere = Surface::Sphere { frame, radius };
        for (off, open) in [(0.0, 0), (1.5, 1), (2.0, 1), (3.0, 1)] {
            let way = Vec3::new(1.0, 1.0, 1.0).normalize();
            let point = centre + way * (r * extent + off * band.zero());
            let (kept, log) = geom_core::k_stats::detached(|| {
                super::minted_face_cover(&sphere, &[], &[point], band)
            });
            assert!(kept.is_some(), "{centre:?}, {off} zeros: not decided off");
            let left = log.recorded().escalations.len();
            assert_eq!(left, open, "{centre:?}, {off} zeros off");
        }
    }
}
