//! Review probes of PR 12199: never committed.
#![allow(clippy::all, clippy::pedantic, dead_code, unused)]
use super::*;
use pncad::document::AuthoredNode;

type Bag = BTreeMap<String, usize>;
type Ups = fn(&str, &[i64]) -> Vec<String>;

struct Scene {
    name: &'static str,
    doc: Doc<ProfileProgram>,
    /// label, node, bodies to press
    feats: Vec<(&'static str, RecipeNodeId, Vec<Option<u32>>)>,
    /// What a member was made of, one step (its own place goes to it).
    ups: Ups,
    /// What a member stands on (it is that body).
    on: Ups,
    /// volume of a member by label
    vol: fn(&str) -> f64,
}

fn none(_: &str, _: &[i64]) -> Vec<String> {
    vec![]
}
fn say(l: &str, k: &[i64]) -> String {
    let k: Vec<String> = k.iter().map(i64::to_string).collect();
    format!("{l}[{}]", k.join(","))
}
fn parse(s: &str) -> (String, Vec<i64>) {
    match s.split_once('[') {
        Some((l, k)) => (
            l.into(),
            k.trim_end_matches(']')
                .split(',')
                .map(|k| k.parse().unwrap())
                .collect(),
        ),
        None => (s.into(), vec![]),
    }
}
impl Scene {
    fn label(&self, var: VarId) -> String {
        let node = self.doc.operation_of(var);
        for (l, n, _) in &self.feats {
            if Some(*n) == node {
                let outs = self.doc.outputs(*n);
                let l = l.to_string();
                return if outs.len() > 1 {
                    format!("{l}{}", outs.iter().position(|o| *o == var).unwrap())
                } else {
                    l
                };
            }
        }
        format!("?{var:?}")
    }
    fn shown(&self, doc: &Doc<ProfileProgram>) -> Bag {
        let mut found = Bag::new();
        let mut next = vec![(RecipeNodeId::WORLD, viewer::lists::of_the_product(doc))];
        while let Some((list, entries)) = next.pop() {
            for entry in &entries {
                let mut var = entry.var();
                let one = (list, std::slice::from_ref(entry));
                let is_it = |held| held == entry.var();
                let shown = viewer::lists::members_shown(doc, one, var, &is_it);
                let copied = |var| doc.operation_of(var).and_then(|at| doc.copied_read(at));
                while doc.space_of(var) == Some(VarId::WORLD)
                    && let Some(of) = copied(var).map(|of| doc.through_sources(of).read)
                    && viewer::lists::member_count(doc, of) == viewer::lists::member_count(doc, var)
                {
                    var = of;
                }
                let node = doc.operation_of(var).unwrap();
                if matches!(doc.node(node), Some(Node::Assemble { .. })) {
                    next.push((node, viewer::lists::entries(doc, node)));
                    continue;
                }
                let name = self.label(var);
                match shown {
                    Some((_, shown)) => {
                        let keys = viewer::world::members_of(doc, node).unwrap();
                        for (at, key) in (0u32..).zip(keys) {
                            if shown.contains(&at) {
                                *found.entry(say(&name, &key)).or_default() += 1;
                            }
                        }
                    }
                    None => *found.entry(name).or_default() += 1,
                }
            }
        }
        found
    }
    fn anc(&self, x: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut next = vec![x.to_string()];
        while let Some(at) = next.pop() {
            let (l, k) = parse(&at);
            for up in (self.ups)(&l, &k) {
                if out.insert(up.clone()) {
                    next.push(up);
                }
            }
            // What it stands on is itself: its ancestors go too.
            next.extend((self.on)(&l, &k));
        }
        out
    }
}

fn vol(l: &str) -> f64 {
    match l {
        "S" | "SM" | "SR" | "S2" | "RS" => SHELL,
        "C" => f64::NAN,
        "T0" | "T1" => f64::NAN,
        _ => 1.0,
    }
}

fn fmt(b: &Bag) -> String {
    b.iter()
        .map(|(k, n)| {
            if *n == 1 {
                k.clone()
            } else {
                format!("{k}x{n}!!")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Presses in every order to `depth`, each against the rule.
fn walk(s: &Scene, depth: usize, all: bool) {
    let mut seen = BTreeSet::new();
    let mut layer = vec![(s.doc.clone(), String::new())];
    println!("=== {} : {}", s.name, fmt(&s.shown(&s.doc)));
    let (mut presses, mut odd) = (0, 0);
    for d in 0..depth {
        let mut next = Vec::new();
        for (doc, path) in layer {
            let had = s.shown(&doc);
            for (l, node, bodies) in &s.feats {
                for &body in bodies {
                    let mut session = landed(doc.clone());
                    let act = session.tried_out(|x| x.product_act(*node, body));
                    let Some(act) = act.answer else { continue };
                    let refusal = session
                        .perform(SessionOp::AddToProduct { node: *node, body })
                        .refusal;
                    session.pump();
                    presses += 1;
                    let at = format!("{path}+{l}{}", body.map_or("*".into(), |b| b.to_string()));
                    let after = session.committed_doc().clone();
                    let has = s.shown(&after);
                    let mut bad: Vec<String> = Vec::new();
                    if act.held.is_none() != refusal.is_none() {
                        bad.push("BUTTON/PRESS DISAGREE".into());
                    }
                    // the rule, for one member
                    let outs = s.doc.outputs(*node);
                    if let Some(b) = body {
                        let var = outs[0];
                        let keys = viewer::world::members_of(&s.doc, *node);
                        let split = outs.len() > 1;
                        let count = keys.as_ref().map_or(1, |k| k.len());
                        let m = if split { b as usize / 2 } else { b as usize };
                        let key = keys.map(|k| k[m].clone()).unwrap_or_default();
                        let names: Vec<String> = if split {
                            (0..2).map(|i| say(&format!("{l}{i}"), &key)).collect()
                        } else {
                            vec![say(l, &key)]
                        };
                        let is_there = |n: &String| {
                            let mut at = vec![n.clone()];
                            while let Some(x) = at.pop() {
                                if had.contains_key(&x) {
                                    return true;
                                }
                                let (l, k) = parse(&x);
                                at.extend((s.on)(&l, &k));
                            }
                            false
                        };
                        let mut want = had.clone();
                        if names.iter().all(is_there) {
                            if refusal.is_none() {
                                bad.push("there already, LANDS".into());
                            }
                        } else {
                            for n in &names {
                                for a in s.anc(n) {
                                    want.remove(&a);
                                }
                            }
                            for n in &names {
                                *want.entry(n.clone()).or_default() += 1;
                                if had.contains_key(n) {
                                    *want.get_mut(n).unwrap() -= 1;
                                }
                            }
                            if refusal.is_some() {
                                bad.push(format!(
                                    "REFUSED {:?}",
                                    act.held.as_ref().map(|h| h.to_string())
                                ));
                            } else if want != has {
                                bad.push(format!("WANT {}", fmt(&want)));
                            }
                        }
                    }
                    if refusal.is_none() {
                        if let Some(w) = said_wrong(&doc, &after, &act.label) {
                            bad.push(format!("WORDS {w}"));
                        }
                        let v = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            boxes(&session, &at)
                        }));
                        let sum: f64 = has
                            .iter()
                            .map(|(k, n)| (s.vol)(&parse(k).0) * *n as f64)
                            .sum();
                        match v {
                            Ok(v) if (v - sum).abs() > 1e-6 => {
                                bad.push(format!("VOLUME {v} not {sum}"))
                            }
                            Err(_) => bad.push("NO VOLUME".into()),
                            _ => {}
                        }
                        if has.values().any(|n| *n > 1) {
                            bad.push("DOUBLED".into());
                        }
                        does(&mut session, SessionOp::Undo);
                        if !session.committed_doc().bit_eq(&doc) {
                            bad.push("UNDO".into());
                        }
                        if seen.insert(fmt(&has)) {
                            next.push((after, format!("{at} ")));
                        }
                    }
                    if !bad.is_empty() {
                        odd += 1;
                    }
                    if all || !bad.is_empty() {
                        println!(
                            "{}{at}: \"{}\"{}\n      {} -> {}{}",
                            if bad.is_empty() { "  ok " } else { "  ?? " },
                            act.label,
                            act.held
                                .as_ref()
                                .map_or(String::new(), |h| format!(" HELD {h}")),
                            fmt(&had),
                            fmt(&has),
                            bad.iter()
                                .map(|b| format!("\n      {b}"))
                                .collect::<String>()
                        );
                    }
                }
            }
        }
        layer = next;
    }
    println!("--- {}: {presses} presses, {odd} odd", s.name);
}

fn held(doc: &Doc<ProfileProgram>, entries: Vec<Spell<Formula>>) -> Doc<ProfileProgram> {
    let (doc, list) = listing(doc, entries);
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), Tol::witness());
    in_the_slot(
        &drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0])),
        copy,
    )
}
fn whole(of: RecipeNodeId) -> Spell<Formula> {
    cells(of, &[], &[])
}
fn few(n: u32) -> Vec<Option<u32>> {
    std::iter::once(None).chain((0..n).map(Some)).collect()
}

/// raw box and its row of three.
fn base() -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let mut session = landed(Doc::empty_derived("rv", Tol::witness()));
    let raw = common::xy_box_in(&mut session, SIZE);
    let p = session_insert(&mut session, row(raw, TargetAxis::X, 3, 0.05));
    session.pump();
    (session.committed_doc().clone(), raw, p)
}
fn press(doc: &Doc<ProfileProgram>, op: SessionOp) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let mut s = landed(doc.clone());
    let made = session_insert(&mut s, op);
    (s.committed_doc().clone(), made)
}
fn union_with(
    doc: &Doc<ProfileProgram>,
    of: RecipeNodeId,
    with: impl FnOnce(&BodyRead<Formula>) -> BodyRead<Formula>,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    of_each(doc, of, |each| {
        let other = with(&each);
        Node::Union {
            members: Bodies::Spelled(vec![Spell::One(each), Spell::One(other)]),
        }
    })
}
fn tool(doc: &Doc<ProfileProgram>, raw: RecipeNodeId) -> editor_core::pose::RoleRead<Operand> {
    let viewer::session::ToolPlane::Read(t) = common::cut_across(&landed(doc.clone()), raw, 0.004)
    else {
        panic!()
    };
    t
}
fn p_of(l: &str, k: &[i64]) -> Vec<String> {
    match l {
        "S" | "T0" | "T1" | "C" | "U" => vec![say("P", k)],
        _ => vec![],
    }
}

/// 1: one feature of each, every order to depth three.
#[test]
fn a_orders() {
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    for (name, list) in [
        ("whole, shells", vec![whole(p)]),
        ("less one, shells", vec![cells(p, &[], &[&[1]])]),
        ("one by one", vec![one(p, &[0]), one(p, &[2])]),
    ] {
        walk(
            &Scene {
                name,
                doc: held(&doc, list),
                feats: vec![("P", p, few(3)), ("S", s, few(3))],
                ups: p_of,
                on: none,
                vol,
            },
            3,
            false,
        );
    }
    let (doc, raw, p) = base();
    let t = tool(&doc, raw);
    let (doc, h) = of_each(&doc, p, |target| Node::Split { target, tool: t });
    fn hv(l: &str) -> f64 {
        match l {
            "T0" | "T1" => 0.5,
            _ => 1.0,
        }
    }
    walk(
        &Scene {
            name: "whole, splits",
            doc: held(&doc, vec![whole(p)]),
            feats: vec![("P", p, few(3)), ("T", h, few(6))],
            ups: p_of,
            on: none,
            vol: hv,
        },
        2,
        false,
    );
}

/// 2: a feature of each of a feature of each.
#[test]
fn b_chains() {
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    // A union of shell i with box 0's copy above it: a body made of the shell.
    let (doc, h) = press(&doc, row(raw, TargetAxis::Z, 2, 0.05));
    let (doc, c) = of_each(&doc, s, |each| Node::shell(each, len(0.0005), Vec::new()));
    fn ups(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("P", k)],
            "C" => vec![say("S", k)],
            _ => vec![],
        }
    }
    let ev = landed(doc.clone());
    let _ = h;
    let feats = vec![("P", p, few(3)), ("S", s, few(3)), ("C", c, few(3))];
    walk(
        &Scene {
            name: "shell of shell",
            doc: held(&doc, vec![whole(p)]),
            feats,
            ups,
            on: none,
            vol,
        },
        2,
        false,
    );
    // A split of each shell.
    let (doc, raw, p) = base();
    let t = tool(&doc, raw);
    let (doc, s) = a_shell_of_each(&doc, p);
    let (doc, h) = of_each(&doc, s, |target| Node::Split { target, tool: t });
    fn ups2(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("P", k)],
            "T0" | "T1" => vec![say("S", k)],
            _ => vec![],
        }
    }
    let feats = vec![("P", p, few(3)), ("S", s, few(3)), ("T", h, few(6))];
    walk(
        &Scene {
            name: "split of shell",
            doc: held(&doc, vec![whole(p)]),
            feats: feats.clone(),
            ups: ups2,
            on: none,
            vol,
        },
        2,
        false,
    );
    // A shell of each half: of a split.
    let (doc, raw, p) = base();
    let t = tool(&doc, raw);
    let (doc, h) = of_each(&doc, p, |target| Node::Split { target, tool: t });
    let (doc, s) = of_each(&doc, h, |each| Node::shell(each, len(0.0005), Vec::new()));
    fn ups3(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("T0", k)],
            "T0" | "T1" => vec![say("P", k)],
            _ => vec![],
        }
    }
    let feats = vec![("P", p, few(3)), ("T", h, few(6)), ("S", s, few(3))];
    walk(
        &Scene {
            name: "shell of a half",
            doc: held(&doc, vec![whole(p)]),
            feats,
            ups: ups3,
            on: none,
            vol,
        },
        2,
        false,
    );
}

/// 3: made of several.
#[test]
fn c_several() {
    // Each box with the second of a pattern of each (a column over it).
    let (doc, raw, p) = base();
    let (doc, q) = press(&doc, row(p, TargetAxis::Z, 2, 0.05));
    let (doc, u) = union_with(&doc, p, |each| {
        let mut at = each.at.clone();
        at.push(Formula::count(1));
        BodyRead::indexed(Operand::from(q), at)
    });
    fn on(l: &str, k: &[i64]) -> Vec<String> {
        if l == "Q" && k[1] == 0 {
            vec![say("P", &k[..1])]
        } else {
            vec![]
        }
    }
    fn ups(l: &str, k: &[i64]) -> Vec<String> {
        if l == "U" {
            vec![say("P", k), say("Q", &[k[0], 1])]
        } else {
            vec![]
        }
    }
    fn v(l: &str) -> f64 {
        if l == "U" { 2.0 } else { 1.0 }
    }
    let feats = vec![("P", p, few(3)), ("U", u, few(3)), ("Q", q, few(2))];
    walk(
        &Scene {
            name: "union of each with its copy",
            doc: held(&doc, vec![whole(p)]),
            feats,
            ups,
            on,
            vol: v,
        },
        2,
        true,
    );
    // Each box with one box of another family.
    let (doc, raw, p) = base();
    let (doc, q) = press(&doc, row(raw, TargetAxis::Z, 2, 0.05));
    let (doc, u) = union_with(&doc, p, |_| viewer::combine::member_read(q, &[1]));
    fn ups2(l: &str, k: &[i64]) -> Vec<String> {
        if l == "U" {
            vec![say("P", k), say("Q", &[1])]
        } else {
            vec![]
        }
    }
    let feats = vec![("P", p, few(3)), ("U", u, few(3)), ("Q", q, vec![])];
    walk(
        &Scene {
            name: "union of each with one box",
            doc: held(&doc, vec![whole(p)]),
            feats,
            ups: ups2,
            on: none,
            vol: v,
        },
        2,
        true,
    );
    // One feature of member 0 beside a shell of each.
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    let (doc, o) = common::inserted(
        &doc,
        a_shell(viewer::combine::member_read(p, &[0])),
        Tol::witness(),
    );
    fn v3(l: &str) -> f64 {
        if l == "S" || l == "O" { SHELL } else { 1.0 }
    }
    let feats = vec![("P", p, few(3)), ("S", s, few(3)), ("O", o, vec![None])];
    walk(
        &Scene {
            name: "one's shell and each's",
            doc: held(&doc, vec![whole(p)]),
            feats,
            ups: p_of,
            on: none,
            vol: v3,
        },
        2,
        true,
    );
}

/// 4: two families in the group.
#[test]
fn d_bystanders() {
    let (doc, raw, p) = base();
    let (doc, m) = press(
        &doc,
        SessionOp::EachMember(viewer::session::EachMember::Mirror {
            body: p.into(),
            plane: common::cut_across(&landed(doc.clone()), raw, 1.5 * SIZE[2]),
        }),
    );
    let (doc, s) = a_shell_of_each(&doc, p);
    let (doc, w) = a_shell_of_each(&doc, m);
    fn ups(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("P", k)],
            "SM" => vec![say("M", k)],
            _ => vec![],
        }
    }
    let feats = vec![
        ("P", p, few(3)),
        ("M", m, few(3)),
        ("S", s, few(3)),
        ("SM", w, few(3)),
    ];
    walk(
        &Scene {
            name: "images, shells of both",
            doc: held(&doc, vec![whole(p)]),
            feats: feats.clone(),
            ups,
            on: none,
            vol,
        },
        2,
        false,
    );
    walk(
        &Scene {
            name: "both listed, shells of both",
            doc: held(&doc, vec![whole(p), whole(m)]),
            feats,
            ups,
            on: none,
            vol,
        },
        1,
        true,
    );
    // A split of each image.
    let (doc, raw, p) = base();
    let t = tool(&doc, raw);
    let (doc, m) = press(
        &doc,
        SessionOp::EachMember(viewer::session::EachMember::Mirror {
            body: p.into(),
            plane: common::cut_across(&landed(doc.clone()), raw, 0.5 * SIZE[2]),
        }),
    );
    let (doc, h) = of_each(&doc, m, |target| Node::Split { target, tool: t });
    fn ups2(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "T0" | "T1" => vec![say("M", k)],
            _ => vec![],
        }
    }
    fn hv(l: &str) -> f64 {
        match l {
            "T0" | "T1" => 0.5,
            _ => 1.0,
        }
    }
    let feats = vec![("P", p, few(3)), ("M", m, few(3)), ("T", h, few(6))];
    walk(
        &Scene {
            name: "split of an image",
            doc: held(&doc, vec![whole(p)]),
            feats,
            ups: ups2,
            on: none,
            vol: hv,
        },
        2,
        false,
    );
}

/// 5: a list in the group's list; two groups in the product.
#[test]
fn e_lists() {
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    let feats = vec![("P", p, few(3)), ("S", s, few(3))];
    let nested = |inner: Vec<Spell<Formula>>, rest: Vec<Spell<Formula>>, first: bool| {
        let (d, l) = listing(&doc, inner);
        let it = Spell::One(BodyRead::plain(Operand::from(l)));
        let mut all = rest;
        if first {
            all.insert(0, it)
        } else {
            all.push(it)
        }
        held(&d, all)
    };
    let cases: Vec<(&'static str, Doc<ProfileProgram>)> = vec![
        (
            "inner whole, outer nothing else",
            nested(vec![whole(p)], vec![], true),
        ),
        (
            "inner boxes 1 2, outer shell 0 by itself",
            nested(vec![cells(p, &[], &[&[0]])], vec![one(s, &[0])], true),
        ),
        (
            "the same, inner last",
            nested(vec![cells(p, &[], &[&[0]])], vec![one(s, &[0])], false),
        ),
        (
            "inner shells but 1 2, outer boxes 1 2",
            nested(
                vec![cells(s, &[], &[&[1], &[2]])],
                vec![cells(p, &[], &[&[0]])],
                true,
            ),
        ),
        (
            "inner shell 0, outer boxes 1 2",
            nested(vec![one(s, &[0])], vec![cells(p, &[], &[&[0]])], true),
        ),
        (
            "inner boxes 1, outer box 0 2",
            nested(vec![one(p, &[1])], vec![cells(p, &[], &[&[1]])], true),
        ),
    ];
    for (name, doc) in cases {
        walk(
            &Scene {
                name,
                doc,
                feats: feats.clone(),
                ups: p_of,
                on: none,
                vol,
            },
            2,
            false,
        );
    }
    // two groups
    for (name, a, b) in [
        (
            "boxes 0 1 | box 2",
            vec![cells(p, &[], &[&[2]])],
            vec![one(p, &[2]), one(s, &[0])],
        ),
        (
            "boxes 1 2 | shell 0",
            vec![cells(p, &[], &[&[0]])],
            vec![one(s, &[0])],
        ),
        (
            "shell 0 | boxes 1 2",
            vec![one(s, &[0])],
            vec![cells(p, &[], &[&[0]])],
        ),
    ] {
        let tol = Tol::witness();
        let (d, la) = listing(&doc, a);
        let (d, ca) = common::inserted(&d, common::world_place(la.into()), tol);
        let (d, lb) = listing(&d, b);
        let (d, cb) = common::inserted(&d, common::world_place(lb.into()), tol);
        let d = drawn::pinned(d, cb, &drawn::translated([0.3, 0.1, 0.0]));
        let product = Bodies::Spelled(vec![
            Spell::One(BodyRead::plain(Operand::from(ca))),
            Spell::One(BodyRead::plain(Operand::from(cb))),
        ]);
        let (d, pr) = common::inserted(&d, Node::Assemble { members: product }, tol);
        let d = in_the_slot(&d, pr);
        walk(
            &Scene {
                name,
                doc: d,
                feats: feats.clone(),
                ups: p_of,
                on: none,
                vol,
            },
            2,
            false,
        );
    }
}

/// 6: patterns of patterns, a grid, and a chamfer of each shell.
#[test]
fn f_patterns() {
    let (doc, raw, p) = base();
    let (doc, q) = press(&doc, row(p, TargetAxis::Z, 2, 0.05));
    let (doc, r) = press(&doc, row(q, TargetAxis::Y, 2, 0.06));
    let (doc, s) = a_shell_of_each(&doc, r);
    fn on(l: &str, k: &[i64]) -> Vec<String> {
        match (l, k) {
            ("Q", [i, 0]) => vec![say("P", &[*i])],
            ("R", [i, j, 0]) => vec![say("Q", &[*i, *j])],
            _ => vec![],
        }
    }
    fn ups(l: &str, k: &[i64]) -> Vec<String> {
        if l == "S" {
            let mut v = vec![say("R", k)];
            if k[2] == 0 {
                v.push(say("Q", &k[..2]));
                if k[1] == 0 {
                    v.push(say("P", &k[..1]));
                }
            }
            v
        } else {
            vec![]
        }
    }
    let feats = vec![
        ("P", p, few(2)),
        ("Q", q, few(3)),
        ("R", r, few(4)),
        ("S", s, few(4)),
    ];
    walk(
        &Scene {
            name: "three deep, a shell",
            doc: held(&doc, vec![whole(p)]),
            feats: feats.clone(),
            ups,
            on,
            vol,
        },
        2,
        false,
    );
    // A chamfer of each shell, and of each box.
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    let ev = landed(doc.clone());
    let read = doc.output(s, 0).unwrap();
    let evl = ev.evaluation().unwrap();
    let edge = pncad::select::all_edges(evl, s)
        .into_iter()
        .find_map(|n| {
            pncad::select::member_entity(evl, read, &n)
                .filter(|(at, _)| at == &[0])
                .map(|(_, n)| n)
        })
        .expect("an edge");
    let (doc, c) = of_each(&doc, s, |each| Node::chamfer(each, len(0.0005), vec![edge]));
    let l = landed(doc.clone());
    println!(
        "chamfer value: {:?}",
        viewer::nodes::own_error(c, l.evaluation().unwrap()).is_some()
    );
    fn ups2(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("P", k)],
            "C" => vec![say("S", k)],
            _ => vec![],
        }
    }
    let feats = vec![("P", p, few(3)), ("S", s, few(3)), ("C", c, few(3))];
    walk(
        &Scene {
            name: "chamfer of shell",
            doc: held(&doc, vec![whole(p)]),
            feats: feats.clone(),
            ups: ups2,
            on: none,
            vol,
        },
        2,
        false,
    );
    walk(
        &Scene {
            name: "chamfer of shell, less one",
            doc: held(&doc, vec![cells(p, &[], &[&[1]])]),
            feats,
            ups: ups2,
            on: none,
            vol,
        },
        2,
        false,
    );
}

/// 7: two copies' features, one after the other; from a group and from nothing.
#[test]
fn g_two_copies() {
    fn on(l: &str, k: &[i64]) -> Vec<String> {
        match (l, k) {
            ("Q", [i, 0]) => vec![say("P", &[*i])],
            _ => vec![],
        }
    }
    fn ups(l: &str, k: &[i64]) -> Vec<String> {
        if matches!(l, "S" | "T0" | "T1") {
            let mut v = vec![say("Q", k)];
            if k[1] == 0 {
                v.push(say("P", &k[..1]));
            }
            v
        } else {
            vec![]
        }
    }
    fn hv(l: &str) -> f64 {
        match l {
            "T0" => 0.6,
            "T1" => 0.4,
            "S" => SHELL,
            _ => 1.0,
        }
    }
    let (doc, raw, p) = base();
    let (doc, q) = press(&doc, row(p, TargetAxis::Z, 2, 0.05));
    let (sh, s) = a_shell_of_each(&doc, q);
    let some = |at: &[u32]| at.iter().map(|&a| Some(a)).collect::<Vec<_>>();
    let mut fs = vec![
        ("P", p, some(&[0, 1])),
        ("Q", q, some(&[1, 3])),
        ("S", s, vec![None, Some(0), Some(1), Some(3)]),
    ];
    walk(
        &Scene {
            name: "a shell of each copy, held",
            doc: held(&sh, vec![whole(p)]),
            feats: fs.clone(),
            ups,
            on,
            vol: hv,
        },
        2,
        false,
    );
    fs[0].2.push(None);
    walk(
        &Scene {
            name: "a shell of each copy, from nothing",
            doc: sh,
            feats: fs,
            ups,
            on,
            vol: hv,
        },
        3,
        false,
    );
    // By the window's own acts alone: a split of each copy.
    let plane = common::cut_across(&landed(doc.clone()), raw, 0.004);
    let (sp, t) = press(
        &doc,
        SessionOp::EachMember(viewer::session::EachMember::Split {
            target: q.into(),
            plane,
        }),
    );
    let fs = vec![
        ("P", p, vec![None, Some(0), Some(1)]),
        ("Q", q, some(&[1, 3])),
        ("T", t, some(&[0, 2, 6])),
    ];
    walk(
        &Scene {
            name: "a split of each copy, held",
            doc: held(&sp, vec![whole(p)]),
            feats: fs.clone(),
            ups,
            on,
            vol: hv,
        },
        2,
        false,
    );
    walk(
        &Scene {
            name: "a split of each copy, from nothing",
            doc: sp,
            feats: fs,
            ups,
            on,
            vol: hv,
        },
        3,
        false,
    );
}

/// 8: a chain from nothing, by the door alone.
#[test]
fn h_from_nothing() {
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    let plane = tool(&doc, raw);
    let (doc, t) = of_each(&doc, s, |target| Node::Split {
        target,
        tool: plane,
    });
    fn ups(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("P", k)],
            "T0" | "T1" => vec![say("S", k)],
            _ => vec![],
        }
    }
    fn nan(l: &str) -> f64 {
        match l {
            "T0" | "T1" => f64::NAN,
            "S" => SHELL,
            _ => 1.0,
        }
    }
    let feats = vec![("P", p, few(2)), ("S", s, few(2)), ("T", t, few(4))];
    walk(
        &Scene {
            name: "a split of each shell, from nothing",
            doc,
            feats,
            ups,
            on: none,
            vol: nan,
        },
        3,
        false,
    );
}

/// 9: the same document for both heads; a lug of its own; a bolt mated on.
#[test]
fn i_same_document() {
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    let plane = tool(&doc, raw);
    let (doc, c) = of_each(&doc, s, |each| Node::shell(each, len(0.0005), Vec::new()));
    fn ups(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("P", k)],
            "C" => vec![say("S", k)],
            _ => vec![],
        }
    }
    let feats = vec![("P", p, few(3)), ("S", s, few(3)), ("C", c, few(3))];
    walk(
        &Scene {
            name: "listed: boxes 1 2 and shell 0",
            doc: held(&doc, vec![cells(p, &[], &[&[0]]), one(s, &[0])]),
            feats: feats.clone(),
            ups,
            on: none,
            vol,
        },
        1,
        true,
    );
    walk(
        &Scene {
            name: "listed: box 2 and shell 0",
            doc: held(&doc, vec![cells(p, &[], &[&[0], &[1]]), one(s, &[0])]),
            feats,
            ups,
            on: none,
            vol,
        },
        1,
        true,
    );

    // A union of each with a body of its own.
    let (doc, raw, p) = base();
    let mut session = landed(doc);
    let lug = common::xy_box_in(&mut session, [0.004, 0.004, 0.02]);
    session.pump();
    let op = common::place_named(session.committed_doc(), lug, "lug");
    let copy = session.perform(op).made.expect("a copy");
    session.pump();
    let home = session.committed_doc().node_space(p).unwrap();
    if session.committed_doc().node_space(copy) != Some(home) {
        common::into_space(&mut session, copy, home);
        session.pump();
    }
    let (doc, u) = union_with(session.committed_doc(), p, |_| {
        BodyRead::plain(Operand::from(copy))
    });
    println!(
        "union fails: {:?}",
        viewer::nodes::own_error(u, landed(doc.clone()).evaluation().unwrap()).is_some()
    );
    fn nan(l: &str) -> f64 {
        if l == "P" { 1.0 } else { f64::NAN }
    }
    fn ups2(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "U" => vec![say("P", k)],
            _ => vec![],
        }
    }
    let feats = vec![("P", p, few(3)), ("U", u, few(3)), ("L", copy, vec![])];
    walk(
        &Scene {
            name: "union of each with a lug",
            doc: held(&doc, vec![whole(p)]),
            feats: feats.clone(),
            ups: ups2,
            on: none,
            vol: nan,
        },
        2,
        true,
    );
    walk(
        &Scene {
            name: "union of each with a lug, both listed",
            doc: held(
                &doc,
                vec![whole(p), Spell::One(BodyRead::plain(Operand::from(copy)))],
            ),
            feats,
            ups: ups2,
            on: none,
            vol: nan,
        },
        1,
        true,
    );

    // A bolt on box 0, with a shell of the bolt and a shell of each box.
    let (doc, raw, p) = base();
    let mut session = landed(doc);
    let bolt = a_bolt_on(&mut session, p, &[0]);
    let start = session.committed_doc().clone();
    let (doc, s) = a_shell_of_each(&start, p);
    let (doc, w) = common::inserted(
        &doc,
        Node::shell(
            BodyRead::plain(Operand::from(bolt)),
            len(0.0005),
            Vec::new(),
        ),
        Tol::witness(),
    );
    let feats = vec![
        ("P", p, few(3)),
        ("B", bolt, vec![None]),
        ("S", s, few(3)),
        ("W", w, vec![None]),
    ];
    fn ups3(l: &str, k: &[i64]) -> Vec<String> {
        match l {
            "S" => vec![say("P", k)],
            "W" => vec!["B[]".into(), "B".into()],
            _ => vec![],
        }
    }
    walk(
        &Scene {
            name: "boxes and a bolt, a shell of each",
            doc: held(
                &doc,
                vec![whole(p), Spell::One(BodyRead::plain(Operand::from(bolt)))],
            ),
            feats,
            ups: ups3,
            on: none,
            vol: nan,
        },
        1,
        true,
    );
}

/// 10: the last step of a path that doubled a box, and the words of a second press in a longer row.
#[test]
fn j_path() {
    let (doc, raw, p) = base();
    let (doc, s) = a_shell_of_each(&doc, p);
    let feats = vec![("P", p, few(3)), ("S", s, few(3))];
    let sc = Scene {
        name: "path",
        doc: held(&doc, vec![cells(p, &[], &[&[1]])]),
        feats,
        ups: p_of,
        on: none,
        vol,
    };
    let mut session = landed(sc.doc.clone());
    println!("start {}", fmt(&sc.shown(session.committed_doc())));
    for (node, body) in [(p, None), (p, Some(1)), (s, Some(1))] {
        let act = session
            .tried_out(|x| x.product_act(node, body))
            .answer
            .unwrap();
        does(&mut session, SessionOp::AddToProduct { node, body });
        println!(
            "{:?} -> {} = {}",
            act.label,
            fmt(&sc.shown(session.committed_doc())),
            boxes(&session, "path")
        );
        for list in session.committed_doc().ids() {
            if matches!(
                session.committed_doc().node(list),
                Some(Node::Assemble { .. })
            ) {
                println!(
                    "   list {list:?}: {}",
                    viewer::lists::entries(session.committed_doc(), list).len()
                );
            }
        }
    }
}
