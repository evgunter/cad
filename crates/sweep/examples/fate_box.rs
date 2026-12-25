//! REVIEW probe (PR 11167, never merged): prints whose corner lies inside
//! another print's edge, met with a plate over a box of the corner's place.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, SymRules, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support as st;
use topo::{BooleanResult, LoopBoundary};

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
type W = ((f64, f64), (f64, f64), (f64, f64));
const DOCS: [&[W]; 3] = [
    &[((180.0, 0.489), (225.0, 0.814), (0.625, 1.125)), ((270.0, 0.819), (0.0, 0.440), (0.75, 1.375)), ((0.0, 0.393), (90.0, 0.532), (0.25, 0.875))],
    &[((90.0, 0.821), (180.0, 0.431), (1.0, 1.875)), ((0.0, 0.348), (45.0, 0.390), (0.75, 1.5)), ((45.0, 0.398), (90.0, 0.378), (0.25, 0.875)), ((270.0, 0.507), (0.0, 0.383), (1.125, 2.0))],
    &[((135.0, 0.587), (225.0, 0.298), (1.75, 2.625)), ((90.0, 0.518), (180.0, 0.267), (0.5, 1.875)), ((270.0, 0.395), (315.0, 0.703), (0.625, 0.75)), ((0.0, 0.397), (45.0, 0.815), (1.375, 2.875))],
];
/// Wedge `which`'s range of x slides by `s`.
fn run<T>(doc: usize, which: usize, s: T, turn: usize, op: usize) -> (Result<String, String>, Recorded)
where
    T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes + geom_core::Bounds,
    T::Finished: std::ops::Deref<Target = topo::Body<T>>,
{
    let tol = Tol::witness();
    let c = T::from_f64;
    let prism = |p: Vec<(f64, f64)>, x0: T, len: f64| {
        let plane = st::sketch_from_axes(Point3::new(x0, c(0.0), c(0.0)), Vec3::new(c(0.0), c(1.0), c(0.0)), Vec3::new(c(0.0), c(0.0), c(1.0)), tol);
        let l = bulge_loop(p.into_iter().map(|(y, z)| (Point2::new(c(y), c(z)), T::zero())).collect());
        st::at_rest(&st::extruded(plane, vec![l], c(len), tol), tol)
    };
    let frame = Bracket::open();
    let mut lump = None;
    for (k, &(a, b, x)) in DOCS[doc].iter().enumerate() {
        let snap = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
        let at = |(d, f): (f64, f64)| { let d = d.to_radians(); (2.0 + f * snap(d.cos()), 1.0 + f * snap(d.sin())) };
        let mut p = vec![(2.0, 1.0), at(a), at(b)];
        p.rotate_left(turn);
        let w = prism(p, if k == which { c(x.0) + s } else { c(x.0) }, x.1 - x.0);
        lump = Some(match lump {
            None => w,
            Some(l) => match topo::union(&l, &w, tol) {
                Ok(BooleanResult::Body(b)) => b.body,
                Ok(BooleanResult::Empty) => return (Err("union empty".into()), frame.finish()),
                Err(e) => return (Err(format!("union {k}: {e:?}").chars().take(230).collect()), frame.finish()),
            },
        });
    }
    let slab = prism(vec![(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)], c(-1.0), 6.0);
    let lump = lump.unwrap();
    let r = match op {
        0 => topo::intersect(&lump, &slab, tol),
        _ => topo::subtract(&lump, &slab, tol),
    };
    let rec = frame.finish();
    (match r {
        Ok(BooleanResult::Body(b)) => Ok(cells(&b.body)),
        Ok(BooleanResult::Empty) => Ok("empty".into()),
        Err(e) => Err(format!("{e:?}").chars().take(230).collect()),
    }, rec)
}
fn main() {
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let signs = |r: &Recorded| r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
    let doc: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    for h in [1e-6, 1e-2] {
        if std::env::args().nth(2).is_some_and(|x| x != format!("{h:e}")) { continue; }
        for which in 0..DOCS[doc].len() {
            if std::env::args().nth(3).is_some_and(|x| x != which.to_string()) { continue; }
            for turn in 0..3 {
                for op in 0..2 {
                    let members: Vec<_> = [-1.0, 0.0, 0.37, 1.0].iter().map(|s| run::<f64>(doc, which, s * h, turn, op)).collect();
                    let agree = members.iter().all(|m| m.0 == members[1].0);
                    let line = std::panic::catch_unwind(|| geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                        let s = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("s")), Interval::from_bounds(-h, h), -h, h);
                        let (got, rec) = run::<Sym<Interval>>(doc, which, s, turn, op);
                        let same = match (&got, &members[1].0) { (Ok(a), Ok(b)) => if a == b { "SAME CELLS" } else { "OTHER CELLS" }.to_owned(), (Err(e), m) => format!("box refuses {e} (member ok {})", m.is_ok()), (Ok(_), Err(e)) => format!("member refuses {e}") };
                        let (x, y) = (signs(&rec), signs(&members[1].1));
                        let at = x.iter().zip(&y).position(|(a, b)| a != b);
                        let same = format!("{same}; lens {} {} first differ {:?}", x.len(), y.len(), at.map(|i| (i, x[i], y[i])));
                        format!("{same}; record alike {:?}; open {}", members.iter().map(|m| signs(&rec) == signs(&m.1)).collect::<Vec<_>>(), rec.escalations.len())
                    }).0);
                    println!("doc {doc} wedge {which} ±{h:e} turn {turn} op {op}: members agree {agree}; {}", line.unwrap_or_else(|_| "PANIC".into()));
                }
            }
        }
    }
}
