//! Review probe for PR 12102: random drilled rods, blind holes and tees,
//! shelled natively and after a STEP round trip, against closed volumes and
//! an analytic oracle of the corners' order. Not for merge.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, unused)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::f64::consts::PI;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::{arc_polygon, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanResult};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { Through, Blind, Tee, Two }

/// Lengths in mm, angles in rad but `deg`.
#[derive(Clone, Copy, Debug)]
struct Pose { kind: Kind, deg: f64, r: f64, off: f64, nh: usize, nr: usize, sh: f64, sr: f64, t: f64, scale: f64, tilt: (f64, f64) }

const R: f64 = 10.0;

fn moved(b: &AtRestBody<f64>, m: &Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let m = geom_core::test_support::rigid(m, tol);
    finished("placed", topo::transform_rigid(b, &m).unwrap(), tol)
}
fn rod(r: f64, (z0, z1): (f64, f64), n: usize, spin: f64, tol: Tol) -> AtRestBody<f64> {
    let about = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
    if n == 1 {
        let sq = [(0.0, z0), (r, z0), (r, z1), (0.0, z1)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let b = finished("rod1", revolved_about_y(sq, sweep::Revolution::Full, tol), tol);
        return moved(&b, &(about(Vec3::unit_z(), spin) * about(Vec3::unit_x(), PI / 2.0)), tol);
    }
    let b = finished("rod", prism_at(arc_polygon(n, r, Point2::new(0.0, 0.0)), z0, z1 - z0, tol), tol);
    moved(&b, &about(Vec3::unit_z(), spin), tol)
}
impl Pose {
    fn a(&self) -> f64 { self.deg.to_radians() }
    /// The hole's radius with the walls inset by `t`: a tee's branch shrinks.
    fn r_at(&self, t: f64) -> f64 { if self.kind == Kind::Tee { self.r - t } else { self.r + t } }
    fn half(&self) -> f64 { (R * self.a().cos() + self.r + self.t) / self.a().sin() + 6.0 + self.t + if self.kind == Kind::Two { self.shift() } else { 0.0 } }
    fn reach(&self) -> f64 { (R + (self.r + self.t) * self.a().cos()) / self.a().sin() + 6.0 + self.t }
    /// How far each of two parallel holes stands from the middle, along the run.
    fn shift(&self) -> f64 { (self.r + self.t) / self.a().sin() + 1.0 }
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let k = self.scale * 1e-3;
        let about = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
        let place = |z: f64| Affine3::translation(Vec3::new(0.0, self.off * k, z * k)) * about(Vec3::unit_y(), self.a());
        let run = rod(R * k, (-self.half() * k, self.half() * k), self.nr, self.sr, tol);
        let l = self.reach() * k;
        let from = if matches!(self.kind, Kind::Through | Kind::Two) { -l } else { 0.0 };
        let tool = rod(self.r * k, (from, l), self.nh, self.sh, tol);
        let op = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
            let got = if self.kind == Kind::Tee { topo::union(a, b, tol) } else { topo::subtract(a, b, tol) };
            match got { Ok(BooleanResult::Body(c)) => c.body, o => panic!("bool: {}", cut(&format!("{o:?}"), 100)) }
        };
        let b = if self.kind == Kind::Two {
            let one = op(&run, &moved(&tool, &place(self.shift()), tol));
            op(&one, &moved(&tool, &place(-self.shift()), tol))
        } else { op(&run, &moved(&tool, &place(0.0), tol)) };
        if self.tilt == (0.0, 0.0) { b } else {
            moved(&b, &(about(Vec3::unit_x(), self.tilt.0) * about(Vec3::unit_z(), self.tilt.1)), tol)
        }
    }
    /// Closed volume in mm^3 of the body with every wall inset by `t`.
    fn volume(&self, t: f64) -> f64 {
        let (big, r) = (R - t, self.r_at(t));
        let n = 6000;
        let s: f64 = (0..n).map(|i| {
            let th = (i as f64 + 0.5) * PI / n as f64;
            let y = self.off + r * th.cos();
            2.0 * (r * th.sin()).powi(2) * (big * big - y * y).max(0.0).sqrt() * PI / n as f64
        }).sum::<f64>() / self.a().sin(); // half of the crossing: from the axis' plane out one side
        let run = PI * big * big * 2.0 * (self.half() - t);
        let disc = PI * r * r;
        match self.kind {
            Kind::Through => run - 2.0 * s,
            Kind::Two => run - 4.0 * s,
            Kind::Blind => run - (s + disc * t), // the floor, at the axis, sinks by t
            Kind::Tee => run + disc * (self.reach() - t) - s,
        }
    }
    /// Each loop's corners by the hole's azimuth, in order, walls inset by `t`.
    fn order(&self, t: f64) -> Option<[Vec<(f64, i32)>; 2]> {
        let (big, r) = (R - t, self.r_at(t));
        if r <= 0.0 || self.off.abs() + r >= big { return None; }
        let two = std::f64::consts::TAU;
        Some([1.0, -1.0].map(|side| {
            let mut v: Vec<(f64, i32)> = (0..self.nh).map(|i| ((self.sh + two * i as f64 / self.nh as f64).rem_euclid(two), i as i32)).collect();
            for j in 0..self.nr {
                let phi = self.sr + two * j as f64 / self.nr as f64;
                if phi.cos() * side <= 0.0 { continue; }
                let s = (big * phi.sin() - self.off) / r;
                if s.abs() >= 1.0 { continue; }
                let th = s.asin();
                v.push((th.rem_euclid(two), 100 + 2 * j as i32));
                v.push(((PI - th).rem_euclid(two), 101 + 2 * j as i32));
            }
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v
        }))
    }
    /// What the closed forms say: `keep` with the least gap, or why no such shell exists.
    fn oracle(&self) -> (String, usize) {
        let (Some(was), Some(is)) = (self.order(0.0), self.order(self.t)) else { return ("merge".into(), 0) };
        let mut gap = f64::MAX;
        let sides = if matches!(self.kind, Kind::Tee | Kind::Blind) { 1 } else { 2 };
        let mut most = 0;
        for k in 0..sides {
            for l in [&was[k], &is[k]] {
                for i in 0..l.len() { if l.len() > 1 {
                    let d = (l[(i + 1) % l.len()].0 - l[i].0).rem_euclid(std::f64::consts::TAU);
                    gap = gap.min(d);
                } }
            }
            most = most.max(was[k].len());
            let ids = |l: &Vec<(f64, i32)>| { let mut v: Vec<i32> = l.iter().map(|x| x.1).collect(); let at = v.iter().position(|&x| x == 0).unwrap(); v.rotate_left(at); v };
            let (a, b) = (ids(&was[k]), ids(&is[k]));
            if a.len() != b.len() || { let (mut a, mut b) = (a.clone(), b.clone()); a.sort(); b.sort(); a != b } { return ("leaves".into(), most) }
            if a != b { return ("pass".into(), most) }
        }
        (format!("keep{:.3}", gap.min(9.0)), most)
    }
}
fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect::<String>().replace('\n', " ") }
fn name(e: &str) -> String {
    let words = ["MovedCornersPass", "MovedEdgeOffRegion", "VertexDisagreement", "NoBranch", "BranchesPart", "Tangent", "MovedEdgesMeet", "MovedEdgeMeetsItself", "MovedEdgesUnread", "Escalated", "ReanchorInconclusive", "CavityCrosses", "ReanchorCollapse"];
    for w in words { if e.contains(w) { return if w == "MovedCornersPass" { format!("{w}{}", if e.contains("cause: Seam") { ":Seam" } else { ":other" }) } else if w == "Escalated" { cut(e, 260) } else { w.into() } } }
    cut(e, 160)
}
fn shelled(p: &Pose, b: &AtRestBody<f64>, tol: Tol) -> String {
    let t = p.t * p.scale * 1e-3;
    let out = match topo::shell(b, t, tol, geom_core::WorkAllowance::ONE) { Ok(o) => o.body, Err(e) => {
        if std::env::var("RAW").is_ok() {
            println!("RAW {e:?}\nRAW {e}");
            if let topo::ShellError::Face { error, .. } = &e { if let topo::ReplaceFaceError::MovedCornersPass { edge, .. } = **error {
                let c = b.stored_curve(edge).unwrap();
                let (t0, t1) = c.params();
                println!("RAW edge {:?}", cut(&format!("{:?}", c.carrier()), 60));
                for i in 0..=8 { println!("RAW   {:?}", c.carrier().eval(t0 + (t1 - t0) * i as f64 / 8.0)); }
            } }
        }
        return format!("REFUSED {}", name(&format!("{e:?}")));
    } };
    if let Err(e) = topo::validate_geometric(&out, tol) { return format!("INVALID {}", cut(&format!("{e:?}"), 160)); }
    let m = match out.measure(topo::test_support::pinned_resolution::<f64>(tol)) { Ok(m) => m.enclosure, Err(e) => return format!("UNMEASURED {}", cut(&format!("{e:?}"), 100)) };
    let k = (p.scale * 1e-3).powi(3);
    let want = (p.volume(0.0) - p.volume(p.t)) * k;
    let rel = (m.volume - want) / want;
    let room = 1e-7 + m.volume_pad / want + 6e-3 * p.scale * p.scale * tol.eps() / want;
    if rel.abs() <= room { format!("OK {rel:.1e}") } else { format!("WRONGVOL {rel:.3e} got {} want {want} pad {}", m.volume, m.volume_pad) }
}
fn quiet<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|e| {
        let s = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        format!("PANIC {}", cut(&s, 200))
    })
}
fn run(p: Pose, step: bool) -> String {
    let tol = Tol::witness();
    let (orc, corners) = p.oracle();
    let start = std::time::Instant::now();
    let head = format!("{:?} deg={:.3} r={:.4} off={:.4} n=({},{}) sh={:.4} sr={:.4} t={:.4} s={} tilt=({:.2},{:.2}) c{corners} {orc}", p.kind, p.deg, p.r, p.off, p.nh, p.nr, p.sh, p.sr, p.t, p.scale, p.tilt.0, p.tilt.1);
    let b = match quiet(|| p.body(tol)) { Ok(b) => b, Err(e) => return format!("{head} | NOBODY {e}") };
    let native = quiet(|| shelled(&p, &b, tol)).unwrap_or_else(|e| e);
    let mut line = format!("{head} | {native}");
    if step {
        let back = quiet(|| {
            let text = match step_string(&b, &StepOptions::default(), tol) { Ok(t) => t, Err(e) => return format!("NOEXPORT {}", cut(&format!("{e:?}"), 100)) };
            match import_step(&text, &step_import::ImportOptions::default(), tol) {
                Ok(StepImport::Solid { body, .. }) => shelled(&p, &body, tol),
                Ok(_) => "NOTSOLID".into(),
                Err(e) => format!("NOIMPORT {}", cut(&e.render(), 160)),
            }
        }).unwrap_or_else(|e| e);
        line += &format!(" | step {back}");
    }
    line + &format!(" | {:.0}s", start.elapsed().as_secs_f64())
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn i(&mut self, a: usize, b: usize) -> usize { a + (self.u() * (b - a + 1) as f64) as usize }
}
fn pose(seed: u64, k: u64, fam: &str) -> Pose {
    let mut g = Rng(seed.wrapping_mul(1_000_003).wrapping_add(k).wrapping_mul(0xD1B54A32D192ED03));
    for _ in 0..10_000 {
        let kind = match fam { "through" | "wide" | "tip" | "near" => Kind::Through, "blind" => Kind::Blind, "tee" => Kind::Tee, "two" => Kind::Two,
            _ => [Kind::Through, Kind::Blind, Kind::Tee, Kind::Two][g.i(0, 3)] };
        let deg = if fam == "wide" { g.r(20.0, 80.0) } else { g.r(10.0, 60.0) };
        let t = if g.u() < 0.3 { g.r(0.1, 0.5) } else { g.r(0.5, 3.0) };
        let r = match (kind, fam) { (Kind::Tee, _) => t + g.r(0.4, 6.0), (_, "wide") => g.r(4.0, 9.0), _ => g.r(0.5, 4.0) };
        let off = if g.u() < 0.35 { 0.0 } else { g.r(-7.0, 7.0) };
        let (nh, nr) = (g.i(1, 4), g.i(1, 4));
        let mut p = Pose { kind, deg, r, off, nh, nr, sh: g.r(0.0, 2.0 * PI), sr: g.r(0.0, 2.0 * PI), t, scale: 1.0, tilt: (0.0, 0.0) };
        // A seam of the hole close by the tip.
        if fam == "tip" { p.sh = [0.0, PI][g.i(0, 1)] + g.r(-0.12, 0.12); p.off = g.r(-1.0, 1.0) * p.r; p.sr = g.r(-0.05, 0.05); }
        if g.u() < 0.3 { p.tilt = (g.r(0.0, 3.0), g.r(0.0, 3.0)); }
        let room = R - t - p.off.abs() - p.r_at(t).max(p.r);
        if room < 0.05 { continue; }
        if fam == "near" && room > 0.6 { continue; }
        if fam == "wide" && room > 1.5 { continue; }
        let (o, c) = p.oracle();
        let gap = o.strip_prefix("keep").map(|g| g.parse::<f64>().unwrap());
        // Mostly bodies that exist; near passes are kept as they fall.
        if gap.is_some_and(|g| g > 0.004) || (o == "pass" && g.u() < 0.25) { return p; }
    }
    panic!("no pose")
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let f = |i: usize| a[i].parse::<f64>().unwrap();
    if a[1] == "one" {
        // one KIND deg r off nh nr sh sr t scale tiltx tiltz [step]
        let kind = match a[2].as_str() { "through" => Kind::Through, "blind" => Kind::Blind, "tee" => Kind::Tee, _ => Kind::Two };
        let p = Pose { kind, deg: f(3), r: f(4), off: f(5), nh: f(6) as usize, nr: f(7) as usize, sh: f(8), sr: f(9), t: f(10), scale: f(11), tilt: (f(12), f(13)) };
        println!("{}", run(p, a.len() > 14));
        return;
    }
    // fuzz FAMILY seed from to scale threads step|native
    let (fam, seed, from, to, scale, threads, step) = (a[2].clone(), f(3) as u64, f(4) as u64, f(5) as u64, f(6), f(7) as usize, a[8] == "step");
    let next = AtomicU64::new(from);
    std::thread::scope(|s| for _ in 0..threads {
        std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
            let k = next.fetch_add(1, Ordering::Relaxed);
            if k >= to { break; }
            let p = Pose { scale, ..pose(seed, k, &fam) };
            let line = run(p, step);
            let mut o = std::io::stdout().lock();
            writeln!(o, "{fam}#{seed}.{k} {line}").unwrap(); o.flush().unwrap();
        }).unwrap();
    });
}
