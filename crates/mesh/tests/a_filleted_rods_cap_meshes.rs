//! **A closed edge has one vertex, and its chords meet it once.** The
//! flat cap inside a rod's filleted end circle is bounded by one closed
//! edge. Where the rod's wall has a hole, the wall lays a lattice and
//! joins its two end fillets in one run of the division
//! (`mesh`'s `division`), whose rims all end at one line, at angle zero.
//! The two fillets' charts read that line a rounding apart, so it is met
//! from both sides of zero. The same rod with no hole has no such run.
//! Lengths are in metres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_4, TAU};

use geom_core::{Arc2, Point2, Point3, RigidMotion, Tol, UnitVec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, EdgeKey};

const PIPE: f64 = 0.010;
const BRANCH: f64 = 0.006;
const BALL: f64 = 0.001;

fn tol() -> Tol {
    Tol::witness()
}

/// A rod of radius `r`, `h` long from `plane`'s origin along its normal.
fn rod(plane: SketchPlane<f64>, r: f64, h: f64) -> AtRestBody<f64> {
    let ring = RawLoop::new([(
        Point2::new(r, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: r,
            sweep: TAU,
        }),
    )]);
    let profile = Profile::new(plane, vec![ring]).validate(tol()).unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
    };
    let made = extrude(&profile, depth, tol()).unwrap().body;
    topo::test_support::finished("rod", made, tol())
}

fn pipe() -> AtRestBody<f64> {
    rod(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040)),
        PIPE,
        0.080,
    )
}

/// `b` with its circles of the radii `on` filleted, `n` of them.
fn filleted(b: &AtRestBody<f64>, on: &[f64], n: usize) -> AtRestBody<f64> {
    let ends: Vec<EdgeKey> = b
        .edges()
        .filter(|(_, d)| {
            let curve = b.get_curve_geom(d.curve).unwrap().certified().unwrap();
            matches!(curve.carrier(), geom::Curve3::Circle(c) if on.contains(&c.radius()))
        })
        .map(|(e, _)| e)
        .collect();
    assert_eq!(ends.len(), n, "the end circles");
    sweep::blend::fillet_edges(b, &ends, BALL, tol())
        .unwrap()
        .body
}

/// `body` meshes closed at each δ, and on each of its closed edges,
/// `closed` of them, no chord point stands on the edge's vertex.
fn assert_meshes(what: &str, body: &AtRestBody<f64>, closed: usize) {
    for delta in [1e-3, 1e-4, 1e-5] {
        let mesh = mesh::tessellate(body, delta, tol())
            .unwrap_or_else(|e| panic!("{what} at {delta} meshes: {e}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what} at {delta}: {e:?}"));
        let mut met = 0;
        for b in &mesh.boundaries {
            let [first, inner @ .., last] = &b.points[..] else {
                panic!("{what}: edge {:?} has two ends", b.edge);
            };
            if first != last {
                continue;
            }
            met += 1;
            let at = |i: u32| mesh.positions[i as usize];
            // The least chord here is over 1e-4 m.
            for &p in inner {
                let off = (at(p) - at(*first)).norm();
                assert!(
                    off > 1e-6,
                    "{what} at {delta}: edge {:?} holds a chord point {off} from its vertex",
                    b.edge
                );
            }
        }
        assert_eq!(met, closed, "{what} at {delta}: its closed edges");
    }
}

/// The rod whole, and with a square hole through its wall whose sides run
/// slantwise, so that they are no rims and every rim still ends at one
/// line.
#[test]
fn a_filleted_rod_meshes_whole_and_pierced() {
    let whole = filleted(&pipe(), &[PIPE], 2);
    assert_meshes("the rod", &whole, 4);
    let punch = sweep::test_support::brick::<f64>(
        (-0.020, -0.008),
        (-0.003, 0.003),
        (-0.003, 0.003),
        tol(),
    );
    let turn = RigidMotion::rotation(UnitVec3::exact_x(), FRAC_PI_4).unwrap();
    let punch = topo::transform_rigid(&punch, &turn).unwrap();
    let punch = topo::test_support::finished("punch", punch, tol());
    let cut = topo::subtract(&whole, &punch, tol()).unwrap();
    assert_meshes("the pierced rod", &cut.body().unwrap().body, 4);
}

/// A pipe tee with its three end circles filleted.
#[test]
fn a_filleted_tee_meshes() {
    let branch = rod(SketchPlane::yz(), BRANCH, 0.040);
    let tee = topo::union(&pipe(), &branch, tol()).unwrap();
    let made = filleted(&tee.body().unwrap().body, &[PIPE, BRANCH], 3);
    assert_meshes("the tee", &made, 6);
}
