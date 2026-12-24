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
        Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: env_f("PAIRS", 65_536.0) as usize },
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
/// A number from the environment.
fn env_f(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}
/// A complex product, for the closed forms below.
fn mul(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn cis(t: f64) -> (f64, f64) {
    (t.cos(), t.sin())
}
fn lerp(a: (f64, f64), b: (f64, f64), v: f64) -> (f64, f64) {
    ((1. - v) * a.0 + v * b.0, (1. - v) * a.1 + v * b.1)
}
/// The least of `f` over [0, 1], by a grid and golden closing in.
fn least(f: &dyn Fn(f64) -> f64) -> (f64, f64) {
    let n = 2000;
    let k = (0..=n).min_by(|&a, &b| f(a as f64 / n as f64).total_cmp(&f(b as f64 / n as f64))).unwrap();
    let (mut a, mut b) = ((k as f64 - 1.) / n as f64, (k as f64 + 1.) / n as f64);
    a = a.max(0.);
    b = b.min(1.);
    for _ in 0..200 {
        let (p, q) = (a + (b - a) / 3., b - (b - a) / 3.);
        if f(p) < f(q) { b = q } else { a = p }
    }
    let v = 0.5 * (a + b);
    (v, f(v))
}
/// `loft` of one loop to another, a unit apart along z, walls ruled.
fn loft2(a: V, c: V) -> Body<f64> {
    loft_by(a, c, 1.0)
}
/// The same, `h` apart.
fn loft_by(a: V, c: V, h: f64) -> Body<f64> {
    let ms = [geom_core::Affine3::identity(), geom_core::Affine3::translation(Vec3::new(0., 0., h))];
    let places = sweep::test_support::rigid_places(&ms, tol());
    let sections = sweep::test_support::lift_sections::<f64>(&vec![vec![lp(a)], vec![lp(c)]]);
    let places = sweep::test_support::lift_places::<f64>(&places, tol());
    sweep::loft_body::<f64>(&sections, &places, 1, tol()).unwrap().body.into_body()
}
/// **A triangle whose sides at one corner open by `least` radians at the
/// least on the way up**: its sides at the origin are the segment `L` and the
/// chord `C`, an arc of bulge `k` bowed toward `L`. A ruled wall over an arc
/// of one bulge is at every height that arc on the chord between, so the
/// opening at a height is `arg(C/L) − 2 atan k`, in closed form.
fn horn(k: f64, want: f64) -> Body<f64> {
    let (beta, turn) = (2.0 * k.atan(), 1.2);
    let phi = beta + 0.5;
    let sides = |r: f64| (((1., 0.), cis(phi)), ({ let l = cis(turn); (r * l.0, r * l.1) }, cis(turn + phi)));
    let opening = |r: f64| {
        let ((l0, c0), (l1, c1)) = sides(r);
        least(&|v| { let q = mul(lerp(c0, c1, v), { let l = lerp(l0, l1, v); (l.0, -l.1) }); q.1.atan2(q.0) - beta }).1
    };
    let (mut lo, mut hi) = (1.0f64, 60.0f64);
    assert!(opening(lo) > want && opening(hi) < want);
    for _ in 0..200 { let m = 0.5 * (lo + hi); if opening(m) > want { lo = m } else { hi = m } }
    let ((l0, c0), (l1, c1)) = sides(lo);
    let tri = |l: (f64, f64), c: (f64, f64)| b(&[(0., 0., 0.), (l.0, l.1, 0.), (c.0, c.1, -k)]);
    let (a, z) = (tri(l0, c0), tri(l1, c1));
    eprintln!("BUILT horn k={k} want={want:e} opening={:e} r={lo}", opening(lo));
    let sc = env_f("SC", 1.0);
    let by = |v: V| -> V { v.into_iter().map(|(p, k)| (Point2::new(p.x * sc, p.y * sc), k)).collect() };
    loft_by(by(a), by(z), sc)
}
/// **A tooth over a slot's floor that comes to `want` metres of it at the
/// least on the way up**: the section turns by a radian and the tooth slides
/// along the floor meanwhile.
fn tooth(want: f64) -> Body<f64> {
    let (h, turn) = (0.05, 1.0);
    let at = |x: f64, t: f64| -> Vec<(f64, f64)> {
        [(1., 0.), (-1., 0.), (-1., 0.6), (x - 0.15, 0.6), (x, h), (x + 0.15, 0.6), (1., 0.6), (1., 1.), (-1.5, 1.), (-1.5, -1.), (1., -1.)]
            .iter().map(|&p| mul(p, cis(t))).collect()
    };
    let xa = 0.3;
    let gap = |shift: f64| {
        let (p, q) = (at(xa, 0.), at(xa - shift, turn));
        least(&|v| {
            let w = |i: usize| lerp(p[i], q[i], v);
            let (e, f, t) = (w(0), w(1), w(4));
            let d = (e.0 - f.0, e.1 - f.1);
            (d.0 * (t.1 - f.1) - d.1 * (t.0 - f.0)) / d.0.hypot(d.1)
        }).1
    };
    let (mut lo, mut hi) = (0.0f64, 0.6f64);
    assert!(gap(lo) > want && gap(hi) < want, "{} {}", gap(lo), gap(hi));
    for _ in 0..200 { let m = 0.5 * (lo + hi); if gap(m) > want { lo = m } else { hi = m } }
    eprintln!("BUILT tooth want={want:e} gap={:e}", gap(lo));
    let v = |p: Vec<(f64, f64)>| b(&p.iter().map(|&(x, y)| (x, y, 0.)).collect::<Vec<_>>());
    // Counter-clockwise from the slot's mouth.
    loft2(v(at(xa, 0.)), v(at(xa - lo, turn)))
}
/// Two solids in one body, the second moved by `s`.
fn both(a: Body<f64>, c: Body<f64>, s: [f64; 3]) -> Body<f64> {
    let m = RigidMotion::rotation_about_normalized_axis(Point3::new(0., 0., 0.), Vec3::unit_z(), 0.0)
        .and_then(|m| m.translated(Vec3::new(s[0], s[1], s[2]))).unwrap();
    let moved = topo::transform_rigid(&c, &m).unwrap();
    let mut a = a;
    topo::graft_disjoint(&mut a, &moved).unwrap();
    a
}
/// Asked on tier 3's facts alone, for a body its finish refuses.
/// A rod of radius 0.3 lying along x, its axis through the origin.
fn tube_free_rod() -> Body<f64> {
    let m = RigidMotion::rotation_about_normalized_axis(Point3::new(0., 0., 0.), Vec3::unit_y(), PI / 2.0)
        .and_then(|m| m.translated(Vec3::new(-0.7, 0., 0.))).unwrap();
    topo::transform_rigid(&ex(vec![circle(0., 0., 0.3, true)], 1.4), &m).unwrap()
}
fn ask_unfinished(name: &str, body: &Body<f64>) {
    let of = match topo::geometric(body, tol()) {
        Ok(of) => of,
        Err(e) => { let mut s = format!("{e:?}"); s.truncate(160); return println!("ROW {name} | NotGeometric {s}"); }
    };
    let t = std::time::Instant::now();
    let r = embedded(&of, body.faces().map(|(k, _)| k).collect(), Band::linear(tol()).unwrap(),
        Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: env_f("PAIRS", 65_536.0) as usize });
    let mut v = format!("{:?}", r.verdict);
    v = v.replacen("Refused(", "Refused ", 1).replacen("Crosses(", "Crosses ", 1);
    v.truncate(420);
    println!("ROW {name} | {v}");
    eprintln!("TIME {:8.3} {name}", t.elapsed().as_secs_f64());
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
    // Bad bodies with their good neighbours, each by a depth or a gap in eps
    // that is known in closed form: `g` is negative where the walls cross.
    {
        let e = tol().eps();
        let more: Vec<f64> = std::env::var("GS").ok().map(|g| g.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
        for g in more.into_iter().chain([1e6, 1e4, 100.0, 30.0, 12.0, 9.0, 3.0, 0.5, 0.0, -0.5, -1.5, -3.0, -10.0, -30.0, -100.0, -1e4, -1e6]) {
            fams.push((format!("needle g={g}"), Box::new(move || horn(0.0, g * e))));
            fams.push((format!("tooth g={g}"), Box::new(move || tooth(g * e))));
            for k in [0.05, 0.2, 0.6] {
                // The arc's radius where the opening is least is near its
                // chord's over 2 sin β; the depth is R α² / 2.
                let r = env_f("SC", 1.0) * 0.852 / (2.0 * (2.0 * f64::atan(k)).sin());
                let a = (2.0 * (g * e).abs() / r).sqrt() * if g < 0.0 { -1.0 } else { 1.0 };
                if a > 0.4 || a < -0.4 { continue; }
                fams.push((format!("horn{k} g={g}"), Box::new(move || horn(k, a))));
            }
            fams.push((format!("rod-on-plate g={g}"), Box::new(move || {
                let rod = tube_free_rod();
                both(ex(vec![b(&[(-1., -1., 0.), (1., -1., 0.), (1., 1., 0.), (-1., 1., 0.)])], 0.5), rod, [0., 0., 0.5 + 0.3 + g * e])
            })));
            fams.push((format!("ball-on-plate g={g}"), Box::new(move || {
                both(ex(vec![b(&[(-1., -1., 0.), (1., -1., 0.), (1., 1., 0.), (-1., 1., 0.)])], 0.5), rev(b(&[(0.0, -0.3, 1.0), (0.0, 0.3, 0.0)])), [0.1, 0.05, 0.5 + 0.3 + g * e])
            })));
            fams.push((format!("rod-in-hole g={g}"), Box::new(move || {
                both(ex(vec![b(&[(-1., -1., 0.), (1., -1., 0.), (1., 1., 0.), (-1., 1., 0.)]), circle(0., 0., 0.5, false)], 0.5), ex(vec![circle(0., 0., 0.3, true)], 0.8), [0.2 - g * e, 0., -0.1])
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
            { println!("ROW {name} | NotBuilt"); }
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
                    let bad = name.contains(" g=");
                    match fin(moved.clone()) {
                        Ok(b) => ask(&what, &b),
                        Err(_) if bad => ask_unfinished(&what, &moved),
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
