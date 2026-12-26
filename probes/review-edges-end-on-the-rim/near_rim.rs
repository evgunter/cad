//! Review probe of PR 11685: two bodies about one axis that touch along a rim of
//! radius `R`, one or both cut so that an edge ends `k` eps off the other's wall beside
//! the rim. Six operations a pose against the parts' own volumes, and the union cut again.
//!
//! `near_rim <seed> <count>`; `CUT=`, `LOW=`, `UP=`, `K=` pin a draw, `LOUD=1`, `JOBS`, `SECS`.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use sweep::Revolution;
use sweep::test_support::{extruded, revolved_about_y};
use topo::{AtRestBody, BooleanResult};
type B = AtRestBody<f64>;
type P = (Point2<f64>, f64);
fn t() -> Tol { Tol::witness() }
fn p(x: f64, y: f64, b: f64) -> P { (Point2::new(x, y), b) }
fn fin(b: topo::Body<f64>) -> B { topo::test_support::finished("part", b, t()) }
fn vol(b: &B) -> f64 { topo::test_support::pinned_volume("v", b, t()).volume }
fn mv(b: &B, ax: Vec3<f64>, a: f64, d: Vec3<f64>) -> B {
    let m = Affine3::rotation_about_axis(Point3::origin(), ax, a);
    let b = fin(topo::transform_rigid(b, &geom_core::test_support::rigid(&m, t())).unwrap());
    if d.norm() == 0. { return b; }
    fin(topo::transform_rigid(&b, &geom_core::RigidMotion::translation(d).unwrap()).unwrap())
}
fn turn(b: &B, a: f64) -> B { if a == 0. { b.clone() } else { mv(b, Vec3::unit_y(), a, Vec3::new(0., 0., 0.)) } }
fn rev(v: Vec<P>, r: Revolution<f64>) -> B { fin(revolved_about_y(v, r, t())) }
fn across(v: Vec<P>, half: f64) -> B {
    let foot = geom_core::RigidMotion::translation(Vec3::new(0., 0., -half)).unwrap();
    fin(extruded(profile::SketchPlane::from_frame(foot), vec![profile::test_support::bulge_loop(v)], 2. * half, t()))
}
fn name(e: &topo::BooleanError) -> String {
    let s = format!("{e:?}");
    if std::env::var("LOUD").is_ok() { return s; }
    let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    if ["Join", "Escalated", "ClassificationInvariant"].contains(&head.as_str()) { s.chars().take(90).collect::<String>().replace('\n', " ") } else { head }
}
fn less(a: &B, c: &B) -> B {
    match topo::subtract(a, c, t()) { Ok(BooleanResult::Body(b)) => b.body, Err(e) => panic!("SETUP {}", name(&e)), _ => panic!("SETUP empty") }
}
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn pick<X: Copy>(&mut self, of: &[X]) -> X { of[((self.f() * of.len() as f64) as usize).min(of.len() - 1)] }
}
fn pinned(key: &str, drawn: &'static str) -> String { std::env::var(key).unwrap_or(drawn.into()) }
struct Pose { what: String, a: B, b: B, slack: f64, again: B }
/// `v` with its heights and its turning sense mirrored, for a cut under the rim.
fn flip(v: Vec<P>, s: f64) -> Vec<P> { if s > 0. { v } else { v.into_iter().map(|(q, b)| (Point2::new(q.x, -q.y), -b)).collect() } }
fn cut(b: &B, kind: &str, s: f64, side: f64, r: f64, g: &mut Rng) -> (B, String) {
    let m = g.pick(&[0.5, 0.05, 1.5]);
    match kind {
        "wedge" => (less(b, &across(flip(vec![p(0.6 * r, s + 0.4 * m * r, 0.), p(1.6 * r, s - 0.6 * m * r, 0.), p(1.6 * r, 3. * r, 0.), p(0.6 * r, 3. * r, 0.)], side), 3. * r)), format!("m{m}")),
        "lean" => { let x = |y: f64| r + m * (s - y); (less(b, &across(flip(vec![p(x(-r), -r, 0.), p(6. * r, -r, 0.), p(6. * r, 0.6 * r, 0.), p(x(0.6 * r), 0.6 * r, 0.)], side), 3. * r)), format!("m{m}")) }
        "notch" => { let by = g.pick(&[0.5, 1.3, 3.5]); (less(b, &turn(&rev(vec![p(0., side * s, 0.), p(3. * r, side * s, 0.), p(3. * r, side * 3. * r, 0.), p(0., side * 3. * r, 0.)], Revolution::Partial(by)), g.pick(&[0., 0.3]))), format!("by{by}")) }
        "drill" => { let q = g.pick(&[0.2, 0.05]) * r; let y = side * (s + q); (less(b, &across(vec![p(r - q, y, 1.), p(r + q, y, 1.)], 3. * r)), format!("q{q}")) }
        "graze" => {
            let (m, z) = (g.pick(&[0.02, 0.3, 2.]), g.pick(&[0., 0.5, 0.99, 0.9999]) * r);
            let y = |x: f64| m * (x - z);
            let c = across(flip(vec![p(-3. * r, y(-3. * r), 0.), p(3. * r, y(3. * r), 0.), p(3. * r, y(3. * r) + 4. * r, 0.), p(-3. * r, y(3. * r) + 4. * r, 0.)], side), 3. * r);
            (less(b, &turn(&c, PI / 2.)), format!("m{m}z{z:.4}"))
        }
        "chop" => { let z = g.pick(&[0., 0.5, 0.99, 0.9999]) * r; (less(b, &across(vec![p(z, -4. * r, 0.), p(4. * r, -4. * r, 0.), p(4. * r, 4. * r, 0.), p(z, 4. * r, 0.)], 3. * r)), format!("z{z:.4}")) }
        _ => (b.clone(), String::new()),
    }
}
fn pose(seed: u64) -> Pose {
    let mut g = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0xD6E8_FEB8_6659_FD93) | 1);
    for _ in 0..5 { g.f(); }
    let e = t().eps();
    let r: f64 = g.pick(&[0.3, 1., 1., 7.]);
    let low = pinned("LOW", g.pick(&["cyl", "cyl", "cone", "barrel", "waist", "sphere"]));
    let up = if low == "cone" { "ball".into() } else { pinned("UP", g.pick(&["ball", "ball", "shoulder", "bell"])) };
    let lean = if low == "cone" { g.pick(&[0.3, -0.3, 1.5]) } else { 0. };
    let kl = match low.as_str() { "barrel" => 2.5, "waist" => -2., "sphere" => 1., _ => 0. } / r;
    let big = r * 1f64.hypot(lean);
    let ku = match up.as_str() { "ball" => r / big, "shoulder" => 2.5, _ => -2. } / r;
    let q = (ku - kl).abs();
    if q * r < 1e-6 { panic!("SETUP one carrier"); }
    let k: f64 = std::env::var("K").ok().and_then(|s| s.parse().ok()).unwrap_or(g.pick(&[0.1, 0.5, 0.9, 1.5, 3., 9., 20.]));
    let s = (2. * k * e / q).sqrt() / 1f64.hypot(lean);
    let d = e * g.pick(&[0., 0., 0., 0.5, -0.5, 0.9, -0.9]);
    let lift = if g.f() < 0.3 { e * g.pick(&[0.5, -0.5, 0.9, -0.9]) } else { 0. };
    let arc = (PI / 8.).tan();
    let quarter = |turn: f64| (turn / 4.).tan();
    // The upper body: from the rim up.
    let part = g.pick(&[0., 0., 2.]);
    let sweep = if part == 0. { Revolution::Full } else { Revolution::Partial(part) };
    let rr = r + d;
    let mut b = match up.as_str() {
        "ball" => { let cy = -r * lean; let rad = rr.hypot(cy); let a0 = (-cy / rad).asin(); let h = cy + rad; vec![p(0., 0., 0.), p(rr, 0., quarter(PI / 2. - a0)), p(0., h, 0.)] }
        "shoulder" => vec![p(0., 0., 0.), p(rr, 0., arc), p(rr - 0.4 * r, 0.4 * r, 0.), p(0., 0.4 * r, 0.)],
        _ => vec![p(0., 0., 0.), p(rr, 0., -arc), p(rr + 0.5 * r, 0.5 * r, 0.), p(0., 0.5 * r, 0.)],
    };
    if lift != 0. { for v in &mut b { v.0.y += lift; } }
    let l = g.pick(&[0.5, 2.]) * r;
    let a = match low.as_str() {
        "barrel" => vec![p(0., -0.4 * r, 0.), p(0.6 * r, -0.4 * r, arc), p(r, 0., 0.), p(0., 0., 0.)],
        "waist" => vec![p(0., -0.5 * r, 0.), p(1.5 * r, -0.5 * r, -arc), p(r, 0., 0.), p(0., 0., 0.)],
        "sphere" => vec![p(0., -r, arc), p(r, 0., 0.), p(0., 0., 0.)],
        "cone" => { let l = 0.5 * r; vec![p(0., -l, 0.), p(r + lean * l, -l, 0.), p(r, 0., 0.), p(0., 0., 0.)] }
        _ => vec![p(0., -l, 0.), p(r, -l, 0.), p(r, 0., 0.), p(0., 0., 0.)],
    };
    let (mut a, mut b) = (rev(a, Revolution::Full), rev(b, sweep));
    let kinds: &[&'static str] = &["wedge", "lean", "notch", "drill", "graze", "chop"];
    let which = g.pick(&["low", "up", "both"]);
    let (mut ca, mut cb) = (String::new(), String::new());
    if which != "low" { let c = pinned("CUT", if up == "ball" { g.pick(kinds) } else { "notch" }); let (x, w) = cut(&b, &c, s, 1., r, &mut g); b = x; cb = c + &w; }
    if which != "up" { let c = pinned("CUT", if low != "barrel" && low != "waist" { g.pick(kinds) } else { "notch" }); let (x, w) = cut(&a, &c, s, -1., r, &mut g); a = x; ca = c + &w; }
    let by = g.pick(&[0., 0.7, PI, 2.2, 0.01]);
    b = turn(&b, by);
    let c = 0.7 * r;
    let mut again = across(vec![p(c, -0.21 * r, 0.), p(4. * r, -0.21 * r, 0.), p(4. * r, 0.13 * r, 0.), p(c, 0.13 * r, 0.)], 3.3 * r);
    let tilt = g.f() < 0.5;
    if tilt {
        let (ax, an) = (Vec3::new(g.f() - 0.5, g.f() - 0.5, g.f() - 0.5).normalize(), 6. * g.f());
        let to = Vec3::new(4. * g.f() - 2., 4. * g.f() - 2., 4. * g.f() - 2.);
        a = mv(&a, ax, an, to); b = mv(&b, ax, an, to); again = mv(&again, ax, an, to);
    }
    Pose { what: format!("near {seed} R{r} {low}{lean}/{up}{part} k{k} s{s:.1e} d{:.1} l{:.1} A[{ca}] B[{cb}] by{by:.2} {}", d / e, lift / e, if tilt { "tilted" } else { "" }), a, b, slack: (60. * e + 2e-9) * r * r * r.max(1.), again }
}
type Op = fn(&B, &B, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
fn ops(q: &Pose) -> String {
    let (a, b) = (&q.a, &q.b);
    let (va, vb) = (vol(a), vol(b));
    let say = |r: &Result<BooleanResult<f64>, topo::BooleanError>, want: f64| match r {
        Ok(BooleanResult::Empty) => if want < q.slack { "ok".into() } else { format!("WRONG empty want {want:.6}") },
        Ok(BooleanResult::Body(bb)) => {
            let ok3 = topo::validate_geometric(&bb.body, t()).is_ok();
            let ok3p = topo::validate_pseudomanifold(&bb.body, bb.contacts(), t()).is_ok();
            if !ok3p && std::env::var("LOUD").is_ok() { println!("T3p {:?}", topo::validate_pseudomanifold(&bb.body, bb.contacts(), t())); }
            let v = vol(&bb.body);
            format!("{}{}{}", if (v - want).abs() < q.slack { "ok".into() } else { format!("WRONG {v:.9} want {want:.9}") }, if ok3 { "" } else { " WRONG-T3" }, if ok3p { "" } else { " WRONG-T3p" })
        }
        Err(e) => format!("R:{}", name(e)),
    };
    let bad = |b: &B| match topo::validate_pseudomanifold(b, &topo::ContactRecords::default(), t()) { Ok(_) => "", Err(e) => { if std::env::var("LOUD").is_ok() { println!("OPERAND {e:?}"); } "!" } };
    let sick = format!("{}{}", bad(a), bad(b));
    let mut doors: Vec<String> = topo::boolean::rim_door(a, b, t()).into_iter().filter(|(_, d)| format!("{d:?}") != "NotTangent").map(|((p, q), d)| format!("{p:?}x{q:?}:{d:?}")).collect();
    doors.sort(); doors.dedup();
    let doors = doors.join(",");
    let run = |o: &str, f: Op, x: &B, y: &B, w: f64| {
        let br = geom_core::k_stats::Bracket::open();
        let r = catch_unwind(AssertUnwindSafe(|| f(x, y, t())));
        let left = br.finish().escalations;
        let (open, vf) = (left.len(), left.iter().filter(|e| e.predicate().to_string().contains("VertexFaceRead")).count());
        let (s, body) = match r {
            Ok(r) => (catch_unwind(AssertUnwindSafe(|| say(&r, w))).unwrap_or_else(|_| "WRONG-CHECKPANIC".into()), match r { Ok(BooleanResult::Body(bb)) => Some(bb.body), _ => None }),
            Err(_) => ("PANIC".into(), None),
        };
        (format!("{} | {o} | {s} | open {open} vf{vf} sick{sick} | {doors}", q.what), body)
    };
    let mut out = vec![];
    let mut joined = None;
    for (o, f, x, y, w) in [("aUb", topo::union as Op, a, b, va + vb), ("bUa", topo::union, b, a, va + vb), ("a-b", topo::subtract, a, b, va), ("b-a", topo::subtract, b, a, vb), ("a^b", topo::intersect, a, b, 0.), ("b^a", topo::intersect, b, a, 0.)] {
        let (l, body) = run(o, f, x, y, w);
        if o == "aUb" { joined = body; }
        out.push(l);
    }
    // The finished union cut again, against what each part keeps.
    let kept = |x: &B| match topo::subtract(x, &q.again, t()) { Ok(BooleanResult::Body(bb)) => catch_unwind(AssertUnwindSafe(|| vol(&bb.body))).ok(), Ok(BooleanResult::Empty) => Some(0.), _ => None };
    if let (Some(u), Some(ka), Some(kb)) = (joined, kept(a), kept(b)) {
        out.push(run("U-c", topo::subtract, &u, &q.again, ka + kb).0);
        out.push(run("U^c", topo::intersect, &u, &q.again, va + vb - ka - kb).0);
    }
    out.join("\n")
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (from, n): (usize, usize) = (args[1].parse().unwrap(), args[2].parse().unwrap());
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (secs, jobs) = (get("SECS", 45), get("JOBS", 4));
    let (next, begun) = (AtomicUsize::new(0), std::time::Instant::now());
    std::thread::scope(|s| {
        for _ in 0..jobs {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= n || begun.elapsed().as_secs() >= secs { break; }
                let seed = from + i;
                let r = match catch_unwind(AssertUnwindSafe(|| pose(seed as u64))) {
                    Ok(q) => catch_unwind(AssertUnwindSafe(|| ops(&q))).unwrap_or_else(|_| format!("{} | SETUP panic in ops", q.what)),
                    Err(e) => format!("near {seed} | SETUP {}", e.downcast_ref::<String>().map(|s| s.chars().take(110).collect::<String>()).or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().replace('\n', " ")),
                };
                println!("{r}");
            }).unwrap();
        }
    });
}
