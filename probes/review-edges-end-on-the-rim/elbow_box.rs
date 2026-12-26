//! Review probe of PR 11685: (1) `elbow <seed> <count>`: two equal rods that meet at a bend and
//! the lune of a ball that fills its outside, each glued to it along its own rim, so the mitre
//! edge has two rims; the lune off by shares of the zero. (2) `box`: short walls beside a rim over
//! boxes of a height or an offset, each box's record beside its middle member's and other members'.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]
use core::f64::consts::PI;
use geom_core::{Affine3, Interval, Point2, Point3, Real, RigidMotion, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{revolved_about_y, revolved_about_y_at};
use topo::{AtRestBody, BooleanResult, FinishedBody as _};
type B = AtRestBody<f64>;
fn t() -> Tol { Tol::witness() }
fn fin(b: topo::Body<f64>) -> B { topo::test_support::finished("part", b, t()) }
fn vol(b: &B) -> f64 { topo::test_support::pinned_volume("v", b, t()).volume }
fn rot(b: &B, ax: Vec3<f64>, a: f64) -> B { fin(topo::transform_rigid(b, &geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), ax, a), t())).unwrap()) }
fn shift(b: &B, d: Vec3<f64>) -> B { if d.norm() == 0. { b.clone() } else { fin(topo::transform_rigid(b, &RigidMotion::translation(d).unwrap()).unwrap()) } }
fn rev(v: &[(f64, f64, f64)], r: Revolution<f64>) -> B { fin(revolved_about_y(v.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(), r, t())) }
fn say(r: &Result<BooleanResult<f64>, topo::BooleanError>, want: f64) -> String {
    match r {
        Ok(BooleanResult::Empty) => if want.abs() < 1e-7 { "ok".into() } else { "WRONG empty".into() },
        Ok(BooleanResult::Body(bb)) => {
            let (a, b) = (topo::validate_geometric(&bb.body, t()), topo::validate_pseudomanifold(&bb.body, bb.contacts(), t()));
            let v = vol(&bb.body);
            format!("{}{}{}", if (v - want).abs() < 1e-7 { "ok".into() } else { format!("WRONG {v} want {want}") }, if a.is_ok() { "" } else { " WRONG-T3" }, if b.is_ok() { "" } else { " WRONG-T3p" })
        }
        Err(e) => format!("R:{}", format!("{e:?}").chars().take(if std::env::var("LOUD").is_ok() { 2000 } else { 70 }).collect::<String>().replace('\n', " ")),
    }
}
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn pick(&mut self, of: &[f64]) -> f64 { of[((self.f() * of.len() as f64) as usize).min(of.len() - 1)] }
}
fn elbow(seed: u64) -> String {
    let mut g = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0xD6E8_FEB8_6659_FD93) | 1);
    for _ in 0..5 { g.f(); }
    let e = t().eps();
    let z = Vec3::unit_z();
    let beta = g.pick(&[0.3, 0.8, PI / 2., 2.0]);
    let of = |g: &mut Rng| e * g.pick(&[0., 0., 0.3, -0.3, 0.6, -0.6, 0.9, -0.9]);
    let r2 = 1. + if g.f() < 0.5 { 0. } else { of(&mut g) };
    let rb = 1. + if g.f() < 0.5 { 0. } else { of(&mut g) };
    let d = Vec3::new(of(&mut g), of(&mut g), of(&mut g)) * if g.f() < 0.3 { 0. } else { 0.6 };
    let half = |r: f64, z0: f64| rev(&[(0., -3., 0.), (r, -3., 0.), (r, z0, 0.), (0., z0, 0.)], Revolution::Full);
    let one = half(1., 0.);
    let two = rot(&rot(&half(r2, 0.), z, PI), z, -beta);
    let l = match topo::union(&one, &two, t()) { Ok(BooleanResult::Body(b)) => b.body, Err(x) => return format!("elbow {seed} beta{beta:.2} | SETUP {}", format!("{x:?}").chars().take(100).collect::<String>().replace('\n', " ")), _ => return format!("elbow {seed} | SETUP empty") };
    let lune = rev(&[(0., -rb, 1.), (0., rb, 0.)], Revolution::Partial(beta));
    // y to z, then the lune's middle to the outside of the bend.
    let up = rot(&lune, Vec3::unit_x(), PI / 2.);
    let mid = { let mut c = Vec3::new(0., 0., 0.); let mut n = 0.; for (_, v) in up.edges().map(|(k, _)| (k, { let e = up.edge(k).unwrap(); let c = e.certified().unwrap(); let (a, b) = c.params(); c.carrier().eval((a + b) / 2.) })) { c = c + (v - Point3::origin()); n += 1.; } c * (1. / n) };
    let want = PI - beta / 2.;
    let lune = shift(&rot(&up, z, want - mid.y.atan2(mid.x)), d);
    let (va, vb) = (vol(&l), vol(&lune));
    let what = format!("elbow {seed} beta{beta:.2} r2 {:.1} rb {:.1} d({:.1},{:.1},{:.1})", (r2 - 1.) / e, (rb - 1.) / e, d.x / e, d.y / e, d.z / e);
    let mut doors: Vec<String> = topo::boolean::rim_door(&l, &lune, t()).into_iter().filter(|(_, d)| format!("{d:?}") != "NotTangent").map(|((p, q), d)| format!("{p:?}x{q:?}:{d:?}")).collect();
    doors.sort();
    type Op = fn(&B, &B, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
    [("aUb", topo::union as Op, &l, &lune, va + vb), ("bUa", topo::union, &lune, &l, va + vb), ("a-b", topo::subtract, &l, &lune, va), ("b-a", topo::subtract, &lune, &l, vb), ("a^b", topo::intersect, &l, &lune, 0.), ("b^a", topo::intersect, &lune, &l, 0.)].map(|(o, f, x, y, w)| {
        let br = geom_core::k_stats::Bracket::open();
        let r = catch_unwind(AssertUnwindSafe(|| f(x, y, t())));
        let n = br.finish().escalations.len();
        let s = match r { Ok(r) => catch_unwind(AssertUnwindSafe(|| say(&r, w))).unwrap_or("WRONG-CHECKPANIC".into()), Err(_) => "PANIC".into() };
        format!("{what} | {o} | {s} | open {n} | {}", doors.join(","))
    }).join("\n")
}
/// A rod with a raised sector `h` past the rim and a ball on it, a sector of the ball lowered to
/// `g` over the rim: `h` and `g` some share of the zero off the other's wall, so an end off the
/// rim stands on the other's FACE. The parts overlap where the raised sector runs under the ball.
fn step(seed: u64) -> String {
    let mut q = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0xD6E8_FEB8_6659_FD93) | 1);
    for _ in 0..5 { q.f(); }
    let e = t().eps();
    let up = |k: f64| (2. * k * e).sqrt();
    let ks = [0.1, 0.3, 0.6, 0.9, 1.5, 4., 9., 14.];
    let (kh, kg) = (q.pick(&ks), q.pick(&ks));
    let (h, g) = (up(kh), up(kg));
    let wide = e * q.pick(&[0., 0., 0., 0.5, -0.5, 0.9, -0.9]);
    let tall = |y: f64, r: f64| rev(&[(0., -2., 0.), (r, -2., 0.), (r, y, 0.), (0., y, 0.)], Revolution::Full);
    let over = |y: f64, from: f64, by: f64| rot(&rev(&[(0., y, 0.), (3., y, 0.), (3., 2., 0.), (0., 2., 0.)], Revolution::Partial(by)), Vec3::unit_y(), from);
    let less = |a: &B, c: &B| match topo::subtract(a, c, t()) { Ok(BooleanResult::Body(b)) => b.body, x => panic!("SETUP {}", match x { Err(e) => format!("{e:?}").chars().take(70).collect::<String>(), _ => "empty".into() }) };
    // The raised sector is [w, 2 pi]; the ball covers [b0, b0 + bl], lowered over [l0, l0 + ll].
    let w = q.pick(&[1.0, 2.5, 4.5]);
    let a = less(&tall(h, 1.), &over(0., 0., w));
    let bl = q.pick(&[2. * PI, 2., 3.5]);
    let b0 = if bl > 6. { 0. } else { q.pick(&[0., 0.3, 5.9]) };
    let arc = (PI / 8.).tan();
    let prof = [(0., 0., 0.), (1. + wide, 0., arc), (0., 1. + wide, 0.)];
    let mut b = if bl > 6. { rev(&prof, Revolution::Full) } else { rot(&rev(&prof, Revolution::Partial(bl)), Vec3::unit_y(), b0) };
    let lowered = q.f() < 0.6;
    let (l0, ll) = (q.pick(&[0.6, 0., 1.0, 2.9]), q.pick(&[0.7, 1.6]));
    if lowered { b = less(&b, &over(g, l0, ll)); }
    // Overlap: the common height by angle, sampled between every bound.
    let within = |x: f64, from: f64, by: f64| (-1..=1).any(|k| { let y = x + 2. * PI * k as f64; y > from && y < from + by });
    let n = 200_000;
    let both = (0..n).map(|i| { let x = 2. * PI * (i as f64 + 0.5) / n as f64; let ha = if x > w { h } else { 0. }; let hb = if !within(x, b0, bl) { 0. } else if lowered && within(x, l0, ll) { g } else { 1. }; ha.min(hb) }).sum::<f64>() * PI / n as f64;
    let (va, vb) = (vol(&a), vol(&b));
    let mut doors: Vec<String> = topo::boolean::rim_door(&a, &b, t()).into_iter().filter(|(_, d)| format!("{d:?}") != "NotTangent").map(|((p, q), d)| format!("{p:?}x{q:?}:{d:?}")).collect();
    doors.sort(); doors.dedup();
    let what = format!("step {seed} h{kh} g{} wide{:.1} raised[{w}..] ball {b0}+{bl:.1} low {l0}+{ll}", if lowered { kg } else { 0. }, wide / e);
    let slack = 1e-8;
    let read = |r: &Result<BooleanResult<f64>, topo::BooleanError>, want: f64| match r {
        Ok(BooleanResult::Empty) => if want < 1e-4 { format!("ok empty want {want:.0e}") } else { "WRONG empty".into() },
        Ok(BooleanResult::Body(bb)) => {
            let (x, y) = (topo::validate_geometric(&bb.body, t()), topo::validate_pseudomanifold(&bb.body, bb.contacts(), t()));
            if std::env::var("LOUD").is_ok() { if let Err(e) = &y { println!("T3p {what}: {}", format!("{e:?}").chars().take(700).collect::<String>()); } for (n, p) in [("a", &a), ("b", &b)] { if let Err(e) = topo::validate_pseudomanifold(p, &topo::ContactRecords::default(), t()) { println!("OPERAND {n} {}", format!("{e:?}").chars().take(300).collect::<String>()); } } }
            let v = vol(&bb.body);
            let shape = format!(" f{} e{} v{} rows{}", bb.body.faces().count(), bb.body.edges().count(), bb.body.vertices().count(), bb.contacts().len());
            format!("{}{}{}{shape}", if (v - want).abs() < slack { "ok" .to_string() } else { format!("WRONG {v:.10} want {want:.10}") }, if x.is_ok() { "" } else { " WRONG-T3" }, if y.is_ok() { "" } else { " WRONG-T3p" })
        }
        r => say(r, want),
    };
    type Op = fn(&B, &B, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
    [("aUb", topo::union as Op, &a, &b, va + vb - both), ("bUa", topo::union, &b, &a, va + vb - both), ("a-b", topo::subtract, &a, &b, va - both), ("b-a", topo::subtract, &b, &a, vb - both), ("a^b", topo::intersect, &a, &b, both), ("b^a", topo::intersect, &b, &a, both)].map(|(o, f, x, y, v)| {
        let br = geom_core::k_stats::Bracket::open();
        let r = catch_unwind(AssertUnwindSafe(|| f(x, y, t())));
        let n = br.finish().escalations.len();
        let s = match r { Ok(r) => catch_unwind(AssertUnwindSafe(|| read(&r, v))).unwrap_or("CHECKPANIC".into()), Err(_) => "PANIC".into() };
        format!("{what} | {o} | {s} | open {n} | {}", doors.join(","))
    }).join("\n")
}
struct Run { said: String, record: Vec<String>, open: Vec<String> }
/// A wall `long` under the rim (or, with `zone`, a zone of the ball `long` over it) and its
/// partner, the ball `wide` wider than the rod and lifted by `lift`; the ball a part turn.
fn joined<T: topo::AtRestPolicy + geom_core::Bounds>(low: T, high: T, wide: T, lift: T, side: T, zone: bool, part: bool, order: bool) -> Run {
    let k = T::from_f64;
    let tol = t();
    let turned = |v: Vec<(T, T, T)>, by: Revolution<T>| topo::test_support::finished("part", revolved_about_y_at::<T>(v.into_iter().map(|(x, y, b)| (Point2::new(x, y), b)).collect(), by, tol), tol);
    let rod = turned(vec![(k(0.), -low, k(0.)), (k(1.), -low, k(0.)), (k(1.), k(0.), k(0.)), (k(0.), k(0.), k(0.))], Revolution::Full);
    let r = k(1.) + wide;
    let by = if part { Revolution::Partial(k(1.3)) } else { Revolution::Full };
    let ball = if zone {
        let x = (r * r - high * high).sqrt();
        // The bulge of the arc from the rim to `high`: `tan(a / 4)`, `sin a = high / r`.
        let half = high / (r + x); // tan(a/2)
        let quarter = half / (k(1.) + (k(1.) + half * half).sqrt());
        turned(vec![(k(0.), k(0.), k(0.)), (r, k(0.), quarter), (x, high, k(0.)), (k(0.), high, k(0.))], by)
    } else { turned(vec![(k(0.), k(0.), k(0.)), (r, k(0.), k((PI / 8.).tan())), (k(0.), r, k(0.))], by) };
    let ball = ball.moved(&RigidMotion::translation(Vec3::new(side, lift, k(0.))).unwrap(), tol).unwrap();
    let (a, b) = if order { (&rod, &ball) } else { (&ball, &rod) };
    let br = geom_core::k_stats::Bracket::open();
    let res = catch_unwind(AssertUnwindSafe(|| topo::union(a, b, tol)));
    let rec = br.finish();
    let said = match res { Ok(Ok(BooleanResult::Body(b))) => format!("built f{} e{} v{} c{}", b.body.faces().count(), b.body.edges().count(), b.body.vertices().count(), format!("{:?}", b.contacts()).matches("Contact").count()), Ok(Ok(_)) => "empty".into(), Ok(Err(e)) => format!("R:{}", format!("{e:?}").chars().take(60).collect::<String>()), Err(_) => "PANIC".into() };
    let mut record: Vec<String> = rec.verdicts.iter().map(|d| format!("{} {:?}", d.predicate, d.sign)).collect();
    record.extend(rec.marks.iter().filter_map(|m| m.candidate()).map(|c| format!("mark {c:?}")));
    Run { said, record, open: rec.escalations.iter().map(|e| e.predicate().to_string()).collect() }
}
fn boxes() {
    let e = t().eps();
    let s = |k: f64| (2. * k * e).sqrt();
    let i = Interval::from_f64;
    // (what, low, high, wide, lift, zone): each a range.
    let mut rows: Vec<(String, [(f64, f64); 5], bool)> = vec![];
    // A drawing decides over about a fifth of the zero and no more, without symbols.
    let w = 0.1 * e;
    for k in [0.1, 0.5, 1., 3., 9., 10., 20.] {
        rows.push((format!("a wall {k} off"), [(s(k) - w, s(k) + w), (1., 1.), (0., 0.), (0., 0.), (0., 0.)], false));
        rows.push((format!("a zone {k} off"), [(2., 2.), (s(k) - w, s(k) + w), (0., 0.), (0., 0.), (0., 0.)], true));
    }
    for k in [9.5, 10., 10.5, 12.] {
        rows.push((format!("a wall {k} eps long"), [(k * e - w, k * e + w), (1., 1.), (0., 0.), (0., 0.), (0., 0.)], false));
        rows.push((format!("a zone {k} eps high"), [(2., 2.), (k * e - w, k * e + w), (0., 0.), (0., 0.), (0., 0.)], true));
    }
    for (a, b) in [(0., 0.1), (0., 0.2), (0.35, 0.5), (0.4, 0.45), (0.7, 0.9), (-0.1, 0.1), (0.9, 1.1), (-0.5, -0.35)] {
        for w in [0.9, -0.9, 0., 0.7] {
            for long in [2., s(3.)] {
                rows.push((format!("ball {w} eps wide, lifted {a}..{b}, wall {long:.0e}"), [(long, long), (1., 1.), (w * e, w * e), (a * e, b * e), (0., 0.)], false));
                rows.push((format!("ball {w} eps wide, lifted 0.4, aside {a}..{b}, wall {long:.0e}"), [(long, long), (1., 1.), (w * e, w * e), (0.4 * e, 0.4 * e), (a * e, b * e)], false));
            }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let jobs: Vec<_> = rows.iter().flat_map(|r| [(false, false), (false, true), (true, false), (true, true)].map(|o| (r, o))).collect();
    std::thread::scope(|sc| for _ in 0..4 { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, || loop {
        let n = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let Some(((what, r, zone), (part, order))) = jobs.get(n) else { break };
        let iv = |k: usize| if r[k].0 == r[k].1 { i(r[k].0) } else { Interval::from_bounds(r[k].0, r[k].1) };
        let Ok(b) = catch_unwind(AssertUnwindSafe(|| joined::<Interval>(iv(0), iv(1), iv(2), iv(3), iv(4), *zone, *part, *order))) else { println!("{what} part {part} order {order} | BOX SETUP"); continue };
        let at = |f: f64| { let v = |k: usize| r[k].0 + (r[k].1 - r[k].0) * f; catch_unwind(AssertUnwindSafe(|| joined::<f64>(v(0), v(1), v(2), v(3), v(4), *zone, *part, *order))).ok() };
        let m: Vec<_> = [0.5, 0., 0.03, 0.2, 0.8, 1.].map(at).into_iter().collect();
        let Some(w) = &m[0] else { println!("{what} part {part} order {order} | MEMBER SETUP"); continue };
        let certifies = b.open.is_empty() && w.open.is_empty() && b.record == w.record;
        let differ: Vec<_> = m.iter().map(|x| x.as_ref().map_or("setup".to_string(), |x| if x.said == w.said && x.record == w.record { "same".into() } else { format!("{} open {}", x.said, x.open.len()) })).collect();
        let bad = certifies && differ.iter().any(|x| x != "same" && x != "setup");
        if bad { for x in m.iter().flatten() { let d: Vec<_> = x.record.iter().zip(&w.record).filter(|(a, b)| a != b).take(3).collect(); println!("DIFF {} against {}: {d:?}", x.record.len(), w.record.len()); } }
        let rec = if b.record == w.record { "same" } else { "PARTED" };
        println!("{}{what} part {part} order {order} | box {} open {:?} | witness {} open {:?} | record {rec} | {} | members {differ:?}", if bad { "BAD " } else { "" }, b.said, first(&b.open), w.said, first(&w.open), if certifies { "CERTIFIES" } else { "-" });
    }).unwrap(); });
}
fn first(v: &[String]) -> (usize, Vec<String>) { let mut u = v.to_vec(); u.sort(); u.dedup(); (v.len(), u) }
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    if args[1] == "box" { return boxes(); }
    let (from, n): (u64, u64) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let next = std::sync::atomic::AtomicU64::new(from);
    let begun = std::time::Instant::now();
    std::thread::scope(|s| for _ in 0..std::env::var("JOBS").ok().and_then(|s| s.parse().ok()).unwrap_or(4) { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if k >= from + n || begun.elapsed().as_secs() > std::env::var("SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(45) { break; }
        println!("{}", catch_unwind(AssertUnwindSafe(|| if args[1] == "step" { step(k) } else { elbow(k) })).unwrap_or_else(|e| format!("elbow {k} | SETUP panic {}", e.downcast_ref::<String>().map(|s| s.chars().take(90).collect::<String>().replace('\n', " ")).unwrap_or_default())));
    }).unwrap(); });
}
