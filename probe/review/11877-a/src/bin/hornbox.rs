//! Whole records over a box that moves a horn's edge or its corner, against members.
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Sym, SymBudget};
use hunt::{NAMES, Rng, tol};
use sweep::test_support as st;
use topo::{AtRestBody, BooleanResult};
trait S: topo::AtRestPolicy<Finished = AtRestBody<Self>> + Decide + Bounds {}
impl<T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds> S for T {}
type L<T> = Vec<(Point2<T>, T)>;
fn k<T: S>(x: f64) -> T { T::from_f64(x) }
fn corner<T: S>(tan: [f64; 2], turns: [T; 2], reach: T, off: [T; 2]) -> L<T> {
    let deg = |a: T| a * k(std::f64::consts::PI / 180.);
    let at = |a: T, r: T| { let a = deg(a); Point2::new(r * a.cos() + off[0], r * a.sin() + off[1]) };
    let b = |t: T| { let q = deg(t) * k(0.25); q.sin() / q.cos() };
    let e = [k::<T>(tan[0]) + turns[0] * k(0.5), k::<T>(tan[1]) - turns[1] * k(0.5)];
    vec![(at(T::zero(), T::zero()), b(turns[0])), (at(e[0], reach), T::zero()), (at((e[0] + e[1]) * k(0.5), reach * k(1.1)), T::zero()), (at(e[1], reach), b(turns[1]))]
}
fn pair<T: S>(pose: usize, s: T) -> (AtRestBody<T>, AtRestBody<T>) {
    let up = |l: L<T>, a: f64, b: f64| st::at_rest(&st::prism_at(l, k(a), k(b - a), tol()), tol());
    let un = |a: &AtRestBody<T>, b: &AtRestBody<T>| match topo::union(a, b, tol()) { Ok(BooleanResult::Body(r)) => r.body, Ok(_) => panic!(), Err(e) => panic!("operand {:?}", e.kind()) };
    let (h, c) = (0.9f64, 0.3f64); let sn = h * c; let rise = (1. - (1. - sn * sn).sqrt()) / c; let bg = (sn.asin() / 2.).tan();
    let p = |x: f64, y: f64| Point2::new(k::<T>(x), k::<T>(y));
    let z = T::zero();
    let thr = vec![(p(-h, rise), k(bg)), (p(h, rise), z), (p(h, 1.2), z), (p(-h, 1.2), z)];
    let slab = vec![(p(-0.6, -0.15), z), (p(0.6, -0.15), z), (p(0.6, 0.6), z), (p(-0.6, 0.6), z)];
    let (t, r, off) = match pose { 0 => (s * k(10.), z, [z, z]), 1 => (z, s, [z, z]), 2 => (z, z, [s, z]), _ => (z, z, [z, z]) };
    let u = corner([270., 360.], [k(-30.), k::<T>(30.) + t], k::<T>(0.5) + r, off);
    let bt = if pose == 3 { s * k(10.) } else { z };
    let b = corner([45., 135.], [bt, k::<T>(-60.) + bt], k(0.45), if pose == 4 { [z, s] } else { [z, z] });
    let a = un(&un(&up(thr, 1., 2.), &up(u, 1., 2.)), &up(slab, 0., 1.));
    (a, up(b, 0.4, 1.))
}
fn run<T: S>(pose: usize, s: T) -> Vec<(String, Recorded)> {
    let (a, b) = pair(pose, s);
    (0..6).map(|i| { let (x, y) = if i % 2 == 1 { (&b, &a) } else { (&a, &b) }; let log = Bracket::open();
        let r = match i / 2 { 0 => topo::union(x, y, tol()), 1 => topo::intersect(x, y, tol()), _ => topo::subtract(x, y, tol()) };
        let said = match r { Ok(BooleanResult::Empty) => "empty".into(), Ok(BooleanResult::Body(r)) => format!("body {} {} {}", r.body.vertices().count(), r.body.edges().count(), r.body.faces().count()), Err(e) => format!("{:?}", e.kind()) };
        (said, log.finish()) }).collect()
}
fn main() {
    let show = std::env::var("WHY").is_ok(); if !show { std::panic::set_hook(Box::new(|_| {})); }
    std::thread::scope(|sc| for w in 0..4usize { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, move || {
        let mut r = Rng(5 + w as u64); let mut i = 0;
        for half in [3e-10, 1e-7, 1e-3] { for pose in 0..5 { for mid in [0., 3. * half] { i += 1; if i % 4 != w { continue; } if std::env::args().nth(1).is_some_and(|a| !a.split(',').any(|x| x == format!("{pose}:{half:e}"))) { continue; }
            let t = std::time::Instant::now();
            let got = std::panic::catch_unwind(|| with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || run(pose, Sym::param_over(ParamSymbol::new(test_utils::symbol_id("s")), Interval::from_bounds(mid - half, mid + half), mid - half, mid + half))).0);
            eprintln!("box {pose} {half:e} {mid:e} {:?}", t.elapsed());
            let ats: Vec<f64> = [-1., 0., 1.].into_iter().chain((0..3).map(|_| r.int(-1000, 1000) / 1000.)).collect();
            let mem: Vec<_> = ats.iter().map(|&u| std::panic::catch_unwind(|| run(pose, mid + u * half)).ok()).collect();
            let of = |m: &Option<Vec<(String, Recorded)>>| m.as_ref().map_or("unbuilt".into(), |m| m.iter().map(|x| x.0.clone()).collect::<Vec<_>>().join(","));
            let Ok(over) = got else { println!("pose {pose} {half:e} at {mid:e}: box operand unbuilt; members {}", of(&mem[1])); continue };
            let (mut closed, mut bad) = (0, vec![]);
            for j in 0..6 { if !over[j].1.escalations.is_empty() { continue; } closed += 1;
                for (m, u) in mem.iter().zip(&ats) { let Some(m) = m else { bad.push(format!("{} member {u} unbuilt", NAMES[j])); continue };
                    if m[j].0 != over[j].0 { bad.push(format!("{} at {u}: box {} member {}", NAMES[j], over[j].0, m[j].0)); } else if m[j].1.verdicts != over[j].1.verdicts { let q = over[j].1.verdicts.iter().zip(&m[j].1.verdicts).position(|(a, b)| a != b); bad.push(format!("{} at {u}: verdicts part {q:?} {:?}", NAMES[j], q.map(|q| (over[j].1.verdicts[q].clone(), m[j].1.verdicts[q].clone())))); } } }
            println!("pose {pose} {half:e} at {mid:e}: closed {closed} [{}] members [{}] parted {}", over.iter().map(|x| x.0.clone()).collect::<Vec<_>>().join(","), of(&mem[1]), bad.len());
            for b in bad.iter().take(2) { println!("   PARTS {}", b.chars().take(420).collect::<String>()); }
        }}}
    }).unwrap(); });
}
