//! review draws
use super::{Caps, Reading};
use crate::spline_trim::{Piece, Rect, Trim, bezier_cells};
use geom::NurbsSurface;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::spline::KnotVector;
use geom_core::test_support::members::{Draw, band};
use geom_core::{Decide, Interval, Point3, Tol};

/// at + k p for each number
#[derive(Clone, Debug)]
pub struct Pose {
    pub ku: (usize, Vec<f64>),
    pub kv: (usize, Vec<f64>),
    pub c: Vec<[(f64, f64); 3]>,
    pub w: Vec<f64>,
    pub q: [(f64, f64); 3],
    pub trim: Vec<[(f64, f64); 2]>,
    pub periodic: bool,
}
fn knots(p: usize, inner: &[f64]) -> KnotVector {
    let e = |x: f64| core::iter::repeat_n(x, p + 1);
    KnotVector::clamped(e(0.0).chain(inner.iter().copied()).chain(e(1.0)).collect(), p).unwrap()
}
fn n<S: Decide<Value = S>>((a, k): (f64, f64), p: S) -> S {
    if k == 0.0 { S::from_f64(a) } else { S::from_f64(a) + S::from_f64(k) * p }
}
impl Pose {
    pub fn still(&self) -> NurbsSurface<f64> { self.chart(0.0) }
    pub fn chart<S: Decide<Value = S>>(&self, p: S) -> NurbsSurface<S> {
        // the numbers of the control by index: held through fixture_at in f64
        let count = self.c.len();
        let ids = (0..count).map(|i| { let b = 1000.0 + 3.0 * i as f64; Point3::new(b, b + 1.0, b + 2.0) }).collect();
        let base = NurbsSurface::new(knots(self.ku.0, &self.ku.1), knots(self.kv.0, &self.kv.1), ids, self.w.clone()).unwrap();
        base.fixture_at(|x: f64| {
            if x >= 1000.0 { let i = x as usize - 1000; n(self.c[i / 3][i % 3], p) } else { S::from_f64(x) }
        })
    }
    pub(crate) fn parts<S: Decide<Value = S>>(&self, p: S) -> (Vec<[S; 3]>, Rect, [S; 2], [Option<S>; 2]) {
        (self.trim.iter().map(|&[u, v]| [n(u, p), n(v, p), S::from_f64(1.0)]).collect(), Rect { u: (0.0, 1.0), v: (0.0, 1.0) }, [S::from_f64(0.0); 2], [self.periodic.then(|| S::from_f64(1.0)), None])
    }
    pub fn query<S: Decide<Value = S>>(&self, p: S) -> Point3<S> { Point3::new(n(self.q[0], p), n(self.q[1], p), n(self.q[2], p)) }
    pub fn read<S: Decide<Value = S>>(&self, p: S) -> Reading {
        let b = band(Tol::witness());
        let chart = self.chart(p);
        let at: Vec<[S; 3]> = self.trim.iter().map(|&[u, v]| [n(u, p), n(v, p), S::from_f64(1.0)]).collect();
        let run = (0..at.len()).map(|i| Piece::segment(at[i], at[(i + 1) % at.len()])).collect();
        let unit = Rect { u: (0.0, 1.0), v: (0.0, 1.0) };
        let z = S::from_f64(0.0);
        let per = [self.periodic.then(|| S::from_f64(1.0)), None];
        let trim = Trim::from_pieces(run, unit, [z; 2], per, Caps::READ.pieces).unwrap();
        let cells = bezier_cells(&chart).unwrap();
        let q = Point3::new(n(self.q[0], p), n(self.q[1], p), n(self.q[2], p));
        super::asked(|| super::carrier_walk(&chart, &cells, q, b, Caps { cells: CELLS.load(core::sync::atomic::Ordering::Relaxed), pieces: Caps::READ.pieces }, super::Tried::default(), |r| trim.place(&cells, r, b)))
    }
}
pub fn logged(f: impl FnOnce() -> Reading) -> (Reading, Recorded) { let b = Bracket::open(); let r = f(); (r, b.finish()) }
/// kind and foot
pub fn key(r: &Reading) -> (&'static str, Option<(u64, u64)>) {
    match r {
        Reading::In(f) => ("in", Some((f.uv.0.to_bits(), f.uv.1.to_bits()))),
        Reading::Out => ("out", None),
        Reading::OffCarrier => ("off", None),
        Reading::Unsettled(_) => ("?", None),
    }
}
/// the public reading on a body
pub fn read_body<T: Decide>(b: &crate::Body<T>, f: crate::FaceKey, q: Point3<T::Value>) -> (Reading, Recorded) {
    let l = b.proven_face(f).expect_described();
    let chart = l.spline_chart().unwrap();
    logged(|| super::read(b, f, chart, q, band(Tol::witness())))
}
/// cap
pub static CELLS: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(600);
/// at f64
pub fn read_f(b: &crate::Body<f64>, f: crate::FaceKey, q: Point3<f64>) -> (Reading, Recorded) { read_body(b, f, q) }
/// over a box
pub fn read_i(b: &crate::Body<Interval>, f: crate::FaceKey, q: Point3<Interval>) -> (Reading, Recorded) { read_body(b, f, q) }
/// point in solid
pub fn pis_f(b: &crate::Body<f64>, s: crate::SolidKey, q: Point3<f64>) -> (String, Recorded) { let k = Bracket::open(); let r = crate::point_in_solid_of(b, s, q, band(Tol::witness()), Tol::witness()); (format!("{r:?}"), k.finish()) }
/// point in solid
pub fn pis_i(b: &crate::Body<Interval>, s: crate::SolidKey, q: Point3<Interval>) -> (String, Recorded) { let k = Bracket::open(); let r = crate::point_in_solid_of(b, s, q, band(Tol::witness()), Tol::witness()); (format!("{r:?}"), k.finish()) }
/// a drawn pose, and the half width
pub fn draw(d: &mut Draw) -> (Pose, f64, usize) {
    let eps = Tol::witness().eps();
    let share = |d: &mut Draw| (d.word() % 1_000_003) as f64 / 1_000_003.0;
    let size = d.pick(&[1.0, 0.01, 200.0 * eps, 400.0 * eps, 400.0 * eps, 1000.0 * eps, 4000.0 * eps]);
    let kind = d.pick(&[0usize, 1, 2, 3, 4, 5, 6, 7]);
    let gap = d.pick(&[0.0, 0.3, 0.9, 1.5, 3.0, 5.0, 9.0, 12.0]) * eps;
    let at = |x: f64, y: f64, z: f64| [(x, 0.0), (y, 0.0), (z, 0.0)];
    let s = size;
    let mut row = |xs: &[(f64, f64)]| -> Vec<[(f64, f64); 3]> {
        xs.iter().flat_map(|&(x, z)| [at(x, 0.0, z), at(x, s, z)]).collect()
    };
    let one = |n: usize| vec![1.0; n];
    let mut periodic = false;
    let (ku, kv, c, w): (_, _, Vec<[(f64, f64); 3]>, _) = match kind {
        // level
        0 => ((1, vec![]), (1, vec![]), row(&[(0.0, 0.0), (s, 0.0)]), one(4)),
        // rational, curved
        1 => ((2, vec![]), (1, vec![]), row(&[(0.0, 0.0), (0.5 * s, 0.3 * s), (s, 0.1 * s)]), vec![1.0, 1.25, 0.7, 1.1, 1.0, 0.9]),
        // creased
        2 => ((1, vec![0.4]), (1, vec![]), row(&[(0.0, 0.0), (0.5 * s, 0.3 * s), (s, 0.0)]), one(6)),
        // folded
        3 => ((1, vec![0.4]), (1, vec![]), row(&[(0.0, 0.0), (s, 0.5 * gap), (0.0, gap)]), one(6)),
        // folded, rational, smooth
        4 => ((2, vec![0.5]), (1, vec![]), row(&[(0.0, 0.0), (s, 0.0), (s, gap), (0.0, gap)]), vec![1.0, 1.0, 0.8, 1.2, 1.1, 0.9, 1.0, 1.0]),
        // closed in u: a square tube, creased
        5 => { periodic = d.pick(&[true, false]);
               ((1, vec![0.25, 0.5, 0.75]), (1, vec![]), row(&[(0.0, 0.0), (s, 0.0), (s, s), (0.0, s), (0.0, 0.0)]), one(10)) }
        // a pole at u = 0
        6 => { let mut c = row(&[(0.0, 0.0), (0.5 * s, 0.1 * s), (s, 0.1 * s)]); c[1] = c[0]; ((2, vec![]), (1, vec![]), c, one(6)) }
        // folded three sheets
        _ => ((1, vec![0.3, 0.6]), (1, vec![]), row(&[(0.0, 0.0), (s, 0.0), (0.0, gap), (s, gap)]), one(8)),
    };
    let half = d.pick(&[1e-6, 1e-3, 0.03, 0.03, 0.1, 0.3, 1.0]) * eps;
    let mut pose = Pose { ku, kv, c, w, q: at(0.0, 0.0, 0.0), trim: vec![], periodic };
    let (u0, u1) = d.pick(&[(0.2, 0.8), (0.1, 0.45), (0.55, 0.9), (0.375, 0.75)]);
    let (v0, v1) = d.pick(&[(0.3, 0.7), (0.05, 0.95), (0.5, 0.9)]);
    // where q is
    let chart = pose.still();
    let lvl = d.pick(&[1u32, 2, 3, 5, 8]);
    let cells = 1u64 << lvl;
    let grid = |d: &mut Draw| ((d.word() % cells) as f64 + 0.5) / cells as f64;
    let metric = |u: f64, v: f64, along_u: bool| {
        let h = 1e-4; let (a, b) = if along_u { (chart.eval(u, v), chart.eval((u + h).min(1.0), v)) } else { (chart.eval(u, v), chart.eval(u, (v + h).min(1.0))) };
        ((b - a).norm() / h).max(1e-300)
    };
    let how = d.pick(&[0, 0, 1, 1, 1, 2, 3]);
    let (u, v) = match how {
        // at a middle
        0 => (grid(d), grid(d)),
        // about the trim's edge
        1 => { let e = d.pick(&[u0, u1]); let vv = v0 + (v1 - v0) * share(d);
               let g = d.pick(&[-1.0, 1.0]) * d.pick(&[0.0, 0.9, 5.0, 9.0, 9.9, 10.0, 10.1, 11.0, 12.0, 15.0, 19.0, 21.0]) * eps * (1.0 + 0.1 * share(d));
               ((e + g / metric(e, vv, true)).clamp(0.0, 1.0), vv) }
        2 => { let e = d.pick(&[v0, v1]); let uu = u0 + (u1 - u0) * share(d);
               let g = d.pick(&[-1.0, 1.0]) * d.pick(&[0.0, 0.9, 5.0, 9.0, 9.9, 10.0, 10.1, 11.0, 12.0, 15.0, 19.0, 21.0]) * eps * (1.0 + 0.1 * share(d));
               (uu, (e + g / metric(uu, e, false)).clamp(0.0, 1.0)) }
        _ => (share(d), share(d)),
    };
    let on = chart.eval(u, v);
    let up = d.pick(&[-1.0, 1.0]) * d.pick(&[0.0, 0.0, 0.3, 0.3, 0.6, 0.9, 0.98, 1.05, 10.5, 12.0]) * eps * (1.0 + 0.02 * share(d));
    let side = d.pick(&[0.0, 0.0, 0.7, 0.95, 1.0, 1.3, 5.0]) * eps * (1.0 + 0.02 * share(d));
    pose.q = at(on.x + d.pick(&[0.0, side]), on.y + d.pick(&[0.0, side]), on.z + up);
    pose.trim = vec![at(u0, v0, 0.0), at(u1, v0, 0.0), at(u1, v1, 0.0), at(u0, v1, 0.0)].into_iter().map(|p| [p[0], p[1]]).collect();
    // what moves
    let signs = |d: &mut Draw| [(); 3].map(|()| d.pick(&[0.0, 1.0, -1.0, 0.4]));
    let moves = d.pick(&[0, 1, 2, 3, 4, 5]);
    if moves == 0 || moves == 3 { let k = signs(d); for i in 0..3 { pose.q[i].1 = k[i]; } }
    if moves == 1 || moves == 3 { let k = signs(d); for c in &mut pose.c { for i in 0..3 { c[i].1 = k[i]; } } }
    if moves == 2 || moves == 4 { for c in &mut pose.c { let k = signs(d); for i in 0..3 { c[i].1 = k[i]; } } }
    if moves == 4 || moves == 5 { for t in &mut pose.trim { let k = signs(d); t[0].1 = k[0] / size; t[1].1 = k[1] / size; } }
    (pose, half, kind)
}
#[derive(Default, Debug)]
pub struct Got { pub clean: [usize; 3], pub open: usize, pub unsettled: usize, pub wrong: usize, pub refused: usize, pub foot: usize, pub cert: usize, pub parted_open: usize, pub term_wrong: usize, pub shown: Vec<String> }
/// draws
pub fn run(seed: u64, count: usize, secs: u64) -> Got {
    let mut d = Draw(seed);
    let mut got = Got::default();
    let t0 = std::time::Instant::now();
    for i in 0..count {
        if t0.elapsed().as_secs() > secs { println!("stopped at {i}"); break; }
        let (pose, half, kind) = draw(&mut d);
        let (b, log) = logged(|| pose.read(Interval::from_bounds(-half, half)));
        let k = key(&b);
        let extra: Vec<f64> = (0..3).map(|_| ((d.word() % 1_000_003) as f64 / 500_001.5 - 1.0) * half).collect();
        let ps: Vec<f64> = [0.0, -half, half, 0.5 * half, -0.5 * half].into_iter().chain(extra).collect();
        if k.0 == "?" {
            got.unsettled += 1;
            // a refusal called final has no member that answers
            if log.escalations.iter().all(|e| e.source.terminal_sliver) && !log.escalations.is_empty() {
                let any: Vec<_> = ps.iter().map(|&p| key(&pose.read(p))).filter(|m| m.0 != "?").collect();
                if !any.is_empty() { got.term_wrong += 1; if got.shown.len() < 12 { got.shown.push(format!("FINAL kind {kind} half {half:e} {any:?} {pose:?}")); } }
            }
            continue;
        }
        let open = log.left_open().any();
        if open { got.open += 1; assert!(k.0 == "in"); }
        else { got.clean[["off", "out", "in"].iter().position(|x| *x == k.0).unwrap()] += 1; }
        let mids = key(&pose.read(0.0)) == k;
        let mut hit = false;
        for &p in &ps {
            let m = key(&pose.read(p));
            if m == k { continue; }
            if open { got.parted_open += 1; continue; }
            let what = if m.0 == "?" { got.refused += 1; "REFUSED" } else if m.0 != k.0 { got.wrong += 1; "WRONG" } else { got.foot += 1; "FOOT" };
            if !hit && got.shown.len() < 12 { got.shown.push(format!("{what} kind {kind} box {k:?} member {p:e} of ±{half:e}: {m:?} {:?} mid alike {mids} {pose:?}", pose.read(p))); }
            hit = true;
        }
        got.cert += usize::from(hit && mids);
    }
    got
}

/// the base's reading of a body over a box: answer, whether open
pub fn base_i(b: &crate::Body<Interval>, f: crate::FaceKey, q: Point3<Interval>) -> (String, bool) {
    use crate::spline_region_base as o;
    let l = b.proven_face(f).expect_described();
    let k = Bracket::open();
    let r = o::read(b, f, l.spline_chart().unwrap(), q, band(Tol::witness()));
    (format!("{r:?}").chars().take(60).collect(), k.finish().left_open().any())
}
/// the base's walk of a pose over a box: whether open
pub fn base_pose(pose: &Pose, p: Interval) -> (String, bool) {
    use crate::spline_region_base as o;
    let k = Bracket::open();
    let r = o::review_walk(pose, p);
    (format!("{r:?}").chars().take(60).collect(), k.finish().left_open().any())
}
/// a cell that the box stops at
pub fn stops() {
    let e = Tol::witness().eps();
    let (s1, w) = (240.64, 102.4);
    let at = |x: f64, y: f64, z: f64| [(x * e, 0.0), (y * e, 1.0), (z * e, 0.0)];
    let pose = Pose { ku: (1, vec![0.5]), kv: (1, vec![]), c: vec![at(0.0, 0.0, 0.0), at(0.0, w, 0.0), at(s1, 0.0, 0.0), at(s1, w, 0.0), at(s1, 0.0, -3.0 * s1), at(s1, w, -3.0 * s1)], w: vec![1.0; 6],
        q: [((s1 + 0.8) * e, 0.0), (51.3 * e, 0.0), (0.0, 0.0)], trim: [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)].iter().map(|&(u, v)| [(u, 0.0), (v, 0.0)]).collect(), periodic: false };
    CELLS.store(8192, core::sync::atomic::Ordering::Relaxed);
    let half = 0.025 * e;
    let (b, log) = logged(|| pose.read(Interval::from_bounds(-half, half)));
    println!("STOPS box {b:?} open {}", log.left_open().any());
    println!("  base {:?}", base_pose(&pose, Interval::from_bounds(-half, half)));
    for p in [-half, 0.0, half] { println!("  member {p:e} {:?} same foot {}", pose.read(p), key(&pose.read(p)) == key(&b)); }
}
/// a refusal called final
pub fn finals() {
    let e = Tol::witness().eps();
    let k = Tol::witness();
    let esc = band(k).escalate() / e;
    let at = |x: f64, y: f64, z: f64| [(x * e, 0.0), (y * e, 0.0), (z * e, 1.0)];
    let l = 1000.0;
    let pose = Pose { ku: (1, vec![0.5]), kv: (1, vec![]), c: vec![at(-l, 0.0, l), at(-l, l, l), at(0.0, 0.0, 0.0), at(0.0, l, 0.0), at(l, 0.0, 0.0), at(l, l, 0.0)], w: vec![1.0; 6],
        q: [(0.6 * esc * e, 0.0), (510.0 * e, 0.0), (esc * e, 0.0)], trim: [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)].iter().map(|&(u, v)| [(u, 0.0), (v, 0.0)]).collect(), periodic: false };
    CELLS.store(8192, core::sync::atomic::Ordering::Relaxed);
    let over = |lo: f64, hi: f64| logged(|| pose.read(Interval::from_bounds(lo * e, hi * e)));
    let (b, log) = over(-0.3, 0.3);
    println!("FINALS box {b:?}\n  record {:?}", log.escalations.iter().map(|x| (x.source.predicate, x.source.terminal_sliver)).collect::<Vec<_>>());
    println!("  part {:?}  member {:?}", over(-0.3, -0.1).0, pose.read(-0.2));
}
