#![allow(clippy::all)]
thread_local!{ static OUT: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
macro_rules! say { ($($t:tt)*) => { OUT.with(|o| o.borrow_mut().push(format!($($t)*))) }; }
pub(crate) use say;
use geom_core::{Band, Decide, Interval, Point3, Sym, Tol};
use topo::test_support as fx;
use topo::{Body, CarrierRegion, RegionCell, RegionMeets, region_meeting};
fn tol() -> Tol { Tol::witness() }
const X: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
const R: [(f64, f64); 10] = [(-1., -2.), (3., -2.), (3., 2.), (1., 2.), (1., 1.), (2., 1.), (2., -1.), (0., -1.), (0., 0.), (-1., 0.)];
fn rec<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(t: T) -> Vec<(String, String, Vec<String>, usize)> {
    let k = T::from_f64;
    let prism = |c: &[(f64, f64)]| { let mut b = Body::<T>::new();
        fx::prism_ops(&mut b, c, (0.0, 1.0), |u, v, z| Point3::new(if u == 3.0 { k(u) + t } else { k(u) }, k(v), k(z)), fx::FaceGeometry::Certified, tol());
        fx::describe_as_intersections(&mut b, tol()); fx::finished("p", b, tol()) };
    let (x, r) = (prism(&X), prism(&R));
    let held = topo::union(&x, &r, tol()).unwrap(); let held = &held.body().unwrap().body;
    let far = prism(&[(5., 5.), (6., 5.), (6., 6.), (5., 6.)]);
    let half = prism(&[(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (0.0, 1.0)]);
    let mut out = vec![];
    for (n, a, b) in [("x,r", &x, &r), ("r,x", &r, &x), ("held,x", held, &x), ("x,held", &x, held), ("held,r", held, &r), ("r,held", &r, held), ("held,held", held, held), ("held,far", held, &far), ("held,half", held, &half), ("half,held", &half, held)] {
        for (o, op) in [("+", topo::BooleanOp::Union), ("&", topo::BooleanOp::Intersect), ("-", topo::BooleanOp::Subtract)] {
            let (res, run) = geom_core::k_stats::detached(|| topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()).map(|r| r.body().is_some()));
            let q = run.recorded();
            out.push((format!("{n} {o}"), format!("{res:?}").chars().take(40).collect(), q.verdicts.iter().map(|v| format!("{:?} {:?} {:?}", v.predicate, v.sign, v.role)).collect(), q.escalations.len()));
        }
    }
    out
}
#[test]
fn probe_out() {
    let e = tol().eps(); let band = Band::linear(tol()).unwrap();
    let top = |b: &Body<f64>| b.faces().map(|(f, _)| f).find(|&f| b.loop_vertices(b.get_face(f).unwrap().outer).unwrap().iter().all(|&v| b.get_point(b.get_vertex(v).unwrap().point).unwrap().z == 1.0)).unwrap();
    let block = fx::brick::<f64>((0., 1.), (0., 1.), (0., 1.), tol());
    for y in [0.0, 0.5, 1.0] { for w in [-30.0, -5.0, -3.0, -1.2, -0.5, 0.0, 0.5, 1.2, 3.0, 5.0, 9.0, 12.0, 30.0] {
        let o = fx::brick::<f64>((1.0 - w * e, 2.0), (y, y + 1.0), (0., 1.), tol());
        let m = region_meeting(CarrierRegion::new(&block, RegionCell::Face(top(&block)), false), CarrierRegion::new(&o, RegionCell::Face(top(&o)), false), band).and_then(|m| m.at_least(RegionMeets::Area));
        crate::zz_cl::say!("y {y} overlap {w} eps: {}", format!("{m:?}").chars().take(90).collect::<String>());
    } }
    let half = 1e-4;
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    let (over, _) = geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), || rec(Sym::<Interval>::param_over(geom_core::ParamSymbol::new(1), Interval::from_bounds(-half, half), -half, half)));
    let mem = [-half, 0.0, half].map(|t| rec(t));
    for (i, o) in over.iter().enumerate() {
        let same = [0, 1, 2].map(|m| mem[m][i].2 == o.2 && mem[m][i].3 == 0);
        let p = mem[0][i].2.iter().zip(&o.2).position(|(a, b)| a != b);
        crate::zz_cl::say!("{:<12} {:<40} box {:<40} n {} {} open {} same {same:?} {}", o.0, mem[0][i].1, o.1, mem[0][i].2.len(), o.2.len(), o.3, p.map_or(String::new(), |p| format!("part {p} {} | {}", mem[0][i].2[p], o.2[p])));
    }
    panic!("PROBE\n{}", OUT.with(|o| o.borrow().join("\n")));
}
