//! **A `⊔` of finished arrivals carries their verdicts**
//! ([`topo::Assembled::carries_its_arrivals`]): each arrival finished
//! once in its own frame, then grafted in by a rigid motion
//! ([`topo::Assembled::graft_finished`]), and the `⊔`'s gate
//! ([`topo::finish_assembled`]) derives none of its tier 3 again: check
//! 7's certificate and tier 3's facts are the arrivals', re-keyed into
//! the graft. The census between arrivals still runs.
//!
//! Over a box: two bricks, one at rest and one turned about `z` by a
//! joint's box of `±0.03` rad, a few centimetres off the axis, so each
//! moved corner and each moved carrier is as wide as the box turns it.
//! Finishing that graft again from values asks whether a moved edge's
//! carrier starts at its moved vertex: two enclosures of one point, as
//! wide as the box, which plain `Interval` cannot decide. At a point: a
//! matrix of arrival shapes and placements, each carried `⊔` finished
//! again from values and compared.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, ParamSymbol, RigidMotion, Sym, SymBudget, Tol, UnitVec3, Vec3};
use topo::{AtRestBody, AtRestPolicy, Body, BooleanResult, Built, FinishedBody};

/// A brick a few centimetres off the `z` axis.
fn brick<T: AtRestPolicy + geom_core::Decide>(x0: f64) -> Body<T> {
    common::brick::<T>(
        (x0, x0 + 0.01),
        (-0.005, 0.005),
        (0.0, 0.01),
        Tol::witness(),
    )
}

/// A body finished at its scalar, touching nothing.
fn finished<T: AtRestPolicy>(body: Body<T>, tol: Tol) -> Result<T::Finished, topo::NotFinished> {
    topo::finish(Built::of(body), tol)
}

/// The two arrivals finished in their own frames, and the turn.
fn members<T: AtRestPolicy + geom_core::Decide>(
    angle: T,
) -> (T::Finished, T::Finished, RigidMotion<T>) {
    let tol = Tol::witness();
    let rest = finished(brick::<T>(-0.02), tol).expect("the brick at rest finishes");
    let turned = finished(brick::<T>(0.03), tol).expect("the brick to turn finishes");
    let turn = RigidMotion::rotation(UnitVec3::exact_z(), angle).expect("a finite angle");
    (rest, turned, turn)
}

/// **The `⊔` of `arrivals`**, each at its motion: whether its gate
/// carries, and what it finished. A graft's refusal names the arrival by
/// its position.
fn gather<T: AtRestPolicy + geom_core::Decide>(
    arrivals: &[(&T::Finished, Option<RigidMotion<T>>)],
    tol: Tol,
) -> Result<(bool, topo::Censused<T>), String> {
    let mut assembled = topo::Assembled::<T>::new();
    for (at, (arrival, motion)) in arrivals.iter().enumerate() {
        assembled
            .graft_finished(arrival, *motion, tol)
            .map_err(|e| format!("arrival {at}: {e:?}"))?;
    }
    let carries = assembled.carries_its_arrivals();
    let censused = topo::finish_assembled(assembled, tol).map_err(|e| format!("gate: {e:?}"))?;
    Ok((carries, censused))
}

/// A measurement's resolution, ε's.
fn resolution<T: geom_core::Real>() -> topo::Question<T> {
    topo::test_support::resolution(Tol::witness().get().eps)
}

/// The joint's box, at plain `Interval`.
fn joint() -> Interval {
    Interval::from_bounds(-0.03, 0.03)
}

/// **At plain `Interval` the `⊔` finishes, where finishing the same
/// graft from values refuses.** The second half is the reason for the
/// first: the graft's own tier 3, which the gate derived before it
/// carried, escalates on the moved edges' endpoint checks.
#[test]
fn a_gather_under_a_boxed_turn_finishes_at_interval_where_a_finish_from_values_refuses() {
    let tol = Tol::witness();
    let (rest, turned, turn) = members::<Interval>(joint());
    let (carries, gathered) = gather::<Interval>(&[(&rest, None), (&turned, Some(turn))], tol)
        .expect("a `⊔` of finished arrivals under a rigid motion finishes");
    assert!(carries, "every arrival came finished, so the gate carries");
    assert_eq!(
        gathered.body.solids().count(),
        2,
        "one solid per arrival's solid"
    );
    let derived = finished(gathered.body.into_body(), tol)
        .expect_err("the same graft finished from values refuses at plain Interval");
    let text = format!("{derived:?}");
    assert!(
        text.contains(geom_brep::CertifyRead::EndpointStart.key()),
        "the finish from values refuses on the moved endpoints: {text}"
    );
}

/// **At `Sym<Interval>`, under a symbolic joint, the `⊔` finishes and its
/// volume is the arrivals' own**: the measurement reads through the
/// certificates the arrivals' finishes kept, each read over its arrival's
/// zero-width box, so the enclosure holds the two bricks' volume and is no
/// wider than those reads ([`WIDTH_BOUND`]).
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
        let (carries, gathered) =
            gather::<Sym<Interval>>(&[(&rest, None), (&turned, Some(turn))], tol)
                .expect("a `⊔` under a symbolic turn finishes");
        assert!(carries, "every arrival came finished, so the gate carries");
        let measured = gathered
            .body
            .measure(resolution())
            .expect("the carried certificate measures");
        measured.enclosure.closed.volume
    });
    let want = 2.0 * 1e-6;
    assert!(
        volume.lo() <= want && want <= volume.hi(),
        "the graft's volume encloses the two bricks' {want}: {volume:?}"
    );
    assert!(
        volume.hi() - volume.lo() <= WIDTH_BOUND,
        "the graft's volume is as narrow as its arrivals' own reads: {volume:?}"
    );
}

/// The widest the carried volume of two bricks may be (m³): a hundred
/// times the width it reads (measured `1.0e-20`, each arrival's runs read
/// over its own zero-width box). A carried volume that degraded, a run
/// read wider than its arrival's finish read it, passes the enclosure
/// check above and reds here.
const WIDTH_BOUND: f64 = 1e-18;

/// Whether `carried` and `derived` are one reading to rounding: within
/// sixteen ulps of the larger, relative.
fn one_reading(carried: f64, derived: f64) -> bool {
    (carried - derived).abs() <= 16.0 * f64::EPSILON * carried.abs().max(derived.abs())
}

/// A finished `f64` brick.
fn fin(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished(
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

/// The arrival shapes: a brick; a union of two overlapping bricks; a brick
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
            finished(common::seamless_drum::<f64>(0.3, 0.5, tol), tol).expect("the drum"),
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

/// **The carried `⊔` beside the same graft's tier 3 derived**: its
/// volume and area one reading, and its tier-3 facts the derived ones,
/// fact for fact. Returns the carried body, for a `⊔` of it.
fn carried_is_derived(
    what: &str,
    arrivals: &[(&AtRestBody<f64>, Option<RigidMotion<f64>>)],
) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (carries, gathered) =
        gather::<f64>(arrivals, tol).unwrap_or_else(|e| panic!("{what}: the `⊔` finishes: {e}"));
    assert!(
        carries,
        "{what}: every arrival came finished, so the gate carries"
    );
    let carried = gathered.body;
    // The same graft, its tier 3 derived: the census's records set aside,
    // since tier 3 reads none of them.
    let derived = finished(carried.clone().into_body(), tol)
        .unwrap_or_else(|e| panic!("{what}: the carried graft finishes from values: {e:?}"));
    let measure = |body: &AtRestBody<f64>, which: &str| {
        body.measure(resolution())
            .unwrap_or_else(|e| panic!("{what}: the {which} certificate measures: {e:?}"))
            .enclosure
    };
    let (c, d) = (measure(&carried, "carried"), measure(&derived, "derived"));
    for (name, c, d) in [
        ("volume", c.volume, d.volume),
        ("area", c.surface_area, d.surface_area),
    ] {
        assert!(
            one_reading(c, d),
            "{what}: the carried {name} {c:e} is the derived {d:e} to rounding"
        );
    }
    let (c, d) = (
        format!("{:?}", carried.geometric().facts()),
        format!("{:?}", derived.geometric().facts()),
    );
    assert!(
        same_facts(&c, &d),
        "{what}: the carried tier-3 facts are the derived ones\n carried: {c}\n derived: {d}"
    );
    carried
}

/// Whether two tier-3 facts' readings are one: every key, class and
/// order the same, and every number one reading to rounding (a carried
/// run is the arrival's length as its own frame states it, a derived one
/// read off the moved data, so the two may differ in the last bits), or
/// both within rounding of zero at the scale of a unit body.
fn same_facts(carried: &str, derived: &str) -> bool {
    let split = |text: &str| -> (String, Vec<f64>) {
        let mut shape = String::new();
        let mut numbers = Vec::new();
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            let starts_number = ch.is_ascii_digit()
                || (ch == '-' && chars.peek().is_some_and(char::is_ascii_digit));
            if !starts_number || shape.ends_with(|c: char| c.is_ascii_alphanumeric()) {
                shape.push(ch);
                continue;
            }
            let mut number = String::from(ch);
            while let Some(&next) = chars.peek() {
                if next.is_ascii_digit() || matches!(next, '.' | 'e' | '-' | '+') {
                    number.push(next);
                    chars.next();
                } else {
                    break;
                }
            }
            shape.push('#');
            numbers.push(number.parse().unwrap_or(f64::NAN));
        }
        (shape, numbers)
    };
    let ((cs, cn), (ds, dn)) = (split(carried), split(derived));
    cs == ds
        && cn.len() == dn.len()
        && cn
            .iter()
            .zip(&dn)
            .all(|(&c, &d)| (c - d).abs() <= 64.0 * f64::EPSILON * c.abs().max(d.abs()).max(1.0))
}

/// **At `f64` a carried `⊔` is what tier 3 derives, over the arrival
/// shapes and placements a `⊔` meets**: every carried graft also
/// finishes from values, its volume, area and tier-3 facts the carried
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
        &[(&rest, None), (&turned, Some(turn))],
    );
    for (shape, member) in shapes() {
        for (place, motion) in placements() {
            carried_is_derived(
                &format!("{shape}, its copy {place}"),
                &[(&member, None), (&member, motion)],
            );
        }
    }
}

/// **A `⊔` of a `⊔`, and an arrival in another's cavity**: a carried `⊔`
/// is a finished body, so it is an arrival like any other, and a `⊔` of
/// it carries every solid it holds.
#[test]
fn a_gather_of_a_gather_is_what_a_finish_derives() {
    let shapes = shapes();
    let (_, cavity) = &shapes[2];
    let (_, drum) = &shapes[4];
    let pip = fin((0.4, 0.6), (0.4, 0.6), (0.4, 0.6));
    carried_is_derived("a pip in the cavity", &[(cavity, None), (&pip, None)]);
    let shift = RigidMotion::translation(Vec3::new(3.0, 0.0, 0.0)).unwrap();
    let inner = carried_is_derived("the inner `⊔`", &[(cavity, None), (drum, Some(shift))]);
    assert_eq!(inner.solids().count(), 2, "the inner `⊔` holds both solids");
    let turn = RigidMotion::rotation(UnitVec3::exact_z(), 0.7)
        .unwrap()
        .translated(Vec3::new(10.0, 1.0, -2.0))
        .unwrap();
    carried_is_derived("a `⊔` of a `⊔`", &[(&inner, None), (&inner, Some(turn))]);
}

/// **Every lane records the same `⊔`**: the decisions it logs (the
/// session box asked of each moved image, and the census between the
/// arrivals) are the same rows at `f64` and at `Interval`, so a drive's
/// witness and its leaf compare equal. A gate that derived at one lane
/// and carried at another would log a different vector here.
#[test]
fn a_gather_logs_the_same_verdicts_at_every_lane() {
    fn logged<T: AtRestPolicy + geom_core::Decide>(angle: T) -> Vec<geom_core::k_stats::Verdict> {
        let (rest, turned, turn) = members::<T>(angle);
        let bracket = geom_core::k_stats::Bracket::open();
        gather::<T>(&[(&rest, None), (&turned, Some(turn))], Tol::witness())
            .expect("the `⊔` finishes");
        bracket.finish().verdicts
    }
    let point = logged::<f64>(0.02);
    let enclosed = logged::<Interval>(Interval::from_bounds(0.02, 0.02));
    assert!(
        !point.is_empty(),
        "the `⊔` asks the session box of its moved image"
    );
    assert_eq!(point, enclosed, "the f64 and Interval `⊔`s log one vector");
}

/// **Where the gate carries, and where it derives**: a `⊔` with no
/// arrival carries nothing; one whose first arrival is an import's solids
/// ([`topo::Assembled::of_solids`]), which came by no gate, derives,
/// one finish, where a `⊔` of finished arrivals runs none.
#[cfg(debug_assertions)]
#[test]
fn the_gate_carries_only_where_every_arrival_came_finished() {
    let tol = Tol::witness();
    assert!(
        !topo::Assembled::<f64>::new().carries_its_arrivals(),
        "no arrival, no carry"
    );
    let a = fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let far = RigidMotion::translation(Vec3::new(3.0, 0.0, 0.0)).unwrap();
    let before = topo::finishes_on_this_thread();
    let (carries, _) = gather::<f64>(&[(&a, None), (&a, Some(far))], tol).expect("the `⊔`");
    assert_eq!(
        (carries, topo::finishes_on_this_thread() - before),
        (true, 0),
        "a `⊔` of finished arrivals carries, and runs no finish"
    );
    let mut imported = topo::Assembled::of_solids(a.clone().into_body());
    imported
        .graft_finished(&a, Some(far), tol)
        .expect("the finished arrival grafts");
    assert!(
        !imported.carries_its_arrivals(),
        "an import's solids came by no gate"
    );
    let before = topo::finishes_on_this_thread();
    topo::finish_assembled(imported, tol).expect("the graft finishes from values");
    assert_eq!(
        topo::finishes_on_this_thread() - before,
        1,
        "where one arrival came by no gate, the gate derives, once"
    );
}

/// **A graft refuses an arrival past the session box**, named by its
/// position.
#[test]
fn a_gather_names_an_arrival_past_the_box() {
    let tol = Tol::witness();
    let a = fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let far = RigidMotion::translation(Vec3::new(2.0e3, 0.0, 0.0)).unwrap();
    let moved = gather::<f64>(&[(&a, None), (&a, Some(far))], tol).map(|_| ());
    assert!(
        moved
            .as_ref()
            .is_err_and(|e| e.starts_with("arrival 1: Graft(Move(")),
        "the second arrival past the box: {moved:?}"
    );
}

/// **A move refuses an image whose reach is not a number**: the session
/// box is all a move asks of a finished arrival, so an image with a
/// poisoned coordinate (here through a map whose entries are not
/// numbers) is refused there, not carried finished. An infinite reach
/// refuses as definitely past the box.
#[test]
fn a_move_refuses_an_image_whose_reach_is_not_a_number() {
    let tol = Tol::witness();
    let a = fin((1.0, 2.0), (1.0, 2.0), (1.0, 2.0));
    for (what, map) in [
        (
            "not a number",
            RigidMotion::<f64>::identity().fixture_at(|x| x * f64::NAN),
        ),
        (
            "infinite",
            RigidMotion::<f64>::identity()
                .fixture_at(|x| if x == 0.0 { 0.0 } else { f64::INFINITY }),
        ),
    ] {
        let moved = gather::<f64>(&[(&a, None), (&a, Some(map))], tol).map(|_| ());
        assert!(
            moved
                .as_ref()
                .is_err_and(|e| e.starts_with("arrival 1: Graft(Move(")),
            "{what}: the image is refused at the box: {moved:?}"
        );
    }
}

/// The `⊔` of two finished bricks where they stand.
fn gather_of_two<T: AtRestPolicy + geom_core::Decide>() -> T::Finished {
    let tol = Tol::witness();
    let fin = |x0: f64| finished(brick::<T>(x0), tol).expect("the brick finishes");
    let (a, b) = (fin(-0.02), fin(0.03));
    let (carries, censused) = gather::<T>(&[(&a, None), (&b, None)], tol).expect("it gathers");
    assert!(carries, "every arrival came finished");
    censused.body
}

/// **A `⊔` at plain `Interval`, moved by `iso`, holds what was kept about
/// the moved body**: its kept certificate's reference points are the
/// unmoved `⊔`'s carried through `iso` (where a face's flux is read about
/// moves with the body; a finish from values may choose other points, as
/// a mirror reverses the loops it walks), and its tier-3 facts are those
/// of a finish of the same body from values.
fn moved_gather_holds_its_images_tier_3(iso: topo::Isometry<Interval>, what: &str) {
    let tol = Tol::witness();
    let unmoved = gather_of_two::<Interval>();
    let moved = FinishedBody::moved_by(&unmoved, &iso, tol)
        .unwrap_or_else(|e| panic!("{what}: the `⊔` moves: {e:?}"));
    let derived = finished(moved.clone().into_body(), tol)
        .unwrap_or_else(|e| panic!("{what}: the moved body finishes from values: {e:?}"));
    let mid = |x: Interval| (x.lo() + x.hi()) / 2.0;
    let render = |points: Vec<geom_core::Point3<Interval>>| {
        points
            .into_iter()
            .map(|p| format!("{:.9} {:.9} {:.9}", mid(p.x), mid(p.y), mid(p.z)))
            .collect::<Vec<_>>()
    };
    let map = iso.to_affine();
    assert_eq!(
        render(moved.kept_reference_points()),
        render(
            unmoved
                .kept_reference_points()
                .into_iter()
                .map(|p| map.transform_point(p))
                .collect()
        ),
        "{what}: the moved certificate's reference points are the unmoved ones, moved"
    );
    let (c, d) = (
        format!("{:?}", moved.geometric().facts()),
        format!("{:?}", derived.geometric().facts()),
    );
    assert!(
        same_facts(&c, &d),
        "{what}: the carried tier-3 facts are the moved body's\n carried: {c}\n derived: {d}"
    );
}

/// **A lifted, a turned and a mirrored `⊔` at plain `Interval` holds what
/// tier 3 derives on its image** (PR 7723's re-review: the lift's carried
/// reference points stayed at the unlifted `z`).
#[test]
fn a_moved_gather_holds_its_images_tier_3_at_interval() {
    let at = |x: f64| Interval::from_bounds(x, x);
    let lift = RigidMotion::<Interval>::translation(Vec3::new(at(0.0), at(0.0), at(0.5))).unwrap();
    moved_gather_holds_its_images_tier_3(topo::Isometry::Proper(lift), "a lift of 0.5 m");
    let turn = RigidMotion::<Interval>::half_turn_z()
        .translated(Vec3::new(at(0.1), at(0.0), at(0.25)))
        .unwrap();
    moved_gather_holds_its_images_tier_3(topo::Isometry::Proper(turn), "a half turn");
    let mirror = topo::Reflection::across_unit(
        geom_core::Point3::new(at(0.5), at(0.0), at(0.0)),
        UnitVec3::exact_x(),
    );
    moved_gather_holds_its_images_tier_3(topo::Isometry::Improper(mirror), "a mirror");
}

/// **A `⊔` and its move log one vector at `f64` and at `Interval`**: its
/// gate, where it stands, turned 0.02 rad about `z` and mirrored. A drive
/// certifies a box only where its lane logs what the `f64` witness does,
/// so a move that finished its image again at one lane, or without the
/// `⊔`'s census, would part them. The move itself logs the session box
/// and none of tier 3. Red with `AtRestBody::moved_by` finishing its image
/// from values at `f64` alone.
#[test]
fn a_moved_gather_logs_one_vector_at_f64_and_interval() {
    type Log = Vec<geom_core::k_stats::Verdict>;
    fn logged<T: AtRestPolicy + geom_core::Decide>(what: &str) -> (Log, Log) {
        let tol = Tol::witness();
        let iso = match what {
            "turned" => Some(topo::Isometry::Proper(
                RigidMotion::rotation(UnitVec3::exact_z(), T::from_f64(0.02)).unwrap(),
            )),
            "mirrored" => Some(topo::Isometry::Improper(topo::Reflection::across_unit(
                geom_core::Point3::new(T::from_f64(0.5), T::zero(), T::zero()),
                UnitVec3::exact_x(),
            ))),
            _ => None,
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let gathered = gather_of_two::<T>();
        let gate = bracket.finish().verdicts;
        let bracket = geom_core::k_stats::Bracket::open();
        if let Some(iso) = iso {
            FinishedBody::moved_by(&gathered, &iso, tol).expect("the `⊔` moves");
        }
        (gate, bracket.finish().verdicts)
    }
    for what in ["where it stands", "turned", "mirrored"] {
        let (gate, moved) = logged::<f64>(what);
        let over_a_box = logged::<Interval>(what);
        assert!(!gate.is_empty(), "{what}: the gate decides");
        assert_eq!(
            (&gate, &moved),
            (&over_a_box.0, &over_a_box.1),
            "{what}: the two lanes log one vector"
        );
        if what == "turned" {
            assert!(
                moved.iter().all(|v| {
                    v.predicate == geom_brep::SessionBoxRead::Reach.erased()
                        || v.predicate == geom_brep::SessionBoxRead::StoredReach.erased()
                }),
                "a rigid motion asks the session box alone: {moved:?}"
            );
        }
    }
}

/// **No public door carries over a body no gate read** (PR 7723's
/// re-review, its forge probe): a graft seeded with an import's solids and
/// then given a finished arrival derives, and refuses the far solid.
#[test]
fn no_public_door_carries_over_a_body_no_gate_read() {
    let tol = Tol::witness();
    // The far solid is built at home and carried 2 km out by
    // `transform_rigid`, which asks nothing: built there, certification's
    // ask of the session box would refuse its first edge.
    let home = common::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let out = geom_core::RigidMotion::translation(geom_core::Vec3::new(2.0e3, 0.0, 0.0)).unwrap();
    let far = topo::transform_rigid(&home, &out).expect("the brick moves");
    let arrival = finished(brick::<f64>(0.03), tol).expect("the brick finishes");
    let mut seeded = topo::Assembled::<f64>::of_solids(far);
    seeded
        .graft_finished(&arrival, None, tol)
        .expect("the finished arrival grafts");
    assert!(!seeded.carries_its_arrivals(), "a seeded graft derives");
    assert!(
        topo::finish_assembled(seeded, tol).is_err(),
        "and its gate refuses the far solid"
    );
}

/// **A box of turns carries however wide**: a [`RigidMotion`] is proper
/// by its doors (its mints, `compose`, `inverse`, `translated`, and the
/// projection and the inclusion, which read a stored motion and mirror
/// none), so the carry reads no handedness. A `±0.6` rad turn, a turn
/// over `[0.2, 1.0]` rad, a `±0.8` rad turn (whose `(u × v) · w` reads
/// `[-0.038, 1.974]` at plain `Interval`) and four joints of `±0.3` rad
/// (`[-0.579, 2.772]`) all carry. Red with a carry that refuses a box
/// whose determinant's enclosure reaches zero.
#[test]
fn a_gather_under_a_wide_box_of_turns_still_carries() {
    let tol = Tol::witness();
    let turns = [(-0.6, 0.6), (0.2, 1.0), (-0.8, 0.8)].map(|(lo, hi)| {
        (
            format!("a z-turn over [{lo}, {hi}] rad"),
            RigidMotion::<Interval>::rotation(UnitVec3::exact_z(), Interval::from_bounds(lo, hi))
                .expect("a finite box of angles"),
        )
    });
    for (what, turn) in turns
        .into_iter()
        .chain([("four joints of ±0.3 rad".to_owned(), four_joints())])
    {
        let (a, b) = (
            finished(brick::<Interval>(-0.02), tol).expect("the brick finishes"),
            finished(brick::<Interval>(0.03), tol).expect("the brick finishes"),
        );
        let mut assembled = topo::Assembled::<Interval>::new();
        assembled
            .graft_finished(&a, None, tol)
            .expect("the arrival grafts");
        assembled
            .graft_finished(&b, Some(turn), tol)
            .unwrap_or_else(|e| panic!("{what}: the turned arrival grafts: {e:?}"));
        assert!(
            assembled.carries_its_arrivals(),
            "{what}: the turned arrival is carried"
        );
    }
}

/// Four joints of `±0.3` rad composed about two axes, at plain `Interval`:
/// a minted box of rotations whose enclosure of `(u × v) · w` is wide.
fn four_joints() -> RigidMotion<Interval> {
    let turn = |axis: UnitVec3<Interval>| {
        RigidMotion::<Interval>::rotation(axis, Interval::from_bounds(-0.3, 0.3))
            .expect("a finite box of angles")
    };
    turn(UnitVec3::exact_z())
        .compose(turn(UnitVec3::exact_x()))
        .and_then(|m| m.compose(turn(UnitVec3::exact_z())))
        .and_then(|m| m.compose(turn(UnitVec3::exact_x())))
        .expect("the joints compose")
}
