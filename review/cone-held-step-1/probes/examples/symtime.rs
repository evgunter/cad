#![allow(clippy::all, clippy::pedantic, clippy::restriction, unreachable_pub, missing_docs)]
use geom_core::sym::deferred::with_deferred_session;
use geom_core::{ParamSymbol, Point2, Real, Sym, SymBudget, SymRetry, SymRules, Tol};
type S = Sym<f64>;
fn p(i: u64, v: f64) -> S { Sym::param(ParamSymbol::new(i), v) }
fn main() {
    // A stack of twelve cones with every radius a variable.
    let run = |n: u64| {
        let t = std::time::Instant::now();
        let (r, c) = with_deferred_session(SymBudget { max_terms: 256, max_degree: 128 }, SymRules::shipped(), SymRetry::none(), || {
            let mut m = vec![(Point2::new(p(0, 0.4), S::from_f64(0.0)), S::from_f64(0.0))];
            for i in 0..n { m.push((Point2::new(p(i + 1, 1.0 + 0.3 * ((i * 7 % 5) as f64)), p(100 + i, i as f64 * 0.5)), S::from_f64(0.0))); }
            m.push((Point2::new(p(50, 0.4), p(100 + n - 1, (n - 1) as f64 * 0.5)), S::from_f64(0.0)));
            let b = sweep::test_support::try_revolved_about_y_at::<S>(m, sweep::Revolution::Full, Tol::witness());
            b.map(|b| b.faces().count()).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>())
        });
        (t.elapsed().as_secs_f64(), r, format!("{c:?}"))
    };
    for n in [3, 12] { let mut best = f64::MAX; let mut last = None; for _ in 0..7 { let x = run(n); best = best.min(x.0); last = Some((x.1, x.2)); } println!("n {n} best {best:.4} s {last:?}"); }
}
