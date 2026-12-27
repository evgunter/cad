//! **An entity of an instance's copy is said as the part's, on the
//! copy**: a name is read where it is held
//! ([`editor_core::Doc::spelled_at`]), and goes on in the part's own
//! document where that is at hand. A part and its host mint the same ids
//! where their first edits are alike, so no id answers whose a name is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/editor-core/src/names/words.rs",
    "crates/editor-core/src/spoken.rs",
    "crates/editor-core/src/doc.rs",
    "crates/editor-core/src/eval/",
    "crates/editor-core/tests/fixture/",
];

use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, insert, len, on_frame, place, square};
use editor_core::appearance::{Attr, Rgba8};
use editor_core::{
    CapEnd, DocEdit, DocRef, DocumentId, EntityKind, EvalOptions, Evaluation, Label, Maintenance,
    Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg, SiteSpeaker, Speaker, Spelled, SplitHalf,
    StableName, Took, VarDecl, VarName, held_within, leaf_role, sentence,
};
use geom_core::Tol;

/// `doc` with `node` labelled `words`.
fn labelled(doc: ProfileDoc, node: RecipeNodeId, words: &str) -> ProfileDoc {
    doc.apply(
        &DocEdit::SetLabel {
            node,
            label: Some(Label::new(words).unwrap()),
        },
        Tol::witness(),
    )
    .unwrap()
    .doc
}

/// A document holding one placed block, its extrude labelled `words`, and
/// the extrude.
fn block(id: &str, words: &str) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty(DocumentId::derive(id), Tol::witness());
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 0.5)],
    );
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (labelled(place(doc, body).0, body, words), body)
}

/// `doc` with an instance of `part` in it, labelled `words`.
fn with_copy(doc: ProfileDoc, part: DocRef, words: &str) -> (ProfileDoc, RecipeNodeId) {
    let (doc, copy) = insert(doc, fixture::mated_instance(part));
    (labelled(doc, copy, words), copy)
}

/// The end cap of the extrude `body` in `doc`.
fn end_cap(doc: &ProfileDoc, body: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            doc,
            body,
            CapEnd::End,
            geom_core::Tol::witness(),
        )],
    }
}

/// A pin, and a host whose first edits are the pin's, holding a copy of
/// it: the host, its extrude, the copy, and a store of the pin.
fn colliding() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, EvalOptions) {
    let mut store = PartStore::new();
    let (pin, _) = block("said-pin", "the pin's block");
    let part = store.insert(pin, Tol::witness());
    let (host, plate) = block("said-host", "the plate");
    let (host, copy) = with_copy(host, part, "pin 1");
    (host, plate, copy, with_resolver(store))
}

/// `name` read at `site`, as `doc` says it over `run`, each node by its
/// quoted label with its tag left out.
fn said(doc: &ProfileDoc, run: &Evaluation<f64>, site: RecipeNodeId, name: &StableName) -> String {
    said_by(Speaker::of(doc).within(run).at(site), name)
}

/// `name` as `by` says it, each node by its quoted label.
fn said_by(by: SiteSpeaker<'_>, name: &StableName) -> String {
    let whole = sentence!(by.name(name)).to_string();
    let mut parts = whole.split(" (");
    let mut words = parts.next().unwrap().to_owned();
    for part in parts {
        let (tag, rest) = part.split_once(')').unwrap();
        assert!(tag.chars().all(|c| c.is_ascii_hexdigit()), "a tag: {whole}");
        words.push_str(rest);
    }
    words
}

/// **One name is the host's where the host's block is read, and the
/// part's where the copy is**, and is said so, though both documents
/// spell it alike. Red if whose it is is asked of its id, which the host
/// holds, or if the copy is not said.
#[test]
fn one_spelling_is_the_hosts_or_the_parts_by_where_it_is_read() {
    let (host, plate, copy, opts) = colliding();
    let run = fixture::run(&host, &opts);
    let cap = end_cap(&host, plate);
    assert_eq!(host.spelled_at(plate, cap.node), Some(Spelled::Here));
    assert!(matches!(
        host.spelled_at(copy, cap.node),
        Some(Spelled::Part(at)) if at == copy
    ));
    assert_eq!(
        said(&host, &run, plate, &cap),
        r#"the end cap of "the plate""#
    );
    assert_eq!(
        said(&host, &run, copy, &cap),
        r#""pin 1"'s copy of the end cap of "the pin's block""#
    );
}

/// **A copy's face is said as the part's past an operation on the copy
/// too**, and says no join. Red if the copy's mark is said as a read that
/// the face came through.
#[test]
fn a_copys_face_is_said_as_the_parts_past_a_fillet_of_the_copy() {
    let (host, plate, copy, opts) = colliding();
    let edge = upright(&host, &opts, copy);
    let (host, fillet) = rounded(host, copy, vec![edge]);
    let run = fixture::run(&host, &opts);
    let cap = run
        .table_at(fillet)
        .expect("the fillet builds")
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| *bare(name) == end_cap(&host, plate))
        .expect("the cap, passed on");
    assert_eq!(
        said(&host, &run, fillet, &cap),
        r#""pin 1"'s copy of the end cap of "the pin's block""#
    );
}

/// **A part that is not at hand says the copy and the kind of entity**,
/// and nothing of the host's that shares the id. Red if the host's own
/// feature is said for the part's.
#[test]
fn a_part_not_at_hand_says_the_copy_and_the_kind() {
    let (host, plate, copy, _) = colliding();
    let blind = fixture::run(&host, &with_resolver(PartStore::new()));
    assert_eq!(
        said(&host, &blind, copy, &end_cap(&host, plate)),
        r#""pin 1"'s copy of a face"#
    );
}

/// An assembly that adds a pin, added to a host: the host, the copy, and
/// the options that find both parts.
fn copy_in_a_copy() -> (ProfileDoc, RecipeNodeId, EvalOptions) {
    let mut store = PartStore::new();
    let (pin, _) = block("nested-pin", "the pin's block");
    let part = store.insert(pin, Tol::witness());
    let (inner, _) = block("nested-inner", "the plate");
    let (inner, held) = with_copy(inner, part, "pin 1");
    let opts = with_resolver(store.clone());
    let inner = fixture::assemble_world_copies(fixture::pinned(inner, held, &opts));
    let assembly = store.insert(inner, Tol::witness());
    let (host, _) = block("nested-host", "the table");
    let (host, copy) = with_copy(host, assembly, "assembly 1");
    let opts = with_resolver(store);
    let host = fixture::pinned(host, copy, &opts);
    (host, copy, opts)
}

/// **An instance in a part is said too, and the gather of the part's
/// product is not**: its own document's drawing never says it. Red if a
/// level is left out, or if the gather is said as a read.
#[test]
fn a_copy_in_a_copy_is_said_from_the_outside_in() {
    let (host, copy, opts) = copy_in_a_copy();
    let run = fixture::run(&host, &opts);

    let mut caps: Vec<String> = run
        .table_at(copy)
        .expect("the copy evaluated")
        .iter()
        .map(|(name, _)| name)
        .filter(|name| name.kind == EntityKind::Face)
        .map(|name| said(&host, &run, copy, name))
        .filter(|words| words.contains("the end cap"))
        .collect();
    caps.sort();
    assert_eq!(
        caps,
        [
            r#""assembly 1"'s copy of "pin 1"'s copy of the end cap of "the pin's block""#,
            r#""assembly 1"'s copy of the end cap of "the plate""#,
        ]
    );
}

/// A face read at a copy, as a pick of it says it.
struct Picked(StableName, RecipeNodeId);

impl editor_core::Say for Picked {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> std::fmt::Result {
        f.name(by.at(self.1).name(&self.0))
    }
}

/// **A name nothing places is said by its kind alone, and is of no node**:
/// read at a copy that is gone, or read nowhere in a document that holds a
/// part. Red if either comes out as the host's extrude, which has the
/// name's id.
#[test]
fn a_name_nothing_places_is_said_by_its_kind_alone() {
    let (host, plate, copy, opts) = colliding();
    let run = fixture::run(&host, &opts);
    let cap = end_cap(&host, plate);
    let unread = Speaker::of(&host).within(&run).unread();
    assert_eq!(said_by(unread, &cap), "a face");
    assert_eq!(leaf_role(&cap).feature(unread), None);

    let without = fixture::step(host, DocEdit::DeleteNode { id: copy }).0;
    let gone = Speaker::of(&without).at(copy);
    assert_eq!(said_by(gone, &cap), "a face");
    assert_eq!(leaf_role(&cap).feature(gone), None);
    assert!(leaf_role(&cap).nodes(gone).is_empty());
    // A document that holds no part holds no part's name.
    assert_eq!(
        said_by(Speaker::of(&without).unread(), &cap),
        r#"the end cap of "the plate""#
    );
}

/// **A value goes on saying a copy's face as it did when it was made**,
/// in the part's words, once the copy is deleted. Red if whose the name
/// was, or the part's document, is not kept with the nodes.
#[test]
fn a_kept_name_outlives_its_copy() {
    let (host, plate, copy, opts) = colliding();
    let run = fixture::run(&host, &opts);
    let cap = end_cap(&host, plate);
    let kept = held_within(&Picked(cap.clone(), copy), &host, &run);
    let without = fixture::step(host, DocEdit::DeleteNode { id: copy }).0;
    let kept = kept.respoken(&without);
    let run = fixture::run(&without, &opts);
    let by = Speaker::of(&without).within(&run).or_held(&kept).at(copy);
    assert_eq!(
        said_by(by, &cap),
        r#""pin 1"'s copy of the end cap of "the pin's block""#
    );
}

/// **So does a face of a copy inside the copy**, though the later run
/// reads neither part. Red if the parts inside a kept part are looked for
/// in the run alone.
#[test]
fn a_kept_name_of_a_copy_in_a_copy_outlives_both() {
    let (host, copy, opts) = copy_in_a_copy();
    let run = fixture::run(&host, &opts);
    let inner = run
        .table_at(copy)
        .expect("the copy evaluated")
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| said(&host, &run, copy, name).ends_with(r#"the end cap of "the pin's block""#))
        .expect("the pin's cap is drawn");
    let kept = held_within(&Picked(inner.clone(), copy), &host, &run);
    let without = fixture::step(host, DocEdit::DeleteNode { id: copy }).0;
    let run = fixture::run(&without, &opts);
    let by = Speaker::of(&without).within(&run).or_held(&kept).at(copy);
    assert_eq!(
        said_by(by, &inner),
        r#""assembly 1"'s copy of "pin 1"'s copy of the end cap of "the pin's block""#
    );
}

/// **A copy's own body is the copy's**: its row is minted at the
/// instance, by this document. Red if it is said as a part's entity.
#[test]
fn a_copys_own_body_is_the_hosts() {
    let (host, _, copy, opts) = colliding();
    let run = fixture::run(&host, &opts);
    let body = run
        .table_at(copy)
        .expect("the copy evaluated")
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| name.kind == EntityKind::Body)
        .expect("a copy names its body");
    assert_eq!(body.node, copy, "the premise");
    assert_eq!(host.spelled_at(copy, copy), Some(Spelled::Here));
    assert!(!said(&host, &run, copy, &body).contains("copy of"));
}

/// **A split that both documents minted, re-pointed in the host at the
/// part's copy, spells names either could have**: the host's own cuts and
/// the part's, passed on whole, have one minter, and nothing here tells
/// them apart. One the host minted after the copy is the host's. Red if
/// the first is said as the host's.
#[test]
fn a_split_the_part_also_made_places_neither() {
    let cut = |id: &str| {
        let (doc, body) = block(id, "block");
        let name = VarName::from_static("cut");
        let doc = fixture::step(
            doc,
            DocEdit::DeclareVar {
                name: name.clone(),
                def: VarDecl::source(Operand::Node(body)),
            },
        )
        .0;
        let var = doc.var_named(name.as_str()).expect("declared");
        let tool = fixture::plane_on(&doc, body, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
        let (doc, split) = insert(
            doc,
            Node::Split {
                target: Operand::Var(var).into(),
                tool: tool.clone(),
            },
        );
        (doc, body, split, tool)
    };
    let (part, _, split, _) = cut("split-part");
    let half = part.output(split, SplitHalf::Above.port()).expect("a half");
    let mut store = PartStore::new();
    let whole = editor_core::BodyRead::plain(Operand::Var(half));
    let part = fixture::assemble_world_copies(insert(part, fixture::stood(whole)).0);
    let part = store.insert(part, Tol::witness());
    let (host, body, theirs, tool) = cut("split-host");
    assert_eq!(split, theirs, "the premise: one id in both");
    let (host, copy) = with_copy(host, part, "copy");
    // The copy stands in the tool's space.
    let (host, stood) = fixture::stood_in(host, copy, body);
    let host = fixture::step(
        host,
        DocEdit::DefineVar {
            var: VarName::from_static("cut").into(),
            def: VarDecl::source(Operand::Node(stood)),
            fresh: Vec::new(),
        },
    )
    .0;
    assert_eq!(host.spelled_at(copy, split), Some(Spelled::Part(copy)));
    assert_eq!(host.spelled_at(split, split), None);
    let (host, later) = insert(
        host,
        Node::Split {
            target: stood.into(),
            tool,
        },
    );
    assert_eq!(host.spelled_at(later, later), Some(Spelled::Here));
    assert_eq!(host.spelled_at(later, split), Some(Spelled::Part(copy)));
}

/// The edge of `copy`'s body up the first corner of its section.
fn upright(host: &ProfileDoc, opts: &EvalOptions, copy: RecipeNodeId) -> StableName {
    fixture::run(host, opts)
        .table_at(copy)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            name.kind == EntityKind::Edge && matches!(name.path[0], RoleSeg::LateralEdge(_))
        })
        .unwrap()
}

/// `name` without the mark of a placed part that it holds, if it does: an
/// operation puts one on each of the part's names that it passes on.
fn bare(name: &StableName) -> &StableName {
    match name.path.as_slice() {
        [RoleSeg::Copy(of)] => of,
        _ => name,
    }
}

/// An edge up a corner of `on`'s body, which its feature passed on.
fn carried_upright(doc: &ProfileDoc, opts: &EvalOptions, on: RecipeNodeId) -> StableName {
    fixture::run(doc, opts)
        .table_at(on)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            name.kind == EntityKind::Edge
                && matches!(bare(name).path.as_slice(), [RoleSeg::LateralEdge(_)])
        })
        .unwrap()
}

/// `doc` with the edges `names` of `on`'s body rounded, and the fillet.
fn rounded(
    doc: ProfileDoc,
    on: RecipeNodeId,
    names: Vec<StableName>,
) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::output(on, 0), names),
        },
    )
}

/// Why `node` failed in a run of `doc` that remembers nothing.
fn failure(doc: &ProfileDoc, opts: &EvalOptions, node: RecipeNodeId) -> Option<String> {
    fixture::run(doc, opts)
        .node_error(node)
        .map(|error| error.kind.to_string())
}

/// `doc` with `edits` applied in order, and every notice they gave of a
/// name.
fn edited(
    mut doc: ProfileDoc,
    edits: impl IntoIterator<Item = DocEdit<editor_core::ProfileProgram>>,
) -> (ProfileDoc, Vec<Maintenance>) {
    let mut notices = Vec::new();
    for edit in edits {
        let applied = doc.apply(&edit, Tol::witness()).unwrap();
        notices.extend(fixture::without_anonymous(&applied.maintenance));
        doc = applied.doc;
    }
    (doc, notices)
}

/// `doc` with `node` deleted, and what reads it.
fn deleted(doc: ProfileDoc, node: RecipeNodeId) -> (ProfileDoc, Vec<Maintenance>) {
    let order = editor_core::cascade_delete_order(&doc, node);
    edited(doc, order.into_iter().map(|id| DocEdit::DeleteNode { id }))
}

/// A paint of `name`, read in the body of `at`.
fn paint(
    doc: &ProfileDoc,
    at: RecipeNodeId,
    name: &StableName,
) -> DocEdit<editor_core::ProfileProgram> {
    DocEdit::SetAppearance {
        body: doc.output(at, 0).unwrap(),
        name: name.clone(),
        attr: Attr::Color(Rgba8::opaque(9, 8, 7)),
    }
}

/// **Deleting the host's feature strands no name of a copy's**, though
/// both documents spell it alike: the fillet reads the copy's edge, which
/// the delete leaves where it was. Red if the delete says the fillet's
/// edges were minted by the deleted feature, and that the fillet refuses.
#[test]
fn a_deleted_host_feature_strands_no_name_of_a_copys() {
    let (host, plate, copy, opts) = colliding();
    let edge = fixture::run(&host, &opts)
        .table_at(copy)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            name.kind == EntityKind::Edge && matches!(name.path[0], RoleSeg::LateralEdge(_))
        })
        .unwrap();
    assert_eq!(edge.node, plate, "the premise: the ids collide");
    let selection = Operand::select(Operand::output(copy, 0), vec![edge]);
    let (mut doc, fillet) = insert(
        host,
        Node::Fillet {
            radius: len(0.1),
            selection,
        },
    );
    let failure = |doc: &ProfileDoc| {
        let run = fixture::run(doc, &opts);
        run.node_error(fillet).map(|error| error.kind.to_string())
    };
    assert_eq!(failure(&doc), None, "the premise: the fillet builds");
    let mut notices = Vec::new();
    for node in editor_core::cascade_delete_order(&doc, plate) {
        let applied = doc
            .apply(&DocEdit::DeleteNode { id: node }, Tol::witness())
            .unwrap();
        notices.extend(fixture::without_anonymous(&applied.maintenance));
        doc = applied.doc;
    }
    assert_eq!(failure(&doc), None, "the fillet still builds");
    assert!(
        notices.is_empty(),
        "the delete strands nothing: {notices:?}"
    );
}

/// **A copy's face is picked, saved and read again once the host's
/// feature that spells it alike is deleted**: the edit door takes the
/// name, a saved file opens, and the fillet builds. Red if a door asks
/// the name's id of the mint log, which says the node was deleted.
#[test]
fn a_copys_edge_is_picked_and_loaded_after_the_hosts_feature_is_deleted() {
    let (host, plate, copy, opts) = colliding();
    let edge = upright(&host, &opts, copy);
    let (host, _) = deleted(host, plate);
    let (doc, fillet) = rounded(host, copy, vec![edge]);
    assert_eq!(failure(&doc, &opts, fillet), None);
    let text = editor_core::persist::save(&doc, Tol::witness()).unwrap();
    let opened = editor_core::persist::load(&text, Tol::witness()).unwrap();
    assert_eq!(failure(&opened, &opts, fillet), None);
}

/// **What a delete takes is stranded, and only that**: paint on the
/// host's block goes with the block, paint on the copy's face, spelled
/// alike, stays until the copy is deleted. Red if the one report is made
/// for the other's name, or if either is not made.
#[test]
fn each_paint_is_stranded_by_the_delete_of_what_it_is_on() {
    let (host, plate, copy, opts) = colliding();
    let cap = end_cap(&host, plate);
    let paints = [paint(&host, plate, &cap), paint(&host, copy, &cap)];
    let (doc, notices) = edited(host, paints);
    assert!(notices.is_empty(), "{notices:?}");
    let (on_plate, on_copy) = (doc.output(plate, 0).unwrap(), doc.output(copy, 0).unwrap());
    let stranded = |notices: &[Maintenance]| -> Vec<_> {
        notices
            .iter()
            .map(|notice| match notice {
                Maintenance::StrandedAppearance { body, took, .. } => (body.id(), *took),
                other => panic!("no strand of a paint: {other:?}"),
            })
            .collect()
    };
    let (doc, notices) = deleted(doc, plate);
    assert_eq!(stranded(&notices), [(on_plate, Took::Node)]);
    let run = fixture::run(&doc, &opts);
    assert_eq!(
        run.appearance
            .losses
            .iter()
            .map(|loss| loss.body)
            .collect::<Vec<_>>(),
        [on_plate],
        "the copy's paint is still found"
    );
    let (_, notices) = deleted(doc, copy);
    assert_eq!(stranded(&notices), [(on_copy, Took::Body)]);
    // The copy first: its paint is reported once, and the block's delete
    // takes the block's alone.
    let (host, plate, copy, _) = colliding();
    let paints = [paint(&host, plate, &cap), paint(&host, copy, &cap)];
    let (doc, notices) = deleted(edited(host, paints).0, copy);
    assert_eq!(stranded(&notices), [(on_copy, Took::Body)]);
    let (_, notices) = deleted(doc, plate);
    assert_eq!(stranded(&notices), [(on_plate, Took::Node)]);
}

/// **A reshaped sketch of the host's strands no edge of a copy's**, whose
/// steps have the same ids, at whatever depth a name holds it, and does
/// strand the host's own. Red if a dropped step is matched against the
/// steps a part's name spells.
#[test]
fn a_dropped_step_of_the_hosts_strands_no_edge_of_a_copys() {
    let (host, plate, copy, opts) = colliding();
    let edge = upright(&host, &opts, copy);
    let (doc, on_copy) = rounded(host, copy, vec![edge.clone()]);
    // A name that carries the part's inside the host's own.
    let carried = carried_upright(&doc, &opts, on_copy);
    let (doc, over) = rounded(doc, on_copy, vec![carried]);
    assert_eq!(failure(&doc, &opts, over), None, "the premise");
    let (doc, on_plate) = rounded(doc, plate, vec![edge]);
    let profile = doc
        .ids()
        .into_iter()
        .find(|&id| matches!(doc.node(id), Some(Node::Profile(_))))
        .unwrap();
    let loops = fixture::desc(vec![square(0.0, 0.0, 0.25)]).loops;
    let ids = loops
        .iter()
        .map(|lp| vec![None; lp.authored_steps()])
        .collect();
    let (doc, notices) = edited(
        doc,
        [DocEdit::SetProgram {
            node: profile,
            loops,
            ids,
            fresh: Vec::new(),
        }],
    );
    let readers: Vec<_> = notices
        .iter()
        .map(|notice| match notice {
            Maintenance::StrandedSelection { readers, took, .. } => (readers[0].id(), *took),
            other => panic!("no strand of a selection: {other:?}"),
        })
        .collect();
    assert_eq!(readers, [(on_plate, Took::Step)]);
    for fillet in [on_copy, over] {
        assert_eq!(failure(&doc, &opts, fillet), None);
    }
}

/// **A feature of the host's deleted in place leaves a copy's names as
/// they were**: the part and the host each rounded one corner alike, the
/// copy's rounded body is rounded again, and its round is painted. Red if
/// the delete says that the paint went with the host's fillet.
#[test]
fn a_feature_deleted_in_place_moves_no_name_of_a_copys() {
    let block = |id: &str| {
        let doc = ProfileDoc::empty(DocumentId::derive(id), Tol::witness());
        let (doc, profile) = on_frame(
            doc,
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![square(0.0, 0.0, 0.5)],
        );
        let (doc, plate) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        let edge = upright(&doc, &EvalOptions::default(), plate);
        let (doc, fillet) = rounded(doc, plate, vec![edge]);
        (place(doc, fillet).0, fillet)
    };
    let mut store = PartStore::new();
    let part = store.insert(block("in-place-part").0, Tol::witness());
    let (host, fillet) = block("in-place-host");
    let (host, copy) = with_copy(host, part, "pin 1");
    let opts = with_resolver(store);
    let round = fixture::run(&host, &opts)
        .table_at(copy)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| name.kind == EntityKind::Face && name.node == fillet)
        .expect("the premise: the ids collide");
    let carried = carried_upright(&host, &opts, copy);
    let (doc, again) = rounded(host, copy, vec![carried]);
    assert_eq!(failure(&doc, &opts, again), None, "the premise");
    let (doc, _) = edited(doc.clone(), [paint(&doc, copy, &round)]);
    let plan = editor_core::continuation::splice(&doc, fillet)
        .unwrap()
        .unwrap();
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    plan.apply(&mut run).unwrap();
    let done = run.finish().unwrap();
    assert_eq!(fixture::without_anonymous(&done.maintenance), []);
    assert_eq!(failure(&done.doc, &opts, again), None);
    let losses = fixture::run(&done.doc, &opts).appearance.losses;
    assert!(losses.is_empty(), "{losses:?}");
}

/// **An inline moves the copy's names and leaves the host's**, though
/// both are spelled alike: the host's paint stays on its block, and the
/// copy's fillet reads the spliced block. Red if the host's own name is
/// read through the part's maps.
#[test]
fn an_inline_moves_a_copys_names_and_not_the_hosts() {
    let mut store = PartStore::new();
    let part = store.insert(block("said-pin", "the pin's block").0, Tol::witness());
    let (host, plate) = block("said-host", "the plate");
    let (host, copy) = with_copy(host, part, "pin 1");
    let opts = with_resolver(store.clone());
    let edge = upright(&host, &opts, copy);
    let cap = end_cap(&host, plate);
    let paints = [paint(&host, plate, &cap), paint(&host, copy, &cap)];
    let (doc, _) = edited(host, paints);
    let (doc, on_plate) = rounded(doc, plate, vec![edge.clone()]);
    let (doc, on_copy) = rounded(doc, copy, vec![edge]);
    let resolver = std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>;
    let done = editor_core::inline(&doc, copy, &resolver, Tol::witness())
        .unwrap()
        .doc;
    for fillet in [on_plate, on_copy] {
        assert_eq!(failure(&done, &opts, fillet), None);
    }
    let run = fixture::run(&done, &opts);
    assert!(run.appearance.losses.is_empty());
    let painted: Vec<_> = done
        .appearance()
        .keys()
        .map(|key| (done.operation_of(key.at).unwrap(), key.name.node))
        .collect();
    assert_eq!(painted.len(), 2);
    assert!(painted.contains(&(plate, plate)), "the host's: {painted:?}");
    assert!(
        painted
            .iter()
            .any(|&(at, minter)| at != plate && minter != plate),
        "the copy's: {painted:?}"
    );
}

/// **A re-point that takes the host's feature away takes no name of a
/// copy's**, whose ids are the same: a cut of the copy by the host's
/// block, painted on a face of the copy, then cut by another block. Red
/// if the paint is reported as out of reach; the host's own is.
#[test]
fn a_re_point_away_from_the_hosts_feature_strands_no_name_of_a_copys() {
    let (host, plate, copy, _) = colliding();
    // All in the space of the block it is cut by in the end.
    let (host, profile) = on_frame(
        host,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.25, 0.0, 0.5)],
    );
    let (host, other) = insert(
        host,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (host, target) = fixture::stood_in(host, copy, other);
    let (host, tool) = fixture::stood_in(host, plate, other);
    let (host, cut) = insert(
        host,
        Node::Subtract {
            from: target.into(),
            tool: tool.into(),
        },
    );
    let through = |read: RecipeNodeId| StableName {
        kind: EntityKind::Face,
        node: cut,
        path: vec![RoleSeg::From {
            read: host.output(read, 0).unwrap(),
            of: editor_core::NameRef::new(end_cap(&host, plate)),
        }],
    };
    let away = |name: StableName| {
        let re_point = DocEdit::SetParam {
            node: cut,
            slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Cut(0)),
            value: Operand::from(host.output(other, 0).unwrap()).into(),
            fresh: Vec::new(),
        };
        edited(host.clone(), [paint(&host, cut, &name), re_point]).1
    };
    assert_eq!(away(through(target)), [], "the copy's");
    let own = away(through(tool));
    assert!(
        matches!(
            own.as_slice(),
            [Maintenance::StrandedAppearance {
                took: Took::Reach,
                ..
            }]
        ),
        "the host's own: {own:?}"
    );
}

/// **A read moved from the host's block to a copy older than it loses the
/// block's names**: no part's name has an id this document minted after
/// the copy, so the notice leaves nothing open. Red if it says that the
/// part may have the edge.
#[test]
fn a_name_minted_after_the_copy_is_the_hosts_wherever_it_is_read() {
    let mut store = PartStore::new();
    let part = store.insert(block("older-pin", "the pin").0, Tol::witness());
    let host = ProfileDoc::empty(DocumentId::derive("older-host"), Tol::witness());
    let (host, copy) = with_copy(host, part, "pin 1");
    let (host, profile) = on_frame(
        host,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 0.5)],
    );
    let (host, plate) = insert(
        host,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (host, stood) = insert(host, fixture::stood(plate));
    let opts = with_resolver(store);
    let edge = upright(&host, &opts, stood);
    let (host, _) = rounded(host, stood, vec![edge]);
    let away = DocEdit::SetParam {
        node: stood,
        slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Source),
        value: Operand::source(editor_core::BodyRead::plain(Operand::output(copy, 0))).into(),
        fresh: Vec::new(),
    };
    let (_, said) = edited(host, [away]);
    assert!(
        matches!(
            said.as_slice(),
            [Maintenance::StrandedSelection {
                took: Took::Reach,
                ..
            }]
        ),
        "{said:?}"
    );
}

/// **A split takes a copy's names with the copy, or leaves them with it**,
/// though the host's block that stays, or goes, has their ids. Red if the
/// cut is refused for a name that reaches the kept block, or if the fillet
/// left behind reads the copy by a name of the block that went.
#[test]
fn a_split_asks_no_node_of_the_hosts_for_a_copys_name() {
    let mut store = PartStore::new();
    let part = store.insert(block("said-pin", "the pin's block").0, Tol::witness());
    let (host, _) = block("said-host", "the plate");
    let (host, copy) = with_copy(host, part, "pin 1");
    let opts = with_resolver(store.clone());
    let edge = upright(&host, &opts, copy);
    let (doc, fillet) = rounded(host, copy, vec![edge.clone()]);
    let cut = |doc: &ProfileDoc, nodes: &[RecipeNodeId], id: &str| {
        let resolver =
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>;
        editor_core::split(
            doc,
            &nodes.iter().copied().collect(),
            DocumentId::derive(id),
            Tol::witness(),
            Some(&resolver),
            &editor_core::Stop::default(),
        )
    };
    // The copy and its fillet go, the block stays.
    let done = cut(&doc, &[copy, fillet], "split-with-the-copy").expect("nothing kept is named");
    let went = done.node_map[&fillet];
    assert_eq!(failure(&done.part, &opts, went), None);
    let Some(Node::Fillet { selection, .. }) = done.part.node(went) else {
        panic!("the fillet went")
    };
    let held = done.part.selection(*selection).unwrap();
    assert_eq!(
        held.names,
        std::slice::from_ref(&edge),
        "the part's name is as it was"
    );
    // The block goes with what it is made of, the copy and its fillet stay.
    let doc = edited(doc, [DocEdit::SetProduct { product: None }]).0;
    let assembled = doc
        .ids()
        .into_iter()
        .filter(|&id| matches!(doc.node(id), Some(Node::Assemble { .. })));
    let doc = edited(doc.clone(), assembled.map(|id| DocEdit::DeleteNode { id })).0;
    let block: Vec<_> = doc
        .ids()
        .into_iter()
        .filter(|id| ![RecipeNodeId::WORLD, copy, fillet].contains(id))
        .collect();
    let done = cut(&doc, &block, "split-with-the-block").expect("nothing kept is named");
    assert_eq!(fixture::without_anonymous(&done.remainder_maintenance), []);
    assert_eq!(failure(&done.remainder, &opts, fillet), None);
}

/// **A takeover rebinds no name of a copy's**, though the part reads a
/// copy of its own block under the ids the host reads the one taken over
/// by: a fillet on the part's edge is no reader of the host's copy. Red if
/// the door evaluates for it, or moves it.
#[test]
fn a_takeover_rebinds_no_name_of_a_copys() {
    let with_inner = |id: &str| {
        let (doc, body) = block(id, "block");
        let (doc, inner) = insert(doc, fixture::stood(body));
        (doc, body, inner)
    };
    let (part, _, theirs) = with_inner("takeover-part");
    let opts = EvalOptions::default();
    let edge = upright(&part, &opts, theirs);
    let (part, fillet) = rounded(part, theirs, vec![edge.clone()]);
    let whole = editor_core::BodyRead::plain(Operand::output(fillet, 0));
    let part = fixture::assemble_world_copies(insert(part, fixture::stood(whole)).0);
    let mut store = PartStore::new();
    let part = store.insert(part, Tol::witness());
    let (host, body, inner) = with_inner("takeover-host");
    assert_eq!(inner, theirs, "the premise: one id in both");
    let (host, copy) = with_copy(host, part, "copy");
    let opts = with_resolver(store);
    let read = host.output(inner, 0).unwrap();
    let carried = fixture::run(&host, &opts)
        .table_at(copy)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            matches!(name.path.as_slice(), [RoleSeg::From { read: at, of }]
                if *at == read && matches!(of.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        })
        .expect("an edge the part's fillet carried from its copy");
    let (host, on_copy) = rounded(host, copy, vec![carried.clone()]);
    let (host, result) = rounded(host, body, vec![edge]);
    let mut run = editor_core::Recording::start(&host, Tol::witness());
    let taken = run
        .take_over(
            &[host.copied_read(inner).unwrap()],
            &Operand::Node(result),
            &[],
            (&opts, &editor_core::CancelToken::new()),
            None,
            &|_| false,
        )
        .unwrap();
    assert!(taken.evaluation.is_none(), "nothing reads the host's copy");
    let done = run.finish().unwrap();
    let Some(Node::Fillet { selection, .. }) = done.doc.node(on_copy) else {
        panic!("the fillet stays")
    };
    assert_eq!(done.doc.selection(*selection).unwrap().names, [carried]);
}

/// **A name written for the copy was taken from nowhere**: a fillet read
/// the copy through a union that the host's own block and a second copy
/// are in too, and is written to read the copy itself. Red if the new name is looked for in
/// the union, where what it carries reads as the host's block's.
#[test]
fn a_name_written_for_the_copy_strands_nothing() {
    let filleted = |id: &str| {
        let (doc, body) = block(id, "block");
        let (doc, inner) = insert(doc, fixture::stood(body));
        let edge = upright(&doc, &EvalOptions::default(), inner);
        let (doc, result) = rounded(doc, inner, vec![edge]);
        (doc, inner, result)
    };
    let (part, _, result) = filleted("written-part");
    let whole = editor_core::BodyRead::plain(Operand::output(result, 0));
    let (part, stood) = insert(part, fixture::stood(whole));
    let mut store = PartStore::new();
    let part = store.insert(delivering(part, stood), Tol::witness());
    let (host, inner, own) = filleted("written-host");
    assert_eq!(own, result, "the premise: one id in both");
    let (host, _) = deleted(host, own);
    let (host, other) = with_copy(host, part, "another copy");
    let (host, copy) = with_copy(host, part, "copy");
    let aside = |x| editor_core::test_support::shift([x, 0.0, 0.0]);
    let (host, stood) = fixture::in_world(host, inner, &aside(4.0));
    let (host, other) = fixture::in_world(host, other, &aside(8.0));
    let (host, union) = fixture::union_over(host, &[stood, other, copy]);
    let opts = with_resolver(store);
    let of_the_copy = host.output(copy, 0).unwrap();
    assert_eq!(failure(&host, &opts, copy), None, "the premise");
    assert_eq!(failure(&host, &opts, union), None, "the premise");
    let (held, carried) = fixture::run(&host, &opts)
        .table_at(union)
        .unwrap()
        .iter()
        .find_map(|(name, _)| match name.path.as_slice() {
            [RoleSeg::From { read, of }]
                if *read == of_the_copy && of.node == result && of.kind == EntityKind::Edge =>
            {
                Some((name.clone(), StableName::clone(of)))
            }
            _ => None,
        })
        .expect("an edge the part's fillet made, in the union");
    let (host, on_union) = rounded(host, union, vec![held]);
    let write = DocEdit::SetParam {
        node: on_union,
        slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Selection),
        value: Operand::select(Operand::output(copy, 0), vec![carried]).into(),
        fresh: Vec::new(),
    };
    let (_, notices) = edited(host, [write]);
    assert!(notices.is_empty(), "{notices:?}");
}

/// A part of two pins, and a host whose first edits are its: the host,
/// its first block, the copy, a pick of the copy's first pin, and the
/// store.
fn picked() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, Operand, PartStore) {
    let mut store = PartStore::new();
    let (pins, body) = block("picked-pins", "the first pin");
    let first = pins.placements_of(body)[0];
    let first = pins.output(first, 0).unwrap();
    let (pins, profile) = on_frame(
        pins,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(3.0, 0.0, 0.5)],
    );
    let (pins, second) = insert(
        pins,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let part = store.insert(place(pins, second).0, Tol::witness());
    let (host, plate) = block("picked-host", "the plate");
    let (host, copy) = with_copy(host, part, "pins 1");
    let pick = Operand::pick(Operand::Node(copy), vec![first]);
    (host, plate, copy, pick, store)
}

/// The edge up the first corner of `body`'s section.
fn corner_edge(doc: &ProfileDoc, opts: &EvalOptions, body: RecipeNodeId) -> StableName {
    upright(doc, opts, body)
}

/// **A name read in a pick of a copy is the part's**, though the pick is
/// authored with the edit and the host's block has its ids: the block is
/// reshaped, so it has no such edge, and the fillet is taken and builds.
/// Red if the door looks for the name in the host's block.
#[test]
fn a_name_read_in_a_new_pick_of_a_copy_is_the_parts() {
    let (host, plate, _, pick, store) = picked();
    let opts = with_resolver(store);
    let edge = corner_edge(&host, &opts, plate);
    let host = reshaped(host);
    let run = fixture::run(&host, &opts);
    let fillet = Node::Fillet {
        radius: len(0.1),
        selection: Operand::select(pick, vec![edge]),
    };
    let edit = DocEdit::InsertNode {
        node: Box::new(fillet),
        fresh: Vec::new(),
    };
    let done = editor_core::resolve::apply_with_names(&host, &edit, &run, Tol::witness()).unwrap();
    let fillet = done.record.minted.unwrap();
    assert_eq!(failure(&done.doc, &opts, fillet), None);
}

/// `doc`, its first sketch drawn afresh with steps of its own.
fn reshaped(doc: ProfileDoc) -> ProfileDoc {
    let profile = doc
        .ids()
        .into_iter()
        .find(|&id| matches!(doc.node(id), Some(Node::Profile(_))))
        .unwrap();
    let loops = fixture::desc(vec![square(0.0, 0.0, 0.25)]).loops;
    let ids = loops
        .iter()
        .map(|lp| vec![None; lp.authored_steps()])
        .collect();
    let edit = DocEdit::SetProgram {
        node: profile,
        loops,
        ids,
        fresh: Vec::new(),
    };
    edited(doc, [edit]).0
}

/// `doc` with `node`'s body for its product.
fn delivering(doc: ProfileDoc, node: RecipeNodeId) -> ProfileDoc {
    let product = Some(Operand::Node(node));
    edited(doc, [DocEdit::SetProduct { product }]).0
}

/// The plan the viewer's Delete of `node` applies, and `doc` after it.
fn spliced(doc: &ProfileDoc, node: RecipeNodeId) -> ProfileDoc {
    let plan = editor_core::continuation::splice(doc, node)
        .unwrap()
        .unwrap();
    let mut run = editor_core::Recording::start(doc, Tol::witness());
    plan.apply(&mut run).unwrap();
    run.finish().unwrap().doc
}

/// **A delete hands a copy's name over as the copy spells it**: the part
/// and the host each cut a tool from a block, and the host unites the tool
/// with the copy and rounds an edge the union carried. The tool goes, the
/// cut continues as the block and the union as the copy. Red if the edge
/// is carried back past the copy, through the host's own cut, whose id and
/// read the part's name has too.
#[test]
fn a_name_handed_over_stops_at_the_part() {
    let cut = |id: &str| {
        let (doc, body) = block(id, "the block");
        let (doc, profile) = on_frame(
            doc,
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![square(0.5, 0.5, 0.25)],
        );
        let (doc, tool) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(0.5),
                slide: editor_core::straight(),
            },
        );
        let (doc, stood) = fixture::stood_in(doc, tool, body);
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: body.into(),
                tool: stood.into(),
            },
        );
        (doc, tool, cut)
    };
    let (part, _, out) = cut("handed-part");
    let mut store = PartStore::new();
    let (part, whole) = insert(part, fixture::stood(out));
    let part = store.insert(delivering(part, whole), Tol::witness());
    let (host, tool, its_cut) = cut("handed-host");
    let (host, copy) = with_copy(host, part, "pin 1");
    let aside = editor_core::test_support::shift([4.0, 0.0, 0.0]);
    let (host, stood) = fixture::in_world(host, tool, &aside);
    let (host, union) = fixture::union_over(host, &[stood, copy]);
    let opts = with_resolver(store);
    let of_the_copy = host.output(copy, 0).unwrap();
    let edge = fixture::run(&host, &opts)
        .table_at(union)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            matches!(name.path.as_slice(), [RoleSeg::From { read, of }]
                if *read == of_the_copy && of.kind == EntityKind::Edge && of.node == its_cut)
        })
        .expect("the premise: the ids collide");
    let (host, fillet) = rounded(host, union, vec![edge]);
    assert_eq!(failure(&host, &opts, fillet), None, "the premise");
    let done = spliced(&host, tool);
    assert_eq!(failure(&done, &opts, fillet), None);
}

/// **A feature deleted in place moves none of what a copy's name carries
/// in turn**: the part and the host each round a corner of a block and
/// place it, and the part rounds the placed one again. The host rounds the
/// copy, and an edge where the copy meets its own placed block. Red if
/// either name's part is carried back through the host's first fillet, by
/// the placement whose read has one id in both.
#[test]
fn a_feature_deleted_in_place_leaves_what_a_copys_name_carries() {
    let rounds = |id: &str| {
        let (doc, body) = block(id, "the block");
        let edge = upright(&doc, &EvalOptions::default(), body);
        let (doc, fillet) = rounded(doc, body, vec![edge]);
        let (doc, stood) = insert(doc, fixture::stood(fillet));
        (doc, fillet, stood)
    };
    let (part, _, theirs) = rounds("in-turn-part");
    let edge = carried_upright(&part, &EvalOptions::default(), theirs);
    let (part, again) = rounded(part, theirs, vec![edge]);
    let mut store = PartStore::new();
    let part = store.insert(delivering(part, again), Tol::witness());
    let (host, fillet, stood) = rounds("in-turn-host");
    let (host, copy) = with_copy(host, part, "pin 1");
    let opts = with_resolver(store);
    let placed = host.output(stood, 0).unwrap();
    let carried = carried_upright(&host, &opts, copy);
    let of_the_fillet = |name: &StableName| name.node == fillet && name.kind == EntityKind::Face;
    let round = fixture::run(&host, &opts)
        .table_at(copy)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(of_the_fillet)
        .expect("the premise: the part's first fillet has the host's id");
    let (host, _) = edited(host.clone(), [paint(&host, copy, &round)]);
    let (doc, on_copy) = rounded(host.clone(), copy, vec![carried]);
    assert_eq!(failure(&doc, &opts, on_copy), None, "the premise");
    let done = spliced(&doc, fillet);
    assert_eq!(failure(&done, &opts, on_copy), None);
    assert!(fixture::run(&done, &opts).appearance.losses.is_empty());
    // Where a wall of the copy crosses one of the host's placed block.
    let above = editor_core::test_support::shift([0.4, 0.4, 0.4]);
    let (host, raised) = fixture::in_world(host, copy, &above);
    let (host, union) = fixture::union_over(host, &[stood, raised]);
    let of_the_copy = host.output(raised, 0).unwrap();
    let names = |doc: &ProfileDoc| -> Vec<StableName> {
        let run = fixture::run(doc, &opts);
        let table = run.table_at(union).expect("the union builds");
        table.iter().map(|(name, _)| name.clone()).collect()
    };
    let read_in = |face: &StableName, at| matches!(face.path.as_slice(), [RoleSeg::From { read, .. }] if *read == at);
    let seam = names(&host)
        .into_iter()
        .find(|name| {
            matches!(name.path.as_slice(), [RoleSeg::Seam { a, b }]
                if read_in(a, placed) && read_in(b, of_the_copy))
        })
        .expect("the two cross");
    let (doc, on_both) = rounded(host, union, vec![seam]);
    let done = spliced(&doc, fillet);
    let Some(Node::Fillet { selection, .. }) = done.node(on_both) else {
        panic!("the fillet stays")
    };
    let held = &done.selection(*selection).unwrap().names;
    assert!(names(&done).contains(&held[0]), "{held:?}");
}

/// **An inline keeps what is on a pick of the copy**: a fillet on its
/// edge, one over that, and paint on what the fillet passed on. Red if a
/// name keeps the mark of the copy that went.
#[test]
fn an_inline_keeps_what_is_on_a_pick_of_the_copy() {
    let (host, plate, copy, pick, store) = picked();
    let opts = with_resolver(store.clone());
    let edge = corner_edge(&host, &opts, plate);
    let (doc, fillet) = insert(
        host,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(pick, vec![edge]),
        },
    );
    assert_eq!(failure(&doc, &opts, fillet), None, "the premise");
    let next = carried_upright(&doc, &opts, fillet);
    assert_eq!(next.node, copy, "the mark is the copy's, not the pick's");
    let carried = StableName {
        kind: EntityKind::Face,
        node: copy,
        path: vec![RoleSeg::Copy(editor_core::NameRef::new(end_cap(
            &doc, plate,
        )))],
    };
    let (doc, _) = edited(doc.clone(), [paint(&doc, fillet, &carried)]);
    let (doc, over) = rounded(doc, fillet, vec![next]);
    let lost = |doc: &ProfileDoc| fixture::run(doc, &opts).appearance.losses.len();
    assert_eq!((failure(&doc, &opts, over), lost(&doc)), (None, 0));
    let resolver = std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>;
    let done = editor_core::inline(&doc, copy, &resolver, Tol::witness())
        .unwrap()
        .doc;
    assert_eq!(failure(&done, &opts, fillet), None);
    assert_eq!(failure(&done, &opts, over), None);
    assert_eq!((done.appearance().len(), lost(&done)), (1, 0));
}

/// **A repair of no one body takes a name that carries another copy's**:
/// the steps it spells there are the part's, which the host never minted.
/// Red if they are held to the host's log.
#[test]
fn an_unsited_repair_takes_a_name_that_carries_a_copys() {
    let mut store = PartStore::new();
    let part = store.insert(block("repair-pin", "the pin's block").0, Tol::witness());
    let host = ProfileDoc::empty(DocumentId::derive("repair-host"), Tol::witness());
    let (host, one) = with_copy(host, part, "pin 1");
    let (host, two) = with_copy(host, part, "pin 2");
    let opts = with_resolver(store);
    let (host, union) = fixture::union_over(host, &[one, two]);
    let side = fixture::run(&host, &opts)
        .table_at(one)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| matches!(name.path[0], RoleSeg::Lateral(_)))
        .unwrap();
    let RoleSeg::Lateral(run) = &side.path[0] else {
        panic!("a swept side: {side:?}")
    };
    let Some(editor_core::ProfileEdgeRef::Piece { step, .. }) = run.single() else {
        panic!("a swept side: {side:?}")
    };
    assert!(!host.mint().has_step(step), "the premise: the part's step");
    let of = |copy| StableName {
        kind: EntityKind::Face,
        node: union,
        path: vec![RoleSeg::From {
            read: host.output(copy, 0).unwrap(),
            of: editor_core::NameRef::new(side.clone()),
        }],
    };
    let repair = DocEdit::Rebind {
        body: None,
        from: of(one),
        to: of(two),
    };
    let (doc, _) = edited(host.clone(), [paint(&host, union, &of(one)), repair]);
    let names: Vec<_> = doc
        .appearance()
        .keys()
        .map(|key| key.name.clone())
        .collect();
    assert_eq!(names, [of(two)]);
}

/// Rows of the second review of PR 10367 (review B): the refactors and
/// the unsited repair over documents whose ids collide.
mod review_b {
    use super::*;
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// Every node of `doc` that failed in a fresh run, with why.
    fn failures(doc: &ProfileDoc, opts: &EvalOptions) -> Vec<(RecipeNodeId, String)> {
        let run = fixture::run(doc, opts);
        doc.ids()
            .into_iter()
            .filter_map(|id| Some((id, run.node_error(id)?.kind.to_string())))
            .collect()
    }

    /// The bodies whose paint a fresh run of `doc` lost.
    fn lost(doc: &ProfileDoc, opts: &EvalOptions) -> usize {
        fixture::run(doc, opts).appearance.losses.len()
    }

    /// A cap of `on`'s body that its feature passed on.
    fn carried_cap(doc: &ProfileDoc, opts: &EvalOptions, on: RecipeNodeId) -> StableName {
        fixture::run(doc, opts)
            .table_at(on)
            .unwrap()
            .iter()
            .map(|(name, _)| name.clone())
            .find(|name| {
                name.kind == EntityKind::Face
                    && matches!(bare(name).path.as_slice(), [RoleSeg::Cap(CapEnd::End, _)])
            })
            .unwrap()
    }

    /// A host holding a copy of a pin, worked on: a fillet on the copy,
    /// one over it, one on the host's own block, and paint on the host's
    /// cap, the copy's cap and (`carried`) the copy's cap as the fillet
    /// carries it. The host's ids are the pin's where `alike`.
    fn worked_as(alike: bool, carried: bool) -> (ProfileDoc, [RecipeNodeId; 5], PartStore) {
        let mut store = PartStore::new();
        let (pin, _) = block("said-pin", "the pin's block");
        let part = store.insert(pin, Tol::witness());
        let (host, plate) = if alike {
            block("said-host", "the plate")
        } else {
            let doc = ProfileDoc::empty(DocumentId::derive("said-host"), Tol::witness());
            let (doc, profile) = on_frame(
                doc,
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                vec![square(0.0, 0.0, 0.75)],
            );
            let (doc, body) = insert(
                doc,
                Node::Extrude {
                    profile: profile.into(),
                    distance: len(1.0),
                    slide: editor_core::straight(),
                },
            );
            (labelled(place(doc, body).0, body, "the plate"), body)
        };
        let (host, copy) = with_copy(host, part, "pin 1");
        let opts = with_resolver(store.clone());
        let edge = upright(&host, &opts, copy);
        let own = upright(&host, &opts, plate);
        assert_eq!(edge == own, alike, "the premise: the ids collide or not");
        let paints = [
            paint(&host, plate, &end_cap(&host, plate)),
            paint(
                &host,
                copy,
                &fixture::resolver::in_world(edge.node, CapEnd::End),
            ),
        ];
        let (doc, _) = edited(host, paints);
        let (doc, on_copy) = rounded(doc, copy, vec![edge]);
        let over_name = carried_upright(&doc, &opts, on_copy);
        let (mut doc, over) = rounded(doc, on_copy, vec![over_name]);
        if carried {
            let face = carried_cap(&doc, &opts, on_copy);
            let more = [paint(&doc, on_copy, &face)];
            doc = edited(doc, more).0;
        }
        let (doc, on_plate) = rounded(doc, plate, vec![own]);
        assert_eq!(failures(&doc, &opts), [], "the premise");
        assert_eq!(lost(&doc, &opts), 0, "the premise");
        (doc, [plate, copy, on_copy, over, on_plate], store)
    }

    /// [`worked_as`], the ids alike and every paint on.
    fn worked() -> (ProfileDoc, [RecipeNodeId; 5], PartStore) {
        worked_as(true, true)
    }

    /// **An inline keeps a fillet over a fillet on the copy, whatever the
    /// host's ids**: the premise of the row below, in a host that shares
    /// no id with the part.
    #[test]
    fn an_inline_keeps_a_fillet_over_a_fillet_where_no_id_is_shared() {
        let (doc, [_, copy, ..], store) = worked_as(false, false);
        let opts = with_resolver(store.clone());
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let done = editor_core::inline(&doc, copy, &resolver, Tol::witness()).unwrap();
        assert_eq!(failures(&done.doc, &opts), []);
        assert_eq!(lost(&done.doc, &opts), 0);
    }

    /// **And paint on a face the fillet carried in**, in the same host.
    #[test]
    fn an_inline_keeps_paint_on_a_carried_face_where_no_id_is_shared() {
        let (doc, [_, copy, _, over, _], store) = worked_as(false, true);
        let opts = with_resolver(store.clone());
        let (doc, _) = deleted(doc, over);
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let done = editor_core::inline(&doc, copy, &resolver, Tol::witness()).unwrap();
        assert_eq!(failures(&done.doc, &opts), []);
        assert_eq!(lost(&done.doc, &opts), 0);
    }

    /// **And where the ids are alike**, the fillet over the fillet left
    /// out.
    #[test]
    fn an_inline_keeps_paint_on_a_carried_face() {
        let (doc, [_, copy, _, over, _], store) = worked();
        let opts = with_resolver(store.clone());
        let (doc, _) = deleted(doc, over);
        let keys = doc.appearance().len();
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let done = editor_core::inline(&doc, copy, &resolver, Tol::witness()).unwrap();
        assert_eq!(failures(&done.doc, &opts), []);
        assert_eq!(lost(&done.doc, &opts), 0);
        assert_eq!(done.doc.appearance().len(), keys);
    }

    /// **An inline keeps what was built on the copy, at every depth**: the
    /// fillet over the fillet reads a name holding the part's inside the
    /// host's, and paint sits on a face the fillet carried in.
    #[test]
    fn an_inline_keeps_a_fillet_over_a_fillet_and_paint_on_what_it_carried() {
        let (doc, [_, copy, ..], store) = worked();
        let opts = with_resolver(store.clone());
        let keys = doc.appearance().len();
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let done = editor_core::inline(&doc, copy, &resolver, Tol::witness()).unwrap();
        assert_eq!(failures(&done.doc, &opts), []);
        assert_eq!(done.doc.appearance().len(), keys);
        assert_eq!(lost(&done.doc, &opts), 0);
        assert_eq!(fixture::without_anonymous(&done.maintenance), []);
    }

    /// **The delete of the host's feature, saved and opened**: every
    /// feature on the copy builds and no paint on it is lost.
    #[test]
    fn a_delete_saved_and_opened_keeps_all_that_is_on_the_copy() {
        let (doc, [plate, _, on_copy, over, _], store) = worked();
        let opts = with_resolver(store);
        let (doc, notices) = deleted(doc, plate);
        let said: Vec<String> = notices.iter().map(|n| format!("{n:?}")).collect();
        assert_eq!(notices.len(), 1, "the plate's paint alone: {said:?}");
        let text = editor_core::persist::save(&doc, Tol::witness()).unwrap();
        let opened = editor_core::persist::load(&text, Tol::witness()).unwrap();
        for fillet in [on_copy, over] {
            assert_eq!(failure(&opened, &opts, fillet), None);
        }
        assert_eq!(lost(&opened, &opts), 1, "the plate's paint alone");
    }

    /// **An unsited repair of the host's name moves the host's paint and
    /// leaves the copy's**, spelled alike.
    #[test]
    fn an_unsited_rebind_moves_the_hosts_paint_alone() {
        let (doc, [plate, copy, ..], _) = worked();
        let cap = end_cap(&doc, plate);
        let start = StableName {
            kind: EntityKind::Face,
            node: plate,
            path: vec![editor_core::test_support::cap_role(
                &doc,
                plate,
                CapEnd::Start,
                geom_core::Tol::witness(),
            )],
        };
        let (doc, _) = edited(
            doc,
            [DocEdit::Rebind {
                body: None,
                from: cap.clone(),
                to: start.clone(),
            }],
        );
        let at = |node| doc.output(node, 0).unwrap();
        let keys: BTreeSet<_> = doc
            .appearance()
            .keys()
            .map(|key| (key.at, key.name.clone()))
            .collect();
        assert!(keys.contains(&(at(plate), start)), "the host's moved");
        assert!(keys.contains(&(at(copy), cap)), "the copy's stayed");
    }

    /// **A sited repair on the copy takes a part's name once the host's
    /// feature spelled alike is deleted.**
    #[test]
    fn a_sited_rebind_on_the_copy_outlives_the_hosts_feature() {
        let (doc, [plate, copy, on_copy, ..], store) = worked();
        let opts = with_resolver(store);
        let other = fixture::run(&doc, &opts)
            .table_at(copy)
            .unwrap()
            .iter()
            .map(|(name, _)| name.clone())
            .filter(|name| {
                name.kind == EntityKind::Edge && matches!(name.path[0], RoleSeg::LateralEdge(_))
            })
            .nth(2)
            .unwrap();
        let from = upright(&doc, &opts, copy);
        let (doc, _) = deleted(doc, plate);
        let body = doc.output(copy, 0).unwrap();
        let (doc, notices) = edited(
            doc,
            [DocEdit::Rebind {
                body: Some(body),
                from,
                to: other,
            }],
        );
        assert_eq!(notices, []);
        assert_eq!(failure(&doc, &opts, on_copy), None);
    }

    /// **Two copies of one part: inlining one leaves the other's names**,
    /// which are spelled as the first's and as the host's.
    #[test]
    fn an_inline_of_one_copy_leaves_the_other_copys_names() {
        let (doc, [plate, copy, _, over, _], mut store) = worked_as(true, false);
        let (doc, _) = deleted(doc, over);
        let (pin, _) = block("said-pin", "the pin's block");
        let part = store.insert(pin, Tol::witness());
        let (doc, twin) = with_copy(doc, part, "pin 2");
        let opts = with_resolver(store.clone());
        let edge = upright(&doc, &opts, twin);
        let cap = end_cap(&doc, plate);
        let more = [paint(&doc, twin, &cap)];
        let (doc, _) = edited(doc, more);
        let (doc, on_twin) = rounded(doc, twin, vec![edge.clone()]);
        assert_eq!(failures(&doc, &opts), [], "the premise");
        let keys = doc.appearance().len();
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let done = editor_core::inline(&doc, copy, &resolver, Tol::witness()).unwrap();
        assert_eq!(failures(&done.doc, &opts), []);
        assert_eq!(lost(&done.doc, &opts), 0);
        assert_eq!(done.doc.appearance().len(), keys);
        let select = done
            .doc
            .node(on_twin)
            .and_then(|_| done.doc.upstream(on_twin).first().copied());
        assert_eq!(select, Some(twin), "the twin's fillet reads the twin");
        let twin_body = done.doc.output(twin, 0).unwrap();
        assert!(
            done.doc
                .appearance()
                .keys()
                .any(|key| key.at == twin_body && key.name == cap),
            "the twin's paint is as it was"
        );
        // And the other one after it.
        let again = editor_core::inline(&done.doc, twin, &resolver, Tol::witness()).unwrap();
        assert_eq!(failures(&again.doc, &opts), []);
        assert_eq!(lost(&again.doc, &opts), 0);
        assert_eq!(again.doc.appearance().len(), keys);
    }

    /// **A split that takes the copy and what is on it, then an inline of
    /// the new part, and of the copy inside it**: each step builds, and
    /// no paint is lost.
    #[test]
    fn a_split_of_the_copy_then_inlines_give_back_what_was_there() {
        let (doc, [_, copy, on_copy, over, _], mut store) = worked_as(true, false);
        let keys = doc.appearance().len();
        let cut: BTreeSet<RecipeNodeId> = [copy, on_copy, over].into();
        let resolver = Arc::new(store.clone()) as Arc<dyn editor_core::PartResolver>;
        let out = editor_core::split(
            &doc,
            &cut,
            DocumentId::derive("review-b-cut"),
            Tol::witness(),
            Some(&resolver),
            &editor_core::Stop::default(),
        )
        .unwrap();
        store.insert(out.part.clone(), Tol::witness());
        let opts = with_resolver(store.clone());
        assert_eq!(failures(&out.part, &opts), [], "the part");
        assert_eq!(failures(&out.remainder, &opts), [], "the remainder");
        assert_eq!(lost(&out.remainder, &opts), 0);
        assert_eq!(lost(&out.part, &opts), 0);
        assert_eq!(
            out.remainder.appearance().len() + out.part.appearance().len(),
            keys,
            "every paint is in one of the two"
        );
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let back = editor_core::inline(&out.remainder, out.instance, &resolver, Tol::witness())
            .unwrap()
            .doc;
        assert_eq!(failures(&back, &opts), [], "inlined");
        assert_eq!(lost(&back, &opts), 0);
        assert_eq!(back.appearance().len(), keys);
        let inner = back
            .ids()
            .into_iter()
            .find(|&id| matches!(back.node(id), Some(Node::InstantiatePart { .. })))
            .unwrap();
        let flat = editor_core::inline(&back, inner, &resolver, Tol::witness())
            .unwrap()
            .doc;
        assert_eq!(failures(&flat, &opts), [], "inlined twice");
        assert_eq!(lost(&flat, &opts), 0);
        assert_eq!(flat.appearance().len(), keys);
    }

    /// **A split that takes the host's own block and its fillet** leaves
    /// the copy's names, spelled alike, where they were.
    #[test]
    fn a_split_of_the_hosts_block_leaves_the_copys_names() {
        let (doc, [plate, _, on_copy, over, on_plate], mut store) = worked();
        let keys = doc.appearance().len();
        let mut cut: BTreeSet<RecipeNodeId> = [plate, on_plate].into();
        cut.extend(doc.ids().into_iter().filter(|&id| {
            matches!(doc.node(id), Some(Node::Place { .. })) && doc.upstream(id).contains(&plate)
        }));
        let mut above = doc.upstream(plate);
        while let Some(id) = above.pop() {
            if cut.insert(id) {
                above.extend(doc.upstream(id));
            }
        }
        let resolver = Arc::new(store.clone()) as Arc<dyn editor_core::PartResolver>;
        let out = editor_core::split(
            &doc,
            &cut,
            DocumentId::derive("review-b-cut-host"),
            Tol::witness(),
            Some(&resolver),
            &editor_core::Stop::default(),
        );
        let out = match out {
            Ok(out) => out,
            Err(refusal) => panic!("refused: {refusal}"),
        };
        store.insert(out.part.clone(), Tol::witness());
        let opts = with_resolver(store);
        assert_eq!(failures(&out.remainder, &opts), [], "the remainder");
        for fillet in [on_copy, over] {
            assert_eq!(failure(&out.remainder, &opts, fillet), None);
        }
        assert_eq!(lost(&out.remainder, &opts), 0);
        assert_eq!(lost(&out.part, &opts), 0);
        assert_eq!(
            out.remainder.appearance().len() + out.part.appearance().len(),
            keys
        );
    }

    /// A host whose ids are a pin's, holding a copy of an assembly that
    /// holds the pin beside a block of its own, with a fillet on an edge
    /// of each and paint on a cap of each, read at the assembly's copy:
    /// the host, the copy, the two fillets, and the store.
    fn nested() -> (ProfileDoc, RecipeNodeId, [RecipeNodeId; 2], PartStore) {
        let mut store = PartStore::new();
        let (pin, _) = block("said-pin", "the pin's block");
        let part = store.insert(pin, Tol::witness());
        let inner = ProfileDoc::empty(DocumentId::derive("nested-inner"), Tol::witness());
        let (inner, profile) = on_frame(
            inner,
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![square(3.0, 0.0, 0.5)],
        );
        let (inner, body) = insert(
            inner,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        let inner = labelled(place(inner, body).0, body, "the plate");
        let (inner, held) = with_copy(inner, part, "pin 1");
        let opts = with_resolver(store.clone());
        let inner = fixture::assemble_world_copies(fixture::pinned(inner, held, &opts));
        let assembly = store.insert(inner, Tol::witness());
        let (host, own) = block("said-host", "the table");
        let (host, copy) = with_copy(host, assembly, "assembly 1");
        let opts = with_resolver(store.clone());
        let host = fixture::pinned(host, copy, &opts);
        let run = fixture::run(&host, &opts);
        let names: Vec<(StableName, String)> = run
            .table_at(copy)
            .unwrap()
            .iter()
            .map(|(name, _)| (name.clone(), said(&host, &run, copy, name)))
            .collect();
        let of = |kind: EntityKind, pins: bool, role: &str| {
            names
                .iter()
                .find(|(name, said)| {
                    name.kind == kind && said.contains("pin 1") == pins && said.contains(role)
                })
                .unwrap_or_else(|| panic!("no {kind:?} {role}: {names:#?}"))
                .0
                .clone()
        };
        let caps = [
            of(EntityKind::Face, true, "the end cap"),
            of(EntityKind::Face, false, "the end cap"),
        ];
        assert!(
            caps.iter().all(|cap| !names.is_empty() && cap.node != own),
            "the premise: read at the copy, each is under the assembly's gather"
        );
        let paints = [paint(&host, copy, &caps[0]), paint(&host, copy, &caps[1])];
        let (doc, _) = edited(host, paints);
        let (doc, on_pin) = rounded(
            doc,
            copy,
            vec![of(EntityKind::Edge, true, "the lateral edge")],
        );
        let (doc, on_plate) = rounded(
            doc,
            copy,
            vec![of(EntityKind::Edge, false, "the lateral edge")],
        );
        assert_eq!(failures(&doc, &opts), [], "the premise");
        assert_eq!(lost(&doc, &opts), 0, "the premise");
        (doc, copy, [on_pin, on_plate], store)
    }

    /// **An inline of a copy that holds a copy**: a fillet on the inner
    /// part's edge and one on the assembly's own, and paint on a cap of
    /// each, are there after it. The host's ids are the inner part's.
    #[test]
    fn an_inline_of_a_copy_of_a_copy_keeps_what_is_on_it() {
        let (doc, copy, _, store) = nested();
        let opts = with_resolver(store.clone());
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let once = editor_core::inline(&doc, copy, &resolver, Tol::witness())
            .unwrap()
            .doc;
        assert_eq!(failures(&once, &opts), [], "inlined once");
        assert_eq!(lost(&once, &opts), 0, "inlined once");
        assert_eq!(once.appearance().len(), 2);
    }

    /// **And the copy inside it, inlined after**: the same four are there
    /// still.
    #[test]
    fn an_inline_of_a_copy_of_a_copy_then_of_the_inner_copy() {
        let (doc, copy, _, store) = nested();
        let opts = with_resolver(store.clone());
        let resolver = Arc::new(store) as Arc<dyn editor_core::PartResolver>;
        let once = editor_core::inline(&doc, copy, &resolver, Tol::witness())
            .unwrap()
            .doc;
        let inner = once
            .ids()
            .into_iter()
            .find(|&id| matches!(once.node(id), Some(Node::InstantiatePart { .. })))
            .unwrap();
        let twice = editor_core::inline(&once, inner, &resolver, Tol::witness())
            .unwrap()
            .doc;
        assert_eq!(failures(&twice, &opts), [], "inlined twice");
        assert_eq!(lost(&twice, &opts), 0, "inlined twice");
        assert_eq!(twice.appearance().len(), 2);
    }
}
