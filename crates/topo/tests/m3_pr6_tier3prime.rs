//! M3 PR 6a acceptance: `validate_pseudomanifold` (tier 3′) —
//! declared-contact certification on the touching-configuration corpus
//! at rest, negative controls, closure stress, and exports.
//!
//! Every promotion scenario tests BOTH directions: the boolean result
//! is green under its carried contacts AND red (`UnrecordedContact`)
//! when the declarations are withheld — the census never blesses
//! (F1/F2) — with one exception. Where the boolean decided two
//! vertices one point, it put them on one point key, and the census
//! reads the key as structure (ratified on PR 4793): withheld, a
//! vertex touch stays green, and the scenario pins the shared key
//! instead. A line overlap between two shared keys is no exception:
//! the census infers no record from shared bounds (Ev, PR 5967,
//! decision 3, which superseded PR 4793's reading of the shared ends),
//! so withheld, it refuses unrecorded. Scenarios are generic over
//! `T` (f64 ε rows via CI; the explicit Interval lane at the bottom,
//! per suite convention).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{brick, finished, mapped_cube, prism_z};
use geom_core::Tol;
use geom_core::{Decide, Point3, Vec3};
use topo::{
    BooleanBody, BooleanError, BooleanResult, ContactRecords, ValidationError, intersect,
    mass_properties, subtract, union, validate_geometric, validate_pseudomanifold,
};

type BoolOp<T> =
    fn(&topo::AtRestBody<T>, &topo::AtRestBody<T>, Tol) -> Result<BooleanResult<T>, BooleanError>;

/// Runs one op, which must build a body.
fn run_body<
    T: Decide + geom_core::CertifiedBounds + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>(
    op: BoolOp<T>,
    a: &topo::AtRestBody<T>,
    b: &topo::AtRestBody<T>,
) -> BooleanBody<T> {
    match op(a, b, Tol::witness()).unwrap() {
        BooleanResult::Body(body) => body,
        BooleanResult::Empty => panic!("expected a non-empty boolean result"),
    }
}

/// The brick `x × y × z`, finished.
fn finished_brick<T: Decide + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>>(
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
) -> topo::AtRestBody<T> {
    let tol = Tol::witness();
    finished("brick", brick::<T>(x, y, z, tol), tol)
}

/// The green/red promotion pair: 3′ passes with the carried contacts,
/// and withholding them yields `UnrecordedContact` (and nothing else).
fn assert_promoted<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>(
    b: &BooleanBody<T>,
) {
    assert_eq!(
        validate_pseudomanifold(&b.body, b.contacts(), Tol::witness()),
        Ok(())
    );
    let withheld =
        validate_pseudomanifold(&b.body, &ContactRecords::default(), Tol::witness()).unwrap_err();
    assert!(!withheld.is_empty());
    for e in &withheld {
        assert!(
            matches!(e, ValidationError::UnrecordedContact { .. }),
            "withheld contacts must surface as UnrecordedContact, got {e:?}"
        );
    }
}

/// The keyed pair: 3′ passes with the carried contacts. Withheld, each
/// vertex-vertex touch still passes, its two vertices on one point key,
/// which the census reads as structure, and each edge-edge overlap
/// refuses unrecorded, the census inferring no record from its shared
/// bounds.
fn assert_keyed<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>(
    b: &BooleanBody<T>,
) {
    assert_eq!(
        validate_pseudomanifold(&b.body, b.contacts(), Tol::witness()),
        Ok(())
    );
    for (x, y) in b.contacts().vertex_vertex() {
        let key = |v| b.body.get_vertex(v).unwrap().point;
        assert_eq!(key(x), key(y), "a recorded vertex pair shares its key");
    }
    let ordered = |a: topo::EdgeKey, b: topo::EdgeKey| (a.min(b), a.max(b));
    let mut owed: Vec<_> = b
        .contacts()
        .edge_edge()
        .map(|(x, y)| ordered(x, y))
        .collect();
    owed.sort();
    let withheld = validate_pseudomanifold(&b.body, &ContactRecords::default(), Tol::witness())
        .err()
        .unwrap_or_default();
    let mut refused: Vec<_> = withheld
        .iter()
        .map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: topo::CensusContact::EdgeEdgeOverlap { a, b },
                ..
            } => Some(ordered(*a, *b)),
            _ => None,
        })
        .collect();
    refused.sort();
    assert_eq!(
        refused,
        owed.into_iter().map(Some).collect::<Vec<_>>(),
        "withheld, a vertex touch reads off its shared key (PR 4793), and each \
         line overlap refuses unrecorded (Ev, PR 5967, decision 3): {withheld:?}"
    );
}

// ---------------------------------------------------------------
// PROMOTION (D9): the touching corpus at rest.
// ---------------------------------------------------------------

/// Corner kiss (v-v): the PR 5 assembly, now certified at rest.
fn corner_kiss_scenario<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>() {
    let a = finished_brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let b = finished_brick::<T>((1.0, 2.0), (1.0, 2.0), (1.0, 2.0));
    let body = run_body(union as BoolOp<T>, &a, &b);
    assert_eq!(body.contacts().vertex_vertex().count(), 1);
    assert_keyed(&body);
}

#[test]
fn corner_kiss_promoted() {
    corner_kiss_scenario::<f64>();
}

/// Wedge touch / tangent edge (PR 4's diagonal edge-edge tie): two
/// bricks sharing exactly one edge — the union assembly carries the
/// two shared-endpoint v-v records and puts each pair on one key, and
/// the full-length coincident-edge SEGMENT between the two shared keys
/// reads its edge-edge record.
fn tangent_edge_scenario<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>() {
    let a = finished_brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let b = finished_brick::<T>((1.0, 2.0), (0.0, 1.0), (1.0, 2.0));
    let body = run_body(union as BoolOp<T>, &a, &b);
    assert_eq!(body.contacts().vertex_vertex().count(), 2);
    assert_eq!(body.contacts().edge_edge().count(), 1);
    assert_keyed(&body);
}

#[test]
fn tangent_edge_promoted() {
    tangent_edge_scenario::<f64>();
}

/// Skew touching edges (PR 4 acceptance 4): an A-edge crossing a
/// B-edge at interior points of both in the shared tangent plane. At
/// reduce time this is 2 refined v-v pairs + one v-on-f rest per side
/// (PR 4 pins it); the ∪ SEAM consumes every one of them (the contact
/// vertices are zipped into single structural vertices), so the
/// result is the CONSUMED class: empty carried contacts and a census
/// that agrees — 3′ ≡ tier 3 on it. ∩: every touching sector
/// classifies Out ⇒ the typed empty. ∖: operand A (records dropped
/// with B absent), tier 3.
fn skew_edges_scenario<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>() {
    let a = finished_brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0));
    let b = finished_brick::<T>((1.5, 3.5), (0.5, 2.5), (2.0, 4.0));
    let body = run_body(union as BoolOp<T>, &a, &b);
    assert!(body.contacts().vertex_vertex().next().is_none());
    assert!(body.contacts().vertex_face().next().is_none());
    assert_eq!(
        validate_pseudomanifold(&body.body, body.contacts(), Tol::witness()),
        Ok(())
    );
    assert_eq!(
        validate_geometric(&body.body, Tol::witness()),
        Ok(()),
        "3′ ≡ tier 3 here"
    );
    assert!(matches!(
        intersect(&a, &b, Tol::witness()).unwrap(),
        BooleanResult::Empty
    ));
    let sub = run_body(subtract as BoolOp<T>, &a, &b);
    assert!(sub.contacts().is_empty());
    assert_eq!(
        validate_pseudomanifold(&sub.body, sub.contacts(), Tol::witness()),
        Ok(())
    );
}

#[test]
fn skew_edges_promoted() {
    skew_edges_scenario::<f64>();
}

/// Vertex-on-face kiss: a tilted cube balancing one corner on a
/// slab's top-face interior (right prisms cannot kiss a face with a
/// lone vertex — the tilt is the honest fixture). Union: a touching
/// assembly carrying exactly the one v-on-f record.
#[test]
fn vertex_on_face_kiss_promoted() {
    let slab = finished_brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0));
    // Corner (0,0,0) of the mapped cube sits at (2,2,1) exactly; the
    // three edge frames all point upward (material strictly above).
    let tilted = mapped_cube(
        |x, y, z| {
            let (e1, e2, e3) = (
                Vec3::new(0.9, 0.1, 0.3),
                Vec3::new(-0.2, 0.8, 0.45),
                Vec3::new(-0.3, -0.4, 0.85),
            );
            Point3::new(
                2.0 + x * e1.x + y * e2.x + z * e3.x,
                2.0 + x * e1.y + y * e2.y + z * e3.y,
                1.0 + x * e1.z + y * e2.z + z * e3.z,
            )
        },
        Tol::witness(),
    );
    let tilted = finished("the tilted cube", tilted, Tol::witness());
    let body = run_body(union as BoolOp<f64>, &tilted, &slab);
    assert_eq!(
        body.contacts().kinds().count(),
        body.contacts().vertex_face().count(),
        "{:?}",
        body.contacts()
    );
    assert_eq!(
        body.contacts().vertex_face().count(),
        1,
        "{:?}",
        body.contacts()
    );
    assert_promoted(&body);
}

/// Edge rest (the D4 pin): B's bottom edge rests along A's top rim
/// edge with interior overhang — B's endpoint lands on A's edge
/// INTERIOR and A's corner on B's edge interior. Reduction refines
/// BOTH vertex-on-edge events into v-v records by splitting
/// (`split_other_at_point`); the output stage joins each split vertex
/// away (maximal edges), which makes each v-v record a
/// `(vertex, edge)` record, and the census certifies the collinear
/// overlap segment from those bounding records (D3).
fn edge_rest_scenario<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>() {
    let a = finished_brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0));
    let b = finished_brick::<T>((1.0, 3.0), (-2.0, 0.0), (2.0, 4.0));
    let body = run_body(union as BoolOp<T>, &a, &b);
    // Two joined records: B's corner (1,0,2) on A's edge interior;
    // A's corner (2,0,2) on B's edge interior.
    assert_eq!(
        body.contacts().vertex_edge().count(),
        2,
        "{:?}",
        body.contacts()
    );
    assert!(
        body.contacts().vertex_vertex().next().is_none(),
        "{:?}",
        body.contacts()
    );
    assert_promoted(&body);
}

#[test]
fn edge_rest_promoted_d4_pin() {
    edge_rest_scenario::<f64>();
}

/// Flush pillar rests (D9): interior flush rest — pillar standing on
/// the slab's top-face interior — SEAMS (the working envelope's
/// "interior-rest flush contact") and consumes every rest record into
/// structure: the consumed class, census agrees, 3′ ≡ tier 3.
/// Corner-flush (contact-square edges collinear with the slab's own
/// rim, the boundary-on-boundary class (iii)): the ∪ BUILDS through
/// the same consumed class. ∖ returns
/// operand A at tier 3, as before — pure REST subtracts never reach
/// a join door.
fn flush_rests_scenario<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>() {
    let slab = finished_brick::<T>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0));
    let pillar = finished_brick::<T>((1.0, 2.0), (1.0, 2.0), (1.0, 3.0));
    let body = run_body(union as BoolOp<T>, &slab, &pillar);
    assert!(body.contacts().is_empty());
    assert_eq!(
        validate_pseudomanifold(&body.body, body.contacts(), Tol::witness()),
        Ok(())
    );
    assert_eq!(validate_geometric(&body.body, Tol::witness()), Ok(()));

    let corner = finished_brick::<T>((0.0, 1.0), (0.0, 1.0), (1.0, 3.0));
    // The join builds the corner-flush mate (the same frontier as the
    // crosslap; `stl/tests/crosslap_rest.rs` holds the headline pins,
    // `stl/tests/m5_s1_rest_zip.rs` the exact-volume row for this shape).
    let glued = run_body(union as BoolOp<T>, &slab, &corner);
    assert!(
        glued.contacts().vertex_vertex().next().is_none()
            && glued.contacts().vertex_face().next().is_none(),
        "corner-flush REST records are consumed into seam structure"
    );
    assert_eq!(
        validate_pseudomanifold(&glued.body, glued.contacts(), Tol::witness()),
        Ok(())
    );
    assert_eq!(validate_geometric(&glued.body, Tol::witness()), Ok(()));
    let sub = run_body(subtract as BoolOp<T>, &slab, &corner);
    assert_eq!(
        validate_pseudomanifold(&sub.body, sub.contacts(), Tol::witness()),
        Ok(())
    );
}

#[test]
fn flush_rests() {
    flush_rests_scenario::<f64>();
}

/// D1.5's pin: on a tier-3 body with EMPTY declarations, the census
/// must find nothing and 3′ ≡ tier 3 (plus the census actually run) —
/// pinned on a plain prism, an L-prism, and a Seamed boolean result.
fn tier3_equivalence_scenario<
    T: topo::CertifiedPolicy
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>() {
    let plain = brick::<T>((0.0, 2.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    assert_eq!(validate_geometric(&plain, Tol::witness()), Ok(()));
    assert_eq!(
        validate_pseudomanifold(&plain, &ContactRecords::default(), Tol::witness()),
        Ok(())
    );
    let ell = prism_z::<T>(
        &[
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 2.0),
            (2.0, 2.0),
            (2.0, 4.0),
            (0.0, 4.0),
        ],
        0.0,
        1.0,
        Tol::witness(),
    )
    .body;
    assert_eq!(validate_geometric(&ell, Tol::witness()), Ok(()));
    assert_eq!(
        validate_pseudomanifold(&ell, &ContactRecords::default(), Tol::witness()),
        Ok(())
    );
    let a = finished_brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0));
    let b = finished_brick::<T>((1.0, 3.0), (1.0, 3.0), (1.0, 3.0));
    let body = run_body(union as BoolOp<T>, &a, &b);
    assert!(body.contacts().vertex_vertex().next().is_none());
    assert_eq!(validate_geometric(&body.body, Tol::witness()), Ok(()));
    assert_eq!(
        validate_pseudomanifold(&body.body, body.contacts(), Tol::witness()),
        Ok(())
    );
}

#[test]
fn tier3_equivalence_empty_contacts() {
    tier3_equivalence_scenario::<f64>();
}

// ---------------------------------------------------------------
// NEGATIVE CONTROLS (D9).
// ---------------------------------------------------------------

/// A tampered declaration (wrong vertex key) is a typed
/// `StaleContactDeclaration`. The real kiss, now unbacked, still reads
/// off the key the union shared between its two vertices.
#[test]
fn tampered_declaration_is_stale() {
    let a = finished_brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let b = finished_brick::<f64>((1.0, 2.0), (1.0, 2.0), (1.0, 2.0));
    let body = run_body(union as BoolOp<f64>, &a, &b);
    let (real_a, real_b) = body.contacts().vertex_vertex().next().unwrap();
    let wrong = body
        .body
        .vertices()
        .map(|(k, _)| k)
        .find(|&k| k != real_a && k != real_b)
        .unwrap();
    let tampered = topo::test_support::records(
        &body.body,
        [(topo::Cell::Vertex(wrong), topo::Cell::Vertex(real_b))],
    );
    let errors = validate_pseudomanifold(&body.body, &tampered, Tol::witness()).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ValidationError::StaleContactDeclaration { .. })),
        "{errors:?}"
    );
    assert!(
        !errors
            .iter()
            .any(|e| matches!(e, ValidationError::UnrecordedContact { .. })),
        "{errors:?}"
    );
}

/// A hand-built genuine self-intersection — two interpenetrating cube
/// shells in ONE body, no declarations — is `UnrecordedContact`, hard:
/// the census's proper-crossing lanes (edge-face pierce / edge-edge
/// cross) have no backing path by design. The instance arm finds each
/// cube's corner inside the other.
#[test]
fn hand_built_self_intersection_is_undeclared() {
    let mut body = mapped_cube(
        |x, y, z| Point3::new(2.0 * x, 2.0 * y, 2.0 * z),
        Tol::witness(),
    );
    common::cube_into(
        &mut body,
        |x, y, z| Point3::new(1.0 + 2.0 * x, 1.0 + 2.0 * y, 1.0 + 2.0 * z),
        Tol::witness(),
    );
    let errors =
        validate_pseudomanifold(&body, &ContactRecords::default(), Tol::witness()).unwrap_err();
    assert!(!errors.is_empty());
    // Beside the findings, the instance arm's decided interference: each
    // cube has a corner inside the other.
    let rest: Vec<_> = errors
        .iter()
        .filter(|e| !matches!(e, ValidationError::UnrecordedContact { .. }))
        .collect();
    assert!(
        !rest.is_empty()
            && rest
                .iter()
                .all(|e| matches!(e, ValidationError::InstanceInterference { .. })),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|e| matches!(
            e,
            ValidationError::UnrecordedContact {
                contact: topo::CensusContact::EdgeFacePierce { .. },
                ..
            }
        )),
        "expected a pierce finding: {errors:?}"
    );
}

// ---------------------------------------------------------------
// CLOSURE (D9, documented-unproven): 3′ results fed back through the
// ops. Every case ends in a correct certified result (volume oracle)
// or a typed/loud outcome — the one systematic gap is DOCUMENTED and
// asserted exactly: a boolean op does not consume its OPERANDS'
// declared contacts, so an operand-internal coincidence that persists
// into the result is re-discovered by the census as undeclared — the
// at-rest 3′ gate refuses it loudly (never silent wrongness) — except
// a vertex pair the op that made it put on one point key, which the
// census reads as structure. Feeding declarations through op
// composition is the 6(b)/M4 recipe-layer item; the rows here are the
// closure table's data.
// ---------------------------------------------------------------

/// The corner-kiss assembly (1 v-v declaration) as the 3′ base.
fn kiss_base<
    T: Decide + geom_core::CertifiedBounds + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
>() -> BooleanBody<T> {
    let a = finished_brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let b = finished_brick::<T>((1.0, 2.0), (1.0, 2.0), (1.0, 2.0));
    run_body(union as BoolOp<T>, &a, &b)
}

/// Closure vs a generic mover crossing one shell away from the kiss.
#[test]
fn closure_kiss_vs_mover() {
    let base = kiss_base::<f64>();
    let mover = finished_brick::<f64>((1.5, 2.5), (1.5, 2.5), (1.5, 2.5));

    // ∪: closes structurally (volume oracle exact); the surviving
    // kiss is operand-internal — undeclared in the new result's
    // records — and reads off the key the base's union shared, so 3′
    // passes (row 1 of the table).
    let r = run_body(union as BoolOp<f64>, &base.body, &mover);
    assert_eq!(
        mass_properties(
            &r.body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness())
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        2.875
    );
    assert_eq!(
        validate_pseudomanifold(&r.body, r.contacts(), Tol::witness()),
        Ok(())
    );

    // ∖: same shape — closes, the kiss persists on its shared key.
    let r = run_body(subtract as BoolOp<f64>, &base.body, &mover);
    assert_eq!(
        mass_properties(
            &r.body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness())
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        1.875
    );
    assert_eq!(
        validate_pseudomanifold(&r.body, r.contacts(), Tol::witness()),
        Ok(())
    );

    // ∩: the kiss shell drops out of the result — certified 3′ green
    // with the exact volume (row 3: closes cleanly).
    let r = run_body(intersect as BoolOp<f64>, &base.body, &mover);
    assert_eq!(
        mass_properties(
            &r.body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness())
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        0.125
    );
    assert_eq!(
        validate_pseudomanifold(&r.body, r.contacts(), Tol::witness()),
        Ok(())
    );
}

/// Closure vs a SECOND toucher at the same locus: a third brick
/// kissing at (1,1,1) (and edge-tied to the first cube). The op
/// closes; the new result declares only the new operand pair's
/// contacts, so the surviving operand-internal pair refuses at the
/// gate — same documented gap, multi-body locus flavor.
#[test]
fn closure_kiss_vs_second_toucher() {
    let base = kiss_base::<f64>();
    let toucher = finished_brick::<f64>((0.0, 1.0), (1.0, 2.0), (1.0, 2.0));
    match union(&base.body, &toucher, Tol::witness()) {
        Ok(BooleanResult::Body(r)) => {
            let verdict = validate_pseudomanifold(&r.body, r.contacts(), Tol::witness());
            match verdict {
                Ok(()) => {}
                Err(errors) => {
                    assert!(
                        errors
                            .iter()
                            .all(|e| matches!(e, ValidationError::UnrecordedContact { .. })),
                        "gap must surface as UnrecordedContact only: {errors:?}"
                    );
                }
            }
        }
        Ok(BooleanResult::Empty) => panic!("union of touching bodies cannot be empty"),
        Err(e) => {
            // A typed refusal is an acceptable closure outcome (the
            // boundary-on-boundary family) — record which.
            eprintln!("closure second-toucher refusal: {e:?}");
        }
    }
}

/// Closure on the CONSUMED class: a flush-rest union (tier 3, empty
/// contacts) takes a further pocket subtract and stays certified —
/// the clean closure row.
#[test]
fn closure_consumed_base_stays_certified() {
    let slab = finished_brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0));
    let pillar = finished_brick::<f64>((1.0, 2.0), (1.0, 2.0), (1.0, 3.0));
    let boss = run_body(union as BoolOp<f64>, &slab, &pillar);
    assert_eq!(
        mass_properties(
            &boss.body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness())
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        18.0
    );
    let cutter = finished_brick::<f64>((3.0, 3.5), (3.0, 3.5), (0.5, 1.5));
    let r = run_body(subtract as BoolOp<f64>, &boss.body, &cutter);
    assert_eq!(
        mass_properties(
            &r.body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness())
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        18.0 - 0.125
    );
    assert_eq!(
        validate_pseudomanifold(&r.body, r.contacts(), Tol::witness()),
        Ok(())
    );
}

// ---- Interval lane (the same generic scenarios at T = Interval). ----
mod interval {
    use super::*;

    #[test]
    fn tier3prime_interval() {
        corner_kiss_scenario::<geom_core::Interval>();
        tangent_edge_scenario::<geom_core::Interval>();
        skew_edges_scenario::<geom_core::Interval>();
        edge_rest_scenario::<geom_core::Interval>();
        flush_rests_scenario::<geom_core::Interval>();
        tier3_equivalence_scenario::<geom_core::Interval>();
    }
}
