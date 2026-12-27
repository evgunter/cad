//! **Each pair of kinds lists the closed-form curves it may share, and each
//! reads as what it is** (`geom_brep::shared_curves`): a pair posed on such a
//! curve, in either order, lists one that stands there, and it reads with the
//! tag its kind and pose give.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use core::f64::consts::{FRAC_PI_2, PI};
use geom::{ConeSlope, Curve3, Frame, Line, Radius, RingTorus, SectionAxes, Surface, SurfaceKind};
use geom_brep::{Beside, CurveKind, ExtentBall, SharedCurveTag, curve_kinds, shared_curves};
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, RigidMotion, Size, Tol, UnitVec3, Vec3};

const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);
const O: Vec3<f64> = Vec3::new(0.0, 0.0, 0.0);

fn frame(at: Vec3<f64>, axis: Vec3<f64>) -> Frame<f64> {
    let axis = UnitVec3::along(axis);
    let (toward, _) = axis.orthonormal_basis();
    Frame::of_motion(&RigidMotion::squared_about_stated(
        Point3::origin() + at,
        axis,
        toward,
    ))
}

fn plane(at: Vec3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: frame(at, normal),
    }
}

fn rod(at: Vec3<f64>, axis: Vec3<f64>, radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(at, axis),
        radius: Radius::fixture(radius, Tol::witness()),
    }
}

/// A rod along `z` whose section runs `a` along `x` and `b` along `y`.
fn oval(at: Vec3<f64>, a: f64, b: f64) -> Surface<f64> {
    let z = UnitVec3::along(Z);
    Surface::EllipticCylinder {
        frame: Frame::of_motion(&RigidMotion::squared_about_stated(
            Point3::origin() + at,
            z,
            X,
        )),
        section: SectionAxes::fixture(a, b, Tol::witness()),
    }
}

fn ball(at: Vec3<f64>, radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(at, Z),
        radius: Radius::fixture(radius, Tol::witness()),
    }
}

fn cone(apex: Vec3<f64>, axis: Vec3<f64>, half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        frame(apex, axis),
        ConeSlope::fixture_half_angle(half_angle),
    ))
}

fn torus(at: Vec3<f64>, axis: Vec3<f64>, ring: f64, tube: f64) -> Surface<f64> {
    Surface::Torus {
        frame: frame(at, axis),
        ring: RingTorus::fixture(ring, tube, Tol::witness()),
    }
}

/// The bend of `ring` that a pipe of radius 0.25 along `z` runs into at the
/// origin, toward azimuth `toward`.
fn bend(ring: f64, toward: f64) -> Surface<f64> {
    let d = Vec3::new(toward.cos(), toward.sin(), 0.0);
    torus(d * ring, Z.cross(d), ring, 0.25)
}

/// The circle about the `z` axis at `height`.
fn round(height: f64, radius: f64) -> Curve3<f64> {
    Curve3::circle(Point3::origin() + Z * height, Z, Size::fixture(radius), X)
}

fn straight(at: Vec3<f64>, dir: Vec3<f64>) -> Curve3<f64> {
    Curve3::Line(Line {
        origin: Point3::origin() + at,
        dir: UnitVec3::along(dir),
    })
}

struct Row {
    name: &'static str,
    walls: [Surface<f64>; 2],
    on: Curve3<f64>,
    meeting: SharedCurveTag,
}

fn rows() -> Vec<Row> {
    use SharedCurveTag::{Crossing, Sided, SidedBeside, Touching};
    let half = 0.3_f64;
    // The ball in the cone, 1 m up its axis.
    let (deep, foot) = (half.sin(), half.cos().powi(2));
    // The tube outside the cone's wall, 1.5 m along it.
    let (sin, cos) = half.sin_cos();
    let along = (1.5 * sin, 1.5 * cos);
    let outside = (along.0 + 0.1 * cos, along.1 - 0.1 * sin);
    let slope = |rise: f64, run: f64| (rise / run).atan();
    let row = |name, a, b, on, meeting| Row {
        name,
        walls: [a, b],
        on,
        meeting,
    };
    vec![
        row(
            "a rod on a plane",
            plane(X * 0.25, X),
            rod(O, Z, 0.25),
            straight(X * 0.25, Z),
            Sided,
        ),
        row(
            "two rods side by side",
            rod(O, Z, 0.25),
            rod(X * 0.75, Z, 0.5),
            straight(X * 0.25, Z),
            Sided,
        ),
        row(
            "a rod in a bore",
            rod(O, Z, 0.25),
            rod(X * -0.75, Z, 1.0),
            straight(X * 0.25, Z),
            Sided,
        ),
        row(
            "an oval rod on a plane",
            plane(X * 0.5, X),
            oval(O, 0.5, 0.25),
            straight(X * 0.5, Z),
            Sided,
        ),
        row(
            "a rod beside an oval one",
            rod(O, Z, 0.25),
            oval(X * 0.75, 0.5, 0.25),
            straight(X * 0.25, Z),
            SidedBeside,
        ),
        row(
            "a rod in an oval bore",
            rod(O, Z, 0.25),
            oval(X * -0.75, 1.0, 0.8),
            straight(X * 0.25, Z),
            SidedBeside,
        ),
        row(
            "a rod that an oval one touches and runs out through",
            rod(O, Z, 1.0),
            oval(X * -1.0, 2.0, 1.0),
            straight(X, Z),
            SidedBeside,
        ),
        row(
            "two oval rods side by side",
            oval(O, 0.25, 0.5),
            oval(X * 0.75, 0.5, 0.25),
            straight(X * 0.25, Z),
            SidedBeside,
        ),
        row(
            "a ball in a bore",
            rod(O, Z, 0.25),
            ball(Z * 0.3, 0.25),
            round(0.3, 0.25),
            Sided,
        ),
        row(
            "a ring on a plane",
            plane(Z * 0.25, Z),
            torus(O, Z, 1.0, 0.25),
            round(0.25, 1.0),
            Sided,
        ),
        row(
            "a ring under a plane, its normal down",
            plane(Z * -0.25, Z * -1.0),
            torus(O, Z, 1.0, 0.25),
            round(-0.25, 1.0),
            Sided,
        ),
        row(
            "a ball in a ring",
            ball(O, 0.75),
            torus(O, Z, 1.0, 0.25),
            round(0.0, 0.75),
            Sided,
        ),
        row(
            "a ring on a rod",
            rod(O, Z, 0.75),
            torus(O, Z, 1.0, 0.25),
            round(0.0, 0.75),
            Sided,
        ),
        row(
            "a ring on a ring",
            torus(O, Z, 1.0, 0.2),
            torus(Z * 0.4, Z, 1.3, 0.3),
            round(0.16, 1.12),
            Sided,
        ),
        row(
            "a ball in a cone",
            cone(O, Z, half),
            ball(Z, deep),
            round(foot, deep * cos),
            SidedBeside,
        ),
        row(
            "a ring round a cone's lower nappe",
            cone(O, Z, half),
            torus(Z * -outside.1, Z, outside.0, 0.1),
            round(-along.1, along.0),
            SidedBeside,
        ),
        row(
            "a straight into a bend",
            rod(Z * -2.0, Z, 0.25),
            bend(1.0, 0.4),
            round(0.0, 0.25),
            Touching,
        ),
        row(
            "a bend into a bend",
            bend(1.0, 0.0),
            bend(1.5, 2.0),
            round(0.0, 0.25),
            Touching,
        ),
        row(
            "a ball at a bend's end",
            ball(O, 0.25),
            bend(1.0, 0.0),
            round(0.0, 0.25),
            Touching,
        ),
        row(
            "a wider ball at a bend's end",
            ball(Z * -0.6, 0.65),
            bend(1.0, 0.0),
            round(0.0, 0.25),
            Crossing,
        ),
        row(
            "a taper into a bend",
            cone(Z * -1.0, Z, slope(0.25, 1.0)),
            bend(1.0, 0.0),
            round(0.0, 0.25),
            Crossing,
        ),
        row(
            "a flare at its waist",
            bend(1.0, 0.0),
            torus(O, Z, 0.75, 0.5),
            round(0.0, 0.25),
            Touching,
        ),
        row(
            "a flare off its waist",
            bend(1.0, 0.0),
            torus(Z * 0.3, Z, 0.65, 0.5),
            round(0.0, 0.25),
            Crossing,
        ),
        row(
            "a cone on a plane",
            cone(O, Vec3::new(0.3, 0.0, 1.0), slope(0.3, 1.0)),
            plane(O, X),
            straight(O, Z),
            Touching,
        ),
        row(
            "a cone on a rod",
            cone(O, Vec3::new(0.3, 0.0, 1.0), slope(0.3, 1.0)),
            rod(X * -0.4, Z, 0.4),
            straight(O, Z),
            Touching,
        ),
        row(
            "a cone on a cone",
            cone(O, Vec3::new(0.3, 0.0, 1.0), slope(0.3, 1.0)),
            cone(Z * -1.0, Vec3::new(-0.2, 0.0, 1.0), slope(0.2, 1.0)),
            straight(O, Z),
            Touching,
        ),
        row(
            "two cones on one axis",
            cone(O, Z, slope(0.5, 1.0)),
            cone(Z * 4.0, Z * -1.0, slope(0.5, 1.0)),
            round(2.0, 1.0),
            Crossing,
        ),
    ]
}

/// A circle's centre.
fn halfway(circle: &Curve3<f64>) -> Point3<f64> {
    let start = circle.eval(0.0);
    start + (circle.eval(PI) - start) * 0.5
}

/// How far `curve` stands off `on` at a few of its points.
fn apart(curve: &Curve3<f64>, on: &Curve3<f64>) -> f64 {
    let off = |p: Point3<f64>| match on {
        Curve3::Line(line) => line.distance(p),
        Curve3::Circle(circle) => {
            let out = p - halfway(on);
            let height = out.z;
            (out.x.hypot(out.y) - circle.radius()).hypot(height)
        }
        _ => panic!("a line or a circle"),
    };
    [0.0, 1.3, 2.9, 4.4]
        .into_iter()
        .map(|t| off(curve.eval(t)))
        .fold(0.0, f64::max)
}

#[test]
fn a_pair_on_a_curve_lists_it_and_reads_it_with_its_tag_in_either_order() {
    for row in rows() {
        let name = row.name;
        let middle = row.on.eval(FRAC_PI_2);
        let beside = Beside {
            center: match &row.on {
                Curve3::Line(_) => middle,
                circle => halfway(circle),
            },
            line: row.on.as_line(),
            middle,
        };
        let [a, b] = &row.walls;
        for (a, b) in [(a, b), (b, a)] {
            let reach = ExtentBall::of_box(
                middle - Vec3::new(0.5, 0.5, 0.5),
                middle + Vec3::new(0.5, 0.5, 0.5),
            );
            let listed = shared_curves(a, b, &beside, reach, fixture_lever(3.0));
            assert!(
                listed
                    .iter()
                    .all(|c| curve_kinds(a.kind(), b.kind()).contains(&c.kind())),
                "{name}: a kind the pair does not have"
            );
            let there: Vec<_> = listed
                .iter()
                .filter(|c| apart(c.curve(), &row.on) < 1e-12)
                .filter_map(|c| c.read(band()).unwrap_or_else(|e| panic!("{name}: {e:?}")))
                .collect();
            assert!(!there.is_empty(), "{name}: none of {listed:?}");
            for (curve, meeting) in there {
                assert_eq!(meeting, row.meeting, "{name}");
                assert!(apart(&curve, &row.on) < 1e-12, "{name}: {curve:?}");
            }
        }
    }
}

/// **The touch placed for two walls is the one beside the print, and is no
/// answer for an edge that runs elsewhere.** An edge that the two cross along
/// has no curve placed on it. Where they touch along two, each print has its
/// own placed, printed on it or 1e-6 off, and neither is read as shared: the
/// pair's reading states one line.
#[test]
fn a_touch_of_two_walls_is_placed_beside_the_print() {
    let listed = |walls: &[Surface<f64>; 2], at: Vec3<f64>| {
        let middle = Point3::origin() + at + Z * 0.1;
        let beside = Beside {
            center: middle,
            line: straight(at, Z).as_line(),
            middle,
        };
        let half = Vec3::new(3.0, 3.0, 3.0);
        let reach = ExtentBall::of_box(middle - half, middle + half);
        let [a, b] = walls;
        [(a, b), (b, a)].map(|(a, b)| {
            shared_curves(a, b, &beside, reach, fixture_lever(3.0))
                .into_iter()
                .filter(|c| apart(c.curve(), &straight(at, Z)) < 2e-6)
                .map(|c| (c.curve().clone(), c.read(band()).expect("it reads")))
                .collect::<Vec<_>>()
        })
    };
    // They touch at `x = 1`, and cross where `3x² − 2x − 1 = 0` again.
    let crossing = [rod(O, Z, 1.0), oval(X * -1.0, 2.0, 1.0)];
    let x = -1.0_f64 / 3.0;
    let y = (1.0 - x * x).sqrt();
    for side in [y, -y] {
        let found = listed(&crossing, Vec3::new(x, side, 0.0));
        assert!(found.iter().all(Vec::is_empty), "{found:?}");
    }
    let twice = [rod(O, Z, 1.0), oval(O, 2.0, 1.0)];
    for side in [1.0, -1.0] {
        let own = Vec3::new(0.0, side, 0.0);
        for off in [O, Vec3::new(1e-6, 1e-6, 0.0)] {
            for found in listed(&twice, own + off) {
                let [(curve, read)] = &found[..] else {
                    panic!("one line is placed: {found:?}")
                };
                assert!(apart(curve, &straight(own, Z)) < 1e-12, "{curve:?}");
                assert!(read.is_none(), "{read:?}");
            }
        }
    }
}

/// **The table is the pair's and not its order's**, and says none for a kind
/// that no closed form is read of.
#[test]
fn the_kinds_a_pair_shares_do_not_turn_on_its_order() {
    use SurfaceKind::{
        Approx, Cone, Cylinder, EllipticCylinder, Nurbs, Plane, Sphere, Spheroid, Spindle, Torus,
    };
    let all = [
        Plane,
        Cylinder,
        EllipticCylinder,
        Cone,
        Sphere,
        Spheroid,
        Torus,
        Spindle,
        Nurbs,
        Approx,
    ];
    for a in all {
        for b in all {
            assert_eq!(curve_kinds(a, b), curve_kinds(b, a), "{a:?} and {b:?}");
            if matches!(a, Spheroid | Spindle | Nurbs | Approx) {
                assert_eq!(curve_kinds(a, b), &[] as &[CurveKind], "{a:?} and {b:?}");
            }
        }
    }
    // Every row's pair is one the table has, and it has no other.
    for a in all {
        for b in all {
            let posed = rows().iter().any(|row| {
                let [one, two] = &row.walls;
                (one.kind(), two.kind()) == (a, b) || (two.kind(), one.kind()) == (a, b)
            });
            assert_eq!(posed, !curve_kinds(a, b).is_empty(), "{a:?} and {b:?}");
        }
    }
}
