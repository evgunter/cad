//! NEVER-MERGE review probe (PR 10137, head c911669b1): the `f64` record and
//! result of unions of two blocks, posed several ways, written to
//! `$RV_OUT/<pose>.txt` so that two builds (the head, and the head with every
//! edge read on its chord) can be compared.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::Body;
use topo::test_support as fx;

const BLOCK: [(f64, f64); 4] = [(-0.13, 0.05), (1.07, -0.11), (1.16, 0.94), (0.08, 1.12)];
const HEIGHT: f64 = 0.9;

fn prism(
    profile: &[(f64, f64)],
    zs: (f64, f64),
    pose: &dyn Fn(Vec3<f64>) -> Point3<f64>,
) -> <f64 as topo::AtRestPolicy>::Finished {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    fx::prism_ops(
        &mut body,
        profile,
        zs,
        |x, y, z| pose(Vec3::new(x, y, z)),
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut body, tol);
    fx::finished("prism", body, tol)
}

#[test]
fn rv_claim6_records_and_results() {
    let Ok(out) = std::env::var("RV_OUT") else {
        return;
    };
    std::fs::create_dir_all(&out).unwrap();
    let tol = Tol::witness();
    // a brick through the side; one flush with the top; one sharing the
    // block's bottom plane and an edge's line; one a millimetre thick.
    let bricks: [(&str, [(f64, f64); 3]); 4] = [
        ("through", [(0.3, 1.4), (0.31, 0.65), (0.4, 0.7)]),
        ("flush_top", [(0.3, 1.4), (0.31, 0.65), (0.4, 0.9)]),
        ("on_floor", [(0.2, 0.6), (0.3, 0.5), (0.0, 0.3)]),
        ("thin", [(0.3, 1.4), (0.31, 0.311), (0.4, 0.7)]),
    ];
    let turn = geom_core::RigidMotion::<f64>::rotation(
        geom_core::UnitVec3::squared(Vec3::new(0.3, -0.5, 0.81)),
        0.7,
    )
    .unwrap();
    let poses: [(&str, Box<dyn Fn(Vec3<f64>) -> Point3<f64>>); 4] = [
        ("home", Box::new(|v| Point3::origin() + v)),
        (
            "turned",
            Box::new(move |v| turn.transform_point(Point3::origin() + v)),
        ),
        (
            "far",
            Box::new(move |v| {
                turn.transform_point(Point3::origin() + v) + Vec3::new(500.1, 300.7, 200.3)
            }),
        ),
        (
            "small_far",
            Box::new(move |v| {
                turn.transform_point(Point3::origin() + v * 1e-3) + Vec3::new(500.1, 300.7, 200.3)
            }),
        ),
    ];
    for (pose_name, pose) in &poses {
        for (brick_name, [xs, ys, zs]) in &bricks {
            let a = prism(&BLOCK, (0.0, HEIGHT), pose.as_ref());
            let sides = [(xs.0, ys.0), (xs.1, ys.0), (xs.1, ys.1), (xs.0, ys.1)];
            let b = prism(&sides, *zs, pose.as_ref());
            let (built, run) = geom_core::k_stats::detached(|| topo::union(&a, &b, tol));
            let recorded = run.recorded();
            let mut text = String::new();
            for v in &recorded.verdicts {
                text.push_str(&format!("V {:?} {:?} {:?}\n", v.predicate, v.sign, v.role));
            }
            text.push_str(&format!("ESCALATIONS {}\n", recorded.escalations.len()));
            match built {
                Ok(done) => text.push_str(&format!("OK {done:?}\n")),
                Err(e) => text.push_str(&format!("ERR {e:?}\n")),
            }
            std::fs::write(format!("{out}/{pose_name}-{brick_name}.txt"), text).unwrap();
        }
    }
}
