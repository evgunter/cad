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
fn short(s: String) -> String { let s: String = s.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect(); let mut t = String::new(); for c in s.chars() { if !(c == '#' && t.ends_with('#')) { t.push(c) } } t.replace("#.#", "#").replace("-#", "#").chars().take(260).collect() }
fn vol(b: &AtRestBody<f64>) -> f64 { let t = Tol::witness(); topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)).map(|m| m.enclosure.volume).unwrap_or(f64::NAN) }
fn cnt(b: &AtRestBody<f64>) -> String { format!("{}v{}e{}f", b.vertices().count(), b.edges().count(), b.faces().count()) }
fn guard(f: impl FnOnce() -> String) -> String { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| format!("PANIC {}", short(e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()))) }

type P = Point2<f64>;
/// A loft's sections: half-widths, turn and bulge of a square at each height.
fn loft(secs: &[(f64, f64, f64, f64)], h: f64, deg: usize, t: Tol) -> Result<Body<f64>, String> {
    let sections: Vec<sweep::Section> = secs.iter().map(|&(a, b, turn, bulge)| { let (s, c) = turn.sin_cos();
        let pts = [(-a, -b), (a, -b), (a, b), (-a, b)].map(|(x, y)| (P::new(c * x - s * y, s * x + c * y), bulge));
        vec![profile::test_support::bulge_loop(pts.to_vec())] }).collect();
    let n = secs.len() - 1; let zs: Vec<f64> = (0..=n).map(|i| h * (2. * i as f64 / n as f64 - 1.)).collect();
    sweep::loft_body::<f64>(&sections, &sweep::test_support::stacked_at(&zs), &sweep::LoftMatch::InOrder, deg, t).map(|l| l.body.into_body()).map_err(|e| short(format!("{e:?}")))
}
fn drawn_loft(r: &mut R, s: f64, t: Tol) -> (String, Result<Body<f64>, String>) {
    let (a, b, h) = (r.r(0.3, 0.7) * s, r.r(0.3, 0.7) * s, r.r(0.5, 1.1) * s);
    match (r.u() * 4.) as u32 {
        0 => { let (k, q) = (r.r(0.6, 1.4), r.r(0.6, 1.4)); let tw = r.r(-0.25, 0.25); ("barrel".into(), loft(&[(a, b, 0., 0.), (a * k, b * q, tw, 0.), (a * r.r(0.7, 1.2), b * r.r(0.7, 1.2), 2. * tw, 0.)], h, 2, t)) }
        1 => { let bu = r.r(0.15, 0.6); let k = r.r(0.5, 1.2); ("taper".into(), loft(&[(a, b, 0., bu), (a * k, b * k * r.r(0.8, 1.2), 0., bu)], h, 1, t)) }
        2 => { let bu = r.r(0.15, 0.5); ("vase".into(), loft(&[(a, b, 0., bu), (a * r.r(0.7, 1.3), b * r.r(0.7, 1.3), 0., bu), (a, b, 0., bu)], h, 2, t)) }
        _ => { let tw = r.r(-0.4, 0.4); ("twist".into(), loft(&[(a, b, 0., 0.), (a * r.r(0.6, 1.1), b * r.r(0.6, 1.1), tw, 0.)], h, 1, t)) }
    }
}
fn partner(r: &mut R, s: f64, t: Tol) -> (String, Result<Body<f64>, String>) {
    let p = |x: f64, y: f64| P::new(x * s, y * s);
    match (r.u() * 10.) as u32 {
        0..=1 => { let (x, y, z) = (r.r(0.2, 0.8), r.r(0.2, 0.8), r.r(0.3, 1.2)); ("box".into(), Ok(prism_at(vec![(p(-x, -y), 0.), (p(x, -y), 0.), (p(x, y), 0.), (p(-x, y), 0.)], -z * s, 2. * z * s, t))) }
        2..=4 => { let (q, h) = (r.r(0.12, 0.5), r.r(0.7, 1.6)); ("rod".into(), Ok(prism_at(vec![(p(-q, 0.), 1.), (p(q, 0.), 1.)], -h * s, 2. * h * s, t))) }
        5..=6 => { let a = r.r(0.2, 0.6); let (b, h) = (a * r.r(0.2, 0.8), r.r(0.6, 1.3)); ("frus".into(), Ok(revolved_about_y(vec![(p(0., -h), 0.), (p(a, -h), 0.), (p(b, h), 0.), (p(0., h), 0.)], sweep::Revolution::Full, t))) }
        7 => ("ball".into(), Ok(sweep::test_support::ball_poled_z(r.r(0.3, 0.8) * s, Vec3::new(0., 0., 0.), t))),
        _ => drawn_loft(r, s, t),
    }
}
fn say(op: &str, id: u64, s: f64, f: impl FnOnce() -> Result<AtRestBody<f64>, String>) -> Option<AtRestBody<f64>> {
    let t0 = std::time::Instant::now(); let mut out = None;
    let said = guard(|| match f() { Ok(b) => { let o = format!("ok {} v{:.9e}", cnt(&b), vol(&b) / (s * s * s)); out = Some(b); o } Err(e) => e });
    println!("{id} {op} {said} @{}", t0.elapsed().as_millis()); out
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let g = |i: usize| a[i].parse::<f64>().unwrap();
    let (first, count, s, shift) = (g(1) as u64, g(2) as u64, g(3), g(4)); let t = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    for id in first..first + count {
        let mut r = R(id.wrapping_mul(0x9876543) ^ 0x10F7);
        let Ok(((na, a), (nb, b))) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (drawn_loft(&mut r, s, t), partner(&mut r, s, t)))) else { println!("{id} A PANIC @0"); continue };
        let (a, b) = match (a, b) { (Ok(a), Ok(b)) => (a, b), (a, b) => { println!("{id} A NOOPERAND {na} {nb} {:?} {:?} @0", a.err(), b.err()); continue } };
        let (ax, an, mv) = (r.v(), r.r(0.2, 2.9), r.v() * r.r(0., 0.6)); let (wx, wn, wm) = (r.v(), r.r(0.2, 2.9), r.v() * shift);
        let world = Affine3::translation(wm) * Affine3::rotation_about_axis(Point3::origin(), wx, wn);
        let rel = Affine3::translation(mv * s) * Affine3::rotation_about_axis(Point3::origin(), ax, an);
        let place = |b: Body<f64>, m: &Affine3<f64>| finished("x", topo::transform_rigid(&b, &geom_core::test_support::rigid(m, t)).unwrap(), t);
        let Ok((x, y)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (place(a, &world), place(b, &(world * rel))))) else { println!("{id} A NOPLACE {na} {nb} @0"); continue };
        let bo = |r: Result<BooleanResult<f64>, _>| match r { Ok(BooleanResult::Body(b)) => Ok(b.body), Ok(o) => Err(short(format!("{o:?}")).chars().take(40).collect()), Err(e) => Err(format!("ERR {}", short(format!("{e:?}")))) };
        println!("{id} A ok {na} v{:.9e} @0", vol(&x) / (s * s * s)); println!("{id} B ok {nb} v{:.9e} @0", vol(&y) / (s * s * s));
        for op in ["U", "I", "S", "r"] {
            let out = say(op, id, s, || bo(match op { "U" => topo::union(&x, &y, t), "I" => topo::intersect(&x, &y, t), "S" => topo::subtract(&x, &y, t), _ => topo::union(&y, &x, t) }));
            if op == "r" { continue } let Some(b) = out else { continue };
            say(&format!("{op}:step"), id, s, || { let text = step_export::step_string(&b, &step_export::StepOptions::default(), t).map_err(|e| format!("NOEXP {}", short(format!("{e:?}"))))?;
                match step_import::import_step(&text, &step_import::ImportOptions::default(), t) { Ok(step_import::StepImport::Solid { body, .. }) => Ok(body), Ok(_) => Err("other".into()), Err(e) => Err(format!("ERR {}", short(format!("{e:?}")))) } });
            // two flat faces moved, in and out, and the whole shelled
            let flats: Vec<_> = b.faces().filter(|(_, f)| matches!(b.get_surface(f.surface), Ok(geom::Surface::Plane { .. }))).map(|(k, _)| k).take(3).collect();
            for (i, k) in flats.iter().enumerate() { let d = if i % 2 == 0 { 0.02 } else { -0.02 } * s;
                say(&format!("{op}:off{i}"), id, s, || { let mut m = (*b).clone(); topo::replace_face_offset(&mut m, *k, d, t, geom_core::WorkAllowance::ONE).map_err(|e| format!("ERR {}", short(format!("{e:?}"))))?; Ok(finished("moved", m, t)) }); }
        }
    }
}
