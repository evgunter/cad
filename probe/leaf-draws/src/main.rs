#![allow(clippy::all, missing_docs, unused)]
use geom_core::{Interval, Point3, Real, Tol, Vec3};
use topo::Body;
use topo::FinishedBody;
type Boxed = geom_core::Sym<Interval>;
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
    /// in [lo, hi], short decimal or full mantissa
    fn c(&mut self, lo: f64, hi: f64, short: bool) -> f64 { let x = lo + self.u() * (hi - lo); if short { (x * 1e3).round() / 1e3 } else { x } }
}
#[derive(Clone, Debug)]
struct Draw { half: f64, sq: [(f64, f64); 4], h: f64, kind: usize, op: usize, base: (f64, f64, f64), cut: (f64, f64, f64, f64, f64), cut2: f64, other: [f64; 6], short: bool, turn: f64 }
fn draw(r: &mut R) -> Draw {
    let short = r.n(2) == 0;
    let s = [1.0, 1.0, 10.0, 50.0][r.n(4)];
    let j = 0.2 * s;
    let sq = [(r.c(-j, j, short), r.c(-j, j, short)), (s + r.c(-j, j, short), r.c(-j, j, short)), (s + r.c(-j, j, short), s + r.c(-j, j, short)), (r.c(-j, j, short), s + r.c(-j, j, short))];
    let sq = if r.n(3) == 0 { let (a, b) = (sq[2].0, sq[2].1); [(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)] } else { sq };
    let h = r.c(0.5, 1.5, short) * s;
    let far = [0.0, 0.0, 5.0, 200.0][r.n(4)];
    let level = r.n(2) == 0;
    Draw { half: 10f64.powf(-6.0 + 4.0 * r.u()), sq, h, kind: r.n(7), op: r.n(5),
        base: (r.c(-far, far, short), r.c(-far, far, short), r.c(-far, far, short)),
        cut: (r.c(0.3, 0.7, short) * s, r.c(0.3, 0.7, short) * s, r.c(0.4, 0.6, short) * h, if level { 0.0 } else { r.c(-0.25, 0.25, short) }, if level { 0.0 } else { r.c(-0.25, 0.25, short) }),
        cut2: r.c(0.35, 0.65, short) * s,
        other: [r.c(0.2, 0.4, short) * s, r.c(0.6, 1.4, short) * s, r.c(0.25, 0.4, short) * s, r.c(0.6, 0.7, short) * s, r.c(0.3, 0.6, short) * h, r.c(0.8, 1.4, short) * h],
        short, turn: if r.n(2) == 0 { 0.0 } else { r.c(-0.7, 0.7, short) } }
}

struct Stage { name: &'static str, verdicts: Vec<geom_core::k_stats::Verdict>, names: Vec<geom_core::k_stats::Mark>, open: Vec<(String, bool)>, err: Option<String> }
fn stage<R>(log: &mut Vec<Stage>, name: &'static str, f: impl FnOnce() -> Result<R, String>) -> Option<R> {
    let (out, rec) = geom_core::k_stats::detached(f);
    let r = rec.recorded();
    // Every channel by name: one that the kernel adds stops the build here.
    let geom_core::k_stats::Recorded { verdicts: _, escalations: _, marks } = r;
    let names = standing(marks);
    let open = r.escalations.iter().map(|e| (format!("{}", e.predicate()), topo::clearance::sliver(&e.source).is_some())).collect();
    let (out, err) = match out { Ok(o) => (Some(o), None), Err(e) => (None, Some(e)) };
    log.push(Stage { name, verdicts: r.verdicts.clone(), names, open, err });
    out
}
/// The names of the candidates that stand, which a tree with PR 10267
/// compares beside the verdicts (`VerdictRow::standing`).
#[cfg(feature = "names")]
fn standing(marks: &[geom_core::k_stats::Mark]) -> Vec<geom_core::k_stats::Mark> { marks.iter().copied().filter(geom_core::k_stats::Mark::stands).collect() }
#[cfg(not(feature = "names"))]
fn standing(_: &[geom_core::k_stats::Mark]) -> Vec<geom_core::k_stats::Mark> { Vec::new() }
fn e(e: &dyn core::fmt::Debug) -> String { format!("{e:?}").chars().take(300).collect() }
macro_rules! draw_at { ($B:ty, $d:expr, $t:expr, $tol:expr) => {{
    use topo::test_support as fx;
    type B = $B;
    let (d, t, tol): (&Draw, B, Tol) = ($d, $t, $tol);
    let k = <B as Real>::from_f64;
    let mut log = Vec::<Stage>::new();
    let zero = k(0.0);
    let (c, s) = if d.kind == 2 { (t + k(d.turn)).sin_cos() } else { k(d.turn).sin_cos() };
    let (s, c) = (c, s);
    let place = |x: B, y: B, z: B| {
        let (x, y) = if d.turn == 0.0 && d.kind != 2 { (x, y) } else { (x * c - y * s, x * s + y * c) };
        Point3::new(x + k(d.base.0) + if d.kind == 4 { t } else { zero }, y + k(d.base.1), z + k(d.base.2))
    };
    let prism = |sq: [(f64, f64); 4], z: (f64, f64), moves: bool, what: &str| {
        let mut body = Body::<B>::new();
        fx::prism_ops(&mut body, &sq, z, |x, y, zz| {
            let i = sq.iter().position(|&q| q == (x, y)).unwrap();
            let (mut bx, by, mut bz) = (k(x), k(y), k(zz));
            if moves && d.kind == 0 && i == 2 { bx = bx + t; }
            if moves && d.kind == 1 && (i == 1 || i == 2) { bx = bx + t; }
            if moves && d.kind == 3 && zz == z.1 { bz = bz + t; }
            place(bx, by, bz)
        }, fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut body, tol);
        fx::finished(what, body, tol)
    };
    let body = stage(&mut log, "operand", || Ok(prism(d.sq, (0.0, d.h), true, "prism"))).unwrap();
    let o = d.other;
    let other = if d.op >= 2 { stage(&mut log, "operand2", || Ok(prism([(o[0], o[2]), (o[1], o[2]), (o[1], o[3]), (o[0], o[3])], (o[4], o[5]), false, "other"))) } else { None };
    let at = place(k(d.cut.0), k(d.cut.1), k(d.cut.2) + if d.kind == 5 { t } else { zero });
    let nx = if d.kind == 6 { k(d.cut.3) + t } else { k(d.cut.3) };
    let cut = |b: &<B as topo::AtRestPolicy>::Finished, at, n| topo::split(b, &fx::split_plane(at, n, tol), tol);
    match d.op {
        0 | 1 => {
            if let Some(r) = stage(&mut log, "split1", || cut(&body, at, Vec3::new(nx, k(d.cut.4), k(1.0))).map_err(|x| e(&x))) {
                if d.op == 1 {
                    if let Some(low) = r.below.body() {
                        let at = place(k(d.cut2), k(d.cut2), zero);
                        stage(&mut log, "split2", || cut(low, at, Vec3::new(k(1.0), k(d.cut.4), nx)).map_err(|x| e(&x)));
                    } else { stage::<()>(&mut log, "split2", || Err("no below".into())); }
                }
            }
        }
        2 => { stage(&mut log, "union", || topo::union(&body, other.as_ref().unwrap(), tol).map_err(|x| e(&x))); }
        3 => { stage(&mut log, "subtract", || topo::subtract(&body, other.as_ref().unwrap(), tol).map_err(|x| e(&x))); }
        _ => {
            if let Some(r) = stage(&mut log, "subtract", || topo::subtract(&body, other.as_ref().unwrap(), tol).map_err(|x| e(&x))) {
                if let topo::BooleanResult::Body(u) = r { stage(&mut log, "sub+split", || cut(&u.body, at, Vec3::new(nx, k(d.cut.4), k(1.0))).map_err(|x| e(&x))); }
                else { stage::<()>(&mut log, "sub+split", || Err("empty".into())); }
            }
        }
    }
    log
}} }
/// The control: the review of PR 10137's flush block.
macro_rules! control_at { ($B:ty, $op:expr, $t:expr, $tol:expr) => {{
    use topo::test_support as fx;
    type B = $B;
    let (op, t, tol): (usize, B, Tol) = ($op, $t, $tol);
    let k = <B as Real>::from_f64;
    let mut log = Vec::<Stage>::new();
    let block = |p: [(f64, f64); 4], moves: bool| {
        let mut body = Body::<B>::new();
        fx::prism_ops(&mut body, &p, (0.0, 1.0), |x, y, z| {
            let i = p.iter().position(|&q| q == (x, y)).unwrap();
            let px = if moves && (i == 1 || i == 2) { k(x) + t } else { k(x) };
            Point3::new(px + k(0.3), k(y) + k(0.7), k(z) + k(0.1))
        }, fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut body, tol);
        fx::finished("block", body, tol)
    };
    let a = stage(&mut log, "operand", || Ok(block([(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)], true))).unwrap();
    let b = stage(&mut log, "operand2", || Ok(block([(0.375, 0.2), (1.5, 0.2), (1.5, 1.5), (0.375, 1.5)], false))).unwrap();
    match op {
        0 => { stage(&mut log, "union", || topo::union(&a, &b, tol).map_err(|x| e(&x))); }
        1 => { stage(&mut log, "intersect", || topo::intersect(&a, &b, tol).map_err(|x| e(&x))); }
        _ => { stage(&mut log, "subtract", || topo::subtract(&a, &b, tol).map_err(|x| e(&x))); }
    }
    log
}} }
/// The names' own control: two finished blocks in one body, the second at
/// height `up`, read by the validation searches. At 1 they touch, and the
/// record must name what stands; at 1.5 they are clear.
macro_rules! contact_at { ($B:ty, $up:expr, $t:expr, $tol:expr) => {{
    use topo::test_support as fx;
    type B = $B;
    let (up, t, tol): (f64, B, Tol) = ($up, $t, $tol);
    let k = <B as Real>::from_f64;
    let mut log = Vec::<Stage>::new();
    let block = |p: [(f64, f64); 4], z: (f64, f64), moves: bool| {
        let mut body = Body::<B>::new();
        fx::prism_ops(&mut body, &p, z, |x, y, z| {
            let i = p.iter().position(|&q| q == (x, y)).unwrap();
            Point3::new(if moves && (i == 1 || i == 2) { k(x) + t } else { k(x) }, k(y), k(z))
        }, fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut body, tol);
        fx::finished("block", body, tol)
    };
    let a = stage(&mut log, "operand", || Ok(block([(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)], (0.0, 1.0), true))).unwrap();
    let b = stage(&mut log, "operand2", || Ok(block([(0.375, 0.2), (1.5, 0.2), (1.5, 0.8), (0.375, 0.8)], (up, up + 1.0), false))).unwrap();
    let mut both: Body<B> = (*a).clone();
    topo::graft_disjoint_all_keyed(&mut both, &b).unwrap();
    // A contact with no record is refused: what is asked here is the record.
    stage(&mut log, "searches", || { let _ = topo::validate_pseudomanifold(&both, &Default::default(), tol); Ok(()) });
    log
}} }
fn over(half: f64, f: impl FnOnce(Boxed) -> Vec<Stage>) -> Vec<Stage> {
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    let retry = if std::env::var_os("NO_RETRY").is_some() { geom_core::SymRetry::none() } else { geom_core::SymRetry { bits: std::env::var("RING").ok().map(|b| b.parse().unwrap()), ..geom_core::SymRetry::kept_atom() } };
    let (out, counts) = geom_core::sym::with_session_retry(budget, geom_core::SymRules::shipped(), retry, || f(Boxed::param_over(geom_core::ParamSymbol::new(0xe7), Interval::from_bounds(-half, half), -half, half)));
    if std::env::var_os("COUNTS").is_some() { println!("{counts:?}"); }
    out
}
/// The drive's rule (`editor_core::drive::classify_replay`): in order, a
/// stage's first escalation, then a failure with none; then the records equal.
fn leaf(boxed: &[Stage], point: &[Stage], operands: bool) -> String {
    let keep = |s: &&Stage| operands || !s.name.starts_with("operand");
    for s in boxed.iter().filter(keep) {
        if let Some((p, sliver)) = s.open.first() { return format!("OPEN {} {p}{}", s.name, if *sliver { " sliver" } else { "" }); }
        if s.err.is_some() { return format!("FAILED {}", s.name); }
    }
    let (a, b): (Vec<&Stage>, Vec<&Stage>) = (boxed.iter().filter(keep).collect(), point.iter().filter(keep).collect());
    for (x, y) in a.iter().zip(&b) {
        if x.verdicts != y.verdicts {
            let i = x.verdicts.iter().zip(&y.verdicts).position(|(p, q)| p != q);
            return match i { Some(i) => { let (p, q) = (&x.verdicts[i], &y.verdicts[i]); format!("PARTS {} box {} {:?} point {} {:?}", x.name, p.predicate, p.sign, q.predicate, q.sign) } None => format!("PARTS {} length {} {}", x.name, x.verdicts.len(), y.verdicts.len()) };
        }
        if x.names != y.names {
            let i = x.names.iter().zip(&y.names).position(|(p, q)| p != q);
            return match i { Some(i) => format!("NAMES {} box {:?} point {:?}", x.name, x.names[i], y.names[i]), None => format!("NAMES {} length {} {}", x.name, x.names.len(), y.names.len()) };
        }
    }
    if a.len() != b.len() { return "PARTS stages".into(); }
    "CERTIFIES".into()
}
fn says(half: f64, b: impl FnOnce(Boxed) -> Vec<Stage> + Send, p: impl FnOnce() -> Vec<Stage> + Send) -> String {
    std::thread::scope(|s| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, move || {
        let guard = |f: Box<dyn FnOnce() -> Vec<Stage> + '_>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok();
        let Some(point) = guard(Box::new(p)) else { return "ops=NOPOINT | leaf=NOPOINT | all=NOPOINT".to_owned() };
        if point.iter().any(|s| s.err.is_some()) { return "ops=NOPOINT | leaf=NOPOINT | all=NOPOINT".to_owned(); }
        let open: usize = point.iter().map(|s| s.open.len()).sum();
        let Some(boxed) = guard(Box::new(move || over(half, b))) else { return "ops=PANIC | leaf=PANIC | all=PANIC".to_owned() };
        let ops = boxed.iter().find_map(|s| s.err.as_ref().map(|e| format!("{} {}", s.name, e.chars().take(90).collect::<String>()))).unwrap_or("OK".into());
        format!("ops={ops} | leaf={} | all={} | names={} | pointopen {open}", leaf(&boxed, &point, false), leaf(&boxed, &point, true), point.iter().map(|s| s.names.len()).sum::<usize>())
    }).unwrap().join().unwrap()).replace('\n', " ")
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    if a[1] == "control" {
        for op in 0..3 { println!("CONTROL {op} | {}", says(1e-4, move |t| control_at!(Boxed, op, t, tol), move || control_at!(f64, op, 0.0, tol))); }
        for up in [1.0, 1.5] { println!("CONTACT {up} | {}", says(1e-4, move |t| contact_at!(Boxed, up, t, tol), move || contact_at!(f64, up, 0.0, tol))); }
        return;
    }
    let (seed, count): (u64, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..20 { r.u(); }
    for i in 0..count {
        let d = draw(&mut r);
        let d = &d;
        let t0 = std::time::Instant::now();
        let said = says(d.half, |t| draw_at!(Boxed, d, t, tol), || draw_at!(f64, d, 0.0, tol));
        // `MEMBERS`: a certified draw's record is each member's too.
        let mut said = said;
        if std::env::var_os("MEMBERS").is_some() && said.contains("leaf=CERTIFIES") {
            let logs: Vec<Vec<Stage>> = std::thread::scope(|s| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || [0.0, -1.0, -0.61, -0.23, 0.17, 0.5, 0.83, 1.0].iter().map(|k| draw_at!(f64, d, d.half * k, tol)).collect()).unwrap().join().unwrap());
            let same = logs[1..].iter().filter(|l| leaf(l, &logs[0], false) == "CERTIFIES").count();
            said = format!("{said} | members {same} of 7");
        }
        println!("RUN {seed} {i} op{} kind{} half {:.1e} | {said} | secs {:.3}", d.op, d.kind, d.half, t0.elapsed().as_secs_f64());
    }
}
