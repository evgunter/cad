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
    CapEnd, DocEdit, DocRef, DocumentId, EntityKind, EvalOptions, Evaluation, Label, Node,
    ProfileDoc, RecipeNodeId, RoleSeg, Speaker, Spelled, StableName, sentence,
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
    let whole = sentence!(Speaker::of(doc).within(run).at(site).name(name)).to_string();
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

/// **An instance in a part is said too, and the gather of the part's
/// product is not**: its own document's drawing never says it. Red if a
/// level is left out, or if the gather is said as a read.
#[test]
fn a_copy_in_a_copy_is_said_from_the_outside_in() {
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
