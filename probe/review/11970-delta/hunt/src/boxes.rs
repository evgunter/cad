//! A split over a box against its members: whole records and outcomes.
use crate::common::*;
use crate::draws;
use geom_core::k_stats::Recorded;
use geom_core::{Bounds, Decide, Interval, Point2, Point3, Vec3};
use sweep::test_support as st;
use topo::splitting::SplitPart;
pub struct Pose { pub turned: Option<f64>, pub l: Vec<((f64, f64), f64)>, pub z: (f64, f64), pub mv: Option<(usize, f64, f64)>, pub o: [f64; 3], pub od: [f64; 3], pub n: [f64; 3], pub nd: [f64; 3] }
pub fn build<T: Decide + Bounds + topo::AtRestPolicy>(q: &Pose, t: T) -> Option<(String, Recorded)> {
    let k = T::from_f64;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let l: Vec<(Point2<T>, T)> = q.l.iter().enumerate().map(|(i, &((x, y), b))| { let (mut a, mut c) = (k(x), k(y)); if let Some((j, dx, dy)) = q.mv { if j == i { a = a + k(dx) * t; c = c + k(dy) * t } } (Point2::new(a, c), k(b)) }).collect();
        let body = match q.turned { None => st::prism_at::<T>(l, k(q.z.0), k(q.z.1), tol()),
            Some(a) => st::revolved_about_y_at::<T>(l, if a > 6.2 { sweep::Revolution::Full } else { sweep::Revolution::Partial(k(a)) }, tol()) };
        let body = st::at_rest::<T>(&body, tol());
        let v = |a: [f64; 3], d: [f64; 3]| [0, 1, 2].map(|i| if d[i] == 0.0 { k(a[i]) } else { k(a[i]) + k(d[i]) * t });
        let (o, n) = (v(q.o, q.od), v(q.n, q.nd));
        let plane = topo::test_support::split_plane(Point3::new(o[0], o[1], o[2]), Vec3::new(n[0], n[1], n[2]), tol());
        geom_core::k_stats::detached(|| match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(&body, &plane, tol()))) {
            Ok(Ok(r)) => format!("ok {} {}", matches!(r.above, SplitPart::Body(_)), matches!(r.below, SplitPart::Body(_))), Ok(Err(e)) => format!("err {}", short(format!("{e:?}"))), Err(p) => format!("PANIC {}", panic_text(p)) })
    }));
    r.ok().map(|(s, run)| (s, run.recorded().clone()))
}
pub fn shut(run: &Recorded) -> bool { run.escalations.is_empty() && !run.marks.iter().any(|m| m.candidate().is_some_and(|(c, _)| !c.answered())) }
fn draw(r: &mut Rng) -> Pose {
    let turned = if r.f() < 0.35 { Some(r.pick(&[7.0, 7.0, 2.5, 4.0, 5.5])) } else { None };
    let l: Vec<((f64, f64), f64)> = if turned.is_some() {
        match r.n(4) { 0 => vec![(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)], 1 => vec![(0.0, 1.0), (2.0, 0.0), (2.0, 3.0), (0.0, 3.0)], 2 => vec![(0.0, 0.0), (1.5, 1.0), (0.5, 2.0), (0.0, 2.0)], _ => vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)] }.into_iter().map(|p| (p, 0.0)).collect()
    } else { match r.n(5) { 0 => vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 3.0), (2.0, 1.0), (0.0, 1.0)].into_iter().map(|p| (p, 0.0)).collect(),
        1 => vec![((0.0, 0.0), 0.0), ((4.0, 0.0), 0.3), ((4.0, 3.0), 0.0), ((2.0, 1.0), -0.2), ((0.0, 3.0), 0.0)],
        2 => vec![((0.0, 0.0), 0.0), ((3.0, 0.0), 0.0), ((3.0, 2.0), -0.4), ((1.0, 2.0), 0.2), ((0.0, 1.0), 0.0)],
        _ => draws::profile(r) } };
    let i = r.n(l.len()); let p = l[i].0; let z = (0.0, 2.0);
    let (o, dirs): ([f64; 3], Vec<[f64; 3]>) = if turned.is_none() {
        let j = (i + 1) % l.len(); let h = (i + l.len() - 1) % l.len(); let e = |j: usize| [l[j].0.0 - p.0, l[j].0.1 - p.1, 0.0]; let tan = |j: usize, b: f64, s: f64| { let d = e(j); let t = 2.0 * b.atan() * s; [d[0] * t.cos() + d[1] * t.sin(), d[1] * t.cos() - d[0] * t.sin(), 0.0] };
        ([p.0, p.1, r.pick(&[0.0, 2.0])], vec![tan(j, l[i].1, 1.0), tan(h, l[h].1, -1.0), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.5, 1.0, 0.25], [1.0, -1.0, 0.0]])
    } else { ([p.0, p.1, 0.0], vec![[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], { let q = l[(i + 1) % l.len()].0; [q.0 - p.0, q.1 - p.1, 0.0] }, { let q = l[(i + l.len() - 1) % l.len()].0; [q.0 - p.0, q.1 - p.1, 0.0] }, [1.0, 1.0, 0.5]]) };
    let x = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let n = loop { let n = x(r.pick(&dirs), r.pick(&dirs)); let m = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt(); if m > 1e-3 { break n.map(|v| v / m * r.pick(&[1.0])) } };
    let zero = [0.0; 3];
    let small = |r: &mut Rng| [r.pick(&[0.0, 1.0, -1.0]), r.pick(&[0.0, 1.0, 0.5]), r.pick(&[0.0, 1.0, -0.5])];
    let (mut od, mut nd, mut mv) = (zero, zero, None);
    match r.n(5) { 0 => od = small(r), 1 | 2 => nd = small(r), 3 => { od = small(r); nd = small(r) } _ => { if turned.is_none() { mv = Some((r.n(l.len()), r.pick(&[1.0, 0.0]), r.pick(&[1.0, -1.0]))); } else { nd = small(r) } } }
    Pose { turned, l, z, mv, o, od, n, nd }
}
pub fn run(from: u64, count: u64) {
    for seed in from..from + count {
        let mut r = Rng::new(seed);
        let q = draw(&mut r);
        let mut said = Vec::new();
        for (name, lo, hi) in [("0", 0.0, 0.0), ("1e-13", -1e-13, 1e-13), ("1e-10", -1e-10, 1e-10), ("in 1e-9", 1e-10, 7e-10), ("astride", 5e-10, 2e-9), ("1e-6", 1e-6, 2e-6), ("1e-3", 1e-3, 1.1e-3)] {
            let Some((b, rec)) = build(&q, Interval::from_bounds(lo, hi)) else { said.push(format!("{name}:nobody")); continue };
            let closes = shut(&rec) && !b.starts_with("PANIC");
            let mut state = if closes { format!("closes({})", &b[..b.len().min(24)]) } else { "open".into() };
            if closes { for f in [0.0, 0.5, 1.0, r.f()] { let at = lo + (hi - lo) * f;
                match build(&q, at) { None => state = "PARTS member has no body".into(), Some((m, g)) => {
                    if m != b { state = format!("PARTS-OUTCOME box {b} member {m} at {at:e}") } else if !(g.verdicts == rec.verdicts && g.marks == rec.marks) { let at_ = g.verdicts.iter().zip(&rec.verdicts).position(|(a, b)| a != b); state = format!("PARTS-RECORD at {at:e} verdict {at_:?} {}", at_.map(|i| format!("{:?} / {:?}", g.verdicts[i], rec.verdicts[i])).unwrap_or_default()); } } }
                if state.starts_with("PARTS") { break } } }
            else if b.starts_with("PANIC") { state = b }
            said.push(format!("{name}:{state}"));
        }
        println!("{seed} | {} | turned {:?} {:?} mv {:?} o {:?}+{:?}t n {:?}+{:?}t", said.join(" ; "), q.turned, q.l, q.mv, q.o, q.od, q.n, q.nd);
    }
}
pub fn slab() {
    let l: Vec<_> = [(0.0, 0.0), (-20.0, -4.0), (-8.0, -18.0), (-0.02, -0.1)].map(|p| (p, 0.0)).to_vec();
    for (lo, hi) in [(3e-9, 3e-9), (3e-9, 3.0001e-9), (3e-9, 3.1e-9), (3e-9, 4e-9), (3e-9, 8e-9)] {
        let q = Pose { turned: None, l: l.clone(), z: (0.0, 1.0), mv: None, o: [0.0, 0.0, 1.0], od: [0.0; 3], n: [0.0, 0.0, 1.0], nd: [0.0, 1.0, 0.0] };
        match build(&q, Interval::from_bounds(lo, hi)) { None => println!("tilt [{lo:e}, {hi:e}] no body"), Some((b, rec)) => {
            let same = [lo, 0.5 * (lo + hi), hi].map(|t| build(&q, t).map(|(m, g)| (m == b, g.verdicts == rec.verdicts && g.marks == rec.marks)));
            println!("tilt [{lo:e}, {hi:e}] {b} shut {} members (outcome, record) {same:?}", shut(&rec)) } }
    }
}
