//! **A split along one side of a reflex corner ties there, and a box over the
//! tie says so or stays open.** An L's plane passes the edge at its inner
//! corner and leaves the floor's side there by `off` at the side's far vertex.
//! Up to the band's zero the side lies in the plane, and the plane's other ray
//! runs on into the 270° of the floor and the lid. No other direction of the
//! corner is asked.
//!
//! A box that stands inside the zero closes with its members' own record, and
//! one astride either edge of the band, or in it, is refused or left open.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Recorded;
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};
use topo::Body;
use topo::test_support as fx;

/// The L, its inner corner at `(2, 1)`.
const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (4.0, 0.0),
    (4.0, 3.0),
    (2.0, 3.0),
    (2.0, 1.0),
    (0.0, 1.0),
];

/// The L split through its inner edge by the plane that passes `off` under the
/// side's far vertex `(0, 1)`: its refusal if it has one, and what was recorded.
fn split_at<T>(off: T) -> (Result<(), String>, Recorded)
where
    T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let k = T::from_f64;
    let mut body = Body::<T>::new();
    let map = |x, y, z| Point3::new(k(x), k(y), k(z));
    fx::prism_ops(
        &mut body,
        &L,
        (0.0, 2.0),
        map,
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut body, tol);
    let body = fx::finished("the L", body, tol);
    let normal = Vec3::new(-off * k(0.5), k(1.0), k(0.0));
    let plane = fx::split_plane(map(2.0, 1.0, 0.0), normal, tol);
    let (built, run) = geom_core::k_stats::detached(|| {
        let split = topo::split(&body, &plane, tol);
        split.map(|_| ()).map_err(|e| format!("{e:?}"))
    });
    (built, run.recorded().clone())
}

/// Whether the record leaves nothing open.
fn shut(run: &Recorded) -> bool {
    let unread = |m: &geom_core::k_stats::Mark| m.candidate().is_some_and(|(c, _)| !c.answered());
    run.escalations.is_empty() && !run.marks.iter().any(unread)
}

#[test]
fn a_split_along_a_reflex_corners_side_ties_at_the_bands_edge() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (zero, clear) = (band.zero(), band.escalate());
    // The wall under the side reaches farther than the side does, and the cut's
    // own edges are described in the plane, so the tie holds to less than the zero.
    let boxes = [
        ("inside the zero", [0.1 * zero, 0.4 * zero], true),
        ("about the side itself", [-0.1 * zero, 0.1 * zero], true),
        ("astride the zero", [0.9 * zero, 1.1 * zero], false),
        ("in the band", [1.1 * zero, 0.9 * clear], false),
        ("astride the band's end", [0.9 * clear, 1.1 * clear], false),
    ];
    for (name, [lo, hi], closes) in boxes {
        for sign in [1.0, -1.0] {
            let ends = [lo * sign, hi * sign];
            let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
            let (built, over) = split_at(Interval::from_bounds(lo, hi));
            assert_eq!(
                built.is_ok() && shut(&over),
                closes,
                "{name}, {sign}: {built:?}"
            );
            if !closes {
                continue;
            }
            for at in [lo, 0.5 * (lo + hi), hi] {
                let (built, member) = split_at(at);
                assert_eq!(built, Ok(()), "{name}: the member at {at:e}");
                let parts = member
                    .verdicts
                    .iter()
                    .zip(&over.verdicts)
                    .position(|(a, b)| a != b);
                assert!(
                    member.verdicts == over.verdicts && member.marks == over.marks,
                    "{name}, at {at:e}: parts at {parts:?} of {} and {}",
                    member.verdicts.len(),
                    over.verdicts.len()
                );
            }
        }
    }
}
