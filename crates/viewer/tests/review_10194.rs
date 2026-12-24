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

/// **Every door a person has over a stranded source answers**: the group
/// list, the take-overs, the bundle, a create and a re-point, each over a
/// document whose named source lost its body. No panic; and the kernel's
/// `SourceBodyGone` only where the press inserts a placement of it.
#[test]
fn review_each_door_answers_over_a_stranded_source() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use viewer::session::{BooleanSpec, PatternRuleSpec, PlaceTarget, PlacementBase};
    let tol = Tol::witness();
    let build = |strand: bool| {
        let (doc, [first, second], [bracket, spare]) = two("rv-10194-doors");
        let copy = |doc: &Doc<ProfileProgram>, of: Operand| {
            let (doc, id) = step(doc, insert(common::world_place(of))).unwrap();
            (doc, id.unwrap())
        };
        let (doc, a) = copy(&doc, Operand::Var(bracket));
        let (doc, b) = copy(&doc, second.into());
        let (doc, c) = copy(&doc, second.into());
        let mut session = common::inline_without_door(doc, tol);
        let out = session.perform(SessionOp::SetProduct {
            bodies: vec![a.into(), b.into()],
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let mut doc = session.committed_doc().clone();
        if strand {
            doc = step(&doc, DocEdit::DeleteNode { id: first }).unwrap().0;
        }
        (doc, second, [a, b, c], [bracket, spare])
    };
    let (_, second, [a, b, c], [bracket, spare]) = build(true);
    let row = || PatternRuleSpec::Linear {
        direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
        spacing: common::len(0.05),
    };
    let on = |read: Operand| BooleanSpec::Union(vec![b.into(), read.into()]);
    let boolean = |spec| SessionOp::AddBoolean {
        spec,
        relates: Vec::new(),
    };
    let shared = build(true).0;
    let bundle = |placement: RecipeNodeId, target, fewer: bool| {
        let node = shared.node(placement).unwrap().authored(&shared);
        let held = node.bundle().unwrap().to_vec();
        let keep = held.len() - usize::from(fewer);
        SessionOp::SetBundle {
            placement,
            base: PlacementBase {
                target: node.placement_target().unwrap().clone(),
                constraints: held.clone(),
            },
            target,
            constraints: held[..keep].to_vec(),
        }
    };
    let ops = vec![
        (
            "list: add the free copy",
            SessionOp::AddToProduct {
                node: c,
                body: None,
            },
        ),
        (
            "list: take the live out",
            SessionOp::TakeFromProduct {
                node: b,
                body: None,
            },
        ),
        (
            "list: take the stranded out",
            SessionOp::TakeFromProduct {
                node: a,
                body: None,
            },
        ),
        (
            "list: whole",
            SessionOp::SetProduct {
                bodies: vec![a.into(), b.into(), c.into()],
            },
        ),
        (
            "list: the source",
            SessionOp::SetProduct {
                bodies: vec![Operand::Var(bracket)],
            },
        ),
        ("list: into the world", SessionOp::ProductIntoWorld),
        (
            "bundle: as it stands",
            bundle(a, PlaceTarget::Space(VarId::WORLD), false),
        ),
        (
            "bundle: one fewer",
            bundle(a, PlaceTarget::Space(VarId::WORLD), true),
        ),
        (
            "bundle: into a new space",
            bundle(a, PlaceTarget::NewSpace, false),
        ),
        (
            "bundle: the live copy, one fewer",
            bundle(b, PlaceTarget::Space(VarId::WORLD), true),
        ),
        ("own space", SessionOp::IntoOwnSpace { placement: a }),
        ("take-over: union with the copy", boolean(on(a.into()))),
        (
            "take-over: union with the source",
            boolean(on(Operand::Var(bracket))),
        ),
        ("take-over: union beside", boolean(on(c.into()))),
        (
            "take-over: pattern of the copy",
            SessionOp::AddPattern {
                input: a.into(),
                count: 2,
                rule: row(),
            },
        ),
        (
            "take-over: pattern of the source",
            SessionOp::AddPattern {
                input: Operand::Var(bracket),
                count: 2,
                rule: row(),
            },
        ),
        (
            "take-over: fused of the source",
            SessionOp::AddFusedPattern {
                input: Operand::Var(spare),
                count: 2,
                rule: row(),
            },
        ),
        (
            "place the source",
            SessionOp::Place {
                body: Operand::Var(bracket),
                target: Operand::Var(VarId::WORLD),
                name: None,
            },
        ),
        (
            "place the copy",
            SessionOp::Place {
                body: a.into(),
                target: Operand::Var(VarId::WORLD),
                name: None,
            },
        ),
        (
            "re-point",
            SessionOp::RepointPlacements {
                source: bracket,
                onto: second.into(),
            },
        ),
        (
            "re-point the other onto it",
            SessionOp::RepointPlacements {
                source: spare,
                onto: Operand::Var(bracket),
            },
        ),
        ("delete the live copy", SessionOp::DeleteNode { node: b }),
        (
            "delete the stranded copy",
            SessionOp::DeleteNode { node: a },
        ),
        (
            "delete the live body",
            SessionOp::DeleteNode { node: second },
        ),
        ("delete the source", SessionOp::DeleteVar { var: bracket }),
    ];
    let mut panicked = Vec::new();
    let mut gone = Vec::new();
    for (what, op) in ops {
        for strand in [false, true] {
            let mut session = common::inline_without_door(build(strand).0, tol);
            session.pump();
            let ran = catch_unwind(AssertUnwindSafe(|| {
                let out = session.perform(op.clone());
                session.pump();
                out.refusal
            }));
            let state = if strand { "stranded" } else { "live" };
            match ran {
                Ok(None) => println!("{what} [{state}]: took"),
                Ok(Some(refused)) => {
                    println!("{what} [{state}]: {}", viewer::shown(&refused));
                    if format!("{refused:?}").contains("SourceBodyGone") {
                        gone.push((what, strand));
                    }
                }
                Err(_) => panicked.push((what, strand)),
            }
        }
    }
    println!("refused as gone: {gone:?}");
    assert!(panicked.is_empty(), "{panicked:?}");
    assert!(gone.iter().all(|&(_, strand)| strand), "{gone:?}");
}

/// **What a question the Place tool asks does as the document moves under
/// it**, by each of its doors.
mod asked {
    use super::*;
    use viewer::placement::{PlaceAsk, PlacementEditor};
    use viewer::session::Selection;
    use viewer::tools::{ToolKind, Tools};

    fn asking(tools: &Tools) -> Option<PlaceAsk> {
        tools.placement().and_then(PlacementEditor::asking).cloned()
    }

    fn pick(session: &DocSession, body: RecipeNodeId) -> Tools {
        let mut tools = Tools::new();
        tools.open(ToolKind::Place);
        let index = common::asm::index_of(session);
        let pick = [SessionOp::Select(Selection::Node(body))];
        let declined = tools.feed(session.doc(), Ok(&index), &pick);
        assert!(declined.is_empty(), "{declined:?}");
        assert_eq!(tools.take_place(session.doc()), None);
        tools
    }

    fn does(session: &mut DocSession, tools: &mut Tools, op: SessionOp) {
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
        let said = tools.reconcile(session.committed_doc(), session.landed_pair());
        println!("said {said:?}");
    }

    fn elsewhere() -> SessionOp {
        SessionOp::DeclareVar {
            name: VarName::from_static("w"),
            value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, 0.01),
        }
    }

    /// Two boxes, the first read by the sources `names`.
    fn sources(name: &str, names: &[&'static str]) -> (DocSession, [RecipeNodeId; 2], Vec<VarId>) {
        let tol = Tol::witness();
        let mut session = common::inline_without_door(Doc::empty_derived(name, tol), tol);
        let first = common::xy_box_in(&mut session, SIZE);
        let second = common::xy_box_in(&mut session, SIZE);
        let mut doc = session.committed_doc().clone();
        let mut vars = Vec::new();
        for text in names {
            let (next, var) = source(&doc, text, first.into());
            doc = next;
            vars.push(var);
        }
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        (session, [first, second], vars)
    }

    fn offered(tools: &Tools) -> Option<Vec<VarId>> {
        match asking(tools) {
            Some(PlaceAsk::Source { sources, .. }) => Some(sources),
            None => None,
            other => panic!("{other:?}"),
        }
    }

    /// **A source re-pointed is no longer a source of the body asked
    /// about**: what is left is one source, and nothing to choose.
    #[test]
    fn review_a_source_re_pointed_is_not_offered() {
        let (mut session, [first, second], vars) = sources("rv-ask-repoint", &["left", "right"]);
        let mut tools = pick(&session, first);
        assert_eq!(offered(&tools), Some(vars.clone()));
        let button = session.repoint_button(vars[0], Some(second)).expect("one");
        does(&mut session, &mut tools, button.op.expect("enabled"));
        let left = offered(&tools);
        // What choosing it does, where it is still offered.
        if left.is_some() {
            let doc = session.committed_doc().clone();
            let op = tools
                .placement_mut()
                .unwrap()
                .place_through(&doc, vars[0])
                .expect("a place");
            let out = session.perform(op);
            println!("chosen: refusal {:?}, made {:?}", out.refusal, out.made);
            let doc = session.committed_doc();
            if let Some(made) = out.made {
                let read = doc.through_sources(doc.copied_read(made).unwrap()).read;
                println!(
                    "it copies the first {}, the second {}; into the first's space {}",
                    read == body_of(doc, first),
                    read == body_of(doc, second),
                    doc.node_space(made) == doc.node_space(first)
                );
            }
        }
        assert!(
            !left.is_some_and(|l| l.contains(&vars[0])),
            "it reads another body"
        );
    }

    /// **One of three sources deleted leaves two to choose from.**
    #[test]
    fn review_one_source_of_three_deleted_keeps_the_question() {
        let (mut session, [first, _], vars) = sources("rv-ask-three", &["l", "m", "r"]);
        let mut tools = pick(&session, first);
        assert_eq!(offered(&tools), Some(vars.clone()));
        does(&mut session, &mut tools, elsewhere());
        assert_eq!(offered(&tools), Some(vars.clone()), "an edit elsewhere");
        does(&mut session, &mut tools, SessionOp::Undo);
        assert_eq!(offered(&tools), Some(vars.clone()), "its undo");
        does(
            &mut session,
            &mut tools,
            SessionOp::DeleteVar { var: vars[1] },
        );
        assert_eq!(offered(&tools), Some(vec![vars[0], vars[2]]));
    }

    /// The first box placed once through an unnamed source.
    fn placed_once(name: &str) -> (DocSession, RecipeNodeId, RecipeNodeId) {
        let (mut session, [first, _], _) = sources(name, &[]);
        let op = SessionOp::place_where_it_stands(session.committed_doc(), first.into()).unwrap();
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
        (session, first, out.made.unwrap())
    }

    /// **The name question goes with a delete of the body, of its one
    /// placement, with a name given elsewhere, and with the document.**
    #[test]
    fn review_the_name_question_goes_with_each_way_it_is_moot() {
        for way in ["body", "placement", "named", "document", "elsewhere"] {
            let (mut session, first, copy) = placed_once("rv-ask-name");
            let mut tools = pick(&session, first);
            let Some(PlaceAsk::Name { source, .. }) = asking(&tools) else {
                panic!("{way}: {:?}", asking(&tools))
            };
            *tools
                .placement_mut()
                .and_then(PlacementEditor::name_text_mut)
                .unwrap() = "brac".to_owned();
            println!("{way}");
            match way {
                "body" => does(
                    &mut session,
                    &mut tools,
                    SessionOp::DeleteNode { node: first },
                ),
                "placement" => does(
                    &mut session,
                    &mut tools,
                    SessionOp::DeleteNode { node: copy },
                ),
                "named" => does(
                    &mut session,
                    &mut tools,
                    SessionOp::RenameVar {
                        var: source,
                        name: Some(VarName::from_static("x")),
                    },
                ),
                "document" => tools.document_replaced(),
                _ => does(&mut session, &mut tools, elsewhere()),
            }
            let kept = matches!(
                asking(&tools),
                Some(PlaceAsk::Name { text, .. }) if text == "brac"
            );
            assert_eq!(kept, way == "elsewhere", "{way}");
            assert_eq!(asking(&tools).is_some(), kept, "{way}");
        }
    }

    /// **A name asked for the source chosen among several** follows the
    /// document as one asked by the pick does.
    #[test]
    fn review_the_name_asked_through_a_chosen_source_is_kept() {
        let (session, first, copy) = placed_once("rv-ask-through");
        let anon = session.committed_doc().copied_read(copy).unwrap();
        let (doc, named) = source(session.committed_doc(), "named", first.into());
        let mut session = common::inline_without_door(doc, Tol::witness());
        session.pump();
        let mut tools = pick(&session, first);
        let all = offered(&tools).expect("which source");
        assert!(all.contains(&anon) && all.contains(&named), "{all:?}");
        let doc = session.committed_doc().clone();
        let op = tools.placement_mut().unwrap().place_through(&doc, anon);
        assert_eq!(op, None);
        let is = |tools: &Tools| matches!(asking(tools), Some(PlaceAsk::Name { source, .. }) if source == anon);
        assert!(is(&tools), "{:?}", asking(&tools));
        does(&mut session, &mut tools, elsewhere());
        assert!(is(&tools), "an edit elsewhere: {:?}", asking(&tools));
        does(&mut session, &mut tools, SessionOp::Undo);
        assert!(is(&tools), "its undo: {:?}", asking(&tools));
        does(
            &mut session,
            &mut tools,
            SessionOp::DeleteNode { node: copy },
        );
        assert_eq!(asking(&tools), None);
    }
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
