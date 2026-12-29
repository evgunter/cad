#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
use crate::common::charts::charts;
use geom::{Curve3, Surface, SurfaceKind};
use geom_core::{Point2, Point3, Tol, Vec3, WorkAllowance};
use std::collections::{BTreeMap, BTreeSet};
use sweep::Revolution;
use sweep::test_support::{brick, finished, prism_on, revolved_about_y, rigid_places, turn_about};
use topo::{AtRestBody, Body, FaceKey};

type Made = Result<AtRestBody<f64>, String>;
fn short(e: impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    s.chars().take(230).collect()
}
fn rev(p: &[(f64, f64)]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "rev",
        revolved_about_y(
            p.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(),
            Revolution::Full,
            tol,
        ),
        tol,
    )
}
fn less(a: &AtRestBody<f64>, b: Body<f64>) -> Made {
    let tol = Tol::witness();
    let r = topo::subtract(a, &finished("tool", b, tol), tol).map_err(short)?;
    Ok(r.body().ok_or("empty")?.body.clone())
}
fn part(body: &AtRestBody<f64>, origin: Point3<f64>, n: Vec3<f64>) -> Made {
    let plane = topo::test_support::split_plane(origin, n, Tol::witness());
    let split = topo::splitting::split(body, &plane, Tol::witness()).map_err(short)?;
    let topo::splitting::SplitPart::Body(b) = split.below else {
        return Err("empty".into());
    };
    Ok(b)
}
fn moved(id: &str, made: &Made, pick: impl Fn(&Surface<f64>) -> bool, d: f64) {
    let tol = Tol::witness();
    let body = match made {
        Ok(b) => b,
        Err(e) => {
            println!("GRID {id} => UNBUILT {e}");
            return;
        }
    };
    let mut b: Body<f64> = body.clone().into_body();
    let Some(fs) = charts(&b)
        .into_iter()
        .find(|fs: &Vec<FaceKey>| pick(b.face_surface(fs[0]).unwrap()))
    else {
        println!("GRID {id} => NOFACE");
        return;
    };
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::replace_faces_offset(&mut b, &fs, d, tol, WorkAllowance::ONE)
            .map(drop)
            .map_err(short)
    }));
    match got {
        Err(_) => {
            println!("GRID {id} => PANIC");
            return;
        }
        Ok(Err(e)) => {
            println!("GRID {id} => REFUSED {e}");
            return;
        }
        Ok(Ok(())) => {}
    }
    let mut kinds: BTreeMap<_, BTreeSet<&str>> = BTreeMap::new();
    for (e, _) in b.edges() {
        let [p, q] = topo::edge_faces(&b, e).map(|f| b.face_surface(f).unwrap().clone());
        let mut key = [short(&p), short(&q)];
        key.sort();
        let c = b
            .get_curve_geom(b.get_edge(e).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        kinds.entry(key).or_default().insert(match c.carrier() {
            Curve3::Line(_) => "line",
            Curve3::Ellipse(_) => "ellipse",
            Curve3::Circle(_) => "circle",
            Curve3::Nurbs(_) => "nurbs",
            Curve3::Periodic(_) => "nurbs",
            _ => "other",
        });
    }
    let mixed = kinds.values().any(|k| k.len() > 1);
    let fin = topo::finish(topo::Built::of(b), tol)
        .map(drop)
        .map_err(short);
    println!(
        "GRID {id} => BUILT{} {}",
        if mixed { " MIXED" } else { "" },
        match fin {
            Ok(()) => "finishes".into(),
            Err(e) => format!("UNFINISHED {e}"),
        }
    );
}
fn slanted(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Plane { frame } if frame.axis().x.abs() > 0.02 && frame.axis().x.abs() < 1.0 - 1e-30 || matches!(s, Surface::Plane { frame } if frame.axis().x.abs() > 0.5))
}
fn par<J: Sync>(jobs: Vec<J>, run: impl Fn(&J) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..3 {
            sc.spawn(|| {
                while let Some(j) =
                    jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    run(j)
                }
            });
        }
    });
}
#[test]
fn flats_on_a_rod() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let r = (1e7 * eps).min(0.05);
    let mut jobs = vec![];
    for len in [4.0, 20.0, 200.0] {
        for (l, lean) in [
            ("0", 0.0),
            ("0.2e", 0.2 * eps / r),
            ("0.5e", 0.5 * eps / r),
            ("e", eps / r),
            ("3e", 3.0 * eps / r),
            ("30e", 30.0 * eps / r),
            ("1e-3", 1e-3),
            ("0.01", 0.01),
        ] {
            for y in [0.4, 1.5, 2.9] {
                jobs.push((len, l, lean, y));
            }
        }
    }
    par(jobs, |&(len, l, lean, y)| {
        let rod = rev(&[(0.0, 0.0), (r, 0.0), (r, len * r), (0.0, len * r)]);
        let made = part(
            &rod,
            Point3::new(0.5 * r, 0.0, 0.0),
            Vec3::new(1.0, lean, 0.0),
        )
        .and_then(|b| {
            less(
                &b,
                brick(
                    (-0.2 * r + 0.0 * r, 2.0 * r),
                    (y * r, (y + 0.4) * r),
                    (-2.0 * r, 2.0 * r),
                    tol,
                ),
            )
        });
        for by in [-0.1, 0.1] {
            moved(
                &format!("A len={len} lean={l} notch={y} by={by}"),
                &made,
                |s| matches!(s, Surface::Plane { frame } if frame.axis().x.abs() > 0.5 && (frame.origin().x - 0.5 * r).abs() < 0.2 * r),
                by * r * 1.0,
            );
        }
    });
}
#[test]
fn flats_on_a_cone() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut jobs = vec![];
    for deg in [15.0_f64, 45.0, 60.0] {
        for (l, lean) in [
            ("-e/2", -0.5 * eps),
            ("e/2", 0.5 * eps),
            ("0", 0.0),
            ("-0.05", -0.05),
            ("0.05", 0.05),
            ("0.2", 0.2),
        ] {
            for h in [0.05, 0.1, 0.4] {
                for y0 in [0.05, 0.5] {
                    jobs.push((deg, l, lean, h, y0));
                }
            }
        }
    }
    par(jobs, |&(deg, l, lean, h, y0)| {
        let a = deg.to_radians();
        let t = a.tan();
        let psi = a + lean;
        let n = Vec3::new(psi.cos(), -psi.sin(), 0.0);
        let made = part(
            &rev(&[(0.0, y0), (y0 * t, y0), (6.0 * t, 6.0), (0.0, 6.0)]),
            Point3::origin() + n * (-h),
            n,
        )
        .and_then(|b| less(&b, brick((-0.05, 40.0), (1.0, 1.4), (-40.0, 40.0), tol)));
        for by in [-0.02, 0.02] {
            moved(
                &format!("B deg={deg} lean={l} h={h} y0={y0} by={by}"),
                &made,
                |s| matches!(s, Surface::Plane { frame } if frame.axis().x.abs() > 0.1 && frame.axis().y.abs() > 0.1),
                by,
            );
        }
    });
}
#[test]
fn flats_to_the_axis() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut jobs = vec![];
    for shape in [
        (1.0, 0.5, 20.5, 0.15, -0.825),
        (1.0, 0.5, 5.0, 0.15, -0.7),
        (1.732, 0.5, 10.5, 0.26, -1.43),
        (0.3, 0.5, 20.5, 0.05, -0.2),
        (0.3, 0.5, 5.0, 0.05, -0.2),
        (0.1, 0.5, 20.5, 0.02, -0.06),
        (0.02, 5.0, 20.0, 0.08, -0.05),
        (0.02, 5.0, 100.0, 0.08, -0.05),
    ] {
        for g in [
            0.0, 0.1, 0.3, 0.5, 0.7, 0.8, 0.9, 0.95, -0.8, 1.5, 12.0, 100.0, 1e6,
        ] {
            jobs.push((shape, g));
        }
    }
    par(jobs, |&((t, y0, y1, flat, floor), g)| {
        let notch = if y0 > 1.0 { (10.0, 11.0) } else { (1.5, 2.5) };
        let w = 2.0 * y1 * t + 1.0;
        let made = part(
            &rev(&[(0.0, y0), (y0 * t, y0), (y1 * t, y1), (0.0, y1)]),
            Point3::new(flat, 0.0, 0.0),
            Vec3::unit_x(),
        )
        .and_then(|b| less(&b, brick((floor, w), notch, (-w, w), tol)));
        let Ok(b) = &made else {
            println!("GRID D t={t} y={y0}..{y1} g={g} => UNBUILT");
            return;
        };
        let Some((_, Surface::Plane { frame })) = b.described_surfaces().find(|(_, s)| matches!(s, Surface::Plane { frame } if frame.axis().x.abs() > 0.5 && (frame.origin().x - flat).abs() < 1e-3)) else { println!("GRID D NOFLAT"); return };
        let by = (g * eps - flat) * frame.axis().x;
        moved(
            &format!("D t={t} y={y0}..{y1} g={g}"),
            &made,
            |s| matches!(s, Surface::Plane { frame } if frame.axis().x.abs() > 0.5 && (frame.origin().x - flat).abs() < 1e-3),
            by,
        );
    });
}
fn sketch(beta: f64, tol: Tol) -> profile::SketchPlane<f64> {
    let m = turn_about([0.0; 3], [1.0, 0.0, 0.0], beta.to_radians());
    let lift = geom_core::Affine3::translation(Vec3::new(0.0, 0.0, -4.0));
    rigid_places(&[m * lift], tol).remove(0)
}
fn axis_y(s: &Surface<f64>) -> bool {
    match s {
        Surface::Cylinder { frame, .. } => frame.axis().y.abs() > 0.99,
        Surface::Cone(c) => c.axis().y.abs() > 0.99,
        _ => false,
    }
}
fn driven(eps: &str, names: &[&str]) {
    let exe = std::env::current_exe().unwrap();
    let out = std::process::Command::new(exe)
        .args(names)
        .args(["--nocapture", "--test-threads=4"])
        .env("CAD_TOLERANCE_EPS", eps)
        .env("DRIVEN", "1")
        .output()
        .unwrap();
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    for line in text.lines() {
        println!("@@{eps}@@ {}", &line.chars().take(400).collect::<String>());
    }
    panic!("shown");
}
const ROWS: [&str; 3] = [
    "an_offset_chooses_a_pairs_section_once::",
    "an_axial_offset_reads_a_cone_and_a_cap_once::",
    "shell_pipe_tee::",
];
const GRID: [&str; 1] = ["an_offset_edge_pair_poses::flats_"];
#[test]
fn driver_rows_a() {
    driven("1.37e-12", &["shell_pipe_tee::a_loop_"])
}
#[test]
fn driver_rows_b() {
    driven("1e-9", &["shell_pipe_tee::a_loop_"])
}
#[test]
fn driver_rows_c() {
    driven("1e-6", &["shell_pipe_tee::a_loop_"])
}
#[test]
fn driver_grid_a() {
    driven("1.37e-12", &GRID)
}
#[test]
fn driver_grid_b() {
    driven("1e-9", &GRID)
}
#[test]
fn driver_grid_c() {
    driven("1e-6", &GRID)
}
