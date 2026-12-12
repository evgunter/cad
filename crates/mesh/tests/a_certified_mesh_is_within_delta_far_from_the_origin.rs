//! **The certificate's soundness on small bodies anywhere in the box**:
//! a counterexample search over revolved quadrics and tori placed up to
//! the session box's edge, each meshed at a δ drawn against its own size.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/mesh/src/cert.rs",
    "crates/mesh/src/chart_table.rs",
    "crates/mesh/src/sizing.rs",
    "crates/mesh/src/trimmed.rs",
    "crates/mesh/tests/common/",
];

use crate::common::*;
use geom_core::{Point2, Point3, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::{Revolution, RevolveAxis};
use topo::Body;

/// The body of kind `kind` (0 cylinder, 1 cone, 2 cone to its apex,
/// 3 ball, 4 torus) of size `r`, revolved about the vertical axis
/// through `at`.
fn body(kind: usize, at: Point2<f64>, r: f64) -> Body<f64> {
    let p = |x: f64, y: f64| Point2::new(at.x + x, at.y + y);
    let lp = match kind {
        0 => ProfileLoop::polygon([p(0.0, 0.0), p(r, 0.0), p(r, r), p(0.0, r)]),
        1 => ProfileLoop::polygon([p(0.0, 0.0), p(r, 0.0), p(0.5 * r, r), p(0.0, r)]),
        2 => ProfileLoop::polygon([p(0.0, 0.0), p(r, 0.0), p(0.0, r)]),
        3 => bulge_loop(vec![(p(0.0, -r), 1.0), (p(0.0, r), 0.0)]),
        _ => bulge_loop(vec![(p(3.0 * r, -r), 1.0), (p(3.0 * r, r), 1.0)]),
    };
    let axis = RevolveAxis {
        origin: at,
        dir: Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&validated(vec![lp]), axis, Revolution::Full, Tol::witness())
        .expect("the body revolves inside the box")
        .body
        .into_body()
}

/// **Every sampled point of a mesh `tessellate` returns lies within δ
/// of its face's surface**, the promise's δ + ε (a boundary vertex sits
/// on its carrier to ε) read by an oracle independent of the
/// certificates (`common::dist_to_surface`, each point against the
/// surface's closed form), to the oracle's own rounding at the point's
/// distance from the origin. Bodies 1 m to 900 m out along both axes of
/// the sketch plane, 1 mm to 1 m in size, at δ from a thousandth to a
/// tenth of their size. A refusal is not a counterexample and is logged.
///
/// *Breaks if* a certificate reads a triangle's deviation short (a
/// certificate at half its value reds here).
#[test]
fn a_certified_mesh_is_within_delta_far_from_the_origin() {
    let mut rng = test_utils::fuzz::start("a_certified_mesh_is_within_delta_far_from_the_origin");
    let eps = Tol::witness().eps();
    let draws = test_utils::fuzz::scaled(5);
    let mut meshed = 0;
    for draw in 0..draws {
        let kind = rng.below(5);
        let side = |rng: &mut test_utils::fuzz::Rng| {
            let sign = if rng.below(2) == 0 { -1.0 } else { 1.0 };
            sign * rng.log_uniform(1.0, 900.0)
        };
        let at = Point2::new(side(&mut rng), side(&mut rng));
        let r = rng.log_uniform(1e-3, 1.0);
        let delta = r * rng.log_uniform(1e-3, 1e-1);
        let solid = body(kind, at, r);
        let row = format!(
            "draw {draw}: kind {kind} at ({:e}, {:e}) r {r:e} δ {delta:e} ε {eps:e}; {}",
            at.x,
            at.y,
            test_utils::fuzz::replay()
        );
        let mesh = match mesh::tessellate(&solid, delta, Tol::witness()) {
            Ok(mesh) => mesh,
            Err(e) => {
                println!("{row}: refused {e:?}");
                continue;
            }
        };
        meshed += 1;
        for patch in &mesh.patches {
            let surface = solid.face_surface(patch.face).unwrap();
            for t in &patch.triangles {
                let tri = t.map(|i| mesh.positions[i as usize]);
                let far = tri
                    .iter()
                    .map(|p| (*p - Point3::origin()).norm())
                    .fold(0.0, f64::max);
                let oracle = 16.0 * f64::EPSILON * far;
                let worst = sampled_deviation(surface, tri, 8);
                assert!(
                    worst <= delta + eps + oracle,
                    "{row}: a sampled point {worst:e} from its surface, past δ + ε by {:e} \
                     (the oracle's rounding {oracle:e}), triangle {tri:?}",
                    worst - delta - eps
                );
            }
        }
    }
    println!("[fuzz] {meshed} of {draws} draws meshed");
}
