//! Review probe of PR 10340: every bound of the stage held under a rigorous
//! upper bound on the spans' distance (head only).
#![allow(clippy::all, clippy::unwrap_used, clippy::panic, missing_docs)]
use geom::{Conic, Curve3, StoresFoot};
use geom_core::Band;
use geom_core::test_support::RawEnds;

use super::Span;
use super::pose::some_apart_bound;
use super::review_k7_probe::{Side, case, span, up, upper};

fn bounds<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> Vec<T> {
    let axis = |c: &Curve3<T>| c.conic().map(Conic::axis);
    let (na, nb) = (axis(a.carrier()), axis(b.carrier()));
    let mut out = Vec::new();
    some_apart_bound((a, na.or(nb).unwrap()), (b, nb.or(na).unwrap()), band, |g| { out.push(g); false });
    out
}
fn terms(s: &Side) -> f64 {
    s.0.conic().map_or_else(|| s.1.0.abs() + s.1.1.abs(), |k| k.speed_hi())
}

#[test]
fn review_k7_bounds() {
    let f = |k: &str, d: f64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let eps = f("K7_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (seed, n) = (f("K7_SEED", 1.0) as u64, f("K7_N", 300.0) as u64);
    let (mut read, mut wrong, mut worst, mut worst_all, mut lost) = (0, 0, f64::MIN, f64::MIN, 0);
    for i in 0..n {
        let (a, b, class) = case(seed, i, band);
        if a.0.conic().is_none() && b.0.conic().is_none() { continue }
        let u = upper(&a, &b);
        let (ai, bi) = (up(&a), up(&b));
        let tt = terms(&a) + terms(&b);
        let charge = geom_core::rounding_charge(tt);
        let half = f64::EPSILON * 0.5;
        let at_f = bounds(&span(&a.0, a.1, a.2), &span(&b.0, b.1, b.2), band);
        let at_i = bounds(&span(&ai.0, ai.1, a.2), &span(&bi.0, bi.1, b.2), band);
        for (lane, g) in at_f.into_iter().map(|g| ("f64", g)).chain(at_i.into_iter().map(|g| ("ivl", g.lo()))) {
            if g.is_nan() || g == f64::NEG_INFINITY { continue }
            read += 1;
            if lane == "f64" {
                worst = f64::max(worst, (g + charge - u) / (half * tt));
                // the same against terms with the run's coordinates in
                let c = [a.0.eval(a.1.0), b.0.eval(b.1.0)].iter().map(|p| p.x.abs().max(p.y.abs()).max(p.z.abs())).fold(0.0, f64::max);
                worst_all = f64::max(worst_all, (g + charge - u) / (half * (tt + c)));
            }
            if g > u {
                wrong += 1; if lane == "ivl" { println!("IVLWRONG {i} {class} {g:e} {u:e}"); }
                if g >= band.escalate() && u < band.escalate() { lost += 1; }
                if wrong < 12 { println!("WRONG {i} {class} {lane} bound {g:e} upper {u:e} over {:e} charge {charge:e} terms {tt:e}", g - u); }
            }
        }
    }
    println!("K7 eps {eps:e} seed {seed}: read {read} wrong {wrong} definite-wrong {lost} worst uncharged {worst:.2} half-ulps of terms, {worst_all:.2} of terms+coords");
}

/// The module docs' "A bound short of `e` says nothing, and leaves nothing
/// on the log", asked of the stage alone: a segment crossing an ellipse's
/// arc in its plane, so no bound answers. Red at the head.
#[test]
fn review_k7_a_stage_that_does_not_answer_leaves_nothing_on_the_log() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let e = super::meet_rows::ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 2.0, 1.0);
    let l = super::meet_rows::line([0.0; 3], [0.0, 1.0, 0.0]);
    let (a, b) = (Span::new(&e, (1.0, 2.0)), Span::new(&l, (0.5, 1.5)));
    let br = geom_core::k_stats::Bracket::open();
    let got = bounds(&a, &b, band);
    let rec = br.finish();
    assert!(got.iter().all(|g| *g < band.escalate()), "{got:?}");
    assert!(rec.verdicts.is_empty() && rec.escalations.is_empty(), "{:?} {:?}", rec.verdicts, rec.escalations);
}
