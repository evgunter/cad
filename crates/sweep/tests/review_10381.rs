//! Review probe of PR 10381: `review_10381 <filter>` runs each pose whose
//! label starts with the filter, and prints what its shell gave.
//! References are integrals over the thin rod's disc, never the kernel's.
#![allow(clippy::all, clippy::pedantic, warnings)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

type V = Vec3<f64>;
fn tol() -> Tol { Tol::witness() }
fn v(x: f64, y: f64, z: f64) -> V { Vec3::new(x, y, z) }

fn moved(b: &Body<f64>, m: &Affine3<f64>) -> AtRestBody<f64> {
    let m = geom_core::test_support::rigid(m, tol());
    finished("moved", topo::transform_rigid(b, &m).unwrap(), tol())
}
fn rot(axis: V, by: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), axis, by)
}
/// How a rod is built.
#[derive(Clone, Copy, PartialEq)]
enum How { Prism, Down, Tri, Rev, Mirror }
/// A rod of radius r about z over [a, b].
fn rod(r: f64, a: f64, b: f64, how: How) -> AtRestBody<f64> {
    let half = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
    match how {
        How::Prism => finished("rod", prism_at(half, a, b - a, tol()), tol()),
        // Extruded the other way, by a turn over.
        How::Down => moved(&prism_at(half, -b, b - a, tol()), &rot(Vec3::unit_x(), PI)),
        How::Tri => {
            let bulge = (PI / 6.0).tan();
            let at = |k: f64| { let (s, c) = (2.0 * PI * k / 3.0).sin_cos(); (Point2::new(r * c, r * s), bulge) };
            finished("rod", prism_at(vec![at(0.0), at(1.0), at(2.0)], a, b - a, tol()), tol())
        }
        // Revolved about y: y -> z.
        How::Rev => {
            let p = [(0.0, a), (r, a), (r, b), (0.0, b)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
            moved(&revolved_about_y(p, sweep::Revolution::Full, tol()), &rot(Vec3::unit_x(), FRAC_PI_2))
        }
        How::Mirror => {
            let m = topo::Reflection::across(Point3::origin(), Vec3::unit_z(), tol()).unwrap();
            finished("mirror", topo::mirror_body(&prism_at(half, -b, b - a, tol()), &m, tol()).unwrap(), tol())
        }
    }
}
fn op(what: char, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let got = match what { '+' => topo::union(a, b, tol()), '-' => topo::subtract(a, b, tol()), _ => topo::intersect(a, b, tol()) };
    match got { Ok(BooleanResult::Body(u)) => Ok(u.body), Ok(_) => Err("empty".into()), Err(e) => Err(format!("BOOLEAN {}", cut(&format!("{e}")))) }
}
fn cut(s: &str) -> String { s.chars().take(330).collect() }
fn volume(b: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume
}
fn ends(b: &Body<f64>) -> Vec<FaceKey> {
    b.faces().filter(|(k, _)| matches!(b.face_surface(*k), Ok(geom::Surface::Plane { .. }))).map(|(k, _)| k).collect()
}

/// ∫ over the disc of radius r, its centre `off` up y, of √(R² − y²).
fn exit(big: f64, r: f64, off: f64) -> f64 {
    let n = 20000;
    let step = PI / n as f64;
    (0..n).map(|i| {
        let (s, c) = ((i as f64 + 0.5) * step).sin_cos();
        let y = off + r * c;
        2.0 * (r * s).powi(2) * (big * big - y * y).max(0.0).sqrt() * step
    }).sum()
}

#[derive(Clone, Copy)]
struct Pose {
    big: f64, half: f64, thin: f64, len: f64, off: f64, phi: f64,
    spin_thin: f64, spin_big: f64, t: f64,
    op: char, through: bool, how_big: How, how_thin: How, swap: bool, scale: f64,
    /// Open the first `open` flat ends, 9 for all of them.
    open: usize, skip: usize,
    /// A turn about a generic axis and a shift, given to the operands or, `after`, to the body.
    turn: f64, shift: f64, after: bool,
}
const P: Pose = Pose { big: 0.010, half: 0.030, thin: 0.006, len: 0.030, off: 0.0, phi: FRAC_PI_2, spin_thin: 0.0, spin_big: 0.0, t: 0.001, op: '+', through: false, how_big: How::Prism, how_thin: How::Prism, swap: false, scale: 1.0, open: 0, skip: 0, turn: 0.0, shift: 0.0, after: false };

impl Pose {
    fn body(&self) -> Result<AtRestBody<f64>, String> {
        let s = self.scale;
        let place = Affine3::translation(v(0.6, -0.5, 0.62) * self.shift) * rot(v(0.36, 0.48, 0.8), self.turn);
        let sit = |b: AtRestBody<f64>| if self.after || (self.turn == 0.0 && self.shift == 0.0) { b } else { moved(&b, &place) };
        let run = moved(&rod(self.big * s, -self.half * s, self.half * s, self.how_big), &rot(Vec3::unit_z(), self.spin_big));
        let from = if self.through { -self.len } else { 0.0 };
        let thin = moved(&rod(self.thin * s, from * s, self.len * s, self.how_thin), &rot(Vec3::unit_z(), self.spin_thin));
        let thin = moved(&thin, &(Affine3::translation(v(0.0, self.off * s, 0.0)) * rot(Vec3::unit_y(), self.phi)));
        let (run, thin) = (sit(run), sit(thin));
        let b = if self.swap { op(self.op, &thin, &run)? } else { op(self.op, &run, &thin)? };
        Ok(if self.after { moved(&b, &place) } else { b })
    }
    /// The solid's volume, every wall inset by `t` but the open ends.
    fn solid(&self, t: f64, open_z: [f64; 2], open_x: [f64; 2]) -> f64 {
        let s = self.scale;
        let (big, off) = ((self.big - t) * s, self.off * s);
        let h = 2.0 * self.half * s - s * (open_z[0] + open_z[1]);
        let run = PI * big * big * h;
        let sin = self.phi.sin();
        match self.op {
            '+' => {
                let r = (self.thin - t) * s;
                let i = exit(big, r, off) / sin;
                let arm = |e: f64| PI * r * r * (self.len * s - e * s) - i;
                run + arm(open_x[0]) + if self.through { arm(open_x[1]) } else { 0.0 }
            }
            '-' => {
                let r = (self.thin + t) * s;
                let i = exit(big, r, off) / sin;
                run - if self.through { 2.0 * i } else { i + PI * r * r * t * s }
            }
            _ => 0.0,
        }
    }
}

/// The two rods' solid, inset by a wall: its signed distance's size at a point (exact at the boundary).
#[derive(Clone, Copy)]
struct Rods { op: char, big: f64, half: f64, thin: f64, len: f64, off: f64, phi: f64, through: bool }
impl Rods {
    fn at(&self, t: f64, p: Point3<f64>) -> f64 {
        let grow = if self.op == '-' { t } else { -t };
        let run = (p.x.hypot(p.y) - (self.big - t)).max(p.z.abs() - (self.half - t));
        let (sin, cos) = self.phi.sin_cos();
        let along = p.x * sin + p.z * cos;
        let across = (p.x * cos - p.z * sin).hypot(p.y - self.off);
        let from = if self.through { -self.len - grow } else if self.op == '-' { -grow } else { 0.0 };
        let arm = (across - (self.thin + grow)).max((from - along).max(along - (self.len + grow)));
        match self.op { '+' => run.min(arm), '-' => run.max(-arm), _ => run.max(arm) }
    }
    /// The most an edge of `b` stands off both the solid's boundary and its inset's.
    fn stray(&self, t: f64, b: &Body<f64>) -> f64 {
        b.edge_views().filter_map(|e| e.certified()).map(|c| {
            let (lo, hi) = c.params();
            (1..32).map(|k| { let p = c.carrier().eval(lo + (hi - lo) * k as f64 / 32.0); self.at(0.0, p).abs().min(self.at(t, p).abs()) }).fold(0.0, f64::max)
        }).fold(0.0, f64::max)
    }
}
fn shell_of(label: &str, body: &AtRestBody<f64>, t: f64, open: &[FaceKey], want: f64) { shelled(label, body, t, open, want, None) }
fn shelled(label: &str, body: &AtRestBody<f64>, t: f64, open: &[FaceKey], want: f64, rods: Option<Rods>) {
    let start = std::time::Instant::now();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(body, t, open, tol())));
    let took = start.elapsed().as_secs_f64();
    match got {
        Err(_) => println!("PANIC  {label}"),
        Ok(Err(e)) => println!("REFUSE {label} [{took:.1}s]: {}\n        dbg {}", cut(&format!("{e}")), cut(&format!("{e:?}"))),
        Ok(Ok(s)) => {
            let valid = topo::validate_geometric(&s.body, tol());
            let vol = volume(&s.body);
            let rel = (vol - want) / want;
            let ok = valid.is_ok() && rel.abs() < 1e-6;
            if let Some(stray) = rods.map(|r| r.stray(t, &s.body)).filter(|s| *s > 1e-7) { println!("STRAY  {label}: valid {}, and an edge stands {stray:.3e} m off the solid's boundary", valid.is_ok()); }
            println!("{} {label} [{took:.1}s]: vol {vol:.9e} want {want:.9e} rel {rel:.1e} {}", if ok { "ok    " } else { "WRONG " }, if valid.is_ok() { String::new() } else { cut(&format!("{valid:?}")) });
        }
    }
}

fn run(label: &str, p: Pose) {
    let filter = std::env::args().nth(1).unwrap_or_default();
    if !label.starts_with(&filter) { return; }
    let body = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.body())) {
        Ok(Ok(b)) => b,
        Ok(Err(e)) => { println!("NOBODY {label}: {e}"); return; }
        Err(_) => { println!("NOBODY {label}: panicked"); return; }
    };
    let vol = volume(&body);
    let whole = p.solid(0.0, [0.0; 2], [0.0; 2]);
    if ((vol - whole) / whole).abs() > 1e-6 { println!("OPERAND {label}: vol {vol:.9e} want {whole:.9e}"); }
    let all = ends(&body);
    // The flat ends, told apart by their normals: in the pose's own frame the run's are z.
    let s = p.scale;
    let place = Affine3::translation(v(0.6, -0.5, 0.62) * p.shift) * rot(v(0.36, 0.48, 0.8), p.turn);
    let zed = place.transform_vec(Vec3::unit_z());
    let open: Vec<FaceKey> = all.iter().copied().skip(p.skip).take(p.open).collect();
    let mut oz = [p.t; 2]; let mut ox = [p.t; 2];
    for f in &open {
        let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(*f) else { unreachable!() };
        let along = frame.axis().dot(zed).abs();
        let slot = if along > 1.0 - 1e-9 { &mut oz } else { &mut ox };
        if slot[0] != 0.0 { slot[0] = 0.0 } else { slot[1] = 0.0 }
    }
    let plain = p.turn == 0.0 && p.shift == 0.0 && p.scale == 1.0 && open.is_empty();
    shelled(label, &body, p.t * s, &open, whole - p.solid(p.t, oz, ox), plain.then_some(Rods { op: p.op, big: p.big, half: p.half, thin: p.thin, len: p.len, off: p.off, phi: p.phi, through: p.through }));
}

fn main() {
    std::panic::set_hook(Box::new(|i| eprintln!("panicked: {i}")));
    if wants("pose") && std::env::args().len() > 1 {
        for (n, row) in topo::pose_reach_rows::ROWS { if std::panic::catch_unwind(row).is_err() { println!("RED pose {n}"); } }
        println!("pose rows done");
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("follow") {
        let n = |i: usize, d: u64| std::env::args().nth(i).and_then(|s| s.parse().ok()).unwrap_or(d);
        return topo::pose_reach_rows::follow(n(2, 1), n(3, 50) as usize);
    }
    let deg = PI / 180.0;
    more();
    // Seam turns against thin walls: does the edge stay in its reading?
    for t in [5e-5, 1e-4, 2e-4, 3e-4, 4e-4, 5e-4, 7e-4] { for i in 0..4 { for j in 0..4 {
        run(&format!("grid {t:e} {i} {j}"), Pose { t, spin_thin: 0.1 + i as f64 * 0.7, spin_big: 0.05 + j as f64 * 0.75, ..P });
    } } }
    run("base", P);
    // Angles.
    for d in [80.0, 70.0, 60.0, 45.0, 35.0, 30.0] {
        run(&format!("angle {d}"), Pose { phi: d * deg, half: 0.05, len: 0.05, ..P });
        run(&format!("angle {d} spun"), Pose { phi: d * deg, half: 0.05, len: 0.05, spin_thin: 0.7, spin_big: 0.3, ..P });
    }
    // Ratios, thin walls.
    for (n, t) in [(1.01, 1e-3), (1.05, 1e-3), (1.2, 1e-3), (2.0, 1e-3), (4.0, 1e-3), (8.0, 1e-3), (20.0, 2e-4)] {
        run(&format!("ratio 1:{n}"), Pose { thin: 0.010 / n, t, spin_thin: 0.5, ..P });
    }
    for t in [1e-6, 1e-5, 1e-4, 3e-3, 5e-3, 5.9e-3, 5.99e-3, 5.9999e-3, 6e-3, 7e-3] {
        run(&format!("wall {t:e}"), Pose { t, ..P });
        run(&format!("wall {t:e} spun"), Pose { t, spin_thin: 1.1, spin_big: 0.4, ..P });
    }
    // Scale.
    for s in [100.0, 10.0, 0.1, 0.01] {
        run(&format!("scale {s}"), Pose { scale: s, spin_thin: 0.4, ..P });
    }
    // Placement.
    for (n, turn, shift) in [("near", 1.0, 0.1), ("one metre", 1.0, 1.0), ("100 m", 1.0, 100.0), ("1 km", 1.0, 1000.0), ("turned", 2.1, 0.0)] {
        run(&format!("place {n}, operands"), Pose { turn, shift, spin_thin: 0.4, ..P });
        run(&format!("place {n}, body"), Pose { turn, shift, spin_thin: 0.4, after: true, ..P });
    }
    // Constructions.
    for (n, how) in [("prism", How::Prism), ("down", How::Down), ("tri", How::Tri), ("rev", How::Rev), ("mirror", How::Mirror)] {
        run(&format!("how thin {n}"), Pose { how_thin: how, spin_thin: 0.3, ..P });
        run(&format!("how big {n}"), Pose { how_big: how, spin_thin: 0.3, ..P });
        run(&format!("how both {n}"), Pose { how_big: how, how_thin: how, spin_thin: 0.3, spin_big: 0.2, ..P });
        run(&format!("how through {n}"), Pose { how_thin: how, spin_thin: 0.3, through: true, off: 0.001, ..P });
        run(&format!("how both {n} drilled"), Pose { how_big: how, how_thin: how, spin_thin: 0.3, spin_big: 0.2, op: '-', through: true, ..P });
    }
    // Operand order.
    run("swap tee", Pose { swap: true, spin_thin: 0.4, ..P });
    run("swap tee 60", Pose { swap: true, phi: 60.0 * deg, spin_thin: 0.4, ..P });
    run("swap cross", Pose { swap: true, spin_thin: 0.4, off: 0.002, through: true, ..P });
    // Open ends.
    for open in 1..=3 { for skip in 0..=(3 - open) {
        run(&format!("open {open} from {skip}"), Pose { open, skip, ..P });
        run(&format!("open {open} from {skip} spun 60"), Pose { open, skip, phi: 60.0 * deg, half: 0.05, len: 0.05, spin_thin: 0.7, ..P });
    } }
    // Drilled rods: the hole's wall grows while the rod's shrinks.
    for (n, thin, t) in [("r2", 0.002, 1e-3), ("r4", 0.004, 1e-3), ("r6", 0.006, 1e-3), ("r7.5", 0.0075, 1e-3), ("r7.9", 0.0079, 1e-3), ("r7.99", 0.00799, 1e-3), ("r8", 0.008, 1e-3), ("r8.01", 0.00801, 1e-3), ("r8.1", 0.0081, 1e-3), ("r8.5", 0.0085, 1e-3), ("r9.5", 0.0095, 1e-3)] {
        for (m, a, b) in [("0", 0.0, 0.0), ("a", 0.5, 0.0), ("b", FRAC_PI_2, 0.0), ("c", 0.0, 0.7), ("d", 1.2, 1.3)] {
            run(&format!("drill {n} {m}"), Pose { thin, t, op: '-', through: true, spin_thin: a, spin_big: b, ..P });
        }
    }
    run("blind r4", Pose { thin: 0.004, op: '-', spin_thin: 0.5, ..P });
    run("blind r6 60", Pose { thin: 0.006, op: '-', spin_thin: 0.5, phi: 60.0 * deg, half: 0.05, len: 0.05, ..P });
    run("drill off", Pose { thin: 0.004, off: 0.003, op: '-', through: true, spin_thin: 0.5, ..P });
    run("drill open", Pose { thin: 0.004, op: '-', through: true, spin_thin: 0.5, open: 2, ..P });
    // A thin branch leaning far over, walls near its radius: the loop slides by more than its own size.
    for (d, r, t) in [(30.0, 0.0025, 0.002), (30.0, 0.0025, 0.0024), (40.0, 0.0025, 0.002), (25.0, 0.003, 0.0025), (60.0, 0.002, 0.0015)] { for spin in [0.0, 0.6, 1.2] {
        run(&format!("oblique {d} r{r} t{t} spun {spin}"), Pose { phi: d * deg, thin: r, t, half: 0.05, len: 0.05, spin_thin: spin, spin_big: 1.2, ..P });
        run(&format!("oblique drill {d} r{r} t{t} spun {spin}"), Pose { phi: d * deg, thin: r, t, half: 0.08, len: 0.08, spin_thin: spin, spin_big: 1.2, op: '-', through: true, ..P });
    } }
    // Near tangent from outside: off + thin close to the run.
    for off in [0.0035, 0.0039, 0.00399, 0.003999, 0.004] {
        run(&format!("edgewise {off}"), Pose { off, spin_thin: 0.3, ..P });
    }
    // Seam slides: spins swept.
    for k in 0..24 {
        let spin = k as f64 * PI / 24.0;
        run(&format!("sweep tee {k}"), Pose { spin_thin: spin, spin_big: 0.1, off: 0.001, ..P });
    }
    for k in 0..12 {
        let spin = k as f64 * PI / 12.0;
        run(&format!("sweep near {k}"), Pose { thin: 0.0097, spin_thin: spin, spin_big: 0.1, ..P });
        run(&format!("sweep equal {k}"), Pose { thin: 0.010, spin_thin: spin, spin_big: 0.1, ..P });
        run(&format!("sweep thick {k}"), Pose { t: 0.004, spin_thin: spin, spin_big: 0.1, off: 0.001, ..P });
        run(&format!("sweep drill {k}"), Pose { t: 0.002, op: '-', through: true, spin_thin: spin, spin_big: 0.1, off: 0.001, ..P });
    }
}

fn wants(label: &str) -> bool { label.starts_with(&std::env::args().nth(1).unwrap_or_default()) }
fn at(label: &str, body: Result<AtRestBody<f64>, String>, t: f64, cavity: Result<AtRestBody<f64>, String>) {
    match (body, cavity) {
        (Ok(b), Ok(c)) => { let want = volume(&b) - volume(&c); shell_of(label, &b, t, &[], want) }
        (Ok(b), Err(e)) => { println!("NOCAVITY {label}: {e}"); shell_of(label, &b, t, &[], f64::NAN) }
        (Err(e), _) => println!("NOBODY {label}: {e}"),
    }
}
/// A rod about the direction (sin phi, 0, cos phi) turned `az` about z, through (0,0,z0), its axis moved `off` along its own y.
fn branch(r: f64, a: f64, b: f64, spin: f64, phi: f64, az: f64, off: f64, z0: f64) -> AtRestBody<f64> {
    let thin = moved(&rod(r, a, b, How::Prism), &rot(Vec3::unit_z(), spin));
    moved(&thin, &(Affine3::translation(v(0.0, 0.0, z0)) * rot(Vec3::unit_z(), az) * Affine3::translation(v(0.0, off, 0.0)) * rot(Vec3::unit_y(), phi)))
}
fn cone(r0: f64, r1: f64, a: f64, b: f64, t: f64) -> AtRestBody<f64> {
    // A frustum about z, radius r0 at a and r1 at b, inset by t.
    let slope = (r1 - r0) / (b - a);
    let r = |z: f64| r0 + slope * (z - a) - t * (1.0 + slope * slope).sqrt();
    let (a, b) = (a + t, b - t);
    let p = [(0.0, a), (r(a), a), (r(b), b), (0.0, b)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    moved(&revolved_about_y(p, sweep::Revolution::Full, tol()), &rot(Vec3::unit_x(), FRAC_PI_2))
}
fn more() {
    let h = FRAC_PI_2;
    let run = |t: f64| rod(0.010 - t, t - 0.04, 0.04 - t, How::Prism);
    // Two branches on one run, two apart along it, and one on another.
    if wants("many two along") { let f = |t: f64| op('+', &op('+', &run(t), &branch(0.006 - t, 0.0, 0.03 - t, 0.3, h, 0.0, 0.0, -0.015))?, &branch(0.004 - t, 0.0, 0.03 - t, 1.0, h, 1.1, 0.001, 0.015)); at("many two along", f(0.0), 0.001, f(0.001)); }
    if wants("many three") { let f = |t: f64| op('+', &op('+', &op('+', &run(t), &branch(0.004 - t, 0.0, 0.03 - t, 0.3, h, 0.2, 0.0, 0.0))?, &branch(0.004 - t, 0.0, 0.03 - t, 1.0, h, 0.2 + 2.0 * PI / 3.0, 0.0, 0.0))?, &branch(0.004 - t, 0.0, 0.03 - t, 0.6, h, 0.2 + 4.0 * PI / 3.0, 0.0, 0.0)); at("many three", f(0.0), 0.001, f(0.001)); }
    // A twig on the branch, standing on the branch's own seam: it splits the strut.
    for (n, spin) in [("on seam", 0.0), ("beside", 0.9)] {
        let label = format!("twig {n}");
        if wants(&label) { let f = |t: f64| {
            let twig = moved(&rod(0.003 - t, 0.0, 0.02 - t, How::Prism), &(Affine3::translation(v(0.022, 0.0, 0.0)) * rot(Vec3::unit_y(), 0.0) * rot(Vec3::unit_z(), 0.4)));
            op('+', &op('+', &run(t), &branch(0.006 - t, 0.0, 0.035 - t, spin, h, 0.0, 0.0, 0.0))?, &twig) }; at(&label, f(0.0), 0.001, f(0.001)); }
    }
    // A branch cut across and glued back: its strut is split before the union.
    if wants("glued") { let f = |t: f64| {
        let two = op('+', &branch(0.006 - t, 0.0, 0.02, 0.3, h, 0.0, 0.0, 0.0), &branch(0.006 - t, 0.02, 0.03 - t, 0.3, h, 0.0, 0.0, 0.0))?;
        op('+', &run(t), &two) }; at("glued", f(0.0), 0.001, f(0.001)); }
    if wants("chopped") { let f = |t: f64| {
        // The tee, its branch shortened afterwards by a slab.
        let tee = op('+', &run(t), &branch(0.006 - t, 0.0, 0.05, 0.3, h, 0.0, 0.0, 0.0))?;
        let slab = finished("slab", sweep::test_support::brick::<f64>((0.03 - t, 0.09), (-0.05, 0.05), (-0.05, 0.05), tol()), tol());
        op('-', &tee, &slab) }; at("chopped", f(0.0), 0.001, f(0.001)); }
    // A bore through the run's whole length, then a branch: void walls beside the marched ones.
    for (n, off, z) in [("cone 0", 0.0, 0.0), ("cone off", 0.002, 0.004)] { if wants(n) { let f = |t: f64| op('+', &cone(0.012, 0.007, -0.03, 0.03, t), &branch(0.004 - t, 0.0, 0.03 - t, 1.0, h, 0.3, off, z)); at(n, f(0.0), 0.001, f(0.001)); } }
    if wants("cone drilled") { let f = |t: f64| op('-', &cone(0.012, 0.007, -0.03, 0.03, t), &branch(0.003 + t, -0.03, 0.03, 1.0, h, 0.3, 0.001, 0.0)); at("cone drilled", f(0.0), 0.001, f(0.001)); }
    if wants("cone leaning") { let f = |t: f64| op('+', &cone(0.012, 0.007, -0.04, 0.04, t), &branch(0.004 - t, 0.0, 0.04 - t, 1.0, 1.1, 0.3, 0.0, 0.0)); at("cone leaning", f(0.0), 0.001, f(0.001)); }
    if wants("steep cone") { let f = |t: f64| op('+', &cone(0.025, 0.007, -0.01, 0.01, t), &branch(0.003 - t, 0.0, 0.03 - t, 1.0, h, 0.3, 0.0, 0.0)); at("steep cone", f(0.0), 0.0005, f(0.0005)); }
    // Lens of two rods: both walls shrink, the solid is what they share.
    for (n, r, sp) in [("meet 6", 0.006, 0.7), ("meet 9.9", 0.0099, 0.7), ("meet 10", 0.010, 0.7)] { if wants(n) { let f = |t: f64| op('&', &run(t), &branch(r - t, -0.03, 0.03, sp, h, 0.0, 0.0, 0.0)); at(n, f(0.0), 0.001, f(0.001)); } }
    // Balls.
    for (n, off, r) in [("ball 1", 0.001, 0.004), ("ball 4", 0.004, 0.004), ("ball drilled", 0.002, 0.003)] { if wants(n) {
        let s = |t: f64| finished("ball", sweep::test_support::ball_poled_z(0.010 - t, v(0.0, 0.0, 0.0), tol()), tol());
        let f = |t: f64| if n.ends_with("drilled") { op('-', &s(t), &branch(r + t, -0.03, 0.03, 0.4, h, 0.0, off, 0.0)) } else { op('+', &s(t), &branch(r - t, 0.0, 0.03 - t, 0.4, h, 0.3, off, 0.0)) };
        at(n, f(0.0), 0.001, f(0.001)); } }
    // A tee cut by a slab and glued back, then shelled: what holds the loop's split points?
    let brick = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| finished("slab", sweep::test_support::brick::<f64>(x, y, z, tol()), tol());
    let tee = |t: f64| op('+', &run(t), &branch(0.006 - t, 0.0, 0.03 - t, 0.3, h, 0.2, 0.0, 0.0)).unwrap();
    for (n, x, y, z) in [("reglued z", (-0.1, 0.1), (-0.1, 0.1), (0.001, 0.1)), ("reglued y", (-0.1, 0.1), (0.001, 0.1), (-0.1, 0.1)), ("reglued x", (0.0095, 0.1), (-0.1, 0.1), (-0.1, 0.1))] {
        if !wants(n) { continue; }
        let b = brick(x, y, z);
        let (one, two) = match (op('-', &tee(0.0), &b), op('&', &tee(0.0), &b)) { (Ok(a), Ok(b)) => (a, b), (a, b) => { println!("NOBODY {n}: {:?} {:?}", a.err(), b.err()); continue; } };
        at(n, op('+', &one, &two), 0.001, Ok(tee(0.001)));
    }
    // Half a tee: its flat side alone moved, then all of it shelled.
    for (n, c) in [("half 1", 0.001), ("half 2", 0.0025), ("half 3", -0.002)] {
        if !wants(n) { continue; }
        let half = |t: f64, c: f64| op('-', &tee(t), &brick((-0.1, 0.1), (c, 0.1), (-0.1, 0.1)));
        let body = match half(0.0, c) { Ok(b) => b, Err(e) => { println!("NOBODY {n}: {e}"); continue; } };
        for d in [0.0005, -0.0005, 0.002] {
            let face = body.faces().find(|(k, _)| matches!(body.face_surface(*k), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().y.abs() > 0.9)).unwrap().0;
            let mut out: Body<f64> = (*body).clone();
            match topo::replace_face_offset(&mut out, face, d, tol()) {
                Err(e) => println!("REFUSE {n} plane by {d}: {}", cut(&format!("{e}"))),
                Ok(_) => { let got = volume(&finished("moved half", out, tol())); let want = volume(&half(0.0, c + d).unwrap()); println!("{} {n} plane by {d}: {got:.9e} want {want:.9e}", if ((got - want) / want).abs() < 1e-6 { "ok    " } else { "WRONG " }); }
            }
        }
        at(n, half(0.0, c), 0.001, half(0.001, c - 0.001));
    }
    // One wall at a time through the single-face door, in both orders.
    if wants("one by one") {
        let body = tee(0.0);
        let radius = |b: &Body<f64>, k: FaceKey| match b.face_surface(k) { Ok(geom::Surface::Cylinder { radius, .. }) => Some(radius.get()), _ => None };
        let group = |r: f64| body.faces().map(|(k, _)| k).filter(|k| radius(&body, *k).is_some_and(|x| (x - r).abs() < 1e-9)).collect::<Vec<_>>();
        for (n, order) in [("run first", [0.010, 0.006]), ("branch first", [0.006, 0.010])] {
            let mut out: Body<f64> = (*body).clone();
            for r in order { if let Err(e) = topo::replace_faces_offset(&mut out, &group(r), -0.001, tol()) { println!("REFUSE one by one, {n} at {r}: {}", cut(&format!("{e}"))); } }
            let got = volume(&finished("walls moved", out, tol()));
            let want = PI * 0.009f64.powi(2) * 0.08 + PI * 0.005f64.powi(2) * 0.03 - exit(0.009, 0.005, 0.0);
            println!("{} one by one, {n}: {got:.12e} want {want:.12e}", if ((got - want) / want).abs() < 1e-6 { "ok    " } else { "WRONG " });
        }
    }
    // Two rods laid across each other, their axes far enough apart that they meet in one loop
    // that goes round neither: with both seams off it, the loop is an edge with one vertex.
    let lens = |a: f64, b: f64, off: f64| {
        let (lo, hi) = ((off - b).max(-a), (off + b).min(a));
        let n = 200_000;
        (0..n).map(|i| {
            // Substituted so the root ends are smooth.
            let th = (i as f64 + 0.5) / n as f64 * PI;
            let y = 0.5 * (lo + hi) - 0.5 * (hi - lo) * th.cos();
            4.0 * ((a * a - y * y).max(0.0) * (b * b - (y - off) * (y - off)).max(0.0)).sqrt() * 0.5 * (hi - lo) * th.sin() * PI / n as f64
        }).sum::<f64>()
    };
    for (r, off) in [(0.006, 0.012), (0.006, 0.009), (0.006, 0.0135), (0.006, 0.0045), (0.010, 0.012), (0.010, 0.004), (0.003, 0.0105), (0.006, 0.0141)] {
        for (seams, spin, spin_big) in [("clear", 0.0, 0.0), ("off", FRAC_PI_2, 0.0), ("quarter", 0.0, FRAC_PI_2), ("turned", 0.8, 0.5)] {
            for what in ['+', '&', '-'] { for t in [0.001, 0.0002] {
                let label = format!("logs {what} r{r} off{off} {seams} t{t}");
                if !wants(&label) { continue; }
                let big = moved(&rod(0.010, -0.04, 0.04, How::Prism), &rot(Vec3::unit_z(), spin_big));
                let body = match op(what, &big, &branch(r, -0.04, 0.04, spin, h, 0.0, off, 0.0)) { Ok(b) => b, Err(e) => { println!("NOBODY {label}: {e}"); continue; } };
                let solid = |t: f64| {
                    let (a, len) = (0.010 - t, 0.08 - 2.0 * t);
                    match what {
                        '+' => PI * (a * a + (r - t) * (r - t)) * len - lens(a, r - t, off),
                        '&' => lens(a, r - t, off),
                        _ => PI * a * a * len - lens(a, r + t, off),
                    }
                };
                shelled(&label, &body, t, &[], solid(0.0) - solid(t), Some(Rods { op: what, big: 0.010, half: 0.04, thin: r, len: 0.04, off, phi: h, through: true }));
            } }
        }
    }
    // One loop with a waist: off just past the radii's difference, so its two sides pass close.
    for (r, off) in [(0.006, 0.0041), (0.006, 0.00401), (0.0095, 0.0006), (0.0095, 0.00051), (0.010, 0.0002), (0.010, 0.0008)] {
        for (seams, spin, spin_big) in [("clear", 0.0, 0.0), ("off", FRAC_PI_2, 0.0), ("quarter", 0.0, FRAC_PI_2), ("turned", 0.8, 0.5)] { for t in [0.001, 0.003] {
            let label = format!("waist r{r} off{off} {seams} t{t}");
            if !wants(&label) { continue; }
            let big = moved(&rod(0.010, -0.04, 0.04, How::Prism), &rot(Vec3::unit_z(), spin_big));
            let body = match op('+', &big, &branch(r, -0.04, 0.04, spin, h, 0.0, off, 0.0)) { Ok(b) => b, Err(e) => { println!("NOBODY {label}: {e}"); continue; } };
            let solid = |t: f64| PI * ((0.010 - t).powi(2) + (r - t).powi(2)) * (0.08 - 2.0 * t) - lens(0.010 - t, r - t, off);
            shelled(&label, &body, t, &[], solid(0.0) - solid(t), Some(Rods { op: '+', big: 0.010, half: 0.04, thin: r, len: 0.04, off, phi: h, through: true }));
        } }
    }
    // A drilled rod whose own seam stands just outside the hole: the hole's inset wall reaches it.
    for deg in [30, 35, 38, 40, 43, 45, 47, 50, 53, 60, 90] {
        crate::run(&format!("joins {deg}"), Pose { op: '-', through: true, spin_big: deg as f64 * PI / 180.0, ..P });
    }
    // The same beside a square hole, whose walls are planes: closed forms throughout.
    if wants("square") {
        let half = 0.006;
        let rod = moved(&rod(0.010, -0.03, 0.03, How::Prism), &rot(Vec3::unit_z(), 0.7));
        let body = op('-', &rod, &brick((-0.05, 0.05), (-half, half), (-half, half))).unwrap();
        match topo::shell(&body, 0.001, tol()) {
            Err(e) => println!("REFUSE square: {}", cut(&format!("{e}"))),
            Ok(s) => {
                let at = |t: f64, p: Point3<f64>| (p.x.hypot(p.y) - (0.010 - t)).max(p.z.abs() - (0.03 - t)).max(half + t - p.y.abs().max(p.z.abs()));
                let stray = s.body.edge_views().filter_map(|e| e.certified()).map(|c| { let (lo, hi) = c.params(); (1..32).map(|k| { let p = c.carrier().eval(lo + (hi - lo) * k as f64 / 32.0); at(0.0, p).abs().min(at(0.001, p).abs()) }).fold(0.0, f64::max) }).fold(0.0, f64::max);
                println!("SHELLS square: valid {:?}, an edge stands {stray:.3e} m off", topo::validate_geometric(&s.body, tol()));
            }
        }
    }
    // What such a body does next: a mesh, and a cut.
    if wants("after") { for (n, b) in [("seam clear of the hole", 0.0), ("seam in the hole's path", 0.7)] {
        let body = Pose { op: '-', through: true, spin_big: b, spin_thin: 0.3, ..P }.body().unwrap();
        let out = match topo::shell(&body, 0.001, tol()) { Ok(s) => s.body, Err(e) => { println!("after, {n}: refused {e}"); continue; } };
        println!("after, {n}: stray {:.2e}", Rods { op: '-', big: 0.010, half: 0.03, thin: 0.006, len: 0.03, off: 0.0, phi: FRAC_PI_2, through: true }.stray(0.001, &out));
        match mesh::tessellate(&out, 1e-4, tol()) { Ok(m) => println!("after, {n}: mesh check {:?}", mesh::validate::check_mesh(&m)), Err(e) => println!("after, {n}: mesh refuses {}", cut(&format!("{e:?}"))) }
        for (m, y) in [("beside the seam", 0.0045), ("across it", -0.002)] {
            let cut_by = brick((-0.1, 0.1), (y, 0.1), (-0.1, 0.1));
            match (op('-', &out, &cut_by), op('&', &out, &cut_by)) {
                (Ok(a), Ok(b)) => println!("after, {n}, cut {m}: halves {:.9e} + {:.9e} = {:.9e}, whole {:.9e}", volume(&a), volume(&b), volume(&a) + volume(&b), volume(&out)),
                (a, b) => println!("after, {n}, cut {m}: {:?} | {:?}", a.err(), b.err()),
            }
        }
    } }
    // The coned tube's one cone moved at the certifying scalar.
    if wants("interval") {
        use geom_core::{Interval, Real};
        let i = |x: f64| Interval::from_f64(x);
        let verts = [(0.4, 0.0), (0.8, 0.0), (0.6, 0.3), (0.4, 0.7)].map(|(x, y)| (Point2::new(i(x), i(y)), i(0.0))).to_vec();
        let mut b = sweep::test_support::revolved_about_y_at::<Interval>(verts, sweep::Revolution::Full, tol());
        let faces: Vec<FaceKey> = b.faces().filter(|(k, _)| matches!(b.face_surface(*k), Ok(geom::Surface::Cone { .. }))).map(|(k, _)| k).collect();
        for f in faces { println!("interval cone by 0.05: {:?}", topo::replace_face_offset(&mut b, f, i(0.05), tol()).map(|_| ()).map_err(|e| format!("{e}"))); }
    }
    // The mitre of the unit's own fixture.
    for t in [0.02, 0.05, 0.1, 0.2] {
        let label = format!("mitre {t}");
        if !wants(&label) { continue; }
        let slab = finished("slab", sweep::test_support::brick::<f64>((-50.0, 50.0), (-50.0, 50.0), (-100.0, 0.0), tol()), tol());
        let under = moved(&slab, &rot(Vec3::unit_y(), -PI / 4.0));
        let a = op('-', &rod(1.0, -3.0, 3.0, How::Prism), &under).unwrap();
        let b = moved(&rod(1.0, 0.5, 3.0, How::Prism), &rot(Vec3::unit_y(), h));
        let body = op('+', &a, &b).unwrap();
        shell_of(&label, &body, t, &[], f64::NAN);
    }
}
