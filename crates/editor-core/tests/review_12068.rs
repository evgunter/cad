//! Probes for the review of PR 12068. Each prints what it measured.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code, unused)]

mod blocks;
mod corpus;
mod fixture;
mod wire;

use corpus::cup;
use editor_core::names::EntityKind;
use editor_core::persist::{load, save};
use editor_core::test_support::evaluate;
use editor_core::*;
use fixture::len;
use geom_core::{Decide, Dual64, Tol};
use serde_json::{Value, json};
use topo::{Opening, OpeningMode};

fn scene() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let d = cup::document();
    let blank = (d.doc.ids().iter().copied())
        .find(|&id| matches!(d.doc.node(id), Some(Node::Extrude { .. })))
        .unwrap();
    (d.doc, blank, d.result.unwrap())
}
fn run(doc: &ProfileDoc, prior: Option<&Evaluation<f64>>) -> Evaluation<f64> {
    evaluate(doc, prior, &CancelToken::new(), &EvalOptions::default(), Tol::witness())
}
fn split(text: &str) -> (String, Value) {
    let (h, b) = text.split_once('\n').unwrap();
    (h.to_owned(), serde_json::from_str(b).unwrap())
}
fn join(h: &str, v: &Value) -> String {
    format!("{h}\n{}", serde_json::to_string_pretty(v).unwrap())
}
fn say(text: &str) -> String {
    match load(text, Tol::witness()) {
        Ok(_) => "LOADS".into(),
        Err(e) => editor_core::persist::load_refusal_said(text, &e, editor_core::sentence::Labels::Kept).to_string(),
    }
}
/// The path to the shell's `open` in the body.
fn shell_open_at(v: &mut Value) -> &mut Value {
    fn find<'a>(v: &'a mut Value) -> Option<&'a mut Value> {
        match v {
            Value::Object(m) => {
                if m.get("Shell").is_some_and(|s| s.get("open").is_some()) {
                    return m.get_mut("Shell").unwrap().get_mut("open");
                }
                m.values_mut().find_map(find)
            }
            Value::Array(a) => a.iter_mut().find_map(find),
            _ => None,
        }
    }
    find(v).unwrap()
}

#[test]
fn hand_made_json() {
    let (doc, blank, shell) = scene();
    let text = save(&doc, Tol::witness()).unwrap();
    let (h, mut v) = split(&text);
    let faces = shell_open_at(&mut v)["Faces"]["faces"].clone();
    let mut c = doc.clone();
    let closed = apply(&doc, &DocEdit::SetShellOpen { node: shell, open: ShellOpen::authored(blank, None), fresh: vec![] }, Tol::witness()).unwrap().doc;
    let (_, mut cv) = split(&save(&closed, Tol::witness()).unwrap());
    let target = shell_open_at(&mut cv)["Closed"]["target"].clone();
    println!("closed wire: {}", shell_open_at(&mut cv));
    let cases = vec![
        faces.clone(),
        json!({"Faces": {"faces": faces}}),
        json!({"Faces": {"faces": faces, "mode": null}}),
        json!({"Faces": {"faces": faces, "mode": "Flat"}}),
        json!({"Faces": {"faces": faces, "mode": ""}}),
        json!({"Faces": {"faces": faces, "mode": 1}}),
        json!({"Faces": {"mode": "flat"}}),
        json!({"Faces": {"faces": [], "mode": "flat"}}),
        json!({"Faces": {"faces": null, "mode": "flat"}}),
        json!({"Faces": {"faces": target, "mode": "flat"}}),
        json!({"Closed": {"target": target}}),
        json!({"Closed": {"target": target, "mode": "flat"}}),
        json!({"Closed": {"target": faces}}),
        json!({"Closed": {}}),
        json!({"Closed": null}),
        json!("Closed"),
        json!({}),
        Value::Null,
        json!([]),
        json!({"Faces": {"faces": faces, "mode": "flat"}, "Closed": {"target": target}}),
        json!({"Faces": {"faces": faces, "mode": "flat", "why": 1}}),
        json!({"faces": faces, "mode": "flat"}),
        json!({"Select": {"names": []}}),
        json!({"Faces": {"faces": faces, "mode": "square"}}),
    ];
    for case in cases {
        let mut w = v.clone();
        *shell_open_at(&mut w) = case.clone();
        println!("CASE {case}\n   -> {}", say(&join(&h, &w)));
    }
    // A repeated key, which serde_json's Value cannot spell.
    for dup in ["\"mode\": \"flat\", \"mode\": \"square\"", "\"mode\": \"square\", \"mode\": \"flat\""] {
        let t = text.replacen("\"mode\": \"flat\"", dup, 1);
        println!("CASE dup {dup}\n   -> {}", say(&t));
    }
    // No `open` at all.
    let mut w = v.clone();
    fn drop_open(v: &mut Value) {
        match v {
            Value::Object(m) => {
                if let Some(s) = m.get_mut("Shell") { s.as_object_mut().unwrap().remove("open"); }
                m.values_mut().for_each(drop_open);
            }
            Value::Array(a) => a.iter_mut().for_each(drop_open),
            _ => {}
        }
    }
    drop_open(&mut w);
    println!("CASE no open\n   -> {}", say(&join(&h, &w)));
    // The selection emptied.
    let mut w = v.clone();
    fn empty_names(v: &mut Value, key: &str) {
        match v {
            Value::Object(m) => {
                if let Some(s) = m.get_mut(key) {
                    if let Some(sel) = s.pointer_mut("/def/Select/names") { *sel = json!([]); }
                }
                m.values_mut().for_each(|v| empty_names(v, key));
            }
            Value::Array(a) => a.iter_mut().for_each(|v| empty_names(v, key)),
            _ => {}
        }
    }
    empty_names(&mut w, faces.as_str().unwrap());
    println!("CASE emptied selection\n   -> {}", say(&join(&h, &w)));

    // A closed shell as the base wrote it: the read of an empty selection.
    let mut legacy = w.clone();
    *shell_open_at(&mut legacy) = faces.clone();
    println!("LEGACY CLOSED\n   -> {}", say(&join(&h, &legacy)));
    // As told: `Closed` with the body it hollows, the selection left.
    let mut told = legacy.clone();
    *shell_open_at(&mut told) = json!({"Closed": {"target": target}});
    println!("LEGACY CLOSED, WRITTEN AS TOLD\n   -> {}", say(&join(&h, &told)));
    // And the selection variable taken out by hand.
    fn drop_key(v: &mut Value, key: &str) {
        match v {
            Value::Object(m) => { m.remove(key); m.values_mut().for_each(|v| drop_key(v, key)); }
            Value::Array(a) => a.iter_mut().for_each(|v| drop_key(v, key)),
            _ => {}
        }
    }
    let mut dropped = told.clone();
    drop_key(&mut dropped, faces.as_str().unwrap());
    println!("  ... AND THE SELECTION DROPPED\n   -> {}", say(&join(&h, &dropped)));
    // Told `Closed` with the node, the other reading of "the body it hollows".
    let mut node = legacy.clone();
    *shell_open_at(&mut node) = json!({"Closed": {"target": serde_json::to_value(blank).unwrap()}});
    println!("  ... TARGET AS THE NODE\n   -> {}", say(&join(&h, &node)));
}

#[test]
fn the_edit_on_the_wire() {
    let (doc, blank, shell) = scene();
    let top = cup::top(blank);
    let e: DocEdit<ProfileProgram> = DocEdit::SetShellOpen {
        node: shell,
        open: ShellOpen::authored(blank, Some(Opening::of([top], OpeningMode::Square))),
        fresh: vec![],
    };
    let v = serde_json::to_value(&e).unwrap();
    println!("EDIT {v}");
    let back: DocEdit<ProfileProgram> = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&back).unwrap(), v);
    let d1 = apply(&doc, &e, Tol::witness()).unwrap().doc;
    let d2 = apply(&doc, &back, Tol::witness()).unwrap().doc;
    assert!(d1.bit_eq(&d2));
    // The old spelling of an insert in an edit log.
    let select = v.pointer("/SetShellOpen/open/Faces/faces").unwrap().clone();
    for old in [select, json!({"Var": "1:0000000000000000"})] {
        let mut w = v.clone();
        *w.pointer_mut("/SetShellOpen/open").unwrap() = old.clone();
        println!("OLD {old}\n   -> {}", serde_json::from_value::<DocEdit<ProfileProgram>>(w).map(|_| "READS".to_owned()).unwrap_or_else(|e| e.to_string()));
    }
    let mut w = v.clone();
    *w.pointer_mut("/SetShellOpen/open/Faces/mode").unwrap() = Value::Null;
    println!("NULL MODE -> {:?}", serde_json::from_value::<DocEdit<ProfileProgram>>(w).map(|_| ()).map_err(|e| e.to_string()));
}

fn kind(ev: &Evaluation<f64>, n: RecipeNodeId) -> String {
    match ev.value(n) {
        Some(_) => "a value".into(),
        None => match fixture::own_failure(ev, n) {
            Some(e) => format!("own: {}", e.kind),
            None => format!("{:?} root {}", ev.usable(n).err(), ev.node_error(n).map(|e| e.kind.to_string()).unwrap_or_default()).chars().take(300).collect(),
        },
    }
}

#[test]
fn the_slot_door_and_the_shell() {
    let (doc, blank, shell) = scene();
    let tol = Tol::witness();
    let top = cup::top(blank);
    let set = |d: &ProfileDoc, slot, v: Operand| apply(d, &DocEdit::SetParam { node: shell, slot: SlotId::Operand(slot), value: SlotValue::from(v), fresh: vec![] }, tol);
    let closed = apply(&doc, &DocEdit::SetShellOpen { node: shell, open: ShellOpen::authored(blank, None), fresh: vec![] }, tol).unwrap().doc;
    for (what, r) in [
        ("closed, Open := faces", set(&closed, OperandSlot::Open, Operand::select(blank, vec![top.clone()]))),
        ("closed, Target := blank", set(&closed, OperandSlot::Target, Operand::Node(blank))),
        ("opened, Target := blank", set(&doc, OperandSlot::Target, Operand::Node(blank))),
        ("opened, Open := none", set(&doc, OperandSlot::Open, Operand::select(blank, vec![]))),
        ("opened, Open := top", set(&doc, OperandSlot::Open, Operand::select(blank, vec![top.clone()]))),
        ("opened, Open := itself", set(&doc, OperandSlot::Open, Operand::select(shell, vec![top.clone()]))),
        ("closed onto itself", apply(&doc, &DocEdit::SetShellOpen { node: shell, open: ShellOpen::authored(shell, None), fresh: vec![] }, tol)),
        ("faces read is a body", apply(&doc, &DocEdit::SetShellOpen { node: shell, open: ShellOpen::Faces(Opening { faces: Operand::Node(blank), mode: OpeningMode::Flat }), fresh: vec![] }, tol)),
        ("absent node", apply(&doc, &DocEdit::SetShellOpen { node: RecipeNodeId::new(99, 1), open: ShellOpen::authored(blank, None), fresh: vec![] }, tol)),
    ] {
        match r {
            Ok(a) => println!("{what} -> applied; maintenance {:?}", a.maintenance),
            Err(e) => println!("{what} -> {e}"),
        }
    }
}

#[test]
fn the_unbuilt_mode_beside_other_faults() {
    let (doc, blank, shell) = scene();
    let tol = Tol::witness();
    let top = cup::top(blank);
    // A blank that fails: the distance made zero.
    let bad = apply(&doc, &DocEdit::SetParam { node: blank, slot: SlotId::Distance, value: len(0.0).into(), fresh: vec![] }, tol).unwrap().doc;
    for (what, d) in [("sound", &doc), ("blank fails", &bad)] {
        for mode in OpeningMode::ALL {
            for (w, t) in [("t=.1", len(0.1)), ("t=-1", len(-1.0)), ("t=1/0", Formula::div(len(1.0), Formula::zero(Dimension::Scalar)).unwrap())] {
                let (d, n) = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fixture::insert(d.clone(), Node::shell(blank, t, Some(Opening::of([top.clone()], mode)))))) { Ok(x) => x, Err(_) => { println!("{what} {mode} {w}: insert refused"); continue } };
                println!("{what} {mode} {w}: {}", kind(&run(&d, None), n));
            }
        }
    }
}

/// What a later node says when the shell it reads is closed under it.
#[test]
fn a_rim_name_after_the_shell_is_closed() {
    let (doc, blank, shell) = scene();
    let tol = Tol::witness();
    let ev = run(&doc, None);
    let names: Vec<StableName> = ev.table_at(shell).unwrap().iter().map(|(n, _)| n.clone()).collect();
    let rims: Vec<StableName> = names.iter().filter(|n| n.kind == EntityKind::Face && matches!(n.path.as_slice(), [RoleSeg::Rim(_), ..])).cloned().collect();
    println!("rims {}", rims.len());
    let (doc, second) = fixture::insert(doc, Node::shell(shell, len(0.02), Some(Opening::of([rims[0].clone()], OpeningMode::Flat))));
    println!("a shell of the shell, opened at its rim: {}", kind(&run(&doc, None), second));
    let before = run(&doc, None);
    for (what, open) in [
        ("closed", ShellOpen::authored(blank, None)),
        ("square", ShellOpen::authored(blank, Some(Opening::of([cup::top(blank)], OpeningMode::Square)))),
    ] {
        let edit = DocEdit::SetShellOpen { node: shell, open, fresh: vec![] };
        let a = apply(&doc, &edit, tol).unwrap();
        println!("{what}: maintenance {:?}", a.maintenance);
        let ev = run(&a.doc, Some(&before));
        println!("{what}: first {} | second {}", kind(&ev, shell), kind(&ev, second));
        let back = apply(&a.doc, &DocEdit::SetShellOpen { node: shell, open: ShellOpen::authored(blank, Some(Opening::of([cup::top(blank)], OpeningMode::Flat))), fresh: vec![] }, tol).unwrap().doc;
        let ev = run(&back, Some(&ev));
        println!("{what}, back: first {} | second {}", kind(&ev, shell), kind(&ev, second));
        let was: Vec<StableName> = ev.table_at(shell).unwrap().iter().map(|(n, _)| n.clone()).collect();
        assert_eq!(was, names);
    }
}

/// The log replayed, with every kind of shell edit in it; two people's
/// edits of one document, in either order.
#[test]
fn replay_and_two_orders() {
    let (doc, blank, shell) = scene();
    let tol = Tol::witness();
    let mode = |d: &ProfileDoc, m| DocEdit::SetShellOpen { node: shell, open: ShellOpen::Faces(Opening { faces: Operand::Var(match d.node(shell) { Some(Node::Shell { open, .. }) => open.opening().unwrap().faces, _ => panic!() }), mode: m }), fresh: vec![] };
    let square = mode(&doc, OpeningMode::Square);
    let thick = DocEdit::SetParam { node: shell, slot: SlotId::ShellThickness, value: len(0.2).into(), fresh: vec![] };
    let d = |a: &ProfileDoc, es: &[&DocEdit<ProfileProgram>]| es.iter().fold(a.clone(), |d, e| apply(&d, e, tol).unwrap().doc);
    let (ab, ba) = (d(&doc, &[&square, &thick]), d(&doc, &[&thick, &square]));
    println!("mode and thickness commute: {}", ab.bit_eq(&ba));
    let repick = DocEdit::SetParam { node: shell, slot: SlotId::Operand(OperandSlot::Open), value: Operand::select(blank, vec![fixture::fname(blank, RoleSeg::Cap(CapEnd::Start))]).into(), fresh: vec![] };
    let r = apply(&d(&doc, &[&repick]), &square, tol);
    println!("mode written over a re-pick, by the old selection's id: {}", r.map(|a| format!("applied; faces {:?}", match a.doc.node(shell) { Some(Node::Shell { open, .. }) => a.doc.selection(open.opening().unwrap().faces).map(|s| s.names.clone()), _ => None })).unwrap_or_else(|e| e.to_string()));
}
