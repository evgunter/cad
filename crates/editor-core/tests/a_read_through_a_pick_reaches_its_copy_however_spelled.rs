//! **Every spelling of a read through a pick reaches the copy it reads**
//! (`Doc::read_ports`): the reader's keys hash the copy and the schedule
//! runs it first, so an evaluation over a prior is the fresh one and
//! the parallel walk is the serial one. `a_pick_of_a_pick_reaches_the_copy_it_reads`
//! holds a pick of a pick at a placement's seat and under a selection;
//! these are the other spellings the edit door admits over the same
//! fixture, built in the review of that fix. Each row but the first is
//! red on the tree before the fix (`b06c55b07`), where the reader
//! reached no operation.
//!
//! The last two rows are the loop that tree's edit door wrote: the
//! copy's source made to read a reader of a pick of a pick of the copy,
//! which it admitted because it saw no edge from the reader to the
//! copy. Here the door refuses it in every body spelling, and a file
//! holding it is refused at load by the same walk.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_pick_of_a_pick_reaches_the_copy_it_reads::{block, evaluate, nested, set_h};
use crate::fixture::{fname, len, stood};
use editor_core::{
    Bodies, BodyRead, CapEnd, MeasurePrimitive, Node, Operand, ProfileDoc, RecipeNodeId, VarId,
};
use geom_core::Tol;

/// `reader` reaches `copy`, moves with the bolt's height, is served
/// over a prior as it is built fresh, and is built by the parallel walk
/// as by the serial one.
fn held(doc: ProfileDoc, reader: RecipeNodeId, copy: RecipeNodeId) {
    assert!(
        doc.upstream(reader).contains(&copy),
        "the reader's upstream holds the copy: {:?}",
        doc.upstream(reader)
    );
    let whole = |ev: &editor_core::Evaluation<f64>| format!("{:?}", ev.stand(reader));
    let before = evaluate(&doc, None, false);
    assert!(
        before.node_error(reader).is_none(),
        "premise: the reader builds: {:?}",
        before.node_error(reader).map(|e| e.kind.to_string())
    );
    assert_eq!(
        whole(&evaluate(&doc, None, true)),
        whole(&before),
        "the parallel walk builds the reader as the serial one does"
    );
    let moved = set_h(doc, 1.5);
    let fresh = evaluate(&moved, None, false);
    assert_ne!(
        whole(&fresh),
        whole(&before),
        "premise: the bolt's height moves the reader"
    );
    assert_eq!(
        whole(&evaluate(&moved, Some(&before), false)),
        whole(&fresh),
        "the reader over the prior is the fresh one"
    );
}

/// The fixture and the bolt read through `pick` of the copy, the pair's
/// output and the bolt's.
fn bolt_by(
    label: &str,
    pick: impl Fn(RecipeNodeId, VarId, VarId) -> Operand,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, Operand) {
    let (doc, bolt, copy, pair, bolt_out) = nested(label);
    (doc, bolt, copy, pick(copy, pair, bolt_out))
}

fn one_pick(copy: RecipeNodeId, pair: VarId, bolt: VarId) -> Operand {
    Operand::pick(Operand::Node(copy), vec![pair, bolt])
}

fn a_pick_of_a_pick(copy: RecipeNodeId, pair: VarId, bolt: VarId) -> Operand {
    Operand::pick(Operand::pick(Operand::Node(copy), vec![pair]), vec![bolt])
}

fn a_pick_of_a_source(copy: RecipeNodeId, pair: VarId, bolt: VarId) -> Operand {
    Operand::pick(
        Operand::source(BodyRead::plain(Operand::Node(copy))),
        vec![pair, bolt],
    )
}

/// A gap from the bolt's top, read through `body`, to a lid above it.
fn gap_from(doc: ProfileDoc, bolt: RecipeNodeId, body: Operand) -> (ProfileDoc, RecipeNodeId) {
    let (doc, lid_block) = block(doc, 0.1, len(0.5));
    let (doc, lid) = crate::fixture::in_world(
        doc,
        lid_block,
        &editor_core::test_support::shift([0.0, 0.0, 3.0]),
    );
    crate::fixture::measure_node(
        &doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        vec![
            Operand::select(
                body,
                vec![fname(
                    bolt,
                    editor_core::test_support::cap_role(
                        &doc,
                        bolt,
                        CapEnd::End,
                        geom_core::Tol::witness(),
                    ),
                )],
            ),
            Operand::select(
                Operand::Node(lid),
                vec![fname(
                    lid_block,
                    editor_core::test_support::cap_role(
                        &doc,
                        lid_block,
                        CapEnd::Start,
                        geom_core::Tol::witness(),
                    ),
                )],
            ),
        ],
    )
}

/// Green before the fix too: one pick reached its copy.
#[test]
fn a_source_of_one_pick() {
    let (doc, _, copy, read) = bolt_by("pick-spelled-source-of-one", one_pick);
    let (doc, reader) = crate::fixture::insert(
        doc,
        stood(BodyRead::plain(Operand::source(BodyRead::plain(read)))),
    );
    held(doc, reader, copy);
}

#[test]
fn a_selection_of_one_pick() {
    let (doc, bolt, copy, read) = bolt_by("pick-spelled-selection-of-one", one_pick);
    let (doc, reader) = gap_from(doc, bolt, read);
    held(doc, reader, copy);
}

#[test]
fn a_source_of_a_pick_of_a_pick() {
    let (doc, _, copy, read) = bolt_by("pick-spelled-source-of-two", a_pick_of_a_pick);
    let (doc, reader) = crate::fixture::insert(
        doc,
        stood(BodyRead::plain(Operand::source(BodyRead::plain(read)))),
    );
    held(doc, reader, copy);
}

#[test]
fn a_selection_of_a_source_of_a_pick_of_a_pick() {
    let (doc, bolt, copy, read) = bolt_by("pick-spelled-selection-of-source", a_pick_of_a_pick);
    let (doc, reader) = gap_from(doc, bolt, Operand::source(BodyRead::plain(read)));
    held(doc, reader, copy);
}

#[test]
fn a_pick_of_a_source_of_the_copy() {
    let (doc, _, copy, read) = bolt_by("pick-spelled-pick-of-source", a_pick_of_a_source);
    let (doc, reader) = crate::fixture::insert(doc, stood(BodyRead::plain(read)));
    held(doc, reader, copy);
}

#[test]
fn a_unions_member_that_is_a_pick_of_a_pick() {
    let (doc, _, copy, read) = bolt_by("pick-spelled-union-member", a_pick_of_a_pick);
    let (doc, reader) = crate::fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![BodyRead::plain(read)]),
        },
    );
    held(doc, reader, copy);
}

/// **No edit writes a read loop through a pick**: the copied pair made
/// to read `reader`, which reads the copy through `read`, closes a loop
/// (the pair is the copy's source), and the edit door refuses it typed.
/// Returns the refusal as a user reads it.
fn loop_refused(
    label: &str,
    pick: impl Fn(RecipeNodeId, VarId, VarId) -> Operand,
    reader: impl Fn(Operand, VarId) -> editor_core::AuthoredNode,
) -> String {
    let (doc, bolt, copy, pair_out, bolt_out) = nested(label);
    let read = pick(copy, pair_out, bolt_out);
    let (pair, _) = doc
        .defined_by(pair_out)
        .expect("the pair is an operation's output");
    // The reader stands in the pair's space, as the pair's member must.
    let space = crate::fixture::space(&doc, bolt);
    let (doc, reader) = crate::fixture::insert(doc, reader(read, space));
    let err = doc
        .apply(
            &editor_core::DocEdit::SetMembers {
                node: pair,
                members: Bodies::spelled(vec![bolt.into(), reader.into()]),
            },
            Tol::witness(),
        )
        .map(|_| ())
        .expect_err(&format!(
            "{label}: the pair reading a reader of its own copy closes a loop"
        ));
    assert!(
        matches!(&err, editor_core::EditError::WouldCycle { at } if at.id() == pair),
        "{label}: refused as a loop through the pair: {err:?}"
    );
    err.to_string()
}

/// A read through a pick of the copy, by the pair's and the bolt's
/// outputs.
type Spelling = fn(RecipeNodeId, VarId, VarId) -> Operand;

/// A body node reading `read`, standing in `space`.
type Reader = fn(Operand, VarId) -> editor_core::AuthoredNode;

/// A copy of `read` standing in `space`.
fn placed(read: Operand, space: VarId) -> editor_core::AuthoredNode {
    Node::place(
        BodyRead::plain(read),
        Operand::Var(space),
        editor_core::stand().bundle(),
    )
}

/// A copy of a source of `read` standing in `space`.
fn placed_source(read: Operand, space: VarId) -> editor_core::AuthoredNode {
    placed(Operand::source(BodyRead::plain(read)), space)
}

/// **The edit door refuses a read loop through every body spelling of
/// a pick**, with the sentence a user reads. A selection's spellings
/// read through the same walk (`Doc::read_ports`' selection arm reads
/// its body read) and reach no body a member could read, so they close
/// no loop of this shape.
///
/// Red on the tree before the fix (`7a55603c9`) at a pick of a pick, the
/// first spelling whose edge its door did not see: it admitted the edit
/// and wrote the loop.
#[test]
fn the_edit_door_refuses_a_read_loop_through_every_spelling_of_a_pick() {
    let spellings: [(&str, Spelling, Reader); 5] = [
        ("loop-one-pick", one_pick, placed),
        ("loop-source-of-one-pick", one_pick, placed_source),
        ("loop-pick-of-a-pick", a_pick_of_a_pick, placed),
        (
            "loop-source-of-a-pick-of-a-pick",
            a_pick_of_a_pick,
            placed_source,
        ),
        ("loop-pick-of-a-source", a_pick_of_a_source, placed),
    ];
    for (label, pick, reader) in spellings {
        let said = loop_refused(label, pick, reader);
        let (head, tail) = (
            "Assemble ",
            " would be built from itself: what it is to read is already built from it. \
             Recourse: read nodes that are not built from the node being edited",
        );
        assert!(
            said.starts_with(head) && said.ends_with(tail),
            "{label}: the refusal a user reads: {said}"
        );
    }
}

/// **A file holding a read loop through a pick of a pick is refused at
/// load**: the snapshot the tree before the fix wrote (its door admitted
/// the loop the row above refuses) answers `ReadCycle`, and the sentence
/// it prints is true: no edit on this tree writes one. Each extrude's
/// `slide`, a field that tree did not have, is written in by hand, its two
/// zeros the extrude's own, and each corner's two lengths are the
/// definition of a point the step reads, so the loop is all that is wrong
/// with it.
#[test]
fn a_read_loop_through_a_pick_of_a_pick_is_refused_at_load() {
    let text = include_str!("golden/a_read_loop_through_a_pick_of_a_pick.cad");
    let refused = editor_core::persist::load(text, Tol::witness())
        .expect_err("a file holding a read loop does not load");
    assert_eq!(
        refused.to_string(),
        "persist: invalid snapshot: the nodes' reads close a loop through Assemble 0b20b44001ef \
         — no edit writes one. There is no way through: this is a kernel defect or a damaged \
         file; report it",
        "the refusal a user reads"
    );
    // The pair's third member is the reader of its own copy.
    let looping = ",\n              \"115:1128090b4ec23a8f\"";
    assert_eq!(text.matches(looping).count(), 1);
    let cut = text.replace(looping, "");
    let tol = Tol::witness();
    let here = editor_core::test_support::restamped_at(&cut, tol);
    if let Err(e) = editor_core::persist::load(&here, tol) {
        panic!("without its loop the file loads: {e}");
    }
}

/// **The one tracked document the load door refuses as a read loop is
/// the golden above.** `msolve9_from_face`'s walk of every tracked
/// document passes over any file refused `ReadCycle`, as evidence of
/// the refusal; this holds that evidence to the one file kept for it,
/// so a walk that came to answer a loop for another tracked document
/// is red here.
#[test]
fn the_golden_is_the_one_tracked_document_refused_as_a_read_loop() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let listed = std::process::Command::new("git")
        .args(["ls-files", "-z", "--", "*.pncad", "*.cad"])
        .current_dir(&root)
        .output()
        .expect("git lists the tracked files");
    assert!(listed.status.success(), "{listed:?}");
    let looped: Vec<String> = String::from_utf8(listed.stdout)
        .expect("paths are utf-8")
        .split('\0')
        .filter(|path| !path.is_empty())
        .filter(|path| {
            let text = std::fs::read_to_string(root.join(path)).expect("readable");
            matches!(
                editor_core::persist::load(&text, Tol::witness()),
                Err(editor_core::PersistError::Snapshot(
                    editor_core::SnapshotError::ReadCycle { .. }
                ))
            )
        })
        .map(str::to_owned)
        .collect();
    assert_eq!(
        looped,
        ["crates/editor-core/tests/golden/a_read_loop_through_a_pick_of_a_pick.cad"],
        "the tracked documents refused as a read loop"
    );
}
