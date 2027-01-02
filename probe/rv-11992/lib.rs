#![allow(dead_code)]
pub use geom_core::*;
pub use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules, with_session_retry, SymRetry, SymCounts};
pub use topo::{AtRestPolicy, Body, AtRestBody, Isometry, FaceKey, EdgeKey, clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EmbeddingReport, embedded}};
pub use sweep::{Revolution, test_support::{finished, prism, prism_at, revolved_about_y_at, try_revolved_about_y_at}};
pub use std::collections::BTreeSet;
pub type Boxed = Sym<Interval>;
pub fn tol() -> Tol { Tol::witness() }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Round { Rod, Pot, Dome, Frustum, Torus }
pub const ALL: [Round; 5] = [Round::Rod, Round::Pot, Round::Dome, Round::Frustum, Round::Torus];
pub fn round<T: Decide + AtRestPolicy>(kind: Round, m: T) -> Body<T> {
    let zero = T::zero();
    if kind == Round::Rod {
        let at = |x: f64| Point2::new(T::from_f64(x), zero);
        return prism(vec![(at(-0.5), T::one()), (at(0.5), T::one())], T::from_f64(0.9) + m, tol());
    }
    let p = |x: f64, y: f64| Point2::new(x / 64.0, y / 64.0).map(T::from_f64);
    let base = |x: f64| Point2::new(T::from_f64(x / 64.0), m);
    let arc = |a, b, c| profile::bulge_from_center(a, b, c, profile::ArcSweep::Ccw);
    let mut v = vec![(base(0.0), zero), (base(4.0), zero)];
    match kind {
        Round::Rod => unreachable!(),
        Round::Pot => v.extend([(p(4.0, 1.0), arc(p(4.0, 1.0), p(3.0, 8.0), p(0.0, 4.0))), (p(3.0, 8.0), zero), (p(0.0, 8.0), zero)]),
        Round::Dome => v.extend([(p(4.0, 1.0), arc(p(4.0, 1.0), p(0.0, 3.0), p(0.0, -2.0))), (p(0.0, 3.0), zero)]),
        Round::Frustum => v.extend([(p(2.0, 8.0), zero), (p(0.0, 8.0), zero)]),
        Round::Torus => v.extend([(p(4.0, 1.0), arc(p(4.0, 1.0), p(3.0, 8.0), p(1.0, 4.0))), (p(3.0, 8.0), zero), (p(0.0, 8.0), zero)]),
    }
    revolved_about_y_at(v, Revolution::Full, tol())
}
pub fn over<R>(half: f64, ask: impl FnOnce(Boxed) -> R) -> R { over_c(half, ask).0 }
pub fn over_c<R>(half: f64, ask: impl FnOnce(Boxed) -> R) -> (R, SymCounts) {
    let b = SymBudget { max_terms: 64, max_degree: 8 };
    with_session_rules(b, SymRules::shipped(), || { let n = ParamSymbol::new(test_utils::symbol_id("s")); ask(Sym::param_over(n, Interval::from_bounds(-half, half), -half, half)) })
}
pub fn asked<T: Decide + CertifiedBounds + topo::CertifiedPolicy>(b: &Body<T>, cap: usize) -> Result<EmbeddingReport, String> {
    let g = topo::geometric(b, tol()).map_err(|e| { let s=format!("{e:?}"); s.chars().take(160).collect::<String>() })?;
    Ok(ask_geo(b, &g, cap))
}
pub fn ask_geo<T: Decide + CertifiedBounds + topo::CertifiedPolicy>(b: &Body<T>, g: &topo::Geometric<'_, T>, cap: usize) -> EmbeddingReport {
    let f = b.faces().map(|(f, _)| f).collect();
    embedded(g, f, Band::linear(tol()).unwrap(), Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: cap })
}
pub fn say(r: &EmbeddingReport) -> String { let v = format!("{:?}", r.verdict); format!("{} splits {}", v.chars().take(90).collect::<String>(), r.receipt.splits) }
#[cfg(feature = "head")]
pub fn held<T: Real>(b: &Body<T>, f: &topo::Tier3Facts<T>) -> Vec<BTreeSet<EdgeKey>> { b.faces().map(|(k, _)| f.on_surface(k).collect()).collect() }
pub fn big<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> std::thread::Result<R> { std::thread::Builder::new().stack_size(1 << 30).spawn(f).unwrap().join() }
