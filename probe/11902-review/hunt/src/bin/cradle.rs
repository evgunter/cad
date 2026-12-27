//! A pin's lower half wall in a half-round cradle, lifted by a box: the gap in depth about one axis is undecided, about the other it clears.
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session;
use geom_core::{Decide, Interval, ParamSymbol, RigidMotion, Sym, SymBudget, Tol, Vec3};
use topo::hunt11902::{MODE, read};
use topo::test_support::{CylFrame, cyl_wall_sheet};
use topo::Body;
fn go<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes>(r: f64, turn: (f64, f64), lift: T, up: f64, swap: bool, main: bool) -> String {
    let tol = Tol::witness(); let pi = core::f64::consts::PI;
    let (mut a, mut b) = (Body::<T>::new(), Body::<T>::new());
    let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(0.25), (pi, 2.0 * pi), (0.0, 0.2), tol);
    let fb = cyl_wall_sheet(&mut b, CylFrame::canonical(r), turn, (0.0, 0.2), tol);
    let b = topo::transform_rigid(&b, &RigidMotion::translation(Vec3::new(T::zero(), lift, T::from_f64(up))).unwrap()).unwrap();
    let br = Bracket::open();
    let ans = if swap { read(main, true, (&b, fb), (&a, fa), &[]) } else { read(main, true, (&a, fa), (&b, fb), &[]) };
    let run = br.finish();
    format!("{ans:?} said {:?} open {:?}", run.verdicts.iter().filter(|_| !main).map(|v| (v.predicate.to_string(), v.sign)).collect::<Vec<_>>(), run.escalations.iter().map(|e| (e.predicate().to_string(), e.source.terminal_sliver)).collect::<Vec<_>>())
}
fn main() {
    let pi = core::f64::consts::PI;
    for (what, turn) in [("half", (pi, 2.0 * pi)), ("less than half", (1.1 * pi, 1.9 * pi))] {
    for (lo, hi) in [(-1e-4, 1e-4), (0.0, 1e-3), (3e-4, 7e-4), (4.9e-4, 5.1e-4), (6e-4, 1e-3)] {
        for swap in [false, true] {
            println!("\n{what} lift {lo:e}..{hi:e} swap {swap}");
            for (mode, main) in [(0u8, true), (0, false), (9, false)] {
                MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
                let boxed = with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || {
                    let x = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("lift")), Interval::from_bounds(lo, hi), lo, hi);
                    go(0.2495, turn, x, 0.0, swap, main)
                }).0;
                println!("  {} box {boxed}", if main { "main" } else if mode == 9 { "head, beside-dropped" } else { "head" });
            }
            MODE.store(0, std::sync::atomic::Ordering::Relaxed);
            println!("  members {} | {} | {}", go(0.2495, turn, lo, 0.0, swap, false), go(0.2495, turn, 0.5 * (lo + hi), 0.0, swap, false), go(0.2495, turn, hi, 0.0, swap, false));
        }
    } }
}
