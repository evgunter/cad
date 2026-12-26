//! Review of `ux/space-said`: two spaces of one document are never said
//! alike, and a space's name is the same wherever one frame says it.

#![allow(clippy::expect_used, clippy::panic)]

use pncad::document::{BodyRead, Doc, DocEdit, Label, Node, Operand, ProfileProgram, VarId, stand};
use pncad::document::{RecipeNodeId, VarName};
use pncad::geom_core::Tol;
use viewer::spaces::Stands;
use viewer::test_support::{len, try_edited, try_inserted};

type D = Doc<ProfileProgram>;

fn tube() -> pncad::document::AuthoredNode {
    Node::Tube {
        major_radius: len(0.01),
        window: pncad::document::TubeWindow::Full,
        minor_radius: len(0.0025),
    }
}

fn put(doc: &D, node: pncad::document::AuthoredNode) -> (D, RecipeNodeId) {
    try_inserted(doc, node, Tol::witness()).expect("inserts")
}

fn label(doc: &D, node: RecipeNodeId, text: &str) -> D {
    let label = Some(Label::new(text).expect("a label"));
    try_edited(doc, DocEdit::SetLabel { node, label }, Tol::witness())
        .expect("labels")
        .0
}

/// `Tube 1`, and a copy of it in each of `n` `new_space()`s: the spaces'
/// nodes, and the copies.
fn copies(n: usize) -> (D, Vec<RecipeNodeId>, Vec<RecipeNodeId>) {
    let (doc, body) = put(&Doc::empty_derived("space-said", Tol::witness()), tube());
    let mut doc = label(&doc, body, "Tube 1");
    let (mut spaces, mut placed) = (Vec::new(), Vec::new());
    for _ in 0..n {
        let (next, space) = put(&doc, Node::Space);
        let read = BodyRead::plain(Operand::Node(body));
        let into = Operand::Var(next.outputs(space)[0]);
        let (next, copy) = put(&next, Node::place(read, into, stand().bundle()));
        doc = next;
        spaces.push(space);
        placed.push(copy);
    }
    (doc, spaces, placed)
}

fn said(doc: &D, spaces: &[RecipeNodeId]) -> Vec<String> {
    (spaces.iter())
        .map(|&space| Stands::at(doc, doc.outputs(space)[0]).heading())
        .collect()
}

fn apart(said: &[String]) {
    let mut read = std::collections::BTreeSet::new();
    for one in said {
        assert!(
            read.insert(one.to_lowercase()),
            "two read {one:?}: {said:#?}"
        );
    }
}

/// A label that is what another space is told further as.
#[test]
fn a_label_that_reads_as_a_name_told_further_is_told_from_it() {
    let (doc, spaces, _) = copies(3);
    let doc = label(&doc, spaces[0], "bay");
    let doc = label(&doc, spaces[1], "bay");
    let doc = label(&doc, spaces[2], "bay, the space of copy 1 of Tube 1");
    apart(&said(&doc, &spaces));
}

/// Two unlabelled spaces whose bodies' labels differ by a capital, which
/// the index counts as alike in a space's own name.
#[test]
fn two_bodies_labelled_with_one_capital_between_them_are_told_apart() {
    let (doc, spaces, placed) = copies(2);
    let doc = label(&doc, placed[0], "pin");
    let doc = label(&doc, placed[1], "Pin");
    apart(&said(&doc, &spaces));
}

/// Labels that differ by a space that a reader does not see.
#[test]
fn two_labels_with_one_blank_between_them_are_told_apart() {
    let (doc, spaces, _) = copies(2);
    let doc = label(&doc, spaces[0], "bay");
    let doc = label(&doc, spaces[1], "bay ");
    let read: Vec<String> = (said(&doc, &spaces).iter())
        .map(|one| one.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    apart(&read);
}

/// The relations list, of the copies into two spaces of one label.
#[test]
fn the_relations_list_tells_two_spaces_of_one_label_apart() {
    let (doc, spaces, placed) = copies(2);
    let doc = label(&doc, spaces[0], "bay");
    let doc = label(&doc, spaces[1], "bay");
    let reads: Vec<String> = (placed.iter())
        .map(|&copy| {
            let of = viewer::relations::relations(
                &doc,
                doc.read_index(),
                copy,
                &viewer::parts::PartFiles::Unscanned,
            );
            let row = (of.reads.iter())
                .flat_map(|row| &row.entries)
                .map(|entry| viewer::nodes::said_in(&doc, entry.said()))
                .find(|said| said.starts_with("bay"));
            row.expect("the space it is placed into")
        })
        .collect();
    apart(&reads);
}

/// An unlabelled `new_space()` whose variable's name another space reads
/// as: the graph says that name alone, as it does a label, and it opens
/// the View pane's.
#[test]
fn a_shared_variables_name_stands_alone_in_the_graph_and_opens_the_panes() {
    let (doc, spaces, _) = copies(2);
    let doc = label(&doc, spaces[0], "dock");
    let var = doc.outputs(spaces[1])[0].into();
    let name = Some(VarName::new("dock").expect("a name"));
    let doc = try_edited(&doc, DocEdit::RenameVar { var, name }, Tol::witness())
        .expect("names")
        .0;
    let view = said(&doc, &spaces);
    apart(&view);
    assert_eq!(viewer::nodes::name_of(&doc, spaces[1]), "dock");
    assert_eq!(view[1], "dock, the space of copy 2 of Tube 1");
}

/// What a node reading two spaces refuses with at evaluation, over the
/// document on screen (`NodeErrorKind::SpaceMismatch`, by `Speaker::space`).
#[test]
fn a_refused_read_of_two_spaces_says_each_as_the_viewer_does() {
    let (doc, spaces, _) = copies(2);
    let doc = label(&doc, spaces[0], "bay");
    for space in spaces {
        let space = doc.outputs(space)[0];
        let refused = pncad::document::Speaker::of(&doc).space(space);
        let name = Stands::at(&doc, space).name();
        assert_eq!(viewer::nodes::said_in(&doc, &refused), name);
    }
}

/// Undo is the old document, and saving and opening keep every name.
#[test]
fn a_saved_and_opened_document_says_its_spaces_as_it_did() {
    let (doc, spaces, _) = copies(12);
    let mut doc = doc;
    for (at, text) in [
        (0, "bay"),
        (3, "bay"),
        (5, "The world"),
        (7, "Bay"),
        (9, "dock"),
    ] {
        doc = label(&doc, spaces[at], text);
    }
    let was = said(&doc, &spaces);
    apart(&was);
    let tol = Tol::witness();
    let text = editor_core::persist::save(&doc, tol).expect("saves");
    let opened = editor_core::persist::load(&text, tol).expect("opens");
    assert_eq!(said(&opened, &spaces), was);
    let world = Stands::at(&doc, VarId::WORLD).heading();
    assert!(!was.contains(&world), "{was:#?}");
}
