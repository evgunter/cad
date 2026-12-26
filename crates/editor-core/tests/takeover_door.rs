//! **A takeover's rebinds on adversarial results** (`editor_core::take_over`):
//! a world copy of a block `B`, a shell holding `B`'s top read in that
//! copy, and the copy taken over by a result that splits, merges or
//! keeps the top. The door rebinds the held top only where the result
//! carries it as one whole face; a top the result splits keeps no
//! rebind, so the shell reads stale rather than one piece of it.
//!
//! The last row takes over an instance's copy: the held face is spelled
//! in the part's ids, and the result's name for it carries that name
//! inside a name of the host's. The edit doors hold each level of such
//! a name to its own document's log (`edit::check_name_steps`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{insert, len, out, stood};

use editor_core::{
    Bodies, CapEnd, DocEdit, EntityKind, EvalOptions, Node, Operand, ProfileDoc, ProfileProgram,
    RecipeNodeId, RoleSeg, StableName, take_over,
};
use geom_core::Tol;

fn cap(doc: &editor_core::ProfileDoc, node: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![editor_core::test_support::cap_role(
            doc,
            node,
            end,
            geom_core::Tol::witness(),
        )],
    }
}

/// `b`'s world copy, with a shell opening its top: a selection of the
/// copy's body that holds `b`'s top.
fn copy_with_held_top(doc: ProfileDoc, b: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let (doc, copy) = insert(doc, stood(b));
    let copy_out = out(&doc, copy);
    let (doc, _) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(copy_out), vec![cap(&doc, b, CapEnd::End)]),
        },
    );
    (doc, copy)
}

/// The source `copy` reads its body through (VARIABLES VR4), which a
/// takeover redefines.
fn source(doc: &ProfileDoc, copy: RecipeNodeId) -> editor_core::VarId {
    doc.copied_read(copy).expect("a placement reads a source")
}

/// Takes `copy` over with `u` and answers the rebinds written.
fn rebinds(doc: &ProfileDoc, copy: RecipeNodeId, u: RecipeNodeId) -> Vec<DocEdit<ProfileProgram>> {
    take_over(
        doc,
        &[source(doc, copy)],
        &Operand::Node(u),
        &EvalOptions::default(),
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("the takeover applies")
    .edits
    .into_iter()
    .filter(|e| matches!(e, DocEdit::Rebind { .. }))
    .collect()
}

fn union(doc: ProfileDoc, members: Vec<RecipeNodeId>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members.into_iter().map(Into::into).collect()),
        },
    )
}

/// **A face the result splits, one piece merged and one not**: `B`'s top
/// is crossed by a tall rib of `D`, and `D`'s flange, flush with the top,
/// overlaps it on one side of the rib only. In `B ∪ D` the top's far
/// piece is a fragment and its near piece a member of the merged face:
/// the top is split, and a rebind to the merged face would re-seat the
/// held top on one piece of it.
#[test]
fn a_split_top_with_one_piece_merged_is_not_rebound() {
    let doc = ProfileDoc::empty_derived("takeover-split-merged", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, rib) = block_on(doc, b, (1.8, 2.2), (-1.0, 3.0), 0.0, 2.0);
    let (doc, flange) = block_on(doc, b, (2.2, 6.0), (0.0, 2.0), 0.5, 0.5);
    let (doc, d) = union(doc, vec![rib, flange]);
    let (doc, u) = union(doc, vec![b, d]);
    let (doc, copy) = copy_with_held_top(doc, b);
    let written = rebinds(&doc, copy, u);
    assert!(
        written.is_empty(),
        "no piece of the split top is it: {written:?}"
    );
}

/// The same with the three members spelled in one union (the fold).
#[test]
fn a_split_top_in_a_three_member_union_is_not_rebound() {
    let doc = ProfileDoc::empty_derived("takeover-split-merged-3", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, rib) = block_on(doc, b, (1.8, 2.2), (-1.0, 3.0), 0.0, 2.0);
    let (doc, flange) = block_on(doc, b, (2.2, 6.0), (0.0, 2.0), 0.5, 0.5);
    let (doc, u) = union(doc, vec![b, rib, flange]);
    let (doc, copy) = copy_with_held_top(doc, b);
    let written = rebinds(&doc, copy, u);
    assert!(written.is_empty(), "{written:?}");
}

/// **A rib alone splits the top into two fragments**: no carrier.
#[test]
fn a_top_split_into_two_fragments_is_not_rebound() {
    let doc = ProfileDoc::empty_derived("takeover-split", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, rib) = block_on(doc, b, (1.8, 2.2), (-1.0, 3.0), 0.0, 2.0);
    let (doc, u) = union(doc, vec![b, rib]);
    let (doc, copy) = copy_with_held_top(doc, b);
    let written = rebinds(&doc, copy, u);
    assert!(written.is_empty(), "{written:?}");
}

/// **A flush block overlapping a corner**: the top stays one face, its
/// region grown and merged with the block's top, and the held top is
/// rebound to the merged face.
#[test]
fn a_flush_overlap_merges_the_top_and_rebinds_it() {
    let doc = ProfileDoc::empty_derived("takeover-flush", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = copy_with_held_top(doc, b);
    let written = rebinds(&doc, copy, u);
    let [DocEdit::Rebind { from, to, .. }] = written.as_slice() else {
        panic!("one rebind: {written:?}");
    };
    assert_eq!(*from, cap(&doc, b, CapEnd::End));
    assert!(
        matches!(to.path.as_slice(), [RoleSeg::Merged(set)] if set.len() == 2),
        "onto the merged top: {to:?}"
    );
}

/// **A body unioned with itself** (A ∪ A): the union carries each face
/// of the one read once, and the held top is rebound onto that row.
#[test]
fn a_body_unioned_with_itself_rebinds_the_top_once() {
    let doc = ProfileDoc::empty_derived("takeover-self", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, u) = union(doc, vec![b, b]);
    let (doc, copy) = copy_with_held_top(doc, b);
    let written = rebinds(&doc, copy, u);
    assert_eq!(written.len(), 1, "{written:?}");
}

/// **An instance's copy taken over**: a world copy of an instance, a
/// shell holding a lateral face of it (a name spelled in the part's ids,
/// its `Lateral` step the part's), and a fillet of the instance as the
/// result. The result's name for the face holds the instance's mark, a
/// node of the host, around the part's name: the rebind is written,
/// the shell's selection holds a name the copy answers as one face, and
/// the document saves and loads.
#[test]
fn an_instances_copy_taken_over_with_a_lateral_face_held() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    use editor_core::{
        DocumentId, VarId,
        names::{all_edges, all_faces},
    };
    let mut store = PartStore::new();
    let part = ProfileDoc::empty(DocumentId::derive("takeover-part"), Tol::witness());
    let (r, _) = store.insert_part(block(part, (0.0, 1.0), (0.0, 1.0), 1.0), Tol::witness());
    let o = with_resolver(store);
    let host = ProfileDoc::empty_derived("takeover-host", Tol::witness());
    let (host, inst) = insert(
        host,
        Node::instantiate_part(r, Operand::Var(VarId::WORLD), editor_core::stand().bundle()),
    );
    let (host, copy) = insert(host, stood(inst));
    let ev = crate::fixture::run(&host, &o);
    let lateral_face = all_faces(&ev, copy)
        .into_iter()
        .find(|n| n.path.iter().any(|s| matches!(s, RoleSeg::Lateral(_))))
        .expect("the copy holds a lateral face");
    let lateral_edge = all_edges(&ev, inst)
        .into_iter()
        .find(|n| n.path.iter().any(|s| matches!(s, RoleSeg::LateralEdge(_))))
        .expect("the instance holds a lateral edge");
    let copy_out = out(&host, copy);
    let (host, _) = insert(
        host,
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(copy_out), vec![lateral_face.clone()]),
        },
    );
    let inst_out = out(&host, inst);
    let (host, f) = insert(
        host,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::Var(inst_out), vec![lateral_edge]),
        },
    );
    let done = take_over(
        &host,
        &[source(&host, copy)],
        &Operand::Node(f),
        &o,
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("a part-spelled face is rebound, not refused");
    let written: Vec<_> = done
        .edits
        .iter()
        .filter(|e| matches!(e, DocEdit::Rebind { .. }))
        .collect();
    let [DocEdit::Rebind { from, to, .. }] = written.as_slice() else {
        panic!("one rebind: {written:?}");
    };
    assert_eq!(*from, lateral_face, "the part's name, moved");
    assert_eq!(to.node, inst, "onto the name that the fillet marks");
    assert!(
        matches!(to.path.as_slice(), [RoleSeg::Copy(of)] if *of.name() == lateral_face),
        "{to:?}"
    );
    // The shell's selection holds the fillet's name, which the copy's
    // table now answers as one face. (The shell itself then refuses the
    // filleted block's corner, which is geometry's, not the name's.)
    let held = done
        .doc
        .vars()
        .values()
        .filter_map(|v| v.def().select())
        .find(|s| s.body.read == copy_out)
        .expect("the shell's selection");
    assert_eq!(
        held.names,
        vec![to.clone()],
        "the selection holds the new name"
    );
    let ev = crate::fixture::run(&done.doc, &o);
    assert!(
        matches!(
            ev.table(copy_out).and_then(|t| t.lookup(to)),
            Some(editor_core::names::Entry::Unique(_))
        ),
        "the copy holds it as one face"
    );
    // The appearance door holds the same name to the same rule: the
    // fillet's level is the host's, the part's name inside it the
    // part's.
    let doc = editor_core::apply(
        &done.doc,
        &DocEdit::SetAppearance {
            body: copy_out,
            name: to.clone(),
            attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8 {
                r: 1,
                g: 2,
                b: 3,
                a: 255,
            }),
        },
        Tol::witness(),
    )
    .expect("a colour on the new name is admitted")
    .doc;
    let text = editor_core::persist::save(&doc, Tol::witness()).expect("it saves");
    let loaded = editor_core::persist::load(&text, Tol::witness()).expect("and loads");
    assert!(loaded.bit_eq(&doc), "the whole document round-trips");
}

/// **The door evaluates only for a reader**: a copy nothing reads is
/// re-pointed with no evaluation and answers no moved names; a copy a
/// selection reads, or one a reader outside the document holds a name
/// on (`held`), is evaluated, its names answered moved, and its
/// evaluation handed out for the run of the finished document to start
/// from. Goes red if the door evaluates for an unread copy, misses a
/// holder outside the document, or stops handing its run out.
#[test]
fn the_door_evaluates_only_where_something_reads_a_copy() {
    let doc = ProfileDoc::empty_derived("takeover-unread", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let take = |doc: &ProfileDoc, copy, held: &dyn Fn(RecipeNodeId) -> bool| {
        let mut run = editor_core::Recording::start(doc, Tol::witness());
        run.take_over(
            &[source(doc, copy)],
            &Operand::Node(u),
            &[],
            (&EvalOptions::default(), &editor_core::CancelToken::new()),
            None,
            held,
        )
        .expect("the takeover applies")
    };
    let (unread, copy) = insert(doc.clone(), stood(b));
    let none = take(&unread, copy, &|_| false);
    assert!(none.evaluation.is_none(), "nothing reads the copy");
    assert!(none.moved.is_empty(), "and nothing is answered moved");
    let outside = take(&unread, copy, &|node| node == copy);
    assert!(
        outside.evaluation.is_some(),
        "a pick outside holds the copy's top"
    );
    assert!(
        outside.moved.of(copy, &cap(&doc, b, CapEnd::End)).is_some(),
        "its top moved, answered for the holder"
    );
    let (read, copy) = copy_with_held_top(doc, b);
    assert!(
        take(&read, copy, &|_| false).evaluation.is_some(),
        "a shell reads the copy's top"
    );
}

/// **A copy of the copy carries its names as they are**, so a reader of
/// the second copy reads the first's names: the door follows the
/// placement chain, rebinds the reader, and answers the moved names for
/// the second copy too, for a pick held on it. Goes red if the door
/// reads only the copies it re-points.
#[test]
fn a_reader_of_a_copy_of_the_copy_is_rebound() {
    let doc = ProfileDoc::empty_derived("takeover-copy-of-copy", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let (doc, copy2) = insert(doc, stood(copy));
    let copy2_out = out(&doc, copy2);
    let (doc, _) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(copy2_out), vec![cap(&doc, b, CapEnd::End)]),
        },
    );
    let o = EvalOptions::default();
    let done = take_over(
        &doc,
        &[source(&doc, copy)],
        &Operand::Node(u),
        &o,
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("applies");
    assert_eq!(
        rebinds_in(&done.edits),
        1,
        "the second copy's reader is rebound"
    );
    let ev = crate::fixture::run(&done.doc, &o);
    let held = done
        .doc
        .vars()
        .values()
        .filter_map(|v| v.def().select())
        .find(|s| s.body.read == copy2_out)
        .expect("the shell's selection");
    let table = ev.table(copy2_out).expect("the second copy evaluates");
    assert!(
        held.names.iter().all(|n| table.lookup(n).is_some()),
        "the reader of the copy's copy resolves: {:?}",
        held.names
    );
    assert_eq!(
        done.taken.moved.of(copy2, &cap(&doc, b, CapEnd::End)),
        done.taken.moved.of(copy, &cap(&doc, b, CapEnd::End)),
        "the second copy's top moved as the first's did"
    );
    assert!(
        done.taken
            .moved
            .of(copy2, &cap(&doc, b, CapEnd::End))
            .is_some()
    );
}

/// **A source given twice is refused**: redefined once, its copies no
/// longer copy the body the second would read their names from. Goes red
/// if the door takes the repeat.
#[test]
fn a_source_given_twice_is_refused() {
    let doc = ProfileDoc::empty_derived("takeover-twice", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let refused = take_over(
        &doc,
        &[source(&doc, copy), source(&doc, copy)],
        &Operand::Node(u),
        &EvalOptions::default(),
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect_err("a repeat refuses");
    assert!(
        matches!(refused, editor_core::EditError::TakeOverRepeatsCopy { .. }),
        "{refused:?}"
    );
}

fn rebinds_in(edits: &[DocEdit<ProfileProgram>]) -> usize {
    edits
        .iter()
        .filter(|e| matches!(e, DocEdit::Rebind { .. }))
        .count()
}

/// A copy of `b` taken over by `b ∪ f` (a flush block: `b`'s top
/// merges), `link` built on the copy, and a shell holding `b`'s top
/// read in the link's body. Answers the takeover and the shell's
/// selection after it, resolved in the link's table.
fn a_reader_down_a_link(
    name: &str,
    link: impl FnOnce(&ProfileDoc, RecipeNodeId) -> editor_core::AuthoredNode,
) -> (editor_core::TakeOverOutcome, RecipeNodeId, bool) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let node = link(&doc, copy);
    let (doc, l) = insert(doc, node);
    let l_out = out(&doc, l);
    let (doc, _) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(l_out), vec![cap(&doc, b, CapEnd::End)]),
        },
    );
    let o = EvalOptions::default();
    let done = take_over(
        &doc,
        &[source(&doc, copy)],
        &Operand::Node(u),
        &o,
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("applies");
    let ev = crate::fixture::run(&done.doc, &o);
    let held = done
        .doc
        .vars()
        .values()
        .filter_map(|v| v.def().select())
        .find(|s| s.body.read == l_out)
        .expect("the shell's selection");
    let resolves = held
        .names
        .iter()
        .all(|n| ev.table(l_out).is_some_and(|t| t.lookup(n).is_some()));
    (done, l, resolves)
}

/// **A mirror of the copy carries its names as they are**
/// (`verbatim_edge`'s `Reflected`), so a reader of the mirror reads the
/// copy's names: the door follows the chain, and — since the mirror's
/// own plane is a selection on the copy, so the mirror evaluates only
/// once that is rebound — rebinds in rounds until the mirror's reader
/// is rebound too. `Moved` answers for the mirror. Goes red if the
/// chain walk follows placements alone, or the door rebinds in one
/// round.
#[test]
fn a_reader_of_a_mirror_of_the_copy_is_rebound() {
    let (done, mirror, resolves) =
        a_reader_down_a_link("takeover-mirror-of-copy", |doc, copy| Node::Mirror {
            body: copy.into(),
            plane: crate::fixture::plane_on(doc, copy, [0.0, 1.0, 0.5], [1.0, 0.0, 0.0]),
        });
    assert!(resolves, "the mirror's reader resolves after the takeover");
    assert!(
        done.taken
            .moved
            .0
            .get(&mirror)
            .is_some_and(|moved| !moved.is_empty()),
        "and the mirror's names are answered moved"
    );
}

/// **A reader downstream of a mirror of the copy is rebound**: a union
/// of the mirror and a world copy of a block apart from it, and a shell holding `b`'s
/// top as the union carries it from the mirror (`From { read: mirror,
/// of: top }`). The mirror's plane is on the copy, so neither the mirror
/// nor the union evaluates in the round that rebinds that plane; the
/// shell's name has somewhere to move through the mirror's names all
/// the same, so the door runs another round and rebinds it there. Goes
/// red if a downstream name's move is asked only of the tables that
/// evaluated, so the door stops after the plane's round.
#[test]
fn a_reader_downstream_of_a_mirror_of_the_copy_is_rebound() {
    let doc = ProfileDoc::empty_derived("takeover-past-mirror", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let plane = crate::fixture::plane_on(&doc, copy, [0.0, 1.0, 0.5], [1.0, 0.0, 0.0]);
    let (doc, mirror, joined, shell, through_mirror) = past_a_mirror(doc, b, copy, plane);
    let mirror_out = out(&doc, mirror);
    let joined_out = out(&doc, joined);
    let o = EvalOptions::default();
    let before = crate::fixture::run(&doc, &o);
    assert!(
        before
            .table(joined_out)
            .is_some_and(|t| t.lookup(&through_mirror).is_some()),
        "the union carries the mirror's top before the takeover"
    );
    // No reader outside the document holds a name on the mirror, so no
    // round runs for the mirror's own sake.
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    let taken = run
        .take_over(
            &[source(&doc, copy)],
            &Operand::Node(u),
            &[],
            (&o, &editor_core::CancelToken::new()),
            None,
            &|_| false,
        )
        .expect("the takeover applies");
    let done = run.finish().expect("the action finishes").doc;
    let top = taken
        .moved
        .of(mirror, &cap(&doc, b, CapEnd::End))
        .expect("the mirror's top is answered moved")
        .clone();
    let ev = crate::fixture::run(&done, &o);
    assert_eq!(
        held_in(&done, joined_out),
        [StableName {
            kind: EntityKind::Face,
            node: joined,
            path: vec![RoleSeg::From {
                read: mirror_out,
                of: editor_core::NameRef::new(top),
            }],
        }],
        "the shell's name is rebound onto the mirror's moved top"
    );
    assert!(
        held_in(&done, joined_out).iter().all(|n| matches!(
            ev.table(joined_out).and_then(|t| t.lookup(n)),
            Some(editor_core::names::Entry::Unique(_))
        )),
        "and resolves in the union as one entity after the takeover"
    );
    assert!(ev.node_error(shell).is_none(), "and the shell evaluates");
}

/// `b`'s copy mirrored across `plane`, the mirror unioned with a world
/// copy of a block apart from it, and a shell holding `b`'s top as the
/// union carries it from the mirror (`From { read: mirror, of: top }`).
/// Answers the mirror, the union, the shell and the shell's name.
fn past_a_mirror(
    doc: ProfileDoc,
    b: RecipeNodeId,
    copy: RecipeNodeId,
    plane: editor_core::pose::RoleRead<Operand>,
) -> (
    ProfileDoc,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    StableName,
) {
    let (doc, mirror) = insert(
        doc,
        Node::Mirror {
            body: copy.into(),
            plane,
        },
    );
    let (doc, apart) = block(doc, (20.0, 22.0), (0.0, 2.0), 1.0);
    let (doc, apart) = insert(doc, stood(apart));
    let (doc, joined) = union(doc, vec![mirror, apart]);
    let joined_out = out(&doc, joined);
    let through_mirror = StableName {
        kind: EntityKind::Face,
        node: joined,
        path: vec![RoleSeg::From {
            read: out(&doc, mirror),
            of: editor_core::NameRef::new(cap(&doc, b, CapEnd::End)),
        }],
    };
    let (doc, shell) = insert(
        doc,
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(joined_out), vec![through_mirror.clone()]),
        },
    );
    (doc, mirror, joined, shell, through_mirror)
}

/// The names the selection of `body` holds: the one selection in `doc`
/// that reads it.
fn held_in(doc: &ProfileDoc, body: editor_core::VarId) -> Vec<StableName> {
    doc.vars()
        .values()
        .filter_map(|v| v.def().select())
        .find(|s| s.body.read == body)
        .expect("a selection of the body")
        .names
        .clone()
}

/// **A mirror that never evaluates costs the door one fruitless
/// round**: the mirror's plane is on `b`'s wall the result swallows, so
/// the plane has no successor and the mirror never evaluates; a shell
/// reads `b`'s top downstream through the mirror and a second shell
/// reads it in the copy. The first round rebinds the second shell, and
/// the first shell's name has somewhere to move through the mirror's
/// names, so the door runs a second round. That round rebinds nothing
/// and the door ends: two evaluations, one rebind, the downstream name
/// as it was. Today's count, which the free door (every chain node
/// held) already made; goes red if the door stops after one round here
/// or loops.
#[test]
fn a_mirror_that_never_evaluates_costs_one_fruitless_round() {
    let doc = ProfileDoc::empty_derived("takeover-mirror-never", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = copy_with_held_top(doc, b);
    let plane = crate::fixture::plane_on(&doc, copy, [4.0, 1.0, 0.5], [1.0, 0.0, 0.0]);
    let (doc, _, joined, _, through_mirror) = past_a_mirror(doc, b, copy, plane);
    let o = EvalOptions::default();
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    let counted = editor_core::EvalCounters::on_this_thread();
    run.take_over(
        &[source(&doc, copy)],
        &Operand::Node(u),
        &[],
        (&o, &editor_core::CancelToken::new()),
        None,
        &|_| false,
    )
    .expect("the takeover applies");
    let evaluations = editor_core::EvalCounters::on_this_thread()
        .since(counted)
        .evaluations;
    let done = run.finish().expect("the action finishes");
    assert_eq!(evaluations, 2, "the door evaluates twice");
    assert_eq!(rebinds_in(&done.edits), 1, "and rebinds the copy's shell");
    assert_eq!(
        held_in(&done.doc, out(&done.doc, joined)),
        [through_mirror],
        "the downstream name stays as it was"
    );
}

/// **A split of the copy carries the faces it leaves intact as they
/// are** (`verbatim_edge`'s `Intact`): its plane below the top, the top
/// is intact before the takeover and after it, so a reader of the
/// split's top is rebound onto the merged top. Goes red if the chain
/// walk does not follow a split.
#[test]
fn a_reader_of_a_split_of_the_copy_is_rebound_on_an_intact_face() {
    let (done, split, resolves) =
        a_reader_down_a_link("takeover-split-of-copy", |doc, copy| Node::Split {
            target: copy.into(),
            tool: crate::fixture::plane_on(doc, copy, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]),
        });
    assert!(resolves, "the split's reader resolves after the takeover");
    assert!(
        done.taken
            .moved
            .0
            .get(&split)
            .is_some_and(|moved| !moved.is_empty()),
        "and the split's intact names are answered moved"
    );
}

/// Another copy of `b` mirrored in a plane on `copy`: a reader of
/// `copy`'s names that carries none of them on.
fn mirrored_aside(
    doc: ProfileDoc,
    b: RecipeNodeId,
    copy: RecipeNodeId,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, other) = insert(doc, stood(b));
    let plane = crate::fixture::plane_on(&doc, copy, [0.0, 1.0, 0.5], [1.0, 0.0, 0.0]);
    insert(
        doc,
        Node::Mirror {
            body: other.into(),
            plane,
        },
    )
}

/// **The door evaluates again only for a link it could not answer**: a
/// mirror of another copy, its plane on this one, is rebound off the
/// door's one run, so that run (the seed it hands out) predates the
/// rebind and the mirror still fails in it. A mirror of the copy whose plane reads the copy
/// does not evaluate until that plane is rebound, so the door runs a
/// second round, and its run answers the mirror. Goes red if the door
/// runs a round for every rebind, or stops for a link it could not
/// answer.
#[test]
fn the_door_evaluates_again_only_for_a_link_it_could_not_answer() {
    let doc = ProfileDoc::empty_derived("takeover-rounds", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let (aside_doc, aside) = mirrored_aside(doc.clone(), b, copy);
    let seed = |doc: &ProfileDoc| {
        take_over(
            doc,
            &[source(doc, copy)],
            &Operand::Node(u),
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
            Tol::witness(),
        )
        .expect("applies")
        .taken
        .evaluation
        .expect("a reader: the door evaluated")
    };
    assert!(
        seed(&aside_doc).evaluation().node_error(aside).is_some(),
        "one round: the run predates the plane's rebind"
    );
    let plane = crate::fixture::plane_on(&doc, copy, [0.0, 1.0, 0.5], [1.0, 0.0, 0.0]);
    let (mirror_doc, mirror) = insert(
        doc.clone(),
        Node::Mirror {
            body: copy.into(),
            plane,
        },
    );
    let mirror_out = out(&mirror_doc, mirror);
    let (mirror_doc, _) = insert(
        mirror_doc,
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(mirror_out), vec![cap(&doc, b, CapEnd::End)]),
        },
    );
    assert!(
        seed(&mirror_doc).evaluation().table(mirror_out).is_some(),
        "a second round answers the mirror once its plane is rebound"
    );
}

/// **A deep chain ends, and rebinds each site once**: copy → mirror M1
/// (its plane on the copy) → placement P of M1 → mirror M2 of P (its
/// plane on P) → a shell on M2 holding `b`'s top. Each link evaluates
/// only once the one above is rebound, so the door runs a round per
/// link; no (site, name) is rebound twice, the deep reader resolves, and
/// every node of the chain is answered moved. Goes red if the rounds
/// stop short of the chain's depth, or rebind a site twice.
#[test]
fn a_deep_chain_ends_and_rebinds_each_site_once() {
    let doc = ProfileDoc::empty_derived("rv3-deep", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let plane = crate::fixture::plane_on(&doc, copy, [0.0, 1.0, 0.5], [1.0, 0.0, 0.0]);
    let (doc, m1) = insert(
        doc,
        Node::Mirror {
            body: copy.into(),
            plane,
        },
    );
    let (doc, p) = insert(doc, stood(m1));
    let plane2 = crate::fixture::plane_on(&doc, p, [0.0, 1.0, 0.5], [0.0, 1.0, 0.0]);
    let (doc, m2) = insert(
        doc,
        Node::Mirror {
            body: p.into(),
            plane: plane2,
        },
    );
    let m2_out = out(&doc, m2);
    let (doc, _) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(m2_out), vec![cap(&doc, b, CapEnd::End)]),
        },
    );
    let o = EvalOptions::default();
    let before = crate::fixture::run(&doc, &o);
    assert!(before.table(m2_out).is_some(), "the chain evaluates before");
    let done = take_over(
        &doc,
        &[source(&doc, copy)],
        &Operand::Node(u),
        &o,
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("applies");
    let rebinds: Vec<_> = done
        .edits
        .iter()
        .filter_map(|e| match e {
            DocEdit::Rebind { body, from, .. } => Some((*body, from.clone())),
            _ => None,
        })
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    for r in &rebinds {
        assert!(
            seen.insert(r.clone()),
            "a (site, from) rebound twice: {r:?}"
        );
    }
    let ev = crate::fixture::run(&done.doc, &o);
    let held = done
        .doc
        .vars()
        .values()
        .filter_map(|v| v.def().select())
        .find(|s| s.body.read == m2_out)
        .expect("the deep reader's selection");
    let t2 = ev.table(m2_out).expect("m2 evaluates after");
    assert!(
        held.names.iter().all(|n| t2.lookup(n).is_some()),
        "the deep reader resolves: {:?}",
        held.names
    );
    for node in [copy, m1, p, m2] {
        assert!(
            done.taken.moved.0.get(&node).is_some_and(|m| !m.is_empty()),
            "{node} answered moved"
        );
    }
}

/// **A reader downstream of a body that reads the copy is rebound**: a
/// fillet of the copy (its edge selection on the copy) and a shell on
/// the fillet's body holding the top, which the fillet passes on. The
/// fillet does not evaluate until its selection is rebound, so the
/// shell's new name cannot be checked in the first round's run: the
/// door runs a second round, and rebinds the shell too. Goes red if the
/// door's rounds wait only for links of the copy's chain.
#[test]
fn a_reader_downstream_of_a_feature_of_the_copy_is_rebound() {
    let doc = ProfileDoc::empty_derived("takeover-downstream", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let copy_out = out(&doc, copy);
    let o = EvalOptions::default();
    let ev = crate::fixture::run(&doc, &o);
    let edge = editor_core::names::all_edges(&ev, copy)
        .into_iter()
        .find(|n| matches!(n.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .expect("a lateral edge");
    let (doc, fillet) = insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::Var(copy_out), vec![edge]),
        },
    );
    let fillet_out = out(&doc, fillet);
    let ev = crate::fixture::run(&doc, &o);
    let top_in_fillet = editor_core::names::all_faces(&ev, fillet)
        .into_iter()
        .find(|n| *n == cap(&doc, b, CapEnd::End))
        .expect("the top, which the fillet passes on");
    let (doc, _) = insert(
        doc,
        Node::Shell {
            thickness: len(0.01),
            open: Operand::select(Operand::Var(fillet_out), vec![top_in_fillet]),
        },
    );
    let done = take_over(
        &doc,
        &[source(&doc, copy)],
        &Operand::Node(u),
        &o,
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("applies");
    assert_eq!(
        rebinds_in(&done.edits),
        2,
        "the fillet's edge and the shell's top"
    );
    let ev = crate::fixture::run(&done.doc, &o);
    let held = done
        .doc
        .vars()
        .values()
        .filter_map(|v| v.def().select())
        .find(|s| s.body.read == fillet_out)
        .expect("the shell's selection");
    assert!(
        held.names
            .iter()
            .all(|n| ev.table(fillet_out).is_some_and(|t| t.lookup(n).is_some())),
        "the reader downstream of the copy's fillet resolves"
    );
}

/// **The door's evaluation is labelled with the document it answers**:
/// a mirror's plane is on the copy, so the door rebinds it after its one
/// evaluation, and that run answers the document before the rebind, not
/// the one the action made. The value says which (`Answered::doc`): the
/// mirror fails in the door's run as it does in a run of the labelled
/// document, and evaluates in a run of the made one. Goes red if the
/// label is the made document while the run predates its rebinds.
#[test]
fn the_doors_evaluation_answers_the_document_it_names() {
    let doc = ProfileDoc::empty_derived("takeover-answers", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let (doc, reader) = mirrored_aside(doc, b, copy);
    let o = EvalOptions::default();
    let done = take_over(
        &doc,
        &[source(&doc, copy)],
        &Operand::Node(u),
        &o,
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("applies");
    let answered = done.taken.evaluation.expect("the door evaluated");
    assert!(
        **answered.doc() != done.doc,
        "the rebind came after the door's run"
    );
    let of_labelled = crate::fixture::run(answered.doc(), &o);
    let of_made = crate::fixture::run(&done.doc, &o);
    assert_eq!(
        answered.evaluation().value(reader).is_some(),
        of_labelled.value(reader).is_some(),
        "the door's run answers as a run of the document it is labelled with"
    );
    assert!(
        of_made.value(reader).is_some(),
        "the made document's mirror evaluates"
    );
    assert!(
        answered.evaluation().value(reader).is_none(),
        "the door's run predates it"
    );
}

/// **A pick held on a chain link that reads the copy follows**: a
/// mirror of the copy whose plane is a selection on the copy, nothing in
/// the document reading the mirror, and a reader outside the document
/// holding names on every chain node (the free door's `held`). The
/// mirror does not evaluate until its plane is rebound, so where its
/// held pick went is unchecked in the first round: the door runs a
/// second, and the mirror's top is answered moved, onto a name that
/// resolves on the mirror in the made document. Goes red if only the
/// document's readers count toward a further round.
#[test]
fn a_held_pick_on_a_mirror_whose_plane_reads_the_copy_follows() {
    let doc = ProfileDoc::empty_derived("takeover-held-mirror", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 2.0), 1.0);
    let (doc, f) = block_on(doc, b, (3.0, 6.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, u) = union(doc, vec![b, f]);
    let (doc, copy) = insert(doc, stood(b));
    let plane = crate::fixture::plane_on(&doc, copy, [0.0, 1.0, 0.5], [1.0, 0.0, 0.0]);
    let (doc, mirror) = insert(
        doc,
        Node::Mirror {
            body: copy.into(),
            plane,
        },
    );
    let o = EvalOptions::default();
    let done = take_over(
        &doc,
        &[source(&doc, copy)],
        &Operand::Node(u),
        &o,
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("applies");
    let to = done
        .taken
        .moved
        .of(mirror, &cap(&doc, b, CapEnd::End))
        .expect("the mirror's held top follows")
        .clone();
    let ev = crate::fixture::run(&done.doc, &o);
    assert!(
        ev.table(out(&done.doc, mirror))
            .is_some_and(|table| table.lookup(&to).is_some()),
        "and resolves on the mirror in the made document"
    );
}
