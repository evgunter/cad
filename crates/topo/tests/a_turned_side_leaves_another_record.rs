//! **No turn of a point's side is lost from the record**, though its
//! rays leave nothing but the side (`topo::ray_walk::walk`): members of a
//! concave prism whose notch slides, read at points about it, and boxes
//! of them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Interval, Point3, Sign, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
use topo::{AtRestPolicy, Body, PointInSolidError, SolidContainment};

/// A U-shaped prism; `off` slides the notch's floor corner, tilting two
/// walls.
fn notched<T: geom_core::Decide + AtRestPolicy>(off: T, tol: Tol) -> Body<T> {
    let mut body = Body::<T>::new();
    let corners = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (2.0, 2.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let map = |x: f64, y: f64, z: f64| {
        let at = |v: f64| T::from_f64(v);
        let y = if (x, y) == corners[4] {
            at(y) + off
        } else {
            at(y)
        };
        Point3::new(at(x), y, at(z))
    };
    prism_ops(
        &mut body,
        &corners,
        (0.0, 1.0),
        map,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

type Read = (Result<SolidContainment, PointInSolidError>, Recorded);

fn read<T: geom_core::Decide + AtRestPolicy>(body: &Body<T>, q: [f64; 3]) -> Read {
    let tol = Tol::witness();
    let q = Point3::new(T::from_f64(q[0]), T::from_f64(q[1]), T::from_f64(q[2]));
    let scope = Bracket::open();
    let side = topo::point_in_solid(body, q, Band::linear(tol).unwrap(), tol);
    (side, scope.finish())
}

fn points() -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for x in [-0.5, 0.5, 1.0, 1.25, 1.75, 2.0, 2.5, 3.5] {
        for y in [-0.5, 0.5, 0.75, 1.0, 1.0625, 1.25, 1.5, 2.0, 2.5] {
            for z in [-0.25, 0.0, 0.5, 1.5] {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// An answer leaves one row, its own, whether rays or the boundary pass
/// gave it; and where two members answer
/// differently their records differ, at the side's own row wherever each
/// was placed by rays.
#[test]
fn members_that_answer_differently_hold_different_records() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let offs = [
        0.0,
        eps / 16.0,
        -eps / 16.0,
        eps / 2.0,
        1e-6,
        -1e-6,
        0.03,
        -0.3,
        0.3,
        0.9,
    ];
    let bodies: Vec<_> = offs.iter().map(|&o| notched(o, tol)).collect();
    let (mut turned, mut by_rays) = (0, 0);
    for q in points() {
        let reads: Vec<Read> = bodies.iter().map(|b| read(b, q)).collect();
        for (side, log) in &reads {
            let rows: Vec<_> = log
                .verdicts
                .iter()
                .filter(|v| v.predicate == topo::SolidPointRead::Read.erased())
                .map(|v| v.sign)
                .collect();
            match side {
                Ok(SolidContainment::In) => assert_eq!(rows, [Sign::Negative], "{q:?}"),
                Ok(SolidContainment::Out) => assert_eq!(rows, [Sign::Positive], "{q:?}"),
                Ok(SolidContainment::OnBoundary) => assert_eq!(rows, [Sign::Zero], "{q:?}"),
                Err(_) => assert!(rows.is_empty() && !log.escalations.is_empty(), "{q:?}"),
            }
            assert!(
                log.verdicts.iter().all(|v| {
                    [
                        topo::SolidPointRead::OnPlane.erased(),
                        topo::SolidPointRead::Read.erased(),
                        topo::LoopRead::PolygonSegment.erased(),
                        topo::LoopRead::PolygonBoundary.erased(),
                        topo::LoopRead::PolygonRead.erased(),
                    ]
                    .contains(&v.predicate)
                }),
                "{q:?}: a ray's step reached the record: {log:?}"
            );
        }
        for (i, (a, la)) in reads.iter().enumerate() {
            for (b, lb) in &reads[i + 1..] {
                let (Ok(a), Ok(b)) = (a, b) else { continue };
                if a != b {
                    turned += 1;
                    assert_ne!(
                        la.verdicts, lb.verdicts,
                        "{q:?}: a turned side left one record"
                    );
                }
                by_rays += usize::from(*a != SolidContainment::OnBoundary);
            }
        }
    }
    assert!(
        turned > 20 && by_rays > 100,
        "the points turn sides and are placed by rays: {turned}, {by_rays}"
    );
}

/// A box answers only what every member answers, and then leaves nothing
/// undecided: a crossing order that a ray's count did without is no part of
/// its answer. One that refuses says on what: a point off the notch's floor
/// by a distance in the band's gap.
#[test]
fn a_box_answers_as_its_members_or_escalates() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let off_the_floor = [1.5, 1.0 + f64::midpoint(band.zero(), band.escalate()), 0.5];
    let (mut answered, mut refused, mut like) = (0, 0, 0);
    for (mid, half) in [(0.0, eps / 16.0), (0.3, eps / 8.0)] {
        let boxed = notched(Interval::from_bounds(mid - half, mid + half), tol);
        let members: Vec<_> = [-1.0, -0.5, 0.0, 0.5, 1.0]
            .iter()
            .map(|t| notched(mid + t * half, tol))
            .collect();
        for q in points().into_iter().chain([off_the_floor]) {
            let (side, log) = read(&boxed, q);
            match side {
                Ok(side) => {
                    answered += 1;
                    assert!(log.escalations.is_empty(), "{q:?} over {mid}: {log:?}");
                    for m in &members {
                        let (got, member) = read(m, q);
                        // A member may refuse in band; it never answers otherwise.
                        if let Ok(got) = got {
                            assert_eq!(got, side, "{q:?} over {mid} ± {half}");
                            like += usize::from(member.verdicts == log.verdicts);
                        }
                    }
                }
                Err(_) => {
                    assert!(
                        !log.escalations.is_empty(),
                        "{q:?}: a refusal passed in silence"
                    );
                    refused += 1;
                }
            }
        }
    }
    assert!(
        answered > 100 && refused > 0 && like > 0,
        "boxes answer and refuse: {answered}, {refused}, {like} members alike"
    );
}
