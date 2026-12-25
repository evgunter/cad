//! Plates with an L, C or square outline and one to three star-shaped holes of 3 to 7 lobes, cut by a plane.
//! For each body: the split at f64 (sum of the halves against the whole, both at rest), and over a box by the drive's rule.
#![allow(clippy::all, missing_docs, unused)]
use geom_core::{Interval, Point2, Point3, Real, Tol, Vec3};
type Boxed = geom_core::Sym<Interval>;
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
    fn c(&mut self, lo: f64, hi: f64) -> f64 { lo + self.u() * (hi - lo) }
}
#[derive(Clone, Debug)]
struct Draw { loops: Vec<Vec<(f64, f64)>>, o: (f64, f64, f64), n: (f64, f64, f64), half: f64, moves: (usize, usize), tie: bool }
fn draw(r: &mut R) -> Draw {
    let outer = match r.n(3) {
        0 => vec![(-6.0, -4.0), (6.0, -4.0), (6.0, 4.0), (-6.0, 4.0)],
        1 => vec![(-6.0, -4.0), (6.0, -4.0), (6.0, r.c(2.1, 2.6)), (r.c(-2.0, 2.0), 2.4), (r.c(-2.0, 2.0) - 0.5, 7.0), (-6.0, 7.0)],
        _ => { let (a, b) = (r.c(-5.0, -3.0), r.c(-5.0, -3.0)); vec![(-6.0, -4.0), (8.0, -4.0), (8.0, 8.0), (-6.0, 8.0), (a, 5.0), (6.0, 5.0), (6.0, 2.6), (b, 2.6), (-6.0, 3.0)] }
    };
    let mut loops = vec![outer];
    for h in 0..1 + r.n(3) {
        let (cx, cy, k) = (-3.9 + 3.9 * h as f64, r.c(-1.2, 0.2), 3 + r.n(5));
        let turn = r.c(0.0, 6.28);
        let mut l: Vec<(f64, f64)> = (0..2 * k).map(|i| { let a = turn + 3.14159265 * i as f64 / k as f64; let d = if i % 2 == 0 { r.c(1.2, 1.9) } else { r.c(0.2, 0.9) }; (cx + d * a.cos(), cy + d * a.sin()) }).collect();
        l.reverse();
        loops.push(l);
    }
    let n = match r.n(5) { 0 => (2.0, 1.0, r.c(-1.0, 1.0)), 1 => (2.0, 1.0, 0.5), 2 => (r.c(-0.3, 0.3), 1.0, r.c(-0.3, 0.3)), 3 => (r.c(0.6, 1.4), -1.0, 0.0), _ => (0.0, 1.0, r.c(-0.3, 0.3)) };
    let moves = { let l = r.n(loops.len()); (l, r.n(loops[l].len())) };
    Draw { loops, o: (r.c(-4.0, 4.0), r.c(-1.7, 0.7), 0.5), n, half: 10f64.powf(r.c(-6.0, -3.0)), moves, tie: n.0 == 2.0 }
}
/// The most times one hole is crossed by the plane's line on the plate's floor or top.
fn crossed(d: &Draw) -> (usize, usize) {
    let (mut most, mut twice) = (0, 0);
    for z in [0.0, 1.0] { let mut here = 0; for l in &d.loops[1..] {
        let s = |p: (f64, f64)| (p.0 - d.o.0) * d.n.0 + (p.1 - d.o.1) * d.n.1 + (z - d.o.2) * d.n.2 > 0.0;
        let k = (0..l.len()).filter(|&i| s(l[i]) != s(l[(i + 1) % l.len()])).count(); most = most.max(k); if k >= 4 { here += 1; }
    } twice = twice.max(here); }
    (most, twice)
}
struct Stage { name: &'static str, verdicts: Vec<geom_core::k_stats::Verdict>, open: Vec<(String, bool)>, err: Option<String> }
fn stage<R>(log: &mut Vec<Stage>, name: &'static str, f: impl FnOnce() -> Result<R, String>) -> Option<R> {
    let (out, rec) = geom_core::k_stats::detached(f);
    let r = rec.recorded();
    let open = r.escalations.iter().map(|e| (format!("{}", e.predicate()), topo::clearance::sliver(&e.source).is_some())).collect();
    let (out, err) = match out { Ok(o) => (Some(o), None), Err(e) => (None, Some(e)) };
    log.push(Stage { name, verdicts: r.verdicts.clone(), open, err });
    out
}
fn short(e: &dyn core::fmt::Debug) -> String { format!("{e:?}").chars().take_while(|c| *c != '{').take(90).collect() }
fn plane_of<T: Real + geom_core::Decide>(d: &Draw, t: Tol) -> topo::SplitPlane<T> {
    let k = T::from_f64;
    topo::test_support::split_plane(Point3::new(k(d.o.0), k(d.o.1), k(d.o.2)), Vec3::new(k(d.n.0), k(d.n.1), k(d.n.2)).normalize(), t)
}
macro_rules! at { ($B:ty, $d:expr, $t:expr, $tol:expr, $keep:expr) => {{
    type B = $B; let (d, t, tol): (&Draw, B, Tol) = ($d, $t, $tol); let k = <B as Real>::from_f64;
    let mut log = Vec::<Stage>::new();
    let body = stage(&mut log, "operand", || {
        let loops = d.loops.iter().enumerate().map(|(i, l)| profile::test_support::bulge_loop(l.iter().enumerate().map(|(j, &(x, y))| (Point2::new(if (i, j) == d.moves { k(x) + t } else { k(x) }, k(y)), k(0.0))).collect())).collect();
        Ok(sweep::test_support::finished("a plate", sweep::test_support::extruded(profile::SketchPlane::<B>::xy(), loops, k(1.0), tol), tol))
    }).unwrap();
    let r = stage(&mut log, "split", || topo::split(&body, &plane_of::<B>(d, tol), tol).map_err(|e| short(&e)));
    $keep(&body, r);
    log
}} }
fn leaf(b: &[Stage], p: &[Stage]) -> String {
    for s in &b[1..] { if let Some((p, sliver)) = s.open.first() { return format!("OPEN {p}"); } if let Some(e) = &s.err { return format!("FAILED {e}"); } }
    for (x, y) in b[1..].iter().zip(&p[1..]) { if x.verdicts != y.verdicts { return match x.verdicts.iter().zip(&y.verdicts).find(|(p, q)| p != q) { Some((p, q)) => format!("PARTS box {} {:?} f64 {} {:?}", p.predicate, p.sign, q.predicate, q.sign), None => "PARTS length".into() }; } }
    "CERTIFIES".into()
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    
    let t = Tol::witness();
    let (seed, count, boxed): (u64, usize, bool) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a.get(3).is_some());
    for i in count..count + 1 {
        let mut r = R((seed * 1_000_003 + i as u64).wrapping_mul(0x9E3779B97F4A7C15) | 1);
        for _ in 0..20 { r.u(); }
        let mut d = draw(&mut r); if let Ok(f) = std::env::var("SHRINK") { d.half *= f.parse::<f64>().unwrap(); } let d = &d;
        let (most, rings) = crossed(d);
        let s = std::thread::scope(|s| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let ok = profile::Profile::new(profile::SketchPlane::<f64>::xy(), d.loops.iter().map(|l| profile::test_support::bulge_loop(l.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect())).collect()).validate(t).is_ok();
            if !ok { return "NOBODY".to_string(); }
            let mut said = String::new();
            let point = at!(f64, d, 0.0, t, |b: &topo::AtRestBody<f64>, r: Option<topo::SplitResult<f64>>| {
                let vol = |b: &topo::AtRestBody<f64>| topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)).unwrap().enclosure.volume;
                if let Some(r) = r {
                    let parts: Vec<_> = [&r.above, &r.below].into_iter().filter_map(|p| p.body()).collect();
                    let sum: f64 = parts.iter().map(|b| vol(b)).sum();
                    let rest = parts.iter().all(|b| topo::validate_geometric(b, t).is_ok());
                    said = format!("{} {:?}", if (sum - vol(b)).abs() < 1e-6 && rest { "RIGHT" } else { "WRONG" }, parts.iter().map(|b| (format!("{:.6}", vol(b)), b.faces().count(), b.edges().count(), b.vertices().count())).collect::<Vec<_>>());
                }
            });
            if let Some(e) = &point[1].err { said = format!("REFUSES {e}"); }
            if boxed && point[1].err.is_none() {
                let b = geom_core::sym::with_session_retry(geom_core::SymBudget { max_terms: 4096, max_degree: 128 }, geom_core::SymRules::shipped(), geom_core::SymRetry::kept_atom(), || {
                    let p = Boxed::param_over(geom_core::ParamSymbol::new(0xe7), Interval::from_bounds(-d.half, d.half), -d.half, d.half);
                    at!(Boxed, d, p, t, |_: &_, _| {})
                }).0;
                said = format!("{said} | {} | err {:?} | open {:?}", leaf(&b, &point), b[1].err, b[1].open);
            }
            said
        })).unwrap_or("PANIC".into())).unwrap().join().unwrap());
        println!("rings {seed} {i} most{most} lobed{rings} loops{} {} | {s}", d.loops.len(), if d.tie { "tie" } else { "-" });
    }
}
