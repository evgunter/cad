//! Review draw: two round bodies, three booleans each, then shell, rim fillet and STEP round trip.
//! args: first count scale shift
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::f64::consts::PI;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult};
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn v(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.)); if v.norm() < 1. && v.norm() > 0.1 { return v.normalize(); } } }
}
#[derive(Clone, Copy, Debug)]
enum K { Rod(f64, f64), Frus(f64, f64, f64), Ball(f64), Ring(f64, f64), Box_(f64, f64, f64) }
impl K {
    fn draw(r: &mut R) -> K { match (r.u() * 10.) as u32 { 0..=3 => K::Rod(r.r(0.2, 0.7), r.r(0.8, 1.6)), 4..=6 => { let a = r.r(0.25, 0.8); K::Frus(a, a * r.r(0.2, 0.8), r.r(0.6, 1.3)) } 7 => K::Ball(r.r(0.4, 0.9)), 8 => { let a = r.r(0.6, 1.0); K::Ring(a, a * r.r(0.15, 0.5)) } _ => K::Box_(r.r(0.3, 0.9), r.r(0.3, 0.9), r.r(0.3, 0.9)) } }
    fn body(&self, s: f64) -> Body<f64> {
        let t = Tol::witness(); let p = |x: f64, y: f64| Point2::new(x * s, y * s);
        match *self {
            K::Rod(r, h) => prism_at(vec![(p(-r, 0.), 1.), (p(r, 0.), 1.)], -h * s, 2. * h * s, t),
            K::Frus(a, b, h) => revolved_about_y(vec![(p(0., -h), 0.), (p(a, -h), 0.), (p(b, h), 0.), (p(0., h), 0.)], sweep::Revolution::Full, t),
            K::Ball(r) => sweep::test_support::ball_poled_z(r * s, Vec3::new(0., 0., 0.), t),
            K::Ring(a, b) => revolved_about_y(vec![(p(a - b, 0.), 1.), (p(a + b, 0.), 1.)], sweep::Revolution::Full, t),
            K::Box_(x, y, z) => prism_at(vec![(p(-x, -y), 0.), (p(x, -y), 0.), (p(x, y), 0.), (p(-x, y), 0.)], -z * s, 2. * z * s, t),
        }
    }
    fn has(&self, q: Vec3<f64>) -> bool { match *self {
        K::Rod(r, h) => q.z.abs() < h && q.x * q.x + q.y * q.y < r * r,
        K::Frus(a, b, h) => q.y.abs() < h && { let w = a + (b - a) * (q.y + h) / (2. * h); q.x * q.x + q.z * q.z < w * w },
        K::Ball(r) => q.norm_squared() < r * r,
        K::Ring(a, b) => { let d = (q.x * q.x + q.z * q.z).sqrt() - a; d * d + q.y * q.y < b * b }
        K::Box_(x, y, z) => q.x.abs() < x && q.y.abs() < y && q.z.abs() < z } }
}
fn short(s: String) -> String { let s: String = s.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect(); let mut t = String::new(); for c in s.chars() { if !(c == '#' && t.ends_with('#')) { t.push(c) } } t.replace("#.#", "#").replace("-#", "#").chars().take(260).collect() }
fn vol(b: &AtRestBody<f64>) -> f64 { let t = Tol::witness(); topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)).map(|m| m.enclosure.volume).unwrap_or(f64::NAN) }
fn cnt(b: &AtRestBody<f64>) -> String { format!("{}v{}e{}f", b.vertices().count(), b.edges().count(), b.faces().count()) }
fn guard(f: impl FnOnce() -> String) -> String { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| format!("PANIC {}", short(e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()))) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let g = |i: usize| a[i].parse::<f64>().unwrap();
    let (first, count, s, shift) = (g(1) as u64, g(2) as u64, g(3), g(4)); let t = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    for id in first..first + count {
        let mut r = R(id.wrapping_mul(0x9876543) ^ 0x55AA);
        let (ka, kb) = (K::draw(&mut r), K::draw(&mut r));
        let (ax, an, mv) = (r.v(), r.r(0.2, 2.9), r.v() * r.r(0., 0.8));
        let (wx, wn, wm) = (r.v(), r.r(0.2, 2.9), r.v() * shift);
        let place = |b: Body<f64>, m: &Affine3<f64>| finished("x", topo::transform_rigid(&b, &geom_core::test_support::rigid(m, t)).unwrap(), t);
        let world = Affine3::translation(wm) * Affine3::rotation_about_axis(Point3::origin(), wx, wn);
        let rel = Affine3::translation(mv * s) * Affine3::rotation_about_axis(Point3::origin(), ax, an);
        let ops = std::panic::catch_unwind(|| (place(ka.body(s), &world), place(kb.body(s), &(world * rel))));
        let Ok((x, y)) = ops else { println!("{id} NOOPERAND {ka:?} {kb:?}"); continue };
        // volume oracle: Halton points in a's frame
        let inv = Affine3::rotation_about_axis(Point3::origin(), ax, -an);
        let (mut only, mut both, mut other) = (0u64, 0u64, 0u64); let n = 400_000u64; let w = 2.9;
        let h = |mut i: u64, b: u64| { let (mut f, mut o) = (1., 0.); while i > 0 { f /= b as f64; o += f * (i % b) as f64; i /= b } o };
        for i in 1..=n { let q = Vec3::new(h(i, 2) - 0.5, h(i, 3) - 0.5, h(i, 5) - 0.5) * (2. * w); let ia = ka.has(q);
            let l = inv.transform_point(Point3::origin() + (q - mv)) - Point3::origin(); let ib = kb.has(l);
            match (ia, ib) { (true, true) => both += 1, (true, false) => only += 1, (false, true) => other += 1, _ => {} } }
        let cell = (2. * w * s).powi(3) / n as f64;
        let want = [(only + both + other) as f64 * cell, both as f64 * cell, only as f64 * cell];
        for (k, op) in ["U", "I", "S", "r"].iter().enumerate() {
            let t0 = std::time::Instant::now();
            let mut out: Option<AtRestBody<f64>> = None;
            let said = guard(|| { let res = match *op { "U" => topo::union(&x, &y, t), "I" => topo::intersect(&x, &y, t), "S" => topo::subtract(&x, &y, t), _ => topo::union(&y, &x, t) };
                match res { Ok(BooleanResult::Body(b)) => { let v = vol(&b.body); let w = want[if k == 3 { 0 } else { k }]; let bad = if (v - w).abs() > 0.004 * (want[0]) { " BADVOL" } else { "" }; let o = format!("ok {} v{:.9e}{bad}", cnt(&b.body), v / (s * s * s)); out = Some(b.body); o } Ok(o) => short(format!("{o:?}")).chars().take(40).collect(), Err(e) => format!("ERR {}", short(format!("{e:?}"))) } });
            println!("{id} {op} {said} @{}", t0.elapsed().as_millis());
            if k == 3 { continue }
            let Some(b) = out else { continue };
            let v0 = vol(&b) / (s * s * s);
            if k < 2 { let t0 = std::time::Instant::now();
                let sh = guard(|| match topo::shell(&b, 0.02 * s, t, geom_core::WorkAllowance::ONE) { Ok(q) => format!("ok {} v{:.9e}", cnt(&q.body), vol(&q.body) / (s * s * s)), Err(e) => format!("ERR {}", short(format!("{e:?}"))) });
                println!("{id} {op}:shell {sh} @{}", t0.elapsed().as_millis()); }
            let t0 = std::time::Instant::now();
            let st = guard(|| { let text = match step_export::step_string(&b, &step_export::StepOptions::default(), t) { Ok(x) => x, Err(e) => return format!("NOEXP {}", short(format!("{e:?}"))) };
                match step_import::import_step(&text, &step_import::ImportOptions::default(), t) { Ok(step_import::StepImport::Solid { body, .. }) => { let v = vol(&body) / (s * s * s); format!("ok {} v{:.9e}{}", cnt(&body), v, if (v - v0).abs() > 1e-5 * v0.abs() { " BADVOL" } else { "" }) } Ok(_) => "other".into(), Err(e) => format!("ERR {}", short(format!("{e:?}"))) } });
            println!("{id} {op}:step {st} @{}", t0.elapsed().as_millis());
            if k != 1 { let t0 = std::time::Instant::now();
                // every edge a plane bounds and a curved wall, rounded
                let e: Vec<_> = b.edges().filter(|(_, e)| { let c = b.get_curve_geom(e.curve).unwrap(); c.certified().is_some_and(|c| matches!(c.carrier(), geom::Curve3::Circle(_))) }).map(|(k, _)| k).collect();
                let f = guard(|| match sweep::blend::fillet_edges(&b, &e, 0.01 * s, t) { Ok(q) => format!("ok {} v{:.9e}", cnt(&q.body), vol(&q.body) / (s * s * s)), Err(e) => format!("ERR {}", short(format!("{e:?}"))) });
                println!("{id} {op}:fillet {f} @{}", t0.elapsed().as_millis()); }
        }
    }
}
