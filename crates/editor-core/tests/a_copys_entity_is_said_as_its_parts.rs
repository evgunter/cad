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
        },
    );
    (labelled(place(doc, body).0, body, words), body)
}

/// `doc` with an instance of `part` in it, labelled `words`.
fn with_copy(doc: ProfileDoc, part: DocRef, words: &str) -> (ProfileDoc, RecipeNodeId) {
    let (doc, copy) = insert(doc, fixture::mated_instance(part));
    (labelled(doc, copy, words), copy)
}

/// The end cap of the extrude `body`.
fn end_cap(body: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![RoleSeg::Cap(CapEnd::End)],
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
    let cap = end_cap(plate);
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

/// **A part that is not at hand says the copy and the kind of entity**,
/// and nothing of the host's that shares the id. Red if the host's own
/// feature is said for the part's.
#[test]
fn a_part_not_at_hand_says_the_copy_and_the_kind() {
    let (host, plate, copy, _) = colliding();
    let blind = fixture::run(&host, &with_resolver(PartStore::new()));
    assert_eq!(
        said(&host, &blind, copy, &end_cap(plate)),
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
    let cap = end_cap(plate);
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
    let kept = held_within(&Picked(end_cap(plate), copy), &host, &run);
    let without = fixture::step(host, DocEdit::DeleteNode { id: copy }).0;
    let kept = kept.respoken(&without);
    let run = fixture::run(&without, &opts);
    let by = Speaker::of(&without).within(&run).or_held(&kept).at(copy);
    assert_eq!(
        said_by(by, &end_cap(plate)),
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

/// An edge up a corner of `on`'s body, which its feature carried in.
fn carried_upright(doc: &ProfileDoc, opts: &EvalOptions, on: RecipeNodeId) -> StableName {
    fixture::run(doc, opts)
        .table_at(on)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            name.kind == EntityKind::Edge
                && matches!(name.path.as_slice(), [RoleSeg::From { of, .. }]
                    if matches!(of.path.as_slice(), [RoleSeg::LateralEdge(_)]))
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
    let cap = end_cap(plate);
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
/// they were**: the part and the host each rounded one corner alike, and
/// the copy's rounded body is rounded again. Red if the copy's names are
/// carried back through the host's fillet, which only the host lost.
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
    let carried = carried_upright(&host, &opts, copy);
    assert_eq!(carried.node, fillet, "the premise: the ids collide");
    let (doc, again) = rounded(host, copy, vec![carried]);
    assert_eq!(failure(&doc, &opts, again), None, "the premise");
    let plan = editor_core::continuation::splice(&doc, fillet)
        .unwrap()
        .unwrap();
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    plan.apply(&mut run).unwrap();
    let done = run.finish().unwrap();
    assert_eq!(fixture::without_anonymous(&done.maintenance), []);
    assert_eq!(failure(&done.doc, &opts, again), None);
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
    let cap = end_cap(plate);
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
    let (host, stood) = fixture::stood_in(host, copy, plate);
    let (host, other) = insert(
        host.clone(),
        Node::Extrude {
            profile: match host.node(plate) {
                Some(Node::Extrude { profile, .. }) => Operand::Var(*profile),
                other => panic!("{other:?}"),
            },
            distance: len(0.5),
        },
    );
    let (host, cut) = insert(
        host,
        Node::Subtract {
            from: stood.into(),
            tool: plate.into(),
        },
    );
    let through = |read: RecipeNodeId| StableName {
        kind: EntityKind::Face,
        node: cut,
        path: vec![RoleSeg::From {
            read: host.output(read, 0).unwrap(),
            of: editor_core::NameRef::new(end_cap(plate)),
        }],
    };
    let away = |name: StableName| {
        let (_, notices) = edited(
            host.clone(),
            [
                paint(&host, cut, &name),
                DocEdit::SetParam {
                    node: cut,
                    slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Cut(0)),
                    value: Operand::source(editor_core::BodyRead::plain(Operand::from(
                        host.output(other, 0).unwrap(),
                    )))
                    .into(),
                    fresh: Vec::new(),
                },
            ],
        );
        notices
    };
    assert_eq!(away(through(stood)), [], "the copy's");
    let own = away(through(plate));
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
    let cut = |nodes: &[RecipeNodeId], id: &str| {
        let resolver =
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>;
        editor_core::split(
            &doc,
            &nodes.iter().copied().collect(),
            DocumentId::derive(id),
            Tol::witness(),
            Some(&resolver),
            &editor_core::Stop::default(),
        )
    };
    // The copy and its fillet go, the block stays.
    let done = cut(&[copy, fillet], "split-with-the-copy").expect("nothing kept is named");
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
    let block: Vec<_> = doc
        .ids()
        .into_iter()
        .filter(|id| ![RecipeNodeId::WORLD, copy, fillet].contains(id))
        .collect();
    let done = cut(&block, "split-with-the-block").expect("nothing kept is named");
    assert_eq!(done.remainder_maintenance, []);
    assert_eq!(failure(&done.remainder, &opts, fillet), None);
}

/// **A takeover rebinds no name of a copy's**, though the part reads a
/// copy of its own block under the ids the host reads the one taken over
/// by: the paint on the face is no reader of the host's copy. Red if the
/// door evaluates for it, or moves it.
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
    let cap = fixture::run(&host, &opts)
        .table_at(copy)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            matches!(name.path.as_slice(), [RoleSeg::From { read: at, of }]
                if *at == read && **of == end_cap(body))
        })
        .expect("the part's cap, carried by its fillet");
    let (host, _) = edited(host.clone(), [paint(&host, copy, &cap)]);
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
    let run = fixture::run(&done.doc, &opts);
    assert!(run.appearance.losses.is_empty(), "the paint is found");
}
