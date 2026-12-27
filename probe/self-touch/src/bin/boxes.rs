//! Whole decision records and outcomes, a box of poses against its members.
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget};
use hunt::{NAMES, Rng, tol};
use topo::test_support::{self as fx, finished};
use topo::{AtRestBody, Body, BooleanResult};
trait S: topo::AtRestPolicy<Finished = AtRestBody<Self>> + Decide + Bounds {}
impl<T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds> S for T {}
type Pts<'a, T> = &'a [(f64, f64, [T; 2])];
/// A prism along x over a (y, z) profile, each corner off its place by its last entry.
fn along<T: S>(p: Pts<T>, x: (T, T)) -> AtRestBody<T> {
    let mut body = Body::<T>::new();
    let q = |v: T| v * T::from_f64(0.25);
    let at = |y: f64, z: f64, end: f64| {
        let d = p.iter().find(|c| c.0 == y && c.1 == z).unwrap().2;
        Point3::new(q(if end == 0. { x.0 } else { x.1 }), q(T::from_f64(y) + d[0]), q(T::from_f64(z) + d[1]))
    };
    let flat: Vec<_> = p.iter().map(|c| (c.0, c.1)).collect();
    fx::prism_ops(&mut body, &flat, (0., 1.), at, fx::FaceGeometry::Certified, tol());
    fx::describe_as_intersections(&mut body, tol());
    finished("prism", body, tol())
}
fn pair<T: S>(pose: usize, s: T, t: T) -> (AtRestBody<T>, AtRestBody<T>) {
    let k = T::from_f64;
    let o = T::zero();
    let c = |y: f64, z: f64| (y, z, [o, o]);
    let un = |a: &AtRestBody<T>, b: &AtRestBody<T>| match topo::union(a, b, tol()) { Ok(BooleanResult::Body(r)) => r.body, _ => panic!("operand") };
    let lean = if pose == 5 { s } else { o };
    let narrow = along(&[(3., 2., [lean, o]), c(5., 2.), c(5., 3.)], (k(4.), k(5.)));
    let wide = along(&[c(1., 0.), c(6., 0.), c(6., 4.)], (k(3.), k(4.)));
    let a = un(&un(&along(&[c(4., 3.), c(6.5, 3.), c(6.5, 4.), c(4., 4.)], (k(4.), k(5.))), &narrow), &wide);
    let b = match pose {
        // The corner leaves the point along y, along z, or both.
        0 => along(&[(5., 3., [s, o]), c(6., 3.), c(6., 4.), (5., 4., [s, o])], (k(3.), k(4.))),
        1 => along(&[(5., 3., [o, s]), (6., 3., [o, s]), c(6., 4.), c(5., 4.)], (k(3.), k(4.))),
        2 => along(&[(5., 3., [s, t]), (6., 3., [o, t]), c(6., 4.), (5., 4., [s, o])], (k(3.), k(4.))),
        // The wall over the touching face leaves its plane.
        3 => along(&[c(5., 3.), c(6., 3.), c(6., 4.), c(5., 4.)], (k(3.), k(4.) + s)),
        // An edge of b turns through the touching face's edge.
        4 => along(&[c(5., 3.), (6., 3., [o, s]), c(5., 4.)], (k(2.), k(5.))),
        // The touching face's other edge turns, b still.
        5 => along(&[c(5., 3.), c(6., 3.), c(5., 4.)], (k(2.), k(5.))),
        // b's edge turns through the wide wedge's slope (4 in 5), run over the arc.
        6 => along(&[c(5., 3.), (7.5, 5., [o, s]), c(5., 4.)], (k(2.), k(5.))),
        // An edge through the point, moved along x and turned.
        7 => along(&[c(5., 2.), c(6., 2.), c(6., 5.), (5., 5., [t, o])], (k(2.), k(4.) + s)),
        8 => along(&[c(5., 2.), c(6., 2.), c(6., 5.), (5., 5., [s, o])], (k(2.), k(4.))),
        // Nothing at the point is touched: two far lengths.
        _ => along(&[c(5., 3.), (6., 3., [s, o]), (6., 4., [s, o]), c(5., 4.)], (k(3.) + t, k(4.))),
    };
    (a, b)
}
type Rec = (String, Recorded);
fn run<T: S>(pose: usize, s: T, t: T) -> Vec<Rec> {
    let (a, b) = pair(pose, s, t);
    (0..6).map(|k| {
        let (x, y) = if k % 2 == 1 { (&b, &a) } else { (&a, &b) };
        let log = Bracket::open();
        let r = match k / 2 { 0 => topo::union(x, y, tol()), 1 => topo::intersect(x, y, tol()), _ => topo::subtract(x, y, tol()) };
        let said = match r { Ok(BooleanResult::Empty) => "empty".into(), Ok(BooleanResult::Body(r)) => format!("body {} {} {}", r.body.vertices().count(), r.body.edges().count(), r.body.faces().count()), Err(e) => { if std::env::var("WHY").is_ok() { eprintln!("{}", format!("{e:?}").chars().take(1500).collect::<String>()); } format!("{:?}", e.kind()) } };
        (said, log.finish())
    }).collect()
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|sc| for w in 0..4usize { std::thread::Builder::new().stack_size(64<<20).spawn_scoped(sc, move || {
        let mut r = Rng(77 + w as u64);
        let want: Option<Vec<usize>> = std::env::args().nth(1).map(|a| a.split(',').map(|x| x.parse().unwrap()).collect());
        let top: f64 = std::env::args().nth(2).map_or(1., |a| a.parse().unwrap());
        for pose in (w..10).step_by(4) { if want.as_ref().is_some_and(|v| !v.contains(&pose)) { continue; } for half in [3e-10, 2.5e-9, 1e-7, 1e-3] { for off in [0., 1.5, 40.] {
            let mid = off * half; if half > top { continue; }
            let got = std::panic::catch_unwind(|| {
                with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || {
                    let p = |n: &str| Sym::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(mid - half, mid + half), mid - half, mid + half);
                    run(pose, p("s"), p("t"))
                }).0
            });
            let Ok(over) = got else { println!("pose {pose} half {half:e} mid {mid:e}: box build failed"); continue };
            let mut at: Vec<(f64, f64)> = vec![(-1.,-1.),(1.,-1.),(-1.,1.),(1.,1.),(0.,0.)];
            for _ in 0..4 { at.push((r.int(-1000, 1000) / 1000., r.int(-1000, 1000) / 1000.)); }
            let (mut closed, mut bad) = ([false; 6], Vec::new());
            for k in 0..6 { closed[k] = over[k].1.escalations.is_empty() && !over[k].0.contains("Escalated"); }
            for (u, v) in at {
                let Ok(m) = std::panic::catch_unwind(|| run(pose, mid + u * half, mid + v * half)) else { bad.push(format!("member ({u},{v}) build failed")); continue };
                for k in 0..6 { if !closed[k] { continue; }
                    if over[k].0 != m[k].0 { bad.push(format!("{} at ({u},{v}): box {} member {}", NAMES[k], over[k].0, m[k].0)); }
                    else if over[k].1.verdicts != m[k].1.verdicts {
                        let i = over[k].1.verdicts.iter().zip(&m[k].1.verdicts).position(|(x, y)| x != y);
                        bad.push(format!("{} at ({u},{v}): verdicts part at {i:?} of {}/{}: {:?}", NAMES[k], over[k].1.verdicts.len(), m[k].1.verdicts.len(), i.map(|i| (over[k].1.verdicts[i].clone(), m[k].1.verdicts[i].clone()))));
                    } }
            }
            println!("pose {pose} half {half:e} mid {mid:e}: closed {} of 6 [{}] parted {}", closed.iter().filter(|&&c| c).count(), over.iter().map(|o| o.0.clone()).collect::<Vec<_>>().join(","), bad.len());
            for b in bad.iter().take(if want.is_some() { 60 } else { 3 }) { println!("    PARTS {}", b.chars().take(600).collect::<String>()); }
        }}}
    }).unwrap(); });
}
