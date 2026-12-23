//! Reviewer probe: pairs of real unions sharing two section halves, asked alone.
#![allow(
    clippy::all,
    clippy::print_stderr,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body};

fn ball() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -0.5), 1.0),
        (Point2::new(0.0, 0.5), 0.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve(&vp, axis, Revolution::Full, Tol::witness())
        .unwrap()
        .body
        .into_body()
}

fn donut() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.6, -0.2), 1.0),
        (Point2::new(0.6, 0.2), 1.0),
    ]);
    revolve(
        &Profile::new(SketchPlane::xy(), vec![lp])
            .validate(Tol::witness())
            .unwrap(),
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// `b` turned by `angle` about `axis` through the origin, then moved by `t`.
fn placed(b: &Body<f64>, axis: Vec3<f64>, angle: f64, t: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let turned = topo::transform_rigid(
        b,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, angle),
            tol,
        ),
    )
    .unwrap();
    let moved =
        topo::transform_rigid(&turned, &geom_core::RigidMotion::translation(t).unwrap()).unwrap();
    finished("the placed operand", moved, tol)
}

/// Reviewer probe: a rod about `z`, centred at the origin.
fn review_rod(r: f64, h: f64) -> Body<f64> {
    sweep::test_support::prism_at(
        vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)],
        -0.5 * h,
        h,
        Tol::witness(),
    )
}

/// Reviewer probe: every pair of faces sharing two edges at a vertex, of
/// real unions, asked alone.
#[test]
fn review_028ffa_pairs() {
    let tol = Tol::witness();
    let o = Vec3::new(0.0, 0.0, 0.0);
    let which = std::env::var("REVIEW_BODY").unwrap_or_default();
    let ball0 = placed(&ball(), Vec3::unit_x(), 0.0, o);
    let (a, b) = match which.as_str() {
        "rod" => (
            ball0,
            placed(
                &review_rod(0.2, 2.0),
                Vec3::unit_x(),
                0.7,
                Vec3::new(0.1, 0.0, 0.0),
            ),
        ),
        "rods" => (
            placed(&review_rod(0.3, 3.0), Vec3::unit_x(), 0.0, o),
            placed(
                &review_rod(0.2, 3.0),
                Vec3::new(1.0, 0.3, 0.2),
                1.2,
                Vec3::new(0.05, 0.03, 0.02),
            ),
        ),
        "ringrod" => (
            placed(&donut(), Vec3::unit_x(), 0.0, o),
            placed(
                &review_rod(0.1, 3.0),
                Vec3::new(0.3, 0.1, 1.0),
                0.8,
                Vec3::new(0.6, 0.0, 0.05),
            ),
        ),
        // "at:<r>,<ax>,<ay>,<az>,<angle>,<dx>,<dy>,<dz>": a rod so placed against the ball.
        w if w.starts_with("at:") => {
            let n: Vec<f64> = w[3..].split(',').map(|x| x.parse().unwrap()).collect();
            (
                ball0,
                placed(
                    &review_rod(n[0], 2.0),
                    Vec3::new(n[1], n[2], n[3]),
                    n[4],
                    Vec3::new(n[5], n[6], n[7]),
                ),
            )
        }
        // The same with the rod revolved about `y`, its wall one face with one seam.
        w if w.starts_with("rev:") => {
            let n: Vec<f64> = w[4..].split(',').map(|x| x.parse().unwrap()).collect();
            let lp = bulge_loop(
                [(0.0, -1.0), (n[0], -1.0), (n[0], 1.0), (0.0, 1.0)]
                    .map(|(x, y)| (Point2::new(x, y), 0.0))
                    .to_vec(),
            );
            let vp = Profile::new(SketchPlane::xy(), vec![lp])
                .validate(Tol::witness())
                .unwrap();
            let axis = RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            };
            let rod = revolve(&vp, axis, Revolution::Full, Tol::witness())
                .unwrap()
                .body
                .into_body();
            (
                ball0,
                placed(
                    &rod,
                    Vec3::new(n[1], n[2], n[3]),
                    n[4],
                    Vec3::new(n[5], n[6], n[7]),
                ),
            )
        }
        "flipped" => (
            placed(
                &donut(),
                Vec3::new(1.0, 1.0, 0.0),
                0.9,
                Vec3::new(0.05, 0.1, 0.02),
            ),
            ball0,
        ),
        _ => (
            ball0,
            placed(
                &donut(),
                Vec3::new(1.0, 1.0, 0.0),
                0.9,
                Vec3::new(0.05, 0.1, 0.02),
            ),
        ),
    };
    let built = topo::union(&a, &b, tol);
    let built = match built {
        Ok(b) => b,
        Err(e) => {
            eprintln!("PAIRS {which}: refuses to build {e:?}");
            return;
        }
    };
    let at = &built.body().expect("a body").body;
    let g = at.geometric();
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let faces: Vec<_> = at.faces().map(|(f, _)| f).collect();
    let mut pairs = Vec::new();
    for (i, &x) in faces.iter().enumerate() {
        for &y in &faces[i + 1..] {
            if topo::query::edges_between(at, x, y).is_some_and(|e| e.len() >= 2) {
                pairs.push((x, y));
            }
        }
    }
    if std::env::var("REVIEW_PAIR").as_deref() == Ok("whole") {
        let t = std::time::Instant::now();
        let r = topo::clearance::embedded(&g, faces, band, budgets);
        eprintln!(
            "WHOLE {which}: {:?} {:?} in {:?}",
            r.verdict,
            r.receipt,
            t.elapsed()
        );
        return;
    }
    let only: Option<usize> = std::env::var("REVIEW_PAIR")
        .ok()
        .and_then(|x| x.parse().ok());
    for (i, (x, y)) in pairs.iter().enumerate() {
        let k = |f| topo::query::face_surface_kind(at, f);
        eprintln!(
            "PAIRS {which} {i} of {} faces: {x:?} {:?} {y:?} {:?} edges {:?}",
            faces.len(),
            k(*x),
            k(*y),
            topo::query::edges_between(at, *x, *y).map(|e| e.len())
        );
        if only.is_some_and(|o| o != i) {
            continue;
        }
        let t = std::time::Instant::now();
        let r = topo::clearance::embedded(&g, vec![*x, *y], band, budgets);
        eprintln!(
            "PAIRS {which} {i}: {:?} {:?} in {:?}",
            r.verdict,
            r.receipt,
            t.elapsed()
        );
    }
}
