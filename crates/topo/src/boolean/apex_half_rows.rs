//! **A Boolean reads a cone's apex on the half its face lies on, whichever way
//! its seam leaves it** ([`crate::sector_face::ConeApex::nappe`]).
//!
//! The cone of [`crate::census::apex_seam_rows`], its apex at the origin and
//! opening up: its seam a line, or a spline that leaves the apex 14° off its
//! ruling, toward the other half of the double cone. The two are one solid to
//! within ε, so the straight one is what the other is read against.
//!
//! Where no spline that ends at an apex certifies, at an `ε` finer than 1e-9,
//! there is no other to read, and the rows that hold the one to the other test
//! nothing.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::{Operand, SideCode};
use crate::census::apex_seam_rows::{HIGH, LEAST, WIDE, cone, cone_to};
use crate::offset_nappe::Nappe;
use crate::test_support_fixtures::{brick, prism_z};
use crate::{AtRestBody, Body, BooleanResult, intersect, subtract, union};
use geom_core::{Affine3, Point3, Tol, Vec3};

type P = Point3<f64>;

fn tol() -> Tol {
    Tol::witness()
}

/// `body` turned about the origin, a finished operand.
fn turned(body: &Body<f64>, turns: &[(Vec3<f64>, f64)]) -> AtRestBody<f64> {
    let mut body = body.clone();
    for &(axis, by) in turns {
        let by = Affine3::rotation_about_axis(P::origin(), axis.normalize(), by);
        let by = geom_core::test_support::rigid(&by, tol());
        body = crate::transform_rigid(&body, &by).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    crate::test_support::finished("an operand", body, tol())
}

/// The cone on each half of its surface's double cone, with its seam straight
/// and leaning. No spline seam where it does not certify.
fn cones() -> Vec<[AtRestBody<f64>; 2]> {
    if tol().eps() < LEAST {
        return Vec::new();
    }
    let pair = |half| [0.0, 14_f64.to_radians()].map(|off| turned(&cone(off, half), &[]));
    [Nappe::Opening, Nappe::Mirror].map(pair).to_vec()
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let resolution = crate::test_support::pinned_resolution(tol());
    let read = crate::mass_properties(body, tol(), resolution).unwrap();
    read.enclosure.volume
}

/// What an operation gives: its volume, its faces, and the class of every
/// operand edge it read beside a vertex.
#[derive(Debug, PartialEq)]
struct Given {
    faces: usize,
    classes: Vec<super::EdgePieceClass>,
}

fn given(what: &str, result: Result<BooleanResult<f64>, crate::BooleanError>) -> (f64, Given) {
    match result.unwrap_or_else(|e| panic!("{what}: {e:?}")) {
        BooleanResult::Empty => (
            0.0,
            Given {
                faces: 0,
                classes: Vec::new(),
            },
        ),
        BooleanResult::Body(made) => (
            volume(&made.body),
            Given {
                faces: made.body.faces().count(),
                classes: made.naming.edge_classes,
            },
        ),
    }
}

/// The union, the intersection and the difference of each cone and `other`,
/// the leaning seam's held to the straight one's; the straight one's returned.
fn alike(what: &str, other: &AtRestBody<f64>) -> Vec<(f64, Given)> {
    let mut all = Vec::new();
    for [straight, leaning] in cones() {
        let ops = |cone: &AtRestBody<f64>| {
            [
                ("∪", union(cone, other, tol())),
                ("∩", intersect(cone, other, tol())),
                ("∖", subtract(cone, other, tol())),
            ]
            .map(|(op, result)| given(&format!("{what} {op}"), result))
        };
        for (want, got) in ops(&straight).into_iter().zip(ops(&leaning)) {
            assert!((want.0 - got.0).abs() <= 1e-9, "{what}: {want:?} {got:?}");
            assert_eq!(want.1, got.1, "{what}");
            all.push(want);
        }
    }
    all
}

/// A cube of side 0.03, one corner at the apex and its diagonal up the axis.
fn cube() -> AtRestBody<f64> {
    let side = (0.0, 0.03);
    let up = (Vec3::new(1.0, -1.0, 0.0), (1.0 / 3_f64.sqrt()).acos());
    turned(&brick(side, side, side, tol()), &[up])
}

/// The classes of `operand`'s edges.
fn classes(given: &Given, operand: Operand) -> Vec<SideCode> {
    let rows = given.classes.iter().filter(|row| row.operand == operand);
    rows.map(|row| row.class).collect()
}

/// **A cube's edges at the apex are recorded inside the cone they are in**, the
/// cube wholly inside it. Red where the half is taken off the seam: the
/// intersection builds as before, with the three edges recorded `Out`.
#[test]
fn a_cubes_edges_at_an_apex_are_in_the_cone_it_stands_in() {
    let leaning = tol().eps() >= LEAST;
    let off = if leaning { 14_f64.to_radians() } else { 0.0 };
    let cone = turned(&cone(off, Nappe::Opening), &[]);
    let (held, given) = given("a cube in the cone", intersect(&cone, &cube(), tol()));
    assert!((held - 0.03_f64.powi(3)).abs() <= 1e-9, "{held}");
    assert_eq!(classes(&given, Operand::B), [SideCode::In; 3], "{given:?}");
}

/// The same in every operation, on either half, and the results alike.
#[test]
fn a_cube_in_a_cone_at_its_apex_is_read_alike_in_every_operation() {
    for (volume, given) in alike("a cube in the cone", &cube()) {
        let cubes = classes(&given, Operand::B);
        assert_eq!(cubes, [SideCode::In; 3], "{volume}: {given:?}");
    }
}

/// **A block with the cone's axis in its face holds half the cone.** Red where
/// the half is taken off the seam: it refuses.
#[test]
fn a_block_with_the_axis_in_its_face_holds_half_the_cone() {
    let leaning = tol().eps() >= LEAST;
    let off = if leaning { 14_f64.to_radians() } else { 0.0 };
    let cone = turned(&cone(off, Nappe::Opening), &[]);
    let about = (Vec3::unit_z(), 1.0);
    let block = turned(
        &brick((-1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), tol()),
        &[about],
    );
    let (held, _) = given("half", intersect(&cone, &block, tol()));
    let half = core::f64::consts::PI / 6.0 * (HIGH * WIDE.tan()).powi(2) * HIGH;
    assert!((held - half).abs() <= 1e-9, "{held} of {half}");
}

/// **A body that the cone crosses at its apex gives one result, whichever way
/// the seam leaves**: a plate with the apex in its face, a block with it in an
/// edge, one with it at a corner, and one with it in the edge of a notch, all
/// turned off the axes. Red where the half is taken off the seam: each refuses.
#[test]
fn a_body_the_cone_crosses_at_its_apex_gives_one_result() {
    let turn = [(Vec3::new(-0.64, 0.58, -0.5), 0.51)];
    let ell = [
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
        (0.0, 0.0),
        (0.0, 1.0),
        (-1.0, 1.0),
    ];
    for (what, body) in [
        (
            "a plate",
            brick((-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0), tol()),
        ),
        ("an edge", brick((0.0, 1.0), (-1.0, 1.0), (0.0, 1.0), tol())),
        ("a corner", brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol())),
        ("a notch", prism_z(&ell, -1.0, 1.0, tol()).body),
    ] {
        alike(what, &turned(&body, &turn));
    }
}

/// **A leaning seam lies on the cone that it bounds, and on that cone cut
/// taller**: the taller cone, its own seam straight and turned about the axis
/// they share, less the cone, seam leaning against seam straight, with every
/// edge on the other's wall recorded `On`. Red where an edge's side is read a
/// reach out along its slope: the seam is then recorded `Out`. Tests nothing at
/// an `ε` finer than 1e-9.
///
/// Their union, the shorter first, and their intersection refuse, whichever
/// way the seam leaves
/// (`work/embedgate/two-cones-on-one-axis-from-one-apex-have-no-union.md`).
#[test]
fn a_leaning_seam_is_on_the_taller_cone_it_lies_in() {
    if tol().eps() < LEAST {
        return;
    }
    let about = [(Vec3::unit_z(), 0.4)];
    let tall: f64 = 0.14;
    let less = core::f64::consts::PI / 3.0 * WIDE.tan().powi(2) * (tall.powi(3) - HIGH.powi(3));
    let pair = |off: f64| {
        let small = turned(&cone(off, Nappe::Opening), &[]);
        let tall = turned(&cone_to(tall, 0.0, Nappe::Opening), &about);
        let (left, records) = given("the taller less it", subtract(&tall, &small, tol()));
        assert!((left - less).abs() <= 1e-9, "{off}: {left} of {less}");
        for refused in [union(&small, &tall, tol()), intersect(&small, &tall, tol())] {
            let kind = refused.map(|_| ()).map_err(|e| e.kind());
            assert_eq!(
                kind,
                Err(crate::BooleanErrorKind::NormalAtConeApex),
                "{off}"
            );
        }
        records
    };
    let straight = pair(0.0);
    for off in [0.1, 14_f64.to_radians()] {
        assert_eq!(pair(off), straight, "{off}");
    }
}
