//! REVIEW probe (PR 11156, never merged): a square tube and a unit ball over
//! a box. Does the box keep the seam piece that its members keep?
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, SymRules, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support as st;
use topo::{BooleanResult, LoopBoundary};

/// The faces' loops by key, whether a face runs an edge both ways, and the
/// arena's vertices: two runs that agree here kept the same edges.
fn cells<T: Decide + topo::AtRestPolicy>(b: &topo::Body<T>) -> String {
    let of = |l| match b.get_loop(l).unwrap().boundary {
        LoopBoundary::Cycle { first } => b.loop_cycle(first).unwrap().iter().map(|&h| {
            let h = b.get_half_edge(h).unwrap();
            format!("{:?}{:?}", h.start, h.edge)
        }).collect::<Vec<_>>().join(" "),
        LoopBoundary::Empty { .. } => "point".to_owned(),
    };
    b.faces().map(|(k, f)| format!("{k:?}:{}|{}", of(f.outer), f.rings.iter().map(|&r| of(r)).collect::<Vec<_>>().join("|"))).collect::<Vec<_>>().join("\n")
}
fn run<T>(p: [T; 3], turns: [usize; 2], op: usize) -> (Result<String, String>, Recorded)
where
    T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes + geom_core::Bounds,
    T::Finished: std::ops::Deref<Target = topo::Body<T>>,
{
    let tol = Tol::witness();
    let c = T::from_f64;
    let [z0, half, bore] = p;
    let sq = |h: T, turn: usize| {
        let mut v = vec![(-h, z0 - h), (h, z0 - h), (h, z0 + h), (-h, z0 + h)];
        v.rotate_left(turn);
        bulge_loop(v.into_iter().map(|(y, z)| (Point2::new(y, z), T::zero())).collect())
    };
    let plane = st::sketch_from_axes(Point3::origin(), Vec3::new(c(0.0), c(1.0), c(0.0)), Vec3::new(c(0.0), c(0.0), c(1.0)), tol);
    let tube = st::extruded(plane, vec![sq(half, turns[0]), sq(bore, turns[1])], c(3.0), tol);
    let ball = st::ball_poled_z_at(T::one(), Vec3::new(c(0.0), c(0.0), c(0.0)), tol);
    let (tube, ball) = (st::at_rest(&tube, tol), st::at_rest(&ball, tol));
    let frame = Bracket::open();
    let r = match op {
        0 => topo::intersect(&tube, &ball, tol),
        1 => topo::subtract(&tube, &ball, tol),
        _ => topo::union(&tube, &ball, tol),
    };
    let rec = frame.finish();
    (match r {
        Ok(BooleanResult::Body(b)) => Ok(cells(&b.body)),
        Ok(BooleanResult::Empty) => Ok("empty".into()),
        Err(e) => Err(format!("{e:?}").chars().take(170).collect()),
    }, rec)
}
fn main() {
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let signs = |r: &Recorded| r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
    let which: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    for (k, name) in ["height", "width", "bore"].iter().enumerate().filter(|(k, _)| *k == which) {
        for base in [[0.0, 0.2, 0.1], [0.3, 0.2, 0.1]] {
            for h in [1e-6, 1e-3] {
                for turns in [[0, 0], [1, 3], [2, 1]] {
                    for op in 0..2 {
                        let members: Vec<_> = [-1.0, 0.0, 0.37, 1.0].iter().map(|s| { let mut p: [f64; 3] = base; p[k] += s * h; run::<f64>(p, turns, op) }).collect();
                        let members_agree = members.iter().all(|m| m.0 == members[1].0);
                        let line = std::panic::catch_unwind(|| geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                            let mut p = base.map(<Sym<Interval> as geom_core::Real>::from_f64);
                            let (lo, hi) = (base[k] - h, base[k] + h);
                            p[k] = Sym::param_over(ParamSymbol::new(test_utils::symbol_id(name)), Interval::from_bounds(lo, hi), lo, hi);
                            let (got, rec) = run::<Sym<Interval>>(p, turns, op);
                            let same = match (&got, &members[1].0) { (Ok(a), Ok(b)) => if a == b { "SAME CELLS" } else { "OTHER CELLS" }.to_owned(), (Err(e), _) => format!("box refuses {e}"), (Ok(_), Err(e)) => format!("member refuses {e}") };
                            format!("{same}; record alike {}; open {}", signs(&rec) == signs(&members[1].1), rec.escalations.len())
                        }).0);
                        println!("{name} base {base:?} ±{h:e} corners {turns:?} op {op}: members agree {members_agree}; {}", line.unwrap_or_else(|_| "PANIC".into()));
                    }
                }
            }
        }
    }
}
