//! **PROBE (perf/probe-insertion), not a contract.** What the viewer's
//! own operations do in the middle of a chain of cuts, and to the
//! selections after it. The kernel half is
//! `crates/editor-core/tests/perf_probe_insertion.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use pncad::document::{
    BodyRead, Doc, DocEdit, Node, Operand, OperandSlot, ProfileProgram, RecipeNodeId,
};
use pncad::geom_core::Tol;
use pncad::prelude::{RoleSeg, StableName};
use viewer::session::{BooleanSpec, DocSession, OpOutcome, Repicked, SessionOp};

const CUTS: usize = 6;

struct Chain {
    doc: Doc<ProfileProgram>,
    tools: Vec<RecipeNodeId>,
    cuts: Vec<RecipeNodeId>,
    spare: RecipeNodeId,
}

/// A 40 mm blank cut by a row of 2 mm pins, and one spare pin.
fn chain(tol: Tol) -> Chain {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("perf-probe-viewer", tol);
    let block = |doc: Doc<ProfileProgram>, side: f64| {
        let (doc, p) = common::square_profile(&doc, side, tol);
        common::inserted(
            &doc,
            Node::Extrude {
                profile: p.into(),
                distance: common::len(0.04),
            },
            tol,
        )
    };
    let (doc, blank) = block(doc, 0.04);
    let (mut doc, pin) = block(doc, 0.002);
    let mut placed = Vec::new();
    for i in 0..=CUTS {
        let x = 0.004 * f64::from(u32::try_from(i).unwrap()) - 0.012;
        let (next, copy) = crate::fixture::slid(doc, blank, pin, [x, 0.0, 0.01]);
        doc = next;
        placed.push(copy);
    }
    let spare = placed.pop().unwrap();
    let mut cuts = Vec::new();
    let mut body = blank;
    for &tool in &placed {
        let (next, cut) = common::inserted(
            &doc,
            Node::Subtract {
                from: body.into(),
                tool: tool.into(),
            },
            tol,
        );
        doc = next;
        cuts.push(cut);
        body = cut;
    }
    Chain {
        doc,
        tools: placed,
        cuts,
        spare,
    }
}

/// The blank's vertical edges as `node`'s table names them.
fn verticals(session: &DocSession, node: RecipeNodeId) -> Vec<StableName> {
    let eval = session.evaluation().expect("landed");
    pncad::select::all_edges(eval, node)
        .into_iter()
        .filter(|name| {
            let mut at = name;
            let mut plate_side = true;
            loop {
                match at.path.as_slice() {
                    [RoleSeg::From { of, .. }] => at = of,
                    [RoleSeg::LateralEdge(_)] => break,
                    _ => {
                        plate_side = false;
                        break;
                    }
                }
            }
            plate_side && node_is_blank(session, at.node)
        })
        .collect()
}

/// The blank is the first extrude the document holds.
fn node_is_blank(session: &DocSession, node: RecipeNodeId) -> bool {
    let doc = session.committed_doc();
    doc.ids()
        .iter()
        .find(|&&n| matches!(doc.node(n), Some(Node::Extrude { .. })))
        == Some(&node)
}

fn from_of(session: &DocSession, cut: RecipeNodeId) -> Option<RecipeNodeId> {
    let doc = session.committed_doc();
    match doc.node(cut) {
        Some(Node::Subtract { from, .. }) => doc.operation_of(from.read),
        _ => None,
    }
}

fn arms(edits: &[DocEdit<ProfileProgram>]) -> Vec<String> {
    edits
        .iter()
        .map(|e| {
            let s = format!("{e:?}");
            s.split([' ', '{']).next().unwrap().to_owned()
        })
        .collect()
}

fn told(what: &str, o: &OpOutcome) {
    let rows: Vec<String> = o
        .maintenance
        .iter()
        .map(|m| {
            format!("{m:?}")
                .split([' ', '{'])
                .next()
                .unwrap()
                .to_owned()
        })
        .collect();
    println!(
        "  {what}: commits {:?}; maintenance {rows:?}; refusal {:?}",
        arms(&o.committed),
        o.refusal.as_ref().map(ToString::to_string)
    );
}

fn stands(session: &DocSession, what: &str, node: RecipeNodeId) {
    let ev = session.evaluation().expect("landed");
    let kind = ev.node_error(node).map(|e| {
        let s = format!("{:?}", e.kind);
        s.chars().take(60).collect::<String>()
    });
    println!("  {what}: builds {} {kind:?}", ev.stand(node).is_ok());
}

/// A session over the chain with a fillet of a vertical edge on the last
/// cut and a chamfer of another on the fillet, made by its own ops.
fn session(c: &Chain, tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut s = DocSession::inline(c.doc.clone(), tol);
    s.pump();
    let last = *c.cuts.last().unwrap();
    let edge = verticals(&s, last)[0].clone();
    let fillet = common::session_insert(
        &mut s,
        SessionOp::AddFillet {
            target: last,
            radius: common::len(0.001),
            selection: vec![edge],
        },
    );
    s.pump();
    let edge = verticals(&s, fillet)
        .pop()
        .expect("a vertical edge the fillet left");
    let chamfer = common::session_insert(
        &mut s,
        SessionOp::AddChamfer {
            target: fillet,
            distance: common::len(0.001),
            selection: vec![edge],
        },
    );
    s.pump();
    stands(&s, "at the start, fillet", fillet);
    stands(&s, "at the start, chamfer", chamfer);
    (s, fillet, chamfer)
}

#[test]
fn the_viewer_mid_chain() {
    let tol = Tol::witness();
    let c = chain(tol);

    println!("\n== V1. a feature gesture aimed at a mid-chain body");
    let (mut s, fillet, _) = session(&c, tol);
    let edge = verticals(&s, c.cuts[2])[1].clone();
    let o = s.perform(SessionOp::AddFillet {
        target: c.cuts[2],
        radius: common::len(0.001),
        selection: vec![edge],
    });
    told("AddFillet on cut3", &o);
    println!(
        "  cut4 still reads cut3: {}",
        from_of(&s, c.cuts[3]) == Some(c.cuts[2])
    );
    let o = s.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Subtract {
            from: BodyRead::plain(Operand::Node(c.cuts[2])),
            tool: vec![BodyRead::plain(Operand::Node(c.spare))],
        },
        relates: Vec::new(),
    });
    told("AddBoolean cut3 - spare", &o);
    println!(
        "  cut4 still reads cut3: {}",
        from_of(&s, c.cuts[3]) == Some(c.cuts[2])
    );
    s.pump();
    stands(&s, "fillet", fillet);

    println!("== V2. an insertion by hand: the cut, then Repick of the next cut's from");
    let (mut s, fillet, chamfer) = session(&c, tol);
    let o = s.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Subtract {
            from: BodyRead::plain(Operand::Node(c.cuts[2])),
            tool: vec![BodyRead::plain(Operand::Node(c.spare))],
        },
        relates: Vec::new(),
    });
    told("AddBoolean cut3 - spare", &o);
    let new = o.made.expect("a cut was made");
    let o = s.perform(SessionOp::Repick {
        node: c.cuts[3],
        slot: OperandSlot::From,
        pick: Repicked::Read(BodyRead::plain(Operand::Node(new))),
    });
    told("Repick cut4.from", &o);
    s.pump();
    stands(&s, "fillet", fillet);
    stands(&s, "chamfer", chamfer);
    let last = *c.cuts.last().unwrap();
    let names = vec![verticals(&s, last)[0].clone()];
    let o = s.perform(SessionOp::Repick {
        node: fillet,
        slot: OperandSlot::Selection,
        pick: Repicked::Entities {
            target: last,
            names,
        },
    });
    told("Repick the fillet's edge", &o);
    s.pump();
    stands(&s, "fillet", fillet);
    stands(&s, "chamfer", chamfer);
    let names = vec![verticals(&s, fillet).pop().unwrap()];
    let o = s.perform(SessionOp::Repick {
        node: chamfer,
        slot: OperandSlot::Selection,
        pick: Repicked::Entities {
            target: fillet,
            names,
        },
    });
    told("Repick the chamfer's edge", &o);
    s.pump();
    stands(&s, "chamfer", chamfer);

    println!("== V3. the delete button mid-chain");
    let (mut s, fillet, _) = session(&c, tol);
    for (what, node) in [("cut4", c.cuts[3]), ("cut4's tool copy", c.tools[3])] {
        let a = s.delete_affordance(node);
        println!(
            "  {what}: label {:?}, hover {:?}, refusal {:?}",
            a.label,
            a.hover,
            s.delete_refusal(node).map(|r| r.to_string())
        );
    }
    let o = s.perform(SessionOp::DeleteNode { node: c.tools[3] });
    told("DeleteNode cut4's tool copy", &o);
    s.pump();
    println!(
        "  cut5's from is live: {}",
        from_of(&s, c.cuts[4]).is_some()
    );
    stands(&s, "cut5", c.cuts[4]);
    stands(&s, "fillet", fillet);
}
