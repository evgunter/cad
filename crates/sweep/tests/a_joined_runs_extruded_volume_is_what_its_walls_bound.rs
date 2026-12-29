//! **A near-collinear run extrudes to the volume its walls bound, joined
//! or not**: the bottom `(0,0) (2,0) (3,δ)` of a five-sided table, from a
//! fraction of ε (the cosurface verdict joins it into one wall, whose
//! carrier and wall read the run's stride: the first member's director,
//! the lengths summed, missing the stored last vertex by up to δ) to
//! thousands of ε (two walls). Unjoined, the body is the polygon swept, so
//! its volume is the shoelace area times the depth. Joined, its one bottom
//! wall is the plane `y = 0`, which the last vertex stands `δ` off, and the
//! solid the walls bound runs down to it
//! (`[geom-brep.face-anchored.strip]`): the box's 3, `δ/2` more than the
//! polygon. The face count says which reading the extrude took.
//!
//! Red under: a joined run's carrier or wall read off a stride that
//! misses its last vertex by more than the edge's certification admits
//! (a refusal), or a body whose volume leaves what its walls bound by more
//! than rounding.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};

fn tol() -> Tol {
    Tol::witness()
}

fn shoelace(p: &[(f64, f64)]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|k| p[k].0 * p[(k + 1) % n].1 - p[(k + 1) % n].0 * p[k].1)
        .sum::<f64>()
        / 2.0
}

#[test]
fn a_joined_runs_extruded_volume_is_what_its_walls_bound() {
    let eps = tol().eps();
    let depth = Extrusion::straight(1.0, ExtrudeSide::Along);
    let mut report = Vec::new();
    for k in [0.3, 0.9, 2.0, 5.0, 10.0, 50.0, 150.0, 500.0, 3000.0] {
        // The bottom (0,0) (2,0) (3,δ) bends by δ at (2,0).
        let d = k * eps;
        let pts = [(0.0, 0.0), (2.0, 0.0), (3.0, d), (3.0, 1.0), (0.0, 1.0)];
        let table = bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect());
        let Ok(vp) = Profile::new(SketchPlane::xy(), vec![table]).validate(tol()) else {
            report.push(format!("{k}ε: no validate"));
            continue;
        };
        let what = format!("δ = {k}ε");
        match extrude(&vp, depth, tol()) {
            Err(e) => panic!("{what}: the extrude refuses: {e:?}"),
            Ok(built) => {
                let walls = built.body.into_body();
                let faces = walls.faces().count();
                let body = sweep::test_support::finished(&what, walls, tol());
                let v = topo::test_support::volume_at(&what, &body, tol(), eps).volume;
                let want = if faces == 6 { 3.0 } else { shoelace(&pts) };
                assert!(
                    (v - want).abs() < 1e-13,
                    "{what}: volume {v} against the {want} its {faces} faces bound (off {:e})",
                    v - want
                );
                report.push(format!("{k}ε: {faces} faces, {:e}", v - want));
            }
        }
    }
    println!("{report:?}");
    assert!(
        report.iter().any(|r| r.contains(": 6 faces")),
        "a joined run (one bottom wall) built: {report:?}"
    );
}
