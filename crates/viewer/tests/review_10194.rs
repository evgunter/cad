//! **Review of PR 10194**: what a person sees and can do of a named
//! source whose body is gone: its row, the row of a source of it, the
//! re-point the refusal advises, and a union that still reads it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use pncad::document::{
    Bodies, Doc, DocEdit, EditError, Node, Operand, ProfileProgram, RecipeNodeId, VarDecl, VarId,
    VarName,
};
use pncad::geom_core::Tol;
use viewer::props::source_rows;
use viewer::relations::DELETED;
use viewer::session::{DocSession, Refusal, SessionOp};

const SIZE: [f64; 3] = [0.02, 0.02, 0.01];

fn step(
    doc: &Doc<ProfileProgram>,
    edit: DocEdit<ProfileProgram>,
) -> Result<(Doc<ProfileProgram>, Option<RecipeNodeId>), EditError> {
    pncad::document::apply(doc, &edit, Tol::witness()).map(|a| (a.doc, a.record.minted))
}

fn insert(node: pncad::document::AuthoredNode) -> DocEdit<ProfileProgram> {
    DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    }
}

fn source(
    doc: &Doc<ProfileProgram>,
    name: &'static str,
    of: Operand,
) -> (Doc<ProfileProgram>, VarId) {
    let doc = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::source(of),
        },
    )
    .unwrap()
    .0;
    let var = doc.var_named(name).unwrap();
    (doc, var)
}

fn body_of(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> VarId {
    doc.read_of_node(node).expect("one body")
}

/// Two boxes, `bracket` a source of the first, and `spare` one of
/// `bracket`.
fn two(name: &str) -> (Doc<ProfileProgram>, [RecipeNodeId; 2], [VarId; 2]) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived(name, tol), tol);
    let first = common::xy_box_in(&mut session, SIZE);
    let second = common::xy_box_in(&mut session, SIZE);
    session.pump();
    let doc = session.committed_doc().clone();
    let (doc, bracket) = source(&doc, "bracket", first.into());
    let (doc, spare) = source(&doc, "spare", Operand::Var(bracket));
    (doc, [first, second], [bracket, spare])
}

/// **A source of a source reads as that source**, whether or not the body
/// under both is there: `spare = bracket`, whose own row says what is
/// gone.
#[test]
fn review_a_source_of_a_stranded_source_names_the_source_it_reads() {
    let (doc, [first, _], _) = two("rv-10194-rows");
    let said = |doc: &Doc<ProfileProgram>| -> Vec<String> {
        source_rows(doc).into_iter().map(|row| row.body).collect()
    };
    assert_eq!(said(&doc)[1], "bracket", "live");
    let doc = step(&doc, DocEdit::DeleteNode { id: first }).unwrap().0;
    assert_eq!(said(&doc), [DELETED.to_owned(), "bracket".to_owned()]);
}

/// **The recourse the refusal names, as a person takes it**: the source's
/// own re-point button onto the other box, and the source placed then.
#[test]
fn review_a_stranded_source_is_re_pointed_and_placed() {
    let tol = Tol::witness();
    let (doc, [first, second], [bracket, _]) = two("rv-10194-recourse");
    let mut session = common::inline_without_door(doc, tol);
    let gone = session.perform(SessionOp::DeleteNode { node: first });
    assert!(gone.refusal.is_none(), "{:?}", gone.refusal);
    let place = |doc: &Doc<ProfileProgram>| {
        step(
            doc,
            insert(common::world_place(Operand::Name(VarName::from_static(
                "bracket",
            )))),
        )
        .map(drop)
        .map_err(|e| e.to_string())
    };
    assert!(place(session.committed_doc()).is_err());
    let button = session
        .repoint_button(bracket, Some(second))
        .expect("a button");
    let out = session.perform(button.op.expect("enabled"));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(place(session.committed_doc()), Ok(()));
}

/// `union(x, y, bracket)`, the body `bracket` reads deleted by the
/// document's own delete: a document another author hands the viewer.
fn stranded_union(name: &str) -> (Doc<ProfileProgram>, RecipeNodeId, [RecipeNodeId; 2]) {
    let (doc, [first, _], [bracket, _]) = two(name);
    let space = doc.space_of(body_of(&doc, first)).expect("a space");
    let copy = |doc: &Doc<ProfileProgram>, of: RecipeNodeId| {
        let node = Node::place(
            pncad::document::BodyRead::plain(Operand::Node(of)),
            Operand::Var(space),
            editor_core::stand().bundle(),
        );
        let (doc, id) = step(doc, insert(node)).unwrap();
        (doc, id.unwrap())
    };
    let (doc, x) = copy(&doc, first);
    let (doc, y) = copy(&doc, first);
    let (doc, held) = copy(&doc, first);
    let doc = step(
        &doc,
        DocEdit::DefineVar {
            var: bracket.into(),
            def: VarDecl::source(Operand::Node(held)),
            fresh: Vec::new(),
        },
    )
    .unwrap()
    .0;
    let (doc, union) = step(
        &doc,
        insert(Node::Union {
            members: Bodies::spelled(vec![
                Operand::Node(x).into(),
                Operand::Node(y).into(),
                Operand::Var(bracket).into(),
            ]),
        }),
    )
    .unwrap();
    let doc = step(&doc, DocEdit::DeleteNode { id: held }).unwrap().0;
    (doc, union.unwrap(), [x, y])
}

/// **A person deletes a body a union reads, though the union also reads a
/// source whose body is gone**, as they could before.
#[test]
fn review_a_delete_lands_beside_a_stranded_member() {
    let tol = Tol::witness();
    let (doc, union, [x, _]) = stranded_union("rv-10194-delete");
    let mut session: DocSession = common::inline_without_door(doc, tol);
    let refused = session.delete_refusal(x).map(|r| viewer::shown(&*r));
    let out = session.perform(SessionOp::DeleteNode { node: x });
    assert_eq!(refused, None);
    assert!(
        !matches!(out.refusal, Some(Refusal::Edit(_))),
        "{:?}",
        out.refusal
    );
    assert!(session.committed_doc().node(union).is_some());
}

#[cfg(feature = "app")]
mod driven {
    use super::*;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    /// **Nothing a person reads calls the source "an unnamed variable" or
    /// says an id**: the variables, the graph and Properties of a copy and
    /// a union a delete stranded, named and unnamed.
    #[test]
    fn review_no_surface_says_an_unnamed_variable() {
        let tol = Tol::witness();
        // The app opens on a product: a world copy of `live`.
        let shown = |doc: &Doc<ProfileProgram>, live: RecipeNodeId| {
            let (doc, copy) = step(doc, insert(common::world_place(live.into()))).unwrap();
            step(
                &doc,
                DocEdit::SetProduct {
                    product: copy.map(Operand::Node),
                },
            )
            .unwrap()
            .0
        };
        let mut heard = Vec::new();
        for named in [true, false] {
            let (doc, [first, second], _) = two("rv-10194-words-copy");
            let (read, gone, live) = match named {
                true => (
                    Operand::Name(VarName::from_static("bracket")),
                    first,
                    second,
                ),
                false => (Operand::Node(second), second, first),
            };
            let (doc, copy) = step(&doc, insert(common::world_place(read))).unwrap();
            let doc = step(&doc, DocEdit::DeleteNode { id: gone }).unwrap().0;
            heard.push((shown(&doc, live), copy.unwrap()));
        }
        let (doc, union, [x, _]) = stranded_union("rv-10194-words");
        heard.push((shown(&doc, x), union));
        let mut said = Vec::new();
        for (n, (doc, node)) in heard.into_iter().enumerate() {
            let prefs = common::tempdir("rv-10194-words").join("prefs.toml");
            let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("the app starts");
            d.resize(egui::vec2(2000.0, 1600.0));
            d.settle().unwrap();
            let row = viewer::nodes::name_of(d.session().committed_doc(), node);
            d.click(&row, 0).unwrap();
            d.settle().unwrap();
            assert_eq!(*d.session().selection(), Selection::Node(node), "{row}");
            for landed in d.screen() {
                if landed.text.contains("unnamed variable") || landed.text.contains('#') {
                    said.push(format!("{n}: {}", landed.text));
                }
            }
        }
        assert!(said.is_empty(), "{said:#?}");
    }
}
