//! **A certified carrier runs its section's arc once** (C2's limb 3,
//! `ssi::onward`): one that backs up along the section by more than ε
//! refuses typed, and one that backs up by less certifies, at every door
//! that reads the uniqueness of an arc.
//!
//! The carriers are the segment of a straight section on a C¹ quadratic
//! whose two turns are hairpins `0.8 ε` wide, so each lies within ε of
//! both surfaces everywhere, and its speed is never zero. Only which way
//! it runs differs.
//!
//! Red under:
//!
//! - the reading left out, at any one of the four tubes (`20 cm` and
//!   `2 ε` there);
//! - the reading taken at the carrier's stations alone (every reversal
//!   between them);
//! - a carrier refused for backing up at all (`0.9 ε`);
//! - the reading left out at a stretch beside an end (the end rows).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::test_support::hairpin::hairpin;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::ssi::OneArcRefusal;
use geom_brep::{AnalyticRung3Refusal, PlaneNurbsRefusal};
use geom_core::spline::KnotVector;
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Vec3};

use crate::shared::tol::band;

/// The segment every carrier runs, on the planes `x = 0` and `y = 0`.
const SEGMENT: (Point3<f64>, Point3<f64>) =
    (Point3::new(0.0, 0.0, 0.25), Point3::new(0.0, 0.0, 1.25));

fn plane(normal: Vec3<f64>, along: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, along),
    }
}

/// A flat bilinear wall through four corners, rows then columns.
fn wall(corners: [Point3<f64>; 4]) -> NurbsSurface<f64> {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(knots(), knots(), corners.to_vec(), vec![1.0; 4]).unwrap()
}

/// Two walls crossing square along the diagonal [`DIAGONAL`], off both
/// charts' rows: the flat unit square, and a vertical one.
fn walls() -> (NurbsSurface<f64>, NurbsSurface<f64>) {
    let flat = |x, y| Point3::new(x, y, 0.0);
    let up = |t: f64, z| Point3::new(0.1 + 0.6 * t, 0.1 + 0.8 * t, z);
    (
        wall([
            flat(0.0, 0.0),
            flat(0.0, 1.0),
            flat(1.0, 0.0),
            flat(1.0, 1.0),
        ]),
        wall([up(-0.1, -0.5), up(-0.1, 0.5), up(1.1, -0.5), up(1.1, 0.5)]),
    )
}

/// The segment the two walls' carriers run.
const DIAGONAL: (Point3<f64>, Point3<f64>) =
    (Point3::new(0.1, 0.1, 0.0), Point3::new(0.7, 0.9, 0.0));

/// The 45° cone about `z` whose ruling in `y = 0` is the segment turned
/// onto it.
fn cone() -> Surface<f64> {
    Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
    }
}

/// What a door said of how the carrier runs: that it certified, or the
/// cause it refused the arc by.
type Said = Result<(), OneArcRefusal>;

fn analytic(c: &NurbsCurve3<f64>, a: &Surface<f64>, b: &Surface<f64>) -> Said {
    geom_brep::analytic_rung3(c, (0.0, 1.0), a, b, band()).map_err(|e| match e {
        AnalyticRung3Refusal::TubeNotOneArc { cause, .. } => cause,
        other => panic!("the refusal is the arc's: {other:?}"),
    })
}

fn chart(got: Result<geom_brep::PlaneNurbsLimbs<f64>, PlaneNurbsRefusal>) -> Said {
    got.map(|_| ()).map_err(|e| match e {
        PlaneNurbsRefusal::TubeNotOneArc { cause, .. } => cause,
        other => panic!("the refusal is the arc's: {other:?}"),
    })
}

/// The four tubes' doors on one reversal, by name: two planes, whose
/// section states its tube; a cone and a plane through a ruling, whose
/// tube is the ℝ³ chain; a plane and a wall; two walls.
fn doors(back: f64, from: f64) -> [(&'static str, Said); 4] {
    let width = 0.8 * band().zero();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let straight = hairpin(SEGMENT, x, width, back, from);
    let turned = |p: Point3<f64>| Point3::new(p.z, 0.0, p.z);
    let ruling = hairpin((turned(SEGMENT.0), turned(SEGMENT.1)), y, width, back, from);
    let (flat, upright) = walls();
    let diagonal = Curve3::Nurbs(Arc::new(hairpin(DIAGONAL, z, width, back, from)));
    let across = Surface::Plane {
        frame: geom::Frame::new(
            DIAGONAL.0,
            Vec3::new(0.8, -0.6, 0.0),
            Vec3::new(0.6, 0.8, 0.0),
        ),
    };
    let lever = || fixture_lever(1.0);
    [
        (
            "two planes",
            analytic(&straight, &plane(x, y), &plane(y, z)),
        ),
        (
            "a cone and a plane",
            analytic(&ruling, &cone(), &plane(y, z)),
        ),
        (
            "a plane and a wall",
            chart(geom_brep::plane_nurbs_limbs(
                &diagonal,
                (0.0, 1.0),
                &across,
                &flat,
                lever(),
                band(),
            )),
        ),
        (
            "two walls",
            chart(geom_brep::nurbs_pair_limbs(
                &diagonal,
                (0.0, 1.0),
                &flat,
                &upright,
                lever(),
                band(),
            )),
        ),
    ]
}

/// A reversal past ε refuses at every door, naming a fall no less than
/// the reversal; the straight carrier and one that backs up within ε
/// certify.
#[test]
fn a_carrier_backs_up_by_eps_at_most() {
    let eps = band().zero();
    for back in [0.0, 0.9 * eps] {
        for (door, said) in doors(back, 0.5) {
            assert_eq!(said, Ok(()), "{door}, backing up {:.1} ε", back / eps);
        }
    }
    for back in [2.0 * eps, 1e-3, 0.2] {
        for (door, said) in doors(back, 0.5) {
            let Err(OneArcRefusal::TurnsBack { by: Some(by) }) = said else {
                panic!("{door} refuses a carrier backing up {back:e} m: {said:?}");
            };
            // A hairpin rounds its corner, so the reversal falls short of
            // the net's by a share of its width.
            assert!(
                by >= back - eps && by > eps,
                "{door} reads {by:e} m of a reversal of {back:e} m"
            );
        }
    }
}

/// The same beside either end of the carrier.
#[test]
fn a_carrier_does_not_back_up_beside_an_end() {
    for from in [0.0, 0.875] {
        for back in [2.0 * band().zero(), 0.05] {
            for (door, said) in doors(back, from) {
                assert!(
                    matches!(said, Err(OneArcRefusal::TurnsBack { by: Some(_) })),
                    "{door} refuses a reversal of {back:e} m at {from} of the way: {said:?}"
                );
            }
        }
    }
}
