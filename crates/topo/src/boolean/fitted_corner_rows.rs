//! The Boolean at a corner of hooked splines
//! ([`crate::fitted_corner_rows`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{BooleanError, BooleanResult, intersect, subtract, union};
use crate::fitted_corner_rows::{V, cuts, hooked, prism, roof, short_and_long, tol, volume, whole};
use crate::test_support_fixtures::brick;
use crate::{AtRestBody, Body};
use geom_core::{Affine3, Point3};

/// The brick six wide and three deep, its top's middle the origin and its
/// top's outward normal along `m`.
fn under(m: V) -> AtRestBody<f64> {
    let body: Body<f64> = brick((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0), tol());
    let m = m.normalize();
    let axis = V::unit_z().cross(m).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, m.z.acos());
    let turn = geom_core::test_support::rigid(&turn, tol());
    let body = crate::transform_rigid(&body, &turn).unwrap();
    crate::finish::finish(crate::Built::of(body), tol()).unwrap()
}

/// **A prism cut by a brick's face through its hooked corner has the volumes of
/// the straight one**, in every operation. Red where a corner takes the
/// splines' slopes: the base's corner reads turned inside out and each refuses,
/// some as broken invariants of the kernel's own.
#[test]
fn a_corner_of_hooked_splines_is_cut_as_the_straight_one() {
    let mut wrong = Vec::new();
    for hooks in hooked() {
        let body = prism(&hooks);
        for (m, behind) in cuts() {
            let brick = under(m);
            let of = |got: Result<BooleanResult<f64>, BooleanError>| {
                got.map(|got| got.body().map_or(0.0, |b| volume(&b.body)))
            };
            let front = whole() - behind;
            for (op, got, want) in [
                ("∩", of(intersect(&body, &brick, tol())), behind),
                ("∖", of(subtract(&body, &brick, tol())), front),
                ("∪", of(union(&body, &brick, tol())), 108.0 + front),
            ] {
                if !got.as_ref().is_ok_and(|&v| (v - want).abs() < 1e-7) {
                    wrong.push(format!("{hooks:?}, {m:?}, {op}: {got:?}, not {want}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A corner that a spline leaves too short for its two faces to tell its
/// direction refuses**, though the body is certified at rest, and the corner of
/// a longer one builds: a roof cut through its ridge's end.
#[test]
fn a_corner_of_an_edge_with_no_direction_refuses() {
    let brick = under(V::unit_x());
    let [short, long] = short_and_long().map(|length| {
        let body = roof(length);
        [
            intersect(&body, &brick, tol()),
            subtract(&body, &brick, tol()),
            union(&body, &brick, tol()),
        ]
    });
    for got in short {
        assert!(
            matches!(got, Err(BooleanError::EdgeDirectionUnread { .. })),
            "{got:?}"
        );
    }
    // The end past the ridge is a pyramid, and behind it stands the other and
    // the ridge's own stretch.
    let end = 0.005 * 2.0 / 3.0;
    let behind = end + 0.005 * short_and_long()[1];
    for (got, want) in long.into_iter().zip([behind, end, 108.0 + end]) {
        let got = volume(&got.unwrap().body().unwrap().body);
        assert!((got - want).abs() < 1e-7, "{got}, not {want}");
    }
}
