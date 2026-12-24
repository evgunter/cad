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
use editor_core::{
    CapEnd, DocEdit, DocRef, DocumentId, EntityKind, EvalOptions, Evaluation, Label, Node, Operand,
    ProfileDoc, RecipeNodeId, RoleSeg, SiteSpeaker, Speaker, Spelled, SplitHalf, StableName,
    VarDecl, VarName, held_within, leaf_role, sentence,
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
