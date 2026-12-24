#![allow(warnings)]
use geom_core::k_stats::Bracket;
use geom_core::{Decide, Interval, ParamSymbol, Point2, Point3, Real as _, Sym, SymBudget, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};

fn go<T: Decide + topo::AtRestPolicy>(what: &str, w: T, zs: &[f64], degree: usize, bulge: [f64; 3], grow: f64) {
    let tol = Tol::witness();
    let zero = T::zero();
    let sections: Vec<_> = zs.iter().enumerate().map(|(i, &z)| {
        let g = T::from_f64(1.0 + grow * i as f64);
        let corners = [(zero, zero), (w * g, zero), (w * g, g), (zero, g)];
        let mut chain = corners.map(|(x, y)| (Point2::new(x, y), zero)).to_vec();
        chain[0].1 = T::from_f64(bulge[0]); chain[1].1 = T::from_f64(bulge[1]); chain[2].1 = T::from_f64(bulge[2]);
        Profile::new(SketchPlane::xy_at(Point3::new(zero, zero, T::from_f64(z))), vec![bulge_loop(chain)]).validate(tol)
    }).collect::<Result<_, _>>().unwrap_or_else(|e| panic!("section {e:?}"));
    let b = Bracket::open();
    let l = sweep::test_support::loft_profiles_construction(&sections, degree, tol);
    let bl = b.finish();
    let l = match l { Ok(l) => l, Err(e) => { eprintln!("SCR {what}: BUILD REFUSED {}", e.to_string().chars().take(200).collect::<String>()); return } };
    let one = format!("{:?}", l.one_wall_junctions.iter().map(|j| format!("{:?}", j.1)).collect::<Vec<_>>());
    let b = Bracket::open();
    let fin = topo::finish(topo::Built::of(l.body), tol);
    let r = b.finish();
    let mut n = std::collections::BTreeMap::new();
    for e in &r.escalations { *n.entry(e.predicate()).or_insert(0) += 1; }
    eprintln!("SCR {what}: one-wall {one}; build escalations {}; finish {} decisions {} escalations {n:?}", bl.escalations.len(), fin.err().map(|e| e.to_string().chars().take(160).collect::<String>()).unwrap_or("ok".into()), r.verdicts.len());
}

#[test]
fn scratch_rational() {
    for (name, zs, d, bulge, grow) in [
        ("two sections, one arc", vec![0.0, 1.0], 1, [0.0, 0.4, 0.0], 0.0),
        ("two sections, two arcs meeting", vec![0.0, 1.0], 1, [0.3, 0.4, 0.0], 0.0),
        ("two sections, arcs, growing", vec![0.0, 1.0], 1, [0.3, 0.4, 0.0], 0.3),
        ("three sections degree 1", vec![0.0, 1.0, 2.0], 1, [0.3, 0.4, 0.0], 0.3),
        ("three sections degree 2", vec![0.0, 1.0, 2.0], 2, [0.3, 0.4, 0.0], 0.3),
    ] {
        let w = std::panic::AssertUnwindSafe(|| go::<f64>(&format!("{name}, f64"), 2.0, &zs, d, bulge, grow));
        let _ = std::panic::catch_unwind(w);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| go::<Interval>(&format!("{name}, Interval no width"), Interval::from_f64(2.0), &zs, d, bulge, grow)));
        for half in [0.0, 1e-6] {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| geom_core::sym::with_session(SymBudget { max_terms: 4096, max_degree: 32 }, || {
                let b: Sym<Interval> = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("boxed_loft")), Interval::from_bounds(2.0 - half, 2.0 + half), 2.0 - half, 2.0 + half);
                go(&format!("{name}, Sym ±{half:e}"), b, &zs, d, bulge, grow);
            })));
        }
    }
}
