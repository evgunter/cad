//! Review probe: boxes read with the window as it is and as it was, each
//! judged against its members, on more than a count of points.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, unused)]
use super::*;
use crate::curve_pair::pose::window::OLD_WINDOW;
use geom_core::test_support::RawEnds;
use geom_core::{Dual, DualInterval, Real};
use std::sync::atomic::Ordering;

fn env(k: &str, d: f64) -> f64 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }
fn hit<T: Real>(h: &Hit<T>) -> char { match h { Hit::On { .. } => 'I', Hit::End(SpanEnd::Start) => 'S', Hit::End(SpanEnd::Stop) => 'E' } }

/// A reading in full: each point's names and kind, its place, what is open.
#[derive(Clone, Debug)]
struct Rich { ok: bool, said: Vec<String>, at: Vec<[(f64, f64); 3]>, open: Vec<String>, verdicts: Vec<String>, fault: String, und: bool }
impl Rich {
    fn clean(&self) -> bool { self.ok && self.open.is_empty() && !self.und }
    fn tag(&self) -> &'static str { if !self.ok { "refused" } else if self.clean() { "clean" } else { "open" } }
}
trait Ends: StoresFoot { fn ends(&self) -> (f64, f64); }
impl Ends for f64 { fn ends(&self) -> (f64, f64) { (*self, *self) } }
impl Ends for Interval { fn ends(&self) -> (f64, f64) { (self.lo(), self.hi()) } }
impl Ends for DualInterval { fn ends(&self) -> (f64, f64) { (self.value.lo(), self.value.hi()) } }
impl Ends for Sym<Interval> { fn ends(&self) -> (f64, f64) { (f64::NEG_INFINITY, f64::INFINITY) } }

fn rich<T: Ends>(p: &Pair, by: T, how: By) -> Rich {
    let k = T::from_f64;
    let [a, b] = p.arcs;
    let (ca, cb) = (a.at(p.way, by), b.at(Vec3::new(0.0, 0.0, 0.0), k(0.0)));
    let (a, b) = (Span::new(&ca, (k(a.span.0), k(a.span.1))), Span::new(&cb, (k(b.span.0), k(b.span.1))));
    let bracket = geom_core::k_stats::Bracket::open();
    let met = match how {
        By::Meet => meet(&a, &b, band()),
        By::OtherFirst => { let (arm, found, ends) = ends_read((&a, &b), band()); by_either_way(arm, (&a, &b), [true, false], (&found, &ends), band()) }
        By::Alone { other } => read_alone((&a, &b), &Way::new(other), band()),
    };
    let rec = bracket.finish();
    let mut r = Rich { ok: met.is_ok(), said: vec![], at: vec![], open: rec.escalations.iter().map(|e| e.predicate().to_string()).collect(), verdicts: rec.verdicts.iter().map(|v| format!("{}:{:?}", v.predicate, v.sign)).collect(), fault: String::new(), und: false };
    match met {
        Ok(m) => {
            r.und = m.undecided.is_some();
            let mut all: Vec<_> = m.points.iter().map(|q| {
                let kind = match q.kind { MeetingKind::Crossing => 'X', MeetingKind::Touch { .. } => 'T', MeetingKind::AtEnd => 'e', MeetingKind::Along => 'A', MeetingKind::Undecided => 'U' };
                (format!("{}{}{kind}{}", hit(&q.on_a), hit(&q.on_b), if m.shared.is_some() { "s" } else { "" }), [q.point.x.ends(), q.point.y.ends(), q.point.z.ends()])
            }).collect();
            all.sort_by(|x, y| x.partial_cmp(y).unwrap());
            for (s, p) in all { r.said.push(s); r.at.push(p); }
        }
        Err(e) => r.fault = format!("{:?}", e.fault).chars().take(80).collect(),
    }
    r
}

/// Two conics through a common point across two planes, the first a short arc
/// about it: the pair of the first review and its neighbours.
fn crossing(rng: &mut fuzz::Rng) -> (Pair, f64) {
    let p = unit(rng) * rng.log_uniform(0.01, 10.0);
    let arc = |rng: &mut fuzz::Rng, n: Vec3<f64>, len: (f64, f64)| {
        let ra = rng.log_uniform(0.03, 30.0);
        let b = (rng.below(3) == 0).then(|| ra * rng.range(0.2, 0.999));
        let u = { let (x, y) = n.orthonormal_basis(); let f = rng.range(-PI, PI); x * f.cos() + y * f.sin() };
        let t = rng.range(-PI, PI);
        let c = p - u * (ra * t.cos()) - n.cross(u) * (b.unwrap_or(ra) * t.sin());
        Arc { c, n, u, a: ra, b, span: (t - len.0, t + len.1) }
    };
    let (na, nb) = (unit(rng), unit(rng));
    let len = rng.log_uniform(1e-5, 0.5);
    let near = [(len, len), (0.0, len), (len, 0.0), (len, len * rng.log_uniform(1e-3, 1.0))][rng.below(4)];
    let long = (rng.log_uniform(1e-3, 3.0), rng.log_uniform(1e-3, 3.0));
    let a = arc(rng, na, near);
    let mut b = arc(rng, nb, long);
    // Off the point by none, by a share of the short arc, or by more than it.
    let off = [0.0, rng.range(-1.0, 1.0), rng.range(-8.0, 8.0)][rng.below(3)] * len * a.a;
    b.c = b.c + unit(rng) * off;
    let w = len * a.a * rng.log_uniform(1e-4, 4.0);
    let tangent = (a.n.cross(p - a.c)).normalize();
    let way = [tangent, a.n, unit(rng)][rng.below(3)];
    let arcs = if rng.below(2) == 0 { [a, b] } else { [b, a] };
    (Pair { arcs, way }, w)
}

fn width(rng: &mut fuzz::Rng, pair: &Pair) -> f64 {
    let least = (pair.arcs.iter()).fold(f64::MAX, |l, a| l.min(a.b.unwrap_or(a.a)));
    (rng.log_uniform(1e-5, 1e3) * band().escalate()).min(0.05 * least)
}

fn sym(p: &Pair, w: f64) -> Rich {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let read = || rich::<Sym<Interval>>(p, Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-w, w), -w, w), By::Meet);
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
}

/// What members say against a clean box: the first that differs, and how.
fn against(p: &Pair, w: f64, bx: &Rich, n: usize, rng: &mut fuzz::Rng) -> (Vec<Rich>, BTreeMap<&'static str, String>) {
    let mut ds = vec![-w, w, 0.0];
    for _ in 0..n { ds.push(rng.range(-w, w)); }
    let mut wrong = BTreeMap::new();
    let mut ms = vec![];
    for d in ds {
        let m = rich::<f64>(p, d, By::Meet);
        let ends_open = p.ends_open(d);
        let what = if ends_open { "ends open at the member" }
            else if !m.ok { "member refuses" }
            else if m.said.len() != bx.said.len() { "count" }
            else if m.said != bx.said { "names or kind" }
            else if !m.open.is_empty() { "member open" }
            else if m.at.iter().zip(&bx.at).any(|(x, y)| x.iter().zip(y).any(|(x, y)| x.0 < y.0 - 1e-9 || x.0 > y.1 + 1e-9)) { "place" }
            else if m.verdicts != bx.verdicts { "verdicts" }
            else { "" };
        if !what.is_empty() { wrong.entry(what).or_insert_with(|| format!("{d:e}: {m:?}")); }
        ms.push(m);
    }
    (ms, wrong)
}

#[test]
#[ignore = "review probe"]
fn rev2_population() {
    let (seed, n, kind, lane) = (env("P_SEED", 1.0) as u64, env("P_N", 100.0) as u64, env("P_KIND", 2.0) as usize, env("P_LANE", 0.0) as usize);
    let mut c: BTreeMap<String, usize> = BTreeMap::new();
    let mut ex: BTreeMap<String, String> = BTreeMap::new();
    for i in 0..n {
        let mut rng = fuzz::Rng::from_seed(seed * 1_000_003 + i);
        let (pair, w) = match kind { 0 => { let p = drawn(&mut rng); let w = width(&mut rng, &p); (p, w) } 1 => { let p = drawn_through_a_chord(&mut rng); let w = width(&mut rng, &p); (p, w) } _ => crossing(&mut rng) };
        let over = Interval::from_bounds(-w, w);
        let read = |old: bool| {
            OLD_WINDOW.store(old, Ordering::Relaxed);
            let r = match lane { 0 => rich::<Interval>(&pair, over, By::Meet), 1 => sym(&pair, w), _ => rich::<DualInterval>(&pair, Dual::variable(over), By::Meet) };
            OLD_WINDOW.store(false, Ordering::Relaxed);
            r
        };
        let (old, new) = (read(true), read(false));
        let key = |k: String| k;
        *c.entry(format!("A old {:7} new {:7}", old.tag(), new.tag())).or_default() += 1;
        for (name, bx) in [("old", &old), ("new", &new)] {
            if !bx.clean() { continue; }
            let (_, wrong) = against(&pair, w, bx, 5, &mut fuzz::Rng::from_seed(i));
            for (what, e) in wrong {
                let k = format!("B {name} clean {}, {what}", if bx.said.is_empty() { "none" } else { "some" });
                *c.entry(k.clone()).or_default() += 1;
                let n = c[&k];
                if n <= 3 { ex.insert(format!("{k} #{n}"), format!("i {i} w {w:e}\n   BOX {bx:?}\n   MEM {e}")); }
            }
        }
        if old.tag() != new.tag() || old.said != new.said {
            let (ms, _) = against(&pair, w, &old, 40, &mut fuzz::Rng::from_seed(i));
            let agree = ms.iter().all(|m| m.clean() && m.said == old.said);
            let any = ms.iter().any(|m| m.ok && m.said != old.said);
            let k = format!("C moved {} -> {}: {}", old.tag(), new.tag(), if agree { "every member clean as the old box (a price)" } else if any { "a member answers otherwise (mended)" } else { "a member open or refused" });
            *c.entry(k.clone()).or_default() += 1;
            let n = c[&k];
            if n <= 3 { ex.insert(format!("{k} #{n}"), format!("i {i} w {w:e} {} {:?}\n   {pair:?}", new.fault, new.open)); }
        }
        if lane == 0 && old.clean() && !new.clean() && env("P_SPLIT", 0.0) > 0.0 {
            // What splitting makes of a box that the mend opened.
            let (mut todo, mut leaves, mut left) = (vec![(-w, w, 0u32)], 0usize, 0.0f64);
            let (mut other, mut deep) = (false, 0);
            while let Some((lo, hi, k)) = todo.pop() {
                let r = rich::<Interval>(&pair, Interval::from_bounds(lo, hi), By::Meet);
                leaves += 1;
                if r.clean() { other |= r.said != old.said; continue; }
                deep = deep.max(k);
                if k == 8 { left += (hi - lo) / (2.0 * w); continue; }
                let m = 0.5 * (lo + hi); todo.push((lo, m, k + 1)); todo.push((m, hi, k + 1));
            }
            let k = if left == 0.0 { format!("D split: all closes, {}", if other { "a part otherwise" } else { "all as the old box" }) } else { format!("D split 8 deep: {} left open{}", if left < 0.02 { "under 2%" } else if left < 0.2 { "under 20%" } else { "over 20%" }, if other { ", a part otherwise" } else { ", the rest as the old box" }) };
            *c.entry(k.clone()).or_default() += 1;
            *c.entry("D reads in all".into()).or_default() += leaves;
            ex.entry(k).or_insert_with(|| format!("i {i} w {w:e} {pair:?}"));
        }
        if lane == 1 && i % 20 == 0 { println!("at {i} {c:?}"); }
    }
    for (k, v) in &c { println!("{v:7} {k}"); }
    for (k, v) in &ex { println!("== {k}\n   {}", v.chars().take(1500).collect::<String>()); }
}

/// The hand-made pair of the first review at three lanes, now and as it was.
#[test]
#[ignore = "review probe"]
fn rev2_hand() {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let arc = |c, n, span| Arc { c, n, u: x, a: 1.0, b: None, span };
    for len in [0.003, 0.01, 0.03, 0.1] {
        for w in [1e-3, 0.02, 0.05, 0.15] {
            for swap in [false, true] {
                let (s, l) = (arc(Vec3::new(0.0, 0.0, 0.0), z, (-len, len)), arc(x * 2.0, y, (PI - 1.0, PI + 1.0)));
                let p = Pair { arcs: if swap { [l, s] } else { [s, l] }, way: y };
                for old in [true, false] {
                    OLD_WINDOW.store(old, Ordering::Relaxed);
                    let over = Interval::from_bounds(-w, w);
                    let (i, d, y) = (rich::<Interval>(&p, over, By::Meet), rich::<DualInterval>(&p, Dual::variable(over), By::Meet), sym(&p, w));
                    OLD_WINDOW.store(false, Ordering::Relaxed);
                    let say = |r: &Rich| format!("{} {} {:?} {}", r.tag(), r.said.len(), r.open.iter().map(|o| o.rsplit("::").next().unwrap()).collect::<Vec<_>>(), r.fault.rsplit("::").next().unwrap());
                    println!("len {len} w {w} swap {swap} {}: I[{}] D[{}] S[{}]", if old { "old" } else { "new" }, say(&i), say(&d), say(&y));
                }
            }
        }
    }
}

/// The members that the drawn row passes for the way the box closed by, and
/// what more could be asked of them.
#[test]
#[ignore = "review probe"]
fn rev2_passed() {
    let (seed, n) = (env("P_SEED", 1.0) as u64, env("P_N", 100.0) as u64);
    let mut c: BTreeMap<String, usize> = BTreeMap::new();
    let mut ex: BTreeMap<String, String> = BTreeMap::new();
    for i in 0..n {
        let mut rng = fuzz::Rng::from_seed(seed * 1_000_003 + i);
        let p = if i % 2 == 0 { drawn(&mut rng) } else { drawn_through_a_chord(&mut rng) };
        let w = width(&mut rng, &p);
        let over = Interval::from_bounds(-w, w);
        let bx = rich::<Interval>(&p, over, By::Meet);
        if !bx.clean() { continue; }
        let first = rich::<Interval>(&p, over, By::Alone { other: false });
        let by_other = !first.ok;
        *c.entry(format!("closed, by the {}", if by_other { "other way" } else { "first" })).or_default() += 1;
        for d in [-w, w, 0.0, rng.range(-w, w), rng.range(-w, w)] {
            if p.ends_open(d) { *c.entry("member passed: its ends open".into()).or_default() += 1; let m = rich::<f64>(&p, d, By::Meet); let k = format!("   of them: member {}, count {}", m.tag(), if m.said.len() == bx.said.len() { "same" } else { "OTHER" }); *c.entry(k).or_default() += 1; continue; }
            let m = rich::<f64>(&p, d, By::Meet);
            let it = rich::<f64>(&p, d, By::Alone { other: by_other });
            let clause = by_other && m.ok && !m.open.is_empty();
            let mut note = |k: String, r: &Rich| { *c.entry(k.clone()).or_default() += 1; ex.entry(k).or_insert_with(|| format!("i {i} w {w:e} d {d:e}\n   BOX {bx:?}\n   MEM {r:?}")); };
            if clause {
                note("PASSED by the new clause".into(), &m);
                note(format!("PASSED: by its own first way says {}", if m.said == bx.said { "the same names and kind" } else { "OTHER names or kind" }), &m);
                note(format!("PASSED: by the box's way {} names {} verdicts {}", it.tag(), if it.said == bx.said { "same" } else { "OTHER" }, if it.verdicts == bx.verdicts { "same" } else { "OTHER" }), &it);
            } else {
                note(format!("held: {} names {} verdicts {}", m.tag(), if m.said == bx.said { "same" } else { "OTHER" }, if m.verdicts == bx.verdicts { "same" } else { "OTHER" }), &m);
            }
            for (who, r) in [("own", &m), ("box's way", &it)] {
                if r.ok && r.said == bx.said && r.at.iter().zip(&bx.at).any(|(x, y)| x.iter().zip(y).any(|(x, y)| x.0 < y.0 - 1e-9 || x.0 > y.1 + 1e-9)) { note(format!("PLACE outside the box's: {who}"), r); }
            }
        }
    }
    for (k, v) in &c { println!("{v:7} {k}"); }
    for (k, v) in &ex { println!("== {k}\n   {}", v.chars().take(1800).collect::<String>()); }
}

/// Which seeds of the drawn row's own population it goes red at, `P_CASES`
/// pairs a seed, with the window as it was (`REV_OLD`) or as it is.
#[test]
#[ignore = "review probe"]
fn rev2_seeds() {
    let (from, to, cases) = (env("P_FROM", 2400.0) as u64, env("P_TO", 2600.0) as u64, env("P_CASES", 10.0) as usize);
    let t = std::time::Instant::now();
    let mut red = vec![];
    for seed in from..to {
        let mut read = Boxes::default();
        read.draw(&mut fuzz::Rng::from_seed(seed), cases);
        if !read.wrong.is_empty() { red.push(seed); println!("{seed} {:?}", read.wrong.iter().map(|(k, v)| (k, v.len())).collect::<Vec<_>>()); }
    }
    println!("{} of {} seeds red: {red:?}; {:?}", red.len(), to - from, t.elapsed());
}

/// The pinned pair that closes by the other way: all that box and members say.
#[test]
#[ignore = "review probe"]
fn rev2_pinned() {
    let p = pinned_pair();
    let w = 5.881340155059655e-11;
    let over = Interval::from_bounds(-w, w);
    println!("BOX {:?}", rich::<Interval>(&p, over, By::Meet));
    for d in [-w, 0.0, w, 0.3 * w] {
        println!("own {:?}", rich::<f64>(&p, d, By::Meet));
        println!("by its way {:?}", rich::<f64>(&p, d, By::Alone { other: true }));
        println!("other first {:?}", rich::<f64>(&p, d, By::OtherFirst));
    }
}
fn pinned_pair() -> Pair { let v = Vec3::new; Pair {
        arcs: [
            Arc {
                c: v(
                    0.24357627519830957,
                    -0.011134953022711776,
                    0.10712680514219025,
                ),
                n: v(
                    0.40460018012170723,
                    -0.6997514854065802,
                    -0.5887669767546128,
                ),
                u: v(
                    -0.6898572448239688,
                    0.18909771902924358,
                    -0.6988125889119483,
                ),
                a: 0.03647749109710205,
                b: Some(7.400185720793447e-6),
                span: (3.1051162067298974, 9.388301513909484),
            },
            Arc {
                c: v(-1.5075522832209074, 0.4089172331355367, -0.5591821574252305),
                n: v(-0.3963115708898297, -0.7143863511233152, 0.5767055402088234),
                u: v(
                    -0.9089056301578381,
                    0.21652600428944352,
                    -0.3563804777675553,
                ),
                a: 2.326137838407334,
                b: Some(0.010995996435535265),
                span: (1.0375228035108939, 3.801277238693377),
            },
        ],
        way: v(
            0.00040489043844032103,
            0.7391335698827992,
            -0.6735587590819692,
        ),
    } }
