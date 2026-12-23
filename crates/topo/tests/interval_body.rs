//! `Body<Interval>` instantiation (the M0 carry, discharged at M1 PR 5):
//! the declined cube built at `T = Interval` through the public Euler
//! operators, validated at both tiers.
//!
//! This is Q1's genericity boundary exercised end to end: topology is
//! scalar-free and never consults a predicate, so the construction is
//! the *same operator sequence* as the `f64` cube with `from_f64`
//! coordinate enclosures — the pure-replay model's interval lane. No
//! tolerance machinery is touched (structural validation reads no
//! scalar), so this file is free of the one-test-per-process funnel
//! discipline that `geom-core`'s interval band tests observe.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::spline::Knots;
use std::sync::Arc;
use topo::construction::Construct;

use geom::{NurbsSurface, Surface};
use geom_core::Tol;
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Interval, Point3, Real};
use geom_core::test_support::RawEnds as _;
use topo::construction::FaceSurface;
use topo::{ValidationError, validate, validate_closed, validate_geometric};

use crate::common;

#[test]
fn interval_cube_builds_and_validates_at_both_tiers() {
    // The §9.4.2-minimal cube (1 mvfs + 7 mev + 5 mef) with its face
    // geometry declined, at `T = Interval`: [`common::declined_cube`],
    // the same generic door the geometric rows below take. The pure-
    // replay claim this file is about is that ONE operator sequence
    // instantiates at both scalars, so taking the shared builder here
    // states it instead of transcribing it.
    let cube = common::declined_cube::<Interval>(Tol::witness());
    let body = cube.body;
    // The strut up from B, whose far end is the B' corner read below.
    let e_bb = cube.mevs[4];

    // Minimal counts, both validation tiers.
    assert_eq!(body.vertices().count(), 8);
    assert_eq!(body.edges().count(), 12);
    assert_eq!(body.faces().count(), 6);
    assert_eq!(body.half_edges().count(), 24);
    assert_eq!(validate(&body), Ok(()));
    assert_eq!(validate_closed(&body), Ok(()));

    // The geometry arenas really carry intervals, and this corner's
    // enclosure is a single POINT rather than a bracket: `Real::from_f64`
    // is an exact embedding and the shared door's coordinates are the
    // unit square's dyadic 0.0/1.0, so nothing here is widened. That is
    // this file's premise, not an incidental convenience — a door built
    // on coordinates no `f64` represents exactly would make these
    // equalities the wrong assertion rather than a failing one.
    let b_prime = body.get_vertex(e_bb.vertex).unwrap();
    let p = body.get_point(b_prime.point).unwrap();
    assert_eq!((p.x.lo(), p.x.hi()), (1.0, 1.0));
    assert_eq!((p.y.lo(), p.y.hi()), (0.0, 0.0));
    assert_eq!((p.z.lo(), p.z.hi()), (1.0, 1.0));
}

// ---------------------------------------------------------------------
// M2 PR 3: the GEOMETRIC cube at the interval scalar — containment
// through certification. The same generic builder as the f64 lane
// (pure-replay: identical operator sequence, enclosure coordinates);
// every attachment gate and the full tier-3 pass classify their
// residual enclosures definitely.
// ---------------------------------------------------------------------

#[test]
fn interval_geometric_cube_passes_tier3() {
    // Upgraded first (M2 PR 4 fix pass: prefer-intrinsic enforcement —
    // the cube's transverse chords must carry Intersection at rest).
    let t = common::geometric_cube::<Interval>(geom_core::Tol::witness());
    assert_eq!(validate(&t.body), Ok(()));
    assert_eq!(validate_closed(&t.body), Ok(()));
    let mut body = t.body;
    common::describe_as_intersections(&mut body, geom_core::Tol::witness());
    assert_eq!(validate_geometric(&body, Tol::witness()), Ok(()));
    // Certification records are genuine enclosures: max residual
    // brackets are finite, tiny, and contain no poison.
    for (_, curve) in body.curves() {
        let r = curve.certified().unwrap().certificate().max_residual;
        assert!(r.lo().is_finite() && r.hi().is_finite());
        assert!(r.hi() < 1e-12, "residual enclosure too wide: {r:?}");
    }
}

#[test]
fn interval_cube_upgrades_to_intersections() {
    // The prefer-intrinsic upgrade in the interval lane: transversality
    // margins classify Positive from genuine enclosures.
    let t = common::geometric_cube::<Interval>(geom_core::Tol::witness());
    let mut body = t.body;
    common::describe_as_intersections(&mut body, geom_core::Tol::witness());
    assert_eq!(validate_geometric(&body, Tol::witness()), Ok(()));
}

/// A described net carrying poison is refused at rest at the interval
/// scalar, on its face. Poison is the scalar's own (`Real::from_f64(NaN)`
/// is NaI here, as it is NaN at `f64`), so the state a net is in is
/// preserved by the lift and the same face draws the same verdict: the
/// session box's, whose cover of the face refuses.
#[test]
fn interval_described_net_carrying_poison_is_refused_on_its_face() {
    let t = common::geometric_cube::<Interval>(geom_core::Tol::witness());
    let mut body = t.body;
    common::describe_as_intersections(&mut body, geom_core::Tol::witness());
    assert_eq!(validate_geometric(&body, Tol::witness()), Ok(()));

    let face = t.mefs[0].face;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control: Vec<Point3<Interval>> = (0..4)
        .map(|i| {
            Point3::new(
                Interval::from_f64(f64::NAN),
                Interval::from_f64(f64::from(i)),
                Interval::from_f64(2.0),
            )
        })
        .collect();
    let net = NurbsSurface::new(
        Knots::from(kv.clone()).fixture_at(geom_core::Real::from_f64),
        Knots::from(kv).fixture_at(geom_core::Real::from_f64),
        control,
        vec![Real::one(); 4],
    )
    .unwrap();
    assert!(
        !net.is_finite(),
        "the fixture is a corrupt net at this scalar"
    );
    // Lifts RechartStrandsDescriptions: the poisoned described net is the surface check's subject.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(net)),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();

    let errs = validate_geometric(&body, Tol::witness())
        .expect_err("corrupt described geometry is refused at the interval scalar too");
    // The session box cannot bound a face whose net bounds no region,
    // so it refuses the face, alone, before check 1 runs, naming the
    // state as a described net; check 1's own verdict at this scalar is
    // `tier3_tests::check_1_names_a_described_net_carrying_poison_at_interval`.
    assert!(
        matches!(
            &errs[..],
            [ValidationError::SessionBoxUncovered {
                face: f,
                cause: topo::UncoveredCause::PoisonedNet,
                ..
            }] if *f == face
        ),
        "the box names the corrupt described surface, not as a pending face: {errs:?}",
    );
}
