//! Reviewer rows for PR 10254.
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use pncad::document::{BodyRead, Doc};
use pncad::document::{Node, Operand, OperandSlot, ProfileProgram, RecipeNodeId};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use viewer::combine::RepickTool;
use viewer::session::{DocSession, Repicked, Selection, SessionOp};

const SIDE: f64 = 0.02;

fn len(v: f64) -> pncad::document::Formula {
    crate::common::len(v)
}

fn made(session: &mut DocSession, op: SessionOp) -> RecipeNodeId {
    let node = crate::common::session_insert(session, op);
    session.pump();
    node
}

/// What `doc` writes, as the bits a save holds.
fn text(session: &DocSession) -> String {
    let doc = session.committed_doc();
    let text = pncad::document::save(doc, Tol::witness()).expect("it saves");
    let back = pncad::document::load(&text, Tol::witness()).expect("it loads");
    assert_eq!(&back, doc, "the same document");
    text
}

fn names(session: &DocSession, fillet: RecipeNodeId) -> (RecipeNodeId, u32, BTreeSet<StableName>) {
    let tool = RepickTool::aimed(
        session.committed_doc(),
        fillet,
        OperandSlot::Selection,
        Tol::witness(),
    )
    .expect("aims")
    .reading(session.committed_doc(), session.evaluation());
    let held = tool.edges().and_then(|t| t.held_edges()).expect("held");
    (held.node, held.body, held.names.clone())
}

/// **What reads a member's entities is re-picked nine times**, across
/// three members, each undone and redone, then walked back to the first:
/// the same bits at each step. A fillet, a chamfer and a shell.
#[test]
fn a_members_entities_are_re_picked_again_and_again() {
    for kind in ["fillet", "chamfer", "shell"] {
        again_and_again(kind);
    }
}

fn again_and_again(kind: &str) {
    let shell = kind == "shell";
    let slot = if shell {
        OperandSlot::Open
    } else {
        OperandSlot::Selection
    };
    let tol = Tol::witness();
    let mut session = DocSession::inline(Doc::empty_derived("rv-10254", tol), tol);
    let body = crate::common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let pattern = made(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(SIDE * 2.0),
            },
        },
    );
    let all: Vec<Vec<StableName>> = {
        let index = crate::common::plate_index(&session);
        (0..3)
            .map(|member| {
                if shell {
                    (index.ids_in(pattern, member).iter())
                        .map(|&id| index.name_of(id).expect("named").clone())
                        .collect()
                } else {
                    (index.edges_in(pattern, member).iter())
                        .map(|&id| index.edge_name_of(id).expect("named").clone())
                        .collect()
                }
            })
            .collect()
    };
    let of = |member: u32, at: usize| {
        let all = &all[member as usize];
        BTreeSet::from([all[at % all.len()].clone()])
    };
    let selection: Vec<StableName> = of(1, 0).into_iter().collect();
    let size = len(SIDE / 10.0);
    let op = match kind {
        "fillet" => SessionOp::AddFillet {
            target: pattern,
            selection,
            radius: size,
        },
        "chamfer" => SessionOp::AddChamfer {
            target: pattern,
            selection,
            distance: size,
        },
        _ => SessionOp::AddShell {
            target: pattern,
            open: crate::common::flat(selection),
            thickness: size,
        },
    };
    let fillet = made(&mut session, op);
    let mut states = vec![text(&session)];
    for turn in 1..10_usize {
        let member = (turn % 3) as u32;
        let pick = of(member, turn);
        let outcome = session.perform(SessionOp::Repick {
            node: fillet,
            slot,
            pick: if shell {
                Repicked::Opening {
                    target: pattern,
                    open: crate::common::flat(pick.iter().cloned().collect::<Vec<_>>()),
                }
            } else {
                Repicked::Entities {
                    target: pattern,
                    names: pick.iter().cloned().collect(),
                }
            },
        });
        assert!(outcome.refusal.is_none(), "{turn}: {:?}", outcome.refusal);
        session.pump();
        if !shell {
            assert_eq!(names(&session, fillet), (pattern, member, pick), "{turn}");
        }
        let now = text(&session);
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
        assert_eq!(text(&session), states[turn - 1], "{turn}: undone");
        assert!(session.perform(SessionOp::Redo).refusal.is_none());
        session.pump();
        assert_eq!(text(&session), now, "{turn}: redone");
        states.push(now);
    }
    for at in (0..states.len() - 1).rev() {
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
        assert_eq!(text(&session), states[at], "back to {at}");
    }
}

/// **Nothing that is no path is seated at a sweep's path**, whichever
/// way it is picked, and each refusal is the kind's.
#[test]
fn nothing_but_a_path_is_seated_at_a_sweeps_path() {
    let tol = Tol::witness();
    let doc = crate::corpus::path_sweeps::document().doc;
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    let doc = session.committed_doc().clone();
    let sweep = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Sweep { .. })))
        .expect("a sweep");
    let was = text(&session);
    let mut paths = 0;
    let mut said = BTreeSet::new();
    let mut reads: Vec<(bool, Operand)> = Vec::new();
    for id in doc.ids() {
        let path = matches!(doc.node(id), Some(Node::<ProfileProgram>::Path(_)));
        reads.push((path, Operand::Node(id)));
        reads.extend((0..doc.outputs(id).len()).map(|p| (path, Operand::output(id, p as u8))));
    }
    reads.extend(doc.var_ids().into_iter().map(|v| {
        let path = doc
            .operation_of(v)
            .is_some_and(|n| matches!(doc.node(n), Some(Node::Path(_))));
        (path, Operand::Var(v))
    }));
    for (path, read) in reads {
        let whole = matches!(read, Operand::Node(_));
        let outcome = session.perform(SessionOp::Repick {
            node: sweep,
            slot: OperandSlot::Path,
            pick: Repicked::Read(BodyRead::plain(read.clone())),
        });
        match outcome.refusal {
            None => {
                assert!(path, "{read:?} is no path, and was seated");
                paths += 1;
                assert!(session.perform(SessionOp::Undo).refusal.is_none());
            }
            Some(refusal) => {
                assert!(!(path && whole), "{read:?} is a path: {refusal:?}");
                if whole {
                    said.insert(refusal.to_string());
                }
            }
        }
        assert_eq!(text(&session), was, "{read:?}");
    }
    assert!(paths >= 2);
    println!("{said:#?}");
    // And by the tool, as a click or a graph pick feeds it.
    for id in doc.ids() {
        let path = matches!(doc.node(id), Some(Node::Path(_)));
        let mut tools = viewer::tools::Tools::new();
        tools.open_repick(RepickTool::aimed(&doc, sweep, OperandSlot::Path, tol).expect("aims"));
        let notices = tools.feed(
            &doc,
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(Selection::Node(id))],
        );
        let op = tools.repick().expect("open").op(&doc, session.evaluation());
        println!("{:?} path={path} op={} {notices:?}", id, op.is_ok());
        if let Ok(op) = op {
            let refused = session.perform(op).refusal;
            assert_eq!(refused.is_none(), path, "{id:?}: {refused:?}");
            if refused.is_none() {
                session.perform(SessionOp::Undo);
            }
        }
    }
}

#[cfg(feature = "app")]
mod driven {
    use egui::{Modifiers, PointerButton, Vec2, pos2};
    use viewer::app::drive::Driver;

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    /// **`Clear picks`, then `Select all edges`, on one member of a
    /// pattern**: the button is there to press, as on main, where the
    /// edge last picked said which member. RED at 4ffab872d: the
    /// selection is the whole pattern's node by then, which draws four
    /// bodies, so the button is disabled.
    #[test]
    fn a_members_edges_are_all_selected_after_clear_picks() {
        let mut d = Driver::start(
            crate::common::tempdir("rv-10254").join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(Vec2::new(1280.0, 800.0));
        d.settle().expect("settles");
        for at in ["Add", "New profile", "m", "mm", "Add rectangle loop"] {
            click(&mut d, at);
        }
        for (row, value) in [("width = ", "60"), ("height = ", "40"), ("Extrude", "30")] {
            click(&mut d, row);
            d.type_text(value).expect("typed");
            d.key(egui::Key::Enter, Modifiers::NONE).expect("pressed");
            d.settle().expect("settles");
        }
        for at in [
            "Combine",
            "Pattern tool\u{2026}",
            "linear",
            "instances",
            "Commit pattern",
            "Zoom to fit",
            "Reshape",
            "Blend tool\u{2026}",
        ] {
            click(&mut d, at);
        }
        // An upright edge of the last member, where the fitted view draws it.
        d.click_at(
            pos2(697.0, 546.0),
            PointerButton::Primary,
            Modifiers::NONE,
            1,
        )
        .expect("clicked");
        d.settle().expect("settles");
        assert!(
            d.shows("1 edge picked on body 3 of Place 1"),
            "{}",
            d.dump()
        );
        click(&mut d, "Clear picks");
        d.click("Select all edges", 0)
            .unwrap_or_else(|error| panic!("{error}"));
        d.settle().expect("settles");
        assert!(
            d.shows("12 edges picked on body 3 of Place 1"),
            "{}",
            d.dump()
        );
    }
}
