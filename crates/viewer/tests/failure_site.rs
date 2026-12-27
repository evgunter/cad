//! **A failure's site is lit on the bodies it reads, and said**
//! (`crates/viewer/README.md`, *What the picture shows*; GQ2): the
//! entities a refused node's site names on the bodies it reads are lit in
//! a lane of their own on every drawn part carrying those bodies
//! ([`viewer::marks::site`]), whichever reader the part answers; a hover
//! on one names the failure; the failed row says every entry of the
//! site, and why one lights nothing; and the mark follows a free-moved
//! stand-in as every mark does.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use pncad::document::{
    Bodies, BodyRead, Doc, Node, NodeErrorKind, Operand, ProfileProgram, RecipeNodeId,
};
use pncad::geom_core::Tol;
use viewer::nodes::RowStatus;
use viewer::pickindex::PickIndex;
use viewer::scene::SceneMesh;
use viewer::session::{DocSession, FaceSelection, Hovered, SessionOp};

/// A `w` × `h` block `depth` tall with its corner at `at`, placed into
/// the world: the document and its copy.
fn world_block(
    doc: &Doc<ProfileProgram>,
    at: [f64; 2],
    [w, h]: [f64; 2],
    depth: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, profile) = common::inserted(doc, common::rectangle(at, w, h), tol);
    let (doc, body) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(depth),
            slide: pncad::document::straight(),
        },
        tol,
    );
    common::world_copy(&doc, body, tol)
}

/// The block's side.
const SIDE: f64 = 0.02;

/// A block `SIDE` square and `SIDE` tall at the origin, and its union with a
/// clasp that touches it along two of its upright edges, each face of the
/// block on one plane with a face of the clasp's: the document, the block and
/// the clasped block. A boolean of the two refuses on the block's shell
/// (`work/boxfinish/a-body-met-with-itself-refuses-coincident-shell-where-two-of-its-faces-only-touch.md`).
fn clasped(name: &str, tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc = Doc::empty_derived(name, tol);
    let (doc, block) = world_block(&doc, [0.0, 0.0], [SIDE, SIDE], SIDE, tol);
    let whole = [4.0 * SIDE, 4.0 * SIDE];
    let (mut doc, mut clasp) = world_block(&doc, [-SIDE, -2.0 * SIDE], whole, SIDE, tol);
    for (at, size) in [
        ([-2.0 * SIDE, 0.0], [3.0 * SIDE, 3.0 * SIDE]),
        ([0.0, -SIDE], [2.0 * SIDE, 2.0 * SIDE]),
    ] {
        let tool;
        (doc, tool) = world_block(&doc, at, size, SIDE, tol);
        (doc, clasp) = cut_of(&doc, clasp, tool, tol);
    }
    let (doc, clasped) = union_of(&doc, &[clasp, block], tol);
    (doc, block, clasped)
}

/// An inline session over `doc`, landed.
fn landed(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}

/// The readers with no value `node`'s drawn body stands in for.
fn readers(index: &PickIndex, node: RecipeNodeId) -> &[RecipeNodeId] {
    index
        .stands_in_for(node, 0)
        .map_or(&[], |stand_in| stand_in.readers)
}

/// The patches `index` draws of `node`'s body, as a set.
fn patches(index: &PickIndex, node: RecipeNodeId) -> BTreeSet<u32> {
    index.ids_of_node(node).into_iter().collect()
}

/// `session`'s landed run's site mark, over its index.
fn site(session: &DocSession, index: &PickIndex) -> viewer::marks::SiteMark {
    let (doc, run) = session.landed_pair().expect("landed");
    let broken = session.broken_sites(&session.requirement_rows());
    viewer::marks::site(index, doc, run, &broken, &session.display_view())
}

/// **A pair's site lights its operand's faces on that operand's
/// stand-in.** The clasped block less the block refuses on the block's
/// shell (`CoincidentShell` on `B`), which its site names as the block's
/// six faces. The block is drawn as a stand-in for the cut, and exactly
/// its patches are lit, none of the clasped block's; the scene carries
/// the site flag on those corners alone; a hover on a lit face names the
/// cut and not its error; and the cut's row says every entry.
///
/// *Breaks if* the site lights the wrong operand (a swapped side),
/// drops an entry, or the scene flags a patch the site does not name. A
/// read mapped to another drawn body is
/// [`a_site_on_one_copy_is_lit_on_that_copy_alone`]'s.
#[test]
fn a_pair_cut_lights_its_tools_faces_on_its_stand_in() {
    let tol = Tol::witness();
    let (doc, block, clasped) = clasped("site-pair", tol);
    let (doc, cut) = common::inserted(
        &doc,
        Node::Subtract {
            from: clasped.into(),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(block))]),
        },
        tol,
    );
    let session = landed(doc, tol);
    let doc = session.committed_doc();
    let run = session.evaluation().expect("landed");
    let error = run.node_error(cut).expect("the premise: the cut refuses");
    assert!(
        matches!(&error.kind, NodeErrorKind::Boolean { error, .. }
            if matches!(**error, pncad::topo::BooleanError::CoincidentShell { .. })),
        "the premise: the cut refuses on a coincident shell: {:?}",
        error.kind
    );
    assert_eq!(
        error.kind.site().len(),
        6,
        "the premise: the block's six faces"
    );

    let index = common::plate_index(&session);
    let mark = site(&session, &index);
    let (block_ids, clasped_ids) = (patches(&index, block), patches(&index, clasped));
    assert_eq!(readers(&index, block), [cut], "the premise");
    assert_eq!(
        mark.faces, block_ids,
        "exactly the block's patches are lit: its six faces"
    );
    assert!(
        mark.faces.is_disjoint(&clasped_ids),
        "nothing of the clasped block is lit"
    );
    assert!(
        mark.lit
            .values()
            .all(|failed| failed == &BTreeSet::from([cut])),
        "every lit entity is the cut's site"
    );

    let scene = index
        .scene_marked(
            &session.display_view(),
            &BTreeSet::new(),
            &mark.faces,
            &std::collections::BTreeMap::new(),
        )
        .expect("a scene");
    let flagged: BTreeSet<u32> = scene
        .flags()
        .iter()
        .zip(scene.ids())
        .filter(|(flag, _)| **flag & SceneMesh::FLAG_SITE != 0)
        .map(|(_, id)| *id)
        .collect();
    assert_eq!(flagged, block_ids, "the scene flags the lit patches alone");

    let face = *block_ids.first().expect("the block draws a patch");
    let hover = Hovered::Face(FaceSelection {
        name: index.name_of(face).expect("a drawn patch is named").clone(),
        node: block,
        body: 0,
    });
    assert_eq!(
        viewer::marks::site_said(&mark, doc, Some(&hover)),
        Some(format!(
            "where {} failed",
            viewer::nodes::spelled(&doc.spoken(cut))
        )),
        "a hover on a lit face says where a failure stands, never what: its words are \
         its node's status"
    );

    let rows = viewer::nodes::rows(doc, Some(run), &viewer::parts::PartFiles::default());
    let RowStatus::Failed { site, .. } = &common::row_of(&rows, cut).status else {
        panic!("the cut's row is failed");
    };
    assert_eq!(site.len(), 6, "the row says every entry: {site:?}");
}

/// **A reader poisoned through a failure lights nothing of its own, and
/// leaves the failure's site lit.** The cut fails as above; a union of
/// the cut with a third block is poisoned through it. The third block is
/// drawn as the union's stand-in and lights nothing, the cut's operand
/// stays lit as the cut's site, and the union's row points at the cut.
#[test]
fn a_poisoned_readers_stand_in_lights_nothing_and_the_failure_stays_lit() {
    let tol = Tol::witness();
    let (doc, block, clasped) = clasped("site-poisoned", tol);
    let (doc, cut) = common::inserted(
        &doc,
        Node::Subtract {
            from: clasped.into(),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(block))]),
        },
        tol,
    );
    let (doc, beside) = world_block(&doc, [0.05, 0.0], [SIDE, SIDE], SIDE, tol);
    let (doc, union) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::spelled(
                [cut, beside]
                    .into_iter()
                    .map(|m| BodyRead::plain(Operand::from(m)))
                    .collect(),
            ),
        },
        tol,
    );
    let session = landed(doc, tol);
    let index = common::plate_index(&session);
    assert_eq!(readers(&index, beside), [union], "the premise");
    let mark = site(&session, &index);
    assert!(
        mark.faces.is_disjoint(&patches(&index, beside)),
        "the poisoned reader's stand-in lights nothing"
    );
    assert_eq!(
        mark.faces,
        patches(&index, block),
        "the cut's site stays lit"
    );
    let rows = viewer::nodes::rows(
        session.committed_doc(),
        session.evaluation(),
        &viewer::parts::PartFiles::default(),
    );
    assert!(
        matches!(common::row_of(&rows, union).status, RowStatus::Poisoned { through, .. } if through == cut),
        "the union's row points at the cut"
    );
}

/// **A fold's accumulated shell lights the member faces it reads back
/// to.** The block's two halves and the clasped block refuse at the step
/// folding in the clasped block, on the halves' union's shell. The lit
/// patches are on the two halves only, every face of each but the wall
/// they share, and nothing of the clasped block.
///
/// *Breaks if* an accumulated key is not read back to members, or is
/// read back to the wrong one.
#[test]
fn a_folds_accumulated_shell_lights_its_members_faces() {
    let tol = Tol::witness();
    let (doc, _, clasped) = clasped("site-fold", tol);
    let (doc, p) = world_block(&doc, [0.0, 0.0], [SIDE / 2.0, SIDE], SIDE, tol);
    let (doc, q) = world_block(&doc, [SIDE / 2.0, 0.0], [SIDE / 2.0, SIDE], SIDE, tol);
    let (doc, union) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::spelled(
                [p, q, clasped]
                    .into_iter()
                    .map(|m| BodyRead::plain(Operand::from(m)))
                    .collect(),
            ),
        },
        tol,
    );
    let session = landed(doc, tol);
    let run = session.evaluation().expect("landed");
    let error = run
        .node_error(union)
        .expect("the premise: the union refuses");
    assert!(
        matches!(error.kind, NodeErrorKind::FoldStep { member: 2, .. }),
        "the premise: the step folding in the clasped block refuses: {:?}",
        error.kind
    );

    let index = common::plate_index(&session);
    let mark = site(&session, &index);
    for half in [p, q] {
        let drawn = patches(&index, half);
        assert_eq!(drawn.len(), 6, "the premise: a half draws its six faces");
        let lit = mark.faces.intersection(&drawn).count();
        assert_eq!(lit, 5, "every face of a half but the shared wall is lit");
    }
    assert!(
        mark.faces.is_disjoint(&patches(&index, clasped)),
        "nothing of the clasped block is lit"
    );
    assert_eq!(
        mark.faces.len(),
        10,
        "the halves' lit faces, and nothing else"
    );
}

/// **An entry no stand-in can light is said, with why.** A site whose
/// entries are a vertex the run minted on an operand, a key of the fold's
/// body before step 2 whose name does not read back, and a key of a body
/// the operation was building: the failed row says each, with its reason
/// and where it lies.
#[test]
fn a_site_entry_nothing_lights_is_said_with_why() {
    use pncad::document::{NotNamed, Site, SiteEntry, SiteName, SiteOn, SiteOperand};
    let tol = Tol::witness();
    let doc = Doc::<ProfileProgram>::empty_derived("site-said", tol);
    let read = pncad::document::VarId::WORLD;
    let said = |on, why| SiteEntry {
        on,
        cited: SiteName::NotNamed {
            key: pncad::topo::EntityId::Vertex(Default::default()),
            why,
        },
        point: None,
    };
    let kind = NodeErrorKind::Boolean {
        error: Box::new(pncad::topo::BooleanError::UnrepresentableResult),
        site: Box::new(Site {
            entries: vec![
                said(
                    SiteOn::Operand(SiteOperand {
                        read,
                        member: Some(1),
                    }),
                    NotNamed::Minted,
                ),
                said(SiteOn::Accumulated { before: 2 }, NotNamed::FoldName),
                said(SiteOn::Built, NotNamed::Built),
            ],
            at: None,
        }),
    };
    let evaluation = editor_core::test_support::evaluate::<f64>(
        &doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        tol,
    );
    let lines: Vec<String> = viewer::nodes::site_lines(
        &doc,
        &evaluation,
        pncad::document::RecipeNodeId::new(0, 1),
        &kind,
    )
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(lines.len(), 3, "every entry is said: {lines:?}");
    for (line, words) in lines.iter().zip([
        ["vertex the operation made", ", on "],
        [
            "does not read back to a member",
            "the members folded before member 2",
        ],
        ["a body the operation was building", "vertex"],
    ]) {
        for word in words {
            assert!(line.contains(word), "{line:?} says {word:?}");
        }
    }
}

/// **The site follows a free-moved stand-in.** A 12 mm fillet of three
/// edges of a 20 mm box in a space of its own refuses where two ends'
/// feet cross, at one of the box's edges; the box is drawn as a stand-in
/// for the fillet with that edge lit. Moved freely up 50 mm, every leg of
/// the lit edge is drawn 50 mm up: under the preview, from the mark taken
/// before it, and once committed.
#[test]
fn the_site_follows_a_free_moved_stand_in() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("site-move", tol), tol);
    let body = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let edges = pncad::select::all_edges(session.evaluation().expect("landed"), body);
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: body,
            radius: common::len(0.012),
            selection: edges.into_iter().take(3).collect(),
        },
    );
    session.pump();
    let run = session.evaluation().expect("landed");
    let error = run
        .node_error(fillet)
        .expect("the premise: the fillet refuses");
    assert!(
        matches!(error.kind, NodeErrorKind::Blend { .. }) && !error.kind.site().is_empty(),
        "the premise: the blend names an edge: {:?}",
        error.kind
    );
    let index = common::plate_index(&session);
    let mark = site(&session, &index);
    let before = mark.segments(&index, &session.display_view());
    assert!(!before.is_empty(), "the premise: the edge is lit");
    let lift = 0.05;
    let lifted = |after: &[[f32; 3]], when: &str| {
        assert_eq!(after.len(), before.len(), "{when}: the same legs");
        for (a, b) in before.iter().zip(after) {
            let moved = [a[0], a[1], a[2] + lift as f32];
            assert!(
                moved.iter().zip(b).all(|(m, b)| (m - b).abs() < 1e-6),
                "{when}: a leg at {a:?} is drawn at {b:?}, not lifted by {lift}"
            );
        }
    };
    for op in [
        SessionOp::BeginFreeMove { node: body },
        SessionOp::PreviewFreeMove {
            node: body,
            frame: editor_core::test_support::shift([0.0, 0.0, lift]).into(),
        },
    ] {
        let outcome = session.perform(op.clone());
        assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
    }
    // The mark is taken once a frame; its legs are drawn under the
    // frame's own display, so a preview moves them with no new mark.
    lifted(&mark.segments(&index, &session.display_view()), "previewed");
    let outcome = session.perform(SessionOp::CommitFreeMove { node: body });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let index = common::plate_index(&session);
    lifted(
        &site(&session, &index).segments(&index, &session.display_view()),
        "committed",
    );
}

/// `from` less `tool`: the document and the cut.
fn cut_of(
    doc: &Doc<ProfileProgram>,
    from: RecipeNodeId,
    tool: RecipeNodeId,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    common::inserted(
        doc,
        Node::Subtract {
            from: from.into(),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(tool))]),
        },
        tol,
    )
}

/// A union of `members`, in order: the document and the union.
fn union_of(
    doc: &Doc<ProfileProgram>,
    members: &[RecipeNodeId],
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    common::inserted(
        doc,
        Node::Union {
            members: Bodies::spelled(
                members
                    .iter()
                    .map(|&m| BodyRead::plain(Operand::from(m)))
                    .collect(),
            ),
        },
        tol,
    )
}

/// **A failure's operand is lit though its stand-in answers another
/// reader first.** The cut fails; a union of the cut and one block half is
/// poisoned through it, and reads that half first in document order;
/// the fold of the two halves and the clasped block then refuses at
/// its third member. The half answers the poisoned union
/// first (`PickIndex::stands_in_for`), and the fold's site is lit on both
/// halves all the same, five faces each, beside the cut's six.
///
/// *Breaks if* the site is read off the first reader a stand-in answers
/// rather than off every failed node (review of PR 7997, M1).
#[test]
fn a_failures_operand_is_lit_where_its_stand_in_answers_another_reader() {
    let tol = Tol::witness();
    let (doc, block, clasped) = clasped("site-two-readers", tol);
    let (doc, cut) = cut_of(&doc, clasped, block, tol);
    let (doc, p) = world_block(&doc, [0.0, 0.0], [SIDE / 2.0, SIDE], SIDE, tol);
    let (doc, q) = world_block(&doc, [SIDE / 2.0, 0.0], [SIDE / 2.0, SIDE], SIDE, tol);
    let (doc, poisoned) = union_of(&doc, &[cut, p], tol);
    let (doc, fold) = union_of(&doc, &[p, q, clasped], tol);
    let session = landed(doc, tol);
    let run = session.evaluation().expect("landed");
    assert!(
        run.node_error(fold).is_some(),
        "the premise: the fold refuses"
    );
    let index = common::plate_index(&session);
    assert_eq!(readers(&index, p), [poisoned, fold], "the premise");
    let mark = site(&session, &index);
    for half in [p, q] {
        let lit = mark.faces.intersection(&patches(&index, half)).count();
        assert_eq!(
            lit, 5,
            "five faces of {half:?} are lit, all but the shared wall"
        );
    }
    assert!(
        patches(&index, block).is_subset(&mark.faces),
        "the cut's site stays lit"
    );
}

/// **One body two failures read is lit for both.** The block is the
/// cut's tool, which refuses on its shell, and the target of a 12 mm
/// fillet of three of its edges, which refuses at one of them. The
/// block's six faces are lit as the cut's site and the edge as the
/// fillet's, and a hover on a lit face names the cut alone.
///
/// *Breaks if* a drawn body lights one failure's site only.
#[test]
fn a_body_two_failures_read_is_lit_for_both() {
    let tol = Tol::witness();
    let (doc, block, clasped) = clasped("site-two-failures", tol);
    let (doc, cut) = cut_of(&doc, clasped, block, tol);
    let mut session = landed(doc, tol);
    let edges = pncad::select::all_edges(session.evaluation().expect("landed"), block);
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: common::len(0.012),
            selection: edges.into_iter().take(3).collect(),
        },
    );
    session.pump();
    let run = session.evaluation().expect("landed");
    assert!(
        run.node_error(cut).is_some() && run.node_error(fillet).is_some(),
        "the premise: both refuse"
    );
    let index = common::plate_index(&session);
    let mark = site(&session, &index);
    assert_eq!(
        mark.faces,
        patches(&index, block),
        "the cut's site: the block's faces"
    );
    assert!(
        !mark.edges.is_empty(),
        "the fillet's site: an edge of the block"
    );
    let failures: BTreeSet<RecipeNodeId> = mark.lit.values().flatten().copied().collect();
    assert_eq!(
        failures,
        BTreeSet::from([cut, fillet]),
        "both failures are lit"
    );
}

/// **A site entry on one copy is lit on that copy alone.** Two
/// placement copies of one extrude carry its names; the cut reads copy
/// `a` as its tool and refuses on its shell. Copy `a`'s faces are lit
/// and none of copy `b`'s, though every name resolves on both.
///
/// *Breaks if* an entry is lit on every drawn body its name resolves on
/// rather than on the bodies carrying its read (review of PR 7997, m1).
#[test]
fn a_site_on_one_copy_is_lit_on_that_copy_alone() {
    let tol = Tol::witness();
    let (doc, _, clasped) = clasped("site-copies", tol);
    let (doc, profile) = common::inserted(&doc, common::rectangle([0.0, 0.0], SIDE, SIDE), tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(SIDE),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, a) = common::inserted(&doc, common::world_place(Operand::Node(extrude)), tol);
    let (doc, b) = common::inserted(&doc, common::world_place(Operand::Node(extrude)), tol);
    let (doc, cut) = cut_of(&doc, clasped, a, tol);
    let session = landed(doc, tol);
    assert!(
        session
            .evaluation()
            .expect("landed")
            .node_error(cut)
            .is_some(),
        "the premise: the cut refuses"
    );
    let index = common::plate_index(&session);
    assert!(
        !patches(&index, b).is_empty(),
        "the premise: copy b is drawn"
    );
    let mark = site(&session, &index);
    assert_eq!(mark.faces, patches(&index, a), "copy a's faces are lit");
    assert!(
        mark.faces.is_disjoint(&patches(&index, b)),
        "nothing of copy b is lit"
    );
}

/// **A named entry the picture lights nothing of is said with why.**
/// The cut's tool is switched off: its six entries light nothing, each
/// held as hidden, and said "lit nowhere: the body it lies on is
/// hidden".
///
/// *Breaks if* an unlit named entry is said as a lit one is.
#[test]
fn a_named_entry_on_a_hidden_body_is_said_hidden() {
    let tol = Tol::witness();
    let (doc, block, clasped) = clasped("site-hidden", tol);
    let (doc, cut) = cut_of(&doc, clasped, block, tol);
    let mut session = landed(doc, tol);
    let outcome = session.perform(SessionOp::SetBodyOn {
        node: block,
        on: false,
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let index = common::plate_index(&session);
    let mark = site(&session, &index);
    assert!(mark.faces.is_empty(), "nothing is lit");
    let why: Vec<viewer::marks::Unlit> = (0..6)
        .map(|entry| *mark.unlit.get(&(cut, entry)).expect("each entry says why"))
        .collect();
    assert!(
        why.iter().all(|&why| why == viewer::marks::Unlit::Hidden),
        "{why:?}"
    );
    let mut rows = viewer::nodes::rows(
        session.committed_doc(),
        session.evaluation(),
        &viewer::parts::PartFiles::default(),
    );
    viewer::marks::say_unlit(&mut rows, &mark);
    let RowStatus::Failed { site, .. } = &common::row_of(&rows, cut).status else {
        panic!("the cut's row is failed");
    };
    assert!(
        site.iter()
            .all(|said| said.unlit == Some("lit nowhere: the body it lies on is hidden")),
        "every entry says why it lights nothing: {site:?}"
    );
}

/// **A failed profile's callout stands on the place its refusal names,
/// and follows it under the display.** A plate with a circle across its
/// right side fails as a crossing, which names the outline's right side
/// first: the callout's anchor (`SiteMark::anchors`) is that side's
/// middle, `(0.04, 0, 0)`; a hover on the outline says where it failed;
/// and a failed profile drawn on a cube's face keeps its anchor on its
/// drawing when the cube's space is free-moved
/// (`PickIndex::stand_in_site`, under the display map).
///
/// *Breaks if* the stand-in gives the callout no place (it docks), the
/// place is not the named segment's, or a moved drawing leaves its
/// callout behind.
#[test]
fn a_failed_profiles_callout_stands_on_its_lit_place_and_moves_with_it() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("site-profile", tol), tol);
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
                common::circle_at([0.04, 0.0], 0.0125).into(),
            ],
        },
    );
    session.pump();
    assert!(
        matches!(
            session
                .evaluation()
                .and_then(|run| run.node_error(profile))
                .map(|e| &e.kind),
            Some(NodeErrorKind::Profile(_))
        ),
        "the premise: the circle crosses the outline"
    );
    let index = common::plate_index(&session);
    let mark = site(&session, &index);
    let near =
        |at: [f64; 3], want: [f64; 3]| at.iter().zip(want).all(|(a, w)| (a - w).abs() < 1e-9);
    let anchor = *mark.anchors.get(&profile).expect("the callout has a place");
    assert!(
        near(anchor, [0.04, 0.0, 0.0]),
        "the right side's middle: {anchor:?}"
    );
    let (doc, _) = session.landed_pair().expect("landed");
    let said = viewer::marks::site_said(&mark, doc, Some(&Hovered::Outline(profile)))
        .expect("a hover on the outline says where it failed");
    assert!(said.contains("failed"), "{said}");

    // Under a display map: a failed profile drawn on a cube's top face,
    // the cube's space free-moved up.
    let mut session = common::inline_without_door(Doc::empty_derived("site-moved", tol), tol);
    let cube = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    session.pump();
    let face = FaceSelection {
        name: pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Face,
            node: cube,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                cube,
                pncad::prelude::CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: cube,
        body: 0,
    };
    let made = session.perform(SessionOp::DrawOnFace {
        face,
        traced: Vec::new(),
        chains: vec![
            common::rectangle_chain([0.0, 0.0], 0.005, 0.005),
            common::rectangle_chain([0.0025, 0.0025], 0.005, 0.005),
        ],
    });
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    let drawn = made.made.expect("a profile");
    session.pump();
    let index = common::plate_index(&session);
    let before = index
        .stand_in_site(drawn, &session.display_view())
        .expect("the failed profile stands in on the face");
    let lift = 0.05;
    for op in [
        SessionOp::BeginFreeMove { node: cube },
        SessionOp::PreviewFreeMove {
            node: cube,
            frame: editor_core::test_support::shift([0.0, 0.0, lift]).into(),
        },
    ] {
        let outcome = session.perform(op.clone());
        assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
    }
    let moved = index
        .stand_in_site(drawn, &session.display_view())
        .expect("still drawn");
    assert!(
        near(
            [moved.x, moved.y, moved.z],
            [before.x, before.y, before.z + lift]
        ),
        "the callout's place moves with the drawing: {before:?} -> {moved:?}"
    );
}

/// **A selected site edge is drawn picked inside its site band.** A
/// fillet too large for its box refuses on an edge it names; selecting
/// that very edge draws it in the selected lane AND keeps it in the
/// site lane, so the band (wider, under the picks: `marks::EdgeLane`)
/// shows either side of the pick — the site stays seen while picked,
/// and the pick still reads as picked.
///
/// *Breaks if* selecting a site edge drops it from the site lane, or
/// the selected mark is not drawn for it.
#[test]
fn a_selected_site_edge_is_in_the_site_band_and_the_selected_mark_both() {
    use pncad::document::{SiteName, SiteOn};
    use viewer::session::{EdgeSelection, Selection};
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("site-picked", tol), tol);
    let body = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let edges = pncad::select::all_edges(session.evaluation().expect("landed"), body);
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: body,
            radius: common::len(0.012),
            selection: edges.into_iter().take(3).collect(),
        },
    );
    session.pump();
    let run = session.evaluation().expect("landed");
    let error = run
        .node_error(fillet)
        .expect("the premise: the fillet refuses");
    let name = (error.kind.site().iter())
        .find_map(|entry| match (&entry.on, &entry.cited) {
            (SiteOn::Operand(_), SiteName::Named(name))
                if name.kind == pncad::prelude::EntityKind::Edge =>
            {
                Some(name.clone())
            }
            _ => None,
        })
        .expect("the premise: the blend names an edge");
    let index = common::plate_index(&session);
    let display = session.display_view();
    let site_legs = site(&session, &index).segments(&index, &display);
    let selection = Selection::Edge(EdgeSelection {
        name,
        node: body,
        body: 0,
    });
    let picked = viewer::marks::edge_overlay(&index, &display, &selection, None).selected;
    assert!(
        !picked.is_empty(),
        "the selected mark is drawn for the site edge"
    );
    for leg in picked.chunks_exact(2) {
        assert!(
            site_legs.chunks_exact(2).any(|site| site == leg),
            "a picked leg {leg:?} is not in the site lane: the band would not show around it"
        );
    }
}

/// **(i) Driven: a failed profile selected to fix it keeps its lit
/// place on screen, with the selection beside it.** A box in the
/// product (the app starts on a product) and, beside it, the crossed
/// profile (an 80 × 50 mm outline and a circle across its right side),
/// which stands in with the crossing lit. Rendered on the window, the
/// site's colour is on screen; the profile's node row clicked (selecting
/// it marks its whole outline), the re-rendered window still shows the
/// site's colour, and the selected mark's colour right beside it (the
/// band either side of the pick). Red if the site lane is drawn over
/// the picks (no selected pixel beside a site pixel), or as narrow as
/// they are (the site is gone while selected). A hover is not driven:
/// the headless driver's viewport picks wait on the GPU id pass.
#[cfg(feature = "app")]
#[test]
fn driven_a_selected_failed_profile_shows_its_site_beside_the_pick() {
    use viewer::app::drive::{Driver, Picture};
    use viewer::session::Selection;
    use viewer::theme::Theme;
    let tol = Tol::witness();
    let mut session =
        common::inline_without_door(Doc::empty_derived("review-site-driven", tol), tol);
    let body = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let added = session.perform(SessionOp::AddToProduct {
        node: body,
        body: None,
    });
    assert!(added.refusal.is_none(), "{:?}", added.refusal);
    session.pump();
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![
                common::rectangle_at([0.12, 0.0], 0.08, 0.05).into(),
                common::circle_at([0.16, 0.0], 0.0125).into(),
            ],
        },
    );
    session.pump();
    assert!(
        session
            .evaluation()
            .expect("landed")
            .node_error(profile)
            .is_some(),
        "the premise: the crossed profile refuses"
    );
    let doc = session.landed_pair().expect("landed").0.clone();
    let mut driver = Driver::start_on(
        common::tempdir("review-site-driven").join("prefs.toml"),
        tol,
        Some(doc),
    )
    .expect("the app starts");
    let (device, queue) =
        pollster::block_on(viewer::app::drive::picture_device()).expect("a device to render on");
    let theme = Theme::DEFAULT;
    let colour = |mark: viewer::theme::Mark| {
        let c = mark.over(theme.body).expect("a colour");
        [c.r, c.g, c.b]
    };
    let (site, selected) = (colour(theme.site), colour(theme.selected));
    let near = |px: [u8; 3], want: [u8; 3]| {
        (0..3).all(|i| (i32::from(px[i]) - i32::from(want[i])).abs() <= 6)
    };
    let viewport = driver.viewport().expect("the viewport was drawn");
    let shot = |driver: &Driver| driver.picture(&device, &queue).expect("the window renders");
    let pixel = |picture: &Picture, x: i32, y: i32| -> [u8; 3] {
        let at = (y as usize * picture.size[0] as usize + x as usize) * 4;
        [picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
    };
    let (x0, x1) = (viewport.left() as i32 + 4, viewport.right() as i32 - 4);
    let (y0, y1) = (viewport.top() as i32 + 4, viewport.bottom() as i32 - 4);
    // Site pixels, selected pixels, and selected pixels flanked by site
    // pixels on both sides along some direction within three pixels:
    // the pick down the middle of a site band.
    let tally = |picture: &Picture| {
        let (mut sites, mut picks, mut flanked) = (0, 0, 0);
        for y in y0..y1 {
            for x in x0..x1 {
                let here = pixel(picture, x, y);
                if near(here, site) {
                    sites += 1;
                }
                if near(here, selected) {
                    picks += 1;
                    let side = |dx: i32, dy: i32| {
                        (1..=3).any(|k| near(pixel(picture, x + k * dx, y + k * dy), site))
                    };
                    if [(1, 0), (0, 1), (1, 1), (1, -1)]
                        .iter()
                        .any(|&(dx, dy)| side(dx, dy) && side(-dx, -dy))
                    {
                        flanked += 1;
                    }
                }
            }
        }
        (sites, picks, flanked)
    };
    driver
        .click("Zoom to fit", 0)
        .expect("the fit is on screen");
    driver.settle().expect("settles");
    let before = tally(&shot(&driver));
    println!("site {site:?} selected {selected:?}; before (sites, picks, flanked) {before:?}");
    // The recipe graph's node for it: rows may share a label (every
    // profile's is "Profile"), so the painting is the one in its row's
    // place among the rows spelled alike.
    let rows = driver.session().node_rows();
    let label = (rows.iter())
        .find(|row| row.id == profile)
        .map(|row| viewer::nodes::spelled(&row.spoken))
        .expect("the profile has a row");
    let nth = (rows.iter())
        .take_while(|row| row.id != profile)
        .filter(|row| viewer::nodes::spelled(&row.spoken) == label)
        .count();
    driver
        .click(&label, nth)
        .expect("the profile's node is on screen");
    driver.settle().expect("settles");
    println!("selection: {:?}", driver.session().selection());
    assert!(
        matches!(driver.session().selection(), Selection::Node(n) if *n == profile),
        "the premise: the row click selects the failed profile"
    );
    let after = tally(&shot(&driver));
    println!("after (sites, picks, flanked) {after:?}");
    assert!(before.0 > 0, "the premise: the crossing is lit on screen");
    assert!(
        after.0 * 4 > before.0,
        "the lit place stays seen while its profile is selected: {} site pixels of {}",
        after.0,
        before.0
    );
    assert!(
        after.2 > 0,
        "the selected outline shows down the middle of the lit place: {} selected pixels, {} \
         flanked by site pixels",
        after.1,
        after.2
    );
}

/// **A failed profile that stands in as a lone point is clickable like
/// any stand-in** (README, the stand-in paragraph: "Clicking them
/// selects the profile"). A circle of radius zero refuses at its one
/// step and stands in as its centre, lit as a cross; the callout stands
/// there. The pick index measures a stand-in's outline from its loops
/// alone (`pickindex::Outline::of`), so a stand-in with no loop has no
/// outline to hover, click or mark as selected. Red at head.
#[test]
fn a_stand_in_that_is_only_its_lit_point_has_an_outline_to_pick() {
    let tol = Tol::witness();
    let mut session =
        common::inline_without_door(Doc::empty_derived("review-lone-point", tol), tol);
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::circle_at([0.03, 0.0], 0.0).into()],
        },
    );
    session.pump();
    let (doc, run) = session.landed_pair().expect("landed");
    let drawn = viewer::sketch::committed(doc, run, 1.0e-4, None);
    let stand_in = (drawn.drawn.iter())
        .find(|p| p.node == profile)
        .expect("the premise: the failed profile stands in");
    let viewer::sketch::OutlineDrawing::StandIn(mark) = &stand_in.kind else {
        panic!("the premise: a stand-in");
    };
    println!("loops {} lit {:?}", stand_in.loops.len(), mark.lit);
    assert!(
        stand_in.loops.is_empty() && mark.lit.len() == 1 && mark.lit[0].len() == 1,
        "the premise: it is drawn as its lit point alone"
    );
    let index = common::plate_index(&session);
    let display = session.display_view();
    assert!(
        index.stand_in_site(profile, &display).is_some(),
        "the premise: its callout stands on the point"
    );
    let outline = index.drawn_outline(profile, &display);
    assert!(
        outline.iter().any(|polyline| !polyline.is_empty()),
        "a stand-in drawn as a point has no outline to pick or to mark selected"
    );
}
