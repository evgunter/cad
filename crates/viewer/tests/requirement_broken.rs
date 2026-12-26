//! **A requirement the part does not meet is said on every surface**
//! (`crates/viewer/README.md`, *A failure is one value* and *What the
//! picture shows*): the `checks:` badge counts it ahead of the findings,
//! the Checks window lists it, its graph box says it, and the picture
//! marks what it is about, all read off one value
//! ([`viewer::nodes::Requirement`]).
//!
//! The scene is `test_support::two_blocks_apart`: two 20 × 20 × 10 mm
//! blocks 10 mm apart along `x`, so every number is worked out by hand.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use pncad::document::{
    AssertionRelation, Claim, ClearanceBounds, Dimension, Doc, Formula, MeasurePrimitive, Node,
    ProfileProgram, RecipeNodeId, SitedRef,
};
use pncad::geom_core::Tol;
use pncad::prelude::{MM, StableName};
use pncad::select::{CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, select};
use viewer::evalseam::{CertifyDone, CertifyRequest, CertifyService};
use viewer::frame::{self, RequirementCount, Tone};
use viewer::nodes::{Judged, NodeRow};
use viewer::pickindex::PickIndex;
use viewer::props::Notation;
use viewer::session::{AssertedClaim, AssertedSeat, DocSession, FaceSelection, SessionOp};
use viewer::test_support::{CLEARANCE_SIDE as SIDE, STEP_GAP as GAP, len, two_blocks_apart};

/// Millimetres, so every number reads as written.
const IN_MM: Notation = Notation {
    length: MM,
    ..Notation::DEFAULT
};

/// The two blocks with nothing asked of them, and each block's extrude.
fn blocks(tol: Tol) -> (Doc<ProfileProgram>, [RecipeNodeId; 2]) {
    let (doc, blocks, _) = two_blocks_apart(tol);
    (doc, blocks)
}

/// `block`'s start and end caps, [`HEIGHT`](viewer::test_support::CLEARANCE_HEIGHT)
/// = 10 mm apart.
fn caps(doc: &Doc<ProfileProgram>, block: RecipeNodeId, tol: Tol) -> [SitedRef; 2] {
    let mut session = DocSession::inline(doc.clone(), tol);
    session.pump();
    let (_, run) = session.landed_pair().expect("landed");
    [CapEnd::Start, CapEnd::End].map(|end| {
        let cap = Selector::of(
            NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)),
        );
        let [name] = &select(run, block, &cap).expect("a pattern that can match here")[..] else {
            panic!("one {end:?} cap");
        };
        SitedRef::new(block, name.clone())
    })
}

/// `doc` with `distance(a, b) ≥ bound` asked of it, and the requirement.
fn distance_at_least(
    doc: &Doc<ProfileProgram>,
    [a, b]: [SitedRef; 2],
    bound: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, measure) = common::inserted(
        doc,
        Node::measure(&MeasurePrimitive::Distance { a, b }),
        tol,
    );
    let output = doc.output(measure, 0).expect("a measure defines its value");
    common::inserted(
        &doc,
        Node::Assertion(Claim::Value {
            value: Formula::var(output, Dimension::Length),
            bound: len(bound),
            relation: AssertionRelation::AtLeast,
        }),
        tol,
    )
}

/// `clearance(left, right) ≥ bound` over the two bodies.
fn clearance_at_least(
    session: &mut DocSession,
    [left, right]: [RecipeNodeId; 2],
    bound: f64,
) -> RecipeNodeId {
    asked_of(
        session,
        AssertedSeat::Body(left.into()),
        AssertedSeat::Body(right.into()),
        bound,
    )
}

/// `clearance(a, b) ≥ bound`.
fn asked_of(
    session: &mut DocSession,
    a: AssertedSeat,
    b: AssertedSeat,
    bound: f64,
) -> RecipeNodeId {
    let outcome = session.perform(SessionOp::AddAssertion {
        a,
        b,
        claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(bound))),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    outcome.made.expect("the requirement is a node")
}

/// **The scene with requirements in every state but pending**, landed:
/// of each kind one that is broken and one that holds, a clearance that
/// cannot be decided, and a distance whose measure failed.
struct Asked {
    session: DocSession,
    distance_holds: RecipeNodeId,
    distance_broken: RecipeNodeId,
    unmeasured: RecipeNodeId,
    clearance_undecided: RecipeNodeId,
    clearance_broken: RecipeNodeId,
    clearance_holds: RecipeNodeId,
}

fn asked(tol: Tol) -> Asked {
    let (doc, blocks) = blocks(tol);
    let ends = caps(&doc, blocks[0], tol);
    let (doc, distance_holds) = distance_at_least(&doc, ends.clone(), 0.005, tol);
    let (doc, distance_broken) = distance_at_least(&doc, ends.clone(), 0.02, tol);
    // A cap the other block never minted: the measure fails.
    let [start, end] = ends;
    let absent = SitedRef::new(
        blocks[0],
        StableName {
            kind: start.name.kind,
            node: blocks[1],
            path: start.name.path.clone(),
        },
    );
    let (doc, unmeasured) = distance_at_least(&doc, [absent, end], 0.005, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    // A distance is never negative, so this bound is refused.
    let clearance_undecided = clearance_at_least(&mut session, blocks, -0.001);
    let clearance_broken = clearance_at_least(&mut session, blocks, 0.02);
    let clearance_holds = clearance_at_least(&mut session, blocks, 0.005);
    session.pump();
    Asked {
        session,
        distance_holds,
        distance_broken,
        unmeasured,
        clearance_undecided,
        clearance_broken,
        clearance_holds,
    }
}

/// The badge `session`'s toolbar draws.
fn badge(session: &DocSession) -> frame::Badge {
    let count = RequirementCount::of(&session.requirement_rows());
    frame::checks_badge(session.checks(), None, count, true)
}

/// `id`'s row in `session`'s graph.
fn row(session: &DocSession, id: RecipeNodeId) -> NodeRow {
    session
        .node_rows()
        .into_iter()
        .find(|row| row.id == id)
        .expect("a row")
}

/// **The badge, the window and the graph box read one value.** Five
/// requirements with an answer and one whose measure failed: the badge
/// counts the two broken and the one undecided, by name and first, in
/// the tone a broken one has on its box; the window lists those three,
/// the broken first, each with what was asked and measured in the
/// document's unit; each box says the same word; and the one whose
/// measure failed is said by the `failed:` badge and by no count here.
///
/// *Breaks if* a verdict of either kind is counted as another state
/// (`2 requirements broken` becomes 1 or 3), the badge stays advisory,
/// the window drops the relation or a number (`asked distance ≥ 20 mm,
/// measured 10 mm`), or the unmeasured one is counted undecided (`2
/// requirements undecided`).
#[test]
fn the_badge_the_window_and_the_box_read_one_value() {
    let tol = Tol::witness();
    let asked = asked(tol);
    let session = &asked.session;

    let badge = badge(session);
    assert!(
        badge
            .label()
            .starts_with("checks: 2 requirements broken, 1 requirement undecided"),
        "{}",
        badge.label()
    );
    assert_eq!(badge.tone(), Tone::Actionable);

    let rows = session.requirement_rows();
    let listed = frame::requirement_rows(&rows, IN_MM);
    let name = |id| viewer::nodes::name_of(session.committed_doc(), id);
    assert_eq!(
        listed
            .iter()
            .map(|row| (row.node, row.judged, row.why.is_some()))
            .collect::<Vec<_>>(),
        vec![
            (asked.distance_broken, Judged::Broken, false),
            (asked.clearance_broken, Judged::Broken, false),
            (asked.clearance_undecided, Judged::Undecided, true),
        ],
        "the broken first, and none that holds: {listed:?}"
    );
    assert_eq!(listed[0].said, "asked distance ≥ 20 mm, measured 10 mm");
    assert_eq!(
        listed[1].said,
        "asked clearance(left, right) ≥ 20 mm, found a pair 10 mm apart"
    );
    assert_eq!(listed[2].said, "asked clearance(left, right) ≥ -1 mm");
    for (id, word) in [
        (asked.distance_holds, "holds"),
        (asked.distance_broken, "broken"),
        (asked.clearance_undecided, "undecided"),
        (asked.clearance_broken, "broken"),
        (asked.clearance_holds, "holds"),
    ] {
        assert_eq!(row(session, id).status_word(), word, "{}", name(id));
    }

    assert!(
        row(session, asked.unmeasured).requirement().is_none(),
        "it has no answer because its measure failed"
    );
    let failed = frame::failed_badge(session.landed_pair()).expect("the measure failed");
    assert!(failed.label().starts_with("failed:"), "{}", failed.label());
}

/// **A requirement whose answer is owed is pending, and the badge never
/// says clear beside it.**
///
/// *Breaks if* an owed answer is counted as holding (`checks: clear`),
/// or as undecided.
#[test]
fn a_requirement_whose_answer_is_owed_is_pending() {
    struct Owing;
    impl CertifyService for Owing {
        fn submit(&mut self, _: CertifyRequest) {}
        fn cancel(&mut self) {}
        fn poll(&mut self) -> Option<CertifyDone> {
            None
        }
        fn forget(&mut self) {}
        fn busy(&self) -> bool {
            false
        }
    }
    let tol = Tol::witness();
    let (doc, blocks) = blocks(tol);
    let mut session = DocSession::inline(doc, tol).with_certifier(Box::new(Owing));
    session.pump();
    let id = clearance_at_least(&mut session, blocks, 0.02);
    session.pump();
    assert_eq!(row(&session, id).status_word(), "pending");
    let badge = badge(&session);
    assert!(badge.label().contains("pending"), "{}", badge.label());
    assert!(!badge.label().contains("requirement"), "{}", badge.label());
    assert_eq!(badge.tone(), Tone::Advisory);
}

/// The patches `index` draws of the faces `name` picks on `block`'s copy.
fn patches(
    session: &DocSession,
    index: &PickIndex,
    block: RecipeNodeId,
    pick: impl Fn(RecipeNodeId, &StableName) -> bool,
) -> BTreeSet<u32> {
    let [copy] = session.committed_doc().placements_of(block)[..] else {
        panic!("each block is placed once");
    };
    let (_, run) = session.landed_pair().expect("landed");
    let faces = Selector::of(NamePat::of_kind(EntityKind::Face));
    let ids: BTreeSet<u32> = select(run, copy, &faces)
        .expect("a pattern that can match here")
        .into_iter()
        .filter(|name| pick(copy, name))
        .flat_map(|name| {
            index.ids_of_target(&FaceSelection {
                name,
                node: copy,
                body: 0,
            })
        })
        .collect();
    assert!(!ids.is_empty(), "the premise: the faces are drawn");
    ids
}

/// The wall at `x = at` of `block`'s copy.
fn wall(session: &DocSession, block: RecipeNodeId, at: f64) -> FaceSelection {
    let [copy] = session.committed_doc().placements_of(block)[..] else {
        panic!("each block is placed once");
    };
    let (_, run) = session.landed_pair().expect("landed");
    select(run, copy, &Selector::of(NamePat::of_kind(EntityKind::Face)))
        .expect("a pattern that can match here")
        .into_iter()
        .find(|name| {
            pncad::select::face_frame(run, copy, name)
                .is_ok_and(|pose| (pose.origin.x - at).abs() < 1e-9 && pose.axis.x.abs() > 0.5)
        })
        .map(|name| FaceSelection {
            name,
            node: copy,
            body: 0,
        })
        .unwrap_or_else(|| panic!("the block has a wall at x = {at}"))
}

/// `session`'s site mark over its index.
fn mark(session: &DocSession, index: &PickIndex) -> viewer::marks::SiteMark {
    let (doc, run) = session.landed_pair().expect("landed");
    let broken = session.broken_sites(&session.requirement_rows());
    viewer::marks::site(index, doc, run, &broken, &session.display_view())
}

/// **A broken requirement's two faces are marked, and nothing else's
/// are**: a distance's the two caps it was asked of, a clearance's
/// the two its answer names, though it was asked of whole bodies, or the
/// walls it was asked of.
/// One that holds, asked of the same faces, marks nothing. The caps are
/// asked of the block, which is not drawn: its placed copy is, and it is
/// marked there.
///
/// *Breaks if* a requirement that holds is marked, one asked of a body
/// that is drawn as its copy lights nothing, a broken clearance
/// marks its whole bodies or nothing, or one of the two faces is
/// dropped.
#[test]
fn a_broken_requirement_marks_its_two_faces() {
    let tol = Tol::witness();
    let (doc, blocks) = blocks(tol);
    let ends = caps(&doc, blocks[0], tol);
    let landed = |doc| {
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        session
    };

    let (holding, _) = distance_at_least(&doc, ends.clone(), 0.005, tol);
    let mut session = landed(holding);
    clearance_at_least(&mut session, blocks, 0.005);
    session.pump();
    assert_eq!(
        mark(&session, &common::plate_index(&session)),
        viewer::marks::SiteMark::default(),
        "the part meets both"
    );

    let (broken, id) = distance_at_least(&doc, ends.clone(), 0.02, tol);
    let session = landed(broken);
    let index = common::plate_index(&session);
    let lit = mark(&session, &index);
    let two_caps = patches(&session, &index, blocks[0], |_, name| {
        ends.iter().any(|end| end.name == *name)
    });
    assert_eq!(lit.faces, two_caps, "the two caps it was asked of");
    assert_eq!(lit.broken, BTreeSet::from([id]));
    assert!(lit.anchors.contains_key(&id), "a callout stands there");
    assert!(lit.unlit.is_empty(), "{:?}", lit.unlit);

    let mut session = landed(doc);
    let id = clearance_at_least(&mut session, blocks, 0.02);
    session.pump();
    let index = common::plate_index(&session);
    let lit = mark(&session, &index);
    let witness = session.witness(id).expect("its answer has a pair").faces;
    let named: BTreeSet<u32> = witness
        .iter()
        .flat_map(|face| index.ids_of_target(face))
        .collect();
    assert_eq!(named.len(), 2, "the premise: one face of each block");
    assert_eq!(lit.faces, named, "the pair its answer names");
    assert_eq!(lit.broken, BTreeSet::from([id]));

    // Asked of the two walls that face each other.
    let walls = [(blocks[0], SIDE), (blocks[1], SIDE + GAP)].map(|(block, at)| {
        let face = wall(&session, block, at);
        (AssertedSeat::Face(face.clone()), face)
    });
    let [(a, left), (b, right)] = walls;
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    let id = asked_of(&mut session, a, b, 0.02);
    session.pump();
    let index = common::plate_index(&session);
    let lit = mark(&session, &index);
    let facing: BTreeSet<u32> = [left, right]
        .iter()
        .flat_map(|face| index.ids_of_target(face))
        .collect();
    assert_eq!(lit.faces, facing, "the walls it was asked of");
    assert_eq!(lit.broken, BTreeSet::from([id]));
}

/// **A requirement asked of a face and a body marks the faces alone, and
/// says why a place it is about is not marked**: the wall it was asked of
/// and the two its answer names, though it was asked of the whole right
/// block; and with the blocks hidden, that its place is on a hidden body.
///
/// *Breaks if* a whole body is kept beside a part that is named (an entry
/// more, unlit as `WholeBody`), or a hidden place is said by nothing.
#[test]
fn a_broken_requirement_says_which_of_its_places_is_not_marked() {
    use viewer::marks::{SiteMark, requirement_unlit};
    let tol = Tol::witness();
    let (doc, blocks) = blocks(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let face = wall(&session, blocks[0], SIDE);
    let id = asked_of(
        &mut session,
        AssertedSeat::Face(face),
        AssertedSeat::Body(blocks[1].into()),
        0.02,
    );
    session.pump();
    let sites = session.broken_sites(&session.requirement_rows());
    let [site] = &sites[..] else {
        panic!("one is broken: {sites:?}");
    };
    assert!(
        site.entities.iter().all(|entity| entity.name.is_some()),
        "a whole body beside its faces: {site:?}"
    );
    let index = common::plate_index(&session);
    let lit = mark(&session, &index);
    assert_eq!(requirement_unlit(&lit, id), None, "both are drawn");
    let hidden = session.perform(SessionOp::SetSpaceHidden {
        space: pncad::document::VarId::WORLD,
        hidden: true,
    });
    assert!(hidden.refusal.is_none(), "{:?}", hidden.refusal);
    session.pump();
    let lit = mark(&session, &common::plate_index(&session));
    assert_eq!(
        requirement_unlit(&lit, id).as_deref(),
        Some("a place it is about is lit nowhere: the body it lies on is hidden")
    );
    assert_eq!(requirement_unlit(&SiteMark::default(), id), None);
}

/// **A face is marked on every body drawn where it is**: with a fillet
/// of the right block failed, that block stands in for it where its copy
/// is drawn too, and the face the answer names is marked on both, so the
/// one drawn last does not cover the mark.
///
/// *Breaks if* the copy, or the stand-in, is left unmarked: one mark for
/// two.
#[test]
fn a_broken_requirement_is_marked_on_a_stand_in_and_on_the_copy() {
    let tol = Tol::witness();
    let (doc, blocks) = blocks(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let id = clearance_at_least(&mut session, blocks, 0.02);
    session.pump();
    let edge = {
        let (_, run) = session.landed_pair().expect("landed");
        pncad::select::all_edges(run, blocks[1])
            .into_iter()
            .next()
            .expect("a block has edges")
    };
    let failed = session.perform(SessionOp::AddFillet {
        target: blocks[1],
        radius: len(10.0),
        selection: vec![edge],
    });
    assert!(failed.refusal.is_none(), "{:?}", failed.refusal);
    session.pump();
    session.pump();
    let index = common::plate_index(&session);
    let drawn: Vec<RecipeNodeId> = index.parts().iter().map(|part| part.node()).collect();
    let [copy] = session.committed_doc().placements_of(blocks[1])[..] else {
        panic!("each block is placed once");
    };
    assert!(
        drawn.contains(&blocks[1]) && drawn.contains(&copy),
        "the premise: the block and its copy are both drawn: {drawn:?}"
    );
    let named = session.witness(id).expect("its answer has a pair").faces[1]
        .name
        .clone();
    let lit = mark(&session, &index);
    let marked = [blocks[1], copy].map(|node| {
        index
            .ids_of_target(&FaceSelection {
                name: named.clone(),
                node,
                body: 0,
            })
            .iter()
            .filter(|face| lit.faces.contains(face))
            .count()
    });
    assert_eq!(marked, [1, 1], "on the stand-in, and on the copy");
}

/// **Several broken at once are each marked, and a face two of them
/// read names both on hover.**
///
/// *Breaks if* the marks of one replace another's, or the hover says
/// that a requirement "failed".
#[test]
fn several_broken_requirements_are_each_marked() {
    let tol = Tol::witness();
    let (doc, blocks) = blocks(tol);
    let ends = caps(&doc, blocks[0], tol);
    let (doc, first) = distance_at_least(&doc, ends.clone(), 0.02, tol);
    let (doc, second) = distance_at_least(&doc, ends.clone(), 0.03, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let third = clearance_at_least(&mut session, blocks, 0.02);
    session.pump();
    let index = common::plate_index(&session);
    let lit = mark(&session, &index);
    assert_eq!(lit.broken, BTreeSet::from([first, second, third]));
    assert_eq!(
        lit.anchors.keys().copied().collect::<BTreeSet<_>>(),
        lit.broken,
        "each has a place for its callout"
    );
    let doc = session.committed_doc();
    let [copy] = doc.placements_of(blocks[0])[..] else {
        panic!("placed once");
    };
    let over = viewer::session::Hovered::Face(FaceSelection {
        name: ends[0].name.clone(),
        node: copy,
        body: 0,
    });
    let name = |id| viewer::nodes::name_of(doc, id);
    assert_eq!(
        viewer::marks::site_said(&lit, doc, Some(&over)),
        Some(format!(
            "where {} is broken; where {} is broken",
            name(first),
            name(second)
        ))
    );
}

/// **Driven: the person who wrote the requirement is told, wherever
/// they look.** A document with a broken distance and a broken
/// clearance, nothing selected, starts with the badge counting them;
/// the Checks window lists them and its link selects one; and the
/// picture has their callouts and their faces' colour.
///
/// Red on a toolbar that counts the registry's findings alone: it reads
/// `checks: clear`, and the window `no findings`.
#[cfg(feature = "app")]
#[test]
fn driven_a_broken_requirement_is_said_without_being_selected() {
    use viewer::app::drive::Driver;
    use viewer::session::Selection;
    let tol = Tol::witness();
    let (doc, blocks) = blocks(tol);
    let ends = caps(&doc, blocks[0], tol);
    let (doc, distance) = distance_at_least(&doc, ends, 0.02, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let clearance = clearance_at_least(&mut session, blocks, 0.02);
    let doc = session.committed_doc().clone();
    let [distance_name, clearance_name] =
        [distance, clearance].map(|id| viewer::nodes::name_of(&doc, id));

    let mut driver = Driver::start_on(
        common::tempdir("requirement-broken-driven").join("prefs.toml"),
        tol,
        Some(doc),
    )
    .expect("the app starts");
    driver.settle().expect("settles");
    let badge = driver
        .screen()
        .iter()
        .find(|landed| landed.text.starts_with("checks:"))
        .unwrap_or_else(|| panic!("the checks badge: {}", driver.dump()))
        .text
        .clone();
    assert!(
        badge.starts_with("checks: 2 requirements broken"),
        "the badge counts them first: {badge}"
    );
    for name in [&distance_name, &clearance_name] {
        assert!(
            driver.shows(&format!("{name} is broken")),
            "its callout: {}",
            driver.dump()
        );
    }

    driver.click(&badge, 0).expect("the badge opens the window");
    driver.settle().expect("settles");
    let window = driver
        .screen()
        .iter()
        .find(|landed| landed.text == "Checks")
        .unwrap_or_else(|| panic!("the window: {}", driver.dump()))
        .allocated;
    let link = driver
        .screen()
        .iter()
        .find(|landed| landed.text == distance_name && landed.allocated.top() > window.bottom())
        .unwrap_or_else(|| panic!("the window lists it: {}", driver.dump()))
        .allocated
        .center();
    driver
        .click_at(link, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
        .expect("the link is pressed");
    driver.settle().expect("settles");
    assert!(
        matches!(driver.session().selection(), Selection::Node(n) if *n == distance),
        "the link selects the requirement: {:?}",
        driver.session().selection()
    );
}
