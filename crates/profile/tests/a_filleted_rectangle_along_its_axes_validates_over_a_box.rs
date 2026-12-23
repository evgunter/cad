//! **A filleted rectangle drawn along exact axes validates over a
//! macroscopic box**: `[0, w] × [0, 1]`, each side a line through an
//! authored point along an exact axis (`toward`), its right side at
//! `w = 2 ± h` and every corner filleted at `r = 0.25 ± h/5`, validated
//! guided by its `f64` record as a drive does, at `Sym<Interval>`.
//!
//! Each line is tangent to the fillets at its ends, so validation reads
//! one candidate per adjacent line×arc pair, the arc centre's foot on
//! the line, against the line's span (`profile::Gate::LineSpan`). Along an exact axis
//! the line's length and the foot's height are the same rational form,
//! so the margin at the shared end is zero over the box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session_rules;
use geom_core::{Interval, ParamSymbol, Point2, Sym, SymBudget, SymRules, Tol};
use profile::{
    ArcCarrierScalar, ConstructedLoop, ConstructedProfile, Open, PathError, SegmentKind,
    SketchPlane, Start,
};

type Lane = Sym<Interval>;

/// A parameter over `c ± h`, its bracket recorded as a drive mints it.
fn param(name: &str, c: f64, h: f64) -> Lane {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
        c - h,
        c + h,
    )
}

/// The rectangle, each side a line through an authored point along an
/// exact axis, each corner filleted at `r`.
fn rect<T: ArcCarrierScalar>(w: T, r: T, t: Tol) -> Result<ConstructedLoop<T>, PathError<T>> {
    let k = T::from_f64;
    let p = Open
        .at(Point2::new(k(1.0), k(0.0)))
        .toward(k(1.0), k(0.0), t)?
        .fillet(r, t)?
        .at(Point2::new(w, k(0.5)), t)?
        .toward(k(0.0), k(1.0), t)?
        .fillet(r, t)?
        .at(Point2::new(k(1.0), k(1.0)), t)?
        .toward(k(-1.0), k(0.0), t)?
        .fillet(r, t)?
        .at(Point2::new(k(0.0), k(0.5)), t)?
        .toward(k(0.0), k(-1.0), t)?
        .fillet(r, t)?;
    Ok(p.to(Start, t)?.loop_)
}

/// Red under: a line×arc pair's shared end read through a form that
/// does not cancel over the box (the `f64` quarter angle in place of
/// the exact axis refuses `profile::Gate::LineSpan` at `±8.1e-4` for `h = 0.01`).
#[test]
fn a_filleted_rectangle_along_its_axes_validates_over_a_box() {
    let tol = Tol::witness();
    let (_, structure) = ConstructedProfile::new(
        SketchPlane::xy(),
        vec![rect(2.0_f64, 0.25, tol).expect("the f64 loop")],
    )
    .validate_recording(tol)
    .expect("the f64 profile validates");
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for h in [0.01, 0.1] {
        let ((), _) = with_session_rules(budget, SymRules::shipped(), || {
            let (w, r) = (param("rect w", 2.0, h), param("rect r", 0.25, h / 5.0));
            let lp = rect(w, r, tol).unwrap_or_else(|e| panic!("±{h}: the path refuses {e:?}"));
            let vp = ConstructedProfile::new(SketchPlane::xy(), vec![lp])
                .validate_guided(tol, &structure)
                .unwrap_or_else(|e| panic!("±{h}: validation refuses {e:?}"));
            let arcs = vp.regions()[0]
                .outer()
                .segments()
                .iter()
                .filter(|s| matches!(s.kind, SegmentKind::Arc { .. }))
                .count();
            assert_eq!(arcs, 4, "±{h}: premise, one arc per filleted corner");
        });
    }
}
