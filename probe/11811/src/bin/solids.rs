//! Turned chains of booleans on round parts that share edges, each holding of
//! the last step checked against sampled area.
use geom::Curve3;
use geom_core::{Band, Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, SymRetry, SymRules, Vec3};
use geom_core::test_support::fixture;
use probe11811::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering::Relaxed;
use sweep::test_support::{bulge_arc, extruded, sketch_from_axes};
use topo::touch_arc::probe11811::{MUTANT, traced};
use topo::{AtRestBody, Body, BooleanOp, BooleanResult, FaceContainment, FaceKey, Surface, SweepStrategy, boolean_op_with};

/// A part: its profile in the plane's axes (points with bulges), and its reach
/// along the normal.
#[derive(Clone, Debug)]
struct Part { profile: Vec<((f64, f64), f64)>, z: (f64, f64) }

fn part(rng: &mut Rng, first: bool) -> Part {
    let r = rng.pick(&[1.0, 1.0, 0.6]);
    let q = (std::f64::consts::PI / 8.0).tan();
    let h = (std::f64::consts::PI / 4.0).tan();
    let _ = h;
    let profile = match if first { rng.below(5) } else { rng.below(8) } {
        0 => vec![((r, 0.0), 1.0), ((-r, 0.0), 0.0)],
        1 => vec![((-r, 0.0), 1.0), ((r, 0.0), 0.0)],
        2 => vec![((r, 0.0), 1.0), ((-r, 0.0), 1.0)],
        3 => vec![((0.0, 0.0), 0.0), ((r, 0.0), q), ((0.0, r), 0.0)],
        4 => vec![((0.0, r), q), ((-r, 0.0), 0.0), ((0.0, 0.0), 0.0)],
        5 => vec![((0.0, 0.0), 0.0), ((0.0, -r), q), ((r, 0.0), 0.0)],
        _ => {
            let xs = [-2.0, -0.6, 0.0, 0.3, 1.0, 2.0]; let ys = [-2.0, -0.6, 0.0, 0.6, 2.0];
            let i = rng.below(5); let j = i + 1 + rng.below(5 - i);
            let k = rng.below(4); let l = k + 1 + rng.below(4 - k);
            vec![((xs[i], ys[k]), 0.0), ((xs[j], ys[k]), 0.0), ((xs[j], ys[l]), 0.0), ((xs[i], ys[l]), 0.0)]
        }
    };
    let zs = [0.0, 0.5, 1.0, 1.5];
    let i = rng.below(3); let j = i + 1 + rng.below(3 - i);
    Part { profile, z: (zs[i], zs[j]) }
}

fn build<T: Decide + topo::AtRestPolicy>(f: &Frame, p: &Part, top: T) -> T::Finished
where Body<T>: topo::test_support::Finishing<Scalar = T> {
    let o = f.at::<T>(fixture(0.0), fixture(0.0)) + Frame::vec::<T>(f.n) * fixture::<T>(p.z.0);
    let plane = sketch_from_axes(o, Frame::vec(f.u), Frame::vec(f.v), tol());
    let chain = p.profile.iter().map(|&((x, y), b)| (Point2::new(fixture::<T>(x), fixture::<T>(y)), fixture::<T>(b))).collect();
    let body = extruded(plane, vec![profile::test_support::bulge_loop(chain)], top - fixture::<T>(p.z.0), tol());
    topo::test_support::finished("a part", body, tol())
}

type Pt = [f64; 3];
fn local(f: &Frame, p: Point3<f64>) -> Pt {
    let d = [p.x - f.o[0], p.y - f.o[1], p.z - f.o[2]];
    [f.u, f.v, f.n].map(|a| a[0] * d[0] + a[1] * d[1] + a[2] * d[2])
}
fn world(f: &Frame, p: Pt) -> Point3<f64> {
    let c = |i: usize| f.o[i] + f.u[i] * p[0] + f.v[i] * p[1] + f.n[i] * p[2];
    Point3::new(c(0), c(1), c(2))
}

/// A planar face as its outline's pieces in local coordinates, or a wall.
enum Shape { Flat { axis: usize, at: f64, segs: Vec<[[f64; 2]; 2]> }, Wall { r: f64, box_z: (f64, f64) } }

fn shape(f: &Frame, b: &Body<f64>, face: FaceKey) -> Shape {
    let mut segs = Vec::new();
    for (_, e) in b.edges() {
        let sides = [e.he_plus, e.he_minus].map(|h| b.face_of_half_edge(h) == Some(face));
        if sides[0] == sides[1] { continue; }
        let c = b.get_curve_geom(e.curve).and_then(|c| c.certified()).expect("certified");
        let (t0, t1) = c.params();
        let n = if matches!(c.carrier(), Curve3::Line(_)) { 1 } else { 96 };
        let p: Vec<Pt> = (0..=n).map(|i| local(f, c.carrier().eval(t0 + (t1 - t0) * i as f64 / n as f64))).collect();
        segs.extend(p.windows(2).map(|w| [w[0], w[1]]));
    }
    if let Ok(Surface::Plane { .. }) = b.face_surface(face) {
        let axis = (0..3).find(|&a| segs.iter().flatten().all(|p| (p[a] - segs[0][0][a]).abs() < 1e-7)).expect("a level face");
        let two = |p: Pt| match axis { 0 => [p[1], p[2]], 1 => [p[0], p[2]], _ => [p[0], p[1]] };
        Shape::Flat { axis, at: segs[0][0][axis], segs: segs.iter().map(|s| s.map(two)).collect() }
    } else {
        let p = segs[0][0];
        let zs = segs.iter().flatten().map(|p| p[2]);
        Shape::Wall { r: p[0].hypot(p[1]), box_z: (zs.clone().fold(9e9, f64::min), zs.fold(-9e9, f64::max)) }
    }
}

/// Whether `p` is in the flat outline, clear of it by `clear`.
fn inside(segs: &[[[f64; 2]; 2]], p: [f64; 2], clear: f64) -> bool {
    let mut odd = false;
    for [a, b] in segs {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0] * d[0] + d[1] * d[1];
        let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l.max(1e-300)).clamp(0.0, 1.0);
        if (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1]) < clear { return false; }
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + d[0] * (p[1] - a[1]) / d[1] { odd = !odd; }
    }
    odd
}

fn faces(b: &Body<f64>) -> Vec<FaceKey> { b.faces().map(|(f, _)| f).collect() }

/// Each pair of faces of the two bodies that share sampled area.
fn sampled(f: &Frame, a: &Body<f64>, b: &Body<f64>, band: Band) -> BTreeSet<(FaceKey, FaceKey)> {
    let sa: Vec<_> = faces(a).into_iter().map(|k| (k, shape(f, a, k))).collect();
    let sb: Vec<_> = faces(b).into_iter().map(|k| (k, shape(f, b, k))).collect();
    let mut out = BTreeSet::new();
    for (ka, x) in &sa { for (kb, y) in &sb {
        let shares = match (x, y) {
            (Shape::Flat { axis, at, segs }, Shape::Flat { axis: ax, at: t, segs: other }) if axis == ax && (at - t).abs() < 1e-6 => {
                (0..101 * 101).any(|i| {
                    let p = [(i % 101) as f64, (i / 101) as f64].map(|c| -2.0137 + 4.03 * c / 100.0);
                    let p = if *axis == 2 { p } else { [p[0], -0.0137 + (i / 101) as f64 * 1.53 / 100.0] };
                    inside(segs, p, 4e-3) && inside(other, p, 4e-3)
                })
            }
            (Shape::Wall { r, box_z: z }, Shape::Wall { r: s, box_z: w }) if (r - s).abs() < 1e-6 => {
                let (lo, hi) = (z.0.max(w.0), z.1.min(w.1));
                hi - lo > 1e-6 && (0..90 * 25).any(|i| {
                    let (t, z) = ((i % 90) as f64 / 90.0 * std::f64::consts::TAU + 0.0123, lo + (hi - lo) * ((i / 90) as f64 + 0.5) / 25.0);
                    let p = world(f, [r * t.cos(), r * t.sin(), z]);
                    let is_in = |b, k| matches!(topo::curved_face_containment(b, k, p, band), Ok(Some(FaceContainment::In)));
                    is_in(a, *ka) && is_in(b, *kb)
                })
            }
            _ => false,
        };
        if shares { out.insert((*ka, *kb)); }
    } }
    out
}

fn op_of(rng: &mut Rng) -> BooleanOp { rng.pick(&[BooleanOp::Union, BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Subtract, BooleanOp::Intersect]) }

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let (seed, secs) = (arg[1].parse::<u64>().unwrap(), arg[2].parse::<u64>().unwrap());
    let other: u8 = arg.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let boxed = arg.get(3).is_some_and(|s| s == "box");
    let mut rng = Rng::new(seed);
    let began = std::time::Instant::now();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    macro_rules! count { ($($t:tt)*) => { *tally.entry(format!($($t)*)).or_default() += 1 } }
    let mut bad = 0;
    if std::env::var_os("WHY").is_none() { std::panic::set_hook(Box::new(|_| {})); }
    while began.elapsed().as_secs() < secs {
        let f = frame(&mut rng);
        let first = part(&mut rng, true);
        let halves = boxed && rng.below(3) > 0;
        let first = if halves { Part { profile: vec![((1.0, 0.0), 1.0), ((-1.0, 0.0), 0.0)], z: (0.0, 1.0) } } else { first };
        let steps: Vec<(BooleanOp, Part)> = (0..if boxed { 1 } else { 1 + rng.below(3) }).map(|_| (op_of(&mut rng), part(&mut rng, false))).collect();
        let mut steps = steps;
        if halves { steps[0] = (BooleanOp::Union, Part { profile: vec![((-1.0, 0.0), 1.0), ((1.0, 0.0), 0.0)], z: (0.0, rng.pick(&[0.5, 0.8, 1.0])) }); }
        if boxed { over_a_box(&f, &first, &steps[0], &mut tally, &mut rng); continue; }
        let run = |m: u8| -> Option<(AtRestBody<f64>, AtRestBody<f64>, Result<topo::BooleanBody<f64>, String>, usize)> {
            MUTANT.store(m, Relaxed);
            let mut acc = build::<f64>(&f, &first, first.z.1);
            for (i, (op, p)) in steps.iter().enumerate() {
                let by = build::<f64>(&f, p, p.z.1);
                let (out, trace) = traced(|| boolean_op_with(*op, &acc, &by, SweepStrategy::Realized, tol()));
                let runs = trace.iter().filter(|t| t.run && t.holds == '-' && t.carriers == 'U').count();
                let out = match out { Ok(BooleanResult::Body(b)) => Ok(b), Ok(_) => return None, Err(e) => Err(format!("{e:?}").chars().take(50).collect::<String>()) };
                if i + 1 == steps.len() { return Some((acc, by, out, runs)); }
                acc = out.ok()?.body;
            }
            None
        };
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| [run(0), run(other)]));
        let Ok([zero, one]) = built else { count!("panicked"); continue };
        for (m, got) in [(0, zero), (other, one)] {
            let Some((x, y, out, runs)) = got else { count!("m{m} empty, or an earlier step has no body"); continue };
            let out = match out { Ok(o) => o, Err(_) => { count!("m{m} op refuses"); continue } };
            count!("m{m} op builds");
            if runs > 0 { count!("m{m} op with a run that the carriers leave open"); }
            let (sx, sy) = (sampled(&f, &out.body, &x, band()), sampled(&f, &out.body, &y, band()));
            for (face, held) in out.holdings.faces() {
                count!("m{m} faces");
                let Some(held) = held.faces() else { count!("m{m} face REFUSES"); continue };
                let want: BTreeSet<(usize, FaceKey)> = sx.iter().filter(|p| p.0 == face).map(|p| (0, p.1)).chain(sy.iter().filter(|p| p.0 == face).map(|p| (1, p.1))).collect();
                let held: BTreeSet<(usize, FaceKey)> = held.iter().map(|&(a, b)| (a, b)).collect();
                if held != want { count!("m{m} face WRONG"); bad += 1; if bad < 6 { println!("WRONG m{m} {face:?} held {held:?} want {want:?} seed {seed} {first:?} {steps:?} {f:?}"); } }
                else if held.len() > 1 { count!("m{m} faces holding several, right"); }
            }
        }
    }
    println!("seed {seed} box {boxed}:");
    for (k, n) in tally { println!("  {n:8} {k}"); }
    let _ = (bulge_arc as fn(_, _, _) -> _, Vec3::<f64>::new as fn(_, _, _) -> _);
}

/// One operation whose second part's height is a box, against three members.
fn over_a_box(f: &Frame, first: &Part, (op, p): &(BooleanOp, Part), tally: &mut BTreeMap<String, usize>, rng: &mut Rng) {
    MUTANT.store(0, Relaxed);
    let half = rng.pick(&[1e-7, 1e-5, 1e-3]);
    let top = p.z.1 + 0.2;
    fn read<T: Decide + topo::AtRestPolicy>(out: &topo::BooleanBody<T>) -> (usize, usize, Vec<usize>) {
        let mut held: Vec<usize> = Vec::new(); let (mut n, mut refused) = (0, 0);
        for (_, h) in out.holdings.faces() { n += 1; match h.faces() { Some(h) => held.push(h.len()), None => refused += 1 } }
        held.sort_unstable();
        (n, refused, held)
    }
    let word = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let members: Vec<_> = [-half, 0.0, half].iter().map(|d| {
            match boolean_op_with(*op, &build::<f64>(f, first, first.z.1), &build::<f64>(f, p, top + d), SweepStrategy::Realized, tol()) {
                Ok(BooleanResult::Body(b)) => Some(read(&b)), _ => None } }).collect();
        type Boxed = Sym<Interval>;
        let ((boxed, trace), _) = geom_core::sym::with_session_retry(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), SymRetry::kept_atom(), || {
        let a = build::<Boxed>(f, first, fixture(first.z.1));
        let moved = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-half, half), -half, half);
        let b = build::<Boxed>(f, p, fixture::<Boxed>(top) + moved);
        traced(|| match boolean_op_with(*op, &a, &b, SweepStrategy::Realized, tol()) { Ok(BooleanResult::Body(b)) => Some(read(&b)), Err(e) => { if std::env::var_os("WHY").is_some() { println!("box: {}", format!("{e:?}").chars().take(260).collect::<String>()); } None } _ => None })
        });
        let ran = trace.iter().any(|t| t.run);
        let w = match (boxed, members[1].clone()) {
            (None, None) => "neither builds", (None, Some(_)) => "box refuses, members build", (Some(_), None) => "box builds, a member does not",
            (Some(b), Some(m)) if members.iter().all(|x| x.as_ref() == Some(&m)) && b == m => if b.1 == 0 { "box and members agree, all held" } else { "box and members agree, some refuse" },
            (Some(b), Some(_)) if b.1 > 0 => "box leaves a face unread that members read",
            _ => "box and members DIFFER",
        };
        format!("{w}{}", if ran { " (run read over the box)" } else { "" })
    })).unwrap_or_else(|_| "panicked".into());
    *tally.entry(word).or_default() += 1;
}
