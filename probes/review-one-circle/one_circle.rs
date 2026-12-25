//! Review probe of PR 11116: two bodies that turn about one axis and touch along the
//! circle `rho = 1, y = 0`, the lower one's top cut to another height in each of a few
//! sectors, the upper one a part turn. Six operations a pose, each against the volume
//! that the two meridians give by quadrature.
//!
//! `one_circle <family> <seed> <count>`: family `wall` (a cylinder, a sphere, a barrel
//! or a waist torus below; a ball, a shoulder or a bell above) `short` (the same,
//! low walls) `cone` (a ball on a cone), `cones` (any cone and its sphere) or `plate` (a plane and
//! a torus). Lines go to stdout as poses end, and no pose starts after `SECS` (45).
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::{AtRestBody, BooleanResult};
type B = AtRestBody<f64>;
fn t() -> Tol { Tol::witness() }
fn fin(b: topo::Body<f64>) -> B { topo::test_support::finished("part", b, t()) }
fn vol(b: &B) -> f64 { topo::test_support::pinned_volume("v", b, t()).volume }
fn turn(b: &B, a: f64) -> B {
    if a == 0. { return b.clone(); }
    let m = geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), a), t());
    fin(topo::transform_rigid(b, &m).unwrap())
}
/// Whether a part turn goes the way a rotation does.
static FORWARD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
/// The profile turned over `[from, from + by]`.
fn sector(v: &[(f64, f64, f64)], from: f64, by: f64) -> B {
    let pts = v.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    let full = by >= 2. * PI - 1e-12;
    let b = fin(revolved_about_y(pts, if full { Revolution::Full } else { Revolution::Partial(by) }, t()));
    turn(&b, if full || *FORWARD.get().unwrap() { from } else { from + by })
}
fn less(a: &B, c: &B) -> B {
    match topo::subtract(a, c, t()) { Ok(BooleanResult::Body(b)) => b.body, Err(e) => panic!("SETUP {}", name(&e)), _ => panic!("SETUP empty") }
}
fn name(e: &topo::BooleanError) -> String {
    let s = format!("{e:?}");
    if std::env::var("LOUD").is_ok() { return s; }
    let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    if head == "Join" || head == "Escalated" { s.chars().take(60).collect::<String>().replace('\n', " ") } else { head }
}
/// An arc of centre `(cx, cy)`, radius `r`, on the side `s` of it: `x = cx + s sqrt(r^2 - (y - cy)^2)`.
#[derive(Clone, Copy, Debug)]
struct Arc { cx: f64, cy: f64, r: f64, s: f64 }
impl Arc {
    fn x(&self, y: f64) -> f64 { self.cx + self.s * (self.r * self.r - (y - self.cy).powi(2)).max(0.).sqrt() }
    /// The bulge from height `y0` up to `y1`.
    fn bulge(&self, y0: f64, y1: f64) -> f64 {
        let a = |y: f64| ((y - self.cy) / self.r).clamp(-1., 1.).asin();
        self.s * ((a(y1) - a(y0)) / 4.).tan()
    }
}
/// `int f` over `[a, b]` with the square roots at the ends taken out.
fn quad(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    if b <= a { return 0.; }
    let n = 4000;
    let g = |u: f64| { let y = a + (b - a) * (1. - (PI * u).cos()) / 2.; f(y) * (b - a) * PI * (PI * u).sin() / 2. };
    (0..n).map(|i| { let (u, h) = (i as f64 / n as f64, 1. / n as f64); (g(u) + 4. * g(u + h / 2.) + g(u + h)) * h / 6. }).sum()
}
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn pick<X: Copy>(&mut self, of: &[X]) -> X { of[((self.f() * of.len() as f64) as usize).min(of.len() - 1)] }
}
/// `|[a0, a0 + al] cap [b0, b0 + bl]|` round the circle.
fn common(a0: f64, al: f64, b0: f64, bl: f64) -> f64 {
    (-2..=2).map(|k| { let s = b0 + 2. * PI * k as f64; (f64::min(a0 + al, s + bl) - f64::max(a0, s)).max(0.) }).sum()
}
struct Pose { slack: f64, what: String, a: B, b: B, both: f64 }
/// The sectors of the lower body, `(from, by, height or radius)`; the first is at the
/// rim, and the upper body's turn covers some of it.
fn sectors(r: &mut Rng, heights: &[f64]) -> (Vec<(f64, f64, f64)>, f64, f64) {
    let (b0, bl) = (0.4, r.pick(&[0.7, 1.3, 2.2, 3.5, 2. * PI]));
    let flush = r.f() < 0.4;
    let first = if flush { b0 } else { b0 + r.pick(&[-0.5, 0.3, -0.2]) };
    let len = if flush && r.f() < 0.5 && bl < 6. { bl } else { r.pick(&[0.6, 1.1, 1.9]) };
    let mut out = vec![(first, len, 0.)];
    let mut at = first + len;
    let end = first + 2. * PI;
    for _ in 0..(r.f() * 3.) as usize {
        let l = r.pick(&[0.5, 0.9, 1.4]);
        if at + l > end - 0.3 { break; }
        out.push((at, l, r.pick(heights)));
        at += l;
    }
    out.push((at, end - at, r.pick(heights)));
    (out, b0, bl)
}
/// `wall`, or with `short` its walls as tall as the stretch the two arcs stand in band.
fn wall(seed: u64, short: bool, cone: bool) -> Pose {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0xD134_2543_DE82_EF95) | 1);
    for _ in 0..5 { r.f(); }
    let e = 1e-9;
    let low = if cone { "cone" } else { r.pick(&["cyl", "cyl", "sphere", "barrel", "waist"]) };
    let up = if cone { r.pick(&["ball", "zone"]) } else { r.pick(&["ball", "zone", "shoulder", "bell"]) };
    // The cone's radius falls by `lean` a unit up, and the ball's centre is under the rim by it.
    let lean = if cone { r.pick(&[0.3, 0.5, -0.3]) } else { 0. };
    let tall = if short { r.pick(&[1e-5, 3e-5, 1e-4, 1e-3]) } else { 0. };
    // The upper arc's centre off the rim's plane, or its rim's radius off 1.
    let c = if r.f() < if short { 0.1 } else { 0.95 } { 0. } else { r.pick(&[1e-6, 5e-6, 1e-5, 2e-5, 3e-5, 4e-5, 6e-5]) * r.pick(&[1., -1.]) };
    let d = if c != 0. || r.f() < 0.5 { 0. } else { e * r.pick(&[0.5, 0.9, -0.5, -0.9, 0.2, 3., -3.]) };
    let (cx, s, h) = match up { "ball" => (0., 1., 1.), "zone" => (0., 1., 0.5), "shoulder" => (0.6, 1., 0.3), _ => (1.5, -1., 0.3) };
    let c = c - lean;
    let arc = Arc { cx, cy: c, r: ((1. + d - cx).powi(2) + c * c).sqrt(), s };
    let h = if up == "ball" { arc.cy + arc.r } else if short { tall } else { h };
    let mut b = vec![(0., 0., 0.), (1. + d, 0., arc.bulge(0., h))];
    if up != "ball" { b.push((arc.x(h), h, 0.)); }
    b.push((0., h, 0.));
    let (la, bot, top) = match low {
        "cyl" => (None, -1., 1.1),
        "cone" => (None, -0.8, 0.9),
        "sphere" => (Some(Arc { cx: 0., cy: 0., r: 1., s: 1. }), -0.6, 0.6),
        "barrel" => (Some(Arc { cx: 0.6, cy: 0., r: 0.4, s: 1. }), -0.3, 0.35),
        _ => (Some(Arc { cx: 1.5, cy: 0., r: 0.5, s: -1. }), -0.3, 0.35),
    };
    let (bot, top) = if short { (if r.f() < 0.7 { -tall } else { bot }, tall * r.pick(&[1., 2.])) } else { (bot, top) };
    let ax = |y: f64| la.map_or(1. - lean * y, |a| a.x(y));
    // Where the two arcs meet again, or stand in band.
    let near = (2e-9_f64).sqrt().max(2. * (c + lean).abs());
    let heights = [top, top, 0.2, -0.2, -0.05, 0.3 * near, 0.5 * near, 0.95 * near, 1.2 * near, 3. * near, -0.5 * near];
    let heights: Vec<f64> = if short { [2., 1., 0.3, 0.6, -0.5, 0.15].iter().map(|k| (k * tall).min(top)).collect() } else { heights.to_vec() };
    let (cuts, b0, bl) = sectors(&mut r, &heights);
    let prof = vec![(0., bot, 0.), (ax(bot), bot, la.map_or(0., |a| a.bulge(bot, top))), (ax(top), top, 0.), (0., top, 0.)];
    let mut a = sector(&prof, 0., 2. * PI);
    for &(from, by, y) in &cuts {
        if y < top { a = less(&a, &sector(&[(0., y, 0.), (3., y, 0.), (3., 2., 0.), (0., 2., 0.)], from, by)); }
    }
    let both = cuts.iter().map(|&(from, by, y)| common(b0, bl, from, by) * quad(|y| ax(y).min(arc.x(y)).powi(2) / 2., 0., y.min(h))).sum();
    let cs: Vec<String> = cuts.iter().map(|c| format!("{:.2}+{:.2}@{:.1e}", c.0, c.1, c.2)).collect();
    Pose { slack: if short { 2e-8 } else { 1e-6 }, what: format!("{} {seed} {low}/{up} t{tall:.0e} c{c:.0e} d{d:.1e} B{b0}+{bl:.2} A[{}]", if short { "short" } else if cone { "cone" } else { "wall" }, cs.join(" ")), a, b: sector(&b, b0, bl), both }
}
/// A cone of any lean and the sphere that it touches at the rim, solid or, with `bore`,
/// the wall of a hole: walls tall, short or down to the apex, cut in sectors, the sphere's
/// centre or its rim's radius off by a share of the zero or more.
fn cones(seed: u64) -> Pose {
    let mut r = Rng(0x8EBC_6AF0_9C88_C6E3 ^ seed.wrapping_mul(0x5899_65CC_7537_4CC3) | 1);
    for _ in 0..5 { r.f(); }
    let bore = r.f() < 0.25;
    let s: f64 = r.pick(&[0.01, 0.05, 0.3, 1., 3., 10., 30.]) * r.pick(&[1., -1.]);
    let s = if bore { s.clamp(-3., 3.) } else { s };
    let short = if r.f() < 0.25 { r.pick(&[1e-4, 1e-3, 1e-2]) } else { 1. };
    let e = 1e-9;
    let (dc, d) = match (r.f() * 3.) as usize { 0 => (0., 0.), 1 => (r.pick(&[0.3, 0.9, 1.5, 5., 100., 1000.]) * e * r.pick(&[1., -1.]), 0.), _ => (0., r.pick(&[0.2, 0.5, 0.9, 1.5, 3.]) * e * r.pick(&[1., -1.])) };
    let c = dc - s;
    let arc = Arc { cx: 0., cy: c, r: ((1. + d).powi(2) + c * c).sqrt(), s: 1. };
    let k = r.pick(&[0.5, 0.95, 0.999]);
    let top = f64::min(0.9, 0.95 / s.abs()) * short;
    let bot = -f64::min(0.8, k / s.abs()) * if r.f() < 0.5 { short } else { 1. };
    let whole = !bore && r.f() < 0.5;
    let h = if whole { c + arc.r } else { let f = r.pick(&[0.3, 0.7]); f * f64::min(1., c + arc.r) * if r.f() < 0.5 { short } else { 1. } };
    let ax = |y: f64| 1. - s * y;
    let out = 8.;
    let mut b = vec![(if bore { out } else { 0. }, 0., 0.)];
    if bore {
        b = vec![(1. + d, 0., 0.), (out, 0., 0.), (out, h, 0.), (arc.x(h), h, -arc.bulge(0., h))];
    } else {
        b.push((1. + d, 0., arc.bulge(0., h)));
        if !whole { b.push((arc.x(h), h, 0.)); }
        b.push((0., h, 0.));
    }
    // Along the meridian the two part by the zero at `sqrt(2 r e)`.
    let near = ((2. * arc.r * e).sqrt() / (1. + s * s).sqrt()).max(2. * dc.abs());
    let hs = [1., 1., 0.3, -0.3];
    let mut heights: Vec<f64> = hs.iter().map(|k| if *k < 0. { -k * bot } else { k * top }).collect();
    for k in [0.3, 0.9, 1.5, 3., 6., -0.5] { heights.push((k * near).min(top).max(0.9 * bot)); }
    let (cuts, b0, bl) = sectors(&mut r, &heights);
    let prof = if bore { vec![(ax(bot), bot, 0.), (out, bot, 0.), (out, top, 0.), (ax(top), top, 0.)] } else { vec![(0., bot, 0.), (ax(bot), bot, 0.), (ax(top), top, 0.), (0., top, 0.)] };
    let mut a = sector(&prof, 0., 2. * PI);
    for &(from, by, y) in &cuts {
        if y < top { a = less(&a, &sector(&[(0., y, 0.), (9., y, 0.), (9., 2., 0.), (0., 2., 0.)], from, by)); }
    }
    let area = |y: f64| if bore { (out * out - ax(y).max(arc.x(y)).powi(2)) / 2. } else { ax(y).min(arc.x(y)).powi(2) / 2. };
    let both = cuts.iter().map(|&(from, by, y)| common(b0, bl, from, by) * quad(area, 0., y.min(h))).sum();
    let cs: Vec<String> = cuts.iter().map(|c| format!("{:.2}+{:.2}@{:.1e}", c.0, c.1, c.2)).collect();
    let slack = if short < 1. { 1e-8 * (1. + arc.r) } else { 1e-6 };
    Pose { slack, what: format!("cones {seed}{} s{s} bot{bot:.1e} top{top:.1e} h{h:.1e} dc{dc:.0e} d{d:.0e} B{b0}+{bl:.2} A[{}]", if bore { " bore" } else { "" }, cs.join(" ")), a, b: sector(&b, b0, bl), both }
}
/// A plate whose flat top stands on the rim, and a ring beside it whose torus leaves the
/// rim down or up; the plate runs on past the rim in some sectors.
fn plate(seed: u64) -> Pose {
    let mut r = Rng(0xA076_1D64_78BD_642F ^ seed.wrapping_mul(0xE703_7ED1_A0B4_28DB) | 1);
    for _ in 0..5 { r.f(); }
    let e = 1e-9;
    let down = r.f() < 0.7;
    let c = if r.f() < 0.95 { 0. } else { r.pick(&[1e-6, 1e-5, 2e-5, 3e-5, 4e-5, 1e-4, 1e-3]) * r.pick(&[1., -1.]) };
    let d = if c != 0. || r.f() < 0.5 { 0. } else { e * r.pick(&[0.5, 0.9, -0.5, -0.9, 3., -3.]) };
    let inner = r.f() < 0.3;
    // The tube's circle about (1 + c, -+q), through (1, d).
    let q = 0.5_f64;
    let rr = (q * q + c * c).sqrt();
    let s = if down { 1. } else { -1. };
    let yc = d - s * q;
    let top = move |x: f64| yc + s * (rr * rr - (x - 1. - c).powi(2)).max(0.).sqrt();
    let far: f64 = if inner { 0.7 } else { 1.3 };
    let base = -0.6;
    let ang = |x: f64| ((x - 1. - c) / rr).asin();
    // Counterclockwise: out along the base, up, back over the arc.
    let (x0, x1) = (far.min(1.), far.max(1.));
    let bul = s * ((ang(x1) - ang(x0)) / 4.).tan();
    let b = vec![(x0, base, 0.), (x1, base, 0.), (x1, top(x1), bul), (x0, top(x0), 0.)];
    let near = (2e-9_f64 * q).sqrt().max(2. * c.abs());
    let sg = if inner { -1. } else { 1. };
    let past = [1.6, 1.6, 0.2, -0.2, 0.5 * near, 0.95 * near, 1.2 * near, 3. * near, -0.5 * near];
    let (cuts, b0, bl) = sectors(&mut r, &past);
    // The plate: everything on the rim's one side, `rho <= a` or `rho >= a`.
    let lim = |z: f64| if z > 1. { if inner { 0.4 } else { 2.6 } } else { 1. + sg * z };
    let mut a = if inner { sector(&[(0.4, -1., 0.), (2., -1., 0.), (2., 0., 0.), (0.4, 0., 0.)], 0., 2. * PI) } else { sector(&[(0., -1., 0.), (2.6, -1., 0.), (2.6, 0., 0.), (0., 0., 0.)], 0., 2. * PI) };
    for &(from, by, z) in &cuts {
        if z > 1. { continue; }
        let x = lim(z);
        let v = if inner { [(0.1, -1.5, 0.), (x, -1.5, 0.), (x, 0.7, 0.), (0.1, 0.7, 0.)] } else { [(x, -1.5, 0.), (3., -1.5, 0.), (3., 0.7, 0.), (x, 0.7, 0.)] };
        a = less(&a, &sector(&v, from, by));
    }
    let both = cuts.iter().map(|&(from, by, z)| {
        let l = lim(z);
        let (lo, hi) = if inner { (l.max(x0), x1) } else { (x0, l.min(x1)) };
        common(b0, bl, from, by) * quad(|x| x * (top(x).min(0.) - base).max(0.), lo, hi)
    }).sum();
    let cs: Vec<String> = cuts.iter().map(|c| format!("{:.2}+{:.2}@{:.1e}", c.0, c.1, c.2)).collect();
    Pose { slack: 1e-6, what: format!("plate {seed} {}{} c{c:.0e} d{d:.1e} B{b0}+{bl:.2} A[{}]", if down { "down" } else { "up" }, if inner { "/inner" } else { "" }, cs.join(" ")), a, b: sector(&b, b0, bl), both }
}
fn ops(p: &Pose) -> String {
    let (a, b, both) = (&p.a, &p.b, p.both);
    let (va, vb) = (vol(a), vol(b));
    let say = |r: Result<BooleanResult<f64>, topo::BooleanError>, want: f64| match r {
        Ok(BooleanResult::Empty) => if want < p.slack { "ok".into() } else { format!("WRONG empty want {want:.6}") },
        Ok(BooleanResult::Body(bb)) => {
            let ok3 = topo::validate_geometric(&bb.body, t()).is_ok();
            let ok3p = topo::validate_pseudomanifold(&bb.body, bb.contacts(), t()).is_ok();
            let v = vol(&bb.body);
            let good = (v - want).abs() < p.slack * (1. + want);
            format!("{}{}{}", if good { "ok".into() } else { format!("WRONG {v:.9} want {want:.9}") }, if ok3 { "" } else { " T3!" }, if ok3p { "" } else { " T3p!" })
        }
        Err(e) => format!("R:{}", name(&e)),
    };
    type Op = fn(&B, &B, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
    let rows: [(&str, Op, &B, &B, f64); 6] = [("aUb", topo::union, a, b, va + vb - both), ("bUa", topo::union, b, a, va + vb - both), ("a-b", topo::subtract, a, b, va - both), ("b-a", topo::subtract, b, a, vb - both), ("a^b", topo::intersect, a, b, both), ("b^a", topo::intersect, b, a, both)];
    let mut doors: Vec<String> = topo::boolean::rim_door(a, b, t()).into_iter().filter(|(_, d)| format!("{d:?}") != "NotTangent").map(|((p, q), d)| format!("{p:?}x{q:?}:{d:?}")).collect();
    doors.sort();
    doors.dedup();
    let doors = doors.join(",");
    if std::env::var("EDGES").is_ok() {
        for (w, b) in [("A", a), ("B", b)] {
            for (k, _) in b.edges() {
                let e = b.edge(k).unwrap();
                let c = e.certified().unwrap();
                let (t0, t1) = c.params();
                let at = |t| { let p = c.carrier().eval(t); format!("rho {:.9} y {:.3e} th {:.3}", p.x.hypot(p.z), p.y, (-p.z).atan2(p.x)) };
                println!("{w} {k:?} {:?} | {} -> {}", c.carrier().kind(), at(t0), at(t1));
            }
        }
    }
    rows.map(|(o, f, x, y, w)| {
        let br = geom_core::k_stats::Bracket::open();
        let r = catch_unwind(AssertUnwindSafe(|| f(x, y, t())));
        let open = br.finish().escalations.len();
        let s = match r { Ok(r) => catch_unwind(AssertUnwindSafe(|| say(r, w))).unwrap_or_else(|_| "CHECKPANIC".into()), Err(_) => "PANIC".into() };
        format!("{} | {o} | {s} | open {open} | {doors}", p.what)
    }).join("\n")
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (from, n): (usize, usize) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let loud = std::env::var("LOUD").is_ok();
    if !loud { std::panic::set_hook(Box::new(|_| {})); }
    let bar = [(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)];
    FORWARD.set(true).unwrap();
    let ahead = matches!(topo::intersect(&sector(&bar, 0., 1.), &sector(&bar, 0.4, 0.5), t()), Ok(BooleanResult::Body(_)));
    assert!(ahead, "a part turn goes the way a rotation does");
    let make = |seed| match args[1].as_str() { "plate" => plate(seed), "short" => wall(seed, true, false), "cone" => wall(seed, false, true), "cones" => cones(seed), _ => wall(seed, false, false) };
    let next = AtomicUsize::new(0);
    let secs = std::env::var("SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(45);
    let begun = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..std::env::var("JOBS").ok().and_then(|s| s.parse().ok()).unwrap_or(4) {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= n || begun.elapsed().as_secs() >= secs { break; }
                let r = match catch_unwind(AssertUnwindSafe(|| make((from + i) as u64))) {
                    Ok(p) => ops(&p),
                    Err(e) => format!("{} {} | SETUP {}", args[1], from + i, e.downcast_ref::<String>().map(|s| s.chars().take(110).collect::<String>()).unwrap_or_default().replace('\n', " ")),
                };
                println!("{r}");
            }).unwrap();
        }
    });
}
