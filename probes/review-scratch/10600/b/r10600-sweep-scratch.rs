//! r10600 scratch rows (review only, never committed).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_DECISIONS};

fn tol() -> Tol {
    Tol::witness()
}

fn drum() -> topo::AtRestBody<f64> {
    topo::finish(
        topo::Built::of(sweep::test_support::prism(
            vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)],
            1.0,
            tol(),
        )),
        tol(),
    )
    .expect("the drum")
}

fn slice(deep: f64) -> Body<f64> {
    let half = (deep * (1.0 - deep)).sqrt();
    sweep::test_support::prism(
        vec![
            (Point2::new(half, 0.0), deep / half),
            (Point2::new(-half, 0.0), 0.0),
        ],
        1.0,
        tol(),
    )
}

fn short(x: &impl std::fmt::Debug) -> String {
    let s = format!("{x:?}");
    s.chars().take(110).collect()
}

/// The wall and the flat face nearest parallel to it, the cut.
fn wall_and_cut(body: &Body<f64>) -> (topo::FaceKey, topo::FaceKey) {
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let wall = *faces
        .iter()
        .find(|&&k| matches!(body.face_surface(k).unwrap(), Surface::Cylinder { .. }))
        .expect("a wall");
    let Surface::Cylinder { frame, .. } = body.face_surface(wall).unwrap() else {
        unreachable!()
    };
    let axis = frame.axis();
    let cut = *faces
        .iter()
        .filter(|&&k| matches!(body.face_surface(k).unwrap(), Surface::Plane { .. }))
        .min_by(|&&a, &&b| {
            let lean = |k| match body.face_surface(k).unwrap() {
                Surface::Plane { frame } => frame.axis().dot(axis).abs(),
                _ => 9.0,
            };
            lean(a).partial_cmp(&lean(b)).unwrap()
        })
        .expect("a cut");
    (wall, cut)
}

/// `body` with its cut moved `by` along its normal towards the side of the
/// cut the wall of this body stands on (`sliver`: the lesser side of the
/// whole cylinder; else the greater), so the wall runs through it by `by`.
fn moved(body: &Body<f64>, sliver: bool, by: f64) -> (Body<f64>, topo::FaceKey, topo::FaceKey) {
    let (wall, cut) = wall_and_cut(body);
    let Surface::Plane { frame } = *body.face_surface(cut).unwrap() else {
        unreachable!()
    };
    let cyl = body.face_surface(wall).unwrap().clone();
    let (o, n) = (frame.origin(), frame.axis());
    let (mut plus, mut minus) = (0, 0);
    for i in 0..2000 {
        for j in 0..=10 {
            let p = cyl.eval(f64::from(i) * std::f64::consts::TAU / 2000.0, f64::from(j) / 10.0);
            if (p - o).dot(n) > 0.0 {
                plus += 1;
            } else {
                minus += 1;
            }
        }
    }
    let lesser = if plus < minus { 1.0 } else { -1.0 };
    let side = if sliver { lesser } else { -lesser };
    let shifted = Surface::Plane {
        frame: geom::Frame::new(o + n * (side * by), n, frame.u_ref()),
    };
    let key = body.faces().find(|&(k, _)| k == cut).unwrap().1.surface;
    (
        body.with_surface_moved_for_tests(key, shifted).expect("the cut's surface"),
        wall,
        cut,
    )
}

fn ask(what: &str, body: &Body<f64>, wall: topo::FaceKey, cut: topo::FaceKey) {
    let (tier3, of) = match topo::geometric(body, tol()) {
        Ok(of) => ("tier 3 passes".to_owned(), of),
        Err(findings) => (
            format!("tier 3 refuses: {}", short(&findings.first())),
            topo::Geometric::fixture(body),
        ),
    };
    let start = std::time::Instant::now();
    let report = topo::clearance::embedded(
        &of,
        vec![wall, cut],
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_decisions: DEFAULT_MAX_DECISIONS,
            max_cell_pairs: 4_096,
        },
    );
    println!(
        "R10600M {what} | {tier3} | {} | {} | {:?}",
        short(&report.verdict),
        short(&report.receipt),
        start.elapsed()
    );
}

/// The wall run on through the cut by `k ε`: the cut's surface moved, every
/// edge left where it was.
#[test]
fn r10600_moved_cut() {
    let eps = tol().eps();
    let drum = drum();
    let mut bodies: Vec<(String, Body<f64>, bool)> = vec![
        ("slice 1e-3".to_owned(), slice(1e-3), true),
        ("slice 1e-5".to_owned(), slice(1e-5), true),
    ];
    for (psi, phi) in [(1e-2_f64, 0.86_f64), (1e-3, 2.2)] {
        let (s, c) = phi.sin_cos();
        let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
        let plane = topo::test_support::split_plane(Point3::new(c, s, 0.0), n, tol());
        let Ok(cut) = topo::splitting::split(&drum, &plane, tol()) else {
            println!("R10600M ψ {psi:e} φ {phi}: split refused");
            continue;
        };
        if let Some(b) = cut.above.body() {
            let b: &Body<f64> = b;
            bodies.push((format!("above ψ {psi:e} φ {phi}"), b.clone(), true));
        }
        if let Some(b) = cut.below.body() {
            let b: &Body<f64> = b;
            bodies.push((format!("below ψ {psi:e} φ {phi}"), b.clone(), false));
        }
    }
    for (what, body, _) in &bodies {
        let (wall, cut) = wall_and_cut(body);
        ask(&format!("{what} as built"), body, wall, cut);
    }
    for (what, body, sliver) in &bodies {
        // Which of the two sides is this body's is tried both ways, and said.
        for (way, side) in [("lesser side", true), ("greater side", false)] {
            for k in [0.3, 0.9, 3.0, 30.0, 300.0, -30.0] {
                let (m, wall, cut) = moved(body, side, k * eps);
                ask(
                    &format!("{what} [{}] cut moved {k} ε to the {way}", if *sliver { "sliver" } else { "rest" }),
                    &m,
                    wall,
                    cut,
                );
            }
        }
    }
}

/// The tilted cuts of the drum, each split timed.
#[test]
fn r10600_census() {
    let drum = drum();
    let psis: Vec<f64> = std::env::var("R10600_PSI")
        .unwrap_or_else(|_| "1e-1,1e-2,1e-3,1e-4,1e-5".to_owned())
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();
    let phis: Vec<f64> = std::env::var("R10600_PHI")
        .unwrap_or_else(|_| "0.05,0.32,0.4,0.86,1.3,1.57,2.0,2.2,2.75,3.02,3.6,4.5,5.3,6.0".to_owned())
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();
    for psi in psis {
        for &phi in &phis {
            let (s, c) = phi.sin_cos();
            let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
            let plane = topo::test_support::split_plane(Point3::new(c, s, 0.0), n, tol());
            let start = std::time::Instant::now();
            let got = topo::splitting::split(&drum, &plane, tol());
            let said = match &got {
                Ok(cut) => format!("ok above {} below {}", cut.above.body().is_some(), cut.below.body().is_some()),
                Err(why) => short(why),
            };
            println!("R10600C ψ {psi:e} φ {phi}: {said} | {:?}", start.elapsed());
        }
    }
}
