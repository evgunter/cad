//! **Two curved walls that go on from each other, undecided between one
//! surface and two, stay two walls** (DESIGN `[topology.conventions]`), and
//! the body is an operand.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, UnitVec3, Vec3};
use sweep::test_support::{brick, finished, prism};
use topo::boolean::carrier_pair_decided;
use topo::{AtRestBody, BooleanError, BooleanResult, FaceKey, SplitPart, SplitPlane};

fn tol() -> Tol {
    Tol::witness()
}

/// A bar 4 long whose right side is two walls, tangent at the edge they
/// share: an arc of the unit circle, then one as wide of a circle `d`
/// larger. The far edge of each wall stands `d · (1 − cos a) = 5ε` off the
/// other's cylinder.
///
/// `d` is well past the band, so the bend's change is decided at the edge,
/// and large enough that the edge, where the two cylinders cross, is found
/// within ε (its rounding goes as `1/d`).
fn bar() -> (AtRestBody<f64>, f64) {
    let eps = tol().eps();
    let d = (400.0 * eps).max(1e-15 / eps);
    let a = (10.0 * eps / d).sqrt();
    let (s, c) = a.sin_cos();
    let bulge = (0.25 * a).tan();
    let top = ((1.0 + d) * c - d, (1.0 + d) * s);
    let chain = vec![
        (Point2::new(c, -s), bulge),
        (Point2::new(1.0, 0.0), bulge),
        (Point2::new(top.0, top.1), 0.0),
        (Point2::new(-1.0, top.1), 0.0),
        (Point2::new(-1.0, -s), 0.0),
    ];
    let body = finished("the bar", prism(chain, 4.0, tol()), tol());
    // To the chords, and the two segments past them, each `(a − sin a)/2`
    // of its radius squared.
    let far = 1.0 + d;
    let area = 0.5 * (c + 1.0 + 2.0) * s
        + 0.5 * (top.0 + 1.0 + 2.0) * top.1
        + 0.5 * (a - s) * (1.0 + far * far);
    let volume = 4.0 * area;
    assert!((measured(&body) / volume - 1.0).abs() < 1e-9);
    (body, volume)
}

fn round_walls(body: &AtRestBody<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let surface = body.face(f).unwrap().surface().unwrap();
            surface.kind() == geom::SurfaceKind::Cylinder
        })
        .collect()
}

fn measured(body: &AtRestBody<f64>) -> f64 {
    let resolution = topo::test_support::pinned_resolution(tol());
    let read = topo::mass_properties(body, tol(), resolution).unwrap();
    read.enclosure.volume
}

fn made(what: &str, result: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    }
}

fn holds(what: &str, body: &AtRestBody<f64>, volume: f64, round: usize) {
    assert_eq!(topo::validate_geometric(body, tol()), Ok(()), "{what}");
    let got = measured(body);
    assert!(
        (got / volume - 1.0).abs() < 1e-9,
        "{what}: {got} for {volume}"
    );
    assert_eq!(round_walls(body).len(), round, "{what}: round walls");
}

#[test]
fn two_curved_walls_in_the_band_are_two_and_an_operand() {
    let (bar, volume) = bar();
    holds("the bar", &bar, volume, 2);
    let walls = round_walls(&bar);
    let band = Band::linear(tol()).unwrap();
    let read = carrier_pair_decided(&bar, walls[0], &bar, walls[1], band);
    assert!(
        matches!(read, Ok(Err(_))),
        "the pair is undecided: {read:?}"
    );
    let slab = |z: (f64, f64)| {
        let block = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), z, tol());
        finished("a slab", block, tol())
    };
    let foot = slab((-1.0, 0.0));
    let stood = made("on a block", topo::union(&bar, &foot, tol()));
    holds("on a block", &stood, volume + 36.0, 2);
    let slot = slab((1.0, 2.0));
    let left = made("cut", topo::subtract(&bar, &slot, tol()));
    holds("cut", &left, 0.75 * volume, 4);
    let plane = SplitPlane {
        origin: Point3::new(0.0, 0.0, 1.0),
        normal: UnitVec3::checked(Vec3::unit_z()),
    };
    let halves = topo::split(&bar, &plane, tol()).unwrap();
    for (part, share) in [(&halves.below, 0.25), (&halves.above, 0.75)] {
        let SplitPart::Body(part) = part else {
            panic!("a part is empty")
        };
        holds("a part", part, share * volume, 2);
    }
}
