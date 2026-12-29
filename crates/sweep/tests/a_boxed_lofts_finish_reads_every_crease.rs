//! **Finishing a loft over a box leaves nothing undecided**: a `2 × 1`
//! rectangle lofted `1` up to its copy, straight or with the far section
//! sheared, its width or its height over a box. Check 4 carries a crease's
//! sign along an edge by how far each wall's normal turns, and a wall of a
//! boxed loft is a chart that moves.
//!
//! The finish alone is read. The build's own record can part from its `f64`
//! witness's over a box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::{Interval, ParamSymbol, Point2, Point3, Real as _, Sym, SymBudget, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};

/// What the finish of the loft leaves undecided, by predicate: its width
/// `2 ± half`, or its height `1 ± half` where `tall`, the far section's far
/// side `shear` along.
fn left_undecided(half: f64, shear: f64, tall: bool) -> Vec<geom_core::Predicate> {
    let tol = Tol::witness();
    let c = if tall { 1.0 } else { 2.0 };
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 32,
    };
    let (undecided, _) = geom_core::sym::with_session(budget, || {
        let boxed: Sym<Interval> = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("boxed_loft")),
            Interval::from_bounds(c - half, c + half),
            c - half,
            c + half,
        );
        let (zero, one) = (Sym::from_f64(0.0), Sym::from_f64(1.0));
        let (w, h) = if tall {
            (Sym::from_f64(2.0), boxed)
        } else {
            (boxed, one)
        };
        let section = |z, shear: f64| {
            let far = w + Sym::from_f64(shear);
            let corners = [(zero, zero), (w, zero), (far, one), (zero, one)];
            let chain = corners.map(|(x, y)| (Point2::new(x, y), zero)).to_vec();
            Profile::new(
                SketchPlane::xy_at(Point3::new(zero, zero, z)),
                vec![bulge_loop(chain)],
            )
            .validate(tol)
            .expect("the section validates")
        };
        let sections = [section(zero, 0.0), section(h, shear)];
        let lofted = sweep::test_support::loft_profiles_construction(
            &sections,
            &sweep::LoftEnds::default(),
            &sweep::LoftMatch::InOrder,
            1,
            tol,
        )
        .expect("the loft builds");
        let bracket = Bracket::open();
        topo::finish(topo::Built::of(lofted.body), tol).expect("the loft finishes");
        let left = bracket.finish().escalations;
        left.iter().map(|e| e.predicate()).collect::<Vec<_>>()
    });
    undecided
}

/// **Every crease beside a moving wall is read**, from a sixteenth of the
/// tolerance to a centimeter. Red where a wall's normal turn is read only
/// off a net whose every number is one point: each strut's
/// `geom_brep::WedgeChartRead::Span` is left undecided.
#[test]
fn a_boxed_lofts_finish_reads_every_crease() {
    let sixteenth = Tol::witness().eps() / 16.0;
    for (half, shear, tall) in [
        (sixteenth, 0.0, false),
        (sixteenth, 0.0, true),
        (1e-2, 0.3, false),
    ] {
        assert_eq!(
            left_undecided(half, shear, tall),
            [] as [geom_core::Predicate; 0],
            "± {half:e}, shear {shear}, tall {tall}"
        );
    }
}
