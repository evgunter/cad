//! **A failure's site is lit on its stand-ins, and said**
//! (`crates/viewer/README.md`, *What the picture shows*; GQ2): the
//! entities a refused node's site names on the bodies it reads are lit in
//! a lane of their own on those bodies' stand-ins ([`viewer::marks::site`]),
//! a hover on one names the failure, the failed row says every entry of
//! the site, the ones nothing can light among them, and the mark follows
//! a free-moved stand-in as every mark does.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use pncad::document::{
    Bodies, BodyRead, Doc, Frame, Node, NodeErrorKind, Operand, ProfileProgram, RecipeNodeId,
};
use pncad::geom_core::Tol;
use viewer::pickindex::PickIndex;
use viewer::scene::SceneMesh;
use viewer::session::{DocSession, FaceSelection, Hovered, SessionOp};
use viewer::tree::RowStatus;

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
        },
        tol,
    );
    common::world_copy(&doc, body, tol)
}

/// The block side, and a block `SIDE` square and `SIDE` tall at the
/// origin, with a pocket sunk up into it from its bottom face: the
/// document, the block and the pocketed block.
const SIDE: f64 = 0.02;

fn pocketed(name: &str, tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc = Doc::empty_derived(name, tol);
    let (doc, block) = world_block(&doc, [0.0, 0.0], [SIDE, SIDE], SIDE, tol);
    let (doc, pocket) = world_block(&doc, [0.001, 0.015], [0.004, 0.004], SIDE / 2.0, tol);
    let (doc, pocketed) = common::inserted(
        &doc,
        Node::Subtract {
            from: block.into(),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(pocket))]),
        },
        tol,
    );
    (doc, block, pocketed)
}

/// An inline session over `doc`, landed.
fn landed(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}

/// The patches `index` draws of `node`'s body, as a set.
fn patches(index: &PickIndex, node: RecipeNodeId) -> BTreeSet<u32> {
    index.ids_of_node(node).into_iter().collect()
}

/// `session`'s landed run's site mark, over its index.
fn site(session: &DocSession, index: &PickIndex) -> viewer::marks::SiteMark {
    viewer::marks::site(
        index,
        session.evaluation().expect("landed"),
        &session.display_view(),
    )
}

/// **A pair's site lights its operand's faces on that operand's
/// stand-in.** The pocketed block less the block refuses on the block's
/// shell (`CoincidentShell` on `B`), which its site names as the block's
/// six faces. The block is drawn as a stand-in for the cut, and exactly
/// its patches are lit, none of the pocketed block's; the scene carries
/// the site flag on those corners alone; a hover on a lit face names the
/// cut and its error; and the cut's row says every entry.
///
/// *Breaks if* the site lights the wrong operand (a swapped side or a
/// read mapped to the other stand-in), drops an entry, or the scene
/// flags a patch the site does not name.
#[test]
fn a_pair_cut_lights_its_tools_faces_on_its_stand_in() {
    let tol = Tol::witness();
    let (doc, block, pocketed) = pocketed("site-pair", tol);
    let (doc, cut) = common::inserted(
        &doc,
        Node::Subtract {
            from: pocketed.into(),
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
    let (block_ids, pocketed_ids) = (patches(&index, block), patches(&index, pocketed));
    assert_eq!(index.stands_in_for(block, 0), Some(cut), "the premise");
    assert_eq!(
        mark.faces, block_ids,
        "exactly the block's patches are lit: its six faces"
    );
    assert!(
        mark.faces.is_disjoint(&pocketed_ids),
        "nothing of the pocketed block is lit"
    );
    assert!(
        mark.lit.values().all(|&failed| failed == cut),
        "every lit entity is the cut's site"
    );

    let scene = index
        .scene_marked(&session.display_view(), &BTreeSet::new(), &mark.faces)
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
        viewer::marks::site_said(&mark, run, doc, Some(&hover)),
        Some(format!(
            "where {} failed: {}",
            viewer::tree::spelled(&doc.spoken(cut)),
            error.spoken(doc, run)
        )),
        "a hover on a lit face names the failure"
    );

    let rows = viewer::tree::rows(doc, Some(run), &viewer::parts::PartFiles::default());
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
    let (doc, block, pocketed) = pocketed("site-poisoned", tol);
    let (doc, cut) = common::inserted(
        &doc,
        Node::Subtract {
            from: pocketed.into(),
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
    assert_eq!(index.stands_in_for(beside, 0), Some(union), "the premise");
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
    let rows = viewer::tree::rows(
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
/// to.** The block's two halves and the pocketed block refuse at the step
/// folding in the pocketed block, on the halves' union's shell. The lit
/// patches are on the two halves only, every face of each but the wall
/// they share, and nothing of the pocketed block.
///
/// *Breaks if* an accumulated key is not read back to members, or is
/// read back to the wrong one.
#[test]
fn a_folds_accumulated_shell_lights_its_members_faces() {
    let tol = Tol::witness();
    let (doc, _, pocketed) = pocketed("site-fold", tol);
    let (doc, p) = world_block(&doc, [0.0, 0.0], [SIDE / 2.0, SIDE], SIDE, tol);
    let (doc, q) = world_block(&doc, [SIDE / 2.0, 0.0], [SIDE / 2.0, SIDE], SIDE, tol);
    let (doc, union) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::spelled(
                [p, q, pocketed]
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
        "the premise: the step folding in the pocketed block refuses: {:?}",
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
        mark.faces.is_disjoint(&patches(&index, pocketed)),
        "nothing of the pocketed block is lit"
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
    let lines: Vec<String> = viewer::tree::site_lines(&doc, &kind)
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
/// the lit edge is drawn 50 mm up.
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
    let before = site(&session, &common::plate_index(&session)).segments;
    assert!(!before.is_empty(), "the premise: the edge is lit");

    let lift = 0.05;
    for op in [
        SessionOp::BeginFreeMove { node: body },
        SessionOp::PreviewFreeMove {
            node: body,
            frame: Frame::translation([0.0, 0.0, lift]),
        },
        SessionOp::CommitFreeMove { node: body },
    ] {
        let outcome = session.perform(op.clone());
        assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
    }
    let after = site(&session, &common::plate_index(&session)).segments;
    assert_eq!(after.len(), before.len(), "the same legs");
    for (a, b) in before.iter().zip(&after) {
        let moved = [a[0], a[1], a[2] + lift as f32];
        assert!(
            moved.iter().zip(b).all(|(m, b)| (m - b).abs() < 1e-6),
            "a leg at {a:?} is drawn at {b:?}, not lifted by {lift}"
        );
    }
}
