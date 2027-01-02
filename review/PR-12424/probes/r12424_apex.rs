//! Review draw: a frustum cut a little short of its apex, and a rod whose wall runs through that apex.
//! args: scale ; the frustum's top radius is swept, so its apex stands a little outside the faces' region.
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
    let a: Vec<String> = std::env::args().collect(); let s = a[1].parse::<f64>().unwrap(); let t = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    for (ti, (half, big, tilt)) in [(0.5f64, 0.3, 0.0), (0.5, 0.3, 0.35), (0.7, 0.45, 0.2), (0.35, 0.25, 0.6)].into_iter().enumerate() {
        for top in [3e-4, 1e-3, 1.5e-3, 2e-3, 3e-3, 5e-3, 1e-2, 2e-2] {
            // the frustum about y, its virtual apex at the origin, opening downward
            let (y1, y0) = (-top / half.tan(), -1.0);
            let p = |x: f64, y: f64| Point2::new(x * s, y * s);
            let fr = || revolved_about_y(vec![(p(0., y0), 0.), (p(-y0 * half.tan(), y0), 0.), (p(top, y1), 0.), (p(0., y1), 0.)], sweep::Revolution::Full, t);
            // the rod about z, moved so that its wall passes the origin, leaned by tilt
            let rod = || { let b = K::Rod(big, 1.5).body(s); let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), std::f64::consts::FRAC_PI_2 * 0.0 + 0.3) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), tilt) * Affine3::translation(Vec3::new(big * s, 0., 0.)); topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, t)).unwrap() };
            let ops = std::panic::catch_unwind(|| (finished("f", fr(), t), finished("r", rod(), t)));
            let Ok((x, y)) = ops else { println!("{ti} {top} NOOPERAND"); continue };
            for op in ["U", "I", "S"] {
                let said = guard(|| { let res = match op { "U" => topo::union(&x, &y, t), "I" => topo::intersect(&x, &y, t), _ => topo::subtract(&x, &y, t) };
                    match res { Ok(BooleanResult::Body(b)) => format!("ok {} v{:.9e}", cnt(&b.body), vol(&b.body) / (s * s * s)), Ok(o) => short(format!("{o:?}")).chars().take(40).collect(), Err(e) => format!("ERR {}", short(format!("{e:?}"))) } });
                println!("{ti} top {top} {op} {said}");
            }
        }
    }
}
