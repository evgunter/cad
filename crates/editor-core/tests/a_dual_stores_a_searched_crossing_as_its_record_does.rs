//! **A dual build stores a searched crossing as its record does**
//! (`geom_brep::curve_face::StoresCrossing`, DUAL-DESIGN DL3): a
//! document whose build stores a crossing a search proposed, evaluated
//! at `f64` of record and at `Dual64` bound to it, the torus's tube
//! radius `r` its variable.
//!
//! The document draws a profile on a plane turned off a ring torus's
//! axis and runs an arc about a centre to where it leaves the tube's
//! trace: the circle against the torus is a bisected conic, so the
//! crossing is a proposal, stored through the door by the trace
//! (`topo::boolean::trace`'s `meetings`), and the profile's extrusion
//! holds it as a vertex.
//!
//! What a document shows of a stored crossing, and this row compares:
//!
//! - **the admission**: the dual admits the crossing where its record
//!   does, by the base's side of its door (`geom_brep::StoredRootRead::ConicOn`, in the
//!   node's verdict log);
//! - **the value**: the extrusion's copy-out stores the record's numbers
//!   bit for bit;
//! - **the tangent**: each vertex's derivative by `r` is the `f64`
//!   builds' central difference over `r ± 10⁻⁶`. The crossing's vertex
//!   moves with `r` only through the stored parameter's tangent, so a
//!   tangent of the wrong size or sign moves it wrongly.
//!
//! What it does not show: the reach. No body holds a crossing's reach,
//! and the trace reads none past the admission (it places a traced step
//! by its parameter alone); the one caller that places a crossing by its
//! reach, the boolean's reduce, is not reached at a dual by a document
//! (`work/dualfinish/no-dual-corpus-document-stores-a-searched-crossing-at-a-dual.md`).
//! Nor can a document plant a candidate its base refuses: a refusal of
//! the record's fails the record's node, and the dual is refused there
//! before it runs. Those are geom-brep's `curve_face::store_rows`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

use editor_core::test_support::evaluate;
use editor_core::test_support::evaluate_recorded;
use editor_core::{
    CancelToken, Dimension, DocEdit, DrawnOn, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, RecipeNodeId, TraceCrossing, TracePassage, ValuePayload, VarName,
};
use geom_core::{ArcSweep, Dual64, Tol};

use crate::fixture::{self, len, len2};

/// The admission a conic's bisected root is stored by.
const ADMITTED: geom_core::Predicate = geom_brep::StoredRootRead::ConicOn.erased();

/// The tube's radius.
const R: f64 = 0.5;

/// The variable's name.
fn r() -> VarName {
    VarName::new("r").expect("a name")
}

/// A ring torus (major radius 2, tube radius the variable `r` at
/// `radius`, axis `z`), a profile drawn on a plane through its centre
/// turned 0.3 rad about `x`, running from the tube's centre circle about
/// `(−2.3, 0)` until it leaves the tube, then home, and the profile's
/// extrusion: the document and the extrusion.
fn document(radius: f64) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-dual-stores-a-searched-crossing", Tol::witness());
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: r(),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, radius)),
        },
    );
    let (doc, ring) = fixture::insert(
        doc,
        Node::Tube {
            major_radius: len(2.0),
            window: editor_core::TubeWindow::Full,
            minor_radius: Formula::named(r(), Dimension::Length),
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
        ProgramStep::Start(len2([-2.0, 0.0]).into()),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: [len(-2.3), len(0.0)].into(),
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
            loops: vec![LoopProgram::Chain(steps).into()],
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
            slide: editor_core::straight(),
        },
    )
}

/// The body `node` built, in its space.
fn body<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> topo::Body<T> {
    match ev.usable(node) {
        Ok(v) => match &v.payload {
            ValuePayload::Body(b) => fixture::in_space(b),
            other => panic!("the extrusion's payload: {other:?}"),
        },
        other => panic!("the extrusion builds: {other:?}"),
    }
}

/// `node`'s vertices' points.
fn points<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<[T; 3]> {
    let body = body(ev, node);
    body.vertices()
        .map(|(v, _)| {
            let p = topo::readback::vertex_point(&body, v).expect("a live vertex");
            [p.x, p.y, p.z]
        })
        .collect()
}

/// Every node's admissions of a stored crossing, in the evaluation's
/// order.
fn admissions<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
) -> Vec<(RecipeNodeId, Vec<geom_core::Sign>)> {
    ev.order
        .iter()
        .map(|id| {
            let log = ev
                .stand(*id)
                .map(editor_core::Stand::verdicts)
                .unwrap_or_else(|standing| panic!("{id:?} builds: {standing:?}"));
            let admitted = log.iter().filter(|v| v.predicate == ADMITTED);
            (*id, admitted.map(|v| v.sign).collect())
        })
        .collect()
}

/// The `f64` build of the document at `radius`, of record.
fn of_record(radius: f64) -> (ProfileDoc, RecipeNodeId, Evaluation<f64>) {
    let (doc, extrusion) = document(radius);
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default().of_record(),
        Tol::witness(),
    );
    (doc, extrusion, ev)
}

#[test]
fn a_dual_stores_a_searched_crossing_with_its_records_bits_tangent_and_admissions() {
    let tol = Tol::witness();
    let (doc, extrusion, record) = of_record(R);
    let seeded = EvalOptions {
        seeding: editor_core::Seeding::one(doc.var_named("r").expect("the variable")),
        ..EvalOptions::default()
    };
    let dual: Evaluation<Dual64> =
        evaluate_recorded(&doc, None, &record, &CancelToken::new(), &seeded, tol);

    // A profile's first pass runs at `f64` inside every evaluation and
    // its lane pass at the evaluation's scalar (`editor_core::eval::ProfileLane`),
    // so at the dual each traced crossing is admitted twice: as the
    // record admits it, and again by the base's side of the dual's door.
    let (ours, theirs) = (admissions(&dual), admissions(&record));
    let admitted = theirs.iter().map(|(_, log)| log.len()).sum::<usize>();
    assert!(
        admitted >= 1,
        "the record admits the traced crossing: {theirs:?}"
    );
    let twice: Vec<_> = theirs
        .iter()
        .map(|(id, log)| (*id, log.iter().chain(log).copied().collect::<Vec<_>>()))
        .collect();
    assert_eq!(
        ours, twice,
        "the dual admits each crossing as its record does, in its first pass and at its own \
         scalar"
    );

    let copy = topo::copy_out::copied_out(&body(&dual, extrusion), tol)
        .unwrap_or_else(|e| panic!("the copy-out refused: {e:?}"));
    let own = topo::copy_out::copied_out(&body(&record, extrusion), tol)
        .unwrap_or_else(|e| panic!("the record's copy refused: {e:?}"));
    let differ = topo::copy_out::stored_differences(&copy, &own);
    assert!(
        differ.is_empty(),
        "the dual stores other numbers than its record: {differ:?}"
    );

    // Each dual vertex is matched to the `f64` builds' nearest vertex at
    // `r ± δ`: a vertex moves by about `δ` times its derivative there, a
    // micrometre, and the extrusion's vertices lie a tenth of a metre and
    // more apart, so the nearest is its own.
    let delta = 1e-6;
    let (up, down) = (of_record(R + delta), of_record(R - delta));
    let (up, down) = (points(&up.2, up.1), points(&down.2, down.1));
    let nearest = |at: [f64; 3], among: &[[f64; 3]]| {
        let d = |q: &[f64; 3]| (0..3).map(|i| (q[i] - at[i]).powi(2)).sum::<f64>();
        *among
            .iter()
            .min_by(|a, b| d(a).total_cmp(&d(b)))
            .expect("a vertex")
    };
    let read: Vec<_> = points(&dual, extrusion)
        .into_iter()
        .map(|p| {
            let at = p.map(|x| x.value);
            let (hi, lo) = (nearest(at, &up), nearest(at, &down));
            let difference: [f64; 3] = core::array::from_fn(|i| (hi[i] - lo[i]) / (2.0 * delta));
            (at, p.map(|x| x.deriv), difference)
        })
        .collect();
    // Held relative to the largest rate the row compares: the central
    // difference is off by `O(δ²)` in its third derivative and by the
    // builds' rounding over `δ`, both far below a millionth of it.
    let scale = read
        .iter()
        .flat_map(|(_, _, d)| d.iter().map(|x| x.abs()))
        .fold(0.0_f64, f64::max);
    assert!(scale > 0.1, "the crossing moves with r: {scale}");
    for (at, derivative, difference) in &read {
        for i in 0..3 {
            assert!(
                (derivative[i] - difference[i]).abs() <= 1e-6 * scale,
                "the vertex at {at:?}, coordinate {i}: its derivative by r {} against the \
                 central difference {}, the row's largest rate {scale}",
                derivative[i],
                difference[i]
            );
        }
    }
    let moved = read
        .iter()
        .filter(|(_, d, _)| d.iter().any(|x| x.abs() > 0.1 * scale))
        .count();
    assert!(
        moved >= 2,
        "the crossing's vertices move with r: {moved} vertices move"
    );
}
