//! **A gather of finished members finishes by carrying their verdicts**
//! ([`topo::gather_finished`]): each member finished once in its own
//! frame, then placed by a rigid motion, the aggregate asking nothing its
//! members' finishes answered.
//!
//! Over a box: two bricks, one at rest and one turned about `z` by a
//! joint's box of `±0.03` rad, a few centimetres off the axis, so each
//! moved corner and each moved carrier is as wide as the box turns it.
//! Finishing that aggregate again from values asks whether a moved edge's
//! carrier starts at its moved vertex: two enclosures of one point, as
//! wide as the box, which plain `Interval` cannot decide. At a point: a
//! matrix of member shapes and placements, each carried aggregate
//! finished again from values and compared.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::{Bounds, Interval, ParamSymbol, RigidMotion, Sym, SymBudget, Tol, UnitVec3, Vec3};
use topo::{AtRestBody, AtRestPolicy, Body, BooleanResult, GatherError, Placed};

/// A brick a few centimetres off the `z` axis.
fn brick<T: AtRestPolicy + geom_core::Decide>(x0: f64) -> Body<T> {
    common::brick::<T>(
        (x0, x0 + 0.01),
        (-0.005, 0.005),
        (0.0, 0.01),
        Tol::witness(),
    )
}

/// The two members finished in their own frames, and the turn.
fn members<T: AtRestPolicy + geom_core::Decide>(
    angle: T,
) -> (T::Finished, T::Finished, RigidMotion<T>) {
    let tol = Tol::witness();
    let rest = topo::finish(brick::<T>(-0.02), tol).expect("the brick at rest finishes");
    let turned = topo::finish(brick::<T>(0.03), tol).expect("the brick to turn finishes");
    let turn = RigidMotion::rotation(UnitVec3::exact_z(), angle).expect("a finite angle");
    (rest, turned, turn)
}

/// A measurement's resolution, ε's.
fn resolution<T: geom_core::Real>() -> topo::Settle<T> {
    topo::Settle::Resolution(quantity::Length::from_meters(Tol::witness().get().eps))
}

/// The joint's box, at plain `Interval`.
fn joint() -> Interval {
    Interval::from_bounds(-0.03, 0.03)
}

/// **At plain `Interval` the gather finishes, where finishing the same
/// graft from values refuses.** The second half is the reason for the
/// first: the aggregate's own finish, the gather's end before it carried,
/// escalates on the moved edges' endpoint checks.
#[test]
fn a_gather_under_a_boxed_turn_finishes_at_interval_where_a_finish_from_values_refuses() {
    let tol = Tol::witness();
    let (rest, turned, turn) = members::<Interval>(joint());
    let (gathered, keys) =
        topo::gather_finished(&[Placed::own(&rest), Placed::at(&turned, turn)], tol)
            .expect("a gather of finished members under a rigid motion finishes");
    assert_eq!(keys.len(), 2, "one key bridge per member");
    assert_eq!(gathered.solids().count(), 2, "one solid per member's solid");
    let derived = topo::finish(gathered.into_body(), tol)
        .expect_err("the same aggregate finished from values refuses at plain Interval");
    let text = format!("{derived:?}");
    assert!(
        text.contains("carrier_endpoint_start"),
        "the finish from values refuses on the moved endpoints: {text}"
    );
}

/// **At `Sym<Interval>`, under a symbolic joint, the gather finishes and
/// its volume is the members' own**: the aggregate's measurement reads
/// through the certificates the members' finishes kept, each read over
/// its member's zero-width box, so the enclosure holds the two bricks'
/// volume and is no wider than those reads ([`WIDTH_BOUND`]).
#[test]
fn a_gather_under_a_symbolic_turn_finishes_and_measures_its_members_volume() {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let (volume, _) = geom_core::sym::with_session(budget, || {
        let angle = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("gather_joint")),
            joint(),
            -0.03,
            0.03,
        );
        let tol = Tol::witness();
        let (rest, turned, turn) = members::<Sym<Interval>>(angle);
        let (gathered, _) =
            topo::gather_finished(&[Placed::own(&rest), Placed::at(&turned, turn)], tol)
                .expect("a gather under a symbolic turn finishes");
        let measured = gathered
            .measure(resolution())
            .expect("the gathered certificate measures");
        measured.enclosure.volume
    });
    let want = 2.0 * 1e-6;
    assert!(
        volume.lo() <= want && want <= volume.hi(),
        "the aggregate's volume encloses the two bricks' {want}: {volume:?}"
    );
    assert!(
        volume.hi() - volume.lo() <= WIDTH_BOUND,
        "the aggregate's volume is as narrow as its members' own reads: {volume:?}"
    );
}

/// The widest the carried volume of two bricks may be (m³): a hundred
/// times the width it reads (measured `1.0e-20`, each member's runs read
/// over its own zero-width box). A carried volume that degraded, a run
/// read wider than its member's finish read it, passes the enclosure
/// check above and reds here.
const WIDTH_BOUND: f64 = 1e-18;

/// Whether `carried` and `derived` are one reading to rounding: within
/// sixteen ulps of the larger, relative.
fn one_reading(carried: f64, derived: f64) -> bool {
    (carried - derived).abs() <= 16.0 * f64::EPSILON * carried.abs().max(derived.abs())
}

/// A finished `f64` brick.
fn fin(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    topo::finish(
        common::brick::<f64>(x, y, z, Tol::witness()),
        Tol::witness(),
    )
    .expect("the brick finishes")
}

/// A Boolean's body.
fn body_of(made: Result<BooleanResult<f64>, topo::BooleanError>, what: &str) -> AtRestBody<f64> {
    match made {
        Ok(BooleanResult::Body(made)) => made.body,
        other => panic!("{what} builds: {:?}", other.map(|_| ())),
    }
}

/// The member shapes: a brick; a union of two overlapping bricks; a brick
/// holding a cavity (two shells); a slab cut through, two solids; a drum,
/// curved.
fn shapes() -> Vec<(&'static str, AtRestBody<f64>)> {
    let tol = Tol::witness();
    let unit = || fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    vec![
        ("a brick", unit()),
        (
            "a union",
            body_of(
                topo::union(&unit(), &fin((0.5, 1.5), (0.25, 0.75), (0.25, 1.5)), tol),
                "the union",
            ),
        ),
        (
            "a cavity",
            body_of(
                topo::subtract(&unit(), &fin((0.25, 0.75), (0.25, 0.75), (0.25, 0.75)), tol),
                "the cavity",
            ),
        ),
        (
            "two solids",
            body_of(
                topo::subtract(&unit(), &fin((0.4, 0.6), (-1.0, 2.0), (-1.0, 2.0)), tol),
                "the cut",
            ),
        ),
        (
            "a drum",
            topo::finish(common::seamless_drum::<f64>(0.3, 0.5, tol), tol).expect("the drum"),
        ),
    ]
}

/// Where the second copy stands: in one place, overlapping, touching,
/// apart, turned and apart, and turned over.
fn placements() -> Vec<(&'static str, Option<RigidMotion<f64>>)> {
    let shift = |x: f64| RigidMotion::translation(Vec3::new(x, 0.0, 0.0)).unwrap();
    vec![
        ("in one place", None),
        ("overlapping", Some(shift(0.3))),
        ("touching", Some(shift(1.0))),
        ("apart", Some(shift(3.0))),
        (
            "turned apart",
            Some(
                RigidMotion::rotation(UnitVec3::exact_z(), 0.3)
                    .unwrap()
                    .translated(Vec3::new(3.0, 0.5, 0.2))
                    .unwrap(),
            ),
        ),
        (
            "turned over",
            Some(
                RigidMotion::half_turn_x()
                    .translated(Vec3::new(4.0, 0.0, 0.0))
                    .unwrap(),
            ),
        ),
    ]
}

/// The carried aggregate's volume and area beside the derived finish's.
fn carried_is_derived(what: &str, members: &[Placed<'_, AtRestBody<f64>>]) {
    let tol = Tol::witness();
    let (gathered, keys) = topo::gather_finished(members, tol)
        .unwrap_or_else(|e| panic!("{what}: the gather finishes: {e:?}"));
    assert_eq!(
        keys.len(),
        members.len(),
        "{what}: one key bridge per member"
    );
    let carried = gathered
        .measure(resolution())
        .unwrap_or_else(|e| panic!("{what}: the carried certificate measures: {e:?}"))
        .enclosure;
    let derived = topo::finish(gathered.into_body(), tol)
        .unwrap_or_else(|e| panic!("{what}: the carried aggregate finishes from values: {e:?}"))
        .measure(resolution())
        .unwrap_or_else(|e| panic!("{what}: the derived certificate measures: {e:?}"))
        .enclosure;
    for (name, c, d) in [
        ("volume", carried.volume, derived.volume),
        ("area", carried.surface_area, derived.surface_area),
    ] {
        assert!(
            one_reading(c, d),
            "{what}: the carried {name} {c:e} is the derived {d:e} to rounding"
        );
    }
}

/// **At `f64` a carried gather is what a finish derives, over the member
/// shapes and placements a gather meets**: every carried aggregate also
/// finishes from values, its volume and area one reading with the carried
/// ones. The kernel-bug check of a carry (`[failure.taxonomy]` row 5),
/// pinned as a row. It is also the row that goes red when tier 3 gains a
/// check reading two solids (`validate.rs`, "Tier 3 is local"): the
/// copies standing in one place, overlapping and touching are where such
/// a check would refuse what the carry finished.
#[test]
fn at_f64_a_carried_gather_is_what_a_finish_derives() {
    let (rest, turned, turn) = members::<f64>(0.02);
    carried_is_derived(
        "two bricks, one turned",
        &[Placed::own(&rest), Placed::at(&turned, turn)],
    );
    for (shape, member) in shapes() {
        for (place, motion) in placements() {
            carried_is_derived(
                &format!("{shape}, its copy {place}"),
                &[Placed::own(&member), Placed::new(&member, motion)],
            );
        }
    }
}

/// **A gather of a gather, and a member in another's cavity**: a gathered
/// body is a finished body, so it is a member like any other, and a gather
/// of it carries every solid it holds.
#[test]
fn a_gather_of_a_gather_is_what_a_finish_derives() {
    let tol = Tol::witness();
    let shapes = shapes();
    let (_, cavity) = &shapes[2];
    let (_, drum) = &shapes[4];
    let pip = fin((0.4, 0.6), (0.4, 0.6), (0.4, 0.6));
    carried_is_derived(
        "a pip in the cavity",
        &[Placed::own(cavity), Placed::own(&pip)],
    );
    let shift = RigidMotion::translation(Vec3::new(3.0, 0.0, 0.0)).unwrap();
    let (inner, _) = topo::gather_finished(&[Placed::own(cavity), Placed::at(drum, shift)], tol)
        .expect("the inner gather");
    assert_eq!(
        inner.solids().count(),
        2,
        "the inner gather holds both solids"
    );
    let turn = RigidMotion::rotation(UnitVec3::exact_z(), 0.7)
        .unwrap()
        .translated(Vec3::new(10.0, 1.0, -2.0))
        .unwrap();
    carried_is_derived(
        "a gather of a gather",
        &[Placed::own(&inner), Placed::at(&inner, turn)],
    );
}

/// **Every lane records the same gather**: the decisions a gather logs
/// (the session box asked of each moved image, nothing else) are the
/// same rows at `f64` and at `Interval`, so a drive's witness and its
/// leaf compare equal. A gather that derived at one lane and carried at
/// another would log a different vector here.
#[test]
fn a_gather_logs_the_same_verdicts_at_every_lane() {
    fn logged<T: AtRestPolicy + geom_core::Decide>(angle: T) -> Vec<geom_core::k_stats::Verdict> {
        let (rest, turned, turn) = members::<T>(angle);
        let bracket = geom_core::k_stats::Bracket::open();
        topo::gather_finished(
            &[Placed::own(&rest), Placed::at(&turned, turn)],
            Tol::witness(),
        )
        .expect("the gather finishes");
        bracket.finish().verdicts
    }
    let point = logged::<f64>(0.02);
    let enclosed = logged::<Interval>(Interval::from_bounds(0.02, 0.02));
    assert!(
        !point.is_empty(),
        "the gather asks the session box of its moved image"
    );
    assert_eq!(
        point, enclosed,
        "the f64 and Interval gathers log one vector"
    );
}

/// **The gather's refusals, each by name**: no member; a member whose
/// image is past the session box, named by its position.
#[test]
fn a_gather_refuses_no_member_and_names_a_member_past_the_box() {
    let tol = Tol::witness();
    let none = topo::gather_finished::<AtRestBody<f64>>(&[], tol);
    assert!(
        matches!(none, Err(GatherError::NoMember)),
        "a gather of none: {:?}",
        none.map(|_| ())
    );
    let a = fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let far = RigidMotion::translation(Vec3::new(2.0e3, 0.0, 0.0)).unwrap();
    let moved = topo::gather_finished(&[Placed::own(&a), Placed::at(&a, far)], tol);
    assert!(
        matches!(moved, Err(GatherError::Moved { member: 1, .. })),
        "the second member past the box: {:?}",
        moved.map(|_| ())
    );
}

/// **A move refuses an image whose reach is not a number**: the session
/// box is all a move asks, so an image with a poisoned coordinate (here
/// through a map whose entries are not numbers) is refused there, not
/// carried finished. An infinite reach refuses as definitely past the box.
#[test]
fn a_move_refuses_an_image_whose_reach_is_not_a_number() {
    let tol = Tol::witness();
    let a = fin((1.0, 2.0), (1.0, 2.0), (1.0, 2.0));
    for (what, map) in [
        (
            "not a number",
            RigidMotion::<f64>::identity().map_scalar(|x| x * f64::NAN),
        ),
        (
            "infinite",
            RigidMotion::<f64>::identity()
                .map_scalar(|x| if x == 0.0 { 0.0 } else { f64::INFINITY }),
        ),
    ] {
        let moved = topo::gather_finished(&[Placed::own(&a), Placed::at(&a, map)], tol);
        assert!(
            matches!(moved, Err(GatherError::Moved { member: 1, .. })),
            "{what}: the image is refused at the box: {:?}",
            moved.map(|_| ())
        );
    }
}
