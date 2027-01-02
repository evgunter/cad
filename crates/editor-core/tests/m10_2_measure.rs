//! **M10-2 — measurement sinks and assertions**, evaluated.
//!
//! The wire half lives in `m10_2_measure_wire.rs`; this suite is about
//! what a measure MEANS. Its spine is the worked example of
//! ERROR-DESIGN's two-hole plate: a plate with two circular holes, a
//! measure of the web between their walls, and an assertion that the
//! web clears a minimum — then a parameter edit that flips the verdict.
//!
//! Every closed form is checked against an INDEPENDENT oracle:
//! geometry whose answer is known from how it was authored, never from
//! a previous run of the code under test.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::{AuthoredNode, ProgramArcData};

use editor_core::UnitSym;
use editor_core::test_support::evaluate;
use editor_core::{
    AssertionRelation, AssertionVerdict, CancelToken, Dimension, DocEdit, DocumentId, EvalOptions,
    Evaluation, Formula, FreeValue, FreeVar, LoopProgram, MeasurePrimitive, Node, NodeErrorKind,
    ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, SitedRef, SlotId,
    SplitHalf, StableName, ValuePayload, VarName, apply,
};
use fixture::{ang, len};
use geom_core::{Point3, Tol};

/// The plate's hole radius, as a document parameter — the thing the
/// e2e edits to flip the assertion.
const HOLE_R: &str = "hole_r";
/// Hole centres at x = ±`HOLE_X`.
const HOLE_X: f64 = 0.30;
/// The bound the assertion carries: the web must be at least this.
const MIN_WEB: f64 = 0.0005;

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn push(doc: &editor_core::ProfileDoc, edit: &DocEdit<ProfileProgram>) -> ProfileDoc {
    apply(doc, edit, Tol::witness())
        .unwrap_or_else(|e| panic!("edit refused: {e}"))
        .doc
}

/// Inserts a node and returns the document beside the minted id — the
/// [`push`] shape for a node whose id the caller needs.
fn mint(doc: &editor_core::ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("edit refused: {e}"));
    let id = applied.record.minted.expect("an insert mints an id");
    (applied.doc, id)
}

/// **The two-hole plate**, authored through the public edit door as a
/// user would: a rectangular plate, and beside it two
/// parameter-driven cylindrical hole tools.
///
/// The tools are separate extrudes, which is what the worked example
/// describes ("two cylindrical holes") and what makes the web measure
/// a genuinely CROSS-NODE one: each wall is minted by its own node, so
/// the measure's two references are two DAG edges into two different
/// values.
///
/// Returns the plate body and the two hole nodes.
fn plate() -> (ProfileDoc, RecipeNodeId, [RecipeNodeId; 2]) {
    let mut doc = ProfileDoc::empty(DocumentId::derive("m10-2-plate"), Tol::witness());
    doc = push(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static(HOLE_R),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.2,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: None,
            }),
        },
    );
    let outer = LoopProgram::Chain(vec![
        ProgramStep::Start([len(-1.0), len(-0.5)].into()),
        ProgramStep::LineTo(ProgramTarget::Point([len(1.0), len(-0.5)].into())),
        ProgramStep::LineTo(ProgramTarget::Point([len(1.0), len(0.5)].into())),
        ProgramStep::LineTo(ProgramTarget::Point([len(-1.0), len(0.5)].into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    // Ids are READ from the document rather than counted out here.
    doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![outer.into()],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
    );
    let outer_p = crate::fixture::newest(&doc);
    doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: outer_p.into(),
                distance: len(0.1),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    );
    let plate = crate::fixture::newest(&doc);
    let mut holes = [plate; 2];
    for (i, cx) in [-HOLE_X, HOLE_X].into_iter().enumerate() {
        doc = push(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(Node::Profile(ProfileProgram {
                    loops: vec![
                        LoopProgram::Circle {
                            centre: [len(cx), len(0.0)].into(),
                            radius: Formula::named(VarName::from_static(HOLE_R), Dimension::Length),
                        }
                        .into(),
                    ],
                    ids: Vec::new(),
                    on: None,
                })),
                fresh: Vec::new(),
            },
        );
        let hole_p = crate::fixture::newest(&doc);
        doc = push(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(Node::Extrude {
                    profile: hole_p.into(),
                    distance: len(0.1),
                    slide: editor_core::straight(),
                }),
                fresh: Vec::new(),
            },
        );
        // Each hole joins the plate's space where it stands.
        let hole = crate::fixture::newest(&doc);
        let (next, placed) =
            fixture::against(doc, plate, hole, &geom_core::RigidMotion::identity());
        doc = next;
        holes[i] = placed;
    }
    (doc, plate, holes)
}

fn faces_of_kind(
    ev: &Evaluation<f64>,
    body: RecipeNodeId,
    kind: geom::SurfaceKind,
) -> Vec<SitedRef> {
    use editor_core::{EntityKind, GeomPred, NamePat, Selector, SurfaceKindSet, select_where};
    let mut faces = select_where(
        ev,
        body,
        &Selector::of(NamePat::of_kind(EntityKind::Face)),
        &[GeomPred::SurfaceKind(SurfaceKindSet::just(kind))],
        &no_params(),
        Tol::witness(),
    )
    .expect("the surface-kind atom is exact and never refuses");
    faces.sort();
    // Selected FROM `body`, so that is where the carrier is read: the
    // natural authoring pattern, and the one that reports placed
    // geometry.
    faces
        .into_iter()
        .map(|name| SitedRef::new(body, name))
        .collect()
}

fn no_params() -> editor_core::VarEnv<f64> {
    ProfileDoc::empty_derived("m10-2-noparams", Tol::witness()).var_env::<f64>()
}

/// One wall per hole, found the way a user finds them: evaluate, then
/// ask the selection door for that hole's CYLINDRICAL faces. Nothing
/// here hand-writes a role path.
///
/// A circular extrude's wall is TWO faces sharing one cylinder
/// carrier (the disc lowers to two half-circle arcs), and the closed
/// form reads the carrier — so either face answers for the hole, and
/// the first in canonical order is taken.
fn hole_walls(ev: &Evaluation<f64>, holes: [RecipeNodeId; 2]) -> Vec<SitedRef> {
    holes
        .into_iter()
        .map(|hole| {
            let mut walls = faces_of_kind(ev, hole, geom::SurfaceKind::Cylinder);
            assert!(!walls.is_empty(), "hole {hole:?} has a cylindrical wall");
            walls.remove(0)
        })
        .collect()
}

/// The air between the two slabs of [`two_slabs`].
const SLAB_GAP: f64 = 2.0;

/// Two DISJOINT axis-aligned slabs, the lower occupying z in [0, 1]
/// and the upper z in [1 + SLAB_GAP, 2 + SLAB_GAP]. Returns
/// (doc, lower, upper).
fn two_slabs() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut doc = ProfileDoc::empty(DocumentId::derive("m10-2-slabs"), Tol::witness());
    let square = || {
        LoopProgram::Chain(vec![
            ProgramStep::Start([len(0.0), len(0.0)].into()),
            ProgramStep::LineTo(ProgramTarget::Point([len(1.0), len(0.0)].into())),
            ProgramStep::LineTo(ProgramTarget::Point([len(1.0), len(1.0)].into())),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(1.0)].into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
    };
    let mut slabs = Vec::new();
    for z in [0.0, 1.0 + SLAB_GAP] {
        doc = push(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(Node::Profile(ProfileProgram {
                    loops: vec![square().into()],
                    ids: Vec::new(),
                    on: None,
                })),
                fresh: Vec::new(),
            },
        );
        let profile = crate::fixture::newest(&doc);
        doc = push(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(Node::Extrude {
                    profile: profile.into(),
                    distance: len(1.0),
                    slide: editor_core::straight(),
                }),
                fresh: Vec::new(),
            },
        );
        let slab = crate::fixture::newest(&doc);
        // The upper slab stands `z` up the lower one's own z.
        let slab = match slabs.first() {
            None => slab,
            Some(&lower) => {
                let (next, placed) = fixture::slid(doc, lower, slab, [0.0, 0.0, z]);
                doc = next;
                placed
            }
        };
        slabs.push(slab);
    }
    (doc, slabs[0], slabs[1])
}

/// A named cap of a prism, read at the node that owns it: the prism, or
/// the placement whose copy wears it.
fn cap(ev: &Evaluation<f64>, node: RecipeNodeId, end: editor_core::CapEnd) -> SitedRef {
    use editor_core::{EntityKind, NamePat, SegPat, SegTag, Selector};
    let own = NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end));
    let mut found = editor_core::test_support::selected(ev, node, &Selector::of(own));
    assert_eq!(found.len(), 1, "one {end:?} cap on node {node:?}");
    SitedRef::new(node, found.remove(0))
}

/// One cylindrical wall of a circular extrude, read at that extrude.
fn hole_wall_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> SitedRef {
    let mut walls = faces_of_kind(ev, node, geom::SurfaceKind::Cylinder);
    assert!(!walls.is_empty(), "node {node:?} has a cylindrical wall");
    walls.remove(0)
}

/// A bore and a pin on ONE axis (the z axis through the origin), so
/// the C5 cylinder arm's axis offset `d` is exactly zero and the gap
/// is exactly `r_bore - r_pin`. Returns (doc, bore, pin).
fn coaxial_pair(bore_r: f64, pin_r: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut doc = ProfileDoc::empty(DocumentId::derive("m10-2-coaxial"), Tol::witness());
    let mut prisms = Vec::new();
    for r in [bore_r, pin_r] {
        doc = push(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(Node::Profile(ProfileProgram {
                    loops: vec![
                        LoopProgram::Circle {
                            centre: [len(0.0), len(0.0)].into(),
                            radius: len(r),
                        }
                        .into(),
                    ],
                    ids: Vec::new(),
                    on: None,
                })),
                fresh: Vec::new(),
            },
        );
        let profile = crate::fixture::newest(&doc);
        doc = push(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(Node::Extrude {
                    profile: profile.into(),
                    distance: len(0.5),
                    slide: editor_core::straight(),
                }),
                fresh: Vec::new(),
            },
        );
        let prism = crate::fixture::newest(&doc);
        // The pin joins the bore's space on its axis.
        let prism = match prisms.first() {
            None => prism,
            Some(&bore) => {
                let (next, placed) =
                    fixture::against(doc, bore, prism, &geom_core::RigidMotion::identity());
                doc = next;
                placed
            }
        };
        prisms.push(prism);
    }
    (doc, prisms[0], prisms[1])
}

/// The node the last push minted, read back from the document.
fn last(doc: &ProfileDoc) -> RecipeNodeId {
    crate::fixture::newest(doc)
}

fn measured(ev: &Evaluation<f64>, id: RecipeNodeId) -> (f64, Dimension) {
    match ev.usable(id) {
        Ok(v) => match &v.payload {
            ValuePayload::Measure { value, dim } => (*value, *dim),
            other => panic!("node {id:?} is a {}", other.kind_name()),
        },
        other => panic!("node {id:?} did not evaluate: {other:?}"),
    }
}

fn verdict(ev: &Evaluation<f64>, id: RecipeNodeId) -> AssertionVerdict<f64> {
    match ev.usable(id) {
        Ok(v) => match &v.payload {
            ValuePayload::Assertion(verdict) => verdict.clone(),
            other => panic!("node {id:?} is a {}", other.kind_name()),
        },
        other => panic!("node {id:?} did not evaluate: {other:?}"),
    }
}

/// The typed refusal a node was expected to fail with, rendered — the
/// kind is not `Clone`, so rows match on it through a borrow and this
/// helper only asserts that the node failed at all.
fn failed_kind(ev: &Evaluation<f64>, id: RecipeNodeId) -> &NodeErrorKind {
    match crate::fixture::own_failure(ev, id) {
        Some(e) => &e.kind,
        None => panic!("node {id:?} was expected to fail, got {:?}", ev.stand(id)),
    }
}

/// The plate with a measure of the wall distance and an assertion on
/// the web, `distance(wall, wall) - 2 * hole_r`: the axis separation
/// less both radii, the author's own arithmetic, which the assertion's
/// value defines.
fn plate_with_web() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, _, holes) = plate();
    let walls = hole_walls(&eval(&doc), holes);
    assert_eq!(walls.len(), 2, "two holes, one wall reference each");
    let (doc, web) =
        crate::fixture::measure(doc, &[MeasurePrimitive::Distance { a: 0, b: 1 }], &walls);
    let r = || Formula::named(VarName::from_static(HOLE_R), Dimension::Length);
    let value = Formula::sub(
        crate::fixture::read_var(&doc, web.outputs[0]),
        Formula::add(r(), r()).expect("Length + Length"),
    )
    .expect("Length - Length");
    let measure = web.measures[0];
    let doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value,
                bound: len(MIN_WEB),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let assertion = crate::fixture::newest(&doc);
    (doc, measure, assertion)
}

// ---- The worked example (spec §6) ----

/// **e2e**: author the plate, read the web, read the verdict — then
/// flip the assertion with ONE parameter edit and see `Violated`
/// carrying both numbers.
#[test]
fn the_two_hole_plate_web_measures_and_its_assertion_flips() {
    let (doc, _, assertion) = plate_with_web();

    let ev = eval(&doc);
    let value = crate::fixture::assertion_value(&doc, assertion);
    let web = crate::fixture::reading(&doc, &ev, value).expect("the web reads");
    assert_eq!(
        doc.var(value).and_then(|v| v.kind().dimension()),
        Some(Dimension::Length),
        "a distance less two radii is a Length"
    );
    // The independent oracle: the holes were authored at x = ±0.30 with
    // radius 0.2, so the axis separation is 0.60 and the web is
    // 0.60 - 0.4 = 0.20 exactly. Nothing here reads a previous run.
    assert!(
        (web - 0.2).abs() < 1e-12,
        "the web is 2*{HOLE_X} - 2*0.2 = 0.2, got {web}"
    );
    match verdict(&ev, assertion) {
        AssertionVerdict::Holds { measured, bound } => {
            assert!((measured - 0.2).abs() < 1e-12);
            assert!((bound - MIN_WEB).abs() < 1e-15);
        }
        other => panic!("0.2 >= {MIN_WEB} holds; got {other:?}"),
    }

    // ONE parameter edit: grow each hole to 0.29999, so the two walls
    // very nearly touch. The web becomes 2*0.30 - 2*0.29999 = 2e-5,
    // which is under the 5e-4 bound and must flip the verdict.
    let doc = push(
        &doc,
        &DocEdit::SetVarValue {
            var: VarName::from_static(HOLE_R).into(),
            value: FreeValue::Continuous(0.29999),
        },
    );
    let ev = eval(&doc);
    let web = crate::fixture::reading(&doc, &ev, value).expect("the web reads");
    match verdict(&ev, assertion) {
        AssertionVerdict::Violated { measured, bound } => {
            assert!(
                (measured - web).abs() < 1e-15,
                "the verdict reports the measure's own number"
            );
            assert!((bound - MIN_WEB).abs() < 1e-15);
            assert!(measured < bound, "{measured} must be under {bound}");
        }
        other => panic!("a 2e-5 web violates a {MIN_WEB} bound; got {other:?}"),
    }
}

// ---- Review claim 6: report-only, by construction ----

/// **A `Violated` assertion changes NO downstream outcome.** The
/// document that would detect it: the same plate with and without the
/// assertion, at a parameter value that violates it — every other
/// node's result, content key and the document's PRODUCT are identical.
#[test]
fn a_violated_assertion_changes_no_downstream_outcome() {
    let (with_assertion, measure, assertion) = plate_with_web();
    let violating = DocEdit::SetVarValue {
        var: VarName::from_static(HOLE_R).into(),
        value: FreeValue::Continuous(0.29999),
    };
    let with_assertion = push(&with_assertion, &violating);
    let without = push(
        &{
            let (doc, _, _) = plate_with_web();
            doc
        },
        &violating,
    );
    let without = push(&without, &DocEdit::DeleteNode { id: assertion });

    let a = eval(&with_assertion);
    let b = eval(&without);
    assert!(
        matches!(verdict(&a, assertion), AssertionVerdict::Violated { .. }),
        "the probe is only meaningful while the assertion is violated"
    );
    // Every node the two documents share evaluates identically, keys
    // included — the memo currency is what a gate would have to move.
    for id in [with_assertion.ids()[0], with_assertion.ids()[1], measure] {
        let (x, y) = (a.usable(id), b.usable(id));
        match (x, y) {
            (Ok(x), Ok(y)) => {
                assert_eq!(
                    x.content_key, y.content_key,
                    "node {id:?} content key moved"
                );
                assert_eq!(x.naming_key, y.naming_key, "node {id:?} naming key moved");
            }
            _ => panic!("node {id:?} did not evaluate in both documents"),
        }
    }
    // And the PRODUCT — what the document MEANS — is the same body set.
    let product = |doc: &ProfileDoc, ev: &Evaluation<f64>| {
        editor_core::product(doc, ev, Tol::witness()).map(|b| b.solids().count())
    };
    assert_eq!(
        product(&with_assertion, &a).ok(),
        product(&without, &b).ok(),
        "an assertion is report-only: the product cannot see it"
    );
}

// ---- Review claim 1: zero impact where the nodes are absent ----

/// The measurement vocabulary costs a document that does not use it
/// NOTHING: same content keys, same naming keys, same saved bytes.
#[test]
fn a_document_without_measures_is_untouched() {
    let (plain, body, holes) = plate();
    let (measured_doc, _, _) = plate_with_web();
    let (a, b) = (eval(&plain), eval(&measured_doc));
    for id in [plain.ids()[0], body, holes[0], holes[1]] {
        match (a.usable(id), b.usable(id)) {
            (Ok(x), Ok(y)) => {
                assert_eq!(x.content_key, y.content_key);
                assert_eq!(x.naming_key, y.naming_key);
            }
            other => panic!("node {id:?}: {other:?}"),
        }
    }
}

// ---- Review claim 4: closed-form honesty ----

/// `distance` between the two hole walls IS the axis separation — the
/// number the author wrote into the two circle centres.
#[test]
fn cylinder_distance_is_the_axis_separation() {
    let (doc, _, holes) = plate();
    let walls = hole_walls(&eval(&doc), holes);
    let doc =
        crate::fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, walls).0;
    let (d, dim) = measured(&eval(&doc), last(&doc));
    assert_eq!(dim, Dimension::Length);
    assert!(
        (d - 2.0 * HOLE_X).abs() < 1e-12,
        "the axes are 2*{HOLE_X} apart, got {d}"
    );
}

/// `angle` between the plate's two CAPS is exactly pi: an extruded
/// prism's caps are parallel with OPPOSED chart normals, so the angle
/// between the carriers is a straight angle.
///
/// The oracle is the authoring, not the codomain. The row this
/// replaces asserted only `0 <= a <= pi`, which every possible answer
/// satisfies — it could not have gone red for any bug in the arm.
#[test]
fn plane_angle_between_opposed_caps_is_pi() {
    let (doc, body, _) = plate();
    let ev = eval(&doc);
    let planes = faces_of_kind(&ev, body, geom::SurfaceKind::Plane);
    assert!(planes.len() >= 2, "a prism has at least two planar faces");
    // The caps are the two faces whose chart normals are +/-z; the
    // side walls are the rest. Picked by NAME (the cap role), not by
    // measuring, so the oracle stays independent of the arm.
    let caps: Vec<SitedRef> = {
        use editor_core::{CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector};
        let pick = |end| {
            let sel = Selector::of(
                NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)),
            );
            let mut found = editor_core::test_support::selected(&ev, body, &sel);
            assert_eq!(found.len(), 1, "one {end:?} cap");
            SitedRef::new(body, found.remove(0))
        };
        vec![pick(CapEnd::End), pick(CapEnd::Start)]
    };
    let doc = crate::fixture::measure_node(&doc, MeasurePrimitive::Angle { a: 0, b: 1 }, caps).0;
    let (a, dim) = measured(&eval(&doc), last(&doc));
    assert_eq!(dim, Dimension::Angle, "an angle is an Angle");
    assert!(
        (a - std::f64::consts::PI).abs() < 1e-12,
        "opposed caps subtend pi, got {a}"
    );
}

/// **MAJ-3: a plane gap is a MATERIAL separation, and its sign says
/// so.** Two disjoint slabs, 2 m of air between them: the facing pair
/// must read `+2`, never negative, whichever way round the roles go.
///
/// Before the sense fold this arm read the raw chart normal, so the
/// sign was an artifact of how each face happened to be charted:
/// half the parallel pairs over exactly this geometry read NEGATIVE —
/// C5 "interference" with 2 m of air in between.
#[test]
fn a_plane_gap_over_disjoint_slabs_is_positive_both_ways() {
    let (doc, lower, upper) = two_slabs();
    let ev = eval(&doc);
    let top_of_lower = cap(&ev, lower, editor_core::CapEnd::End);
    let bottom_of_upper = cap(&ev, upper, editor_core::CapEnd::Start);

    // Forward, then the roles swapped.
    for (o, i) in [
        (top_of_lower.clone(), bottom_of_upper.clone()),
        (bottom_of_upper, top_of_lower),
    ] {
        let doc = crate::fixture::measure_node(
            &doc,
            MeasurePrimitive::Gap { outer: 0, inner: 1 },
            vec![o, i],
        )
        .0;
        let (g, dim) = measured(&eval(&doc), last(&doc));
        assert_eq!(dim, Dimension::Length);
        assert!(
            (g - SLAB_GAP).abs() < 1e-12,
            "two slabs {SLAB_GAP} m apart have a +{SLAB_GAP} gap, got {g}"
        );
        assert!(g > 0.0, "C5: air between the faces is CLEARANCE, not {g}");
    }
}

/// The same geometry, the ALIGNED pair (both material sides facing the
/// same way): there the role swap negates, which is the other half of
/// the convention and the half that does carry information.
#[test]
fn a_plane_gap_over_an_aligned_pair_negates_under_a_role_swap() {
    let (doc, lower, upper) = two_slabs();
    let ev = eval(&doc);
    let top_of_lower = cap(&ev, lower, editor_core::CapEnd::End);
    let top_of_upper = cap(&ev, upper, editor_core::CapEnd::End);

    let read = |o: SitedRef, i: SitedRef| {
        let doc = crate::fixture::measure_node(
            &doc,
            MeasurePrimitive::Gap { outer: 0, inner: 1 },
            vec![o, i],
        )
        .0;
        measured(&eval(&doc), last(&doc)).0
    };
    let forward = read(top_of_lower.clone(), top_of_upper.clone());
    let swapped = read(top_of_upper, top_of_lower);
    assert!(
        (forward + swapped).abs() < 1e-12,
        "an aligned pair negates under a role swap: {forward} vs {swapped}"
    );
    assert!(
        forward.abs() > 1e-9,
        "the reading must be nonzero for the negation to say anything"
    );
}

/// **C5's three regimes, through the door under test** — coaxial
/// cylinders at a shared axis, with the radii driven so one document
/// walks all three signs. The two are solid rods, so their walls are
/// both convex, a nested pair: the gap is how far the inner wall stands
/// out of the outer rod's material, `r_inner − r_outer` on one axis.
///
/// The row this replaces computed `let g = bore - pin;` in the test
/// and asserted its sign: it called nothing under test and could not
/// have failed for any bug in `gap`.
#[test]
fn the_gap_sign_convention_walks_all_three_regimes_on_two_coaxial_rods() {
    // Two rods on ONE axis, so the axis offset d is 0 and the sign is
    // exactly r_inner - r_outer.
    for (outer_r, inner_r, expect) in [
        (0.51_f64, 0.50_f64, -1_i32),
        (0.50, 0.50, 0),
        (0.49, 0.50, 1),
    ] {
        let (doc, outer, inner) = coaxial_pair(outer_r, inner_r);
        let ev = eval(&doc);
        let refs = vec![hole_wall_of(&ev, outer), hole_wall_of(&ev, inner)];
        let doc =
            crate::fixture::measure_node(&doc, MeasurePrimitive::Gap { outer: 0, inner: 1 }, refs)
                .0;
        let (g, dim) = measured(&eval(&doc), last(&doc));
        assert_eq!(dim, Dimension::Length, "a gap is a signed Length");
        let want = inner_r - outer_r;
        assert!(
            (g - want).abs() < 1e-12,
            "coaxial g = r_pin - r_bore = {want}, got {g}"
        );
        let sign = if g > 1e-12 {
            1
        } else if g < -1e-12 {
            -1
        } else {
            0
        };
        assert_eq!(sign, expect, "the sign for outer {outer_r} inner {inner_r}");
    }
}

// ---- The three review MAJORs, each pinned red-capable ----

/// **MAJ-1: a non-finite measure refuses, and NO verdict is produced
/// over it.**
///
/// `13 / s` at `s = 0` is `inf`. In an extrude slot `expr::eval`'s
/// door 2 has always refused it; the measurement sublanguage restated
/// the arithmetic without that door, so the same division came back a
/// typed SUCCESS and an assertion over it reported
/// `Holds { measured: inf }` — a false PASS from the node whose whole
/// job is certifying intent.
#[test]
fn a_non_finite_measure_refuses_and_asserts_nothing() {
    let mut doc = ProfileDoc::empty(DocumentId::derive("m10-2-inf"), Tol::witness());
    doc = push(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("s"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Scalar,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Scalar),
                distribution: None,
            }),
        },
    );
    // 13 m / s, with s bound to zero.
    let over_zero = Formula::div(
        len(13.0),
        Formula::named(VarName::from_static("s"), Dimension::Scalar),
    )
    .expect("Length / Scalar");
    doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: over_zero,
                bound: len(1.0),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let assertion = last(&doc);
    let ev = eval(&doc);

    // The assertion produces NO verdict at all: its value refuses,
    // never `Holds` over infinity.
    let err = failed_kind(&ev, assertion);
    assert!(
        matches!(
            err,
            NodeErrorKind::PayloadExpr {
                source: editor_core::EvalError::NonFiniteResult,
                ..
            }
        ),
        "a division by zero must refuse, got {err:?}"
    );
}

/// The same expression in an ordinary SLOT has always refused — the
/// row that shows the measure lane was the one out of step, not the
/// door.
#[test]
fn the_same_division_in_a_slot_has_always_refused() {
    let mut doc = ProfileDoc::empty(DocumentId::derive("m10-2-inf-slot"), Tol::witness());
    doc = push(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("s"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Scalar,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Scalar),
                distribution: None,
            }),
        },
    );
    doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Circle {
                        centre: [len(0.0), len(0.0)].into(),
                        radius: len(0.2),
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
    );
    let disc = last(&doc);
    doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: disc.into(),
                distance: Formula::div(
                    len(13.0),
                    Formula::named(VarName::from_static("s"), Dimension::Scalar),
                )
                .expect("Length / Scalar"),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    );
    let extrude = last(&doc);
    let ev = eval(&doc);
    let err = failed_kind(&ev, extrude);
    assert!(
        matches!(
            err,
            NodeErrorKind::Expr {
                source: editor_core::EvalError::NonFiniteResult,
                ..
            }
        ),
        "the slot lane refuses non-finite — the slot reads the variable its \
         formula defines, whose refusal is the slot's own — got {err:?}"
    );
}

/// **MAJ-2: a measure reads the PLACED carrier.**
///
/// A box is built at the origin and a copy of it placed 100 m along
/// its own x. A vertex selected from the PLACEMENT (`at` = the
/// placement) must measure
/// against the placed geometry; reading it at the minting extrude
/// gives the authored position, and the two must differ by exactly the
/// translation. Before the fix both spellings returned the authored
/// number and said `Ok`.
#[test]
fn a_measure_at_a_placement_reads_the_placed_carrier() {
    use editor_core::{EntityKind, NamePat, Selector};
    const SHIFT: f64 = 100.0;
    let mut doc = ProfileDoc::empty(DocumentId::derive("m10-2-placed"), Tol::witness());
    doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Chain(vec![
                        ProgramStep::Start([len(0.0), len(0.0)].into()),
                        ProgramStep::LineTo(ProgramTarget::Point([len(1.0), len(0.0)].into())),
                        ProgramStep::LineTo(ProgramTarget::Point([len(1.0), len(1.0)].into())),
                        ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(1.0)].into())),
                        ProgramStep::LineTo(ProgramTarget::Start),
                    ])
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
    );
    let square_p = last(&doc);
    doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: square_p.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    );
    let solid = crate::fixture::newest(&doc);
    let (doc, placed) = fixture::slid(doc, solid, solid, [SHIFT, 0.0, 0.0]);

    let ev = eval(&doc);
    // ONE vertex, measured against itself at two different reading
    // sites: the only thing that differs is `at`, since a copy carries
    // its source's names as they are.
    let vname = {
        let mut vs = editor_core::test_support::selected(
            &ev,
            solid,
            &Selector::of(NamePat::of_kind(EntityKind::Vertex)),
        );
        vs.sort();
        assert!(!vs.is_empty(), "the box has vertices");
        vs.remove(0)
    };
    // The SAME vertex name, read at the two sites: the distance between
    // the authored carrier and the placed one is exactly the
    // translation. Nothing else in the document differs.
    let doc = crate::fixture::measure_node(
        &doc,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![
            SitedRef::new(solid, vname.clone()),
            SitedRef::new(placed, vname),
        ],
    )
    .0;
    let (d, _) = measured(&eval(&doc), last(&doc));
    assert!(
        (d - SHIFT).abs() < 1e-9,
        "the same vertex read at the extrude and at the placement is {SHIFT} m apart, got {d} \
         — a measure at the placement must see the PLACED carrier"
    );
}

// ---- Review claim 5: scalar genericity ----

/// A measured value evaluates at `Interval` and its bracket CONTAINS
/// the f64 value — the containment claim, on the measurement channel.
#[test]
fn a_measure_at_interval_contains_the_f64_value() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let (doc, _, assertion) = plate_with_web();
    let web = crate::fixture::assertion_value(&doc, assertion);
    let at_f64 = crate::fixture::reading(&doc, &eval(&doc), web).expect("the web reads");
    let ev = evaluate::<Interval>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let value = crate::fixture::reading(&doc, &ev, web).expect("the web reads at Interval");
    assert!(
        value.lo() <= at_f64 && at_f64 <= value.hi(),
        "[{}, {}] must contain {at_f64}",
        value.lo(),
        value.hi()
    );
}

// ---- Review claim 3: refusal completeness ----

/// A reference that no longer RESOLVES refuses with N5's typed
/// vocabulary — never silence, never a measurement of what is left.
///
/// Note which dangling case this is. A measure's references ARE DAG
/// edges, so deleting a referenced node strands its names like any
/// reader's, reported at the delete. The case the N5 ladder is really
/// for is this one: a well-formed name that the still-live minting
/// node's table does not carry.
#[test]
fn a_reference_that_stops_resolving_refuses_typed() {
    use editor_core::{EntityKind, RoleSeg};
    let (doc, _, holes) = plate();
    let mut walls = hole_walls(&eval(&doc), holes);
    // A FACE name at the body role: well-formed, minted by a live
    // node, and carried by no table — the `Vanished` rung.
    walls[1] = SitedRef::new(
        holes[1],
        StableName {
            kind: EntityKind::Face,
            node: holes[1],
            path: vec![RoleSeg::OutputBody],
        },
    );
    let doc =
        crate::fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, walls).0;
    let ev = eval(&doc);
    let err = failed_kind(&ev, last(&doc));
    assert!(
        matches!(err, NodeErrorKind::SelectResolve { .. }),
        "got {err:?}"
    );
}

/// A measure's references are read at their nodes, so those nodes are
/// its upstream ([`editor_core::Doc::upstream`]): the measure is
/// scheduled after them. Deleting one is accepted, as every delete is
/// (D10), and the measure then refuses at evaluation naming the node
/// it can no longer read at.
#[test]
fn deleting_a_referenced_node_leaves_the_measure_refusing() {
    let (doc, _, holes) = plate();
    let walls = hole_walls(&eval(&doc), holes);
    let doc =
        crate::fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, walls).0;
    let measure = last(&doc);
    assert!(
        doc.upstream(measure).contains(&holes[0]),
        "the measure waits for the node it reads at"
    );
    let deleted = push(&doc, &DocEdit::DeleteNode { id: holes[0] });
    let ev = eval(&deleted);
    let err = failed_kind(&ev, measure);
    assert!(
        matches!(
            err,
            NodeErrorKind::UnresolvedRead {
                slot: editor_core::OperandSlot::Measured(_, 0),
                ..
            }
        ),
        "got {err:?}"
    );
}

/// A reference to a WHOLE BODY is no `distance` reference: the
/// primitive reads a face, an edge or a vertex, and the insert refuses
/// by the seat's kind (FORK-VTX) rather than evaluation guessing an arm.
#[test]
fn a_whole_body_is_no_distance_reference() {
    use editor_core::{EntityKind, NamePat, Selector};
    let (doc, body, _) = plate();
    let ev = eval(&doc);
    let whole: Vec<SitedRef> = editor_core::test_support::selected(
        &ev,
        body,
        &Selector::of(NamePat::of_kind(EntityKind::Body)),
    )
    .into_iter()
    .map(|name| SitedRef::new(body, name))
    .collect();
    assert_eq!(whole.len(), 1, "one output body");
    let refused = editor_core::measure(
        &doc,
        &[MeasurePrimitive::Distance {
            a: whole[0].clone(),
            b: whole[0].clone(),
        }],
        Tol::witness(),
    );
    assert!(
        matches!(
            refused,
            Err(editor_core::EditError::SlotVarKind {
                found: editor_core::VarKind::Body,
                ..
            })
        ),
        "{:?}",
        refused.map(|_| ())
    );
}

/// **A diameter is twice the drawn radius**, off a hole's wall, each of its
/// rims and each half of either, and follows an edit of the radius; a flat
/// face or a straight edge has none and says so, and a body is refused at
/// the door.
#[test]
fn a_diameter_is_read_off_a_round_face_or_a_circular_edge() {
    use editor_core::{
        CurveKindSet, EntityKind, GeomPred, MeasureVerb, NamePat, Selector, select_where,
    };
    let (doc, body, holes) = plate();
    let ev = eval(&doc);
    let edges = |node, kind| {
        let found = select_where(
            &ev,
            node,
            &Selector::of(NamePat::of_kind(EntityKind::Edge)),
            &[GeomPred::CurveKind(CurveKindSet::just(kind))],
            &no_params(),
            Tol::witness(),
        )
        .expect("the curve-kind atom is exact and never refuses");
        found.into_iter().map(move |name| SitedRef::new(node, name))
    };
    let of = |doc: &ProfileDoc, at: SitedRef| {
        crate::fixture::measure_node(doc, MeasurePrimitive::Diameter { of: 0 }, vec![at])
    };

    let mut round = faces_of_kind(&ev, holes[0], geom::SurfaceKind::Cylinder);
    let walls = round.len();
    round.extend(edges(holes[0], geom::CurveKind::Circle));
    assert!(round.len() >= walls + 2, "a rim at each end");
    let mut all = doc.clone();
    let mut measures = Vec::new();
    for at in round {
        let (next, measure) = of(&all, at);
        all = next;
        measures.push(measure);
    }
    let wider = push(
        &all,
        &DocEdit::SetVarValue {
            var: VarName::from_static(HOLE_R).into(),
            value: FreeValue::Continuous(0.25),
        },
    );
    for (doc, want) in [(&all, 0.4), (&wider, 0.5)] {
        let ev = eval(doc);
        for &measure in &measures {
            assert_eq!(measured(&ev, measure), (want, Dimension::Length));
        }
    }

    let flat = faces_of_kind(&ev, body, geom::SurfaceKind::Plane).remove(0);
    let straight = edges(body, geom::CurveKind::Line)
        .next()
        .expect("a plate has straight edges");
    for (at, said) in [
        (flat, "a plane face has no diameter"),
        (straight, "a line edge has no diameter"),
    ] {
        let (doc, measure) = of(&doc, at);
        let ev = eval(&doc);
        let err = failed_kind(&ev, measure);
        assert!(
            matches!(err, NodeErrorKind::MeasureUnsupported(_)),
            "{err:?}"
        );
        let sentence = err.to_string();
        assert!(sentence.contains(said), "{sentence}");
        assert!(sentence.contains("circular edge"), "{sentence}");
    }
    assert_eq!(MeasureVerb::Diameter.admitted(), "a face or an edge");
    let refused = editor_core::measure(
        &doc,
        &[MeasurePrimitive::Diameter {
            of: editor_core::Operand::from(body),
        }],
        Tol::witness(),
    );
    assert!(matches!(
        refused,
        Err(editor_core::EditError::SlotVarKind {
            found: editor_core::VarKind::Body,
            ..
        })
    ));
}

/// **Of the curved faces only a cylinder's and a sphere's have a
/// diameter**: a ball's is twice its drawn radius, and a cone, a ring, an
/// ellipse's wall and its rims each refuse, saying what they are.
#[test]
fn a_ball_has_a_diameter_and_a_cone_a_ring_and_an_ellipse_have_none() {
    use editor_core::{EntityKind, Operand, TubeWindow, all_edges, all_faces};
    use fixture::{len2, scl};
    let turned = |steps: Vec<ProgramStep<Formula>>| {
        let doc = ProfileDoc::empty(DocumentId::derive("m10-2-round"), Tol::witness());
        let half = ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        };
        let (doc, half) = mint(&doc, Node::Profile(half));
        let turn = ang(core::f64::consts::TAU);
        mint(
            &doc,
            fixture::revolve_about(half, (0.0, 0.0), fixture::along_y(), turn),
        )
    };
    let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()));
    let half_disc = vec![
        ProgramStep::Start(len2([0.0, -0.3]).into()),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point(len2([0.0, 0.3]).into()),
            b: scl(1.0),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let slant = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        to(1.0, 0.0),
        to(0.0, 1.0),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let empty = ProfileDoc::empty(DocumentId::derive("m10-2-round"), Tol::witness());
    let donut = Node::Tube {
        major_radius: len(2.0),
        window: TubeWindow::Full,
        minor_radius: len(0.5),
    };
    // A round bar cut aslant: the cut's rim is an ellipse.
    let circle = ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: len2([0.0, 0.0]).into(),
                radius: len(0.25),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    };
    let (outline, drawn) = mint(&empty, Node::Profile(circle));
    let (bar, whole) = mint(
        &outline,
        Node::Extrude {
            profile: drawn.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let tool = fixture::plane_on_frame(&bar, whole, [0.0, 0.0, 0.5], [0.6, 0.0, 0.8]);
    let aslant = Node::Split {
        target: whole.into(),
        tool,
    };
    let no = |of: &str| Err(format!("{of} has no diameter"));
    use EntityKind::{Edge, Face};
    for ((doc, node), kind, want) in [
        (turned(half_disc), Face, vec![Ok(0.6)]),
        (
            turned(slant),
            Face,
            vec![no("a cone face"), no("a plane face")],
        ),
        (mint(&empty, donut), Face, vec![no("a torus face")]),
        (
            mint(&bar, aslant),
            Edge,
            vec![Ok(0.5), no("a line edge"), no("an elliptical edge")],
        ),
    ] {
        let body = Operand::output(node, 0);
        let read = doc.output(node, 0).expect("a body");
        let ev = eval(&doc);
        let names = match kind {
            Face => all_faces(&ev, read),
            _ => all_edges(&ev, read),
        };
        let failed = crate::fixture::own_failure(&ev, node).map(|e| e.kind.to_string());
        assert!(!names.is_empty(), "no cells for {want:?}: {failed:?}");
        let mut got = Vec::new();
        for name in names {
            let of = Operand::select(body.clone(), vec![name]);
            let (doc, measure) = mint(
                &doc,
                Node::Measure {
                    primitive: MeasurePrimitive::Diameter { of },
                },
            );
            let ev = eval(&doc);
            let read = match crate::fixture::own_failure(&ev, measure) {
                Some(e) => {
                    let said = e.kind.to_string();
                    let (what, recourse) = said.split_once(". ").expect("two sentences");
                    assert!(recourse.contains("a cylinder or a sphere"), "{said}");
                    Err(what.to_owned())
                }
                None => Ok(measured(&ev, measure).0),
            };
            if !got.contains(&read) {
                got.push(read);
            }
        }
        for read in &got {
            assert!(want.contains(read), "{read:?} for {want:?}");
        }
        assert_eq!(got.len(), want.len(), "{got:?}");
    }
}

/// A measure with an unsupported MIXED pair: a plane face against a
/// cylinder face has no v1 closed form.
#[test]
fn a_mixed_carrier_pair_refuses() {
    let (doc, body, holes) = plate();
    let ev = eval(&doc);
    // The plate's own faces are all planar; the cylinder comes from a
    // hole tool, so the pair also crosses two nodes.
    let refs = vec![
        faces_of_kind(&ev, body, geom::SurfaceKind::Plane).remove(0),
        faces_of_kind(&ev, holes[0], geom::SurfaceKind::Cylinder).remove(0),
    ];
    let doc = crate::fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, refs).0;
    let ev = eval(&doc);
    let err = failed_kind(&ev, last(&doc));
    assert!(
        matches!(err, NodeErrorKind::MeasureUnsupported(_)),
        "got {err:?}"
    );
}

/// An assertion over a FAILED measure is poisoned itself (F2), not
/// `Unevaluated`: the DAG edge is what composes, and a verdict about a
/// measurement that did not happen would be a verdict about nothing.
#[test]
fn an_assertion_over_a_failed_measure_is_poisoned() {
    let (doc, body, holes) = plate();
    let ev = eval(&doc);
    // A plane against a cylinder has no closed form, so the measure
    // fails and the assertion must produce no verdict.
    let refs = vec![
        faces_of_kind(&ev, body, geom::SurfaceKind::Plane).remove(0),
        faces_of_kind(&ev, holes[0], geom::SurfaceKind::Cylinder).remove(0),
    ];
    let (doc, measure) =
        crate::fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, refs);
    let doc = push(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Assertion(editor_core::Claim::Value {
                value: crate::fixture::value_of(&doc, measure),
                bound: len(0.1),
                relation: AssertionRelation::AtLeast,
            })),
            fresh: Vec::new(),
        },
    );
    let assertion = last(&doc);
    let ev = eval(&doc);
    assert!(
        matches!(
            ev.usable(measure),
            Err(editor_core::NodeStanding::Failed { .. })
        ),
        "the measure must fail for this probe to mean anything"
    );
    assert!(
        matches!(
            ev.usable(assertion),
            Err(editor_core::NodeStanding::Poisoned { .. })
        ),
        "the assertion must be poisoned, got {:?}",
        ev.stand(assertion)
    );
}

// ---- The slot vocabulary is untouched ----

/// A measure carries no SLOT, and an assertion over a value one, its
/// bound: the value is payload, which no slot id addresses.
/// Pinned so a later unit does not quietly grow one.
#[test]
fn a_measure_carries_no_slot_and_an_assertion_its_bound() {
    let (doc, measure, assertion) = plate_with_web();
    for (id, slots) in [(measure, vec![]), (assertion, vec![SlotId::Bound])] {
        let node = doc.node(id).expect("live");
        assert_eq!(node.own_slots(), slots, "node {id:?}");
        assert!(node.expr(SlotId::Distance).is_none());
    }
}

/// The lune: the lip between the internally tangent circles (0,1) r 1
/// and (0,2) r 2, `ProgramStep::Cusp` at the kiss — a crescent whose
/// extrude sweeps one strut at material wedge 0.
fn cusp_lune() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(4.0)].into()),
        ProgramStep::Angle(ang(-std::f64::consts::FRAC_PI_2)),
        ProgramStep::Line(len(2.0)),
        ProgramStep::Turn(ang(std::f64::consts::FRAC_PI_2)),
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point([len(0.0), len(0.0)].into()),
        }),
        ProgramStep::Cusp,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Start,
        }),
    ])
}

/// A document holding one extrude of [`cusp_lune`], unit height, on the
/// its own xy plane — the extrude's id beside it.
fn cusp_extrude_doc(id: &str) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive(id), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![cusp_lune().into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    )
}

/// The product of `doc` with `node` placed in the world, which must
/// gather: `node` evaluated, and the aggregate passed the at-rest gate.
/// Returns the gathered body.
fn gathers(doc: &ProfileDoc, node: RecipeNodeId) -> topo::Body<f64> {
    gathers_placing(doc, node, &[node])
}

/// [`gathers`] with `bodies` placed in the world in place of `node`.
fn gathers_placing(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    bodies: &[RecipeNodeId],
) -> topo::Body<f64> {
    let doc = &fixture::place_all(doc.clone(), bodies);
    let ev = eval(doc);
    assert!(
        ev.stand(node).is_ok(),
        "{node:?} evaluates: {:?}",
        ev.stand(node)
    );
    editor_core::product(doc, &ev, Tol::witness())
        .unwrap_or_else(|e| panic!("the product gathers: {e:?}"))
        .into_body()
}

/// The edges tier 3's check 4 marks `Tangent` in `body` — a
/// jet-determinate tangency it JUDGED, rather than exempted — split by
/// whether both endpoints satisfy `at`, the caller's geometric
/// description of where the profile's cusp joint swept to. A `Tangent`
/// mark alone does not say "cusp" (a π seam is marked the same); the
/// location does, because the fixtures' only tangent joint is the
/// `.cusp()` one. Returns `(at the cusp, elsewhere)`.
fn tangent_marks(body: &topo::Body<f64>, at: impl Fn(&Point3<f64>) -> bool) -> (usize, usize) {
    let marks = topo::contact_marks(body, Tol::witness()).expect("a gathered body is valid");
    let point = |v| {
        *body
            .get_point(body.get_vertex(v).expect("live vertex").point)
            .expect("live point")
    };
    let (mut on, mut off) = (0, 0);
    for (edge, mark) in &marks {
        if *mark != topo::ContactMark::Tangent {
            continue;
        }
        let (v0, v1) = body.edge_vertices(edge).expect("live edge");
        let ends = [point(v0), point(v1)];
        if ends.iter().all(&at) {
            on += 1;
        } else {
            off += 1;
        }
    }
    (on, off)
}

/// On the lune's kiss line `x = y = 0` — where its cusp strut stands.
fn on_the_kiss(p: &Point3<f64>) -> bool {
    p.x.abs() < 1e-9 && p.y.abs() < 1e-9
}

/// A document whose one placement is of an extrude of a `.cusp()` lune
/// evaluates and GATHERS: the strut the cusp joint swept is a
/// jet-determinate tangency, legal at rest with nothing carried beside
/// the body (D1's second-order arm, ratified on PR 3317). The red-first
/// row of
/// `work/gather/product-gate-refuses-a-declared-cusp-sweep-the-verb-now-declares.md`,
/// which refused the product's at-rest gate (`UndeclaredCusp`) before.
#[test]
fn a_cusp_extrude_document_gathers_at_the_product_gate() {
    let (doc, ex) = cusp_extrude_doc("cusp-extrude-lune");
    let body = gathers(&doc, ex);
    assert_eq!(body.solids().count(), 1);
    assert_eq!(
        tangent_marks(&body, on_the_kiss),
        (1, 0),
        "the cusp strut, judged legal"
    );
}

/// A `.cusp()` crescent REVOLVED gathers: a sphere zone and a cone
/// meeting at a cusp rim, the revolve's form of the same legal wedge.
#[test]
fn a_cusp_revolve_document_gathers_at_the_product_gate() {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let crescent = LoopProgram::Chain(vec![
        ProgramStep::Start([len(1.0), len(0.0)].into()),
        ProgramStep::Angle(ang(std::f64::consts::FRAC_PI_2)),
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point([len(h), len(h)].into()),
        }),
        ProgramStep::Cusp,
        ProgramStep::Line(len(1.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("cusp-revolve-crescent"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![crescent.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, rev) = mint(
        &doc,
        fixture::revolve_about(profile, (0.0, 0.0), crate::fixture::along_y(), ang(1.0)),
    );
    let body = gathers(&doc, rev);
    // The cusp joint (h, h) revolves about the sketch's y axis to the
    // circle of radius h at height h.
    let on_the_rim = |p: &Point3<f64>| (p.y - h).abs() < 1e-9 && (p.x.hypot(p.z) - h).abs() < 1e-9;
    assert_eq!(
        tangent_marks(&body, on_the_rim),
        (1, 0),
        "the cusp rim, judged legal"
    );
}

/// A `.cusp()` lune LOFTED between two sections gathers, and its seam is
/// judged a cusp. Loft walls are NURBS. Until PR 9514 tier 3 read a
/// spline face's wedge only at its stations, and a tangency beside a
/// spline face was not carried across the spans between them, so the seam
/// earned no mark and no class and the row pinned that (its name is from
/// then). Since PR 9514 one reader decides an edge's contact class over
/// the whole edge (C7): the seam is marked `SmoothUnderdetermined` and
/// classed a cusp end, as sweep's
/// `a_swept_cusp_is_legal_at_rest::a_cusp_loft_passes_with_its_nurbs_seam_unjudged`
/// reads the same seam.
#[test]
fn a_cusp_loft_document_gathers_with_its_nurbs_seam_unjudged() {
    let mut doc = ProfileDoc::empty(DocumentId::derive("cusp-loft-lune"), Tol::witness());
    let mut profiles = Vec::new();
    for _ in [0.0, 1.0] {
        let (d, p) = mint(
            &doc,
            Node::Profile(ProfileProgram {
                loops: vec![cusp_lune().into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        doc = d;
        profiles.push(p);
    }
    let (doc, loft) = mint(
        &doc,
        Node::Loft {
            first: profiles[0].into(),
            then: vec![editor_core::LoftSection {
                id: None,
                profile: profiles[1].into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(1.0),
                }],
            }],
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(1),
            first_id: None,
        },
    );
    let body = gathers(&doc, loft);
    assert_eq!(
        tangent_marks(&body, on_the_kiss),
        (0, 0),
        "no loft seam is marked tangent"
    );
    let marks = topo::contact_marks(&body, Tol::witness()).expect("a gathered body is valid");
    let rest = topo::geometric(&body, Tol::witness()).expect("a gathered body is valid");
    let point = |v| {
        *body
            .get_point(body.get_vertex(v).expect("live vertex").point)
            .expect("live point")
    };
    let seams: Vec<_> = body
        .edges()
        .map(|(edge, _)| edge)
        .filter(|&edge| {
            let (v0, v1) = body.edge_vertices(edge).expect("live edge");
            on_the_kiss(&point(v0)) && on_the_kiss(&point(v1))
        })
        .collect();
    assert_eq!(seams.len(), 1, "the cusp strut is one seam: {seams:?}");
    assert_eq!(
        marks.get(seams[0]),
        Some(&topo::ContactMark::SmoothUnderdetermined),
        "the cusp seam is marked a smooth, underdetermined contact"
    );
    assert_eq!(
        format!("{:?}", rest.facts().class(seams[0])),
        "Some(End(Cusp))",
        "the cusp seam is classed a cusp end"
    );
}

/// A boolean that leaves the cusp strut untouched: a box notch cut out
/// of the lune's flat wall and top cap, clear of the kiss. The strut
/// passes through the op unchanged and the result gathers.
#[test]
fn a_cusp_extrude_notched_clear_of_its_strut_gathers() {
    let (doc, ex) = cusp_extrude_doc("cusp-extrude-notched");
    let (doc, tool_profile) = mint(
        &doc,
        Node::Profile(fixture::desc(vec![fixture::square(0.0, 3.0, 0.2)])),
    );
    let (doc, tool) = mint(
        &doc,
        Node::Extrude {
            profile: tool_profile.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    // The tool stands half way up the lune's own z.
    let (doc, tool) = fixture::slid(doc, ex, tool, [0.0, 0.0, 0.5]);
    let (doc, cut) = mint(
        &doc,
        Node::Subtract {
            from: ex.into(),
            tool: tool.into(),
        },
    );
    let body = gathers(&doc, cut);
    assert_eq!(
        tangent_marks(&body, on_the_kiss),
        (1, 0),
        "the untouched cusp strut"
    );
}

/// A FAMILY of the cusp extrude gathers: three members, each placed and
/// each carrying its own legal strut.
#[test]
fn a_family_of_a_cusp_extrude_gathers() {
    let (doc, ex) = cusp_extrude_doc("cusp-extrude-pattern");
    let (doc, _, pattern) = fixture::linear(doc, ex, [1.0, 0.0, 0.0], 5.0, 3);
    let mut doc = doc;
    let mut copies = Vec::new();
    for k in 0..3 {
        let (d, copy) = fixture::member(doc, pattern, k);
        doc = d;
        copies.push(copy);
    }
    let body = gathers_placing(&doc, pattern, &copies);
    assert_eq!(body.solids().count(), 3);
    // Member k's kiss line is x = 5k, y = 0.
    let on_a_copys_kiss = |p: &Point3<f64>| {
        p.y.abs() < 1e-9 && [0.0, 5.0, 10.0].iter().any(|x| (p.x - x).abs() < 1e-9)
    };
    assert_eq!(
        tangent_marks(&body, on_a_copys_kiss),
        (3, 0),
        "one legal strut per member"
    );
}

/// A SPLIT of the cusp extrude at mid-height, its upper half placed by
/// port: the half keeps a (shorter) cusp strut, and gathers.
#[test]
fn a_split_half_of_a_cusp_extrude_gathers() {
    let (doc, ex) = cusp_extrude_doc("cusp-extrude-split");
    let tool = fixture::plane_on(&doc, ex, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, split) = mint(
        &doc,
        Node::Split {
            target: ex.into(),
            tool,
        },
    );
    let (doc, _) = fixture::insert_pinned(
        doc,
        crate::fixture::stood(editor_core::BodyRead::plain(editor_core::Operand::output(
            split,
            SplitHalf::Above.port(),
        ))),
        &EvalOptions::default(),
    );
    let ev = eval(&doc);
    assert!(
        ev.usable(split).is_ok(),
        "the split evaluates: {:?}",
        ev.stand(split)
    );
    let body = editor_core::product(&doc, &ev, Tol::witness())
        .unwrap_or_else(|e| panic!("the product gathers: {e:?}"));
    assert_eq!(body.solids().count(), 1);
    assert_eq!(
        tangent_marks(&body, on_the_kiss),
        (1, 0),
        "the upper half's cusp strut"
    );
}
