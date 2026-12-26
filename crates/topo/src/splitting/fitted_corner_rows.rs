//! The splitter at a corner of hooked splines
//! ([`crate::fitted_corner_rows`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{SplitError, SplitPart, SplitReduceError, split};
use crate::fitted_corner_rows::{V, cuts, hooked, prism, roof, short_and_long, tol, volume, whole};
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
/// its direction refuses**, and one that leaves a longer one builds: a roof's
/// ridge a metre long, cut beside its end.
#[test]
fn a_split_that_leaves_an_edge_with_no_direction_refuses() {
    let body = roof(1.0);
    let [short, long] = short_and_long().map(|left| {
        let at = Point3::new(-left, 0.0, 0.0);
        split(&body, &split_plane(at, V::unit_x(), tol()), tol())
    });
    assert!(
        matches!(
            short,
            Err(SplitError::Reduce(
                SplitReduceError::EdgeDirectionUnread { .. }
            ))
        ),
        "{short:?}"
    );
    let long = long.unwrap();
    let parts = [&long.below, &long.above].map(|part| part.body().map_or(0.0, volume));
    assert!(
        (parts[0] + parts[1] - volume(&body)).abs() < 1e-7,
        "{parts:?}"
    );
}
