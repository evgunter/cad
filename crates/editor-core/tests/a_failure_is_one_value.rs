//! **A node's failure is one value** (GUI-DESIGN G6): its headline in
//! the decision's lever, its account, its levers resolved to what they
//! edit, and its quantities told in the unit the author wrote
//! (geom-core README, "A number told to a person").

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::test_support::evaluate;
use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, FailureLever, Formula,
    LoopEntry, LoopProgram, Node, NodeError, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, SlotId, Speaker, apply,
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
    crate::fixture::own_failure(ev, node)
        .unwrap_or_else(|| panic!("expected a failure, got {:?}", ev.stand(node)))
}

/// An 80 × 50 × 10 mm plate, written in millimetres, one vertical edge
/// filleted at `radius` mm: the plate's first wall is 80 mm long and its
/// last 50 mm, and the edge between them is the one filleted.
fn plate(radius: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("failure-one-value"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Rectangle {
                    centre: [mm(40.0), mm(25.0)].into(),
                    width: mm(80.0),
                    height: mm(50.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(10.0),
            slide: editor_core::straight(),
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
        "a 60 mm blend does not fit in the 50 mm between this face's edges",
        "the headline leads with the radius typed, against the room, in the radius's unit"
    );
    let account = failure
        .account(Notation::DEFAULT)
        .expect("the clearance decision writes its account");
    assert!(
        account.to_string().contains("more than the 50 mm between")
            && !account.to_string().contains(" m "),
        "the account's numbers are told in mm too: {account}"
    );
    let Some(FailureLever::Slot {
        node,
        slot: SlotId::Radius,
        label,
        builds: Some(builds),
    }) = failure.levers.first()
    else {
        panic!(
            "the first lever is the fillet's radius with a size that builds: {:?}",
            failure.levers
        );
    };
    assert_eq!(label, "radius", "as its field is labelled");
    assert_eq!(*node, fillet, "the lever edits the fillet's own slot");
    // The margin decides positive only past the band's escalation
    // threshold, so the size the door built is a hair under the 50 mm of
    // room, three figures of the unit rounded down.
    assert_eq!(
        geom_core::Tell::told_in(builds, notation).to_string(),
        "49.9 mm",
        "the size stated is the one the door built under the 50 mm face"
    );
    let (built_doc, built_fillet) = plate(49.9);
    assert!(
        eval(&built_doc).usable(built_fillet).is_ok(),
        "the size stated builds as told: a 49.9 mm fillet on the plate"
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
        whole.to_string().contains("0.05 m between"),
        "the flattened sentence, read by no one in particular, is canonical: {whole}"
    );
    assert!(
        whole
            .told_in(notation)
            .to_string()
            .contains("50 mm between"),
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
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start([mm(0.0), mm(0.0)].into()),
                    ProgramStep::LineTo(ProgramTarget::Point([mm(10.0), mm(0.0)].into())),
                    ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(0.0)].into())),
                    ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(5.0)].into())),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])
                .into(),
            ],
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

fn chain(points: &[[f64; 2]]) -> LoopProgram<Formula> {
    let mut steps = vec![ProgramStep::Start(
        [mm(points[0][0]), mm(points[0][1])].into(),
    )];
    for p in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point(
            [mm(p[0]), mm(p[1])].into(),
        )));
    }
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    LoopProgram::Chain(steps)
}

/// An 80 × 50 mm parallelogram (60° and 120° corners) extruded 10 mm,
/// and its vertical edges.
fn parallelogram() -> (ProfileDoc, RecipeNodeId, Vec<editor_core::StableName>) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("failure-parallelogram"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![
                chain(&[
                    [0.0, 0.0],
                    [80.0, 0.0],
                    [105.0, 43.301_270_189],
                    [25.0, 43.301_270_189],
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(10.0),
            slide: editor_core::straight(),
        },
    );
    let ev = eval(&doc);
    let laterals = editor_core::all_edges(&ev, extrude)
        .into_iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
        .collect();
    (doc, extrude, laterals)
}

/// A blend of `size` mm on `edge`, a fillet or a chamfer, evaluated:
/// its failure, if it failed.
fn blended(
    base: &ProfileDoc,
    extrude: RecipeNodeId,
    edge: &editor_core::StableName,
    size: f64,
    chamfer: bool,
) -> Option<(ProfileDoc, NodeError)> {
    let node = if chamfer {
        Node::chamfer(extrude, mm(size), vec![edge.clone()])
    } else {
        Node::fillet(extrude, mm(size), vec![edge.clone()])
    };
    let (doc, node) = mint(base, node);
    crate::fixture::own_failure(&eval(&doc), node).map(|error| (doc.clone(), error.clone()))
}

/// **The size stated is the whole decision's**: on the parallelogram's
/// obtuse corner both walls fail, and the size the failure states
/// builds as told, where the first failing pair's bound alone did not;
/// it is three figures, not float noise. For the fillet and the
/// chamfer. (A point says nothing of the sizes above it, so nothing is
/// asserted of them.)
#[test]
fn a_size_just_under_the_stated_bound_passes_on_a_parallelogram() {
    let (doc, extrude, laterals) = parallelogram();
    for chamfer in [false, true] {
        let edge = &laterals[1];
        let (failed_doc, error) = blended(&doc, extrude, edge, 150.0, chamfer)
            .expect("the premise: a 150 mm blend on the obtuse corner fails");
        let failure = error.failure(&failed_doc, Speaker::of(&failed_doc));
        let Some(FailureLever::Slot {
            builds: Some(builds),
            ..
        }) = failure.levers.first()
        else {
            panic!("chamfer={chamfer}: a size is stated: {:?}", failure.levers);
        };
        let told =
            geom_core::Tell::told_in(builds, failure.notation(Notation::DEFAULT)).to_string();
        let size: f64 = told
            .trim_end_matches(" mm")
            .parse()
            .unwrap_or_else(|_| panic!("chamfer={chamfer}: the size reads in mm: {told}"));
        assert!(
            told.trim_end_matches(" mm").len() <= 5,
            "chamfer={chamfer}: the size is three figures, not float noise: {told}"
        );
        if let Some((d, e)) = blended(&doc, extrude, edge, size, chamfer) {
            panic!(
                "chamfer={chamfer}: the stated {told} fails: {}",
                e.failure(&d, Speaker::of(&d)).line(Notation::DEFAULT)
            );
        }
    }
}

// ---------------------------------------------------------------
// A stated size is one the door built: for every refusal that states
// one, that size builds as told, through every decision.
// ---------------------------------------------------------------

fn review_solid(
    tag: &str,
    loops: Vec<LoopEntry<Formula>>,
    height: f64,
) -> (ProfileDoc, RecipeNodeId, Vec<editor_core::StableName>) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive(tag), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(height),
            slide: editor_core::straight(),
        },
    );
    let ev = eval(&doc);
    let edges = editor_core::all_edges(&ev, extrude);
    (doc, extrude, edges)
}

fn review_try(
    base: &ProfileDoc,
    extrude: RecipeNodeId,
    edges: &[editor_core::StableName],
    size: f64,
    chamfer: bool,
) -> Option<(ProfileDoc, NodeError)> {
    let node = if chamfer {
        Node::chamfer(extrude, mm(size), edges.to_vec())
    } else {
        Node::fillet(extrude, mm(size), edges.to_vec())
    };
    let (doc, node) = mint(base, node);
    crate::fixture::own_failure(&eval(&doc), node).map(|error| (doc.clone(), error.clone()))
}

/// Whether `e` is the clearance decision's: its refusal, or the same
/// predicate left undecided in its band.
fn review_is_clearance(e: &NodeError) -> bool {
    matches!(
        &e.kind,
        editor_core::NodeErrorKind::Blend {
            error: sweep::blend::BlendError::FaceClearanceUncertified { .. }
                | sweep::blend::BlendError::Escalated {
                    decision: sweep::blend::BlendDecision::FaceClearance,
                    ..
                },
            ..
        }
    )
}

/// Probes one request: returns (report line, hard violation, soft violation).
fn review_probe(
    label: &str,
    base: &ProfileDoc,
    extrude: RecipeNodeId,
    edges: &[editor_core::StableName],
    size: f64,
    chamfer: bool,
) -> (String, bool, bool) {
    let what = if chamfer { "chamfer" } else { "fillet" };
    let Some((d, e)) = review_try(base, extrude, edges, size, chamfer) else {
        return (format!("{label} {what} {size}: builds"), false, false);
    };
    let failure = e.failure(&d, Speaker::of(&d));
    let n = failure.notation(Notation::DEFAULT);
    let head = failure.headline(n).to_string();
    let bound = failure.levers.iter().find_map(|l| match l {
        FailureLever::Slot {
            builds: Some(builds),
            ..
        } => Some(geom_core::Tell::told_in(builds, n).to_string()),
        _ => None,
    });
    let mut line = format!(
        "{label} {what} {size}: clearance={} | {head} | builds={bound:?}",
        review_is_clearance(&e)
    );
    let (mut hard, mut soft) = (false, false);
    if let Some(b) = bound {
        let b: f64 = b
            .trim_end_matches(" mm")
            .parse()
            .unwrap_or_else(|_| panic!("bound reads mm: {b}"));
        // The size stated, as told: the door says nothing of the sizes
        // under it.
        for k in [1.0] {
            match review_try(base, extrude, edges, b * k, chamfer) {
                None => line.push_str(&format!(" | {k}x builds")),
                Some((d2, e2)) => {
                    let f2 = e2.failure(&d2, Speaker::of(&d2));
                    let n2 = f2.notation(Notation::DEFAULT);
                    let b2 = f2.levers.iter().find_map(|l| match l {
                        FailureLever::Slot {
                            builds: Some(builds),
                            ..
                        } => Some(geom_core::Tell::told_in(builds, n2).to_string()),
                        _ => None,
                    });
                    if review_is_clearance(&e2) {
                        hard = true
                    } else {
                        soft = true
                    }
                    line.push_str(&format!(
                        " | {k}x FAILS clearance={} [{}] builds={b2:?}",
                        review_is_clearance(&e2),
                        f2.headline(n2)
                    ));
                }
            }
        }
    }
    (line, hard, soft)
}

fn review_sweep(
    label: &str,
    base: &ProfileDoc,
    extrude: RecipeNodeId,
    requests: &[Vec<editor_core::StableName>],
    sizes: &[f64],
) -> (usize, usize) {
    let (mut hard, mut soft) = (0, 0);
    for (i, req) in requests.iter().enumerate() {
        for &size in sizes {
            for chamfer in [false, true] {
                let (line, h, s) =
                    review_probe(&format!("{label}#{i}"), base, extrude, req, size, chamfer);
                if h || s || std::env::var_os("REVIEW2_VERBOSE").is_some() {
                    println!("{line}");
                }
                hard += usize::from(h);
                soft += usize::from(s);
            }
        }
    }
    (hard, soft)
}

fn review_rect(w: f64, h: f64) -> LoopProgram<Formula> {
    LoopProgram::Rectangle {
        centre: [mm(w / 2.0), mm(h / 2.0)].into(),
        width: mm(w),
        height: mm(h),
    }
}

#[test]
fn a_bound_holds_on_single_edges_of_a_plate_and_a_parallelogram() {
    let mut total = (0, 0);
    let (doc, ex, edges) = review_solid("r2-plate", vec![review_rect(80.0, 50.0).into()], 10.0);
    let reqs: Vec<_> = edges.iter().map(|e| vec![e.clone()]).collect();
    let r = review_sweep("plate", &doc, ex, &reqs, &[60.0, 90.0, 30.0]);
    total = (total.0 + r.0, total.1 + r.1);
    let (doc, ex, edges) = review_solid(
        "r2-para",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [105.0, 43.301_270_189],
                [25.0, 43.301_270_189],
            ])
            .into(),
        ],
        10.0,
    );
    let reqs: Vec<_> = edges.iter().map(|e| vec![e.clone()]).collect();
    let r = review_sweep("para", &doc, ex, &reqs, &[150.0, 100.0, 60.0, 45.0]);
    total = (total.0 + r.0, total.1 + r.1);
    let (doc, ex, edges) = review_solid(
        "r2-L",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [80.0, 20.0],
                [30.0, 20.0],
                [30.0, 60.0],
                [0.0, 60.0],
            ])
            .into(),
        ],
        40.0,
    );
    let reqs: Vec<_> = edges.iter().map(|e| vec![e.clone()]).collect();
    let r = review_sweep("L", &doc, ex, &reqs, &[70.0, 45.0, 25.0]);
    total = (total.0 + r.0, total.1 + r.1);
    println!("TOTAL hard={} soft={}", total.0, total.1);
    // A range is stated only where every size under it builds: a refusal
    // there by any decision, clearance or another, breaks it.
    assert_eq!(
        total,
        (0, 0),
        "a size under a stated bound was refused (by clearance, by another decision)"
    );
}

#[test]
fn a_bound_holds_on_a_holed_plate() {
    let mut total = (0, 0);
    for (tag, hole) in [
        ("centre", [40.0, 25.0, 5.0]),
        ("near", [40.0, 10.0, 5.0]),
        ("big", [40.0, 25.0, 15.0]),
    ] {
        let (doc, ex, edges) = review_solid(
            &format!("r2-holed-{tag}"),
            vec![
                review_rect(80.0, 50.0).into(),
                LoopProgram::Circle {
                    centre: [mm(hole[0]), mm(hole[1])].into(),
                    radius: mm(hole[2]),
                }
                .into(),
            ],
            100.0,
        );
        let reqs: Vec<_> = edges.iter().map(|e| vec![e.clone()]).collect();
        let r = review_sweep(
            &format!("holed-{tag}"),
            &doc,
            ex,
            &reqs,
            &[60.0, 49.0, 28.0, 12.0, 7.0],
        );
        total = (total.0 + r.0, total.1 + r.1);
    }
    println!("TOTAL hard={} soft={}", total.0, total.1);
    // A range is stated only where every size under it builds: a refusal
    // there by any decision, clearance or another, breaks it.
    assert_eq!(
        total,
        (0, 0),
        "a size under a stated bound was refused (by clearance, by another decision)"
    );
}

#[test]
fn a_bound_holds_on_two_edge_requests() {
    let mut total = (0, 0);
    for (tag, w, h, z) in [("plate", 80.0, 50.0, 10.0), ("long", 120.0, 50.0, 200.0)] {
        let (doc, ex, edges) =
            review_solid(&format!("r2-two-{tag}"), vec![review_rect(w, h).into()], z);
        let mut reqs = Vec::new();
        for i in 0..edges.len() {
            for j in (i + 1)..edges.len() {
                reqs.push(vec![edges[i].clone(), edges[j].clone()]);
            }
        }
        let r = review_sweep(&format!("two-{tag}"), &doc, ex, &reqs, &[60.0, 45.0, 27.0]);
        total = (total.0 + r.0, total.1 + r.1);
    }
    println!("TOTAL hard={} soft={}", total.0, total.1);
    // A range is stated only where every size under it builds: a refusal
    // there by any decision, clearance or another, breaks it.
    assert_eq!(
        total,
        (0, 0),
        "a size under a stated bound was refused (by clearance, by another decision)"
    );
}

/// The size a failure shows builds on its size lever, in mm as told:
/// one size the door built, never a range.
fn review_builds_mm(d: &ProfileDoc, e: &NodeError) -> Option<f64> {
    let failure = e.failure(d, Speaker::of(d));
    let n = failure.notation(Notation::DEFAULT);
    failure.levers.iter().find_map(|l| match l {
        FailureLever::Slot {
            builds: Some(size), ..
        } => {
            let told = geom_core::Tell::told_in(size, n).to_string();
            Some(
                told.trim_end_matches(" mm")
                    .parse()
                    .unwrap_or_else(|_| panic!("mm: {told}")),
            )
        }
        _ => None,
    })
}

/// The 80 x 50 plate, 100 tall, with a 5 mm hole at its middle; every
/// edge filleted and chamfered at 60 mm. The hole's ring is one a larger
/// blend can swallow and a smaller one cross, so the clearance decision
/// does not fall with the size: the refusal states one size the door
/// built, and that size builds, typed back as told.
#[test]
fn a_size_under_the_stated_bound_builds_on_a_holed_plate() {
    let (doc, ex, edges) = review_solid(
        "r2-holed-centre",
        vec![
            review_rect(80.0, 50.0).into(),
            LoopProgram::Circle {
                centre: [mm(40.0), mm(25.0)].into(),
                radius: mm(5.0),
            }
            .into(),
        ],
        100.0,
    );
    let mut stated = 0;
    let mut broken = Vec::new();
    for edge in &edges {
        for chamfer in [false, true] {
            let req = vec![edge.clone()];
            let Some((d, e)) = review_try(&doc, ex, &req, 60.0, chamfer) else {
                continue;
            };
            let Some(size) = review_builds_mm(&d, &e) else {
                continue;
            };
            stated += 1;
            if let Some((d2, e2)) = review_try(&doc, ex, &req, size, chamfer) {
                broken.push(format!(
                    "chamfer={chamfer} {edge:?}: said {size} mm builds, and it is refused: {}",
                    e2.failure(&d2, Speaker::of(&d2)).line(Notation::DEFAULT)
                ));
            }
        }
    }
    assert!(
        stated > 0,
        "the premise: some edge states a size that builds"
    );
    assert!(
        broken.is_empty(),
        "{} breaks over {stated} stated sizes:\n{}",
        broken.len(),
        broken.join("\n")
    );
}

fn review_spike() -> (ProfileDoc, RecipeNodeId, Vec<editor_core::StableName>) {
    review_solid(
        "r2-spike",
        vec![
            chain(&[
                [0.0, 0.0],
                [300.0, 0.0],
                [300.0, 100.0],
                [295.0, 100.0],
                [290.0, 5.0],
                [285.0, 100.0],
                [0.0, 100.0],
            ])
            .into(),
        ],
        100.0,
    )
}

/// The spike of `sweep`'s `a_spike_into_the_strip_refuses_at_the_strip_meter`,
/// in millimetres: where the strip meter itself refuses (a 10 or 8 mm
/// blend along the edge the spike comes within 5 mm of), its bound and
/// its headline hold. The only row that reaches
/// `Room::ToAnotherEdge`.
#[test]
fn the_strip_meters_own_bound_holds_on_a_spike() {
    let (doc, ex, edges) = review_spike();
    let mut seen = 0;
    for (i, edge) in edges.iter().enumerate() {
        for chamfer in [false, true] {
            for size in [10.0, 8.0] {
                let (line, hard, soft) = review_probe(
                    &format!("spike#{i}"),
                    &doc,
                    ex,
                    std::slice::from_ref(edge),
                    size,
                    chamfer,
                );
                if line.contains("another edge") {
                    seen += 1;
                    println!("{line}");
                    // The room is 5 mm; the size built is under it by at
                    // least the band's escalation threshold, so it reads
                    // below 5 mm, and the probe after it is what holds it.
                    let bound: Option<f64> = line
                        .split("builds=Some(\"")
                        .nth(1)
                        .and_then(|rest| rest.split(" mm").next())
                        .and_then(|b| b.parse().ok());
                    assert!(
                        line.contains("does not fit in the 5 mm to another edge of this face")
                            && bound.is_some_and(|b| (4.5..5.0).contains(&b)),
                        "{line}"
                    );
                    assert!(
                        !hard && !soft,
                        "the size the strip meter's refusal states is refused: {line}"
                    );
                }
            }
        }
    }
    assert!(
        seen > 0,
        "the premise: the strip meter refuses somewhere on the spike"
    );
}

/// The same spike, a 40 mm blend: the pairwise screen refuses first, on
/// its sampled gap to the spike (11.18 mm, where the spike's tip is
/// 5 mm away), before the strip meter runs. The size stated is one the
/// strip meter takes too, so it is not refused again by the same
/// `FaceClearanceUncertified`.
#[test]
fn a_size_under_the_pairwise_bound_clears_the_strip_meter_too() {
    let (doc, ex, edges) = review_spike();
    let mut stated = 0;
    let mut broken = Vec::new();
    for (i, edge) in edges.iter().enumerate() {
        for chamfer in [false, true] {
            let (line, hard, _) = review_probe(
                &format!("spike#{i}"),
                &doc,
                ex,
                std::slice::from_ref(edge),
                40.0,
                chamfer,
            );
            stated += usize::from(line.contains("builds=Some"));
            if hard {
                broken.push(line);
            }
        }
    }
    assert!(
        stated > 0,
        "the premise: a 40 mm blend states a size somewhere"
    );
    assert!(
        broken.is_empty(),
        "a size under the stated bound fails the clearance screen again:\n{}",
        broken.join("\n")
    );
}

/// The size a failure's first lever states, in the failure's notation
/// for a reader working in `working`.
fn size_told(doc: &ProfileDoc, e: &NodeError, working: Notation) -> String {
    let failure = e.failure(doc, Speaker::of(doc));
    let n = failure.notation(working);
    let Some(FailureLever::Slot {
        builds: Some(builds),
        ..
    }) = failure.levers.first()
    else {
        panic!("a size: {}", failure.headline(n))
    };
    geom_core::Tell::told_in(builds, n).to_string()
}

/// The number of `told`, held to be three figures at most of `unit`.
fn short_number(told: &str, unit: quantity::LengthUnit) -> f64 {
    let number = told
        .strip_suffix(&format!(" {}", unit.symbol()))
        .unwrap_or_else(|| panic!("in {}: {told}", unit.symbol()));
    let digits = number.replace('.', "");
    assert!(
        digits.trim_matches('0').len() <= 3,
        "a short number: {told}"
    );
    number.parse().unwrap_or_else(|_| panic!("{told}"))
}

/// The parallelogram in mm, each upright filleted too large at a size
/// written in one unit after another: the size the refusal states is told
/// in that unit in three figures at most, types back to the size that was
/// built, and builds. Red in inches where the size is a round number of
/// metres: it read "1.1338582677165354 in".
#[test]
fn a_size_told_in_the_unit_written_is_short_types_back_and_builds() {
    let (doc, ex, edges) = review_solid(
        "r2-inches",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [105.0, 43.301_270_189],
                [25.0, 43.301_270_189],
            ])
            .into(),
        ],
        200.0,
    );
    let mut seen = 0;
    for edge in edges
        .iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
    {
        for (unit, asked) in [
            (quantity::M, 0.1524),
            (quantity::MM, 152.4),
            (quantity::CM, 15.24),
            (quantity::IN, 6.0),
        ] {
            let written = |x: f64| Formula::length_in(x, unit).unwrap();
            let (d, node) = mint(&doc, Node::fillet(ex, written(asked), vec![edge.clone()]));
            let ev = eval(&d);
            let e = failed(&ev, node);
            let told = size_told(&d, e, Notation::DEFAULT);
            let size = short_number(&told, unit);
            let (d2, node2) = mint(&doc, Node::fillet(ex, written(size), vec![edge.clone()]));
            assert!(
                eval(&d2).usable(node2).is_ok(),
                "the stated {told} builds as told"
            );
            // The text of the refusal states the same size, in metres.
            let metres = unit.def().canonical_of_float(size);
            let text = e.to_string();
            assert!(
                text.contains(&format!("{metres} m blend builds")),
                "{told}, {metres} m: {text}"
            );
            seen += 1;
        }
    }
    assert!(seen > 0);
}

/// **A size read from a variable is told in the unit that variable's
/// value is written in**: `r = 6 in`, an upright filleted at `r`, for a
/// reader working in metres. Red where a slot that reads a named variable
/// is taken for one written in no unit: "0.0288 m", and
/// "1.1338582677165354 in" for a reader working in inches.
#[test]
fn a_size_read_from_a_variable_is_told_in_the_variables_unit() {
    let (doc, ex, edges) = review_solid(
        "r2-variable",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [105.0, 43.301_270_189],
                [25.0, 43.301_270_189],
            ])
            .into(),
        ],
        200.0,
    );
    let edge = edges
        .iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("an upright");
    let doc = apply(
        &doc,
        &DocEdit::DeclareVar {
            name: editor_core::VarName::from_static("r"),
            def: editor_core::VarDecl::Free(editor_core::FreeVar::written_length(
                quantity::WrittenLength::in_unit(6.0, quantity::IN),
            )),
        },
        Tol::witness(),
    )
    .expect("r is declared")
    .doc;
    let r = doc.var_named("r").expect("r is declared");
    let radius = Formula::var(r, editor_core::Dimension::Length);
    let (d, node) = mint(&doc, Node::fillet(ex, radius, vec![edge.clone()]));
    let ev = eval(&d);
    let e = failed(&ev, node);
    for working in [quantity::M, quantity::IN, quantity::MM] {
        let working = Notation {
            length: working,
            ..Notation::DEFAULT
        };
        let told = size_told(&d, e, working);
        short_number(&told, quantity::IN);
    }
}

/// **A size rewritten in another unit is told in that one**, though the
/// length is the same: 6 in, then 152.4 mm, evaluated over the run before it. Red where a memo serves
/// the refusal it held, whose size is a round number of inches.
#[test]
fn a_size_rewritten_in_another_unit_is_told_afresh() {
    let (doc, ex, edges) = review_solid(
        "r2-rewritten",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [105.0, 43.301_270_189],
                [25.0, 43.301_270_189],
            ])
            .into(),
        ],
        200.0,
    );
    let edge = edges
        .iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("an upright");
    let inches = Formula::length_in(6.0, quantity::IN).unwrap();
    let (d, node) = mint(&doc, Node::fillet(ex, inches, vec![edge.clone()]));
    let before = eval(&d);
    // The premise: the run before says another size.
    let said = crate::fixture::own_failure(&before, node)
        .expect("6 in fails")
        .to_string();
    assert!(said.contains("0.028702 m blend builds"), "{said}");
    let mm = Formula::length_in(152.4, quantity::MM).unwrap();
    let d = apply(
        &d,
        &DocEdit::SetParam {
            node,
            slot: SlotId::Radius,
            value: mm.into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the size is rewritten")
    .doc;
    let after = evaluate::<f64>(
        &d,
        Some(&before),
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert!(after.reused > 0, "the premise: the run before it is read");
    let e = crate::fixture::own_failure(&after, node).expect("152.4 mm fails");
    let text = e.to_string();
    assert!(text.contains("0.0288 m blend builds"), "{text}");
}

/// **A size that is an expression has no unit of its own**: the same
/// upright at `3 in + 3 in` is told a round number of metres, so of
/// millimetres, which is what a reader working in either types.
#[test]
fn a_size_for_an_expression_is_a_round_number_of_metres() {
    let (doc, ex, edges) = review_solid(
        "r2-sum",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [105.0, 43.301_270_189],
                [25.0, 43.301_270_189],
            ])
            .into(),
        ],
        200.0,
    );
    let edge = edges
        .iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("an upright");
    let three = || Formula::length_in(3.0, quantity::IN).unwrap();
    let sum = Formula::add(three(), three()).unwrap();
    let (d, node) = mint(&doc, Node::fillet(ex, sum, vec![edge.clone()]));
    let ev = eval(&d);
    let e = crate::fixture::own_failure(&ev, node).expect("6 in fails");
    for unit in [quantity::M, quantity::MM] {
        let working = Notation {
            length: unit,
            ..Notation::DEFAULT
        };
        short_number(&size_told(&d, e, working), unit);
    }
}

/// **The unit rounded in is the unit told in**, for
/// the chamfer as for the fillet, and back again: 6 in, rewritten as
/// 152.4 mm, and the first document run again over the second's run (an
/// undo), each told in three figures of the unit it is written in.
#[test]
fn a_size_is_short_in_its_own_unit_for_both_verbs_and_after_an_undo() {
    let (doc, ex, edges) = review_solid(
        "r3-both-verbs",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [105.0, 43.301_270_189],
                [25.0, 43.301_270_189],
            ])
            .into(),
        ],
        200.0,
    );
    let edge = edges
        .iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("an upright");
    let inches = || Formula::length_in(6.0, quantity::IN).unwrap();
    let fillet = Node::fillet(ex, inches(), vec![edge.clone()]);
    let chamfer = Node::chamfer(ex, inches(), vec![edge.clone()]);
    for (node, slot) in [(fillet, SlotId::Radius), (chamfer, SlotId::ChamferDistance)] {
        let (first, node) = mint(&doc, node);
        let second = apply(
            &first,
            &DocEdit::SetParam {
                node,
                slot,
                value: mm(152.4).into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("the size is rewritten")
        .doc;
        let mut prior: Option<Evaluation<f64>> = None;
        for (d, unit) in [
            (&first, quantity::IN),
            (&second, quantity::MM),
            (&first, quantity::IN),
        ] {
            let ev = evaluate::<f64>(
                d,
                prior.as_ref(),
                &CancelToken::new(),
                &EvalOptions::default(),
                Tol::witness(),
            );
            let told = size_told(d, failed(&ev, node), Notation::DEFAULT);
            short_number(&told, unit);
            prior = Some(ev);
        }
    }
}
