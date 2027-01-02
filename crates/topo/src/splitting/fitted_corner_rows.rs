//! The splitter at a corner of hooked splines
//! ([`crate::fitted_corner_rows`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{SplitPart, split};
use crate::fitted_corner_rows::{
    ROOF_END, ROOF_SECTION, V, cuts, hooked, prism, roof, short_and_long, tol, volume, whole,
};
use crate::test_support_fixtures::split_plane;
use geom_core::Point3;

/// **A prism split through its hooked corner has the volumes of the straight
/// one.** Red where a corner takes the splines' slopes: the base's corner reads
/// turned inside out, and the split refuses.
#[test]
fn a_corner_of_hooked_splines_splits_as_the_straight_one() {
    let mut wrong = Vec::new();
    for hooks in hooked() {
        let body = prism(&hooks);
        for (m, behind) in cuts() {
            let plane = split_plane(Point3::origin(), m, tol());
            let part = |part: &SplitPart<f64>| part.body().map_or(0.0, volume);
            let got = split(&body, &plane, tol()).map(|s| [part(&s.below), part(&s.above)]);
            let is = |got: f64, want: f64| (got - want).abs() < 1e-7;
            if !got
                .as_ref()
                .is_ok_and(|&[b, a]| is(b, behind) && is(a, whole() - behind))
            {
                wrong.push(format!("{hooks:?}, {m:?}: {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A split that leaves a stretch of spline too short for its two faces to tell
/// its direction has the closed form's volumes**, as one that leaves a longer
/// one has: a roof's ridge a metre long, cut beside its end. Red where the
/// corner refuses the short one.
#[test]
fn a_split_that_leaves_a_short_spline_edge_builds() {
    let body = roof(1.0);
    for left in short_and_long() {
        let at = Point3::new(-left, 0.0, 0.0);
        let cut = split(&body, &split_plane(at, V::unit_x(), tol()), tol()).unwrap();
        let [below, above] = [&cut.below, &cut.above].map(|part| part.body().map_or(0.0, volume));
        let want = [
            ROOF_END + ROOF_SECTION * (1.0 - left),
            ROOF_END + ROOF_SECTION * left,
        ];
        assert!((below - want[0]).abs() < 1e-7, "{below}, not {}", want[0]);
        assert!((above - want[1]).abs() < 1e-7, "{above}, not {}", want[1]);
    }
}
