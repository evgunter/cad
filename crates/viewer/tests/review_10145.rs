//! **Review rows of PR 10145**: what the assertion tool says of two faces
//! against what the requirement it then writes comes to, over every pair
//! of faces of a set of bodies; and the wall note over bodies that have
//! no wall there.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::print_stderr)]

use crate::common;
use pncad::document::{
    AssertionRelation, Dimension, Doc, Formula, LoopProgram, Node, ProfileProgram, RecipeNodeId,
    SlotId,
};
use pncad::geom_core::Tol;
use pncad::select::{EntityKind, NamePat, Selector};
use viewer::combine::{AssertionMeasure as M, AssertionTool, LOOK_AWAY, PairReads};
use viewer::session::{DocSession, FaceSelection, SessionOp};
use viewer::test_support::{inserted, len, placed, rectangle, tube_section};

fn landed(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    session
}

fn empty(name: &str, tol: Tol) -> Doc<ProfileProgram> {
    Doc::empty_derived(name, tol)
}

fn prism(
    doc: &Doc<ProfileProgram>,
    corners: &[(f64, f64)],
    height: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let section = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(corners.iter().copied())
                .expect("finite corners")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = inserted(doc, section, tol);
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(height),
        slide: pncad::document::straight(),
    };
    inserted(&doc, extrude, tol)
}

/// Every face of `node`, as a pick takes it: each body's by its index.
fn faces(session: &DocSession, node: RecipeNodeId, body: u32) -> Vec<FaceSelection> {
    let (_, eval) = session.landed_pair().expect("landed");
    let doc = session.committed_doc();
    let read = doc.read_of_body(node, body).expect("a body");
    editor_core::test_support::selected(
        eval,
        read,
        &Selector::of(NamePat::of_kind(EntityKind::Face)),
    )
    .into_iter()
    .map(|name| FaceSelection { name, node, body })
    .collect()
}

fn holding(session: &DocSession, pair: [&FaceSelection; 2]) -> AssertionTool {
    let mut tool = AssertionTool::new();
    for face in pair {
        tool.seat_face(session.committed_doc(), face.clone());
    }
    tool
}

/// Every ordered pair of `picks`: greyed exactly where the requirement
/// the tool would write fails, in the measure's words. Answers how many
/// pairs were greyed and how many live.
fn agrees(what: &str, session: &mut DocSession, picks: &[FaceSelection]) -> [usize; 2] {
    let mut asked = Vec::new();
    let mut unasked = Vec::new();
    for a in picks {
        for b in picks {
            let tool = holding(session, [a, b]);
            let reads = session.pair_reads(&tool);
            if !matches!(reads, PairReads::Read(_)) {
                unasked.push(format!("{reads:?}: {a:?} {b:?}"));
            }
            for measure in [M::Gap, M::Distance] {
                let says = tool.unmeasured(measure, &reads).map(|why| why.to_string());
                let op = tool
                    .op(measure.claim(AssertionRelation::AtLeast, len(0.0)))
                    .expect("both seats");
                asked.push((measure, a.clone(), b.clone(), says, op));
            }
        }
    }
    let mut made = Vec::new();
    for (measure, a, b, says, op) in asked {
        let outcome = session.perform(op);
        match (outcome.refusal, outcome.made) {
            (Some(refused), _) => made.push((measure, a, b, says, Err(format!("{refused:?}")))),
            (None, Some(node)) => made.push((measure, a, b, says, Ok(node))),
            (None, None) => panic!("{what}: neither made nor refused"),
        }
    }
    session.pump();
    let (doc, eval) = session.landed_pair().expect("landed");
    let (mut counts, mut wrong) = ([0, 0], Vec::new());
    for (measure, a, b, says, node) in made {
        let fails = match node {
            Err(door) => Some(format!("DOOR {door}")),
            Ok(node) => {
                let Some(Node::Assertion(pncad::document::Claim::Value { value, .. })) =
                    doc.node(node)
                else {
                    panic!("{what}: a value claim")
                };
                let at = doc.defined_by(*value).expect("the measure").0;
                eval.node_error(at).map(|error| format!("{:?}", error.kind))
            }
        };
        counts[usize::from(fails.is_none())] += 1;
        if says.is_some() != fails.is_some() {
            wrong.push(format!(
                "{measure:?} {:?} / {:?}: tool {says:?}, node {fails:?}",
                a.name, b.name
            ));
        }
    }
    assert!(
        unasked.is_empty(),
        "{what}: {} unasked, {:?}",
        unasked.len(),
        &unasked[..1]
    );
    assert!(
        wrong.is_empty(),
        "{what}: {} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    counts
}

/// A block, a tube (two coaxial cylinders), a revolved ring and a loft.
#[test]
fn one_body_of_each_kind_is_greyed_as_it_fails() {
    let tol = Tol::witness();
    let doc = empty("kinds", tol);
    let (doc, section) = inserted(&doc, rectangle([0.0, 0.0], 0.02, 0.01), tol);
    let (doc, block) = inserted(
        &doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, block) = placed(&doc, block, tol);
    let (doc, ring) = inserted(&doc, tube_section([0.1, 0.0]), tol);
    let (doc, tube) = inserted(
        &doc,
        Node::Extrude {
            profile: ring.into(),
            distance: len(0.02),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, tube) = placed(&doc, tube, tol);
    // A circle turned about an axis: a torus.
    let round = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::circle(0.03, 0.0, 0.005)
                .expect("finite")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, round) = inserted(&doc, round, tol);
    let zero = || Formula::zero(Dimension::Length);
    let (doc, torus) = inserted(
        &doc,
        Node::Revolve {
            profile: round.into(),
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [zero(), zero()],
                Formula::turn_over(4).expect("a quarter"),
            )
            .into(),
            angle: common::ang(core::f64::consts::TAU),
        },
        tol,
    );
    let (doc, torus) = inserted(
        &doc,
        common::world_place(pncad::document::Operand::Output {
            node: torus,
            port: 0,
        }),
        tol,
    );
    let (doc, first) = inserted(&doc, rectangle([0.2, 0.0], 0.02, 0.02), tol);
    let (doc, then) = inserted(&doc, rectangle([0.205, 0.005], 0.01, 0.01), tol);
    let (doc, loft) = inserted(
        &doc,
        Node::Loft {
            first: first.into(),
            first_id: None,
            then: vec![pncad::document::LoftSection {
                id: None,
                profile: then.into(),
                station: vec![pncad::document::StationMove::Slide {
                    along: pncad::document::Axis3::Z,
                    by: len(0.01),
                }],
            }],
            points: Default::default(),
            matching: pncad::document::LoftMatch::InOrder,
            v_degree: Formula::count(1),
        },
        tol,
    );
    let (doc, loft) = placed(&doc, loft, tol);
    let mut session = landed(doc, tol);
    let picks: Vec<_> = [block, tube, torus, loft]
        .into_iter()
        .flat_map(|node| {
            let all = faces(&session, node, 0);
            let few = all.len().div_ceil(2).min(2);
            all.into_iter().rev().take(few)
        })
        .collect();
    assert!(picks.len() > 5, "{}", picks.len());
    let [greyed, live] = agrees("kinds", &mut session, &picks);
    assert!(greyed > 0 && live > 0);
}

/// The same around a tolerance: a block against one turned by a hair.
#[test]
fn a_hair_off_parallel_is_greyed_as_it_fails() {
    let tol = Tol::witness();
    for tilt in [
        1e-15, 1e-12, 1e-10, 1e-9, 3e-9, 1e-8, 3e-8, 5e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3,
    ] {
        let (w, h) = (0.02_f64, 0.01_f64);
        let doc = empty("hair", tol);
        let (doc, a) = prism(&doc, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)], h, tol);
        let (doc, a) = placed(&doc, a, tol);
        let (s, c) = f64::sin_cos(tilt);
        let at = |x: f64, y: f64| (0.05 + c * x - s * y, s * x + c * y);
        let (doc, b) = prism(
            &doc,
            &[at(0.0, 0.0), at(w, 0.0), at(w, h), at(0.0, h)],
            h,
            tol,
        );
        let (doc, b) = placed(&doc, b, tol);
        let mut session = landed(doc, tol);
        let picks = [&a, &b].map(|&node| {
            let all = faces(&session, node, 0);
            all.into_iter().nth(2).expect("a side")
        });
        agrees(&format!("tilt {tilt:e}"), &mut session, &picks);
    }
}

fn blocks(tol: Tol) -> (DocSession, RecipeNodeId) {
    let (doc, _, [left, _]) = viewer::test_support::two_blocks_apart(tol);
    (landed(doc, tol), left)
}

/// Faces of copies of a pattern, of its two copies against each other
/// and of the pattern fused.
#[test]
fn the_copies_of_a_pattern_are_greyed_as_they_fail() {
    let tol = Tol::witness();
    for fused in [false, true] {
        let (mut session, left) = blocks(tol);
        let rule = || viewer::session::PatternRuleSpec::Linear {
            direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
            spacing: len(0.05),
        };
        let op = if fused {
            SessionOp::AddFusedPattern {
                input: left.into(),
                count: 3,
                rule: rule(),
            }
        } else {
            SessionOp::AddPattern {
                input: left.into(),
                count: 3,
                rule: rule(),
            }
        };
        let made = common::session_insert(&mut session, op);
        session.pump();
        let node = common::drawn_node(session.committed_doc(), made);
        let picks = faces(&session, node, 0);
        assert!(picks.len() >= 18, "three blocks' faces: {}", picks.len());
        // Every third face: some of each copy, caps and sides.
        let picks: Vec<_> = picks.into_iter().step_by(3).collect();
        agrees(&format!("pattern, fused {fused}"), &mut session, &picks);
    }
}

/// Faces of a split's halves, each against the other's.
#[test]
fn the_halves_of_a_split_are_greyed_as_they_fail() {
    let tol = Tol::witness();
    let (mut session, left) = blocks(tol);
    let plane = common::cut_across(&session, left, 0.004);
    let split = common::session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: left.into(),
            plane,
        },
    );
    session.pump();
    let mut picks = faces(&session, split, 0);
    picks.extend(faces(&session, split, 1));
    agrees("split", &mut session, &picks);
}

/// The wall note over `pair`, as the tool says it of a gap.
fn noted(session: &DocSession, pair: [&FaceSelection; 2]) -> bool {
    let reads = session.pair_reads(&holding(session, pair));
    assert!(matches!(reads, PairReads::Read(_)), "{reads:?}");
    reads.note(M::Gap) == Some(LOOK_AWAY)
}

/// The face of `node` that looks along `axis` in the plane `at` of it.
fn facing(session: &DocSession, node: RecipeNodeId, axis: usize, at: f64) -> FaceSelection {
    let (_, eval) = session.landed_pair().expect("landed");
    let read = session
        .committed_doc()
        .read_of_body(node, 0)
        .expect("a body");
    let found: Vec<_> = faces(session, node, 0)
        .into_iter()
        .filter(|face| {
            pncad::select::face_frame(eval, read, &face.name).is_ok_and(|pose| {
                let o = [pose.origin.x, pose.origin.y, pose.origin.z][axis];
                let n = [pose.axis.x, pose.axis.y, pose.axis.z][axis];
                (o - at).abs() < 1e-9 && n.abs() > 0.5
            })
        })
        .collect();
    let [face] = &found[..] else {
        panic!("one face at {at} along {axis}: {found:?}")
    };
    face.clone()
}

/// Two bodies that overlap: the gap is the overlap, and is not noted.
#[test]
fn two_bodies_that_overlap_are_not_noted() {
    let tol = Tol::witness();
    let doc = empty("overlap", tol);
    let (doc, a) = prism(
        &doc,
        &[(0.0, 0.0), (0.02, 0.0), (0.02, 0.01), (0.0, 0.01)],
        0.01,
        tol,
    );
    let (doc, a) = placed(&doc, a, tol);
    let (doc, b) = prism(
        &doc,
        &[(0.015, 0.0), (0.03, 0.0), (0.03, 0.01), (0.015, 0.01)],
        0.01,
        tol,
    );
    let (doc, b) = placed(&doc, b, tol);
    let session = landed(doc, tol);
    let pair = [facing(&session, a, 0, 0.02), facing(&session, b, 0, 0.015)];
    assert!(!noted(&session, [&pair[0], &pair[1]]));
    assert!(!noted(&session, [&pair[1], &pair[0]]));
}

/// A C: its mouth is open space, and its two outer sides have the
/// mouth between them.
fn c_shape(tol: Tol) -> (DocSession, RecipeNodeId) {
    let corners = [
        (0.0, 0.0),
        (0.03, 0.0),
        (0.03, 0.005),
        (0.005, 0.005),
        (0.005, 0.025),
        (0.03, 0.025),
        (0.03, 0.03),
        (0.0, 0.03),
    ];
    let (doc, c) = prism(&empty("c", tol), &corners, 0.01, tol);
    let (doc, c) = placed(&doc, c, tol);
    (landed(doc, tol), c)
}

#[test]
fn the_mouth_of_a_c_is_not_noted() {
    let (session, c) = c_shape(Tol::witness());
    let (low, high) = (facing(&session, c, 1, 0.005), facing(&session, c, 1, 0.025));
    assert!(!noted(&session, [&low, &high]), "open space between");
    let floor = facing(&session, c, 1, 0.0);
    assert!(
        noted(&session, [&floor, &low]),
        "the arm's two sides look away"
    );
}

/// **Two faces that look away are noted with nothing of the body between
/// them**: the left block's far end and the lower block's near one, of a
/// body that steps sideways.
#[test]
fn two_faces_of_a_body_that_steps_aside_are_noted() {
    // An S in section: a top at y = 0.02 over x in 0..0.01, and an
    // underside at y = 0.002 under x in 0.03..0.04, joined by an arm at
    // y in 0.008..0.012.
    let corners = [
        (0.0, 0.008),
        (0.03, 0.008),
        (0.03, 0.002),
        (0.04, 0.002),
        (0.04, 0.012),
        (0.01, 0.012),
        (0.01, 0.02),
        (0.0, 0.02),
    ];
    let tol = Tol::witness();
    let (doc, s) = prism(&empty("s", tol), &corners, 0.01, tol);
    let (doc, s) = placed(&doc, s, tol);
    let session = landed(doc, tol);
    let pair = [facing(&session, s, 1, 0.02), facing(&session, s, 1, 0.002)];
    assert!(noted(&session, [&pair[0], &pair[1]]), "18 mm apart");
}

/// **The two outer sides over an open mouth are noted**: they look away
/// from each other, whatever lies between them.
#[test]
fn the_outer_sides_of_a_c_are_noted() {
    let (session, c) = c_shape(Tol::witness());
    let pair = [facing(&session, c, 1, 0.0), facing(&session, c, 1, 0.03)];
    assert!(noted(&session, [&pair[0], &pair[1]]), "30 mm apart");
}

/// **The far sides of two joined blocks that do not touch are noted**,
/// over the air between them.
#[test]
fn the_far_sides_of_two_joined_blocks_are_noted() {
    let tol = Tol::witness();
    let doc = empty("joined", tol);
    let square = |x: f64| [(x, 0.0), (x + 0.01, 0.0), (x + 0.01, 0.01), (x, 0.01)];
    let (doc, a) = prism(&doc, &square(0.0), 0.01, tol);
    let (doc, b) = prism(&doc, &square(0.05), 0.01, tol);
    let (doc, a) = placed(&doc, a, tol);
    let (doc, b) = placed(&doc, b, tol);
    let mut session = landed(doc, tol);
    let joined = common::session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: viewer::session::BooleanSpec::Union(vec![a.into(), b.into()]),
            relates: Vec::new(),
        },
    );
    session.pump();
    let pair = [
        facing(&session, joined, 0, 0.0),
        facing(&session, joined, 0, 0.06),
    ];
    assert!(noted(&session, [&pair[0], &pair[1]]), "60 mm apart");
}

/// **A pattern's copy is noted beside the number as it is in the tool.**
#[test]
fn a_patterns_copy_is_noted_beside_its_number() {
    let tol = Tol::witness();
    let (mut session, left) = blocks(tol);
    let family = common::session_insert(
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
    let node = common::drawn_node(session.committed_doc(), family);
    let all = faces(&session, node, 0);
    let pair = (all.iter())
        .flat_map(|a| all.iter().map(move |b| [a, b]))
        .find(|pair| noted(&session, *pair))
        .expect("the premise: the tool notes two faces of a copy");
    let op = holding(&session, pair)
        .op(M::Gap.claim(AssertionRelation::AtLeast, len(0.0)))
        .expect("held");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let made = outcome.made.expect("made");
    assert_eq!(session.gap_note(made), Some(LOOK_AWAY));
}

/// A count slot of a requirement, for the text doors.
fn counted(tol: Tol) -> (DocSession, RecipeNodeId) {
    let (mut session, left) = blocks(tol);
    let mut tool = AssertionTool::new();
    let _ = tool.seat_body(session.committed_doc(), left);
    let op = tool
        .op(M::Solids.claim(AssertionRelation::AtLeast, Formula::count(1)))
        .expect("held");
    let made = common::session_insert(&mut session, op);
    session.pump();
    (session, made)
}

/// **Every text at a count**: what the text door answers and keeps.
#[test]
fn every_text_at_a_count() {
    let tol = Tol::witness();
    for (text, taken, keeps) in [
        ("2.5", false, true),
        ("5/2", false, true),
        ("inf", false, true),
        ("1e30", false, true),
        ("2.5 mm", false, true),
        ("2.0", true, true),
        ("2e0", true, true),
        ("4/2", true, true),
        ("1 + 1", true, true),
    ] {
        let (mut session, node) = counted(tol);
        let outcome = session.perform(SessionOp::SetSlotExpression {
            node,
            slot: SlotId::Bound,
            text: text.to_owned(),
        });
        let said = outcome
            .refusal
            .as_ref()
            .map(|r| (r.to_string(), r.keeps_text()));
        if !taken {
            let (_, kept) = said.unwrap_or_else(|| panic!("{text:?} is taken"));
            assert_eq!(kept, keeps, "{text:?}");
        }
    }
}

/// **A negative gap asked to be over a negative bound**: noted where the
/// requirement is broken, and not where it holds; the measure itself
/// is noted either way.
#[test]
fn a_negative_bound_is_noted_where_it_is_broken() {
    let tol = Tol::witness();
    for (bound, broken) in [(-0.005, true), (-0.02, false)] {
        let (mut session, left) = blocks(tol);
        let pair = [
            facing(&session, left, 2, 0.0),
            facing(&session, left, 2, 0.01),
        ];
        let op = holding(&session, [&pair[0], &pair[1]])
            .op(M::Gap.claim(AssertionRelation::AtLeast, len(bound)))
            .expect("held");
        let made = session.perform(op).made.expect("made");
        session.pump();
        assert_eq!(session.gap_note(made).is_some(), broken, "{bound}");
        let doc = session.committed_doc();
        let Some(Node::Assertion(pncad::document::Claim::Value { value, .. })) = doc.node(made)
        else {
            panic!("a value claim")
        };
        let measure = doc.defined_by(*value).expect("the measure").0;
        assert!(session.gap_note(measure).is_some(), "{bound}");
    }
}

/// **What the tool says follows the document**: an edit not landed is
/// waited for and no old answer stands, and undo and redo each have
/// their own answer.
#[test]
fn the_answer_follows_the_document() {
    let tol = Tol::witness();
    let (mut session, _) = blocks(tol);
    let doc = session.committed_doc();
    let left = common::world(doc)[0];
    let extrude = viewer::test_support::authored_ids(doc)
        .into_iter()
        .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .expect("an extrude");
    let all = faces(&session, left, 0);
    let pair = (all.iter())
        .flat_map(|a| all.iter().map(move |b| [a, b]))
        .find(|pair| noted(&session, *pair))
        .expect("two faces that look away");
    let tool = holding(&session, pair);
    let before = session.pair_reads(&tool);
    let edit = SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: viewer::props::SlotValue::of(Dimension::Length, 0.004).expect("a length"),
    };
    for op in [edit, SessionOp::Undo, SessionOp::Redo] {
        let what = format!("{op:?}");
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{what}: {:?}", outcome.refusal);
        let reads = session.pair_reads(&tool);
        assert!(matches!(reads, PairReads::Waits(_)), "{what}: {reads:?}");
        assert!(reads.note(M::Gap).is_none(), "{what}: a stale note");
        let why = tool.unmeasured(M::Gap, &reads).expect("waited for");
        assert!(
            !why.rules_out(),
            "{what}: waited for, and not greyed: {why}"
        );
        session.pump();
        let landed = session.pair_reads(&tool);
        assert!(matches!(landed, PairReads::Read(_)), "{what}: {landed:?}");
        assert_eq!(
            landed == before,
            what.contains("Undo"),
            "{what}: {landed:?}"
        );
    }
}

/// **A picked body renamed is the pair it was**: the answer is waited for
/// until the run lands, the faces stay held, said by the body's new name,
/// and the measures read what they read.
#[test]
fn a_rename_of_a_picked_body_keeps_its_pair() {
    let tol = Tol::witness();
    let (mut session, _) = blocks(tol);
    let left = common::world(session.committed_doc())[0];
    let all = faces(&session, left, 0);
    let pair = (all.iter())
        .flat_map(|a| all.iter().map(move |b| [a, b]))
        .find(|pair| noted(&session, *pair))
        .expect("two faces that look away");
    let mut tool = holding(&session, pair);
    let before = session.pair_reads(&tool);
    let doc = session.committed_doc();
    let block = viewer::test_support::authored_ids(doc)
        .into_iter()
        .find(|&id| doc.label(id).is_some_and(|label| label.as_str() == "left"))
        .expect("the block");
    for (node, name) in [(block, "lid"), (left, "lid as placed")] {
        let outcome = session.perform(SessionOp::SetLabel {
            node,
            label: Some(pncad::document::Label::new(name).expect("a label")),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        let (doc, eval) = session.landed_pair().expect("landed");
        tool.respeak(doc);
        assert!(tool.reconcile(doc).is_empty(), "{name}: a seat is let go");
        assert!(
            tool.reconcile_faces(doc, eval).is_empty(),
            "{name}: a face is let go"
        );
        assert_eq!(session.pair_reads(&tool), before, "{name}");
        let said = viewer::nodes::said_in(doc, &tool.line(pncad::document::Speaker::of(doc)));
        assert!(said.contains(name), "{name}: {said}");
    }
}

#[cfg(feature = "app")]
mod driven {
    use super::*;
    use eframe::egui;
    use viewer::app::drive::Driver;

    /// The requirement tool on two blocks, a `solids` bound committed at
    /// 1 with the keyboard in its field.
    fn counted(label: &str) -> (Driver, RecipeNodeId) {
        committed(label, &["left", "solids"])
    }

    /// The requirement tool on two blocks, `chosen` pressed and the
    /// requirement committed, the keyboard in its bound's field.
    fn committed(label: &str, chosen: &[&str]) -> (Driver, RecipeNodeId) {
        let tol = Tol::witness();
        let (doc, _, _) = viewer::test_support::two_blocks_apart(tol);
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        for press in ["Require", "Assertion tool…"]
            .iter()
            .chain(chosen)
            .chain(&["Commit assertion"])
        {
            d.click(press, 0)
                .unwrap_or_else(|why| panic!("{press}: {why}\n{}", d.dump()));
            d.settle().expect("settles");
        }
        let viewer::session::Selection::Node(node) = *d.session().selection() else {
            panic!("a requirement is selected")
        };
        (d, node)
    }

    fn bound(d: &Driver, node: RecipeNodeId) -> f64 {
        let rows = viewer::props::slot_rows(d.session().committed_doc(), node);
        let row = rows
            .into_iter()
            .find(|row| matches!(row.slot, SlotId::Bound | SlotId::ClearanceBound(_)));
        let value = row.expect("a bound").value.expect("reads");
        value.one().expect("one value").as_f64()
    }

    fn enter(d: &mut Driver, text: &str) {
        d.type_text(text).expect("typed");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        d.settle().expect("settles");
    }

    /// **Every text typed at a count's field**: a whole number however it
    /// is spelled is written, and any other text writes nothing, stays in
    /// the field with its reason under it, and is let go by Escape.
    #[test]
    fn each_text_typed_at_a_count() {
        for (text, writes, says) in [
            ("2.0", Some(2.0), ""),
            ("2e0", Some(2.0), ""),
            ("1 + 1", Some(2.0), ""),
            ("2.5", None, "a count is a whole number"),
            ("5/2", None, "this is a count"),
            ("1e30", None, "does not fit"),
            ("inf", None, "must be finite"),
        ] {
            let (mut d, node) = counted("review-count");
            enter(&mut d, text);
            let dump = d.dump().replace('⏎', " ");
            assert_eq!(bound(&d, node), writes.unwrap_or(1.0), "{text:?}: {dump}");
            if writes.is_none() {
                assert!(dump.contains(text), "{text:?} stays: {dump}");
                assert!(dump.contains(says), "{text:?} says {says:?}: {dump}");
                d.key(egui::Key::Escape, egui::Modifiers::NONE)
                    .expect("escape");
                d.settle().expect("settles");
                let dump = d.dump().replace('⏎', " ");
                assert!(!dump.contains(says), "{text:?} let go: {dump}");
            }
        }
    }

    /// **What else a count's field may be handed**: an empty text is no
    /// edit, a number under zero is a count, and a text pasted is a text
    /// typed.
    #[test]
    fn an_empty_text_a_negative_and_a_paste_at_a_count() {
        let (mut d, node) = counted("review-count-else");
        let select_all = |d: &mut Driver| {
            d.key(
                egui::Key::A,
                egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
            )
            .expect("selected");
        };
        select_all(&mut d);
        d.key(egui::Key::Backspace, egui::Modifiers::NONE)
            .expect("emptied");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        d.settle().expect("settles");
        let field =
            |d: &Driver| d.find("bound", 0).expect("the bound's row") + egui::vec2(60.0, 0.0);
        assert_eq!(bound(&d, node), 1.0, "empty: {}", d.dump());
        for (text, pasted, writes) in [
            ("-1", false, Some(-1.0)),
            ("2.5", true, None),
            ("3", true, Some(3.0)),
        ] {
            let at = field(&d);
            d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("clicked");
            d.settle().expect("settles");
            let before = bound(&d, node);
            if pasted {
                select_all(&mut d);
                d.step(vec![egui::Event::Paste(text.to_owned())]);
                d.key(egui::Key::Enter, egui::Modifiers::NONE)
                    .expect("entered");
                d.settle().expect("settles");
            } else {
                enter(&mut d, text);
            }
            let dump = d.dump().replace('⏎', " ");
            assert_eq!(
                bound(&d, node),
                writes.unwrap_or(before),
                "{text:?}: {dump}"
            );
            let refused = dump.contains("a count is a whole number");
            assert_eq!(refused, writes.is_none(), "{text:?}: {dump}");
            assert!(dump.contains(text), "{text:?} is in the field: {dump}");
        }
    }

    /// **`inf` at a length stays with its reason**, as at a count.
    #[test]
    fn a_length_keeps_a_number_that_is_not_finite() {
        let (mut d, node) = committed("review-length", &["left", "right"]);
        let before = bound(&d, node);
        enter(&mut d, "inf");
        let dump = d.dump().replace('⏎', " ");
        assert_eq!(bound(&d, node), before, "{dump}");
        assert!(dump.contains("inf"), "stays: {dump}");
        assert!(dump.contains("must be finite"), "says why: {dump}");
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("escape");
        d.settle().expect("settles");
        assert!(!d.dump().contains("must be finite"), "{}", d.dump());
    }

    /// Where the picture shows a face `is` answers for.
    fn seen(d: &mut Driver, is: impl Fn(&str) -> bool) -> egui::Pos2 {
        for (x, y) in (1..20).flat_map(|x| (3..17).map(move |y| (x, y))) {
            let at = d
                .in_viewport(x as f32 / 20.0, y as f32 / 20.0)
                .expect("the viewport");
            d.move_to(at);
            d.step(Vec::new());
            if let Some(viewer::session::Hovered::Face(face)) = d.session().hover()
                && is(&format!("{:?}", face.name))
            {
                return at;
            }
        }
        panic!("the premise: the face is seen")
    }

    /// **Nothing moves under the pointer that rests on the commit** while
    /// an undo and a redo each put the note away and bring it back.
    #[test]
    fn the_note_moves_nothing_under_the_pointer() {
        let tol = Tol::witness();
        let (doc, _, _) = viewer::test_support::two_blocks_apart(tol);
        let prefs = common::tempdir("review-hold").join("prefs.toml");
        let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        let click = |d: &mut Driver, label: &str| {
            d.click(label, 0)
                .unwrap_or_else(|why| panic!("{label}: {why}\n{}", d.dump()));
            d.settle().expect("settles");
        };
        let pick = |d: &mut Driver, at| {
            d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("clicked");
            d.settle().expect("settles");
        };
        // An edit to undo that leaves the faces as they are.
        click(&mut d, "New variable…");
        d.type_text("n").expect("typed");
        d.settle().expect("settles");
        click(&mut d, "count");
        click(&mut d, "Create variable");
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("escape");
        d.settle().expect("settles");
        click(&mut d, "Require");
        click(&mut d, "Assertion tool…");
        let top = seen(&mut d, |name| name.contains("Cap(End)"));
        pick(&mut d, top);
        let first = d.session().selection().clone();
        let viewer::session::Selection::Face(first) = first else {
            panic!("a face is selected: {first:?}")
        };
        let mid = d.in_viewport(0.5, 0.9).expect("the viewport");
        for _ in 0..4 {
            let to = mid - egui::vec2(0.0, 300.0);
            d.drag(
                mid,
                to,
                egui::PointerButton::Middle,
                egui::Modifiers::NONE,
                10,
            )
            .expect("orbits");
        }
        let owner = format!("{:?}", first.name.node);
        let bottom = seen(&mut d, |name| {
            name.contains("Cap(Start)") && name.contains(&owner)
        });
        pick(&mut d, bottom);
        click(&mut d, "gap");
        let note = |d: &Driver| d.dump().replace('⏎', " ").contains(LOOK_AWAY);
        assert!(note(&d), "the premise: the note stands: {}", d.dump());
        d.hover("Commit assertion", 0).expect("the commit");
        d.settle().expect("settles");
        let rests = d.find("Commit assertion", 0).expect("the commit");
        for (what, held) in [
            ("undo", egui::Modifiers::CTRL),
            ("redo", egui::Modifiers::CTRL | egui::Modifiers::SHIFT),
        ] {
            d.key(egui::Key::Z, held.plus(egui::Modifiers::COMMAND))
                .expect("a key");
            for frame in 0..60 {
                let now = d.find("Commit assertion", 0).expect("the commit");
                assert_eq!(now, rests, "{what}, frame {frame}: {}", d.dump());
                d.step(Vec::new());
            }
            d.settle().expect("settles");
            let held = d.session().committed_doc().var_named("n").is_some();
            assert_eq!(held, what == "redo", "the premise: {what} is done");
            assert!(note(&d), "{what}: the note is back: {}", d.dump());
        }
    }

    /// **A drag over a count lands on whole numbers and is not refused**,
    /// a fine drag too.
    #[test]
    fn a_drag_over_a_count_lands_whole() {
        for held in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
            let (mut d, node) = counted("review-count-drag");
            d.key(egui::Key::Escape, egui::Modifiers::NONE)
                .expect("escape");
            d.settle().expect("settles");
            let label = d.find("bound", 0).expect("the bound's row");
            let row = label + egui::vec2(60.0, 0.0);
            d.drag(
                row,
                row + egui::vec2(47.0, 0.0),
                egui::PointerButton::Primary,
                held,
                9,
            )
            .expect("dragged");
            d.settle().expect("settles");
            let landed = bound(&d, node);
            assert_eq!(landed.fract(), 0.0);
            let dump = d.dump();
            assert!(!dump.contains("whole number"), "{dump}");
            assert!(landed > 1.0, "the premise: the drag moved it: {dump}");
        }
    }
}

/// **What the `fused` choice promises**: three teeth whose flanks cross,
/// fused, and the valley between two of them rounded.
#[test]
fn the_edges_where_fused_copies_meet_can_be_rounded() {
    let tol = Tol::witness();
    let tooth = [(0.0, 0.0), (0.02, 0.0), (0.012, 0.01), (0.008, 0.01)];
    let (doc, tooth) = prism(&empty("teeth", tol), &tooth, 0.01, tol);
    let (doc, tooth) = placed(&doc, tooth, tol);
    let mut session = landed(doc, tol);
    let fused = common::session_insert(
        &mut session,
        SessionOp::AddFusedPattern {
            input: tooth.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.016),
            },
        },
    );
    session.pump();
    common::assert_every_row_built(&session, "fused");
    let (_, eval) = session.landed_pair().expect("landed");
    let edges = editor_core::test_support::selected(
        eval,
        fused,
        &Selector::of(NamePat::of_kind(EntityKind::Edge)),
    );
    let valley: Vec<_> = edges
        .into_iter()
        .filter(|name| {
            pncad::select::edge_frame(eval, fused, name)
                .is_ok_and(|pose| (pose.origin.x - 0.018).abs() < 1e-6 && pose.axis.z.abs() > 0.5)
        })
        .collect();
    assert_eq!(valley.len(), 1, "the premise: one valley there: {valley:?}");
    let _ = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: fused,
            selection: valley,
            radius: len(0.001),
        },
    );
    session.pump();
    common::assert_every_row_built(&session, "rounded where the copies meet");
}
