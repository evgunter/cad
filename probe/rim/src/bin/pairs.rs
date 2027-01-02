#![allow(warnings, clippy::all)]
//! A rod whose end a second rod lies across, near its rim: one wall, two grooves on one edge. Moved, against the same cut afresh.
use core::f64::consts::PI; use geom::Surface; use geom_core::*;
use std::collections::BTreeMap; use std::panic::{AssertUnwindSafe, catch_unwind}; use std::sync::atomic::Ordering::Relaxed;
use sweep::test_support::{finished, prism_at}; use topo::offset_derive::{MODE, PROBE}; use topo::{AtRestBody, Body, BooleanResult, ChartMove};
type B = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn disc(r: f64, z: f64, h: f64) -> Body<f64> { prism_at(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)], z, h, tol()) }
fn sub(a: &B, b: &B) -> Option<B> { match topo::subtract(a, b, tol()) { Ok(BooleanResult::Body(c)) => Some(c.body), _ => None } }
fn vol(b: &B) -> (f64, f64) { let t = tol(); let e = topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)).unwrap().enclosure; (e.volume, e.volume_pad) }
fn valid(b: &B) -> bool { topo::validate_pseudomanifold(b, &topo::ContactRecords::default(), tol()).is_ok() }
#[derive(Clone, Debug)]
struct Pose { slant: f64, r: f64, deep: f64, u0: f64, turn: f64, mv: &'static str, d: f64 }
impl Pose {
    /// (end, wall, tool wall, other end)
    fn by(&self) -> [f64; 4] { let d = self.d; match self.mv { "all" | "shell" => [d; 4], "end" => [d, 0., 0., 0.], "wall" => [0., d, 0., 0.], _ => [0., 0., d, 0.] } }
    fn slab(&self, on: f64) -> RigidMotion<f64> { test_support::rigid(&(Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), self.slant) * Affine3::translation(Vec3::new(0., 0., on))), tol()) }
    fn drawn(&self, m: [f64; 4]) -> Option<B> {
        let t = tol(); let [e, w, c, o] = m;
        let rod = if self.slant == 0.0 { finished("rod", disc(1.0 + w, -1.5 - o, 1.5 + o + e), t) } else {
            let rod = finished("rod", disc(1.0 + w, -3.0 - o, 6.0), t);
            let big = prism_at([(-9., -9.), (9., -9.), (9., 9.), (-9., 9.)].map(|(x, y)| (Point2::new(x, y), 0.)).to_vec(), 0.0, 9.0, t);
            sub(&rod, &finished("cap", topo::transform_rigid(&big, &self.slab(e)).unwrap(), t))? };
        // The tool's axis lies `r - deep` over the end, turned by `turn` in it, `u0` from its middle.
        let tool = disc(self.r - c, -4.0 - c, 8.0 + 2.0 * c);
        let lie = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), self.slant) * Affine3::translation(Vec3::new(0., 0., self.r - self.deep))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), self.turn) * Affine3::translation(Vec3::new(self.u0, 0., 0.))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.9);
        let tool = finished("tool", topo::transform_rigid(&tool, &test_support::rigid(&lie, t)).unwrap(), t);
        sub(&rod, &tool)
    }
    /// Which face of the four it is.
    fn class(&self, s: &Surface<f64>) -> usize { let near = |a: f64, b: f64| (a - b).abs() < 1e-7; match s {
        Surface::Plane { frame, .. } => if near(frame.axis().z.abs(), 1.0) && frame.origin().z < -0.5 { 3 } else { 0 },
        Surface::Cylinder { frame, radius } => if near(radius.get(), 1.0) && near(frame.axis().z.abs(), 1.0) { 1 } else { 2 }, _ => 3 } }
}
fn go(p: &Pose, body: &B) -> Result<B, String> {
    let t = tol(); if p.mv == "shell" { return topo::shell(body, -p.d, t, WorkAllowance::ONE).map(|s| s.body).map_err(|e| format!("{e:?}")) }
    let by = p.by(); let mut ch: Vec<(_, ChartMove<f64>)> = vec![];
    for (k, f) in body.faces() { if let Some((_, c)) = ch.iter_mut().find(|(s, _)| *s == f.surface) { c.faces.push(k); continue }
        ch.push((f.surface, ChartMove { faces: vec![k], distance: f.sense.signed(by[p.class(body.face_surface(k).unwrap())]) })); }
    let mv: Vec<_> = ch.into_iter().map(|x| x.1).collect(); let mut o: Body<f64> = (**body).clone();
    topo::offset_surfaces_together(&mut o, &mv, Band::linear(t).unwrap(), t, WorkAllowance::ONE).map_err(|e| format!("{e:?}"))?;
    topo::finish(topo::Built::of(o), t).map_err(|e| format!("UNFINISHED {e:?}"))
}
fn word(e: &str) -> String { let at = |k: &str, n: usize| e.find(k).map(|j| e[j + k.len()..].chars().take(n).collect::<String>());
    if let Some(v) = at("verdict: ", 14) { let k: String = v.chars().take_while(|c| c.is_alphanumeric()).collect(); return format!("{k} {}", at("predicate: ", 46).or(at("what: ", 40)).unwrap_or_default()) }
    let e = e.split("error: ").last().unwrap(); format!("{} {}", e.chars().take_while(|c| c.is_alphanumeric()).collect::<String>(), at("predicate: ", 50).unwrap_or_default()) }
/// A second cut, across the grooves and the end.
fn again(b: &B) -> Option<f64> { let bar = finished("bar", prism_at([(-0.13, -3.), (0.17, -3.), (0.17, 3.), (-0.13, 3.)].map(|(x, y)| (Point2::new(x, y), 0.)).to_vec(), -0.4, 5.0, tol()), tol()); sub(b, &bar).map(|c| vol(&c).0) }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut tab: BTreeMap<String, usize> = BTreeMap::new(); let mut n = 0; let mut count = 0;
    for slant in [0.0, 0.5] { for r in [0.1] { for deep in [1e-4, 1e-3] { for turn in if slant == 0.0 { vec![0.0] } else { vec![0.0, 1.1] } {
        for gap in [0.1, 0.3, 1.0, 3.0] {
            // The tool's strip, and where it has to lie for the rim between its two grooves to be `gap` of one groove wide.
            let w = (2.0 * r * deep as f64).sqrt(); let (c, s) = (f64::cos(turn), f64::sin(turn));
            let half = ((c / f64::cos(slant)).powi(2) + s * s).sqrt(); // the rim's extent across the strip
            let ang = |u: f64| (u / half).clamp(-1., 1.).acos();
            let (mut lo, mut hi) = (half - w - 0.5, half - w); // u0, by halving
            for _ in 0..80 { let m = 0.5 * (lo + hi); let between = 2. * ang(m + w); let wide = ang(m - w) - ang(m + w); if between > gap * wide { lo = m } else { hi = m } }
            let u0 = lo; let wide = ang(u0 - w) - ang(u0 + w);
            let Ok(Some(body)) = catch_unwind(AssertUnwindSafe(|| Pose { slant, r, deep, u0, turn, mv: "all", d: 0. }.drawn([0.; 4]))) else { *tab.entry("not cut".into()).or_default() += 1; continue };
            for mv in ["all", "end", "wall", "tool", "shell"] { for k in [0.05, 0.15, 0.4, 1.0] { for sign in [1., -1.] {
                let d = sign * k * w; let part: usize = std::env::args().nth(1).map_or(0, |a| a.parse().unwrap()); count += 1; if count % 4 != part { continue } if mv == "shell" && d > 0. { continue }
                let p = Pose { slant, r, deep, u0, turn, mv, d }; n += 1;
                let mut res = vec![]; let mut asked = 0;
                for m in [100usize, 0] { MODE.store(m, Relaxed); PROBE[2].store(0, Relaxed); PROBE[3].store(0, Relaxed); res.push(catch_unwind(AssertUnwindSafe(|| go(&p, &body))).unwrap_or(Err("error: PANIC".into()))); asked = PROBE[2].load(Relaxed); }
                let fresh = catch_unwind(AssertUnwindSafe(|| p.drawn(p.by()))).ok().flatten();
                let st = |x: &Result<B, String>| match x { Err(e) => "refuse".to_string(), Ok(b) => { let mv = vol(b); let v = if p.mv == "shell" { vol(&body).0 - mv.0 } else { mv.0 }; let ok = valid(b);
                    match &fresh { None => format!("BUILT, no fresh cut{}", if ok { "" } else { " INVALID" }), Some(f) => { let w = vol(f); let right = (v - w.0).abs() < 1e-9 + mv.1 + w.1;
                        let two = if p.mv != "shell" && right { match (again(b), again(f)) { (Some(x), Some(y)) => if (x - y).abs() < 1e-7 { "" } else { " 2ND OTHER" }, (None, Some(_)) => " 2nd refuses", _ => "" } } else { "" };
                        let cells = |b: &B| (b.vertices().count(), b.edges().count(), b.faces().count());
                        format!("{}{}{two}", if right { "right" } else if p.mv != "shell" && cells(b) != cells(f) { "OTHER cells" } else { "OTHER" }, if ok { "" } else { " INVALID" }) } } } };
                let (a, b) = (st(&res[0]), st(&res[1])); let e = res[1].as_ref().err().map(|e| word(e)).unwrap_or_default();
                let cells = |b: &B| (b.vertices().count(), b.edges().count(), b.faces().count()); let f = match &fresh { None => "no fresh", Some(f) if p.mv == "shell" || cells(f) == cells(&body) => "fresh", _ => "fresh, other cells" };
                let key = format!("{}{} {a} -> {b}{}", if slant == 0. { "circle " } else { "ellipse" }, if asked > 0 { " asked" } else { "      " }, if b == "refuse" { format!(" ({f}) {e}{}", if PROBE[3].load(Relaxed) > 0 { " NOBOUND" } else { "" }) } else { String::new() });
                if b.contains("OTHER") || b.contains("INVALID") || e.contains("PANIC") || (a != "refuse" && a != b) || (std::env::var_os("ALL").is_some() && asked > 0) { println!("{key} | {p:?} gap {gap} width {wide:e} | new {:?} fresh {:?}", res[1].as_ref().ok().map(vol), fresh.as_ref().map(vol)); }
                *tab.entry(key).or_default() += 1; *tab.entry(format!("  by gap {gap}: {}", if asked == 0 { "not asked" } else if b.starts_with("right") { "right" } else if b == "refuse" { if fresh.is_some() { "refused, fresh" } else { "refused, no fresh" } } else { "OTHER" })).or_default() += 1;
            } } }
        } } } } }
    println!("--- {n} poses"); for (k, n) in tab { println!("{n:5} {k}"); }
}
