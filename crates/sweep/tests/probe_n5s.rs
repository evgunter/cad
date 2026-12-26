//! probe
#![allow(clippy::unwrap_used, clippy::panic)]
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session;
use geom_core::{Affine3, Interval, ParamSymbol, Point2, Point3, RigidMotion, Sym, SymBudget, Tol, Vec3};
use std::f64::consts::{FRAC_PI_2, PI};
use sweep::test_support::prism_at;
use topo::test_support::finished;
type Boxed = Sym<Interval>;
type Said = (String, Vec<String>, Vec<String>);
fn run<T: topo::AtRestPolicy + geom_core::Decide + geom_core::Bounds>(p: T, turn: usize, swap: bool) -> Said {
    let tol = Tol::witness();
    let k = T::from_f64;
    let pt = |x: f64, y: f64, b: f64| (Point2::new(k(x), k(y)), k(b));
    let disc = finished("disc", prism_at::<T>(vec![pt(0., 0., 0.), pt(1., 0., (PI / 8.0).tan()), pt(0., 1., 0.)], T::zero(), k(2.0) + p, tol), tol);
    let block = prism_at::<T>(vec![pt(0., 0., 0.), pt(1., 0., 0.), pt(1., 2., 0.), pt(0., 2., 0.)], T::zero(), k(1.0), tol);
    let axis = [Vec3::unit_z(), Vec3::unit_x(), Vec3::unit_y()][turn / 4];
    let block = if turn % 4 == 0 { block } else {
        let by = geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), axis, k(FRAC_PI_2 * (turn % 4) as f64)), tol);
        topo::transform_rigid(&block, &by).unwrap()
    };
    let block = finished("block", topo::transform_rigid(&block, &RigidMotion::translation(Vec3::new(k(0.0), k(-0.5), k(0.5))).unwrap()).unwrap(), tol);
    let br = Bracket::open();
    let got = if swap { topo::union(&block, &disc, tol) } else { topo::union(&disc, &block, tol) };
    let log = br.finish();
    (got.map_or_else(|e| format!("{e:?}").chars().take(200).collect(), |_| "ok".into()),
     log.verdicts.iter().map(|v| format!("{:?} {:?}", v.predicate, v.sign)).collect(),
     log.escalations.iter().map(|e| format!("{:?}", e.source)).collect())
}
#[test]
fn probe_n5s() {
    for turn in std::env::var("TURNS").unwrap().split(',').map(|t| t.parse().unwrap()) { for swap in [false, true] {
        let at = run::<f64>(0.0, turn, swap);
        eprintln!("N5S turn {turn} swap {swap} f64: {} open {:.600}", at.0, format!("{:?}", at.2));
        for half in [7.304586919617096e-6, 1e-8] {
            let budget = SymBudget { max_terms: 4096, max_degree: 128 };
            let over = with_session(budget, || run::<Boxed>(Sym::param_over(ParamSymbol::new(test_utils::symbol_id("p")), Interval::from_bounds(-half, half), -half, half), turn, swap)).0;
            let first = at.1.iter().zip(&over.1).position(|(x, y)| x != y);
            eprintln!("N5S turn {turn} swap {swap} half {half:e}: {} open {} verdicts {} vs {} first {first:?} {:?} {:?}", over.0, over.2.len(), at.1.len(), over.1.len(), first.map(|i| &at.1[i]), first.map(|i| &over.1[i]));
            if half < 1e-7 { if let Some(i) = first {
                for j in i.saturating_sub(14)..i + 12 { eprintln!("W {j} {:<60} | {}", at.1[j], over.1[j]); }
                let mut n = std::collections::BTreeMap::<&str, [i64; 2]>::new();
                for v in &at.1 { n.entry(v).or_default()[0] += 1; } for v in &over.1 { n.entry(v).or_default()[1] += 1; }
                for (v, [x, y]) in n { if x != y { eprintln!("D {v}: f64 {x} box {y}"); } }
            } }
            for e in over.2.iter().take(4) { eprintln!("     {e:.400}"); }
        }
    } }
}
