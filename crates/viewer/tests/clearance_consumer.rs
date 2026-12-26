//! **The viewer's clearance consumer**: a landing whose `f64` run holds
//! a clearance requirement owes the certifying scalar's answer, taken at
//! rest on its own seam and settled into the landing; the row reads the
//! requirement as an equation and that answer beside it; the witness
//! pair is marked from the run the picture is drawn from; and the
//! create door writes each shape of bound.
//!
//! The scene is two 20 × 20 × 10 mm blocks side by side along `x`,
//! 10 mm apart (`test_support::two_blocks_apart`), so every verdict has
//! a number worked out by hand.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::cell::RefCell;
use std::rc::Rc;

use pncad::analysis::{ClearanceOutcome, clearances_at_nominal};
use pncad::document::{ClearanceBounds, Formula, Node, RecipeNodeId};
use pncad::geom_core::Tol;
use pncad::prelude::MM;
use viewer::evalseam::{CertifyDone, CertifyRequest, CertifyService};
use viewer::generation::Generation;
use viewer::nodes::{Certified, Judged, NodeRow, Readout};
use viewer::props::Notation;
use viewer::session::{AssertedSeat, DocSession, SessionOp};
use viewer::test_support::{CLEARANCE_SIDE as SIDE, STEP_GAP as GAP, len, two_blocks_apart};

/// Millimetres, so every bound reads as written.
const IN_MM: Notation = Notation {
    length: MM,
    ..Notation::DEFAULT
};

/// **The scene, landed** ([`two_blocks_apart`]) under `certifier`,
/// answering the session and each block's extrude.
fn scene(
    tol: Tol,
    certifier: Option<Box<dyn CertifyService>>,
) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let (doc, [left, right], _) = two_blocks_apart(tol);
    let session = DocSession::inline(doc, tol);
    let mut session = match certifier {
        Some(certifier) => session.with_certifier(certifier),
        None => session,
    };
    session.pump();
    (session, left, right)
}

/// The world placement that draws `block`.
fn drawn(session: &DocSession, block: RecipeNodeId) -> RecipeNodeId {
    let [placement] = session.committed_doc().placements_of(block)[..] else {
        panic!("each block is placed once");
    };
    placement
}

/// `clearance(left, right)` within `bounds`, both seats bodies.
fn requirement(
    left: RecipeNodeId,
    right: RecipeNodeId,
    bounds: ClearanceBounds<Formula>,
) -> SessionOp {
    SessionOp::AddAssertion {
        a: AssertedSeat::Body(left.into()),
        b: AssertedSeat::Body(right.into()),
        claim: viewer::session::AssertedClaim::Clearance(bounds),
    }
}

/// Insert `op`, answering the node it made.
fn add(session: &mut DocSession, op: SessionOp) -> RecipeNodeId {
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    outcome.made.expect("the requirement is a node")
}

/// What the recording seam saw.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seen {
    Submit(Generation),
    Cancel,
}

/// **A certify seam the row drives by hand**: it records every submit
/// and cancel, holds the last request, and answers only what the row
/// queues.
#[derive(Default, Clone)]
struct Recording {
    seen: Rc<RefCell<Vec<Seen>>>,
    asked: Rc<RefCell<Option<CertifyRequest>>>,
    ready: Rc<RefCell<Vec<CertifyDone>>>,
}

impl CertifyService for Recording {
    fn submit(&mut self, request: CertifyRequest) {
        self.seen
            .borrow_mut()
            .push(Seen::Submit(request.generation));
        *self.asked.borrow_mut() = Some(request);
    }

    fn cancel(&mut self) {
        self.seen.borrow_mut().push(Seen::Cancel);
    }

    fn poll(&mut self) -> Option<CertifyDone> {
        self.ready.borrow_mut().pop()
    }

    fn forget(&mut self) {}

    fn busy(&self) -> bool {
        !self.ready.borrow().is_empty()
    }
}

impl Recording {
    /// The answer the certifying scalar gives the request in hand, at
    /// the request's own tolerance.
    fn answer(&self) -> CertifyDone {
        let request = self
            .asked
            .borrow()
            .clone()
            .expect("a request was submitted");
        CertifyDone {
            generation: request.generation,
            answers: clearances_at_nominal(
                &request.doc,
                &mut pncad::analysis::ClearanceMemo::new(),
                request.resolver,
                &pncad::document::Stop::default(),
                request.tol,
            ),
        }
    }

    fn submits(&self) -> Vec<Generation> {
        self.seen
            .borrow()
            .iter()
            .filter_map(|seen| match seen {
                Seen::Submit(generation) => Some(*generation),
                Seen::Cancel => None,
            })
            .collect()
    }
}

/// The clearance row `id` reads, out of the session's graph.
fn cleared(session: &DocSession, id: RecipeNodeId) -> viewer::nodes::Cleared {
    let rows: Vec<NodeRow> = session.node_rows();
    let row = rows
        .into_iter()
        .find(|row| row.id == id)
        .expect("the requirement has a row");
    match row.readout {
        Some(Readout::Clearance(cleared)) => cleared,
        other => panic!("a clearance row reads as one: {other:?} ({:?})", row.status),
    }
}

/// **The seam is asked exactly when a landing holds a clearance**: a
/// document of two blocks lands and asks nothing; the requirement's
/// landing asks once, under its own generation, and its row reads
/// certifying until the answer comes.
///
/// Red if `land` submits for every landing, or for none.
#[test]
fn a_landing_asks_the_certify_seam_only_when_it_holds_a_clearance() {
    let tol = Tol::witness();
    let seam = Recording::default();
    let (mut session, left, right) = scene(tol, Some(Box::new(seam.clone())));
    assert!(
        seam.submits().is_empty(),
        "a landing with no clearance owes no certified answer: {:?}",
        seam.seen.borrow()
    );
    let id = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.005))),
    );
    session.pump();
    assert_eq!(
        seam.submits(),
        vec![session.generation()],
        "the requirement's landing asks once, under its own generation"
    );
    assert_eq!(cleared(&session, id).answer, Certified::Certifying);
    assert_eq!(cleared(&session, id).judged(), Judged::Pending);
}

/// **A newer request cancels the older job, and its answer is dropped**:
/// the edit that replaces a landing cancels the seam, the landing's row
/// says certifying stopped, the new landing's reads certifying, and an
/// answer for the replaced landing settles nothing — until the new
/// landing's own answer lands.
///
/// Red if the next request leaves the job running, if the stopped row
/// still reads certifying, or if an answer for an older generation
/// settles into the newer landing.
#[test]
fn a_newer_request_cancels_the_certify_job_and_its_late_answer_settles_nothing() {
    let tol = Tol::witness();
    let seam = Recording::default();
    let (mut session, left, right) = scene(tol, Some(Box::new(seam.clone())));
    let id = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.005))),
    );
    session.pump();
    let stale = seam.answer();
    seam.seen.borrow_mut().clear();
    // Any edit replaces the landing: a label on the requirement.
    let outcome = session.perform(SessionOp::SetLabel {
        node: id,
        label: Some(pncad::document::Label::new("gap").expect("a label")),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(
        seam.seen.borrow().first(),
        Some(&Seen::Cancel),
        "the request that replaces the landing cancels its job first"
    );
    assert_eq!(
        cleared(&session, id).answer,
        Certified::Stopped,
        "the landing still drawn says nothing is certifying it"
    );
    session.pump();
    assert_eq!(cleared(&session, id).answer, Certified::Certifying);
    assert_ne!(stale.generation, session.generation(), "the premise");
    seam.ready.borrow_mut().push(stale);
    session.pump();
    assert_eq!(
        cleared(&session, id).answer,
        Certified::Certifying,
        "an answer for the landing replaced settles nothing"
    );
    let fresh = seam.answer();
    seam.ready.borrow_mut().push(fresh);
    session.pump();
    assert_eq!(
        cleared(&session, id).answer,
        Certified::Answered(ClearanceOutcome::Holds),
        "the landing's own answer settles"
    );
}

/// **A cancelled evaluation leaves its row pending, saying certifying
/// stopped**: the request that replaced the landing stopped
/// its certify job, and the cancel means no landing comes to certify
/// again — so the row says what is true, and how to resume.
///
/// Red if `request_eval` leaves the stopped landing reading certifying.
#[test]
fn a_cancelled_evaluation_leaves_its_row_saying_certifying_stopped() {
    let tol = Tol::witness();
    let seam = Recording::default();
    let (mut session, left, right) = scene(tol, Some(Box::new(seam.clone())));
    let id = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.005))),
    );
    session.pump();
    // An edit that leaves something to work out: a run that finds all it needs
    // held is whole, canceled or not.
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: left,
        slot: pncad::document::SlotId::Distance,
        text: "7 mm".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let cancelled = session.perform(SessionOp::CancelEvaluation);
    assert!(cancelled.refusal.is_none(), "{:?}", cancelled.refusal);
    session.pump();
    assert!(!session.certifying(), "the premise: nothing is certifying");
    let row = cleared(&session, id);
    assert_eq!(row.judged(), Judged::Pending);
    assert_eq!(
        row.sentence().map(|said| said.to_string()).as_deref(),
        Some(viewer::nodes::CERTIFY_STOPPED)
    );
}

/// **Each verdict reads as its equation**, the seats in the document's
/// own words — each block as the document speaks it, by its label — and
/// the bound in the working notation, then the certified state and the
/// pair that decided it, worked out from the gap:
///
/// - `≥ 5 mm` holds: every pair is 10 mm apart or more;
/// - `≥ 20 mm` is violated by a pair 10 mm apart;
/// - `≤ 20 mm` holds, proved by a pair 10 mm apart;
/// - `≤ 5 mm` is exceeded: every pair is farther apart;
/// - `= 20 mm` is violated, its lower end, by a pair 10 mm apart;
/// - the band `5 mm ≤ … ≤ 20 mm` holds, proved by a pair 10 mm apart.
///
/// Red if a row reads a raw read id, re-spells the relation, drops the
/// pair's distance, or reads the `f64` third state once certified.
#[test]
fn each_certified_verdict_reads_as_its_equation_in_the_documents_words() {
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let said = |id| viewer::nodes::spelled(&session.doc().spoken(id));
    let (l, r) = (said(left), said(right));
    assert_eq!(l, "left", "the premise: the left block by its label");
    let cases = [
        (
            ClearanceBounds::AtLeast(len(0.005)),
            format!("clearance({l}, {r}) ≥ 5 mm"),
            Judged::Holds,
            None,
        ),
        (
            ClearanceBounds::AtLeast(len(0.02)),
            format!("clearance({l}, {r}) ≥ 20 mm"),
            Judged::Broken,
            Some("found a pair 10 mm apart"),
        ),
        (
            ClearanceBounds::AtMost(len(0.02)),
            format!("clearance({l}, {r}) ≤ 20 mm"),
            Judged::Holds,
            Some("found a pair 10 mm apart"),
        ),
        (
            ClearanceBounds::AtMost(len(0.005)),
            format!("clearance({l}, {r}) ≤ 5 mm"),
            Judged::Broken,
            Some("found every pair farther apart than that"),
        ),
        (
            ClearanceBounds::Equal(len(0.02)),
            format!("clearance({l}, {r}) = 20 mm"),
            Judged::Broken,
            Some("found a pair 10 mm apart"),
        ),
        (
            ClearanceBounds::Within {
                lo: len(0.005),
                hi: len(0.02),
            },
            format!("5 mm ≤ clearance({l}, {r}) ≤ 20 mm"),
            Judged::Holds,
            Some("found a pair 10 mm apart"),
        ),
    ];
    let ids: Vec<RecipeNodeId> = cases
        .iter()
        .map(|(bounds, ..)| add(&mut session, requirement(left, right, bounds.clone())))
        .collect();
    session.pump();
    for (id, (_, equation, state, detail)) in ids.into_iter().zip(cases) {
        let row = cleared(&session, id);
        assert_eq!(row.equation(IN_MM), equation);
        assert_eq!(row.judged(), state, "{equation}: {:?}", row.answer);
        assert_eq!(row.found(IN_MM).as_deref(), detail, "{equation}");
        assert_eq!(
            row.sentence(),
            None,
            "{equation}: a decided verdict has no refusal line"
        );
    }
}

/// **A face seat reads as its face**, said by the document: the left
/// block's wall facing the right one, `clearance(<that face>, <right>)`.
///
/// Red if a face seat reads as its selection's raw id.
#[test]
fn a_face_seat_reads_as_the_face_the_document_names() {
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let face = facing_wall(&session, left);
    let id = add(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Face(face.clone()),
            b: AssertedSeat::Body(right.into()),
            claim: viewer::session::AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.005))),
        },
    );
    session.pump();
    let row = cleared(&session, id);
    let doc = session.doc();
    let wall = viewer::nodes::said(&pncad::document::sentence!(
        pncad::document::Speaker::of(doc)
            .at(face.node)
            .name(&face.name)
    ));
    assert_eq!(
        row.equation(IN_MM),
        format!(
            "clearance({wall}, {}) ≥ 5 mm",
            viewer::nodes::spelled(&doc.spoken(right)),
            wall = viewer::nodes::said(&pncad::document::sentence!(wall))
        ),
    );
    assert_eq!(row.judged(), Judged::Holds, "{:?}", row.answer);
}

/// The left block's wall at `x = SIDE`, the one facing the right block,
/// as the picture draws it: on the block's world copy.
fn facing_wall(session: &DocSession, block: RecipeNodeId) -> viewer::session::FaceSelection {
    let (_, eval) = session.landed_pair().expect("the scene landed");
    let copy = drawn(session, block);
    let sel = pncad::select::Selector::of(
        pncad::select::NamePat::of_kind(pncad::select::EntityKind::Face)
            .seg(pncad::select::SegPat::tag(pncad::select::SegTag::Lateral)),
    );
    pncad::select::select(eval, copy, &sel)
        .expect("a pattern that can match here")
        .into_iter()
        .find(|name| {
            pncad::select::face_frame(eval, copy, name)
                .is_ok_and(|pose| (pose.origin.x - SIDE).abs() < 1e-9 && pose.axis.x.abs() > 0.5)
        })
        .map(|name| viewer::session::FaceSelection {
            name,
            node: copy,
            body: 0,
        })
        .expect("the block has a wall at x = SIDE")
}

/// **A refusal reads as its sentence and its recourse**, under the
/// equation: a band whose lower end is above its upper is the kernel's
/// `EmptyBand`, refused at evaluation — the form writes it as typed —
/// and a negative bound its `NotADistance`.
///
/// Red if the row drops the refusal's sentence, or re-checks the bound
/// itself rather than reading the kernel's refusal.
#[test]
fn a_refused_bound_reads_as_the_kernels_sentence_and_recourse() {
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let reversed = add(
        &mut session,
        requirement(
            left,
            right,
            ClearanceBounds::Within {
                lo: len(0.02),
                hi: len(0.005),
            },
        ),
    );
    let negative = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(-0.001))),
    );
    session.pump();
    for (id, name) in [(reversed, "empty_band"), (negative, "not_a_distance")] {
        let row = cleared(&session, id);
        let Certified::Answered(ClearanceOutcome::Refused {
            name: got,
            sentence,
        }) = &row.answer
        else {
            panic!("{name}: the kernel refuses the bound: {:?}", row.answer);
        };
        assert_eq!(*got, name);
        assert_eq!(row.judged(), Judged::Undecided);
        assert_eq!(
            row.sentence().as_ref(),
            Some(sentence),
            "the sentence is drawn as said"
        );
        assert!(
            sentence.to_string().contains("Recourse:"),
            "{name} says what to do: {sentence}"
        );
    }
}

/// **The witness is marked only from the picture's own run**: the
/// violated requirement's pair is offered while the landing it was
/// certified for is the run names are judged by, and withdrawn the
/// moment the shown document moves past it — a verdict of an older
/// document is never drawn over a newer one.
///
/// The pair's faces are named in the picture's run, on the copies that
/// draw the two blocks, and its ends span the gap.
///
/// Red if `witness` answers off a landing that no longer answers the
/// shown document, or names a face other than the facing walls.
#[test]
fn the_witness_is_offered_only_for_the_shown_documents_run() {
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let violated = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.02))),
    );
    let holds = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.005))),
    );
    session.pump();
    assert!(
        session.witness(holds).is_none(),
        "a pass has no pair to draw"
    );
    let witnessed = session.witness(violated).expect("a violation has its pair");
    let [a, b] = &witnessed.faces;
    assert_eq!(
        (a.node, b.node),
        (drawn(&session, left), drawn(&session, right)),
        "each face on the copy that draws its seat's body"
    );
    let (_, eval) = session.landed_pair().expect("landed");
    for face in [a, b] {
        assert!(
            pncad::select::face_frame(eval, face.node, &face.name).is_ok(),
            "{face:?} is a face the picture's run reads on its copy"
        );
    }
    // The copies stand where the blocks were built, so the pair's own
    // frame is the world's: one end on the left block's facing wall,
    // the other on the right block's.
    let [p, q] = witnessed.points;
    assert!(
        (p.x - SIDE).abs() < 1e-9 && (q.x - (SIDE + GAP)).abs() < 1e-9,
        "the pair spans the gap between the facing walls: {p:?} {q:?}"
    );
    // The next edit's request: the shown document moves past the
    // landing, and its pair is withdrawn until the new one is certified.
    let outcome = session.perform(SessionOp::SetLabel {
        node: holds,
        label: Some(pncad::document::Label::new("loose").expect("a label")),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        session.witness(violated).is_none(),
        "no pair is drawn over a document its run does not answer"
    );
    session.pump();
    assert!(
        session.witness(violated).is_some(),
        "the new landing's pair"
    );
}

/// The clearance's bounds, each end's variable's value.
fn bound_values(session: &DocSession, id: RecipeNodeId) -> ClearanceBounds<f64> {
    let doc = session.committed_doc();
    let Some(Node::Assertion(pncad::document::Claim::Clearance { bounds, .. })) = doc.node(id)
    else {
        panic!("a clearance assertion");
    };
    let value = |var| match viewer::props::variable_value(doc, var) {
        Some(viewer::props::SlotValue::Continuous(v)) => v,
        other => panic!("a bound is a length: {other:?}"),
    };
    bounds
        .try_map(|&var| Ok::<_, ()>(value(var)))
        .expect("lengths")
}

/// **The create door inserts at least, and the shape is the
/// requirement's row**: the assertion tool's one commit writes `≥` at
/// the length it is given, and the shape row's op
/// (`SessionOp::SetBoundShape`) then rewrites the claim through the
/// document's door, keeping the ends it can: `≥ c` widened to a band
/// keeps `c` low and gains a high end at contact; the band narrowed to
/// `=` keeps its low end; `≤` keeps nothing it can and gains its high
/// end at contact. Each change is one undo step.
///
/// Red if the tool inserts another shape, a kept end loses its value,
/// a gained end is not contact, the ends swap, or undo does not step
/// back one shape.
#[test]
fn the_tool_inserts_at_least_and_the_shape_row_keeps_the_ends_it_can() {
    use pncad::document::{BoundEnd, BoundShape, SlotId};
    use viewer::combine::{AssertionMeasure, AssertionTool};
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let wall = facing_wall(&session, left);
    let mut tool = AssertionTool::new();
    tool.seat_face(session.committed_doc(), wall.clone());
    assert!(tool.seat_body(session.committed_doc(), right).is_none());
    let op = tool
        .op(AssertionMeasure::Clearance.claim(tool.relation(), len(0.005)))
        .expect("both seats are held");
    let id = add(&mut session, op);
    assert_eq!(bound_values(&session, id), ClearanceBounds::AtLeast(0.005));
    {
        let doc = session.committed_doc();
        let Some(Node::Assertion(pncad::document::Claim::Clearance { a, b, .. })) = doc.node(id)
        else {
            panic!("a clearance assertion");
        };
        assert_eq!(
            doc.selection(*a).map(|s| s.names.clone()),
            Some(vec![wall.name.clone()]),
            "the first seat is the picked face"
        );
        assert!(doc.selection(*b).is_none(), "the second seat is the body");
    }

    let shape = |session: &mut DocSession, shape| {
        let outcome = session.perform(SessionOp::SetBoundShape { node: id, shape });
        assert!(
            outcome.refusal.is_none(),
            "{shape:?}: {:?}",
            outcome.refusal
        );
        assert_eq!(outcome.committed.len(), 1, "{shape:?} is one edit");
    };
    shape(&mut session, BoundShape::Within);
    // The gained end moved apart at its own row, so ends that swapped
    // would read back swapped.
    let moved = session.perform(SessionOp::SetSlotExpression {
        node: id,
        slot: SlotId::ClearanceBound(BoundEnd::High),
        text: "20 mm".to_owned(),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    assert_eq!(
        bound_values(&session, id),
        ClearanceBounds::Within {
            lo: 0.005,
            hi: 0.02
        },
        "the band keeps the low end and gains the high one"
    );
    shape(&mut session, BoundShape::Equal);
    assert_eq!(
        bound_values(&session, id),
        ClearanceBounds::Equal(0.005),
        "`=` keeps the low end"
    );
    shape(&mut session, BoundShape::AtMost);
    assert_eq!(
        bound_values(&session, id),
        ClearanceBounds::AtMost(0.005),
        "`= c` is both ends at c, so `≤` keeps c"
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert_eq!(
        bound_values(&session, id),
        ClearanceBounds::Equal(0.005),
        "one undo steps back one shape"
    );
    shape(&mut session, BoundShape::Within);
    assert_eq!(
        bound_values(&session, id),
        ClearanceBounds::Within {
            lo: 0.005,
            hi: 0.005
        },
        "`= c` made a band is [c, c]"
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    let unchanged = session.perform(SessionOp::SetBoundShape {
        node: id,
        shape: BoundShape::Equal,
    });
    assert!(
        unchanged.refusal.is_none() && unchanged.committed.is_empty(),
        "the shape it has is no action: {unchanged:?}"
    );
}

/// **An end a shape drops that read a variable is said, and undo
/// brings it back**: a requirement whose low end reads `gap`, changed
/// to `≤`, drops that end, and the action reports it
/// (`Maintenance::BoundDropped`, naming the requirement, the end and
/// `gap`) as a notice the frame shows. `gap` stays declared, and undo
/// restores the low end reading it. A value claim's row offers no band,
/// and the door refuses one.
///
/// Red if the dropped reader goes in silence, the variable goes with
/// it, undo does not restore the formula, or a band over a value is
/// written.
#[test]
fn a_dropped_end_that_read_a_variable_is_said_and_undo_restores_it() {
    use pncad::document::{BoundEnd, BoundShape, Maintenance, SlotId};
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let id = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.0))),
    );
    let declared = session.perform(SessionOp::DeclareVar {
        name: pncad::document::VarName::new("gap").expect("a name"),
        value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, 0.005),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    let low = SlotId::ClearanceBound(BoundEnd::Low);
    let written = session.perform(SessionOp::SetSlotExpression {
        node: id,
        slot: low,
        text: "gap * 2".to_owned(),
    });
    assert!(written.refusal.is_none(), "{:?}", written.refusal);
    let gap = session.committed_doc().var_named("gap").expect("declared");
    let formula = |session: &DocSession| {
        let doc = session.committed_doc();
        doc.slot_expansion(id, low)
            .map(|formula| doc.unparse(&formula))
    };
    let written = formula(&session);
    assert!(
        written.as_deref().is_some_and(|text| text.contains("gap")),
        "the low end reads gap: {written:?}"
    );

    let above = session.perform(SessionOp::SetBoundShape {
        node: id,
        shape: BoundShape::AtMost,
    });
    assert!(above.refusal.is_none(), "{:?}", above.refusal);
    let dropped: Vec<_> = above
        .maintenance
        .iter()
        .filter_map(|row| match row {
            Maintenance::BoundDropped {
                assertion,
                end,
                reads,
            } => Some((
                assertion.id(),
                *end,
                reads.iter().map(|var| var.id()).collect::<Vec<_>>(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        dropped,
        vec![(id, BoundEnd::Low, vec![gap])],
        "the reader is said"
    );
    let notices: Vec<String> = viewer::frame::maintenance_notices(&above.maintenance)
        .map(|notice| notice.text())
        .collect();
    assert!(
        notices
            .iter()
            .any(|text| text.contains("low bound read gap") && text.contains("dropped")),
        "the frame says it: {notices:?}"
    );
    assert!(
        session.committed_doc().var(gap).is_some(),
        "the variable outlives the end"
    );
    assert_eq!(
        session
            .committed_doc()
            .node(id)
            .map(pncad::document::Node::own_slots),
        Some(vec![SlotId::ClearanceBound(BoundEnd::High)]),
        "`≤` holds the high end alone"
    );

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert_eq!(
        formula(&session),
        written,
        "undo restores the low end's formula"
    );

    let gap_claim = add(
        &mut session,
        SessionOp::AssertSolids {
            of: AssertedSeat::Body(left.into()),
            relation: pncad::document::AssertionRelation::AtLeast,
            bound: Formula::count(1),
        },
    );
    let Some(Node::Assertion(claim)) = session.committed_doc().node(gap_claim) else {
        panic!("an assertion");
    };
    assert!(
        viewer::combine::shape_choices(claim)
            .iter()
            .all(|(shape, _)| *shape != BoundShape::Within),
        "the row offers a value no band"
    );
    let band = session.perform(SessionOp::SetBoundShape {
        node: gap_claim,
        shape: BoundShape::Within,
    });
    assert!(
        matches!(
            band.refusal,
            Some(viewer::session::Refusal::Edit(ref error))
                if matches!(**error, pncad::document::EditError::BoundShape {
                    fault: pncad::document::BoundShapeFault::BandOverValue,
                    ..
                })
        ),
        "a band over a value refuses at the door: {:?}",
        band.refusal
    );
}

/// **A clearance's bounds are its rows**: the tool inserts contact, and
/// each end of the band is then a slot row of the requirement
/// (`SlotId::ClearanceBound`), which takes a formula. A formula over a
/// variable moves the verdict when the variable moves, and the document
/// saves and loads back to itself, its bound still reading the variable.
///
/// Red if a bound is no row, if a row refuses a formula or does not
/// follow its variable, or if the bound does not round-trip through
/// the file.
#[test]
fn a_clearances_bounds_are_rows_that_take_a_formula_and_round_trip() {
    use pncad::document::{BoundEnd, SlotId};
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let slots = |session: &DocSession, id| {
        viewer::props::slot_rows(session.committed_doc(), id)
            .into_iter()
            .map(|row| row.slot)
            .collect::<Vec<_>>()
    };
    let (low, high) = (
        SlotId::ClearanceBound(BoundEnd::Low),
        SlotId::ClearanceBound(BoundEnd::High),
    );
    for (bounds, want) in [
        (ClearanceBounds::AtLeast(len(0.0)), vec![low]),
        (ClearanceBounds::AtMost(len(0.0)), vec![high]),
        (ClearanceBounds::Equal(len(0.0)), vec![low]),
        (
            ClearanceBounds::Within {
                lo: len(0.0),
                hi: len(0.0),
            },
            vec![low, high],
        ),
    ] {
        let shape = bounds.shape();
        let id = add(&mut session, requirement(left, right, bounds));
        assert_eq!(slots(&session, id), want, "{shape:?}: one row per end");
    }

    let id = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.0))),
    );
    session.pump();
    assert_eq!(
        cleared(&session, id).judged(),
        Judged::Holds,
        "contact holds"
    );
    let declared = session.perform(SessionOp::DeclareVar {
        name: pncad::document::VarName::new("gap").expect("a name"),
        value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, 0.005),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    let written = session.perform(SessionOp::SetSlotExpression {
        node: id,
        slot: low,
        text: "gap".to_owned(),
    });
    assert!(written.refusal.is_none(), "{:?}", written.refusal);
    session.pump();
    assert_eq!(
        cleared(&session, id).judged(),
        Judged::Holds,
        "10 mm apart is at least 5 mm"
    );
    let gap = session.committed_doc().var_named("gap").expect("declared");
    let moved = session.perform(SessionOp::SetVariableText {
        var: gap,
        text: "20 mm".to_owned(),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    session.pump();
    assert_eq!(
        cleared(&session, id).judged(),
        Judged::Broken,
        "10 mm apart is not at least 20 mm"
    );

    let text = pncad::document::save(session.committed_doc(), tol).expect("the document saves");
    let loaded = pncad::document::load(&text, tol).expect("and loads");
    assert!(
        loaded.bit_eq(session.committed_doc()),
        "the load is the same document"
    );
    assert_eq!(
        loaded
            .slot_expansion(id, low)
            .map(|formula| loaded.unparse(&formula)),
        Some("gap".to_owned()),
        "the loaded bound reads the variable"
    );
}

/// **A graph pick of a body the world draws twice is refused at the
/// pick, in the tool's words**: it names no one part, so the tool seats
/// nothing and asks for the copy in the picture — rather than seating
/// the construction for the insert door to refuse in a placement's
/// words.
///
/// Red if the tool seats a body the world draws more than once.
#[test]
fn a_body_drawn_twice_is_refused_at_the_pick_in_the_tools_words() {
    use viewer::combine::{AssertionEvent, AssertionTool};
    let tol = Tol::witness();
    let (doc, [left, _], _) = two_blocks_apart(tol);
    let (doc, _) = viewer::test_support::placed(&doc, left, tol);
    let mut tool = AssertionTool::new();
    let refused = tool.seat_body(&doc, left).expect("the pick is refused");
    assert!(
        matches!(refused, AssertionEvent::SeveralCopies { copies: 2, .. }),
        "{refused:?}"
    );
    let said = pncad::document::Said(&refused, pncad::document::Speaker::of(&doc))
        .sentence()
        .to_string();
    assert!(
        said.contains("\"left\"")
            && said.contains("pick a face of the copy you mean in the picture"),
        "{said}"
    );
    assert_eq!(tool.body(0), None, "the seat is untouched");
}

/// **A requirement over a pattern's family is refused**: a clearance
/// seat takes one body, so a family there refuses at the body gate, as
/// the door refuses it by kind (D10 `[repetition]`); nothing reaches the
/// certify door. A face of
/// one drawn member, picked in the picture, seats that member alone, and
/// is certified.
///
/// Red if a family at the seat is lifted over its members implicitly,
/// or the refusal says nothing to do.
#[test]
fn a_requirement_over_a_patterns_family_is_refused_by_kind() {
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    // Picked on the left block's world copy, the pattern repeats the copy
    // in the world, where the right block's copy stands.
    let left_copy = crate::common::copy_of(session.committed_doc(), left);
    let pattern = add(
        &mut session,
        SessionOp::AddPattern {
            input: left_copy.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
                spacing: len(0.05),
            },
        },
    );
    session.pump();
    let refused = session.perform(requirement(
        pattern,
        right,
        ClearanceBounds::AtLeast(len(0.02)),
    ));
    assert!(
        matches!(
            &refused.refusal,
            Some(viewer::session::Refusal::WrongNodeKind {
                wanted: viewer::session::NodeKindWanted::Body,
                ..
            })
        ),
        "a family at a clearance seat refuses at the body gate: {:?}",
        refused.refusal
    );
    // A face of the second member, picked where the picture draws it.
    // The family stands in the world and is drawn as itself.
    let drawn = pattern;
    assert!(viewer::world::is_drawn(
        session.committed_doc(),
        &session.run_standing(),
        drawn
    ));
    let (landed, eval) = session.landed_pair().expect("landed");
    let index = viewer::pickindex::PickIndex::build(
        landed,
        eval,
        viewer::pickindex::PictureKey::of(
            session.generation(),
            viewer::test_support::plate_delta(),
            viewer::world::Shown::none(),
        ),
        tol,
    )
    .expect("the scene indexes");
    let id = *index
        .ids_in(drawn, 1)
        .first()
        .expect("the second member is drawn");
    let member_face = index.face_of(id).expect("a drawn patch is a named face");
    let by_face = add(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Face(member_face),
            b: AssertedSeat::Body(right.into()),
            claim: viewer::session::AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.02))),
        },
    );
    session.pump();
    // That face is one member's: the second, 50 mm up the pattern,
    // whose nearest corner is √(10² + 30²) ≈ 31.6 mm from the right
    // block — clear of 20 mm, where the family's first member, 10 mm
    // away, would violate it.
    let row = cleared(&session, by_face);
    assert_eq!(
        row.answer,
        Certified::Answered(ClearanceOutcome::Holds),
        "a face of a drawn member reads that member"
    );
}

/// **A pattern of the left block along `+y`, members 50 mm apart**,
/// with the right block standing beside the third member, 10 mm from
/// it: answering the session, the index of the picture, the node that
/// draws the pattern, and the right block.
fn member_scene(
    tol: Tol,
) -> (
    DocSession,
    viewer::pickindex::PickIndex,
    RecipeNodeId,
    RecipeNodeId,
) {
    use viewer::test_support::{inserted, rectangle};
    let block = |doc: &pncad::document::Doc<pncad::document::ProfileProgram>, x: f64, y: f64| {
        let (doc, profile) = inserted(doc, rectangle([x, y], SIDE, SIDE), tol);
        inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        )
    };
    let doc = pncad::document::Doc::empty_derived("member-witness", tol);
    let (doc, left) = block(&doc, 0.0, 0.0);
    let (doc, right) = block(&doc, SIDE + GAP, 0.10);
    let mut session = DocSession::inline(doc, tol);
    let pattern = add(
        &mut session,
        SessionOp::AddPattern {
            input: left.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
                spacing: len(0.05),
            },
        },
    );
    session.pump();
    for node in [pattern, right] {
        let placed = session.perform(SessionOp::AddToProduct { node, body: None });
        assert!(placed.refusal.is_none(), "{:?}", placed.refusal);
        session.pump();
    }
    // A pattern moved into the world is drawn by its own node; a copy
    // of one, by the copy.
    let drawn = session
        .committed_doc()
        .placements_of(pattern)
        .first()
        .copied()
        .unwrap_or(pattern);
    let index = picture_index(&session, tol);
    (session, index, drawn, right)
}

/// The index of the picture the session's landing draws.
fn picture_index(session: &DocSession, tol: Tol) -> viewer::pickindex::PickIndex {
    let (landed, eval) = session.landed_pair().expect("landed");
    viewer::pickindex::PickIndex::build(
        landed,
        eval,
        viewer::pickindex::PictureKey::of(
            session.generation(),
            viewer::test_support::plate_delta(),
            viewer::world::Shown::none(),
        ),
        tol,
    )
    .expect("the scene indexes")
}

/// A face of `member` of the drawn pattern, as a pick in the picture
/// takes it.
fn member_face(
    index: &viewer::pickindex::PickIndex,
    drawn: RecipeNodeId,
    member: u32,
) -> viewer::session::FaceSelection {
    let id = *index
        .ids_in(drawn, member)
        .first()
        .expect("the member is drawn");
    index.face_of(id).expect("a drawn patch is a named face")
}

/// What a selected clearance row marks: the lit patches and the leg.
fn marked(
    session: &DocSession,
    index: &viewer::pickindex::PickIndex,
    requirement: RecipeNodeId,
) -> ([u32; 2], Vec<[f32; 3]>) {
    let witnessed = session
        .witness(requirement)
        .expect("a violation has its pair");
    let (mut lit, mut legs) = (
        viewer::marks::Highlight::default(),
        viewer::marks::EdgeOverlay::default(),
    );
    viewer::marks::witness(
        index,
        &session.display_view(),
        &witnessed,
        viewer::marks::WitnessLit::Selected,
        (&mut lit, &mut legs),
    );
    ([lit.selected, lit.selected_second], legs.selected)
}

/// **A face seat on a pattern member is witnessed on that member**: a
/// face of the third member against the right block, 10 mm away, is
/// violated at 50 mm, and its witness lights the very patch picked and
/// draws its leg from that member — not from the first, which the seat
/// does not read.
///
/// Red if the witness reads a seat's body as body 0 rather than as the
/// member the kernel resolved it to.
#[test]
fn a_pattern_member_face_seat_is_witnessed_on_that_member() {
    let tol = Tol::witness();
    let (mut session, index, drawn, right) = member_scene(tol);
    let face = member_face(&index, drawn, 2);
    let requirement = add(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Face(face.clone()),
            b: AssertedSeat::Body(right.into()),
            claim: viewer::session::AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.05))),
        },
    );
    session.pump();
    assert!(
        matches!(
            cleared(&session, requirement).answer,
            Certified::Answered(ClearanceOutcome::Violated(_))
        ),
        "the premise: the third member is 10 mm away"
    );
    let index = picture_index(&session, tol);
    let ([lit, _], leg) = marked(&session, &index, requirement);
    let picked = index.ids_of_target(&face);
    assert_eq!(picked.len(), 1, "the picked face is drawn once");
    assert_eq!(
        lit, picked[0],
        "the lit face is the picked one, on the third member"
    );
    assert!(
        (0.10 - 1e-6..=0.12 + 1e-6).contains(&f64::from(leg[0][1])),
        "the leg starts on the third member (y in [100, 120] mm): {leg:?}"
    );
}

/// **Two members' faces are witnessed where each member stands**: a
/// face of the second member against one of the third, neither in its
/// space's own frame, so the pair is decided in a member's frame. The
/// leg is drawn from the second member to the third — not 50 mm off,
/// beside the first.
///
/// Red if the witness composes the pair through the first member's
/// frame.
#[test]
fn two_pattern_members_faces_are_witnessed_where_each_stands() {
    let tol = Tol::witness();
    let (mut session, index, drawn, _) = member_scene(tol);
    let (second, third) = (member_face(&index, drawn, 1), member_face(&index, drawn, 2));
    let requirement = add(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Face(second.clone()),
            b: AssertedSeat::Face(third.clone()),
            claim: viewer::session::AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.2))),
        },
    );
    session.pump();
    assert!(
        matches!(
            cleared(&session, requirement).answer,
            Certified::Answered(ClearanceOutcome::Violated(_))
        ),
        "the premise: two members are nearer than 200 mm"
    );
    let index = picture_index(&session, tol);
    let (lit, leg) = marked(&session, &index, requirement);
    assert_eq!(
        lit,
        [
            index.ids_of_target(&second)[0],
            index.ids_of_target(&third)[0]
        ],
        "both picked faces are lit"
    );
    let y = |end: [f32; 3]| f64::from(end[1]);
    assert!(
        (0.05 - 1e-6..=0.07 + 1e-6).contains(&y(leg[0]))
            && (0.10 - 1e-6..=0.12 + 1e-6).contains(&y(leg[1])),
        "the leg runs from the second member to the third: {leg:?}"
    );
}

/// **A variable a clearance bound reads focuses nothing**: an assertion
/// moves no geometry, so selecting the variable its bound slot reads
/// lights up no patch, not even through the assertion's seats
/// (`marks::drives`).
///
/// Red if `drives` counts an assertion's bound slots: the seats'
/// ancestry is then marked.
#[test]
fn a_variable_a_clearance_bound_reads_focuses_nothing() {
    use pncad::document::{BoundEnd, SlotId};
    let tol = Tol::witness();
    let (mut session, left, right) = scene(tol, None);
    let id = add(
        &mut session,
        requirement(left, right, ClearanceBounds::AtLeast(len(0.0))),
    );
    let declared = session.perform(SessionOp::DeclareVar {
        name: pncad::document::VarName::new("gap").expect("a name"),
        value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, 0.005),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    let written = session.perform(SessionOp::SetSlotExpression {
        node: id,
        slot: SlotId::ClearanceBound(BoundEnd::Low),
        text: "gap".to_owned(),
    });
    assert!(written.refusal.is_none(), "{:?}", written.refusal);
    session.pump();
    let index = crate::common::index_of(
        &session,
        viewer::scene::DisplayTolerance::new(0.0005).expect("a tolerance"),
    );
    let gap = session.committed_doc().var_named("gap").expect("declared");
    let focus = viewer::marks::focus(
        &index,
        session.doc(),
        &viewer::session::Selection::Variable(gap),
    );
    assert!(
        focus.is_empty(),
        "the bound's variable moves nothing: {focus:?}"
    );
}

/// **A bound that does not evaluate names its own slot**: each shape's
/// each end, with `1 mm / z` at `z = 0` written there, fails the
/// requirement with `NodeErrorKind::Expr` at that end's
/// `SlotId::ClearanceBound`, a band's upper end at `High`.
///
/// Red if the fault names another end, or is no slot fault.
#[test]
fn a_bound_that_does_not_evaluate_names_its_own_end() {
    use pncad::document::{BoundEnd, NodeErrorKind, SlotId};
    let tol = Tol::witness();
    let band = || ClearanceBounds::Within {
        lo: len(0.001),
        hi: len(0.001),
    };
    for (bounds, end) in [
        (ClearanceBounds::AtLeast(len(0.001)), BoundEnd::Low),
        (ClearanceBounds::AtMost(len(0.001)), BoundEnd::High),
        (ClearanceBounds::Equal(len(0.001)), BoundEnd::Low),
        (band(), BoundEnd::Low),
        (band(), BoundEnd::High),
    ] {
        let choice = bounds.shape();
        let (mut session, left, right) = scene(tol, None);
        let id = add(&mut session, requirement(left, right, bounds));
        let declared = session.perform(SessionOp::DeclareVar {
            name: pncad::document::VarName::new("z").expect("a name"),
            value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Scalar, 0.0),
        });
        assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
        let written = session.perform(SessionOp::SetSlotExpression {
            node: id,
            slot: SlotId::ClearanceBound(end),
            text: "1 mm / z".to_owned(),
        });
        assert!(written.refusal.is_none(), "{:?}", written.refusal);
        session.pump();
        let eval = session.evaluation().expect("landed");
        assert!(
            matches!(
                eval.usable(id),
                Err(pncad::document::NodeStanding::Failed { .. })
            ),
            "the bound fails"
        );
        let error = eval.node_error(id).expect("the bound fails");
        assert!(
            matches!(&error.kind, NodeErrorKind::Expr { slot, .. } if *slot == SlotId::ClearanceBound(end)),
            "{choice:?} {end:?}: {:?}",
            error.kind
        );
    }
}
