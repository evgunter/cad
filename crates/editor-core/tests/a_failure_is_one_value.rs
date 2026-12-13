//! **A node's failure is one value** (GUI-DESIGN G6): its headline in
//! the decision's lever, its account, its levers resolved to what they
//! edit, and its quantities told in the unit the author wrote
//! (geom-core README, "A number told to a person").

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, FailureLever, Formula,
    LoopProgram, Node, NodeError, NodeResult, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, SlotId, Speaker, apply, evaluate,
};
use geom_core::{Notation, Tol};

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn mint(doc: &ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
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

fn mm(x: f64) -> Formula {
    Formula::length_in(x, quantity::MM).unwrap()
}

fn failed(ev: &Evaluation<f64>, node: RecipeNodeId) -> &NodeError {
    match ev.nodes.get(&node) {
        Some(NodeResult::Failed(e)) => e,
        other => panic!("expected a failure, got {other:?}"),
    }
}

/// An 80 × 50 × 10 mm plate, written in millimetres, one vertical edge
/// filleted at `radius` mm: the plate's first wall is 80 mm long and its
/// last 50 mm, and the edge between them is the one filleted.
fn plate(radius: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("failure-one-value"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Rectangle {
                centre: [mm(40.0), mm(25.0)],
                width: mm(80.0),
                height: mm(50.0),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(10.0),
        },
    );
    let ev = eval(&doc);
    let lateral = editor_core::all_edges(&ev, extrude)
        .into_iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("the plate has a vertical edge");
    mint(&doc, Node::fillet(extrude, mm(radius), vec![lateral]))
}

/// **The oversized fillet reads in millimetres, in its radius's own
/// terms, with the size that fits stated on the radius lever** — not
/// "0.05 m apart", and not "reduce the blend size" with no size.
#[test]
fn an_oversized_fillet_says_its_setback_against_the_face_in_the_radius_unit() {
    let (doc, fillet) = plate(60.0);
    let ev = eval(&doc);
    let failure = failed(&ev, fillet).failure(&doc, Speaker::of(&doc));
    let notation = failure.notation(Notation::DEFAULT);
    assert_eq!(
        notation.length,
        quantity::MM,
        "the failure is told in the radius's written unit, not the working notation's metres"
    );
    assert_eq!(
        failure.headline(Notation::DEFAULT).to_string(),
        "the 60 mm setback does not fit across this face, 50 mm wide",
        "the headline compares the setback against the face in the radius's unit"
    );
    let account = failure
        .account(Notation::DEFAULT)
        .expect("the clearance decision writes its account");
    assert!(
        account.to_string().contains("are 50 mm apart") && !account.to_string().contains(" m "),
        "the account's numbers are told in mm too: {account}"
    );
    let Some(FailureLever::Slot {
        node,
        slot: SlotId::Radius,
        under: Some(under),
    }) = failure.levers.first()
    else {
        panic!(
            "the first lever is the fillet's radius with the size that fits: {:?}",
            failure.levers
        );
    };
    assert_eq!(*node, fillet, "the lever edits the fillet's own slot");
    assert_eq!(
        geom_core::Tell::told_in(under, notation).to_string(),
        "50 mm",
        "a radius under 50 mm clears the 50 mm face"
    );
    let (under_doc, under_fillet) = plate(49.0);
    assert!(
        matches!(
            eval(&under_doc).nodes.get(&under_fillet),
            Some(NodeResult::Ok(_))
        ),
        "the bound is one a radius under it passes: a 49 mm fillet on the plate builds"
    );
    assert_eq!(
        failure.line.to_string().matches("Extrude").count(),
        0,
        "the value spells no site address of its own; the site lines say it: {}",
        failure.line
    );
    let whole = failed(&ev, fillet).spoken(&doc, &ev).to_string();
    assert!(
        whole.contains("refused at "),
        "a text door, which draws no site lines, still says where: {whole}"
    );
}

/// **The working notation stands where nothing was written in a unit**:
/// a fillet whose values were all written in metres reads in metres,
/// and a reader who works in inches still reads the author's mm.
#[test]
fn the_unit_rule_reads_the_lever_slot_first_and_the_working_notation_last() {
    let (doc, fillet) = plate(60.0);
    let ev = eval(&doc);
    let inches = Notation {
        length: quantity::IN,
        ..Notation::DEFAULT
    };
    let failure = failed(&ev, fillet).failure(&doc, Speaker::of(&doc));
    let notation = failure.notation(inches);
    assert_eq!(
        notation.length,
        quantity::MM,
        "the radius's mm stands over the reader's inches"
    );
    assert_eq!(
        notation.angle, inches.angle,
        "no angle is written, so the working notation's angle unit stands"
    );
    let whole = failed(&ev, fillet).spoken(&doc, &ev);
    assert!(
        whole.to_string().contains("0.05 m apart"),
        "the flattened sentence, read by no one in particular, is canonical: {whole}"
    );
    assert!(
        whole.told_in(notation).to_string().contains("50 mm apart"),
        "the same sentence told in the failure's notation reads mm: {whole}"
    );
}

/// **A profile junction that turns straight back is offered the cusp it
/// would declare**, at the step the kernel names.
#[test]
fn a_reversing_junction_offers_to_declare_its_cusp() {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("failure-cusp"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::At([mm(0.0), mm(0.0)]),
                ProgramStep::LineTo(ProgramTarget::Point([mm(10.0), mm(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(5.0)])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let ev = eval(&doc);
    let error = failed(&ev, profile);
    let failure = error.failure(&doc, Speaker::of(&doc));
    assert!(
        failure.account.is_some(),
        "the cusp decision writes its story apart: {failure:?} from {error:?}"
    );
    assert_eq!(
        failure.levers.first(),
        Some(&FailureLever::DeclareCusp {
            profile,
            loop_: 0,
            step: 2,
        }),
        "the cusp is declared before the step that reverses: {failure:?}"
    );
}

// ===== review probes (PR 9168 reviewer, uncommitted) =====

fn chain(points: &[[f64; 2]]) -> LoopProgram<Formula> {
    let mut steps = vec![ProgramStep::At([mm(points[0][0]), mm(points[0][1])])];
    for p in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point([mm(p[0]), mm(p[1])])));
    }
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    LoopProgram::Chain(steps)
}

fn prism(loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId, Vec<editor_core::StableName>) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("review-probe"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![loop_],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(10.0),
        },
    );
    let ev = eval(&doc);
    let laterals = editor_core::all_edges(&ev, extrude)
        .into_iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
        .collect();
    (doc, extrude, laterals)
}

/// What a blend at `size` mm on `edges` says, and whether the stated
/// bound holds: `(headline, bound_mm, verdict just under the bound)`.
fn probe(
    base: &ProfileDoc,
    extrude: RecipeNodeId,
    edges: Vec<editor_core::StableName>,
    size: f64,
    chamfer: bool,
) -> String {
    let make = |s: f64| {
        if chamfer {
            Node::chamfer(extrude, mm(s), edges.clone())
        } else {
            Node::fillet(extrude, mm(s), edges.clone())
        }
    };
    let (doc, node) = mint(base, make(size));
    let ev = eval(&doc);
    let Some(NodeResult::Failed(error)) = ev.nodes.get(&node) else {
        return format!("size {size}: builds");
    };
    let failure = error.failure(&doc, Speaker::of(&doc));
    let notation = failure.notation(Notation::DEFAULT);
    let mut out = format!(
        "size {size}: LINE[{}] WHY[{:?}] LEVERS[{:?}]",
        failure.line(Notation::DEFAULT),
        failure.account(Notation::DEFAULT).map(|a| a.to_string()),
        failure.levers.iter().map(FailureLever::words).collect::<Vec<_>>()
    );
    if let Some(FailureLever::Slot { under: Some(under), .. }) = failure.levers.first() {
        let told = geom_core::Tell::told_in(under, notation).to_string();
        let bound: f64 = told.trim_end_matches(" mm").parse().unwrap_or(f64::NAN);
        for frac in [0.999, 0.98] {
            let (d2, n2) = mint(base, make(bound * frac));
            let ev2 = eval(&d2);
            let verdict = match ev2.nodes.get(&n2) {
                Some(NodeResult::Ok(_)) => "BUILDS".to_owned(),
                Some(NodeResult::Failed(e)) => {
                    format!("FAILS: {}", e.failure(&d2, Speaker::of(&d2)).line(Notation::DEFAULT))
                }
                other => format!("{other:?}"),
            };
            out.push_str(&format!("\n      BOUND {told}; at {:.4} -> {verdict}", bound * frac));
        }
    }
    out
}

#[test]
fn review_probe_bounds_on_the_plate() {
    let (doc, extrude, laterals) = prism(LoopProgram::Rectangle {
        centre: [mm(40.0), mm(25.0)],
        width: mm(80.0),
        height: mm(50.0),
    });
    for chamfer in [false, true] {
        for size in [50.0, 50.5, 60.0, 79.0, 81.0, 90.0, 200.0] {
            println!(
                "PLATE chamfer={chamfer} {}",
                probe(&doc, extrude, vec![laterals[0].clone()], size, chamfer)
            );
        }
    }
    // two edges at one face's two ends
    for i in 1..laterals.len() {
        println!(
            "PLATE two edges 0,{i} r=30: {}",
            probe(&doc, extrude, vec![laterals[0].clone(), laterals[i].clone()], 30.0, false)
        );
        println!(
            "PLATE two edges 0,{i} r=45: {}",
            probe(&doc, extrude, vec![laterals[0].clone(), laterals[i].clone()], 45.0, false)
        );
    }
}

#[test]
fn review_probe_bounds_on_a_parallelogram() {
    // 80 and 50 sides, 60 and 120 degree corners.
    let (doc, extrude, laterals) = prism(chain(&[
        [0.0, 0.0],
        [80.0, 0.0],
        [105.0, 43.301_270_189],
        [25.0, 43.301_270_189],
    ]));
    for (i, edge) in laterals.iter().enumerate() {
        for chamfer in [false, true] {
            for size in [20.0, 30.0, 40.0, 60.0, 100.0, 150.0] {
                println!(
                    "PARA edge {i} chamfer={chamfer} {}",
                    probe(&doc, extrude, vec![edge.clone()], size, chamfer)
                );
            }
        }
    }
}

#[test]
fn review_probe_other_failures_words() {
    // extrude distance 0, written in mm
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("review-probe-2"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Rectangle {
                centre: [mm(40.0), mm(25.0)],
                width: mm(80.0),
                height: mm(50.0),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(0.0),
        },
    );
    let ev = eval(&doc);
    let f = failed(&ev, extrude).failure(&doc, Speaker::of(&doc));
    println!("EXTRUDE0 LINE[{}] levers {:?}", f.line(Notation::DEFAULT), f.levers);
    // cusp: the whole value
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("failure-cusp"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::At([mm(0.0), mm(0.0)]),
                ProgramStep::LineTo(ProgramTarget::Point([mm(10.0), mm(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(5.0)])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let ev = eval(&doc);
    let e = failed(&ev, profile);
    let f = e.failure(&doc, Speaker::of(&doc));
    println!(
        "CUSP LINE[{}] WHY[{:?}] levers {:?} site {:?} SPOKEN[{}]",
        f.line(Notation::DEFAULT),
        f.account(Notation::DEFAULT).map(|a| a.to_string()),
        f.levers,
        e.kind.site(),
        e.spoken(&doc, &ev)
    );
}

/// REVIEW (fails at 76cf6b9f72): a size just under the stated bound
/// passes the clearance decision. On the parallelogram's obtuse corner
/// both walls fail and the bound is the first failing pair's.
#[test]
fn review_a_size_just_under_the_stated_bound_passes() {
    let (doc, extrude, laterals) = prism(chain(&[
        [0.0, 0.0],
        [80.0, 0.0],
        [105.0, 43.301_270_189],
        [25.0, 43.301_270_189],
    ]));
    for chamfer in [false, true] {
        let said = probe(&doc, extrude, vec![laterals[1].clone()], 150.0, chamfer);
        assert!(said.contains("BOUND"), "the premise: a bound is stated: {said}");
        assert!(!said.contains("FAILS"), "just under the stated bound still fails: {said}");
    }
}
