//! **A filleted corner extruded over a box is read by tier 3′ at every
//! joint of its arc**: an L whose inner corner is filleted with the path
//! verbs, one of the fillet's radius and its two legs' directions boxed,
//! extruded at the symbolic box scalar, finished, and handed to
//! `validate_pseudomanifold` with no record. On each cap the arc meets
//! each leg at a tangent joint and each wall's edge at its foot; every one
//! is a shared vertex, and none is a finding.
//!
//! Red where the pose of a line and an arc solves again for the meeting
//! their ends share: over the box the tangent's stretch reads turns wide
//! (`curve_pair_pose_level_arc`, any of the three) and the wall edge's
//! crossing loses its basin (`curve_pair_pose_basin`, a direction boxed).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session_rules;
use geom_core::{Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol};
use profile::{
    ArcCarrierScalar, ConstructedLoop, ConstructedProfile, Open, PathError, SketchPlane, Start,
};
use sweep::test_support::taken;
use sweep::{ExtrudeSide, Extrusion, extrude};

type Boxed = Sym<Interval>;

/// The L, its corner filleted at `r` between legs along `(dx, 0)` and
/// `(0, dy)`.
fn ell<T: ArcCarrierScalar>(
    [dx, r, dy]: [T; 3],
    t: Tol,
) -> Result<ConstructedLoop<T>, PathError<T>> {
    let k = T::from_f64;
    let at = |x: f64, y: f64| Point2::new(k(x), k(y));
    let p = Open
        .at(at(0.0, 0.0))
        .line_to(at(3.0, 0.0), t)?
        .line_to(at(3.0, 1.0), t)?
        .toward(dx, k(0.0), t)?
        .fillet(r, t)?
        .toward(k(0.0), dy, t)?
        .to(at(1.0, 3.0), t)?
        .line_to(at(0.0, 3.0), t)?;
    Ok(p.line_to(Start, t)?.loop_)
}

#[test]
fn a_boxed_fillets_joints_are_read_by_the_census() {
    let tol = Tol::witness();
    let at = [-1.0, 0.5, 1.0];
    let (_, structure) = ConstructedProfile::new(
        SketchPlane::xy(),
        vec![ell::<f64>(at, tol).expect("the f64 loop")],
    )
    .validate_recording(tol)
    .expect("the f64 profile validates");
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for (i, what) in ["dx", "r", "dy"].into_iter().enumerate() {
        let h = 1e-4;
        with_session_rules(budget, SymRules::shipped(), || {
            let mut p = at.map(Boxed::from_f64);
            let (lo, hi) = (at[i] - h, at[i] + h);
            p[i] = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
            let lp = ell(p, tol).unwrap_or_else(|e| panic!("{what}: the path refuses {e:?}"));
            let profile = ConstructedProfile::new(SketchPlane::xy(), vec![lp])
                .validate_guided(tol, &structure)
                .unwrap_or_else(|e| panic!("{what}: validation refuses {e:?}"));
            let along = Extrusion::Distance {
                depth: Boxed::from_f64(0.5),
                side: ExtrudeSide::Along,
            };
            let leaf = extrude(&profile, along, tol)
                .unwrap_or_else(|e| panic!("{what}: the door refuses {e:?}"))
                .body;
            let body = taken::<Boxed>(leaf, tol)
                .unwrap_or_else(|e| panic!("{what}: the finish refuses {e:?}"));
            let read = body.validate_pseudomanifold(&topo::ContactRecords::default(), tol);
            assert!(read.is_ok(), "{what} ± {h:e}: {read:?}");
        });
    }
}
