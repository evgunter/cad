//! Review probes: rings, rods, balls and cones through the glue door and the Booleans.
#![allow(warnings, clippy::all)]
#[path = "../line_contact_support.rs"]
mod line_contact_support;
#[path = "../a_booleans_searches_name_what_stands.rs"]
mod pr_rows;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::k_stats::{Bracket, Recorded, CandidateRead};
use geom_core::{Decide, Interval, Point2, Point3, Real, RigidMotion, Tol, UnitVec3, Vec3};
use profile::test_support::bulge_loop;
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;
use sweep::Revolution;
use sweep::test_support::*;
use topo::{AtRestBody, AtRestPolicy, FinishedBody as _};

fn tol() -> Tol { Tol::witness() }
fn eps() -> f64 { tol().eps() }
fn mode(m: u32) { geom_brep::RV_MODE.store(m, Relaxed); }
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T { xs[((self.u() * xs.len() as f64) as usize).min(xs.len() - 1)] }
}
fn n_of(d: usize) -> usize { std::env::var("RV_N").ok().and_then(|v| v.parse().ok()).unwrap_or(d) }
fn seed() -> u64 { std::env::var("RV_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x9E3779B97F4A7C15) }

#[derive(Clone, Copy, Debug)]
enum Shape { Ring(f64, f64), Elbow(f64, f64), Rod(f64, f64), Ball(f64), Cone(f64, f64) }
/// About `y` at the origin (a rod along `y`, centred), then turned by `turn` about `x`, `spin` about `y`, and moved to `at`.
#[derive(Clone, Copy, Debug)]
struct Placed { shape: Shape, turn: f64, spin: f64, at: [f64; 3], half: [f64; 3], turn_half: f64 }
fn at(shape: Shape, turn: f64, spin: f64, at: [f64; 3]) -> Placed { Placed { shape, turn, spin, at, half: [0.0; 3], turn_half: 0.0 } }
trait Boxed: Decide + AtRestPolicy<Finished = AtRestBody<Self>> { fn over(lo: f64, hi: f64) -> Self; }
impl Boxed for f64 { fn over(lo: f64, hi: f64) -> f64 { 0.5 * (lo + hi) } }
impl Boxed for Interval { fn over(lo: f64, hi: f64) -> Interval { Interval::from_bounds(lo, hi) } }
fn body<T: Boxed>(p: Placed) -> AtRestBody<T> {
    let f = T::from_f64;
    let pt = |x: f64, y: f64| Point2::new(f(x), f(y));
    let raw = match p.shape {
        Shape::Ring(big, r) => revolved_about_y_at(vec![(pt(big - r, 0.0), f(1.0)), (pt(big + r, 0.0), f(1.0))], Revolution::Full, tol()),
        Shape::Elbow(big, r) => revolved_about_y_at(vec![(pt(big - r, 0.0), f(1.0)), (pt(big + r, 0.0), f(1.0))], Revolution::Partial(f(FRAC_PI_2)), tol()),
        Shape::Rod(r, len) => revolved_about_y_at(vec![(pt(0.0, -len / 2.0), f(0.0)), (pt(r, -len / 2.0), f(0.0)), (pt(r, len / 2.0), f(0.0)), (pt(0.0, len / 2.0), f(0.0))], Revolution::Full, tol()),
        Shape::Ball(r) => ball_poled_y(f(r), Vec3::new(f(0.0), f(0.0), f(0.0)), tol()),
        Shape::Cone(r, h) => revolved_about_y_at(vec![(pt(0.0, 0.0), f(0.0)), (pt(r, 0.0), f(0.0)), (pt(0.0, h), f(0.0))], Revolution::Full, tol()),
    };
    let done = topo::test_support::finished("a shape", raw, tol());
    let band = geom_core::Band::linear(tol()).unwrap();
    let axis = |x: f64, y: f64, z: f64| UnitVec3::new(Vec3::new(f(x), f(y), f(z)), geom_core::test_support::StandIn::Reading, band).unwrap();
    let mut b = done;
    if p.spin != 0.0 { b = b.moved(&RigidMotion::rotation(axis(0.0, 1.0, 0.0), f(p.spin)).unwrap(), tol()).unwrap(); }
    if p.turn != 0.0 || p.turn_half != 0.0 { b = b.moved(&RigidMotion::rotation(axis(1.0, 0.0, 0.0), T::over(p.turn - p.turn_half, p.turn + p.turn_half)).unwrap(), tol()).unwrap(); }
    let c = |i: usize| T::over(p.at[i] - p.half[i], p.at[i] + p.half[i]);
    b.moved(&RigidMotion::translation(Vec3::new(c(0), c(1), c(2))).unwrap(), tol()).unwrap()
}
fn ring() -> Placed { at(Shape::Ring(1.0, 0.25), 0.0, 0.0, [0.0; 3]) }

type Out = Vec<(String, String)>;
fn ops(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Out {
    let say = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(topo::BooleanResult::Empty) => "empty".to_string(),
        Ok(topo::BooleanResult::Body(x)) => format!("built {:?} {:?}", x.body.faces().count(), x),
        Err(e) => format!("refused {e:?}"),
    };
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let run = |f: &dyn Fn() -> String| catch_unwind(AssertUnwindSafe(|| f())).unwrap_or("panicked".into());
    vec![("∪".into(), run(&|| say(topo::union(a, b, tol())))), ("∩".into(), run(&|| say(topo::intersect(a, b, tol())))), ("∖".into(), run(&|| say(topo::subtract(a, b, tol())))), ("∖r".into(), run(&|| say(topo::subtract(b, a, tol()))))]
}
fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect() }
fn compare(what: &str, a: Placed, b: Placed, tally: &mut BTreeMap<String, u32>) -> bool {
    let (x, y) = (body::<f64>(a), body::<f64>(b));
    mode(1); let main = ops(&x, &y);
    mode(0); let head = ops(&x, &y);
    let mut same = true;
    for ((op, m), (_, h)) in main.iter().zip(&head) {
        let word = |s: &str| cut(&s.replace(char::is_numeric, ""), 60);
        *tally.entry(format!("{} | {}", if m.starts_with("refused") { word(m) } else { cut(m, 5) }, if m == h { "same" } else { "DIFFERS" })).or_default() += 1;
        if m != h { same = false; println!("DIFFERS {what} {op} {a:?} {b:?}\n  main {}\n  head {}", cut(m, 700), cut(h, 700)); }
    }
    same
}
fn random(rng: &mut Rng) -> (Placed, Placed) {
    let place = |rng: &mut Rng, s: f64| [rng.r(-s, s), rng.pick(&[0.0, 1.0]) * rng.r(-0.6, 0.6), rng.r(-s, s)];
    let turn = |rng: &mut Rng| { let t = rng.r(0.0, PI); rng.pick(&[0.0, FRAC_PI_2, t]) };
    let shape = match (rng.u() * 5.0) as u32 {
        0 => Shape::Rod(rng.pick(&[0.1, 0.25, 0.3, 0.5, 0.75, 1.25]), rng.pick(&[0.4, 1.0, 3.0])),
        1 => Shape::Ball(rng.pick(&[0.1, 0.25, 0.3, 0.75, 1.25])),
        2 => { let r = rng.r(0.3, 0.8); Shape::Cone(r, rng.r(0.3, 1.5)) }
        3 => Shape::Ring(rng.pick(&[1.0, 0.5, 0.8]), rng.pick(&[0.25, 0.1, 0.2])),
        _ => Shape::Rod(rng.pick(&[0.25, 0.2]), 2.0),
    };
    let (t, s) = (turn(rng), rng.pick(&[0.0, 0.7]));
    let first = if rng.u() < 0.25 { at(Shape::Elbow(1.0, 0.25), 0.0, 0.0, [0.0; 3]) } else { ring() };
    let wide = rng.pick(&[0.8, 1.8, 2.6]);
    (first, at(shape, t, s, place(rng, wide)))
}
/// Claim 7: a drawn family, main's readings against the head's.
#[test]
fn no_f64_result_changes() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(seed()); let mut tally = BTreeMap::new(); let mut differ = 0;
    for i in 0..n_of(120) {
        let (a, b) = random(&mut rng);
        if !compare("drawn", a, b, &mut tally) { differ += 1; }
    }
    for (k, v) in &tally { println!("{v:5} {k}"); }
    println!("pairs that differ: {differ}");
}
/// Claim 7: pairs at and beside a touch at a point, the gap in the band among them.
#[test]
fn no_f64_result_changes_beside_a_touch() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally = BTreeMap::new(); let mut differ = 0;
    for d in [0.0, 0.5, 2.0, 3.0, 5.0, -3.0, -5.0, 20.0, 1e5] {
        let d = d * eps();
        let up = Shape::Rod(1.25, 1.0);
        for (what, b) in [
            ("a rod as wide as the ring, outside", at(up, 0.0, 0.0, [2.5 + d, 0.0, 0.0])),
            ("a ball as wide as the ring, outside", at(Shape::Ball(1.25), 0.0, 0.0, [2.5 + d, 0.0, 0.0])),
            ("a rod 0.3 outside", at(Shape::Rod(0.3, 1.0), 0.0, 0.0, [1.55 + d, 0.0, 0.0])),
            ("a rod of the tube outside", at(Shape::Rod(0.25, 1.0), 0.0, 0.0, [1.5 + d, 0.0, 0.0])),
            ("a ball 0.3 outside", at(Shape::Ball(0.3), 0.0, 0.0, [1.55 + d, 0.0, 0.0])),
            ("a rod 0.3 in the hole", at(Shape::Rod(0.3, 1.0), 0.0, 0.0, [0.45 + d, 0.0, 0.0])),
            ("a ball 0.75 in the hole, off the axis", at(Shape::Ball(0.75), 0.0, 0.0, [d, 0.0, 0.0])),
            ("a rod 0.75 in the hole, off the axis", at(Shape::Rod(0.75, 1.0), 0.0, 0.0, [d, 0.0, 0.0])),
            ("a rod across the top", at(Shape::Rod(0.3, 3.0), FRAC_PI_2, 0.0, [0.0, 0.55 + d, 0.0])),
        ] {
            if !compare(&format!("{what} d {d:e}"), ring(), b, &mut tally) { differ += 1; }
        }
    }
    for (k, v) in &tally { println!("{v:5} {k}"); }
    println!("pairs that differ: {differ}");
}
/// Claim 2: a pipe down its own elbow, leaning.
#[test]
fn a_pipe_leans_against_its_elbow() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally = BTreeMap::new(); let mut differ = 0;
    for (what, len, y) in [("past the end", 3.0, 0.0), ("short, inside the bend's start", 0.4, 0.0), ("from the end", 1.0, -0.5)] {
        for first in [at(Shape::Elbow(1.0, 0.25), 0.0, 0.0, [0.0; 3]), ring()] {
            for lean in [0.0, 1e-11, 1e-10, 3e-10, 1e-9, 3e-9, 1e-8, 1e-7, 1e-6, 1e-4, 1e-2] {
                let b = at(Shape::Rod(0.25, len), FRAC_PI_2 + lean, 0.0, [1.0, 0.0, y]);
                let (p, q) = (body::<f64>(first), body::<f64>(b));
                mode(0); let head: Vec<_> = topo::boolean::rv_door(&p, &q, tol()).into_iter().map(|(_, k, w, r)| format!("{w} {}e", r.escalations.len())).collect();
                mode(1); let main: Vec<_> = topo::boolean::rv_door(&p, &q, tol()).into_iter().map(|(_, k, w, r)| format!("{w} {}e", r.escalations.len())).collect();
                println!("{what} {:?} lean {lean:e}\n   main {main:?}\n   head {head:?}", first.shape);
                if !compare(&format!("{what} lean {lean:e}"), first, b, &mut tally) { differ += 1; }
                mode(0); println!("   union {}", cut(&ops(&p, &q)[0].1, 160));
            }
        }
    }
    for (k, v) in &tally { println!("{v:5} {k}"); }
    println!("pairs that differ: {differ}");
}
/// Claim 5: the glue door's whole record, box against member.
#[test]
fn a_box_and_its_members_leave_one_record() {
    mode(0);
    let mut rng = Rng(seed() ^ 3); let mut tally: BTreeMap<String, u32> = BTreeMap::new(); let mut bad = 0;
    for _ in 0..n_of(400) {
        let (a, mut b) = random(&mut rng);
        let w = rng.pick(&[1e-9, 1e-7, 1e-5, 1e-3, 1e-2, 5e-2]);
        for k in 0..3 { if rng.u() < 0.6 { b.half[k] = w; } }
        if rng.u() < 0.4 { b.turn_half = w; }
        let boxed = topo::boolean::rv_door(&body::<Interval>(a), &body::<Interval>(b), tol());
        let swapped = topo::boolean::rv_door(&body::<Interval>(b), &body::<Interval>(a), tol());
        let sw: BTreeMap<_, _> = swapped.iter().map(|(p, _, w, r)| ([p[1], p[0]], (w.clone(), r.clone()))).collect();
        for (p, k, word, r) in &boxed {
            *tally.entry(format!("{:?} box {}", k, word)).or_default() += 1;
            let other = &sw[p];
            if &other.0 != word { println!("ORDER {k:?} {word} / {} {a:?} {b:?}", other.0); *tally.entry("ORDER".into()).or_default() += 1; }
            if word.starts_with("Clear") && (r.verdicts.len(), r.marks.len(), r.escalations.len()) != (0, 0, 0) { bad += 1; println!("CLEAR LEFT SOMETHING {k:?} {b:?} {r:?}"); }
        }
        for m in 0..4 {
            let mut c = b;
            for k in 0..3 { c.at[k] += b.half[k] * if m < 2 { (2 * m as i32 - 1) as f64 } else { rng.r(-1.0, 1.0) }; c.half[k] = 0.0; }
            c.turn += b.turn_half * if m < 2 { (2 * m as i32 - 1) as f64 } else { rng.r(-1.0, 1.0) }; c.turn_half = 0.0;
            let member = topo::boolean::rv_door(&body::<f64>(a), &body::<f64>(c), tol());
            for ((p, k, word, r), (_, _, mw, mr)) in boxed.iter().zip(&member) {
                if !r.escalations.is_empty() || !word.starts_with("Clear") { continue; }
                if word != mw || r.verdicts != mr.verdicts || r.marks != mr.marks || !mr.escalations.is_empty() {
                    bad += 1; println!("BOX {word} MEMBER {mw} {k:?} {a:?} {c:?} from {b:?}\n  {mr:?}");
                }
            }
        }
    }
    for (k, v) in &tally { println!("{v:5} {k}"); }
    assert_eq!(bad, 0);
}

/// Claim 7: the same touches where no vertex of either body stands at them.
#[test]
fn no_f64_result_changes_beside_a_touch_off_every_vertex() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally = BTreeMap::new(); let mut differ = 0;
    for d in [0.0, 0.5, 2.0, 3.0, 5.0, -3.0, -5.0, 20.0, -20.0, 1e4, -1e4] {
        let d = d * eps();
        let out = |t: f64, y: f64| [t * 0.7f64.cos(), y, t * 0.7f64.sin()];
        for (what, b) in [
            ("a rod as wide as the ring, outside", at(Shape::Rod(1.25, 1.0), 0.0, 0.3, out(2.5 + d, 0.1))),
            ("a ball as wide as the ring, outside", at(Shape::Ball(1.25), 0.0, 0.3, out(2.5 + d, 0.0))),
            ("a rod 0.3 outside", at(Shape::Rod(0.3, 1.0), 0.0, 0.3, out(1.55 + d, 0.1))),
            ("a ball 0.3 outside", at(Shape::Ball(0.3), 0.0, 0.3, out(1.55 + d, 0.0))),
            ("a ball 0.3 in the hole", at(Shape::Ball(0.3), 0.0, 0.3, out(0.45 + d, 0.0))),
            ("a rod 1.24 outside", at(Shape::Rod(1.24, 1.0), 0.0, 0.3, out(2.49 + d, 0.1))),
        ] {
            let (x, y) = (body::<f64>(ring()), body::<f64>(b));
            mode(1); let main = ops(&x, &y); mode(0); let head = ops(&x, &y);
            for k in 0..4 {
                let w = |s: &str| if s.starts_with("refused") { cut(s, 110) } else { cut(s, 9) };
                if k == 0 || main[k].1 != head[k].1 { println!("{} {what} d {d:e} {}: main {} || head {}", if main[k].1 == head[k].1 { "same   " } else { "DIFFERS" }, main[k].0, w(&main[k].1), w(&head[k].1)); }
            }
            if !compare("", ring(), b, &mut tally) { differ += 1; }
        }
    }
    for (k, v) in &tally { println!("{v:5} {k}"); }
    println!("pairs that differ: {differ}");
}

/// Whether an escalation that a clear pair leaves was on main's record too: whole unions over a box, main's readings against the head's.
#[test]
fn a_unions_record_gains_no_open_question() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(seed()); let mut tally: BTreeMap<String, u32> = BTreeMap::new();
    let boxed = |s: Shape, turn: f64, spin: f64, p: [f64; 3], half: [f64; 3], th: f64| Placed { shape: s, turn, spin, at: p, half, turn_half: th };
    let mut pairs = vec![
        boxed(Shape::Cone(0.5487380828714925, 0.781321468797777), 0.0, 0.0, [0.1269846971726385, 0.21118026224548303, -1.111179343705173], [0.0, 0.0, 1e-7], 1e-7),
        boxed(Shape::Cone(0.7413578227159346, 1.2438253218012387), 0.0, 0.7, [-0.31926373782662787, -0.15301085926462094, -0.32294108869321225], [1e-5, 0.0, 1e-5], 1e-5),
        boxed(Shape::Ring(1.0, 0.25), 0.04728630756457179, 0.0, [-0.3556682441144958, 0.0, 1.0477658957415434], [1e-5, 1e-5, 0.0], 1e-5),
    ];
    for _ in 0..n_of(30) {
        let w = rng.pick(&[1e-9, 1e-7, 1e-5, 1e-3]);
        let shape = if rng.u() < 0.5 { Shape::Ring(rng.pick(&[1.0, 0.5, 0.8]), rng.pick(&[0.25, 0.1])) } else { Shape::Cone(rng.r(0.3, 0.8), rng.r(0.3, 1.5)) };
        pairs.push(boxed(shape, 0.0, rng.pick(&[0.0, 0.7]), [rng.r(-1.6, 1.6), rng.r(-0.4, 0.4), rng.r(-1.6, 1.6)], [w, 0.0, w], w));
    }
    for i in 0..n_of(30) {
        let w = rng.pick(&[1e-9, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3]); let th = if rng.u() < 0.5 { w } else { 0.0 };
        let q = rng.r(0.5, 1.07); let d = rng.r(2.52, 3.1);
        pairs.push(match i % 3 {
            0 => boxed(Shape::Ring(1.0, 0.25), rng.pick(&[0.0, 0.05, 0.3]), rng.pick(&[0.0, 0.7]), [d * q.cos(), 0.0, d * q.sin()], [w, 0.0, w], th),
            1 => boxed(Shape::Ring(0.4, 0.1), rng.pick(&[0.0, 0.05, 0.3]), 0.0, [rng.r(-0.2, 0.2), rng.r(-0.1, 0.1), rng.r(-0.2, 0.2)], [w, w, 0.0], th),
            _ => boxed(Shape::Cone(0.5, 0.6), rng.pick(&[0.0, 0.05, 0.3]), 0.0, [(d - 0.72) * q.cos(), rng.r(-0.3, 0.2), (d - 0.72) * q.sin()], [w, 0.0, w], th),
        });
    }
    let a = body::<Interval>(ring());
    for b in pairs {
        let y = body::<Interval>(b);
        let run = |m: u32| {
            mode(m); let bracket = Bracket::open(); let t = std::time::Instant::now();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match topo::union(&a, &y, tol()) { Ok(_) => "built".to_string(), Err(e) => format!("refused {}", cut(&format!("{e:?}"), 60)) })).unwrap_or("panicked".into());
            let rec = bracket.finish(); mode(0);
            (r, rec.escalations.len(), format!("{:?}", rec.marks).matches("Unread").count(), format!("{:?}", rec.marks).matches("Undecided").count(), t.elapsed().as_millis())
        };
        let (main, head) = (run(1), run(0));
        let key = format!("{:?}: outcome {}, leaf open on main {} head {}", std::mem::discriminant(&b.shape) == std::mem::discriminant(&ring().shape), if main.0 == head.0 { "same" } else { "DIFFERS" }, main.1 > 0, head.1 > 0);
        *tally.entry(key).or_default() += 1;
        println!("{:?} {:?} {:?} half {:?}\n   main {main:?}\n   head {head:?}", b.shape, b.turn, b.at, b.turn_half);
    }
    for (k, v) in &tally { println!("{v:5} ring? {k}"); }
}

/// Two like rings on one tube circle: a gap that closes along a curve, at the door.
#[test]
fn a_gap_that_closes_along_a_curve_is_left_unread_at_the_door() {
    for w in [0.0, 1e-12] {
        let mut b = at(Shape::Ring(1.0, 0.25), 0.0, 0.0, [2.0, 0.0, 0.0]); b.half[0] = w;
        for (p, k, word, r) in topo::boolean::rv_door(&body::<Interval>(ring()), &body::<Interval>(b), tol()) {
            println!("w {w:e} {p:?} {word} e{} {}", r.escalations.len(), cut(&format!("{:?}", r.marks), 300));
            assert!(!word.starts_with("Clear"), "a touch along a tube circle read clear");
        }
    }
}

/// Claim 7: touches at a point inside both faces, on no edge of either body.
#[test]
fn no_f64_result_changes_beside_a_touch_off_every_edge() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally = BTreeMap::new(); let mut differ = 0;
    for d in [0.0, 0.5, 2.0, 3.0, 5.0, 8.0, -0.5, -2.0, -3.0, -5.0, -8.0, 20.0, -20.0] {
        let d = d * eps();
        for r in [0.3, 0.75, 1.0, 1.25, 2.0] {
            for phi in [0.6f64, 1.1] {
                let s = 0.25 + r + d; let (x, y) = (1.0 + s * phi.cos(), s * phi.sin());
                let b = at(Shape::Ball(r), 0.0, 1.9, [x * 0.7f64.cos(), y, x * 0.7f64.sin()]);
                let (p, q) = (body::<f64>(ring()), body::<f64>(b));
                mode(1); let main = ops(&p, &q); mode(0); let head = ops(&p, &q);
                for k in 0..4 {
                    let w = |s: &str| if s.starts_with("refused") { cut(s, 90) } else { cut(s, 9) };
                    let same = main[k].1 == head[k].1; if !same { differ += 1; }
                    *tally.entry(format!("d {:>6} {} | {}", d / eps(), cut(&w(&main[k].1).replace(char::is_numeric, ""), 70), if same { "same".into() } else { cut(&w(&head[k].1).replace(char::is_numeric, ""), 70) })).or_insert(0u32) += 1;
                    if !same && k == 0 { println!("DIFFERS r {r} phi {phi} d {d:e}: main {}\n    head {}", cut(&main[k].1, 420), cut(&head[k].1, 420)); }
                }
            }
        }
    }
    for (k, v) in &tally { println!("{v:5} {k}"); }
    println!("results that differ: {differ}");
}
