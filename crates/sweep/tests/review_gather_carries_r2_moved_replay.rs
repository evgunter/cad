//! Reviewer probe (PR 7723 re-review): a `⊔`'s box-scalar replay holds its
//! arrivals' kept verdicts for its taker (`Replay::assembled`), and
//! `Replay::moved_by` clones them unmoved while the body moves. A taker
//! of the moved replay then carries the un-moved facts over the moved
//! body. Measured on a body with tied vertices (a plane tangent to a
//! hole's wall), whose ties hold directions: the tie's facts on the
//! taken body against the same arrival moved as a finished body.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Bounds, Point2, Point3, RigidMotion, Tol, UnitVec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use std::sync::Arc;
use sweep::test_support::{brick, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, AtRestPolicy, FinishedBody, Isometry, LeafBody};

fn tol() -> Tol {
    Tol::witness()
}

fn p<T: geom_core::Decide>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

fn circle<T: geom_core::Decide>(r: f64) -> ProfileLoop<T> {
    bulge_loop(vec![
        (p(r, 0.0), T::from_f64(1.0)),
        (p(-r, 0.0), T::from_f64(1.0)),
    ])
}

fn rect<T: geom_core::Decide>(x0: f64, y0: f64, x1: f64, y1: f64) -> ProfileLoop<T> {
    let z = T::from_f64(0.0);
    bulge_loop(vec![
        (p(x0, y0), z),
        (p(x1, y0), z),
        (p(x1, y1), z),
        (p(x0, y1), z),
    ])
}

fn fin<T: AtRestPolicy>(body: topo::Body<T>, what: &str) -> T::Finished {
    topo::finish(topo::Built::of(body), tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"))
}

/// The holed plate union a cutter whose wall `x = 1` touches the hole's
/// wall along `x = 1, y = 0`: four tied vertices' ties.
fn tied<T: AtRestPolicy<Finished = AtRestBody<T>> + geom_core::Decide + Bounds>() -> AtRestBody<T> {
    let profile = Profile::new(
        sketch_at(T::from_f64(0.0)),
        vec![rect(-3.0, -3.0, 3.0, 3.0), circle(1.0)],
    )
    .validate(tol())
    .unwrap();
    let plate = extrude(
        &profile,
        Extrusion::Distance {
            depth: T::from_f64(1.0),
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    let plate = fin::<T>(LeafBody::into_body(plate), "the plate");
    let cutter = fin::<T>(
        brick::<T>((1.0, 4.0), (-4.0, 4.0), (-1.0, 2.0), tol()),
        "the cutter",
    );
    match topo::union(&plate, &cutter, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("plate ∪ cutter: {other:?}"),
    }
}

/// Every tie on `body`, by its vertex's point: (point, ray, parting_dir), midpoints.
fn ties<T: AtRestPolicy<Finished = AtRestBody<T>> + Bounds>(
    body: &AtRestBody<T>,
) -> Vec<([f64; 3], [f64; 3], [f64; 3])> {
    let mid = |x: T| (x.lo() + x.hi()) / 2.0;
    let v3 = |v: geom_core::Vec3<T>| [mid(v.x), mid(v.y), mid(v.z)];
    let geometric = body.geometric();
    let mut out = Vec::new();
    for (vertex, v) in body.vertices() {
        let at = *body.get_point(v.point).unwrap();
        for tie in geometric.facts().ties(vertex) {
            out.push((
                [mid(at.x), mid(at.y), mid(at.z)],
                v3(tie.ray()),
                v3(tie.parting_dir()),
            ));
        }
    }
    let r = |x: f64| (x * 1e9).round() / 1e9;
    let mut out: Vec<_> = out
        .into_iter()
        .map(|(a, b, c)| (a.map(r), b.map(r), c.map(r)))
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

/// The `⊔` of `arrival` alone, as its scalar's leaf, moved by `iso` and
/// taken, against `arrival` moved by `iso` as a finished body.
fn moved_gather_against_moved_arrival<
    T: AtRestPolicy<Finished = AtRestBody<T>> + geom_core::Decide + Bounds,
>(
    arrival: &AtRestBody<T>,
    iso: &Isometry<T>,
    what: &str,
) -> (
    Vec<([f64; 3], [f64; 3], [f64; 3])>,
    Vec<([f64; 3], [f64; 3], [f64; 3])>,
) {
    let mut assembled = topo::Assembled::<T>::new();
    assembled
        .graft_finished(arrival, None, tol())
        .expect("the arrival grafts");
    assert!(assembled.carries_its_arrivals());
    let leaf = T::leaf_assembled(assembled, tol())
        .expect("the `⊔`'s leaf")
        .leaf;
    let moved = LeafBody::moved_by(&leaf, iso, tol()).expect("the leaf moves");
    let taken = topo::take::<T>(&Arc::new(moved), tol()).expect("the moved leaf is taken");
    let control = FinishedBody::moved_by(arrival, iso, tol()).expect("the arrival moves");
    let (got, want) = (ties(&taken), ties(&control));
    eprintln!("PROBE {what}: taken {got:?}\nPROBE {what}: moved  {want:?}");
    (got, want)
}

fn isometries<T: geom_core::Decide>() -> Vec<(&'static str, Isometry<T>)> {
    vec![
        (
            "a turn",
            Isometry::Proper(RigidMotion::rotation(UnitVec3::exact_z(), T::from_f64(0.7)).unwrap()),
        ),
        (
            "a mirror",
            Isometry::Improper(topo::Reflection::across_unit(
                Point3::new(T::from_f64(5.0), T::from_f64(0.0), T::from_f64(0.0)),
                UnitVec3::exact_x(),
            )),
        ),
    ]
}

/// At `f64` the `⊔` is finished at its door and its move finishes the
/// image again: the moved `⊔`'s ties are the moved arrival's.
#[test]
fn review_at_f64_a_moved_gathers_ties_are_the_moved_arrivals() {
    let arrival = tied::<f64>();
    assert_eq!(ties(&arrival).len(), 4, "four ties");
    for (what, iso) in isometries::<f64>() {
        let (got, want) = moved_gather_against_moved_arrival(&arrival, &iso, what);
        assert_eq!(got, want, "f64, {what}");
    }
}

/// At plain `Interval` (a point box) the `⊔` is a replay holding its
/// arrival's kept verdict; moved, then taken, its gate carries that
/// verdict over the moved body.
#[test]
fn review_at_interval_a_moved_gathers_ties_are_the_moved_arrivals() {
    let arrival = tied::<geom_core::Interval>();
    assert_eq!(ties(&arrival).len(), 4, "four ties");
    for (what, iso) in isometries::<geom_core::Interval>() {
        let (got, want) = moved_gather_against_moved_arrival(&arrival, &iso, what);
        assert_eq!(
            got, want,
            "Interval, {what}: the taken `⊔`'s ties are the moved arrival's"
        );
    }
}

/// The verdicts a `⊔` of two bricks logs where it is built, moved by a
/// turn, and taken: at `f64` the moved leaf is finished again on its
/// image (held, relogged by the taker); at a box scalar its replay is
/// moved and its taker's gate runs.
fn moved_gather_log<T: AtRestPolicy + geom_core::Decide>(
    angle: T,
) -> Vec<geom_core::k_stats::Verdict> {
    let b = |x: f64| {
        fin::<T>(
            brick::<T>((x, x + 0.01), (-0.005, 0.005), (0.0, 0.01), tol()),
            "a brick",
        )
    };
    let (a, c) = (b(0.0), b(0.03));
    let bracket = geom_core::k_stats::Bracket::open();
    let mut assembled = topo::Assembled::<T>::new();
    assembled.graft_finished(&a, None, tol()).unwrap();
    assembled.graft_finished(&c, None, tol()).unwrap();
    let leaf = T::leaf_assembled(assembled, tol()).expect("the leaf").leaf;
    let turn = RigidMotion::rotation(UnitVec3::exact_z(), angle).unwrap();
    let moved = LeafBody::moved_by(&leaf, &Isometry::Proper(turn), tol()).expect("moves");
    topo::take::<T>(&Arc::new(moved), tol()).expect("taken");
    bracket.finish().verdicts
}

/// A moved `⊔` logs one vector at `f64` and at plain `Interval` on a
/// point turn, as a drive's witness and leaf must.
#[test]
fn review_a_moved_gather_logs_one_vector_at_every_lane() {
    let point = moved_gather_log::<f64>(0.02);
    let enclosed =
        moved_gather_log::<geom_core::Interval>(geom_core::Interval::from_bounds(0.02, 0.02));
    eprintln!(
        "PROBE moved ⊔ log: f64 {} verdicts, Interval {}",
        point.len(),
        enclosed.len()
    );
    assert_eq!(point, enclosed, "a moved `⊔`'s log at f64 and at Interval");
}
