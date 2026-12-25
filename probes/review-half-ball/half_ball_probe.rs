//! Review probe: six operations on each drawn pose, one line an operation.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use sweep::Revolution;
use sweep::test_support::{prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanResult, FinishedBody as _};
type B = AtRestBody<f64>;
fn p(x: f64, y: f64, b: f64) -> (Point2<f64>, f64) { (Point2::new(x, y), b) }
fn t() -> Tol { Tol::witness() }
fn fin(w: &str, b: topo::Body<f64>) -> B { topo::test_support::finished(w, b, t()) }
fn rev(v: Vec<(Point2<f64>, f64)>, r: Revolution<f64>) -> B { fin("rev", revolved_about_y(v, r, t())) }
fn rod(r: f64, l: f64, rv: Revolution<f64>) -> B { rev(vec![p(0., -l, 0.), p(r, -l, 0.), p(r, 0., 0.), p(0., 0., 0.)], rv) }
fn pipe(ri: f64, l: f64) -> B { rev(vec![p(ri, -l, 0.), p(1., -l, 0.), p(1., 0., 0.), p(ri, 0., 0.)], Revolution::Full) }
fn ball(r: f64, rv: Revolution<f64>) -> B { rev(vec![p(0., 0., 0.), p(r, 0., (PI / 8.).tan()), p(0., r, 0.)], rv) }
/// the ball's zone from the rim up to height h
fn zone(h: f64) -> B { let a = h.asin(); rev(vec![p(0., 0., 0.), p(1., 0., (a / 4.).tan()), p(a.cos(), h, 0.), p(0., h, 0.)], Revolution::Full) }
/// a zone with a bore of radius c
fn ring(h: f64, c: f64) -> B { let a = h.asin(); rev(vec![p(c, 0., 0.), p(1., 0., (a / 4.).tan()), p(a.cos(), h, 0.), p(c, h, 0.)], Revolution::Full) }
fn bell() -> B { rev(vec![p(0., 0., 0.), p(1., 0., -(PI / 8.).tan()), p(1.5, 0.5, 0.), p(0., 0.5, 0.)], Revolution::Full) }
fn mv(b: &B, ax: Vec3<f64>, a: f64, d: (f64, f64, f64)) -> B {
    let m = geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), ax, a), t());
    let b = b.moved(&m, t()).unwrap();
    b.moved(&RigidMotion::translation(Vec3::new(d.0, d.1, d.2)).unwrap(), t()).unwrap()
}
fn turn(b: &B, a: f64) -> B { mv(b, Vec3::unit_y(), a, (0., 0., 0.)) }
fn across(v: Vec<(Point2<f64>, f64)>) -> B { fin("cut", prism_at(v, -3., 6., t())) }
fn less(a: &B, c: &B) -> B { match topo::subtract(a, c, t()) { Ok(BooleanResult::Body(b)) => b.body, o => panic!("SETUP {}", match o { Err(e) => format!("{e:?}").chars().take(90).collect::<String>(), _ => "empty".into() }) } }
fn vol(b: &B) -> f64 { topo::test_support::pinned_volume("v", b, t()).volume }
/// the ball less all of `x + k y > 1 + d`, a circle hovering `d/k` over the rim
fn dimpled(k: f64, d: f64) -> B { let x = |y: f64| 1. + d - k * y; less(&ball(1., Revolution::Full), &across(vec![p(x(-1.), -1., 0.), p(4., -1., 0.), p(4., 2., 0.), p(x(2.), 2., 0.)])) }
/// the rod less a wedge whose top rises to the rim at x = 1, `d` under it
fn rod_wedge(s: f64, d: f64, l: f64) -> B { less(&rod(1., l, Revolution::Full), &across(vec![p(0.6, -d - s * 0.4, 0.), p(0.6, -0.9, 0.), p(1.5, -0.9, 0.), p(1.5, -d + s * 0.5, 0.)])) }
/// the ball less a wedge whose floor falls to the rim at x = 1, `d` over it
fn ball_wedge(s: f64, d: f64) -> B { less(&ball(1., Revolution::Full), &across(vec![p(0.6, d + s * 0.4, 0.), p(1.5, d - s * 0.5, 0.), p(1.5, 2., 0.), p(0.6, 2., 0.)])) }
/// a rod slanted below: the plane through (1,-d) and falling away
fn slant(d: f64, s: f64) -> B { let y = |x: f64| -d + s * (x - 1.); less(&rod(1., 3., Revolution::Full), &across(vec![p(-3., y(-3.), 0.), p(-3., -9., 0.), p(3., -9., 0.), p(3., y(3.), 0.)])) }
/// a slab taken off the side from `y0` to `y1` past x > c
fn sided(b: &B, c: f64, y0: f64, y1: f64) -> B { less(b, &across(vec![p(c, y0, 0.), p(3., y0, 0.), p(3., y1, 0.), p(c, y1, 0.)])) }
fn poly_rod(n: usize) -> B {
    let a = 2. * PI / n as f64;
    let v = (0..n).map(|i| p((i as f64 * a).cos(), (i as f64 * a).sin(), (a / 4.).tan())).collect();
    let b = fin("poly", prism_at(v, 0., 2., t()));
    mv(&b, Vec3::unit_x(), PI / 2., (0., 0., 0.))
}
fn ops(name: &str, a: &B, b: &B) -> String {
    let (va, vb) = (vol(a), vol(b));
    let say = |r: Result<BooleanResult<f64>, topo::BooleanError>, want: Option<f64>| match r {
        Ok(BooleanResult::Empty) => if want.is_none() { "ok".into() } else { "WRONG empty".to_string() },
        Ok(BooleanResult::Body(bb)) => {
            let n = bb.body.solids().count();
            let ok3 = topo::validate_geometric(&bb.body, t()).is_ok();
            let ok3p = topo::validate_pseudomanifold(&bb.body, bb.contacts(), t()).is_ok();
            let v = vol(&bb.body);
            let good = want.is_some_and(|w| (v - w).abs() < 1e-7 * (1. + w));
            format!("{}{} n{n}{}{}", if good { "ok" } else { "WRONG " }, if good { String::new() } else { format!("{v:.9} want {want:?}") }, if ok3 { "" } else { " T3!" }, if ok3p { "" } else { " T3p!" })
        }
        Err(e) => format!("R:{}", format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap()),
    };
    type Op = fn(&B, &B, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
    let rows: [(&str, Op, &B, &B, Option<f64>); 6] = [("aUb", topo::union, a, b, Some(va + vb)), ("bUa", topo::union, b, a, Some(va + vb)), ("a-b", topo::subtract, a, b, Some(va)), ("b-a", topo::subtract, b, a, Some(vb)), ("a^b", topo::intersect, a, b, None), ("b^a", topo::intersect, b, a, None)];
    rows.map(|(o, f, x, y, w)| {
        let br = geom_core::k_stats::Bracket::open();
        let r = catch_unwind(AssertUnwindSafe(|| f(x, y, t())));
        let open = br.finish().escalations.len();
        let s = match r { Ok(r) => catch_unwind(AssertUnwindSafe(|| say(r, w))).unwrap_or_else(|_| "CHECKPANIC".into()), Err(e) => format!("PANIC {}", e.downcast_ref::<String>().map(|s| s.chars().take(100).collect::<String>()).unwrap_or_default().replace('\n', " ")) };
        format!("{name} | {o} | {s} | open {open}")
    }).join("\n")
}
type Case = (String, Box<dyn Fn() -> (B, B) + Send + Sync>);
fn cases() -> Vec<Case> {
    let mut c: Vec<Case> = Vec::new();
    macro_rules! add { ($n:expr, $f:expr) => { c.push(($n, Box::new($f))) } }
    let full = || Revolution::Full;
    let e = 1e-9;
    for a in [0.3, 2.0] { add!(format!("turned {a}"), move || (rod(1., 2., full()), turn(&ball(1., full()), a))); }
    for k in [-1.1, -0.9, -0.5, 0.5, 0.9, 1.1] {
        add!(format!("radius {k}e"), move || (rod(1., 2., full()), turn(&ball(1. + k * e, full()), 0.7)));
        add!(format!("shift x {k}e"), move || (rod(1., 2., full()), mv(&ball(1., full()), Vec3::unit_y(), 0.7, (k * e, 0., 0.))));
        add!(format!("lift {k}e"), move || (rod(1., 2., full()), mv(&ball(1., full()), Vec3::unit_y(), 0.7, (0., k * e, 0.))));
        add!(format!("tilt {k}e"), move || (rod(1., 2., full()), mv(&ball(1., full()), Vec3::unit_z(), k * e, (0., 0., 0.))));
    }
    for l in [1e-3, 1e-5, 1e-6, 1e-7, 2e-8] { add!(format!("short rod {l:e}"), move || (rod(1., l, full()), turn(&ball(1., full()), 0.7))); }
    for h in [0.5, 1e-3, 5e-5, 1e-5, 1e-6, 1e-7, 2e-8] { add!(format!("zone {h:e}"), move || (rod(1., 2., full()), turn(&zone(h), 0.7))); add!(format!("zone+short {h:e}"), move || (rod(1., h, full()), turn(&zone(h), 0.7))); }
    for h in [0.5, 1e-5] { add!(format!("ring {h:e}"), move || (pipe(0.5, 2.), turn(&ring(h, 0.5), 0.7))); }
    for k in [0.5, 2.0] { for d in [0., 1e-8, 1e-6, 1e-4, 1e-3, 1e-2] {
        for a in [0.0, 0.7] { add!(format!("dimple k{k} d{d:e} a{a}"), move || (rod(1., 2., full()), turn(&dimpled(k, d), a))); }
    } }
    for d in [0., 1e-9, 1e-8, 1e-6, 1e-4, 1e-3, 1e-1] { for a in [0.0, 0.7] {
        add!(format!("rodwedge d{d:e} a{a}"), move || (turn(&rod_wedge(0.5, d, 2.), a), ball(1., full())));
        add!(format!("ballwedge d{d:e} a{a}"), move || (rod(1., 2., full()), turn(&ball_wedge(0.5, d), a)));
        add!(format!("slant d{d:e} a{a}"), move || (turn(&slant(d, 0.3), a), ball(1., full())));
    } }
    for a in [0.0, 0.7] { add!(format!("both wedges a{a}"), move || (turn(&rod_wedge(0.5, 0., 2.), a), ball_wedge(0.5, 0.))); }
    // cuts through the rim: a part of it
    for x in [0.3, 0.95] {
        add!(format!("ball side cut {x}"), move || (rod(1., 2., full()), turn(&sided(&ball(1., full()), x, -1., 2.), 0.7)));
        add!(format!("rod side cut {x}"), move || (turn(&sided(&rod(1., 2., full()), x, -3., 1.), 0.7), ball(1., full())));
        add!(format!("both side cut {x}"), move || (sided(&rod(1., 2., full()), x, -3., 1.), turn(&sided(&ball(1., full()), x, -1., 2.), 0.9)));
        add!(format!("rod notch at rim {x}"), move || (turn(&sided(&rod(1., 2., full()), x, -0.5, 1.), 0.7), ball(1., full())));
    }
    for s in [5e-10, 5e-9, 2e-8, 1e-6, 1e-3, 1.0, 3.0, 5.0] {
        add!(format!("ball sliver {s:e}"), move || (rod(1., 2., full()), turn(&ball(1., Revolution::Partial(2. * PI - s)), 0.4)));
        add!(format!("rod sliver {s:e}"), move || (rod(1., 2., Revolution::Partial(2. * PI - s)), turn(&ball(1., full()), 0.4)));
        add!(format!("both sliver {s:e}"), move || (rod(1., 2., Revolution::Partial(2. * PI - s)), turn(&ball(1., Revolution::Partial(2. * PI - s)), 0.4)));
    }
    for n in [3usize, 5] { add!(format!("rod of {n} walls"), move || (poly_rod(n), turn(&ball(1., full()), 0.4))); }
    for n in [3usize, 5] { add!(format!("rod of {n} walls, quarter"), move || (poly_rod(n), turn(&ball(1., Revolution::Partial(PI / 2.)), 0.4))); }
    add!("bell".into(), move || (rod(1., 2., full()), turn(&bell(), 0.7)));
    add!("half bell half".into(), move || (rod(1., 2., Revolution::Partial(PI)), turn(&ball(1., Revolution::Partial(PI)), 0.0)));
    add!("quarter flush".into(), move || (rod(1., 2., Revolution::Partial(PI / 2.)), ball(1., Revolution::Partial(PI / 2.))));
    let g = |b: &B| mv(b, Vec3::new(1., 2., 3.).normalize(), 0.9, (3., -1., 2.));
    add!("frame".into(), move || (g(&rod(1., 2., full())), g(&turn(&ball(1., full()), 0.7))));
    add!("frame quarter".into(), move || (g(&rod(1., 2., full())), g(&turn(&ball(1., Revolution::Partial(PI / 2.)), 0.7))));
    // drawn: small errors all at once
    let mut z = 0x9E37_79B9_7F4A_7C15u64 ^ std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64);
    let mut r = move || { z ^= z << 13; z ^= z >> 7; z ^= z << 17; (z >> 11) as f64 / (1u64 << 53) as f64 };
    let sc: f64 = std::env::var("DSCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let e = e * sc;
    for h in [2e-5, 4e-5, 5e-5, 7e-5, 1e-4, 1.4e-4, 1.6e-4, 2e-4, 3e-4, 5e-4] {
        add!(format!("win rodwedge {h:e}"), move || (turn(&rod_wedge(0.5, h, 2.), 0.7), ball(1., full())));
        add!(format!("win ballwedge {h:e}"), move || (rod(1., 2., full()), turn(&ball_wedge(0.5, h), 0.7)));
        add!(format!("win dimple {h:e}"), move || (rod(1., 2., full()), turn(&dimpled(1.0, h), 0.7)));
    }
    for h in [1e-6, 1e-4, 1e-3, 0.1] { add!(format!("drill {h:e}"), move || {
        let pin = mv(&rod(0.3, 6., Revolution::Full), Vec3::unit_z(), PI / 2., (-3., -0.3 - h, 0.));
        (turn(&less(&rod(1., 2., full()), &pin), 0.7), ball(1., full())) }); }
    for i in 0..30 {
        let (dr, dx, dy, ti, a, l) = ((r() - 0.5) * 2.4 * e, (r() - 0.5) * 2. * e, (r() - 0.5) * 2. * e, (r() - 0.5) * 2. * e, r() * 6., 10f64.powf(-r() * 6.));
        let part = if i % 3 == 0 { Some(r() * 5. + 0.6) } else { None };
        add!(format!("draw {i} dr{dr:.1e} dx{dx:.1e} dy{dy:.1e} ti{ti:.1e} l{l:.1e} part{part:?}"), move || { let rv = part.map_or(Revolution::Full, Revolution::Partial); (rod(1., l, full()), mv(&turn(&ball(1. + dr, rv), a), Vec3::unit_z(), ti, (dx, dy, 0.))) });
    }
    c
}
#[test]
fn six_ops() {
    let filter = std::env::var("CASE").unwrap_or_default();
    let cs: Vec<Case> = cases().into_iter().filter(|c| c.0.contains(&filter)).collect();
    let (next, out) = (AtomicUsize::new(0), std::sync::Mutex::new(vec![String::new(); cs.len()]));
    let jobs: usize = std::env::var("JOBS").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    std::thread::scope(|s| {
        for _ in 0..jobs {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some((name, f)) = cs.get(i) else { break };
                let r = match catch_unwind(AssertUnwindSafe(|| f())) {
                    Ok((a, b)) => ops(name, &a, &b),
                    Err(e) => format!("{name} | SETUP {}", e.downcast_ref::<String>().map(|s| s.chars().take(110).collect::<String>()).unwrap_or_default().replace('\n', " ")),
                };
                out.lock().unwrap()[i] = r;
            }).unwrap();
        }
    });
    std::fs::write(std::env::var("OUT").unwrap(), out.into_inner().unwrap().join("\n") + "\n").unwrap();
}

/// A box beside its members: the outcome, what is left open, and the sum over (predicate, sign) of the difference of verdict counts from the middle member's.
fn boxed<T: topo::AtRestPolicy + geom_core::Bounds>(lane: &dyn Fn(f64) -> T, wide: (T, T, T), part: Option<f64>, order: usize) -> (String, std::collections::BTreeMap<String, i64>) {
    use sweep::test_support::revolved_about_y_at;
    let tol = t(); let k = T::from_f64;
    let (deep, dr, dx) = wide; let _ = lane;
    let turned = |w: &str, v: Vec<(T, T, f64)>, rv: Revolution<T>| topo::test_support::finished(w, revolved_about_y_at::<T>(v.into_iter().map(|(x, y, b)| (Point2::new(x, y), k(b))).collect(), rv, tol), tol);
    let r = k(1.) + dr;
    let rod = turned("rod", vec![(k(0.), deep, 0.), (k(1.), deep, 0.), (k(1.), k(0.), 0.), (k(0.), k(0.), 0.)], Revolution::Full);
    let ball = turned("ball", vec![(k(0.), k(0.), 0.), (r, k(0.), (PI / 8.).tan()), (k(0.), r, 0.)], part.map_or(Revolution::Full, |a| Revolution::Partial(k(a))));
    let ball = ball.moved(&RigidMotion::translation(Vec3::new(dx, k(0.), k(0.))).unwrap(), tol).unwrap();
    let (a, b) = if order == 0 { (&rod, &ball) } else { (&ball, &rod) };
    let br = geom_core::k_stats::Bracket::open();
    let res = catch_unwind(AssertUnwindSafe(|| topo::union(a, b, tol).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(100).collect::<String>())));
    let rec = br.finish();
    let mut open = std::collections::BTreeMap::new();
    for e in &rec.escalations { *open.entry(e.predicate().to_string()).or_insert(0i64) += 1; }
    let mut v = std::collections::BTreeMap::new();
    for d in &rec.verdicts { *v.entry(format!("{} {:?}", d.predicate, d.sign)).or_insert(0i64) += 1; }
    (format!("{} open {open:?}", match res { Ok(Ok(())) => "built".into(), Ok(Err(e)) => e, Err(_) => "PANIC".into() }), v)
}
#[test]
fn boxes() {
    use geom_core::Interval;
    let mut out = String::new();
    let iv = |c: f64, h: f64| Interval::from_bounds(c - h, c + h);
    for part in [None, Some(PI / 2.)] { for order in [0, 1] { for (what, hs) in [("deep", [1e-10, 1e-6, 0.]), ("dr", [1e-10, 4e-10, 0.]), ("dx", [1e-10, 4e-10, 0.])] { for h in hs {
        if h == 0. && what != "deep" { continue; }
        let (hd, hr, hx) = match what { "deep" => (h, 0., 0.), "dr" => (0., h, 0.), _ => (0., 0., h) };
        let run = catch_unwind(AssertUnwindSafe(|| boxed::<Interval>(&|c| iv(c, 0.), (iv(-2., hd), iv(0., hr), iv(0., hx)), part, order)));
        let Ok((b, bv)) = run else { out += &format!("{part:?} o{order} {what} {h:e} BOX SETUP\n"); continue };
        out += &format!("{part:?} o{order} {what} {h:e} BOX {b}\n");
        for s in [-1., 0., 1.] {
            let Ok((m, mv)) = catch_unwind(AssertUnwindSafe(|| boxed::<f64>(&|c| c, (-2. + s * hd, s * hr, s * hx), part, order))) else { out += "   member setup\n"; continue };
            let keys: std::collections::BTreeSet<_> = bv.keys().chain(mv.keys()).cloned().collect();
            let d: Vec<_> = keys.into_iter().filter_map(|k| { let x = bv.get(&k).unwrap_or(&0) - mv.get(&k).unwrap_or(&0); (x != 0).then(|| format!("{k}:{x:+}")) }).collect();
            out += &format!("   member {s:+} {m} | box-member verdicts {}: {:?}\n", d.len(), d.iter().take(14).collect::<Vec<_>>());
        }
    } } } }
    std::fs::write(std::env::var("OUT").unwrap(), out).unwrap();
}
