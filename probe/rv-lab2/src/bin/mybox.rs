//! Probe, never merged: a wide plate with two holes that stand on a square's side,
//! met with the square, over a box of one length, against its members: the whole
//! decision record, the cells and every contact record. `edge_box <half width>`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, SymRules, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support as st;
use topo::BooleanResult;
type P = (f64, f64);

fn cells<T: Decide + topo::AtRestPolicy>(b: &topo::Body<T>) -> String {
    let f: Vec<_> = b.faces().map(|(k, f)| (k, b.loop_vertices(f.outer), f.rings.iter().map(|&r| b.loop_vertices(r)).collect::<Vec<_>>())).collect();
    format!("s{} e{} {f:?}", b.solids().count(), b.edges().count())
}
/// `pose`, what `s` moves (block [-2,2] by [-2,2], 1 high in y; a V-ring of radius 1.2 on its top):
/// 0 a square hole inside, along x; 1 the same, a corner near the circle; 2 a hole outside, near it; 3 the radius, holes on both sides;
/// 4 the radius, a hole a hair inside; 5 a groove from side to side, a hole each side of it; 6 the same with the hole a hair beside the groove's line;
/// 7 the ring and the groove, the groove moves; 8 two rings, the inner radius; 9 the ring and a groove within it, that moves.
fn run<T>(pose: usize, base: f64, s: T, op: usize) -> (Result<String, String>, Recorded)
where
    T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes + geom_core::Bounds,
    T::Finished: std::ops::Deref<Target = topo::Body<T>>,
{
    let tol = Tol::witness(); let c = T::from_f64; let s = c(base) + s; let z = c(0.0);
    let solid = |o: Point3<T>, u: Vec3<T>, v: Vec3<T>, p: Vec<(T, T)>, h: T| { let l = bulge_loop(p.into_iter().map(|(x, y)| (Point2::new(x, y), T::zero())).collect()); st::at_rest(&st::extruded(st::sketch_from_axes(o, u, v, tol), vec![l], h, tol), tol) };
    let up = |p: Vec<(T, T)>, y0: f64, h: f64| solid(Point3::new(z, c(y0), z), Vec3::new(z, z, c(1.0)), Vec3::new(c(1.0), z, z), p.into_iter().map(|(x, y)| (y, x)).rev().collect(), c(h));
    let sq = |x: T, y: T, r: f64| up(vec![(x - c(r), y - c(r)), (x + c(r), y - c(r)), (x + c(r), y + c(r)), (x - c(r), y + c(r))], -1.0, 3.0);
    let ring = |r: T| { let v = vec![(Point2::new(r, c(1.0)), z), (Point2::new(r - c(0.15), c(-0.5)), z), (Point2::new(r + c(0.15), c(-0.5)), z)]; st::at_rest(&st::revolved_about_y_at(v, sweep::Revolution::Full, tol), tol) };
    let gr = |x0: f64, l: f64, y: T| solid(Point3::new(c(x0), z, z), Vec3::new(z, c(1.0), z), Vec3::new(z, z, c(1.0)), vec![(c(1.0), y), (c(-0.5), y - c(0.1)), (c(-0.5), y + c(0.1))], c(l));
    let frame = Bracket::open();
    let r = (|| -> Result<String, String> {
        let body = |w: &str, r| match r { Ok(BooleanResult::Body(b)) => Ok(b), Ok(BooleanResult::Empty) => Err("empty".to_owned()), Err(e) => Err(format!("{w}: {}", format!("{e:?}").chars().take(170).collect::<String>())) };
        let mut p = up(vec![(c(-2.0), c(-2.0)), (c(2.0), c(-2.0)), (c(2.0), c(2.0)), (c(-2.0), c(2.0))], 0.0, 1.0);
        let (mut holes, mut tools) = match pose {
            0 => (vec![sq(s, z, 0.2)], vec![ring(c(1.2))]),
            1 => (vec![sq(c(-1.0) + s, z, 0.1), sq(c(1.6), z, 0.1)], vec![ring(c(1.2))]),
            2 => (vec![sq(c(1.35) + s, z, 0.1), sq(z, z, 0.1)], vec![ring(c(1.2))]),
            3 => (vec![sq(z, z, 0.1), sq(c(1.7), z, 0.1)], vec![ring(c(1.2) + s)]),
            4 => (vec![sq(c(1.0), z, 0.1)], vec![ring(c(1.2) + s)]),
            5 => (vec![sq(z, c(1.0), 0.1), sq(z, c(-1.0), 0.1)], vec![gr(-3.0, 6.0, s)]),
            6 => (vec![sq(z, c(0.1002), 0.1), sq(c(1.0), c(-1.0), 0.1)], vec![gr(-3.0, 6.0, s)]),
            7 => (vec![sq(z, z, 0.1)], vec![ring(c(1.2)), gr(-3.0, 6.0, c(1.6) + s)]),
            8 => (vec![sq(z, z, 0.1)], vec![ring(c(1.2)), ring(c(0.6) + s)]),
            _ => (vec![sq(c(0.5), c(0.5), 0.1)], vec![ring(c(1.2)), gr(-0.4, 0.8, s)]),
        };
        if op % 2 == 1 { tools.reverse(); holes.reverse(); }
        for h in &holes { p = body("hole", topo::subtract(&p, h, tol))?.body; }
        let mut last = None;
        if op / 2 == 0 { for t in &tools { let x = body("cut", topo::subtract(last.as_ref().map_or(&p, |b: &topo::BooleanBody<T>| &b.body), t, tol))?; last = Some(x); } }
        else { let mut t = tools.remove(0); for x in &tools { t = body("u", topo::union(&t, x, tol))?.body; } last = Some(body("less", topo::subtract(&p, &t, tol))?); }
        let out = last.unwrap();
        Ok(format!("{} contacts {:?}", cells(&out.body), out.contacts().rows().iter().map(|r| r.record.cells()).collect::<Vec<_>>()))
    })();
    (r, frame.finish())
}
fn main() {
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let signs = |r: &Recorded| r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
    let h: f64 = std::env::args().nth(1).unwrap().parse().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    std::thread::scope(|sc| for which in 0..10 { std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(sc, move || {
        for base in [0.0, 1.5 * zero, if which==1 {-0.1 - 0.0} else if which==2 {-0.05 + 0.5*h} else if which==4 {-0.1+0.004168+0.5*h} else if which==6 {0.5*h} else {3e-3}] {
            for op in 0..4 {
                let members: Vec<_> = [-1.0, 0.0, 0.37, -0.713, 0.0091, 1.0].iter().map(|s| run::<f64>(which, base, s * h, op)).collect();
                let said = std::panic::catch_unwind(|| geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                    let s = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("s")), Interval::from_bounds(-h, h), -h, h);
                    let (got, rec) = run::<Sym<Interval>>(which, base, s, op);
                    let alike = signs(&rec) == signs(&members[1].1);
                    let ring = |r: &Recorded| r.verdicts.clone();
                    let holds = got.is_ok() && alike && rec.escalations.is_empty();
                    let bad = holds && members.iter().any(|m| m.0 != got);
                    format!("{}box {} open {} alike {alike} decisions {}/{}", if bad { "WRONG " } else if holds { "CERT " } else { "" }, got.as_ref().map_or_else(|e| format!("refuses {e}"), |_| "builds".into()), rec.escalations.len(), ring(&rec).len(), ring(&members[1].1).len())
                }).0);
                let m: Vec<_> = members.iter().map(|m| m.0.as_ref().map_or_else(|e| e.chars().take(60).collect::<String>(), |c| c.chars().take(8).collect())).collect();
                println!("which {which} base {base:e} ±{h:e} op {op}: {} | {m:?}", said.unwrap_or_else(|_| "PANIC".into()));
            }
        }
    }).unwrap(); });
}
