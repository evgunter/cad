//! PR 11902: main's `parted_allowing` against the head's, at `f64` and over boxes, and a box's record against its members'.
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session;
use geom_core::{Band, Decide, Interval, ParamSymbol, Point2, Point3, RigidMotion, Sign, Sym, SymBudget, Tol, UnitVec3, Vec3};
use std::collections::BTreeMap;
use std::sync::Mutex;
use topo::hunt11902::{answered_by, read};
use topo::{Body, FaceKey};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn n(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T { xs[self.n(xs.len())] }
}
trait S: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes {}
impl<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes> S for T {}

#[derive(Clone, Debug)]
struct Shape { kind: usize, a: f64, b: f64, h: f64, turn: Option<f64> }
#[derive(Clone, Debug)]
struct Pose { axis: [f64; 3], angle: f64, dir: [f64; 3], at: f64, base: [f64; 3], slide: [f64; 3], spin: f64, grow: f64 }

fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn c<T: S>(x: f64) -> T { T::from_f64(x) }
fn build<T: S>(s: &Shape, k: T) -> Option<Body<T>> {
    let p = |x: f64, y: f64, b: f64| (Point2::new(c::<T>(x) * k, c::<T>(y)), c::<T>(b));
    let (a, b, h) = (s.a, s.b, s.h);
    let verts = match s.kind {
        0 => vec![p(0.0, 0.0, 0.0), p(a, 0.0, 0.0), p(a, h, 0.0), p(0.0, h, 0.0)],
        1 => vec![p(a, 0.0, 0.0), p(a + b, 0.0, 0.0), p(a + b, h, 0.0), p(a, h, 0.0)],
        2 => vec![p(0.0, 0.0, 0.0), p(a, 0.0, 0.0), p(a + b, h, 0.0), p(0.0, h, 0.0)],
        3 => { let q = |y: f64, b: f64| (Point2::new(T::zero(), c::<T>(y) * k), c::<T>(b)); vec![q(-a, 1.0), q(a, 0.0)] }
        4 => { let (r, m) = (c::<T>(a + b * 1.3), c::<T>(b * 0.6) * k); vec![(Point2::new(r - m, T::zero()), T::one()), (Point2::new(r + m, T::zero()), T::one())] }
        _ => {
            let tol = Tol::witness();
            let l: Vec<(f64, f64)> = if s.kind == 5 { vec![(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)] } else { vec![(0.0, 0.0), (a + b, 0.0), (a + b, b), (b, b), (b, a + b), (0.0, a + b)] };
            let l = l.into_iter().map(|(x, y)| (Point2::new(c::<T>(x) * k, c::<T>(y)), T::zero())).collect();
            return Some(sweep::test_support::extruded(profile::SketchPlane::xy(), vec![profile::test_support::bulge_loop(l)], c(h), tol));
        }
    };
    let rev = s.turn.map_or(sweep::Revolution::Full, |t| sweep::Revolution::Partial(c(t)));
    sweep::test_support::try_revolved_about_y_at(verts, rev, Tol::witness()).ok()
}
fn v<T: S>(x: [f64; 3]) -> Vec3<T> { Vec3::new(c(x[0]), c(x[1]), c(x[2])) }
fn placed<T: S>(s: &Shape, p: &Pose, at: f64, t: T) -> Option<Body<T>> {
    let body = build(s, T::one() + t * c(p.grow))?;
    let axis = UnitVec3::new(v::<T>(p.axis), geom_core::test_support::StandIn::Reading, band()).ok()?;
    let by = v::<T>(p.base) + v::<T>(p.dir) * c(at) + v::<T>(p.slide) * t;
    let m = RigidMotion::rotation_about_axis(Point3::origin(), axis, c::<T>(p.angle) + t * c(p.spin)).ok()?.translated(by).ok()?;
    topo::transform_rigid(&body, &m).ok()
}
type Open = Vec<(String, bool)>;
#[derive(Clone, Debug, PartialEq)]
struct Left { ans: Option<bool>, said: Vec<(String, Sign)>, open: Open, stage: u8 }
fn ask<T: S>(main: bool, own: bool, x: (&Body<T>, FaceKey), y: (&Body<T>, FaceKey), axes: &[UnitVec3<T>]) -> Left {
    let br = Bracket::open();
    let ans = read(main, own, x, y, axes);
    let run = br.finish();
    Left { ans, stage: if main { 0 } else { answered_by() },
        said: run.verdicts.iter().map(|v| (v.predicate.to_string(), v.sign)).collect(),
        open: run.escalations.iter().map(|e| (e.predicate().to_string(), e.source.terminal_sliver)).collect() }
}
fn axes<T: S>(on: bool) -> Vec<UnitVec3<T>> { if on { vec![UnitVec3::exact_x(), UnitVec3::exact_y(), UnitVec3::exact_z()] } else { vec![] } }
#[derive(Default)]
struct Tally { n: BTreeMap<String, u64>, eg: BTreeMap<String, Vec<String>> }
impl Tally {
    fn add(&mut self, k: impl Into<String>) { *self.n.entry(k.into()).or_default() += 1; }
    fn eg(&mut self, k: impl Into<String>, e: impl FnOnce() -> String) { let k = k.into(); let v = self.eg.entry(k.clone()).or_default(); if v.len() < 2 { v.push(e()); } self.add(k); }
}
fn session<R>(f: impl FnOnce() -> R) -> R { with_session(SymBudget { max_terms: 256, max_degree: 16 }, f).0 }
fn shape(r: &mut Rng) -> Shape { Shape { kind: r.n(7), a: r.r(0.2, 0.9), b: r.r(0.1, 0.6), h: r.r(0.2, 1.5), turn: if r.n(3) == 0 { None } else { Some(r.r(0.5, 3.6)) } } }
fn dir(r: &mut Rng) -> [f64; 3] { match r.n(4) { 0 => r.pick(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]]), _ => { let w = [r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)]; let n = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt().max(1e-3); w.map(|x| x / n) } } }

fn boxed<T: S>(t: &mut Tally, tag: &str, p: &str, bodies: Option<(&Body<T>, &Body<T>)>, pairs: &[(FaceKey, FaceKey)], own: bool, ax: bool, members: &[(Body<f64>, Body<f64>)]) {
    let Some((a, b)) = bodies else { t.add(format!("{tag} box unbuilt")); return };
    let (axs, axm) = (axes::<T>(ax), axes::<f64>(ax));
    for &(fa, fb) in pairs {
        if !a.faces().any(|(k, _)| k == fa) || !b.faces().any(|(k, _)| k == fb) { t.add("key lost"); continue }
        let (o, n) = (ask(true, own, (a, fa), (b, fb), &axs), ask(false, own, (a, fa), (b, fb), &axs));
        t.add(format!("{tag} box pairs"));
        let kinds = || format!("{:?}/{:?}", a.face_surface(fa).map(|s| s.kind()), b.face_surface(fb).map(|s| s.kind()));
        if o.ans != n.ans { t.eg(format!("!! {tag} ANSWER MOVED"), || format!("{p} {} {o:?} {n:?}", kinds())); }
        if !n.open.is_empty() && o.open.is_empty() { t.eg(format!("!! {tag} CERTIFICATE LOST"), || format!("{p} {} {o:?} {n:?}", kinds())); }
        if n.open.is_empty() && !o.open.is_empty() { t.add(format!("{tag} certificate gained")); }
        if !n.open.is_empty() && n.ans == Some(true) { t.eg(format!("?? {tag} apart by stage {} with something open", n.stage), || format!("{p} {} {n:?}", kinds())); }
        let ms: Vec<Left> = members.iter().map(|(ma, mb)| ask(false, own, (ma, fa), (mb, fb), &axm)).collect();
        if n.open.is_empty() {
            for m in &ms {
                t.add(format!("{tag} members: box by {} member by {}", n.stage, m.stage));
                if (m.ans, &m.said) != (n.ans, &n.said) || !m.open.is_empty() {
                    t.eg(format!("!! {tag} MEMBER PARTS box {:?} member {:?} open {}", n.ans, m.ans, m.open.len()), || {
                        let mm: Vec<_> = members.iter().map(|(ma, mb)| ask(true, own, (ma, fa), (mb, fb), &axm)).map(|l| (l.ans, l.open.len())).collect();
                        format!("{p} {} box {n:?} member {m:?}\n   MAIN box {o:?}\n   MAIN members {mm:?}\n   HEAD members {:?}", kinds(), ms.iter().map(|m| (m.ans, m.stage)).collect::<Vec<_>>()) });
                    t.add(format!("   of which main's box leaves {} open", if o.open.is_empty() { "nothing" } else { "something" }));
                    if ms.iter().any(|x| x.ans == n.ans) { t.eg(format!("!!! {tag} MEMBERS OF ONE BOX DIFFER"), || format!("{p} {} box {n:?} main {o:?} {:?}", kinds(), ms.iter().map(|m| (m.ans, m.stage)).collect::<Vec<_>>())); }
                }
            }
        } else if n.open.iter().any(|(_, last)| *last) && n.ans != Some(true) {
            let was = o.open.first().is_some_and(|(_, l)| *l);
            t.add(format!("{tag} final (main's first final {was})"));
            if ms.iter().any(|m| m.open.is_empty()) { t.eg(format!("?? {tag} final though a member decides (main's first final {was})"), || format!("{p} {} box {n:?} main {:?} members {:?}", kinds(), o.open, ms.iter().map(|m| (m.ans, m.open.len())).collect::<Vec<_>>())); }
        } else { t.add(format!("{tag} open")); }
    }
}
/// 0 both, 1 `f64` alone, 2 plain intervals, 3 symbolic.
static WHAT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WIDTH: Mutex<Option<f64>> = Mutex::new(None);
fn case(seed: u64, t: &mut Tally) {
    let mut r = Rng(seed);
    let (sa, sb) = (shape(&mut r), shape(&mut r));
    let (own, ax) = (r.n(2) == 0, r.n(3) == 0);
    let coax = r.n(3) == 0;
    let mut p = Pose { axis: dir(&mut r), angle: match r.n(5) { 0 | 1 => 0.0, 2 => r.pick(&[1e-9, 5e-9, 1e-7, 1e-6, 1e-4]), 3 => core::f64::consts::FRAC_PI_2, _ => r.r(0.0, 6.0) }, dir: dir(&mut r), at: 0.0,
        base: if coax { [0.0; 3] } else { [r.r(-0.5, 0.5), r.r(-0.5, 0.5), r.r(-0.5, 0.5)] }, slide: dir(&mut r), spin: 0.0, grow: 0.0 };
    if r.n(3) == 0 { p.spin = r.r(-1.0, 1.0); }
    if r.n(3) == 0 { p.grow = r.r(-1.0, 1.0); }
    if r.n(4) == 0 { p.slide = [0.0; 3]; if p.spin == 0.0 && p.grow == 0.0 { p.grow = 1.0 } }
    let Some(a) = build::<f64>(&sa, 1.0) else { t.add("unbuilt"); return };
    let Some(b0) = placed::<f64>(&sb, &p, 0.0, 0.0) else { t.add("unbuilt"); return };
    let (fas, fbs): (Vec<_>, Vec<_>) = (a.faces().map(|x| x.0).collect(), b0.faces().map(|x| x.0).collect());
    let one = (r.pick(&fas), r.pick(&fbs));
    let axm = axes::<f64>(ax);
    // The least offset along `dir` at which the pair is shown apart, by halving.
    let apart = |s: f64| placed::<f64>(&sb, &p, s, 0.0).is_some_and(|b| read(true, own, (&a, one.0), (&b, one.1), &axm) == Some(true));
    let near = r.n(5) != 0;
    if near && !apart(0.0) && apart(4.0) { let (mut lo, mut hi) = (0.0, 4.0); for _ in 0..44 { let m = 0.5 * (lo + hi); if apart(m) { hi = m } else { lo = m } } p.at = hi + r.pick(&[0.0, 1e-12, -1e-12, -1e-9, -3e-9, -9e-9, 1e-9, 1e-8, 1e-7, -1e-6, 1e-5, 1e-3, 1e-2, -1e-2]); t.add("placed at the edge"); } else if !near { p.at = r.r(0.0, 1.5); }
    let Some(b) = placed::<f64>(&sb, &p, p.at, 0.0) else { return };
    let mut pairs: Vec<_> = vec![one];
    for &x in &fas { for &y in &fbs { if (x, y) != one && pairs.len() < 16 && r.n(3) == 0 { pairs.push((x, y)); } } }
    let text = format!("seed {seed} own {own} ax {ax} {sa:?} {sb:?} {p:?}");
    for (x, y) in fas.iter().flat_map(|&x| fbs.iter().map(move |&y| (x, y))) {
        let (o, n) = (ask(true, own, (&a, x), (&b, y), &axm), ask(false, own, (&a, x), (&b, y), &axm));
        t.add(format!("f64 pairs {:?} by {}", n.ans, n.stage));
        if o.ans != n.ans { t.eg("!! f64 ANSWER MOVED", || format!("{text} {o:?} {n:?}")); }
        if n.open.is_empty() && !o.open.is_empty() { t.add("f64 certificate gained"); }
        if !n.open.is_empty() && o.open.is_empty() { t.eg("!! f64 CERTIFICATE LOST", || format!("{text} {o:?} {n:?}")); }
        if n.open.is_empty() && n.ans.is_some() && n.said.len() != 1 { t.eg("!! f64 not one entry", || format!("{text} {n:?}")); }
        if n.ans.is_none() && n.open.is_empty() { t.eg("?? f64 None and nothing left", || format!("{text} main {o:?}")); }
    }
    let kind = WHAT.load(std::sync::atomic::Ordering::Relaxed);
    if kind == 1 { return }
    let w = r.pick(&[1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.05, 0.1]);
    let w = WIDTH.lock().unwrap().unwrap_or(w);
    let mut ts = vec![-w, w, 0.0];
    for _ in 0..4 { ts.push(r.r(-w, w)); }
    let members: Vec<_> = ts.iter().filter_map(|&m| Some((a.clone(), placed::<f64>(&sb, &p, p.at, m)?))).collect();
    let text = format!("w {w:e} {text}");
    let boxes = r.n(3) == 0;
    if kind == 2 || (kind == 0 && boxes) {
        let iv = Interval::from_bounds(-w, w);
        let ab = build::<Interval>(&sa, c(1.0)).zip(placed(&sb, &p, p.at, iv));
        boxed(t, "Interval", &text, ab.as_ref().map(|(a, b)| (a, b)), &pairs, own, ax, &members);
    } else {
        session(|| {
            let x = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("t")), Interval::from_bounds(-w, w), -w, w);
            let ab = build::<Sym<Interval>>(&sa, c(1.0)).zip(placed(&sb, &p, p.at, x));
            boxed(t, "Sym", &text, ab.as_ref().map(|(a, b)| (a, b)), &pairs, own, ax, &members);
        });
    }
}
fn main() {
    let arg = |i: usize| std::env::args().nth(i).and_then(|a| a.parse::<u64>().ok());
    if let Some(w) = std::env::args().nth(6) { *WIDTH.lock().unwrap() = w.parse().ok(); }
    let (from, secs) = (arg(1).unwrap_or(1), arg(2).unwrap_or(50));
    if let Some(m) = arg(3) { topo::hunt11902::MODE.store(m as u8, std::sync::atomic::Ordering::Relaxed); } else { topo::hunt11902::MODE.store(0, std::sync::atomic::Ordering::Relaxed); }
    WHAT.store(arg(4).unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
    let threads = arg(5).unwrap_or(4);
    std::panic::set_hook(Box::new(|_| {}));
    let next: &'static _ = Box::leak(Box::new(std::sync::atomic::AtomicU64::new(from)));
    let all: &'static _ = Box::leak(Box::new(Mutex::new(Tally::default())));
    let busy: &'static _ = Box::leak(Box::new(Mutex::new(BTreeMap::<u64, std::time::Instant>::new())));
    for _ in 0..threads { std::thread::Builder::new().stack_size(64 << 20).spawn(move || loop {
        let mut t = Tally::default();
        let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        busy.lock().unwrap().insert(seed, std::time::Instant::now());
        if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(seed, &mut t))) {
            let e = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            t.eg("panicked", || format!("{seed}: {}", e.chars().take(200).collect::<String>()));
        }
        t.add("cases");
        busy.lock().unwrap().remove(&seed);
        let mut all = all.lock().unwrap();
        for (k, n) in t.n { *all.n.entry(k).or_default() += n; }
        for (k, e) in t.eg { let v = all.eg.entry(k).or_default(); v.extend(e); v.truncate(2); }
    }).unwrap(); }
    std::thread::sleep(std::time::Duration::from_secs(secs));
    for (s, t) in busy.lock().unwrap().iter() { println!("running at the deadline: seed {s} for {:?}", t.elapsed()); }
    let all = all.lock().unwrap();
    for (k, n) in &all.n { println!("{n:9} {k}"); }
    for (k, e) in &all.eg { for e in e { println!("\n== {k}\n{e}"); } }
    std::process::exit(0);
}
