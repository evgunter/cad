//! Reviewer probes, round 2 (PR 7723 at `fd79522365`): the carry inside
//! the `⊔`'s gate.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::common;

use geom_core::{Interval, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use topo::{AtRestPolicy, Body, Built, FinishedBody, LeafBody};

fn brick<T: AtRestPolicy + geom_core::Decide>(x0: f64) -> Body<T> {
    common::brick::<T>((x0, x0 + 0.01), (-0.005, 0.005), (0.0, 0.01), Tol::witness())
}

fn fin<T: AtRestPolicy + geom_core::Decide>(x0: f64) -> T::Finished {
    topo::finish(Built::of(brick::<T>(x0)), Tol::witness()).expect("the brick finishes")
}

/// The `⊔` of two finished bricks where they stand, as its scalar's leaf.
fn leaf_of_two<T: AtRestPolicy + geom_core::Decide>() -> (bool, T::Leaf) {
    let tol = Tol::witness();
    let (a, b) = (fin::<T>(-0.02), fin::<T>(0.03));
    let mut assembled = topo::Assembled::<T>::new();
    assembled.graft_finished(&a, None, tol).expect("grafts");
    assembled.graft_finished(&b, None, tol).expect("grafts");
    let carries = assembled.carries_its_arrivals();
    let leaf = T::leaf_assembled(assembled, tol).expect("the leaf").leaf;
    (carries, leaf)
}

/// What taking the `⊔`'s leaf logs, the leaf first moved by `iso` or not.
fn taken_logs<T: AtRestPolicy + geom_core::Decide>(
    iso: Option<topo::Isometry<T>>,
) -> (Vec<geom_core::k_stats::Verdict>, T::Finished) {
    let tol = Tol::witness();
    let (carries, leaf) = leaf_of_two::<T>();
    assert!(carries);
    let leaf = match iso {
        None => leaf,
        Some(iso) => LeafBody::moved_by(&leaf, &iso, tol).expect("the leaf moves"),
    };
    let bracket = geom_core::k_stats::Bracket::open();
    let taken = topo::take::<T>(&Arc::new(leaf), tol).expect("the taker takes it");
    (bracket.finish().verdicts, (*taken).clone())
}

fn tally(v: &[geom_core::k_stats::Verdict]) -> std::collections::BTreeMap<&'static str, usize> {
    let mut m = std::collections::BTreeMap::new();
    for x in v {
        *m.entry(x.predicate).or_insert(0) += 1;
    }
    m
}

/// **Unmoved, the two lanes' takers log one vector** (the baseline for
/// the next row).
#[test]
fn r2_an_unmoved_gather_leaf_is_taken_alike_at_f64_and_interval() {
    let (point, _) = taken_logs::<f64>(None);
    let (boxed, _) = taken_logs::<Interval>(None);
    eprintln!("R2 unmoved: f64 {} verdicts {:?}; Interval {} {:?}", point.len(), tally(&point), boxed.len(), tally(&boxed));
    assert_eq!(point, boxed);
}

/// **A `⊔`'s leaf moved, then taken.** At `f64` a moved leaf is finished
/// again on its image, from values. At a box scalar the replay's move
/// clones what it holds of its assembly (`Replay::moved_by`), the
/// arrivals' kept verdicts among them, unmoved, and its taker's gate
/// carries them. This prints what each lane's taker logs.
#[test]
fn r2_a_moved_gather_leaf_is_taken_at_f64_and_interval() {
    let quarter = |t: f64| {
        RigidMotion::<f64>::half_turn_z()
            .translated(Vec3::new(t, 0.0, 0.25))
            .unwrap()
    };
    let (point, _) = taken_logs::<f64>(Some(topo::Isometry::Proper(quarter(0.1))));
    let boxed_motion = RigidMotion::<Interval>::half_turn_z()
        .translated(Vec3::new(
            Interval::from_bounds(0.1, 0.1),
            Interval::from_bounds(0.0, 0.0),
            Interval::from_bounds(0.25, 0.25),
        ))
        .unwrap();
    let (boxed, taken) = taken_logs::<Interval>(Some(topo::Isometry::Proper(boxed_motion)));
    eprintln!("R2 moved: f64 logs {} verdicts {:?}", point.len(), tally(&point));
    eprintln!("R2 moved: Interval logs {} verdicts {:?}", boxed.len(), tally(&boxed));
    let derived = topo::finish(Built::of(taken.into_body()), Tol::witness()).map(|_| ());
    let derived = format!("{derived:?}");
    eprintln!("R2 moved: the Interval image finished from values: {}", &derived[..derived.len().min(300)]);
    eprintln!("R2 moved: same vector at both lanes: {}", point == boxed);
}

/// The same under a mirror.
#[test]
fn r2_a_mirrored_gather_leaf_is_taken_at_f64_and_interval() {
    let (point, _) = taken_logs::<f64>(Some(topo::Isometry::Improper(
        topo::Reflection::across_unit(Point3::new(0.5, 0.0, 0.0), UnitVec3::exact_x()),
    )));
    let at = |x: f64| Interval::from_bounds(x, x);
    let (boxed, taken) = taken_logs::<Interval>(Some(topo::Isometry::Improper(
        topo::Reflection::across_unit(Point3::new(at(0.5), at(0.0), at(0.0)), UnitVec3::exact_x()),
    )));
    eprintln!("R2 mirrored: f64 logs {} verdicts {:?}", point.len(), tally(&point));
    eprintln!("R2 mirrored: Interval logs {} verdicts {:?}", boxed.len(), tally(&boxed));
    let derived = topo::finish(Built::of(taken.into_body()), Tol::witness()).map(|_| ());
    let derived = format!("{derived:?}");
    eprintln!("R2 mirrored: the Interval image finished from values: {}", &derived[..derived.len().min(300)]);
    eprintln!("R2 mirrored: same vector at both lanes: {}", point == boxed);
}

/// **Forge attempts on the new surface**: a graft seeded with an
/// unfinished body, then given a finished arrival, does not carry; a
/// leaf arrival stops the carry while the switch lives.
#[test]
fn r2_no_public_door_carries_over_a_body_no_gate_read() {
    let tol = Tol::witness();
    let far = common::brick::<f64>((2.0e3, 2.0e3 + 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let mut seeded = topo::Assembled::<f64>::of_solids(far);
    seeded.graft_finished(&fin::<f64>(0.03), None, tol).expect("grafts");
    assert!(!seeded.carries_its_arrivals(), "a seeded graft derives");
    assert!(topo::finish_assembled(seeded, tol).is_err(), "and its gate refuses the far solid");
    let mut with_leaf = topo::Assembled::<f64>::new();
    with_leaf.graft_finished(&fin::<f64>(0.03), None, tol).expect("grafts");
    let leaf = <f64 as AtRestPolicy>::leaf(Built::of(brick::<f64>(-0.02)), tol).expect("a leaf");
    with_leaf.graft_leaf(&leaf, None, tol).expect("grafts");
    assert_eq!(with_leaf.carries_its_arrivals(), topo::BOX_SCALAR_LEAVES_ARE_FINISHED);
    let _ = FinishedBody::records(&fin::<f64>(0.0));
}
