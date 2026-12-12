//! **A dual build stores a searched crossing as its record does**
//! (`geom_brep::curve_face::StoresCrossing`, DUAL-DESIGN DL3): a
//! document whose build stores a crossing a search proposed, evaluated
//! at `f64` of record and at `Dual64` bound to it.
//!
//! The document draws a profile on a plane turned off a ring torus's
//! axis and runs an arc about a centre to where it leaves the tube's
//! trace: the circle against the torus is a bisected conic, so the
//! crossing is a proposal, stored through the door by the trace
//! (`topo::boolean::trace`'s `meetings`), and the profile's extrusion
//! holds it as a vertex.
//!
//! The dual admits the crossing where its record does, by the base's
//! side of its door (`conic_stored_root_on`, in the node's verdict log),
//! and its extrusion's copy-out stores the record's numbers bit for bit.
//! A body holds no crossing's reach: the trace states none for a
//! bisected conic (`Candidates::Unbounded`), so there is no reach to
//! hold against the record's here, and the reach a dual keeps is pinned
//! in geom-brep's `curve_face::store_rows`. Red with a dual side that
//! keeps the candidate without its base's check (its own admissions are
//! missing), or that stores a value other than the base's.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

use editor_core::{
    CancelToken, DrawnOn, EvalOptions, Evaluation, LoopProgram, Node, NodeResult, Operand,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    TraceCrossing, TracePassage, ValuePayload, evaluate, evaluate_recorded,
};
use geom_core::{ArcSweep, Dual64, Tol};

use crate::fixture::{self, len, len2};

/// The admission a conic's bisected root is stored by.
const ADMITTED: &str = "conic_stored_root_on";

/// A ring torus (major radius 2, tube 0.5, axis `z`), a profile drawn on
/// a plane through its centre turned 0.3 rad about `x`, running from the
/// tube's centre circle about `(−2.3, 0)` until it leaves the tube, then
/// home, and the profile's extrusion: the document and the extrusion.
fn document() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-dual-stores-a-searched-crossing", Tol::witness());
    let (doc, ring) = fixture::insert(
        doc,
        Node::Tube {
            major_radius: len(2.0),
            window: editor_core::TubeWindow::Full,
            minor_radius: len(0.5),
        },
    );
    let record = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let tube = editor_core::all_faces(&record, ring)
        .into_iter()
        .find(|n| editor_core::face_carrier_kind(&record, ring, n) == Ok(geom::SurfaceKind::Torus))
        .expect("the tube's face");
    let tilt: f64 = 0.3;
    let at = editor_core::test_support::axes_at(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, tilt.cos(), tilt.sin()],
    );
    let frame =
        editor_core::test_support::frame_on(&doc, &Operand::output(ring, 0), &at, Tol::witness());
    let steps = vec![
        ProgramStep::At(len2([-2.0, 0.0])),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: [len(-2.3), len(0.0)],
            winding: ArcSweep::Ccw,
            target: ProgramTarget::OnTrace {
                face: 0,
                crossing: TraceCrossing::first(TracePassage::Leave),
            },
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame,
                faces: vec![Operand::select(Operand::output(ring, 0), vec![tube])],
            }),
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.125),
        },
    )
}

/// The body `node` built.
fn body<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> &topo::Body<T> {
    match ev.nodes.get(&node) {
        Some(NodeResult::Ok(v)) => match &v.payload {
            ValuePayload::Body(b) => b.body(),
            other => panic!("the extrusion's payload: {other:?}"),
        },
        other => panic!("the extrusion builds: {other:?}"),
    }
}

/// Every node's admissions of a stored crossing, in the evaluation's
/// order.
fn admissions<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
) -> Vec<(RecipeNodeId, Vec<geom_core::Sign>)> {
    ev.order
        .iter()
        .map(|id| {
            let log = ev.nodes[id]
                .verdicts()
                .unwrap_or_else(|| panic!("{id:?} builds: {:?}", ev.nodes[id]));
            let admitted = log.iter().filter(|v| v.predicate == ADMITTED);
            (*id, admitted.map(|v| v.sign).collect())
        })
        .collect()
}

#[test]
fn a_dual_stores_a_searched_crossing_with_its_records_bits_and_decisions() {
    let tol = Tol::witness();
    let (doc, extrusion) = document();
    let record = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default().of_record(),
        tol,
    );
    let dual: Evaluation<Dual64> = evaluate_recorded(
        &doc,
        None,
        &record,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let (ours, theirs) = (admissions(&dual), admissions(&record));
    let admitted = theirs.iter().map(|(_, log)| log.len()).sum::<usize>();
    assert!(
        admitted >= 1,
        "the record admits the traced crossing: {theirs:?}"
    );
    // A profile's first pass runs at `f64` inside every evaluation and
    // its lane pass at the evaluation's scalar (`editor_core::ProfileLane`),
    // so at the dual each traced crossing is admitted twice: as the
    // record admits it, and again by the base's side of the dual's door.
    let twice: Vec<_> = theirs
        .iter()
        .map(|(id, log)| (*id, log.iter().chain(log).copied().collect::<Vec<_>>()))
        .collect();
    assert_eq!(
        ours, twice,
        "the dual admits each crossing as its record does, in its first pass and at its own \
         scalar"
    );
    let copy = topo::copy_out::copied_out(body(&dual, extrusion), tol)
        .unwrap_or_else(|e| panic!("the copy-out refused: {e:?}"));
    let own = topo::copy_out::copied_out(body(&record, extrusion), tol)
        .unwrap_or_else(|e| panic!("the record's copy refused: {e:?}"));
    let differ = topo::copy_out::stored_differences(&copy, &own);
    assert!(
        differ.is_empty(),
        "the dual stores other numbers than its record: {differ:?}"
    );
}
