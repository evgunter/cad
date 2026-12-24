//! Reviewer's boolean comparison: `rvh sweep <seed0> <n> <what>`; one line a step.
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _};
use std::time::Instant;
use sweep::test_support::*;
use topo::{AtRestBody, BooleanOp};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn at(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    fn pick(&mut self, n: usize) -> usize { (self.next() * n as f64) as usize }
}

fn square(h: f64, turn: f64) -> sweep::Section {
    let (s, c) = turn.sin_cos();
    vec![ProfileLoop::polygon([(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point2::new(c * x - s * y, s * x + c * y)))]
}
fn round(r: f64) -> sweep::Section {
    let p = arc_polygon(2, r, Point2::new(0.0, 0.0));
    vec![profile::test_support::bulge_loop(p)]
}
fn loft(sections: &[sweep::Section], zs: &[f64], deg: usize, t: Tol) -> Result<AtRestBody<f64>, String> {
    let l = sweep::loft_body::<f64>(sections, &stacked_at(zs), deg, t).map_err(|e| format!("loft {e:?}"))?;
    Ok(finished("host", l.body.into_body(), t))
}
fn host(kind: &str, t: Tol) -> Result<AtRestBody<f64>, String> {
    let z5 = [0.0, 0.5, 1.0, 1.5, 2.0];
    match kind {
        "cyl" => Ok(finished("host", lofted_cylinder(2.0, t), t)),
        "prism" => Ok(finished("host", loft_prism(t), t)),
        "twist" => loft(&[square(1.0, 0.0), square(1.0, 0.25), square(1.0, 0.5)], &[0.0, 1.0, 2.0], 2, t),
        "cubic" => loft(&[square(1.0, 0.0), square(1.2, 0.05), square(0.9, 0.0), square(1.15, -0.05), square(1.0, 0.0)], &z5, 3, t),
        "quad5" => loft(&[square(1.0, 0.0), square(1.25, 0.0), square(1.0, 0.1), square(1.2, 0.1), square(1.0, 0.0)], &z5, 2, t),
        "crease" => loft(&[square(1.0, 0.0), square(1.3, 0.0), square(1.0, 0.0)], &[0.0, 1.0, 2.0], 1, t),
        "round" => loft(&[round(1.0), round(1.2), round(0.95), round(1.1), round(1.0)], &z5, 3, t),
        _ => unreachable!(),
    }
}
fn place(b: topo::Body<f64>, r: &mut Rng, at: [f64; 3], t: Tol) -> AtRestBody<f64> {
    let o = Point3::origin();
    let m = Affine3::translation(Vec3::new(at[0], at[1], at[2]))
        * Affine3::rotation_about_axis(o, Vec3::unit_z(), r.at(0.0, 6.28))
        * Affine3::rotation_about_axis(o, Vec3::unit_x(), r.at(0.0, 3.1))
        * Affine3::rotation_about_axis(o, Vec3::unit_z(), r.at(0.0, 6.28));
    let m = geom_core::test_support::rigid(&m, t);
    finished("partner", topo::transform_rigid(&b, &m).unwrap(), t)
}
fn partner(kind: usize, r: &mut Rng, t: Tol) -> (&'static str, AtRestBody<f64>) {
    let a = r.at(-0.45, 0.45);
    let at = [r.at(0.8, 1.15) * a.cos(), r.at(0.9, 1.1) * a.sin(), r.at(0.6, 1.4)];
    match kind {
        0 => { let b = ball_poled_z(r.at(0.25, 0.75), Vec3::new(0.0, 0.0, 0.0), t); ("ball", place(b, r, at, t)) }
        1 => { let b = cylinder_of_arcs_at(2, r.at(0.12, 0.4), Point2::new(0.0, 0.0), -2.5, 5.0, t); ("rod", place(b, r, at, t)) }
        2 => { let (x, y, z) = (r.at(0.2, 0.5), r.at(0.2, 0.5), r.at(0.3, 0.8)); let b = topo::test_support::brick::<f64>((-x, x), (-y, y), (-z, z), t); ("box", place(b, r, at, t)) }
        3 => { let p = |x, y| (Point2::new(x, y), 0.0); let (a0, a1) = (r.at(0.1, 0.25), r.at(0.3, 0.6));
               let b = revolved_about_y(vec![p(0.0, -1.5), p(a0, -1.5), p(a1, 1.5), p(0.0, 1.5)], sweep::Revolution::Full, t); ("cone", place(b, r, at, t)) }
        _ => { let b = revolved_about_y(arc_polygon(2, r.at(0.1, 0.2), Point2::new(r.at(0.45, 0.7), 0.0)), sweep::Revolution::Full, t); ("torus", place(b, r, at, t)) }
    }
}
fn go(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>, t: Tol) -> Result<topo::BooleanResult<f64>, String> {
    match op { BooleanOp::Union => topo::union(a, b, t), BooleanOp::Intersect => topo::intersect(a, b, t), BooleanOp::Subtract => topo::subtract(a, b, t) }
        .map_err(|e| format!("{e:?}").chars().take(400).collect())
}
fn say(id: &str, body: &AtRestBody<f64>, width: f64, t: Tol, t0: Instant) {
    let secs = t0.elapsed().as_secs_f64();
    let (f, e, v) = (body.faces().count(), body.edges().count(), body.vertices().count());
    match topo::mass_properties(body, t, topo::test_support::resolution(width)) {
        Ok(m) => println!("{id} | ok F{f} E{e} V{v} | {:.12e} {:.3e} {:.9e} {:.3e} {:?} | {secs:.2} {:.2}", m.enclosure.volume, m.enclosure.volume_pad, m.enclosure.surface_area, m.enclosure.area_pad, m.stop, t0.elapsed().as_secs_f64()),
        Err(x) => println!("{id} | ok F{f} E{e} V{v} | unmeasured {x:?} | {secs:.2} 0"),
    }
}
fn step(id: &str, op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>, width: f64, t: Tol) -> Option<AtRestBody<f64>> {
    let t0 = Instant::now();
    match go(op, a, b, t) {
        Err(e) => { println!("{id} | refused {e} | - | {:.2} 0", t0.elapsed().as_secs_f64()); None }
        Ok(r) => match r.body() {
            None => { println!("{id} | empty | - | {:.2} 0", t0.elapsed().as_secs_f64()); None }
            Some(b) => { say(id, &b.body, width, t, t0); Some(b.body.clone()) }
        },
    }
}
fn guarded(id: String, f: impl FnOnce()) {
    if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        let s = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        println!("{id} | PANIC {} | - | 0 0", s.replace('\n', " ").chars().take(300).collect::<String>());
    }
}
const OPS: [BooleanOp; 3] = [BooleanOp::Subtract, BooleanOp::Union, BooleanOp::Intersect];
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Tol::witness();
    eprintln!("eps {:e}", t.eps());
    std::panic::set_hook(Box::new(|_| {}));
    let width = 1e-6f64.max(16.0 * t.eps());
    match a[1].as_str() {
        "eps" => println!("eps in force {:e} from {}", t.eps(), geom_core::Tolerance::eps_source()),
        "sweep" => {
            let (s0, n): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
            let hosts = ["cyl", "prism", "twist", "cubic", "quad5", "crease", "round"];
            for s in s0..s0 + n {
                let mut r = Rng(s.wrapping_mul(7919));
                let hk = hosts[(s % 7) as usize];
                let h = match host(hk, t) { Ok(h) => h, Err(e) => { println!("{s}.{hk} | host {e} | - | 0 0"); continue } };
                let (k1, k2) = (r.pick(5), r.pick(5));
                let (n1, p1) = partner(k1, &mut r, t);
                let (n2, p2) = partner(k2, &mut r, t);
                for op in OPS {
                    let id = format!("{s}.{hk}.{op:?}.{n1}");
                    guarded(id.clone(), || {
                        if let Some(b) = step(&id, op, &h, &p1, width, t) {
                            let op2 = OPS[(s as usize / 7) % 3];
                            step(&format!("{id}>{op2:?}.{n2}"), op2, &b, &p2, width, t);
                        }
                    });
                }
            }
        }
        "shell" => {
            let s: u64 = a[2].parse().unwrap();
            let mut r = Rng(s.wrapping_mul(104729));
            let hk = ["cyl", "prism", "round", "quad5"][(s % 4) as usize];
            let h = host(hk, t).unwrap();
            let k = r.pick(5);
            let (n1, p1) = partner(k, &mut r, t);
            let id = format!("sh{s}.{hk}.{n1}");
            guarded(id.clone(), || {
                if let Some(b) = step(&id, BooleanOp::Subtract, &h, &p1, width, t) {
                    let t0 = Instant::now();
                    match topo::shell(&b, 0.03, t, geom_core::WorkAllowance::ONE) {
                        Ok(x) => say(&format!("{id}>shell"), &x.body, 1e-4, t, t0),
                        Err(e) => println!("{id}>shell | refused {} | - | {:.2} 0", format!("{e:?}").chars().take(300).collect::<String>(), t0.elapsed().as_secs_f64()),
                    }
                }
            });
        }
        // One wall pose for callgrind.
        "one" => {
            let h = finished("host", lofted_cylinder(2.0, t), t);
            let b = finished("ball", ball_poled_z(1.5, Vec3::new(0.0, 0.0, 2.0), t), t);
            let r = topo::subtract(&h, &b, t).unwrap();
            println!("{}", r.body().unwrap().body.edges().count());
        }
        "none" => {
            let h = finished("host", lofted_cylinder(2.0, t), t);
            let b = finished("ball", ball_poled_z(1.5, Vec3::new(0.0, 0.0, 2.0), t), t);
            println!("{}", h.edges().count() + b.edges().count());
        }
        _ => unreachable!(),
    }
}
