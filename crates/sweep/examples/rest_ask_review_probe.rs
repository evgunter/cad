//! **Review probe of the rest ask**: bodies with a feature a few bands wide
//! beside ordinary faces, each asked `topo::clearance::embedded` whole at
//! `f64`. Run twice, `PROBE_MUT=rest_off` the second time, and compare.
//! `cargo run --release -p sweep --features test-support --example
//! rest_ask_review_probe [family]`.
#![allow(clippy::all, clippy::pedantic)]
use core::f64::consts::{PI, TAU};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::ProfileLoop;
use sweep::test_support::{corners, extruded, revolved_about_y, sketch_at, tube_frame};
use sweep::{Revolution, TubeWindow, tube_along_arc, tube_along_arc_hollow};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}
type V = Vec<(Point2<f64>, f64)>;
fn lp(v: V) -> ProfileLoop<f64> {
    profile::test_support::bulge_loop(v)
}
fn b(pts: &[(f64, f64, f64)]) -> V {
    pts.iter().map(|&(x, y, k)| (Point2::new(x, y), k)).collect()
}
fn ex(loops: Vec<V>, h: f64) -> Body<f64> {
    extruded(sketch_at(0.0), loops.into_iter().map(lp).collect(), h, tol())
}
fn rev(v: V) -> Body<f64> {
    revolved_about_y(v, Revolution::Full, tol())
}
fn circle(x: f64, y: f64, r: f64, ccw: bool) -> V {
    let k = if ccw { 1.0 } else { -1.0 };
    b(&[(x + r, y, k), (x - r, y, k)])
}
fn fin(body: Body<f64>) -> Result<AtRestBody<f64>, String> {
    topo::finish(topo::Built::of(body), tol()).map_err(|e| {
        let mut s = format!("{e:?}");
        s.truncate(120);
        s
    })
}
fn ask(name: &str, body: &AtRestBody<f64>) {
    let t = std::time::Instant::now();
    let faces = body.faces().map(|(k, _)| k).collect();
    let r = embedded(
        &body.geometric(),
        faces,
        Band::linear(tol()).unwrap(),
        Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 },
    );
    let mut v = match &r.verdict {
        Embedding::Embedded => "Embedded".to_string(),
        Embedding::Crosses(c) => format!("Crosses {:?}", c.faces()),
        Embedding::Refused(e) => format!("Refused {e:?}"),
    };
    v.truncate(420);
    println!("ROW {name} | {v}");
    eprintln!("TIME {:8.3} {name}", t.elapsed().as_secs_f64());
}
fn turn(a: f64, s: [f64; 3]) -> RigidMotion<f64> {
    RigidMotion::rotation_about_normalized_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        a,
    )
    .and_then(|m| m.translated(Vec3::new(s[0], s[1], s[2])))
    .unwrap()
}
fn main() {
    let only = std::env::args().nth(1);
    let k = Band::linear(tol()).unwrap().escalate();
    let far: Vec<f64> = std::env::var("FAR").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![0.0]);
    let ws = [1.05, 1.15, 1.3, 1.6, 2.0, 2.2, 3.0, 5.0, 10.0, 30.0];
    let mut fams: Vec<(String, Box<dyn Fn() -> Body<f64>>)> = vec![];
    let sq = || b(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)]);
    let q = (PI / 8.0).tan();
    for w in ws {
        let d = w * k;
        let mut add = |n: &str, f: Box<dyn Fn() -> Body<f64>>| fams.push((format!("{n} w={w}"), f));
        add("plate", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)])], d)));
        add("bar", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., d, 0.), (0., d, 0.)])], 1.0)));
        add("chamfer", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1. - d, 0., 0.), (1., d, 0.), (1., 1., 0.), (0., 1., 0.)])], 1.0)));
        add("step", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., 0.5, 0.), (0.5, 0.5, 0.), (0.5, 0.5 + d, 0.), (0., 0.5 + d, 0.)])], 1.0)));
        add("slot", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.5 + d, 1., 0.), (0.5 + d, 0.5, 0.), (0.5, 0.5, 0.), (0.5, 1., 0.), (0., 1., 0.)])], 1.0)));
        add("rib", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., 0.5, 0.), (0.5 + d, 0.5, 0.), (0.5 + d, 1., 0.), (0.5, 1., 0.), (0.5, 0.5, 0.), (0., 0.5, 0.)])], 1.0)));
        add("hole", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)]), circle(0.5, 0.5, d, false)], 1.0)));
        add("rod", Box::new(move || ex(vec![circle(0.0, 0.0, d, true)], 1.0)));
        add("disc", Box::new(move || ex(vec![circle(0.0, 0.0, 1.0, true)], d)));
        add("fillet", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1. - d, 0., q), (1., d, 0.), (1., 1., 0.), (0., 1., 0.)])], 1.0)));
        add("infillet", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., 0.5, 0.), (0.5 + d, 0.5, -q), (0.5, 0.5 + d, 0.), (0.5, 1., 0.), (0., 1., 0.)])], 1.0)));
        add("groove", Box::new(move || rev(b(&[(0.0, 0., 0.), (1., 0., 0.), (1., 0.5, 0.), (1. - d, 0.5, 0.), (1. - d, 0.5 + d, 0.), (1., 0.5 + d, 0.), (1., 1., 0.), (0., 1., 0.)]))));
        add("rev-chamfer", Box::new(move || rev(b(&[(0.0, 0., 0.), (1., 0., 0.), (1., 1. - d, 0.), (1. - d, 1.0, 0.), (0., 1., 0.)]))));
        add("rev-fillet", Box::new(move || rev(b(&[(0.0, 0., 0.), (1., 0., 0.), (1., 1. - d, q), (1. - d, 1.0, 0.), (0., 1., 0.)]))));
        add("rev-bore", Box::new(move || rev(b(&[(d, 0., 0.), (1., 0., 0.), (1., 1., 0.), (d, 1., 0.)]))));
        add("rev-tip", Box::new(move || rev(b(&[(0.0, 0., 0.), (1., 0., 0.), (d, 1., 0.), (0.0, 1., 0.)]))));
        add("rev-ring", Box::new(move || rev(b(&[(1.0, 0., 0.), (1.0 + d, 0., 0.), (1.0 + d, 1.0, 0.), (1.0, 1., 0.)]))));
        add("ball", Box::new(move || rev(b(&[(0.0, -d, 1.0), (0.0, d, 0.0)]))));
        add("dome", Box::new(move || rev(b(&[(0.0, 0.0, 0.0), (1.0, 0.0, 2.0 * d / 1.0 * 0.5), (0.0, d, 0.0)]))));
        add("tube", Box::new(move || tube_along_arc::<f64>(tube_frame(Point3::new(0., 0., 0.), Vec3::unit_y(), Vec3::unit_x(), tol()), 2.0, TubeWindow::Full, d, tol()).unwrap().body.into_body()));
        add("elbow", Box::new(move || tube_along_arc_hollow::<f64>(tube_frame(Point3::new(0., 0., 0.), Vec3::unit_y(), Vec3::unit_x(), tol()), 2.0, TubeWindow::Arc { t0: 0.0, t1: 1.0 }, 0.5, d, tol()).unwrap().body.into_body()));
        add("elbow-bore", Box::new(move || tube_along_arc_hollow::<f64>(tube_frame(Point3::new(0., 0., 0.), Vec3::unit_y(), Vec3::unit_x(), tol()), 2.0, TubeWindow::Arc { t0: 0.0, t1: 1.0 }, 0.5, 0.5 - d, tol()).unwrap().body.into_body()));
        // An arc bulging off its chord by a few bands: a lens-like wall.
        add("bowed-side", Box::new(move || ex(vec![b(&[(0., 0., 2.0 * d), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)])], 1.0)));
        add("hollowed-side", Box::new(move || ex(vec![b(&[(0., 0., -2.0 * d), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)])], 1.0)));
        add("sliver-lens", Box::new(move || ex(vec![b(&[(0., 0., 2.0 * d), (1., 0., 2.0 * d)])], 1.0)));
        add("half-lens", Box::new(move || ex(vec![b(&[(0., 0., 2.0 * d), (1., 0., 0.0)])], 1.0)));
        add("tiny-cube", Box::new(move || ex(vec![b(&[(0., 0., 0.), (d, 0., 0.), (d, d, 0.), (0., d, 0.)])], d)));
        add("jog", Box::new(move || ex(vec![b(&[(0., 0., 0.), (0.5, 0., 0.), (0.5, d, 0.), (0.5 + d, d, 0.), (0.5 + d, 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)])], 1.0)));
    }
    for a in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 3e-8] {
        let mut add = |n: &str, f: Box<dyn Fn() -> Body<f64>>| fams.push((format!("{n} a={a:e}"), f));
        add("wedge", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., a, 0.)])], 1.0)));
        add("wedge-notch", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.), (0.7, 0.5, 0.), (0.0, 0.5 - a, 0.)])], 1.0)));
        add("kink", Box::new(move || ex(vec![b(&[(0., 0., 0.), (0.5, -a, 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)])], 1.0)));
        add("cone-flat", Box::new(move || rev(b(&[(0.0, 0., 0.), (1., 0., 0.), (0.0, a, 0.)]))));
        add("cone-needle", Box::new(move || rev(b(&[(0.0, 0., 0.), (a, 0., 0.), (0.0, 1.0, 0.)]))));
        add("horn", Box::new(move || rev(b(&[(0.5, 0., 0.), (1., 0., 0.), (1.0, a, 0.)]))));
        add("tan-arc", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., (0.25 * a).tan()), (2.0, 0.5 * a, 0.), (2., 1., 0.), (0., 1., 0.)])], 1.0)));
    }
    for r in [1e-7, 1e-6, 1e-4, 1e-2, 0.3, 10.0, 1e3] {
        let mut add = |n: &str, f: Box<dyn Fn() -> Body<f64>>| fams.push((format!("{n} r={r:e}"), f));
        add("stadium", Box::new(move || ex(vec![b(&[(0., 0., 0.), (1., 0., 1.0), (1., 2.0 * r, 0.), (0., 2.0 * r, 1.0)])], 1.0)));
        add("scaled-cube", Box::new(move || ex(vec![b(&[(0., 0., 0.), (r, 0., 0.), (r, r, 0.), (0., r, 0.)])], r)));
        add("scaled-rod", Box::new(move || ex(vec![circle(0.0, 0.0, r, true)], r)));
        add("scaled-cone", Box::new(move || rev(b(&[(0.0, 0., 0.), (r, 0., 0.), (0.0, r, 0.)]))));
        add("cone-wedge", Box::new(move || revolved_about_y(b(&[(0.0, 0., 0.), (r, 0., 0.), (0.0, r, 0.)]), Revolution::Partial(4.0), tol())));
        add("ball-wedge", Box::new(move || revolved_about_y(b(&[(0.0, -r, 1.0), (0.0, r, 0.0)]), Revolution::Partial(4.0), tol())));
        add("lemon-wedge", Box::new(move || revolved_about_y(b(&[(0.0, -r, 0.4), (0.0, r, 0.0)]), Revolution::Partial(4.0), tol())));
        add("apple", Box::new(move || rev(b(&[(0.0, -r, 1.8), (0.0, r, 0.0)]))));
        add("lemon", Box::new(move || rev(b(&[(0.0, -r, 0.4), (0.0, r, 0.0)]))));
    }
    for th in [0.5, 1.0, 3.0, 3.5, 4.0, 5.5] {
        let mut add = |n: &str, f: Box<dyn Fn() -> Body<f64>>| fams.push((format!("{n} t={th}"), f));
        add("p-cone", Box::new(move || revolved_about_y(b(&[(0.0, 0., 0.), (1.0, 0., 0.), (0.0, 1.0, 0.)]), Revolution::Partial(th), tol())));
        add("p-coneneedle", Box::new(move || revolved_about_y(b(&[(0.0, 0., 0.), (0.1, 0., 0.), (0.0, 1.0, 0.)]), Revolution::Partial(th), tol())));
        add("p-coneflat", Box::new(move || revolved_about_y(b(&[(0.0, 0., 0.), (1.0, 0., 0.), (0.0, 0.1, 0.)]), Revolution::Partial(th), tol())));
        add("p-lemon", Box::new(move || revolved_about_y(b(&[(0.0, -1.0, 0.4), (0.0, 1.0, 0.0)]), Revolution::Partial(th), tol())));
        add("p-ball", Box::new(move || revolved_about_y(b(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)]), Revolution::Partial(th), tol())));
        add("p-dome", Box::new(move || revolved_about_y(b(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.41421356237309503), (0.0, 1.0, 0.0)]), Revolution::Partial(th), tol())));
        add("p-drum", Box::new(move || revolved_about_y(b(&[(0.0, 0., 0.), (1.0, 0., 0.), (1.0, 1.0, 0.), (0.0, 1.0, 0.)]), Revolution::Partial(th), tol())));
        add("p-apple", Box::new(move || revolved_about_y(b(&[(0.0, -1.0, 1.8), (0.0, 1.0, 0.0)]), Revolution::Partial(th), tol())));
    }
    // Spherical biconvex, plano-convex and meniscus lenses, by rim radius 1
    // and height `s`; and turned profiles of a true arc about an axis off its
    // centre (barrels and waists).
    for s in [1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, 0.5] {
        let q = (0.5f64 * f64::atan(s)).tan();
        let mut add = |n: &str, f: Box<dyn Fn() -> Body<f64>>| fams.push((format!("{n} s={s:e}"), f));
        add("sph-biconvex", Box::new(move || rev(b(&[(0., -s, q), (1.0, 0., q), (0., s, 0.)]))));
        add("sph-plano", Box::new(move || rev(b(&[(0., 0., 0.), (1.0, 0., q), (0., s, 0.)]))));
        add("spin-biconvex", Box::new(move || rev(b(&[(0., -s, 0.3 * q), (1.0, 0., 0.3 * q), (0., s, 0.)]))));
        add("spin-plano", Box::new(move || rev(b(&[(0., 0., 0.), (1.0, 0., 0.3 * q), (0., s, 0.)]))));
        add("cone-biconvex", Box::new(move || rev(b(&[(0., -s, 0.), (1.0, 0., 0.), (0., s, 0.)]))));
        add("ogive", Box::new(move || rev(b(&[(0., 0., 0.), (s, 0., 0.2), (0., 1.0, 0.)]))));
        add("barrel", Box::new(move || rev(b(&[(0., 0., 0.), (1.0, 0., s), (1.0, 1.0, 0.), (0., 1.0, 0.)]))));
        add("waist", Box::new(move || rev(b(&[(0., 0., 0.), (1.0, 0., -0.5 * s), (1.0, 1.0, 0.), (0., 1.0, 0.)]))));
        add("p-ogive", Box::new(move || revolved_about_y(b(&[(0., 0., 0.), (s, 0., 0.2), (0., 1.0, 0.)]), Revolution::Partial(1.0), tol())));
        add("p-ring", Box::new(move || revolved_about_y(b(&[(0.5, 0., 1.0), (0.5 + 0.5 * s, 0., 1.0)]), Revolution::Partial(1.0), tol())));
    }
    // Everyday turned parts, by a wall of `t` metres where they have one:
    // a vase (an arc off its axis), a goblet, a capsule, a countersink, a
    // teardrop, a bullet, a hollow dome, each whole and cut to a wedge.
    for size in [100.0, 1.0, 0.05, 0.02, 0.01, 0.005, 0.002, 0.001, 0.0003] {
        for th in [0.0, 1.0, 4.0] {
            let r = if th == 0.0 { Revolution::Full } else { Revolution::Partial(th) };
            let mut add = |n: &str, v: &[(f64, f64, f64)]| {
                let v: Vec<_> = v.iter().map(|&(x, y, k)| (x * size, y * size, k)).collect();
                fams.push((
                    format!("{n} z={size},t={th}"),
                    Box::new(move || revolved_about_y(b(&v), r, tol())),
                ));
            };
            let q = (PI / 8.0).tan();
            add("vase", &[(0., 0., 0.), (0.3, 0., 0.3), (0.25, 1.0, 0.), (0., 1.0, 0.)]);
            add("goblet", &[(0., 0., 0.), (0.3, 0., 0.), (0.3, 0.05, 0.), (0.05, 0.1, 0.), (0.05, 0.5, 0.3), (0.4, 1.0, 0.), (0.35, 1.0, -0.25), (0., 0.55, 0.)]);
            add("capsule", &[(0., 0., q), (0.3, 0.3, 0.), (0.3, 1.0, q), (0., 1.3, 0.)]);
            add("countersink", &[(0.1, 0., 0.), (1., 0., 0.), (1., 0.3, 0.), (0.2, 0.3, 0.), (0.1, 0.2, 0.)]);
            add("teardrop", &[(0., 0., 0.), (0.3, 0.6, 1.0 * q), (0., 0.9, 0.)]);
            add("bullet", &[(0., 0., 0.), (0.2, 0., 0.), (0.2, 0.5, 0.2), (0., 1.0, 0.)]);
            add("egg", &[(0., 0., 0.5), (0.4, 0.5, 0.3), (0., 1.2, 0.)]);
            add("hollow-dome", &[(0.9, 0., 0.), (1., 0., q), (0., 1., 0.), (0., 0.9, -q)]);
            add("cone-tip", &[(0., 0., 0.), (0.5, 0., 0.), (0.5, 0.4, 0.), (0., 1., 0.)]);
            add("bicone", &[(0., 0., 0.), (0.5, 0.5, 0.), (0., 1., 0.)]);
            add("football", &[(0., 0., 0.4), (0., 1., 0.)]);
            add("apple1", &[(0., 0., 1.5), (0., 1., 0.)]);
            // The second look's own: none of these was in the first report.
            add("counterbore", &[(0.1, 0., 0.), (1., 0., 0.), (1., 0.4, 0.), (0.25, 0.4, 0.), (0.25, 0.2, 0.), (0.1, 0.2, 0.)]);
            add("oring", &[(0., 0., 0.), (0.5, 0., 0.), (0.5, 0.3, -0.6), (0.5, 0.5, 0.), (0.5, 1., 0.), (0., 1., 0.)]);
            add("bead", &[(0., 0., 0.), (0.5, 0., 0.), (0.5, 0.3, 0.6), (0.5, 0.5, 0.), (0.5, 1., 0.), (0., 1., 0.)]);
            add("nozzle", &[(0.2, 0., 0.), (0.6, 0., 0.), (0.3, 1., 0.), (0.25, 1., 0.), (0.1, 0.5, 0.)]);
            add("pulley", &[(0.1, 0., 0.), (1., 0., 0.), (1., 0.1, 0.), (0.7, 0.25, 0.), (1., 0.4, 0.), (1., 0.5, 0.), (0.1, 0.5, 0.)]);
            add("needle", &[(0., 0., 0.), (0.02, 0.3, 0.), (0.02, 1., 0.), (0., 1., 0.)]);
            add("rivet", &[(0., 0., 0.), (0.2, 0., 0.), (0.2, 0.6, 0.), (0.4, 0.6, 0.35), (0., 0.85, 0.)]);
            add("apple-thin", &[(0., 0., 1.02), (0., 1., 0.)]);
            add("apple-wide", &[(0., 0., 5.0), (0., 1., 0.)]);
            add("apple-cone", &[(0., 0., 1.6), (0.3, 0.8, 0.), (0., 1.2, 0.)]);
            add("apple-cored", &[(0.05, 0.0, 0.), (0.05, -0.1, 1.5), (0.05, 1., 0.)]);
            add("apple-half", &[(0., 0.5, 0.), (0., 0., 0.55), (0.8, 0.5, 0.)]);
            add("dimple", &[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.4, 1., -0.3), (0., 0.7, 0.)]);
        }
    }
    // Bodies made by a boolean and small: a plate drilled and countersunk by a
    // turned tool, and a rod with a cross hole.
    for size in [1.0, 0.02, 0.005, 0.001] {
        let mut add = |n: &str, f: Box<dyn Fn() -> Body<f64>>| fams.push((format!("{n} z={size}"), f));
        let sub = |a: Body<f64>, c: Body<f64>| {
            topo::subtract(&fin(a).unwrap(), &fin(c).unwrap(), tol()).unwrap().body().expect("a body").body.clone().into_body()
        };
        let mv = |a: Body<f64>, axis: Vec3<f64>, by: f64, s: [f64; 3]| {
            let m = RigidMotion::rotation_about_normalized_axis(Point3::new(0., 0., 0.), axis, by)
                .and_then(|m| m.translated(Vec3::new(s[0], s[1], s[2]))).unwrap();
            topo::transform_rigid(&a, &m).unwrap()
        };
        let z = size;
        add("drilled", Box::new(move || {
            let plate = ex(vec![b(&[(-z, -z, 0.), (z, -z, 0.), (z, z, 0.), (-z, z, 0.)])], 0.5 * z);
            let tool = rev(b(&[(0., -0.2 * z, 0.), (0.2 * z, -0.2 * z, 0.), (0.2 * z, 0.3 * z, 0.), (0.6 * z, 0.7 * z, 0.), (0., 0.7 * z, 0.)]));
            sub(plate, mv(tool, Vec3::unit_x(), PI / 2.0, [0., 0., 0.]))
        }));
        // The hole's radius a share of the rod's.
        for share in [0.1, 0.4, 0.8] {
            add(&format!("crossbore{share}"), Box::new(move || {
                let rod = ex(vec![circle(0., 0., 0.5 * z, true)], 2.0 * z);
                let tool = ex(vec![circle(0., 0., 0.5 * share * z, true)], 2.0 * z);
                sub(rod, mv(tool, Vec3::unit_x(), PI / 2.0, [0., z, z]))
            }));
        }
        add("crossflat", Box::new(move || {
            let rod = ex(vec![circle(0., 0., 0.5 * z, true)], 2.0 * z);
            let tool = ex(vec![b(&[(-0.2 * z, -0.2 * z, 0.), (0.2 * z, -0.2 * z, 0.), (0.2 * z, 0.2 * z, 0.), (-0.2 * z, 0.2 * z, 0.)])], 2.0 * z);
            sub(rod, mv(tool, Vec3::unit_x(), PI / 2.0, [0., z, z]))
        }));
    }
    // Lens prisms: two arcs (or an arc and its chord) of sagitta `s` over a
    // chord `c`, `h` tall.
    for c in [1.0, 0.1, 0.01, 1e-3] {
        for s in [1e-7, 2e-7, 5e-7, 1e-6, 3e-6, 1e-5, 1e-4, 1e-3] {
            if s > 0.3 * c {
                continue;
            }
            for (h, hn) in [(1.0, "tall"), (c, "even")] {
                if c == 1.0 && hn == "even" {
                    continue;
                }
                let k = 2.0 * s / c;
                fams.push((format!("lens c={c},s={s:e},{hn}"), Box::new(move || ex(vec![b(&[(0., 0., k), (c, 0., k)])], h))));
                fams.push((format!("halflens c={c},s={s:e},{hn}"), Box::new(move || ex(vec![b(&[(0., 0., k), (c, 0., 0.0)])], h))));
                // The same arc on a block a chord deep: an ordinary body with
                // one side bowed out or in.
                fams.push((format!("bowblock c={c},s={s:e},{hn}"), Box::new(move || ex(vec![b(&[(0., 0., k), (c, 0., 0.), (c, c, 0.), (0., c, 0.)])], h))));
                fams.push((format!("dentblock c={c},s={s:e},{hn}"), Box::new(move || ex(vec![b(&[(0., 0., -k), (c, 0., 0.), (c, c, 0.), (0., c, 0.)])], h))));
                // A biconvex disc: the lens revolved about its axis.
                fams.push((format!("lentil c={c},s={s:e},{hn}"), Box::new(move || rev(b(&[(0., -s, (0.5f64 * (2.0 * s / c).atan()).tan() * 1.0), (c, 0., (0.5f64 * (2.0 * s / c).atan()).tan() * 1.0), (0., s, 0.)])))));
            }
        }
    }
    // Lofts through sections turned about a line: a lune and a pinned square
    // about their own hinge (a side of the chart that is a point), and the same
    // about a line off them.
    for (total, n) in [(0.5, 2u32), (0.8, 2), (2.0, 3), (3.5, 4), (4.5, 4), (5.5, 4), (6.0, 4), (6.0, 6), (6.2, 4), (6.6, 4)] {
        for shape in ["lune", "pinned", "lune-ring", "pinned-ring"] {
            if shape.ends_with("ring") && total > 6.2 { continue; }
            fams.push((format!("{shape} a={total},n={n}"), Box::new(move || {
                let q = (PI / 8.0).tan();
                let section = if shape.starts_with("lune") {
                    vec![lp(b(&[(-1.0, 0.0, 0.0), (1.0, 0.0, q)]))]
                } else {
                    sweep::test_support::pinned_square()
                };
                let (at, about) = match shape {
                    "lune" => ([0.0; 3], [1.0, 0.0, 0.0]),
                    "pinned" => ([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0]),
                    _ => ([0.0, -4.0, 0.0], [1.0, 0.0, 0.0]),
                };
                let ms: Vec<geom_core::Affine3<f64>> = (0..n).map(|k| {
                    let a = total * f64::from(k) / f64::from(n - 1);
                    if a == 0.0 { geom_core::Affine3::identity() } else { sweep::test_support::turn_about(at, about, a) }
                }).collect();
                let places = sweep::test_support::rigid_places(&ms, tol());
                let sections = sweep::test_support::lift_sections::<f64>(&vec![section.clone(); ms.len()]);
                let places = sweep::test_support::lift_places::<f64>(&places, tol());
                sweep::loft_body::<f64>(&sections, &places, 1, tol()).unwrap().body.into_body()
            })));
        }
    }
    let _ = (sq, TAU, corners::<f64> as fn(&[(f64, f64)]) -> V);
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    for (name, f) in &fams {
        if only.as_ref().is_some_and(|o| {
            !o.split(';').any(|o| match o.split_once(':') {
                Some((f, p)) => *name == format!("{f} {p}"),
                None => name.split(' ').next() == Some(o),
            })
        }) {
            continue;
        }
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f()));
        let Ok(body) = built else {
            println!("ROW {name} | NotBuilt");
            continue;
        };
        for &s in &far {
            let mut poses = vec![("as built".to_string(), None), ("turned".to_string(), Some(turn(0.7, [s, -s, s])))];
            // `POSES=n`: n turns more, each about an axis of its own.
            let n: u32 = std::env::var("POSES").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
            for i in 1..=n {
                let a = f64::from(i);
                let axis = Vec3::new((1.7 * a).sin(), (2.9 * a).cos(), (0.6 * a).sin() + 0.1).normalize();
                let m = RigidMotion::rotation_about_normalized_axis(Point3::new(0., 0., 0.), axis, 0.37 * a).unwrap();
                poses.push((format!("pose{i}"), Some(m)));
            }
            for (p, m) in poses {
                let what = format!("{name} {p} {s}");
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let moved = match &m {
                        None => body.clone(),
                        Some(m) => match topo::transform_rigid(&body, m) {
                            Ok(b) => b,
                            Err(_) => return println!("ROW {what} | NotMoved"),
                        },
                    };
                    match fin(moved) {
                        Ok(b) => ask(&what, &b),
                        Err(e) => println!("ROW {what} | NotFinished {e}"),
                    }
                }));
                if r.is_err() {
                    println!("ROW {what} | Panicked");
                }
            }
        }
    }
}
