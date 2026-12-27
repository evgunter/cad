//! **A refused boolean says where it stands in its operands' names**
//! ([`NodeErrorKind::site`]): each entity the kernel cites, read in the
//! table of the operand it lies in and tagged by that operand's read
//! and place, or said unnamed with why.
//!
//! A pair's site names its operands' entities; a combine's keeps which
//! of its runs refused; a fold step's key of the body folded so far is
//! the member entities its name is made of; and a key the run minted,
//! which no operand holds, is said, not dropped.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{desc, insert, len, slid};
use editor_core::{
    Bodies, Evaluation, NaryAt, Node, NodeErrorKind, NotNamed, ProfileDoc, RecipeNodeId, SiteEntry,
    SiteName, SiteOn, SiteOperand, StableName, VarId, all_edges, all_faces, straight,
};
use geom_core::Tol;

/// Each entry's operand and name, failing on one said unnamed or
/// carrying a point.
fn named(site: &[SiteEntry]) -> Vec<(SiteOperand, StableName)> {
    site.iter()
        .map(|e| match e {
            SiteEntry {
                on: SiteOn::Operand(at),
                cited: SiteName::Named(name),
                point: None,
            } => (*at, name.clone()),
            other => panic!("an entry named in its operand, with no point: {other:?}"),
        })
        .collect()
}

fn read_of(doc: &ProfileDoc, id: RecipeNodeId) -> VarId {
    doc.output(id, 0).expect("a body's read")
}

fn faces(ev: &Evaluation<f64>, read: VarId) -> BTreeSet<StableName> {
    all_faces(ev, read).into_iter().collect()
}

/// A unit block `x`; `x` united with a clasp that touches it along two of its
/// upright edges, each face of the block on one plane with a face of the
/// clasp's; and `x`'s two halves across x = 0.5, each in `x`'s space. A
/// boolean of the two refuses on the block's shell
/// (`work/boxfinish/a-body-met-with-itself-refuses-coincident-shell-where-two-of-its-faces-only-touch.md`).
fn clasped() -> (ProfileDoc, [RecipeNodeId; 4]) {
    let doc = ProfileDoc::empty_derived("node-failure-site", Tol::witness());
    let (doc, x) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let outline = vec![
        (-1.0, -2.0),
        (3.0, -2.0),
        (3.0, 2.0),
        (1.0, 2.0),
        (1.0, 1.0),
        (2.0, 1.0),
        (2.0, -1.0),
        (0.0, -1.0),
        (0.0, 0.0),
        (-1.0, 0.0),
    ];
    let (doc, clasp) = insert(doc, Node::Profile(desc(vec![outline])));
    let (doc, clasp) = insert(
        doc,
        Node::Extrude {
            profile: clasp.into(),
            distance: len(1.0),
            slide: straight(),
        },
    );
    let (doc, clasp) = slid(doc, x, clasp, [0.0, 0.0, 0.0]);
    let (doc, clasped) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![clasp.into(), x.into()]),
        },
    );
    let (doc, p) = block_on(doc, x, (0.0, 0.5), (0.0, 1.0), 0.0, 1.0);
    let (doc, q) = block_on(doc, x, (0.5, 1.0), (0.0, 1.0), 0.0, 1.0);
    (doc, [x, clasped, p, q])
}

/// **A pair's site names its operand's faces**: the clasped block less
/// the block refuses `CoincidentShell` on its tool's shell, which is
/// that block's six faces, by their names in its table, at place 1; the
/// union of the block and the clasped block refuses on the block's
/// shell at place 0, and keeps the pair the n-ary door judged.
#[test]
fn a_pair_refusal_names_its_operands_faces() {
    let (doc, [x, clasped, ..]) = clasped();
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: clasped.into(),
            tool: x.into(),
        },
    );
    let (doc, joined) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![x.into(), clasped.into()]),
        },
    );
    let ev = run(&doc);
    let x_read = read_of(&doc, x);
    let x_faces = faces(&ev, x_read);
    assert_eq!(x_faces.len(), 6, "the block's faces");

    let Some(kind @ NodeErrorKind::Boolean { error, site }) = failure(&ev, cut) else {
        panic!("the cut refuses: {:?}", failure(&ev, cut));
    };
    assert!(
        matches!(
            **error,
            topo::BooleanError::CoincidentShell {
                operand: topo::Operand::B,
                ..
            }
        ),
        "the cut refuses on its tool's shell: {error:?}"
    );
    assert_eq!(site.at, None, "a pair's own run");
    let cited = named(&site.entries);
    assert!(
        cited.iter().all(|(at, _)| *at
            == SiteOperand {
                read: x_read,
                member: Some(1)
            }),
        "the cut's site lies in its tool, place 1: {cited:?}"
    );
    assert_eq!(
        cited
            .iter()
            .map(|(_, n)| n.clone())
            .collect::<BTreeSet<_>>(),
        x_faces,
        "the tool's shell is its every face"
    );
    assert_eq!(cited.len(), 6, "each face once");
    assert_eq!(kind.site().len(), 6, "the node's site is the arm's");

    let Some(NodeErrorKind::Boolean { error, site }) = failure(&ev, joined) else {
        panic!("the union refuses: {:?}", failure(&ev, joined));
    };
    assert!(
        matches!(
            **error,
            topo::BooleanError::CoincidentShell {
                operand: topo::Operand::A,
                ..
            }
        ),
        "the union refuses on its first member's shell: {error:?}"
    );
    assert_eq!(
        site.at,
        Some(NaryAt::Judgement { a: 0, b: 1 }),
        "two members are judged as one pair, 0 against 1"
    );
    let cited = named(&site.entries);
    assert!(
        cited.iter().all(|(at, _)| *at
            == SiteOperand {
                read: x_read,
                member: Some(0)
            }),
        "the union's site lies in its first member: {cited:?}"
    );
    assert_eq!(
        cited
            .iter()
            .map(|(_, n)| n.clone())
            .collect::<BTreeSet<_>>(),
        x_faces,
        "the first member's shell is its every face"
    );
}

/// **A fold step's key of the body folded so far reads back to member
/// faces**: the two halves of the block and the clasped block refuse at
/// the step folding in the clasped block, on the halves' union's shell.
/// That shell is each half's faces but the wall the two share, by the
/// halves' own names, and nothing of the clasped block.
#[test]
fn a_fold_steps_accumulated_shell_reads_back_to_its_members_faces() {
    let (doc, [_, clasped, p, q]) = clasped();
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![p.into(), q.into(), clasped.into()]),
        },
    );
    let ev = run(&doc);
    let Some(NodeErrorKind::FoldStep {
        member: 2,
        read,
        refusal,
    }) = failure(&ev, u)
    else {
        panic!(
            "the step folding in the clasped block refuses: {:?}",
            failure(&ev, u)
        );
    };
    assert_eq!(*read, read_of(&doc, clasped), "the step's member's read");
    let NodeErrorKind::Boolean { error, site } = refusal.as_ref() else {
        panic!("the step refuses in the boolean: {refusal:?}");
    };
    assert!(
        matches!(
            **error,
            topo::BooleanError::CoincidentShell {
                operand: topo::Operand::A,
                ..
            }
        ),
        "the step refuses on the folded body's shell: {error:?}"
    );
    assert_eq!(site.at, None, "a step is named by the step");
    assert_eq!(
        failure(&ev, u).map(|k| k.site().len()),
        Some(site.entries.len()),
        "the node's site is its fold step's"
    );
    let cited = named(&site.entries);
    for (i, half) in [p, q].into_iter().enumerate() {
        let at = SiteOperand {
            read: read_of(&doc, half),
            member: Some(u32::try_from(i).unwrap()),
        };
        let of: BTreeSet<StableName> = cited
            .iter()
            .filter(|(o, _)| *o == at)
            .map(|(_, n)| n.clone())
            .collect();
        let held = faces(&ev, at.read);
        assert!(
            of.is_subset(&held),
            "member {i}'s cited names are its faces: {of:?}"
        );
        assert_eq!(
            of.len(),
            5,
            "member {i}: every face but the shared wall: {of:?}"
        );
    }
    assert_eq!(
        cited.len(),
        10,
        "every entry lies in one half, each face once: {cited:?}"
    );
}

/// **A crossing on the folded body is its member edge and face, and a
/// vertex the run minted is said**: the plate, two wedges and the bridge
/// over them, the bridge folded last, refuse the step folding it in
/// (`work/tang/an-edge-crossing-two-wedges-about-a-contact-line-is-unbuilt.md`)
/// at a vertex of the folded body, where the first wedge's edge crosses
/// the plate's top, and a vertex of the bridge's that the sweep minted.
/// Swapping the first two members swaps their places in the site.
#[test]
fn a_folded_crossing_reads_as_member_cells_and_a_minted_vertex_is_said() {
    let doc = ProfileDoc::empty_derived("node-failure-site-bridge", Tol::witness());
    let (doc, m) = crate::union_pinch_member_order::bridging(doc);
    let [plate, a, _, bridge] = m[..] else {
        unreachable!("the plate, two wedges and the bridge")
    };
    let (doc, u) = crate::fixture::union_over(doc, &m);
    let (doc, swapped) = crate::fixture::union_over(doc, &[a, plate, m[2], bridge]);
    let ev = run(&doc);
    let bridge_body = ev
        .read_body(read_of(&doc, bridge), 0)
        .expect("the bridge evaluated")
        .expect("the bridge holds its body");
    for (union, [plate_at, a_at]) in [(u, [0, 1]), (swapped, [1, 0])] {
        let Some(NodeErrorKind::FoldStep {
            member: 3, refusal, ..
        }) = failure(&ev, union)
        else {
            panic!(
                "the step folding in the bridge refuses: {:?}",
                failure(&ev, union)
            );
        };
        let NodeErrorKind::Boolean { error, site } = refusal.as_ref() else {
            panic!("the step refuses in the boolean: {refusal:?}");
        };
        assert!(
            matches!(
                **error,
                topo::BooleanError::CrossingsAlongAContactLine { .. }
            ),
            "the step refuses two germs on the line: {error:?}"
        );
        assert_eq!(site.at, None, "a step is named by the step");
        let [crossing @ .., minted] = site.entries.as_slice() else {
            panic!("the crossing's member cells and the bridge's vertex: {site:?}");
        };
        let [(face_at, face), (edge_at, edge)]: [_; 2] = named(crossing)
            .try_into()
            .unwrap_or_else(|c| panic!("the crossing is a face and an edge: {c:?}"));
        assert_eq!(
            face_at,
            SiteOperand {
                read: read_of(&doc, plate),
                member: Some(plate_at)
            },
            "the crossing's face is the plate's, at its place"
        );
        assert!(
            faces(&ev, face_at.read).contains(&face),
            "a face of the plate's table: {face:?}"
        );
        assert_eq!(
            edge_at,
            SiteOperand {
                read: read_of(&doc, a),
                member: Some(a_at)
            },
            "the crossing's edge is the first wedge's, at its place"
        );
        assert!(
            all_edges(&ev, edge_at.read).contains(&edge),
            "an edge of the wedge's table: {edge:?}"
        );
        let SiteEntry {
            on: SiteOn::Operand(minted_at),
            cited:
                SiteName::NotNamed {
                    key: topo::EntityId::Vertex(v),
                    why: NotNamed::Minted,
                },
            point: None,
        } = minted
        else {
            panic!("the bridge's minted vertex is said, not held: {minted:?}");
        };
        assert_eq!(
            *minted_at,
            SiteOperand {
                read: read_of(&doc, bridge),
                member: Some(3)
            },
            "the minted vertex lies in the bridge, at its place"
        );
        assert!(
            bridge_body.body().vertices().all(|(k, _)| k != *v),
            "the bridge holds no vertex at the cited key"
        );
    }
}
