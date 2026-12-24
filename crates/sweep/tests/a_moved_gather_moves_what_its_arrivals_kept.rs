//! **A moved `⊔` moves what its arrivals kept** (`topo::finish::moved_kept`,
//! the one door every mover of a kept verdict goes through). A `⊔`'s
//! box-scalar replay holds its arrivals' kept verdicts for its taker
//! (`Replay::assembled`); a move of the replay moves them with its body,
//! so its taker carries them over the moved body in the moved frame.
//! Measured on a body with tied vertices (a plane tangent to a hole's
//! wall), whose ties hold directions, and under a turn and a mirror (whose
//! ties' sides swap to their mates): the ties on the taken body against the
//! same arrival moved as a finished body. Found by PR 7723's re-review
//! (its probe `review_gather_carries_r2_moved_replay.rs`, red at
//! `fd79522365`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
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

/// A tie as read back: its vertex's point, its ray and its parting direction.
type TieRead = ([f64; 3], [f64; 3], [f64; 3]);

/// Every tie on `body`, by its vertex's point: (point, ray, parting_dir), midpoints.
fn ties<T: AtRestPolicy<Finished = AtRestBody<T>> + Bounds>(body: &AtRestBody<T>) -> Vec<TieRead> {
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
) -> (Vec<TieRead>, Vec<TieRead>) {
    let mut assembled = topo::Assembled::<T>::new();
    assembled
        .graft_finished(arrival, None, tol())
        .expect("the arrival grafts");
    assert!(assembled.carries_its_arrivals());
    let leaf = T::leaf_assembled(assembled, tol())
        .expect("the `⊔`'s leaf")
        .into_leaf();
    let moved = LeafBody::moved_by(&*leaf, iso, tol()).expect("the leaf moves");
    let taken = topo::take::<T>(&Arc::new(moved), tol()).expect("the moved leaf is taken");
    let control = FinishedBody::moved_by(arrival, iso, tol()).expect("the arrival moves");
    let (got, want) = (ties(&taken), ties(&control));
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
fn at_f64_a_moved_gathers_ties_are_the_moved_arrivals() {
    let arrival = tied::<f64>();
    assert_eq!(ties(&arrival).len(), 4, "four ties");
    for (what, iso) in isometries::<f64>() {
        let (got, want) = moved_gather_against_moved_arrival(&arrival, &iso);
        assert_eq!(got, want, "f64, {what}");
    }
}

/// At plain `Interval` (a point box) the `⊔` is a replay holding its
/// arrival's kept verdict; moved, then taken, its gate carries that
/// verdict over the moved body.
#[test]
fn at_interval_a_moved_and_a_mirrored_gathers_ties_are_the_moved_arrivals() {
    let arrival = tied::<geom_core::Interval>();
    assert_eq!(ties(&arrival).len(), 4, "four ties");
    for (what, iso) in isometries::<geom_core::Interval>() {
        let (got, want) = moved_gather_against_moved_arrival(&arrival, &iso);
        assert_eq!(
            got, want,
            "Interval, {what}: the taken `⊔`'s ties are the moved arrival's"
        );
    }
}

/// The `⊔` of `parts`, taken: as its leaf moved by `iso` and then taken
/// where one is given.
fn gathered<T: AtRestPolicy<Finished = AtRestBody<T>> + geom_core::Decide>(
    parts: &[AtRestBody<T>],
    iso: Option<&Isometry<T>>,
) -> Arc<AtRestBody<T>> {
    let mut assembled = topo::Assembled::<T>::new();
    for part in parts {
        assembled
            .graft_finished(part, None, tol())
            .expect("the part grafts");
    }
    assert!(assembled.carries_its_arrivals());
    let leaf = T::leaf_assembled(assembled, tol())
        .expect("the `⊔`'s leaf")
        .into_leaf();
    let leaf = match iso {
        Some(iso) => Arc::new(LeafBody::moved_by(&*leaf, iso, tol()).expect("the leaf moves")),
        None => leaf,
    };
    topo::take::<T>(&leaf, tol()).expect("the leaf is taken")
}

/// **Moving a `⊔` of several tied arrivals is gathering the moved
/// arrivals**, in every fact tier 3 kept: the tied body beside its mirror
/// image, gathered and then moved, against each moved and then gathered.
/// Every tie names its own arrival's cells, which the two sides of that
/// comparison could get wrong alike: each side leaves the tie's vertex
/// along the tie's edge.
#[test]
fn at_interval_a_moved_gather_of_two_tied_arrivals_keeps_what_the_moved_arrivals_gather() {
    type I = geom_core::Interval;
    let arrival = tied::<I>();
    let moves = isometries::<I>();
    let mirrored = FinishedBody::moved_by(&arrival, &moves[1].1, tol()).expect("the mirror image");
    let parts = [arrival, mirrored];
    for (what, iso) in &moves {
        let moved = gathered(&parts, Some(iso));
        let each: Vec<_> = parts
            .iter()
            .map(|part| FinishedBody::moved_by(part, iso, tol()).expect("the part moves"))
            .collect();
        let want = gathered(&each, None);
        let (got, wanted) = (moved.geometric(), want.geometric());
        assert!(
            format!("{:?}", got.facts()) == format!("{:?}", wanted.facts()),
            "{what}: the moved `⊔` keeps other facts than the moved parts' `⊔`"
        );
        let mut ties = 0;
        for (vertex, _) in moved.vertices() {
            for tie in got.facts().ties(vertex) {
                ties += 1;
                for (side, edge) in tie.sides().into_iter().zip(tie.edges()) {
                    let half = moved.get_half_edge(side).expect("a tie's side is live");
                    assert_eq!((half.start, half.edge), (vertex, edge), "{what}: {side:?}");
                }
            }
        }
        assert_eq!(ties, 8, "{what}: four ties an arrival");
    }
}
