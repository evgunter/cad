//! **A ruling with no edge along it is read over its own length in the
//! face.** A plate 0.01 thick with a bore of radius 1 through it, and a
//! block set on top whose side crosses the bore's mouth: a vertex stands on
//! the bore's rim where no edge runs down its wall. Cut there by the plane
//! tangent to the bore, leant along the axis by `c·ε` over the bore's
//! length (`[topo.split-face]`, `crates/topo/README.md`):
//!
//! - at 0.3 the ruling lies on the plane to within the band all along, and
//!   the cut would leave a knife edge;
//! - at 12 and 15 the plane stands off the ruling's far end past the band,
//!   so no ruling is left on it, and both parts stand.
//!
//! The length is found by where the wall's boundary first meets the ruling
//! (`face_reach::inside_on_ruling`). Red, in band, where it is taken at
//! half of that, or where the rim at the vertex counts as meeting the
//! ruling.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};

const RADIUS: f64 = 1.0;
const LENGTH: f64 = 0.01;
/// How far off the bore's axis the block's side stands.
const SIDE: f64 = 0.4;

fn prism(loops: &[&[((f64, f64), f64)]], depth: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let loops = loops.iter().map(|outline| {
        let corners = outline.iter().map(|&((x, y), b)| (Point2::new(x, y), b));
        bulge_loop(corners.collect())
    });
    let profile = Profile::new(SketchPlane::xy(), loops.collect());
    let along = Extrusion::Distance {
        depth,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let body = extrude(&profile.validate(tol).unwrap(), along, tol).unwrap();
    sweep::test_support::finished("a prism", body.body, tol)
}

/// The rectangle over `x` and `y`.
fn rectangle(x: (f64, f64), y: (f64, f64)) -> [((f64, f64), f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)].map(|corner| (corner, 0.0))
}

#[test]
fn a_ruling_with_no_edge_along_it_is_read_over_its_own_length() {
    let tol = Tol::witness();
    let plate = rectangle((-5.0, 5.0), (-5.0, 5.0));
    let bore = [((-RADIUS, 0.0), -1.0), ((RADIUS, 0.0), -1.0)];
    let plate = prism(&[&plate, &bore], LENGTH, tol);
    let block = prism(&[&rectangle((-3.0, 3.0), (SIDE, 4.0))], 2.0, tol);
    let up = Affine3::translation(Vec3::unit_z() * LENGTH);
    let up = geom_core::test_support::rigid(&up, tol);
    let block = topo::transform_rigid(&block, &up).expect("the block on the plate");
    let block = sweep::test_support::finished("the block", block, tol);
    let topo::BooleanResult::Body(body) = topo::union(&plate, &block, tol).unwrap() else {
        panic!("the plate and the block meet");
    };
    let body = body.body;
    let volume = |label: &str, part: &topo::AtRestBody<f64>| {
        topo::test_support::pinned_volume(label, part, tol).volume
    };
    let whole = volume("the body", &body);
    let out = Vec3::new((RADIUS * RADIUS - SIDE * SIDE).sqrt(), SIDE, 0.0);
    let p = Point3::origin() + out + Vec3::unit_z() * LENGTH;
    let near = |q: Point3<f64>| (q - p).norm() < 1e-9;
    assert!(body.vertex_points().any(|(_, q)| near(q)), "a rim vertex");
    let out = out.normalize();
    for s in [1.0, -1.0] {
        for c in [0.3, 12.0, 15.0] {
            let label = format!("leant {c}·ε over the bore, normal {s}");
            let normal = (out + Vec3::unit_z() * (c * tol.eps() / LENGTH)).normalize() * s;
            let plane = topo::test_support::split_plane(p, normal, tol);
            let got = topo::split(&body, &plane, tol);
            if c < 1.0 {
                assert!(
                    got.as_ref().is_err_and(|e| e.knife_edge().is_some()),
                    "{label}: {:.300}",
                    format!("{got:?}")
                );
                continue;
            }
            let cut = got.unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let parts = [&cut.above, &cut.below]
                .map(|part| volume(&label, part.body().expect("two parts")));
            assert!(
                (parts[0] + parts[1] - whole).abs() <= 1e-6 * whole,
                "{label}: {parts:?} against {whole}"
            );
        }
    }
}
