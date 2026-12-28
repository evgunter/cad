//! **The picture draws bodies, not placements** (`crates/viewer/README.md`,
//! *The picture draws bodies*): a body is drawn unless an operation reads
//! it as a body; a read of one member takes that member alone; a `⊔` is
//! drawn as its pieces; the shown spaces are the world and every space
//! holding a drawn body; a drawn body the product slot does not reach is
//! tinted; free-move admits any shown space but the world's; hide is
//! keyed by body and by space.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use common::asm;
use pncad::document::{Doc, DocumentId, Node, ProfileDoc, ProfileProgram, RecipeNodeId, VarId};
use pncad::geom_core::Tol;
use pncad::workspace::Workspace;
use viewer::display::{AdmissionFault, DisplayFault};
use viewer::pickindex::PickIndex;
use viewer::scene::SceneMesh;
use viewer::session::{DocSession, Refusal, SessionOp};
use viewer::world;

/// The box's side and depth: plate-scale, so `common::plate_index`'s δ
/// draws it.
const SIDE: f64 = 0.02;
const DEPTH: f64 = 0.01;

/// A square extruded `DEPTH`, its profile at the plane origin offset by
/// `x`: the document and the extrude, which nothing places.
fn extrude(doc: &Doc<ProfileProgram>, x: f64, tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, profile) = common::inserted(doc, common::rectangle([x, 0.0], SIDE, SIDE), tol);
    common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(DEPTH),
            slide: pncad::document::straight(),
        },
        tol,
    )
}

/// An inline session over `doc`, landed.
fn landed(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}

/// Whether every corner `index` draws under `session`'s display view
/// carries the outside-the-product flag, and whether any does.
fn outside_flags(index: &PickIndex, session: &DocSession) -> (bool, bool) {
    let scene = index.scene_for(&session.display_view()).expect("a scene");
    let flagged = |word: &u32| word & SceneMesh::FLAG_OUTSIDE != 0;
    assert!(!scene.flags().is_empty(), "the premise: something is drawn");
    (
        scene.flags().iter().all(flagged),
        scene.flags().iter().any(flagged),
    )
}

/// **A construction nothing places is drawn at once, in its own space,
/// pickable as itself and tinted as outside the product; placed into the
/// world and put in the product, its own picture goes and the copy is
/// drawn untinted, while a sibling nothing reads stays drawn and
/// tinted.**
///
/// *Breaks if* the picture draws placements alone (nothing is drawn at
/// first), a pick on the construction seats anything but it, the tint
/// is not carried, or a placement's source stays drawn beside its copy.
#[test]
fn a_construction_nothing_places_is_drawn_tinted_and_goes_once_placed() {
    let tol = Tol::witness();
    let (doc, body) = extrude(&Doc::empty_derived("picture-construction", tol), 0.0, tol);
    let session = landed(doc.clone(), tol);
    let own = doc.node_space(body).expect("a construction has a space");
    assert_ne!(own, VarId::WORLD);
    assert_eq!(
        world::drawn_nodes(&doc, &session.run_standing()),
        vec![body]
    );
    assert_eq!(
        world::shown_spaces(&doc, &session.run_standing()),
        BTreeSet::from([VarId::WORLD, own]),
        "the construction's own space is shown"
    );
    let index = common::plate_index(&session);
    let hit = index
        .face_at(
            session.landed_pair().expect("landed").1,
            &common::down_at(SIDE / 2.0, SIDE / 2.0),
        )
        .expect("the pick answers")
        .expect("the ray meets the construction");
    assert_eq!(hit.node, body, "a pick on the construction is on it");
    assert_eq!(world::original_of(&doc, hit.node), body, "and seats it");
    assert!(index.is_outside(body, 0), "the product reads nothing");
    assert_eq!(
        outside_flags(&index, &session),
        (true, true),
        "every corner is tinted"
    );

    // Placed into the world, beside a sibling nothing reads.
    let (doc, sibling) = extrude(&doc, 2.0 * SIDE, tol);
    let (doc, copy) = common::placed(&doc, body, tol);
    let session = landed(doc.clone(), tol);
    assert_eq!(
        world::drawn_nodes(&doc, &session.run_standing()),
        vec![sibling, copy],
        "the copy's source leaves the picture; the sibling stays"
    );
    let sibling_space = doc.node_space(sibling).expect("its own space");
    assert_eq!(
        world::shown_spaces(&doc, &session.run_standing()),
        BTreeSet::from([VarId::WORLD, sibling_space]),
        "the placed body's own space is no longer shown"
    );
    let index = common::plate_index(&session);
    assert!(!index.is_outside(copy, 0), "the product reads the copy");
    assert!(index.is_outside(sibling, 0), "and not the sibling");
    assert_eq!(outside_flags(&index, &session), (false, true));
}

/// **A fillet of a construction is drawn in its place**: the fillet
/// reads the body as its input, through the selection it blends, so the
/// body leaves the picture and the fillet is drawn where it stood.
///
/// *Breaks if* a selection's body is not read as a body (both drawn), or
/// the fillet is not drawn (nothing places it).
#[test]
fn a_fillet_of_a_construction_draws_the_fillet_alone() {
    let tol = Tol::witness();
    let (doc, body) = extrude(&Doc::empty_derived("picture-fillet", tol), 0.0, tol);
    let mut session = landed(doc, tol);
    let edges = {
        let eval = session.evaluation().expect("landed");
        pncad::select::all_edges(eval, body)
    };
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: body,
            radius: common::len(0.001),
            selection: edges,
        },
    );
    session.pump();
    let doc = session.committed_doc().clone();
    assert_eq!(
        world::drawn_nodes(&doc, &session.run_standing()),
        vec![fillet]
    );
    let index = common::plate_index(&session);
    assert!(index.ids_of_node(body).is_empty(), "the input is not drawn");
    assert!(!index.ids_of_node(fillet).is_empty(), "the fillet is");
}

/// The bench's post, an instance moved into a space of its own, and a
/// row of three of its copies placed into that same space: the stored
/// assembly, the instance, its space and the family.
pub(crate) fn family_in_an_instances_space(
    tag: &str,
    tol: Tol,
) -> (
    asm::Bench,
    std::path::PathBuf,
    RecipeNodeId,
    VarId,
    RecipeNodeId,
) {
    let bench = asm::bench(tag, tol);
    let mut doc = ProfileDoc::empty(DocumentId::derive(&format!("picture-{tag}")), tol);
    let instance = common::insert_into(&mut doc, crate::fixture::mated_instance(bench.post), tol);
    let (doc, space) = crate::fixture::into_new_space(doc, instance);
    let (doc, _, family) = crate::fixture::linear(doc, instance, [0.05, 0.0, 0.0], 1.0, 3);
    let mut ws = Workspace::open(&bench.dir).expect("the store opens");
    let path = ws
        .create(&doc, &[], pncad::workspace::Missing::Refuse, tol)
        .expect("the assembly stores");
    (bench, path, instance, space, family)
}

/// The session over the stored assembly at `path`, landed.
pub(crate) fn opened(path: std::path::PathBuf, tol: Tol) -> DocSession {
    let mut session = DocSession::inline(Doc::empty_derived("picture-boot", tol), tol);
    let outcome = session.perform(SessionOp::Open(path));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    session
}

/// **A family placed into an instance's own space shows that space,
/// draws every member and not the instance** — member 0 stands where
/// the instance stood. The family targets the space and reads the
/// instance; it is the read, not the target, that takes the instance
/// over. Then **a read of member 1 alone takes member 1 alone**.
///
/// *Breaks if* a placement into a space hides it (the space is not
/// shown), a family's source stays drawn, or a member read takes the
/// whole family or another member.
#[test]
fn a_family_in_an_instances_space_draws_its_members_and_a_member_read_takes_one() {
    let tol = Tol::witness();
    let (bench, path, instance, space, family) = family_in_an_instances_space("family", tol);
    let session = opened(path.clone(), tol);
    let doc = session.committed_doc().clone();
    assert_eq!(doc.node_space(family), Some(space), "placed into the space");
    assert!(
        world::shown_spaces(&doc, &session.run_standing()).contains(&space),
        "the instance's space is shown"
    );
    assert_eq!(
        world::drawn_nodes(&doc, &session.run_standing()),
        vec![family]
    );
    let index = asm::index_of(&session);
    assert!(
        index.ids_of_node(instance).is_empty(),
        "the instance is read"
    );
    for member in 0..3 {
        assert!(
            !index.ids_in(family, member).is_empty(),
            "member {member} is drawn"
        );
    }

    // Member 1, read alone, placed into the same space.
    let (doc, read) = common::member_read(&doc, family, 1, tol);
    let mut ws = Workspace::open(&bench.dir).expect("the store opens");
    ws.resave(
        &doc,
        pncad::workspace::Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        tol,
    )
    .expect("the assembly stores");
    let session = opened(path, tol);
    let index = asm::index_of(&session);
    assert!(index.ids_in(family, 1).is_empty(), "member 1 is taken");
    for member in [0, 2] {
        assert!(
            !index.ids_in(family, member).is_empty(),
            "member {member} stays drawn"
        );
    }
    assert!(!index.ids_of_node(read).is_empty(), "the read is drawn");
}

/// **A `⊔` is drawn as its pieces**: the product's `⊔` of two world
/// copies draws each copy as itself, and a hide of the `⊔` takes both.
///
/// *Breaks if* a `⊔`'s operands are hidden with nothing drawn for them,
/// or a body's hide does not reach the pieces drawn for it.
#[test]
fn a_disjoint_union_is_drawn_as_its_pieces() {
    let tol = Tol::witness();
    let (doc, a) = extrude(&Doc::empty_derived("picture-pieces", tol), 0.0, tol);
    let (doc, b) = extrude(&doc, 2.0 * SIDE, tol);
    let (doc, a_copy) = common::placed(&doc, a, tol);
    let (doc, b_copy) = common::placed(&doc, b, tol);
    let assemble = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .expect("the product reads the world's copies");
    assert!(matches!(doc.node(assemble), Some(Node::Assemble { .. })));
    let mut session = landed(doc.clone(), tol);
    let drawn = world::drawn_bodies(&doc, &session.run_standing());
    assert_eq!(
        drawn
            .iter()
            .map(|d| (d.node, d.within.clone()))
            .collect::<Vec<_>>(),
        vec![(a_copy, vec![assemble]), (b_copy, vec![assemble])],
        "each copy, as a piece of the product's ⊔"
    );
    let index = common::plate_index(&session);
    assert!(
        index
            .scene_for(&session.display_view())
            .expect("a scene")
            .stats()
            .triangles
            > 0
    );
    let hidden = session.perform(SessionOp::SetBodyOn {
        node: assemble,
        on: false,
    });
    assert!(hidden.refusal.is_none(), "{:?}", hidden.refusal);
    assert_eq!(
        index
            .scene_for(&session.display_view())
            .expect("a scene")
            .stats()
            .triangles,
        0,
        "the ⊔'s hide takes every piece"
    );
}

/// **Free-move opens on a construction's space, moving what is drawn
/// there, and refuses the world; a space's hide takes every body drawn
/// in it.**
///
/// *Breaks if* the probe is gated on a node kind (the construction is
/// refused), the world is admitted, the frame does not reach the
/// construction, or a space's hide does not drop its bodies.
#[test]
fn free_move_opens_on_a_constructions_space_and_refuses_the_world() {
    let tol = Tol::witness();
    let (doc, body) = extrude(&Doc::empty_derived("picture-free-move", tol), 0.0, tol);
    let (doc, other) = extrude(&doc, 2.0 * SIDE, tol);
    let (doc, copy) = common::placed(&doc, other, tol);
    let mut session = landed(doc.clone(), tol);
    let own = doc.node_space(body).expect("its own space");
    let probe = editor_core::test_support::shift([0.0, 0.0, 0.03]);
    for op in [
        SessionOp::BeginFreeMove { node: body },
        SessionOp::PreviewFreeMove {
            node: body,
            frame: probe.into(),
        },
        SessionOp::CommitFreeMove { node: body },
    ] {
        let outcome = session.perform(op.clone());
        assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
    }
    assert_eq!(
        viewer::test_support::held_frame(session.display().free_move_of(own)),
        viewer::test_support::held_frame(Some(&probe))
    );
    let view = session.display_view();
    assert_eq!(
        viewer::test_support::held_frame(view.moved_nodes.get(&body)),
        viewer::test_support::held_frame(Some(&probe))
    );
    assert!(!view.moved_nodes.contains_key(&copy), "the world stays");

    match session
        .perform(SessionOp::BeginFreeMove { node: copy })
        .refusal
    {
        Some(Refusal::Display(DisplayFault::Admission(AdmissionFault::InTheWorld { node }))) => {
            assert_eq!(node.id(), copy);
        }
        other => panic!("a body in the world refuses typed, got {other:?}"),
    }

    let index = common::plate_index(&session);
    let full = index
        .scene_for(&session.display_view())
        .expect("a scene")
        .stats()
        .triangles;
    let hidden = session.perform(SessionOp::SetSpaceHidden {
        space: own,
        hidden: true,
    });
    assert!(hidden.refusal.is_none(), "{:?}", hidden.refusal);
    let shown = index
        .scene_for(&session.display_view())
        .expect("a scene")
        .stats()
        .triangles;
    assert!(
        0 < shown && shown < full,
        "the space's body leaves the picture and the world's stays: {shown} of {full}"
    );
    assert!(
        matches!(
            session
                .perform(SessionOp::SetSpaceHidden {
                    space: VarId::new(0, test_utils::refusal::tagged(77)),
                    hidden: true,
                })
                .refusal,
            Some(Refusal::Display(DisplayFault::Admission(
                AdmissionFault::NotASpace { .. }
            )))
        ),
        "a variable that is no space refuses"
    );
}

/// A row of `count` copies of `body` in its own space over a fresh index
/// `name`, stepped clear along `x`: the document and the family.
fn row_of(
    doc: Doc<ProfileProgram>,
    body: RecipeNodeId,
    name: &str,
    count: i64,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, k) = crate::fixture::index(doc, name, count);
    crate::fixture::family_of(
        doc,
        body,
        crate::fixture::slides_along(k, [1.0, 0.0, 0.0], 2.0 * SIDE),
    )
}

/// A family over a fresh index `name` of `count` members, each reading
/// one member of `family` by `at(index)`, standing where it stands.
fn reads_by_index(
    doc: Doc<ProfileProgram>,
    family: impl Into<pncad::document::Operand>,
    name: &str,
    count: i64,
    at: impl Fn(VarId) -> pncad::document::Formula,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, k) = crate::fixture::index(doc, name, count);
    let family = family.into();
    let (node, _) = world::read_output(&doc, &family).expect("an operation's output");
    let space = crate::fixture::space(&doc, node);
    let (doc, reads) = crate::fixture::insert(
        doc,
        Node::place(
            pncad::document::BodyRead::indexed(family, vec![at(k)]),
            pncad::document::Operand::Var(space),
            pncad::document::stand().bundle(),
        ),
    );
    // The reads are their binder's yield (D10 `[repetition]`).
    (crate::fixture::yielded(doc, reads), reads)
}

/// The members of `node` the picture draws, as the index holds them.
fn members_drawn(index: &PickIndex, node: RecipeNodeId, count: u32) -> Vec<u32> {
    (0..count)
        .filter(|&member| !index.ids_in(node, member).is_empty())
        .collect()
}

/// **A read of members by an index takes the members its index ranges
/// over, and no other**: `ys[k] = xs[k]` over two takes members 0 and 1
/// of three, `ys[k] = xs[k + 1]` takes 1 and 2, and a family of one
/// reading `xs[j]` takes member 0; each time the members no read names
/// stay drawn.
///
/// *Breaks if* an indexed read whose member only an evaluation knows
/// takes the whole family (nothing of `xs` drawn), or the index is
/// evaluated once rather than per member of the reader.
#[test]
fn a_read_by_index_takes_the_members_its_index_names() {
    use pncad::document::{Dimension, Formula};
    let tol = Tol::witness();
    let count = |k| Formula::var(k, Dimension::Count);
    type At = Box<dyn Fn(VarId) -> Formula>;
    let cases: [(&str, i64, At, Vec<u32>); 3] = [
        ("same", 2, Box::new(count), vec![2]),
        (
            "next",
            2,
            Box::new(move |k| Formula::add(count(k), Formula::count(1)).expect("a count")),
            vec![0],
        ),
        ("one", 1, Box::new(count), vec![1, 2]),
    ];
    for (label, readers, at, left) in cases {
        let (doc, body) = extrude(
            &Doc::empty_derived(&format!("picture-index-{label}"), tol),
            0.0,
            tol,
        );
        let (doc, xs) = row_of(doc, body, "k", 3);
        let (doc, ys) = reads_by_index(doc, xs, "j", readers, at);
        let session = landed(doc, tol);
        let index = common::plate_index(&session);
        assert_eq!(
            members_drawn(&index, xs, 3),
            left,
            "{label}: xs less what ys reads"
        );
        assert_eq!(
            members_drawn(&index, ys, 3),
            (0..u32::try_from(readers).expect("a count")).collect::<Vec<_>>(),
            "{label}: every member of ys is drawn"
        );
    }
}

/// **A split read at one port takes that half alone**: a copy of the
/// lower half placed into the world leaves the upper half drawn in the
/// body's own space.
///
/// *Breaks if* a port read takes the whole split.
#[test]
fn a_split_half_read_alone_leaves_the_other_half_drawn() {
    use pncad::select::SplitHalf;
    let tol = Tol::witness();
    let (doc, body) = extrude(&Doc::empty_derived("picture-split", tol), 0.0, tol);
    let mut session = landed(doc, tol);
    let plane = common::cut_across(&session, body, DEPTH / 2.0);
    let split = common::session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let (doc, _) = common::placed_read(
        session.committed_doc(),
        pncad::document::Operand::output(split, SplitHalf::Below.port()),
        tol,
    );
    let session = landed(doc, tol);
    let index = common::plate_index(&session);
    assert_eq!(
        members_drawn(&index, split, 2),
        vec![SplitHalf::Above.output_body()],
        "the half nothing reads stays drawn"
    );
}

/// **A split of each member draws every half, each picked as itself**: a
/// ray from above meets each member's upper half and one from below its
/// lower, by the split and that half's own index; the pick is said by its
/// side, is read in its own half's names, and seats its own member. A copy
/// of one half copies that half: of one member's lower half, and of every
/// member's.
///
/// *Breaks if* the viewport says the split is not drawn, if a pick on one
/// half answers another's body, or if a copy of a half is read as another.
#[test]
fn a_split_of_each_member_is_drawn_and_picked_half_by_half() {
    use pncad::document::{BodyRead, Dimension, Formula, Operand};
    use pncad::select::At;
    let tol = Tol::witness();
    let (doc, body) = extrude(&Doc::empty_derived("picture-split-each", tol), 0.0, tol);
    let (doc, xs) = row_of(doc, body, "k", 3);
    let mut session = landed(doc, tol);
    let plane = common::cut_across(&session, body, DEPTH / 4.0);
    let split = common::session_insert(
        &mut session,
        SessionOp::EachMember(viewer::session::EachMember::Split {
            target: xs.into(),
            plane,
        }),
    );
    session.pump();
    let index = common::plate_index(&session);
    assert!(index.undrawn().is_empty(), "{:?}", index.undrawn());
    assert_eq!(members_drawn(&index, split, 8), vec![0, 1, 2, 3, 4, 5]);
    assert!(
        members_drawn(&index, xs, 3).is_empty(),
        "the split reads it"
    );
    let doc = session.committed_doc();
    let (_, eval) = session.landed_pair().expect("landed");
    for member in 0..3_u32 {
        let x = 2.0 * SIDE * f64::from(member) + SIDE / 4.0;
        let from = [common::down_at(x, SIDE / 2.0), common::up_at(x, SIDE / 2.0)];
        for (port, ray) in (0_u8..).zip(from) {
            let what = format!("member {member}, port {port}");
            let met = common::displayed_face_at(&session, &index, &ray);
            assert_eq!(met.node, split, "{what}");
            assert_eq!(met.body, world::half_body(member, port), "{what}");
            let said = viewer::nodes::spelled_body(doc, met.node, met.body);
            let side = ["above", "below"][usize::from(port)];
            assert!(said.contains(side), "{what}: {said}");
            assert_eq!(
                world::seat_read(doc, split, Some(met.body)),
                (split, Some(port))
            );
            let seat = world::seat_member(doc, split, met.body);
            assert_eq!(seat, Some((split, vec![i64::from(member)])), "{what}");
            let on = viewer::nodes::DrawnBody::new(split, met.body);
            let at = viewer::marks::named_at(eval, on).expect("a half is read by its port");
            assert_eq!(
                at,
                At::Read(doc.output(split, port).expect("a port")),
                "{what}"
            );
            let table = eval.table_at(at).expect("its names");
            assert!(table.lookup(&met.name).is_some(), "{what}: its own names");
            let stands = viewer::nodes::pick_resolution(doc, eval, met.node, met.body, &met.name);
            assert!(
                matches!(stands, pncad::select::Resolution::Resolved(_)),
                "{what}: the panel resolves the pick: {stands:?}"
            );
        }
    }

    let below = Operand::output(split, 1);
    let copied = |doc: &Doc<ProfileProgram>, copy, body| {
        world::copy_source(doc, copy, body).map(|source| (source.operation, source.body))
    };
    let (every, copies) = reads_by_index(doc.clone(), below.clone(), "j", 3, |k| {
        Formula::var(k, Dimension::Count)
    });
    let (one, copy) = common::inserted(
        doc,
        Node::place(
            BodyRead::indexed(below, vec![Formula::count(1)]),
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    for member in 0..3 {
        let half = world::half_body(member, 1);
        assert_eq!(copied(&every, copies, member), Some((split, half)), "every");
    }
    let half = world::half_body(1, 1);
    assert_eq!(copied(&one, copy, 0), Some((split, half)), "member 1's");
    let index = common::plate_index(&landed(one, tol));
    assert_eq!(
        members_drawn(&index, split, 6),
        vec![0, 1, 2, 4, 5],
        "and is drawn by its copy alone"
    );
}

/// **A half that the plane misses is drawn nowhere, and takes nothing with
/// it**: every half that a split holds is drawn, where the product lists
/// each by name. A row stacked along z, its plane through the second
/// member, below the others or above; the same with more members typed
/// later, and a row of one that grows past the plane; and a split of one
/// body that the plane misses.
///
/// *Breaks if* one empty half leaves the whole split undrawn.
#[test]
fn a_half_the_plane_misses_blanks_no_other() {
    use viewer::session::{EachMember, PatternDirection, PatternRuleSpec};
    let tol = Tol::witness();
    let (doc, raw) = extrude(&Doc::empty_derived("picture-missed", tol), 0.0, tol);
    let (doc, body) = common::placed(&doc, raw, tol);
    let shows = |session: &DocSession, split, want: &[u32], what: &str| {
        let index = common::plate_index(session);
        assert!(index.undrawn().is_empty(), "{what}: {:?}", index.undrawn());
        assert_eq!(members_drawn(&index, split, 12), want, "{what}");
    };
    // How many members, where the plane is, the halves held, the count typed
    // later, and the halves held then.
    let cases = [
        (3, 2.5 * DEPTH, vec![1, 2, 3, 4], 5, vec![1, 2, 3, 4, 6, 8]),
        (1, 0.5 * DEPTH, vec![0, 1], 3, vec![0, 1, 2, 4]),
        (2, 9.0 * DEPTH, vec![1, 3], 1, vec![1]),
    ];
    for (count, by, held, later, then) in cases {
        let what = format!("{count} members, the plane at {by}");
        let mut session = landed(doc.clone(), tol);
        let row = SessionOp::AddPattern {
            input: body.into(),
            count,
            rule: PatternRuleSpec::Linear {
                direction: PatternDirection::Axis(pncad::document::TargetAxis::Z),
                spacing: common::len(2.0 * DEPTH),
            },
        };
        let row = common::session_insert(&mut session, row);
        session.pump();
        let plane = common::cut_across(&session, body, by);
        let split = SessionOp::EachMember(EachMember::Split {
            target: row.into(),
            plane,
        });
        let split = common::session_insert(&mut session, split);
        session.pump();
        shows(&session, split, &held, &what);
        let var = common::family_index(session.committed_doc(), row);
        let value = viewer::props::SlotValue::Count(later);
        let typed = session.perform(SessionOp::SetVariable { var, value });
        assert!(typed.refusal.is_none(), "{what}: {:?}", typed.refusal);
        session.pump();
        shows(&session, split, &then, &format!("{what}, then {later}"));
    }
    for (by, held) in [(9.0 * DEPTH, 1), (-DEPTH, 0)] {
        let mut session = landed(doc.clone(), tol);
        let plane = common::cut_across(&session, body, by);
        let split = SessionOp::AddSplit {
            target: body.into(),
            plane,
        };
        let split = common::session_insert(&mut session, split);
        session.pump();
        shows(&session, split, &[held], &format!("one body, at {by}"));
    }
}

/// **A piece two `⊔`s draw stays drawn until both are hidden**: the
/// product's `⊔` reads two copies, a second `⊔` the first copy again.
/// Hiding the product's `⊔` takes the second copy off and leaves the
/// first, which the other `⊔` still draws; hiding both takes it off.
///
/// *Breaks if* a drawing is keyed by the body alone, so one `⊔`'s hide
/// takes a piece another still draws.
#[test]
fn a_piece_two_unions_draw_stays_until_both_are_hidden() {
    use pncad::document::{Bodies, BodyRead};
    let tol = Tol::witness();
    let (doc, a) = extrude(&Doc::empty_derived("picture-shared-piece", tol), 0.0, tol);
    let (doc, b) = extrude(&doc, 2.0 * SIDE, tol);
    let (doc, a_copy) = common::placed(&doc, a, tol);
    let (doc, b_copy) = common::placed(&doc, b, tol);
    let product = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .expect("the product reads the world's copies");
    let (doc, other) = common::inserted(
        &doc,
        Node::Assemble {
            members: Bodies::spelled(vec![BodyRead::plain(pncad::document::Operand::Node(
                a_copy,
            ))]),
        },
        tol,
    );
    let mut session = landed(doc, tol);
    let hide = |session: &mut DocSession, node| {
        let outcome = session.perform(SessionOp::SetBodyOn { node, on: false });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    };
    hide(&mut session, product);
    let view = session.display_view();
    assert!(view.hides(b_copy, 0), "the product's own piece goes");
    assert!(
        !view.hides(a_copy, 0),
        "the other ⊔ still draws the shared piece"
    );
    hide(&mut session, other);
    assert!(
        session.display_view().hides(a_copy, 0),
        "with both hidden, the piece goes"
    );
}

/// **The product slot's body is always drawn**, whatever reads it: with
/// the product one copy that a union also reads, the copy and the union
/// are both drawn, coincident — a pick there is `Ambiguous`, which is a
/// truthful picture of two bodies in one place — and the other operand,
/// which only the union reads, is not drawn.
///
/// *Breaks if* the product's body is hidden by an operation reading it,
/// or the picture stops drawing the union beside it.
#[test]
fn the_products_body_is_drawn_whatever_reads_it() {
    use pncad::document::{Bodies, BodyRead};
    use pncad::select::HitTestError;
    let tol = Tol::witness();
    let (doc, a) = extrude(&Doc::empty_derived("picture-product-read", tol), 0.0, tol);
    let (doc, b) = extrude(&doc, SIDE / 2.0, tol);
    let (doc, a_copy) = common::placed(&doc, a, tol);
    let (doc, b_copy) = common::placed(&doc, b, tol);
    let (doc, union) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::spelled(vec![
                BodyRead::plain(pncad::document::Operand::Node(a_copy)),
                BodyRead::plain(pncad::document::Operand::Node(b_copy)),
            ]),
        },
        tol,
    );
    let mut session = landed(doc, tol);
    let outcome = session.perform(SessionOp::SetProduct {
        bodies: vec![a_copy.into()],
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(
        world::drawn_nodes(session.committed_doc(), &session.run_standing())
            .into_iter()
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([a_copy, union]),
        "the product's copy and the union; not the copy only the union reads"
    );
    let index = common::plate_index(&session);
    let (_, eval) = session.landed_pair().expect("landed");
    assert!(
        matches!(
            index.face_at(eval, &common::down_at(SIDE / 4.0, SIDE / 2.0)),
            Err(HitTestError::Ambiguous { .. })
        ),
        "the copy and the union coincide there"
    );
}

/// **The copy-to-body door**, and the seat beside it:
/// - a row `P` of a world copy `W` is a copy of `W`: its original is
///   the body at the end of its copies, `W`'s copies are `[P]`, and a
///   pick on it seats `P` itself;
/// - a copy of member 1 of a family names member 1, and is its own
///   original (the variable it reads is the family);
/// - a copy of a body into that body's own space is a copy as one in
///   the world is: the body's copies are both, and its original is the
///   body.
///
/// *Breaks if* families are excluded from the copies, the door drops a
/// copy's member (it reads member 0), a copy into its body's own space
/// is left out of its copies, or a seat reads through a copy to its
/// source.
#[test]
fn a_gesture_reads_a_copy_through_one_door() {
    let tol = Tol::witness();
    let (doc, body) = extrude(&Doc::empty_derived("picture-door", tol), 0.0, tol);
    let (doc, w) = common::placed(&doc, body, tol);
    let (doc, row) = row_of(doc, w, "k", 2);
    let w_out = doc.output(w, 0).expect("a copy");
    assert_eq!(
        world::copy_source(&doc, row, 0).map(|source| source.operation),
        Some(w),
        "the row copies W"
    );
    assert_eq!(
        world::original_of(&doc, row),
        body,
        "and its original is the body W copies"
    );
    assert_eq!(
        world::seat_read(&doc, row, None).0,
        row,
        "a pick on the row seats it"
    );
    assert_eq!(placed_whole(&doc, row), Some(w_out));
    assert_eq!(doc.placements_of_var(w_out), vec![row]);

    // A copy of member 1 of a family, placed into the world.
    let (doc, xs) = row_of(doc, body, "j", 3);
    let (doc, member) = common::inserted(
        &doc,
        Node::place(
            pncad::document::BodyRead::indexed(xs, vec![pncad::document::Formula::count(1)]),
            pncad::document::Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let source = world::copy_source(&doc, member, 0).expect("a copy");
    assert_eq!((source.operation, source.body), (xs, 1), "member 1, not 0");
    assert_eq!(world::original_of(&doc, member), body, "through the family");
    assert_eq!(placed_whole(&doc, member), None);

    // A copy of the body into its own space.
    let own = doc.node_space(body).expect("its own space");
    let (doc, inside) = common::inserted(
        &doc,
        Node::place(
            pncad::document::BodyRead::plain(pncad::document::Operand::Node(body)),
            pncad::document::Operand::Var(own),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let body_out = doc.output(body, 0).expect("a body");
    assert_eq!(
        doc.placements_of_var(body_out),
        vec![w, xs, inside],
        "the row and the copy into the body's own space are copies of the body"
    );
    assert_eq!(world::original_of(&doc, inside), body);
    assert!(
        !doc.placements_of(body).is_empty(),
        "the body is badged placed"
    );
}

/// The body `copy` places whole, through its source; `None` for a copy
/// of a member.
fn placed_whole(doc: &Doc<ProfileProgram>, copy: RecipeNodeId) -> Option<VarId> {
    world::copy_source(doc, copy, 0)
        .filter(|source| !source.member)
        .map(|source| source.body_var)
}
