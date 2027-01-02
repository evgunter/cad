//! **The assertion tool** (`SessionOp::AddAssertion`): one op authors
//! a clearance, a `Gap` or a `Distance` claim between two seats, in the
//! kernel's own node vocabulary, as one action and one undo.
//!
//! The scene is two 20 × 20 × 10 mm blocks side by side along `x`,
//! touching: the left block's wall at `x = 20 mm` rests on the right
//! block's, an at-rest coincidence the lint reports until an assertion
//! says it ([`assertions.quiet`]).

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use pncad::document::{
    AssertionRelation, CheckEvidence, CheckId, Claim, ClearanceBounds, Dimension, Doc, Formula,
    Node, Operand, PairMeasure, ProfileProgram, RecipeNodeId,
};
use pncad::geom_core::Tol;
use viewer::session::{AssertedClaim, AssertedSeat, DocSession, FaceSelection, Refusal, SessionOp};
use viewer::test_support::{CLEARANCE_SIDE as SIDE, inserted, len, placed, rectangle};

/// **Two blocks touching along `x`**, each placed into the world once:
/// the session, landed, and each block's world copy.
fn touching(tol: Tol) -> (DocSession, [RecipeNodeId; 2]) {
    let mut doc = Doc::<ProfileProgram>::empty_derived("two-blocks-touching", tol);
    let mut copies = [RecipeNodeId::WORLD; 2];
    for (i, x) in [0.0, SIDE].into_iter().enumerate() {
        let (with, profile) = inserted(&doc, rectangle([x, 0.0], SIDE, SIDE), tol);
        let (with, block) = inserted(
            &with,
            Node::Extrude {
                profile: profile.into(),
                distance: len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (with, copy) = placed(&with, block, tol);
        doc = with;
        copies[i] = copy;
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    (session, copies)
}

/// The wall of the block `copy` draws that lies in `x = SIDE`, as a pick
/// in the picture takes it.
fn wall(session: &DocSession, copy: RecipeNodeId) -> FaceSelection {
    wall_at(session, copy, SIDE)
}

/// The wall of the block `copy` draws that lies in `x = at`.
fn wall_at(session: &DocSession, copy: RecipeNodeId, at: f64) -> FaceSelection {
    let (_, eval) = session.landed_pair().expect("the scene landed");
    let lateral = pncad::select::Selector::of(
        pncad::select::NamePat::of_kind(pncad::select::EntityKind::Face)
            .seg(pncad::select::SegPat::tag(pncad::select::SegTag::Lateral)),
    );
    editor_core::test_support::selected(eval, copy, &lateral)
        .into_iter()
        .find(|name| {
            pncad::select::face_frame(eval, copy, name)
                .is_ok_and(|pose| (pose.origin.x - at).abs() < 1e-9 && pose.axis.x.abs() > 0.5)
        })
        .map(|name| FaceSelection {
            name,
            node: copy,
            body: 0,
        })
        .unwrap_or_else(|| panic!("the block has a wall at x = {at}"))
}

/// The two walls' seats, the left block's first.
fn walls(session: &DocSession, copies: [RecipeNodeId; 2]) -> [AssertedSeat; 2] {
    copies.map(|copy| AssertedSeat::Face(wall(session, copy)))
}

/// `value relation 0` over `measure`.
fn valued(
    measure: impl Into<viewer::combine::SeatMeasure>,
    relation: AssertionRelation,
) -> AssertedClaim {
    AssertedClaim::Value {
        measure: measure.into(),
        relation,
        bound: len(0.0),
    }
}

/// The landed report's coincidence findings of two faces resting
/// opposed — the walls' contact, and nothing else in the scene.
fn contacts(session: &DocSession) -> Vec<pncad::document::CheckFinding> {
    let report = session.checks().expect("the registry ran");
    assert!(
        report.pending.is_empty(),
        "the inline door settled: {report}"
    );
    report
        .findings
        .iter()
        .filter(|f| {
            f.check == CheckId::UnprovenCoincidence
                && matches!(
                    &f.evidence,
                    CheckEvidence::UnprovenCoincidence { row, .. }
                        if row.relation == pncad::topo::Relation::SameOpposite
                )
        })
        .cloned()
        .collect()
}

/// The one contact finding.
fn contact(session: &DocSession) -> pncad::document::CheckFinding {
    let [found] = contacts(session)
        .try_into()
        .unwrap_or_else(|found: Vec<_>| panic!("one contact, the walls': {found:?}"));
    found
}

/// Perform `op`, answering the node it made.
fn add(session: &mut DocSession, op: SessionOp) -> RecipeNodeId {
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let made = outcome.made.expect("an assertion is a node");
    session.pump();
    made
}

/// **Through the tool, a `Gap = 0` between the two touching walls
/// quiets their contact, naming the assertion; a clearance between the
/// same picks does not.** The `Gap` is the measure and the assertion
/// over its output, which is what `[assertions.quiet]` reads; a
/// clearance claim is no value, so no row is quiet under it, whatever
/// its bound. The tool writes the relation it is handed; a `Gap ≥ 0`, a
/// `Gap ≤ 0` and a `Distance = 0` between the walls leave the contact
/// loud.
///
/// The same `Gap`, its seats the references the contact's finding
/// carries ([`AssertedSeat::Minted`]) rather than picks, quiets it too.
///
/// Red if the tool writes a `Gap` claim in any other vocabulary than
/// the one the quieting rule reads, writes another relation than the
/// one chosen, the clearance arm writes a value, or a minted seat is
/// written as anything but the reference the kernel minted.
#[test]
fn a_gap_of_zero_between_touching_walls_quiets_their_contact_and_a_clearance_does_not() {
    use AssertionRelation as R;
    use viewer::combine::{AssertionMeasure, AssertionTool};
    let tol = Tol::witness();
    let (mut session, copies) = touching(tol);
    assert!(
        contact(&session).quiet.is_none(),
        "the premise: nothing asserted, the contact is loud"
    );
    let mut tool = AssertionTool::new();
    for copy in copies {
        let face = wall(&session, copy);
        tool.seat_face(session.committed_doc(), face);
    }
    let tool_op = |measure: AssertionMeasure, relation: AssertionRelation| {
        tool.op(measure.claim(relation, len(0.0)))
            .expect("both seats are held")
    };

    let clearance = add(&mut session, tool_op(AssertionMeasure::Clearance, R::Equal));
    assert!(
        matches!(
            session.committed_doc().node(clearance),
            Some(Node::Assertion(Claim::Clearance { .. }))
        ),
        "the clearance arm writes a clearance claim"
    );
    assert_eq!(
        contact(&session).quiet,
        None,
        "a clearance claim quiets no coincidence"
    );

    for bound in [R::AtLeast, R::AtMost] {
        let outcome = session.perform(tool_op(AssertionMeasure::Gap, bound));
        assert!(
            outcome.refusal.is_none(),
            "{bound:?}: {:?}",
            outcome.refusal
        );
        let made = outcome.made.expect("an assertion is a node");
        assert!(
            matches!(
                session.committed_doc().node(made),
                Some(Node::Assertion(Claim::Value { relation, .. }))
                    if *relation == bound
            ),
            "{bound:?}: the relation chosen"
        );
        session.pump();
        assert_eq!(contact(&session).quiet, None, "{bound:?} 0 quiets nothing");
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    }
    let distance = session.perform(tool_op(AssertionMeasure::Distance, R::Equal));
    assert!(distance.refusal.is_none(), "{:?}", distance.refusal);
    session.pump();
    assert_eq!(
        contact(&session).quiet,
        None,
        "a Distance = 0 between two faces says no rest of them"
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    let gap = add(&mut session, tool_op(AssertionMeasure::Gap, R::Equal));
    assert_eq!(
        contact(&session).quiet,
        Some(gap),
        "the Gap = 0 quiets the contact, named"
    );

    // Filled from the finding rather than the tool: each seat the
    // reference the kernel minted for the contact.
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    session.pump();
    assert_eq!(contact(&session).quiet, None, "undone, the contact is loud");
    let [a, b] = minted(&session);
    let read = add(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Minted(a),
            b: AssertedSeat::Minted(b),
            claim: valued(PairMeasure::Gap, AssertionRelation::Equal),
        },
    );
    assert_eq!(
        contact(&session).quiet,
        Some(read),
        "the Gap = 0 over the finding's own references quiets it too"
    );
}

/// The two references the loud contact's finding carries for the `Gap`
/// that would quiet it, outer then inner.
fn minted(session: &DocSession) -> [pncad::document::QuietingRef; 2] {
    let CheckEvidence::UnprovenCoincidence {
        quieting: Some(quieting),
        ..
    } = contact(session).evidence
    else {
        panic!("the walls' contact carries the assertion that quiets it")
    };
    assert_eq!(
        quieting.measure(),
        pncad::document::MeasureVerb::Gap,
        "a rest is a Gap"
    );
    let [outer, inner] = quieting.references()[..] else {
        panic!("a Gap is between two references")
    };
    [outer.clone(), inner.clone()]
}

/// **A value claim is the kernel's measure and assertion pair**, bit
/// for bit: for `Gap` and `Distance` under `=`, `≥` and `≤` at a 3 mm
/// bound, the op over two minted seats writes the document the kernel's
/// `measure` door and an assertion over its output write — the pair the
/// Python binding writes. Over two picks, the measure's first reference
/// is the first seat's face.
///
/// Red if the op writes another measure, relation or bound, swaps the
/// seats, or reads the output at another dimension.
#[test]
fn a_value_claim_is_the_kernels_measure_and_assertion_pair_in_seat_order() {
    let tol = Tol::witness();
    let (mut session, copies) = touching(tol);
    let [ra, rb] = minted(&session);
    let doc = session.committed_doc().clone();
    let (a, b) = (ra.operand(&doc), rb.operand(&doc));
    for measure in [PairMeasure::Gap, PairMeasure::Distance] {
        for relation in [
            AssertionRelation::Equal,
            AssertionRelation::AtLeast,
            AssertionRelation::AtMost,
        ] {
            let why = format!("{measure:?} {relation:?}");
            let before = session.committed_doc().clone();
            let outcome = session.perform(SessionOp::AddAssertion {
                a: AssertedSeat::Minted(ra.clone()),
                b: AssertedSeat::Minted(rb.clone()),
                claim: AssertedClaim::Value {
                    measure: measure.into(),
                    relation,
                    bound: len(0.003),
                },
            });
            assert!(outcome.refusal.is_none(), "{why}: {:?}", outcome.refusal);
            let measured = pncad::document::measure(
                &before,
                &[match measure {
                    PairMeasure::Gap => pncad::document::MeasurePrimitive::Gap {
                        outer: a.clone(),
                        inner: b.clone(),
                    },
                    _ => pncad::document::MeasurePrimitive::Distance {
                        a: a.clone(),
                        b: b.clone(),
                    },
                }],
                tol,
            )
            .unwrap_or_else(|e| panic!("{why}: the kernel measures: {e}"));
            let [output] = measured.measured.outputs[..] else {
                panic!("{why}: one output");
            };
            let (kernel, _) = inserted(
                &measured.doc,
                Node::Assertion(Claim::Value {
                    value: Formula::var(output, Dimension::Length),
                    bound: len(0.003),
                    relation,
                }),
                tol,
            );
            assert!(
                session.committed_doc().bit_eq(&kernel),
                "{why}: the kernel's pair"
            );
            let undone = session.perform(SessionOp::Undo);
            assert!(undone.refusal.is_none(), "{why}: {:?}", undone.refusal);
        }
    }

    let [first, second] = walls(&session, copies);
    let outcome = session.perform(SessionOp::AddAssertion {
        a: first,
        b: second,
        claim: valued(PairMeasure::Gap, AssertionRelation::Equal),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let doc = session.committed_doc();
    let Some(Node::Assertion(Claim::Value { value, .. })) =
        outcome.made.and_then(|made| doc.node(made))
    else {
        panic!("a value claim");
    };
    let Some(Node::Measure {
        primitive: pncad::document::MeasurePrimitive::Gap { outer, .. },
    }) = doc
        .var(*value)
        .and_then(|var| var.def().output())
        .and_then(|(measure, _)| doc.node(measure))
    else {
        panic!("a Gap's output");
    };
    assert_eq!(
        doc.selection(*outer).map(|s| s.names.clone()),
        Some(vec![wall(&session, copies[0]).name]),
        "the Gap's outer is the first seat's face"
    );
}

/// **Every claim, undone, leaves no trace**: a clearance, a `Gap` and a
/// `Distance`, each one action, and its undo the document it started
/// from, bit for bit — the measure a value claim writes goes with it;
/// its redo is the document it made.
///
/// Red if a value claim's measure and assertion are two actions, or the
/// undo leaves the measure behind.
#[test]
fn every_claim_undone_leaves_no_trace() {
    let tol = Tol::witness();
    let (mut session, copies) = touching(tol);
    let [a, b] = walls(&session, copies);
    for (claim, nodes) in [
        (
            AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.0))),
            1,
        ),
        (valued(PairMeasure::Gap, AssertionRelation::Equal), 2),
        (valued(PairMeasure::Distance, AssertionRelation::AtLeast), 2),
    ] {
        let before = session.committed_doc().clone();
        let outcome = session.perform(SessionOp::AddAssertion {
            a: a.clone(),
            b: b.clone(),
            claim: claim.clone(),
        });
        assert!(
            outcome.refusal.is_none(),
            "{claim:?}: {:?}",
            outcome.refusal
        );
        assert_eq!(
            session.committed_doc().ids().len(),
            before.ids().len() + nodes,
            "{claim:?}: its nodes"
        );
        let after = session.committed_doc().clone();
        session.pump();
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{claim:?}: {:?}", undone.refusal);
        assert!(
            session.committed_doc().bit_eq(&before),
            "{claim:?}: the undo is the document before"
        );
        let redone = session.perform(SessionOp::Redo);
        assert!(redone.refusal.is_none(), "{claim:?}: {:?}", redone.refusal);
        assert!(
            session.committed_doc().bit_eq(&after),
            "{claim:?}: the redo is the document after"
        );
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{claim:?}: {:?}", undone.refusal);
    }
}

/// **A seat the measure cannot read is refused in the kernel's words**:
/// a `Gap` or a `Distance` over a body reads no face, an edge or a
/// vertex, so the insert door refuses it, and the op says the door's
/// own refusal — the one the kernel's measure door answers the same
/// primitive with — leaving the document as it was. A clearance over
/// the same seats is written.
///
/// Red if the op checks the seat itself, or drops the door's refusal.
#[test]
fn a_seat_the_measure_cannot_read_is_refused_in_the_kernels_words() {
    use pncad::document::MeasurePrimitive as M;
    let tol = Tol::witness();
    let (mut session, copies) = touching(tol);
    let face = wall(&session, copies[1]);
    let before = session.committed_doc().clone();
    let body = Operand::Node(copies[0]);
    let picked = Operand::select(face.node, vec![face.name.clone()]);
    for (measure, primitive) in [
        (
            PairMeasure::Gap,
            M::Gap {
                outer: body.clone(),
                inner: picked.clone(),
            },
        ),
        (
            PairMeasure::Distance,
            M::Distance {
                a: body.clone(),
                b: picked.clone(),
            },
        ),
    ] {
        let outcome = session.perform(SessionOp::AddAssertion {
            a: AssertedSeat::Body(copies[0].into()),
            b: AssertedSeat::Face(face.clone()),
            claim: valued(measure, AssertionRelation::Equal),
        });
        let Some(Refusal::Edit(said)) = &outcome.refusal else {
            panic!(
                "{measure:?}: the insert door refuses: {:?}",
                outcome.refusal
            );
        };
        let Err(kernel) = pncad::document::measure(&before, &[primitive], tol) else {
            panic!("{measure:?}: the kernel's door refuses the same primitive");
        };
        assert_eq!(
            said.to_string(),
            kernel.to_string(),
            "{measure:?}: the kernel's words"
        );
        assert!(
            session.committed_doc().bit_eq(&before),
            "{measure:?}: a refusal writes nothing"
        );
    }
    let clearance = session.perform(SessionOp::AddAssertion {
        a: AssertedSeat::Body(copies[0].into()),
        b: AssertedSeat::Face(face),
        claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.0))),
    });
    assert!(
        clearance.refusal.is_none(),
        "a clearance reads a body: {:?}",
        clearance.refusal
    );
}

/// **A count's bound takes a typed count and refuses a length; a gap's
/// is dragged as any length is**, one undo step each.
///
/// Red if the bound is written at a fixed dimension: a typed `3` over
/// solids would be a length or a scalar, which the door refuses, and
/// the dragged value would not be the length it was dragged to.
#[test]
fn a_bound_is_written_at_the_dimension_of_what_it_bounds() {
    use pncad::document::SlotId;
    use viewer::props::SlotValue;
    let (mut session, copies) = touching(Tol::witness());
    let solids = add(
        &mut session,
        SessionOp::AssertSolids {
            of: AssertedSeat::Body(Operand::Node(copies[0])),
            relation: AssertionRelation::AtLeast,
            bound: Formula::count(1),
        },
    );
    let slot = SlotId::Bound;
    let bound = |session: &DocSession, node| session.committed_doc().slot_expansion(node, slot);
    let typed = session.perform(SessionOp::SetSlot {
        node: solids,
        slot,
        value: SlotValue::Count(3),
    });
    assert!(typed.refusal.is_none(), "{:?}", typed.refusal);
    assert_eq!(bound(&session, solids), Some(Formula::count(3)));
    let refused = session.perform(SessionOp::SetSlotExpression {
        node: solids,
        slot,
        text: "3 mm".to_owned(),
    });
    assert!(
        matches!(&refused.refusal, Some(Refusal::Edit(edit)) if matches!(
            **edit,
            pncad::document::EditError::AssertionDimension {
                measured: Dimension::Count,
                bound: Dimension::Length,
                ..
            }
        )),
        "a length bounds no count: {:?}",
        refused.refusal
    );

    let [a, b] = walls(&session, copies);
    let gap = add(
        &mut session,
        SessionOp::AddAssertion {
            a,
            b,
            claim: valued(PairMeasure::Gap, AssertionRelation::AtLeast),
        },
    );
    let steps = session.history().len();
    for op in [
        SessionOp::BeginGesture { node: gap, slot },
        SessionOp::PreviewGesture {
            node: gap,
            slot,
            value: 0.004,
        },
        SessionOp::CommitGesture { node: gap, slot },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    let dragged = bound(&session, gap).and_then(|bound| bound.literal_value());
    assert_eq!(dragged, Some(0.004));
    assert_eq!(session.history().len(), steps + 1);
}

/// **Through the tool, `solids(x) ≥ 1` over one picked block is the
/// kernel's count and the assertion over it, which holds**: the tool
/// reads the first seat alone, though a second is held, the op is
/// [`SessionOp::AssertSolids`] over the first, and the landed verdict
/// counts the one block's one solid against the bound 1. The two-seat
/// door takes no count at all: its claim names a measure between two
/// seats (`PairMeasure`), so no refusal of one stands in for the type.
///
/// Red if the tool hands a count to the two-seat door, reads the second
/// seat, or the count is authored as anything but `solids` over the
/// first seat.
#[test]
fn solids_over_one_block_asserts_that_it_exists() {
    use viewer::combine::{AssertionMeasure, AssertionTool};
    let tol = Tol::witness();
    let (mut session, copies) = touching(tol);
    let mut tool = AssertionTool::new();
    assert!(
        tool.seat_body(session.committed_doc(), copies[0]).is_none(),
        "the block is drawn once"
    );
    assert!(
        tool.seat_body(session.committed_doc(), copies[1]).is_none(),
        "the second seat is held too"
    );
    let claim = AssertionMeasure::Solids.claim(
        tool.relation(),
        AssertionMeasure::Solids.at(len(0.0), len(0.0)),
    );
    let op = tool.op(claim).expect("the one seat it reads is held");
    assert!(
        matches!(
            &op,
            SessionOp::AssertSolids {
                of: AssertedSeat::Body(Operand::Node(of)),
                relation: AssertionRelation::AtLeast,
                ..
            } if *of == copies[0]
        ),
        "the tool authors the one-seat op over the first seat: {op:?}"
    );
    let made = add(&mut session, op);
    let doc = session.committed_doc();
    let Some(Node::Assertion(Claim::Value { value, .. })) = doc.node(made) else {
        panic!("a value claim");
    };
    assert!(
        matches!(
            doc.var(*value)
                .and_then(|var| var.def().output())
                .and_then(|(measure, _)| doc.node(measure)),
            Some(Node::Measure {
                primitive: pncad::document::MeasurePrimitive::Solids { .. },
            })
        ),
        "the claim reads a count of solids"
    );
    let (_, eval) = session.landed_pair().expect("the scene landed");
    assert!(
        matches!(
            eval.value(made).map(|v| &v.payload),
            Some(pncad::document::ValuePayload::Assertion(
                pncad::analysis::AssertionVerdict::Holds { measured, bound }
            )) if (*measured, *bound) == (1.0, 1.0)
        ),
        "one block is one solid, which exists: {:?}",
        eval.stand(made)
    );
}

/// **Two round faces are offered how far apart their axes are, and two flat
/// ones are not**: over the walls of two pins 30 mm apart the form takes
/// `offset of axes` and no `distance`, and over the blocks' touching walls
/// the other way round. The claim it writes measures the second pin's
/// stretch of its own axis from the first pin's, and reads 30 mm.
///
/// Red if a round pair has no choice that says its spacing, a choice is
/// offered that its node refuses, or the two picks are written in the other
/// order.
#[test]
fn two_pins_are_asserted_by_how_far_apart_their_axes_are() {
    use viewer::combine::{AssertionMeasure as M, AssertionTool};
    let tol = Tol::witness();
    let holding = |session: &DocSession, faces: [FaceSelection; 2]| {
        let mut tool = AssertionTool::new();
        for face in faces {
            tool.seat_face(session.committed_doc(), face);
        }
        tool
    };
    let ruled_out = |session: &DocSession, tool: &AssertionTool, measure| {
        tool.unmeasured(measure, &session.pair_reads(tool))
            .is_some_and(|why| why.rules_out())
    };

    let (flat, copies) = touching(tol);
    let tool = holding(&flat, copies.map(|copy| wall(&flat, copy)));
    assert!(!ruled_out(&flat, &tool, M::Distance), "two flat walls");
    assert!(
        ruled_out(&flat, &tool, M::AxesApart),
        "a flat wall has no axis"
    );

    let mut doc = Doc::<ProfileProgram>::empty_derived("two-pins-apart", tol);
    let mut copies = [RecipeNodeId::WORLD; 2];
    for (copy, x) in copies.iter_mut().zip([0.0, 0.03]) {
        let disc = Node::Profile(ProfileProgram {
            loops: vec![
                pncad::document::LoopProgram::Circle {
                    centre: [len(x), len(0.0)],
                    radius: len(0.005),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        });
        let (with, profile) = inserted(&doc, disc, tol);
        let pin = Node::Extrude {
            profile: profile.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        };
        let (with, pin) = inserted(&with, pin, tol);
        (doc, *copy) = placed(&with, pin, tol);
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let walls = copies.map(|copy| {
        let (_, eval) = session.landed_pair().expect("the scene landed");
        let lateral = pncad::select::Selector::of(
            pncad::select::NamePat::of_kind(pncad::select::EntityKind::Face)
                .seg(pncad::select::SegPat::tag(pncad::select::SegTag::Lateral)),
        );
        let name = editor_core::test_support::selected(eval, copy, &lateral).remove(0);
        FaceSelection {
            name,
            node: copy,
            body: 0,
        }
    });
    let tool = holding(&session, walls.clone());
    assert!(ruled_out(&session, &tool, M::Distance), "round walls");
    assert!(!ruled_out(&session, &tool, M::AxesApart), "two axes");
    let op = tool
        .op(M::AxesApart.claim(AssertionRelation::Equal, len(0.03)))
        .expect("both seats are held");
    let made = add(&mut session, op);
    let doc = session.committed_doc();
    let Some(Node::Assertion(Claim::Value { value, .. })) = doc.node(made) else {
        panic!("a value claim");
    };
    let Some(Node::Measure {
        primitive:
            pncad::document::MeasurePrimitive::Offset {
                of: pncad::document::OffsetOf::Project { of, .. },
                ..
            },
    }) = doc
        .var(*value)
        .and_then(|var| var.def().output())
        .and_then(|(measure, _)| doc.node(measure))
    else {
        panic!("the offset of a projection");
    };
    assert_eq!(
        doc.selection(*of).map(|s| s.names.clone()),
        Some(vec![walls[1].name.clone()]),
        "the second pick is what is measured"
    );
    let (_, eval) = session.landed_pair().expect("the scene landed");
    assert!(
        matches!(
            eval.value(made).map(|v| &v.payload),
            Some(pncad::document::ValuePayload::Assertion(
                pncad::analysis::AssertionVerdict::Holds { .. }
            ))
        ),
        "{:?}",
        eval.stand(made)
    );
}

/// **A measure's face re-picks, and the measure lands**: a `Distance`
/// between the two touching walls measures zero. The re-pick tool,
/// opened on the measure's second face, takes the right block's far
/// wall where the picture stands before the measure; its commit is one
/// `SetParam`, the measure reads the blocks' width from then on, and the
/// document saves and reloads bit for bit.
///
/// *Breaks if* the re-pick writes a reference face as anything but the
/// face read on the body it was picked on.
#[test]
fn a_measures_face_re_picks_and_the_measure_lands() {
    let tol = Tol::witness();
    let (mut session, copies) = touching(tol);
    let [first, second] = walls(&session, copies);
    let made = add(
        &mut session,
        SessionOp::AddAssertion {
            a: first,
            b: second,
            claim: valued(PairMeasure::Distance, AssertionRelation::AtLeast),
        },
    );
    let doc = session.committed_doc();
    let Some(Node::Assertion(Claim::Value { value, .. })) = doc.node(made) else {
        panic!("a value claim");
    };
    let (measure, _) = doc
        .var(*value)
        .and_then(|var| var.def().output())
        .expect("the claim reads a measure's output");
    let slot = doc
        .node(measure)
        .expect("the measure")
        .operand_rows()
        .into_iter()
        .map(|(slot, _)| slot)
        .filter(|slot| matches!(slot, pncad::document::OperandSlot::Measured(..)))
        .nth(1)
        .expect("the measure's second face");
    let measured = |session: &mut DocSession| {
        session.pump();
        let eval = session.evaluation().expect("landed");
        let Some(pncad::prelude::ValuePayload::Measure { value, .. }) =
            eval.value(measure).map(|value| &value.payload)
        else {
            panic!("the measure evaluates")
        };
        *value
    };
    assert!(measured(&mut session).abs() < 1e-9, "the walls touch");

    let mut tools = viewer::tools::Tools::new();
    tools.open_repick(
        viewer::combine::RepickTool::aimed(session.committed_doc(), measure, slot, session.tol())
            .expect("a measure's face re-picks"),
    );
    crate::common::stand_as_the_tool_does(&mut session, &tools);
    let far = wall_at(&session, copies[1], 2.0 * SIDE);
    let declined = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(viewer::session::Selection::Face(far))],
    );
    assert!(declined.is_empty(), "{declined:?}");
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("a face is held");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        matches!(
            &outcome.committed[..],
            [pncad::document::DocEdit::SetParam { node, .. }] if *node == measure
        ),
        "one write of the measure's face: {:?}",
        outcome.committed
    );
    let width = measured(&mut session);
    assert!(
        (width - SIDE).abs() < 1e-9,
        "the measure reads the right block's width: {width}"
    );
    tools.close();
    crate::common::stand_as_the_tool_does(&mut session, &tools);
    crate::common::saves_and_reloads_bit_for_bit(&mut session, "repick-measure");
}

/// **A bound typed on a requirement whose value and bound were both
/// deleted is answered**: the document is one the Variables pane's own
/// deletes make, of a requirement about named variables.
///
/// Red if the entry panics in place of a refusal or a write.
#[test]
fn a_bound_typed_after_both_its_variables_are_deleted_is_answered() {
    use pncad::document::{DocEdit, FreeVar, SlotId, VarDecl, VarName, apply};
    let tol = Tol::witness();
    let mut doc = Doc::<ProfileProgram>::empty_derived("dead-claim", tol);
    for name in ["thickness", "limit"] {
        doc = apply(
            &doc,
            &DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.002)),
            },
            tol,
        )
        .expect("declares")
        .doc;
    }
    let read = |name| Formula::named(VarName::from_static(name), Dimension::Length);
    let (doc, claim) = inserted(
        &doc,
        Node::Assertion(Claim::Value {
            value: read("thickness"),
            bound: read("limit"),
            relation: AssertionRelation::AtLeast,
        }),
        tol,
    );
    let vars = ["thickness", "limit"].map(|name| doc.var_named(name).expect("declared"));
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    for var in vars {
        let deleted = session.perform(SessionOp::DeleteVar { var });
        assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
        session.pump();
    }
    let typed = session.perform(SessionOp::SetSlotExpression {
        node: claim,
        slot: SlotId::Bound,
        text: "3 mm".to_owned(),
    });
    if typed.refusal.is_none() {
        let bound = session.committed_doc().slot_expansion(claim, SlotId::Bound);
        assert_eq!(bound.and_then(|bound| bound.literal_value()), Some(0.003));
    }
}

/// **`solids` over a pattern's family is ruled out before the press, or
/// lands**: a family is many bodies and a count reads one, so what the
/// form offers and what the commit answers have to agree.
///
/// Red if the measure is offered over the family and then refused.
#[test]
fn solids_over_a_family_is_not_offered_and_then_refused() {
    use viewer::combine::{AssertionMeasure, AssertionTool};
    let tol = Tol::witness();
    let (mut session, copies) = touching(tol);
    let family = add(
        &mut session,
        SessionOp::AddPattern {
            input: copies[0].into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
                spacing: len(0.05),
            },
        },
    );
    let mut tool = AssertionTool::new();
    let _ = tool.seat_body(session.committed_doc(), family);
    for measure in (AssertionMeasure::ALL.into_iter()).filter(|m| !m.is_of_a_mould()) {
        let why = tool.unread(measure).map(|unread| unread.to_string());
        assert!(
            why.as_ref()
                .is_some_and(|why| why.contains("the first seat holds a family of copies")),
            "no measure reads a family whole: {measure:?} {why:?}"
        );
    }
    let claim = AssertionMeasure::Solids.claim(
        tool.relation(),
        AssertionMeasure::Solids.at(len(0.0), len(0.0)),
    );
    if tool.unread(AssertionMeasure::Solids).is_none()
        && let Ok(op) = tool.op(claim)
    {
        let committed = session.perform(op);
        assert!(
            committed.refusal.is_none(),
            "solids is offered over the family and refuses once pressed: {:?}",
            committed.refusal
        );
    }
}
