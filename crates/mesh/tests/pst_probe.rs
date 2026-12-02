//! STAGE-1 MEASUREMENT. Does not ship. Run:
//! `cargo nextest run -p mesh pst_probe --run-ignored all --no-capture`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use mesh::pst_probe::{Mode, drain, set};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::{finished, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude, revolve};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

use crate::common::{axis_y, validated};

fn tol() -> Tol {
    Tol::witness()
}

fn rod(r: f64, z0: f64, depth: f64) -> Body<f64> {
    let lp = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let profile = Profile::new(plane, vec![lp.into()])
        .validate(tol())
        .unwrap();
    let side = ExtrudeSide::Along;
    extrude(&profile, Extrusion::Distance { depth, side }, tol())
        .unwrap()
        .body
        .into_body()
}

fn ball(r: f64) -> Body<f64> {
    revolved_about_y(
        vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
        Revolution::Full,
        tol(),
    )
}

fn donut(big: f64, r: f64) -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(big, -r), 1.0),
        (Point2::new(big, r), 1.0),
    ]);
    revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body()
}

fn posed(what: &str, raw: Body<f64>, pose: Affine3<f64>) -> AtRestBody<f64> {
    finished(
        what,
        topo::transform_rigid(&raw, &geom_core::test_support::rigid(&pose, tol())).unwrap(),
        tol(),
    )
}

type Run = (&'static str, Result<BooleanResult<f64>, BooleanError>);

fn six(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Vec<Run> {
    vec![
        ("A∪B", topo::union(a, b, tol())),
        ("B∪A", topo::union(b, a, tol())),
        ("A∩B", topo::intersect(a, b, tol())),
        ("B∩A", topo::intersect(b, a, tol())),
        ("A∖B", topo::subtract(a, b, tol())),
        ("B∖A", topo::subtract(b, a, tol())),
    ]
}

fn short(s: &str) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().take(230).collect()
}

/// Per curved face: `kind:tris:worst sampled deviation/δ`, for the
/// sphere and torus faces.
fn faces(body: &Body<f64>, m: &mesh::Mesh, delta: f64) -> String {
    let mut out = Vec::new();
    for patch in &m.patches {
        let surface = body.face_surface(patch.face).expect("a live face");
        let kind = surface.kind();
        if !matches!(kind, geom::SurfaceKind::Sphere | geom::SurfaceKind::Torus) {
            continue;
        }
        let worst = patch
            .triangles
            .iter()
            .map(|t| {
                let tri = [0, 1, 2].map(|k| m.positions[t[k] as usize]);
                crate::common::sampled_deviation(surface, tri, 6)
            })
            .fold(0.0f64, f64::max);
        out.push(format!("{kind:?}:{}:{:.3}δ", patch.triangles.len(), worst / delta));
    }
    out.join(" ")
}

fn outcome(body: &Body<f64>, delta: f64) -> String {
    let started = std::time::Instant::now();
    let got = match mesh::tessellate(body, delta, tol()) {
        Ok(m) => {
            let secs = started.elapsed().as_secs_f64();
            let closed = mesh::validate::check_mesh(&m).map_or_else(|e| short(&format!("check_mesh: {e:?}")), |()| "closed".into());
            let wound = mesh::validate::check_winding(&m).map_or_else(|e| short(&format!("winding: {e:?}")), |()| "wound".into());
            return format!("MESHED tris={} {closed} {wound} [{}] [{secs:.2}s]", mesh::validate::triangle_count(&m), faces(body, &m, delta));
        }
        Err(e) => short(&format!("{e:?}")),
    };
    format!("{got} [{:.2}s]", started.elapsed().as_secs_f64())
}

/// The rectangle lane's reading of the whole operands, for comparison.
#[test]
#[ignore = "stage-1 measurement"]
fn pst_whole_operands() {
    for (what, body) in [
        ("ball 0.3", ball(0.3)),
        ("ball 0.25", ball(0.25)),
        ("ball 0.5", ball(0.5)),
        ("donut (0.6,0.2)", donut(0.6, 0.2)),
    ] {
        for &delta in &DELTAS {
            println!("WHOLE {what} δ={delta:e}: {}", outcome(&body, delta));
        }
    }
}

const DELTAS: [f64; 4] = [2e-2, 5e-3, 1e-3, 2e-4];

fn measure(what: &str, runs: Vec<Run>) {
    for (op, run) in runs {
        let label = format!("{what} {op}");
        let built = match run {
            Ok(b) => b,
            Err(e) => {
                println!("BODY {label}: DOES NOT BUILD: {}", short(&format!("{e:?}")));
                continue;
            }
        };
        let Some(body) = built.body() else {
            println!("BODY {label}: no body");
            continue;
        };
        let body = &body.body;
        println!("BODY {label} (eps {:e})", tol().eps());
        for mode in [Mode::Lift, Mode::Adaptive] {
            for &delta in &DELTAS {
                set(mode);
                let got = outcome(body, delta);
                set(Mode::Off);
                println!("  {mode:?} δ={delta:e}: {got}");
                let log = drain();
                if delta == 5e-3 {
                    for l in log {
                        println!("    {l}");
                    }
                }
            }
        }
    }
}

fn cylinder() -> AtRestBody<f64> {
    finished("the cylinder", rod(0.5, -1.0, 2.0), tol())
}

fn cs(c: [f64; 3], r: f64, spin: f64) -> Vec<Run> {
    let mut pose = Affine3::translation(Vec3::new(c[0], c[1], c[2]));
    if spin != 0.0 {
        pose = pose
            * Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(1.0, 2.0, 3.0).normalize(),
                spin,
            );
    }
    six(&cylinder(), &posed("the ball", ball(r), pose))
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_cs_on_the_wall() {
    measure("CS wall", cs([0.5, 0.0, 0.0], 0.3, 0.0));
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_cs_inside() {
    measure("CS inside", cs([0.35, 0.0, 0.1], 0.3, 0.0));
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_cs_outside() {
    measure("CS outside", cs([0.7, 0.1, -0.2], 0.3, 0.0));
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_cs_turned() {
    measure("CS turned", cs([0.3, -0.35, 0.4], 0.25, 0.9));
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_ball_donut() {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let b = finished("the ball", ball(0.5), tol());
    let pose = Affine3::translation(Vec3::new(0.1, 0.35, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), x, 0.7);
    let ring = posed("the donut", donut(0.6, 0.2), pose);
    measure("ball×donut", six(&b, &ring));
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_donut_rod() {
    let d = finished("the donut", donut(0.6, 0.2), tol());
    let r = posed(
        "the rod",
        rod(0.1, -1.0, 2.0),
        Affine3::translation(Vec3::new(0.62, 0.03, 0.0)),
    );
    measure(
        "donut×rod",
        vec![
            ("A∪B", topo::union(&d, &r, tol())),
            ("A∩B", topo::intersect(&d, &r, tol())),
            ("A∖B", topo::subtract(&d, &r, tol())),
        ],
    );
}

/// A thin rod along `z` through a `y`-poled ball, its wall passing
/// `gap` short of the pole (negative: the pole inside the rod).
fn near_pole(gap: f64) -> Vec<Run> {
    let b = finished("the ball", ball(0.3), tol());
    let r = posed(
        "the rod",
        rod(0.1, -1.0, 2.0),
        Affine3::translation(Vec3::new(0.0, 0.3 - gap - 0.1, 0.0)),
    );
    six(&b, &r)
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_near_pole() {
    measure("pole gap 1e-2", near_pole(1e-2));
    measure("pole gap 1e-4", near_pole(1e-4));
    measure("pole gap 1e-6", near_pole(1e-6));
    measure("pole gap 1e-9", near_pole(1e-9));
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_pole_inside() {
    measure("pole inside rod", near_pole(-0.05));
}

#[test]
#[ignore = "stage-1 measurement"]
fn pst_cone() {
    let cone = finished("the cone", crate::common::cone(), tol());
    let z = Vec3::new(0.0, 0.0, 1.0);
    let r = posed(
        "the rod",
        rod(0.15, -2.0, 4.0),
        Affine3::translation(Vec3::new(0.35, 0.4, 0.1))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 1.3),
    );
    measure("cone×rod", six(&cone, &r));
    let b = posed("the ball", ball(0.3), Affine3::translation(Vec3::new(0.5, 0.5, 0.1)));
    measure("cone×ball", six(&cone, &b));
    let _ = z;
}

/// The thin rod `gap` short of the pole of a ball whose chart is turned
/// `turn` about its pole axis: does a span's box straddle the axis?
#[test]
#[ignore = "stage-2 measurement"]
fn pst_straddle() {
    for (gap, turn) in [(1e-7, 0.785), (1e-6, 0.785), (1e-7, 0.3)] {
        let b = posed(
            "the ball",
            ball(0.3),
            Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), turn),
        );
        let r = posed(
            "the rod",
            rod(0.1, -1.0, 2.0),
            Affine3::translation(Vec3::new(0.0, 0.3 - gap - 0.1, 0.0)),
        );
        let label = format!("straddle gap {gap:e} turn {turn}");
        measure(
            Box::leak(label.into_boxed_str()),
            vec![("A∩B", topo::intersect(&b, &r, tol())), ("A∪B", topo::union(&b, &r, tol()))],
        );
    }
}
