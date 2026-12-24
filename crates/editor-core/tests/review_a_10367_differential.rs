//! **A random differential over edits** (review A of PR 10367): one list
//! of edits run on two hosts of one part, one whose first edits are the
//! part's, so that it shares its ids, and one that minted something else
//! first. After each edit it compares whether the edit was accepted, what
//! it says is stranded, the saved document up to ids, whether it saves
//! and loads, each node's error, each table's names, the paint found and
//! lost, and whose each level of each name is said to be.
//!
//! A probe, run by hand over a range of seeds:
//!
//! ```sh
//! SEEDS=0..200 STEPS=10 cargo test -p editor-core --test all -- \
//!     --ignored --nocapture review_a_10367_differential
//! ```
//!
//! It fails if any seed differs, and prints each such seed with its edits.
//! `SECS` stops it after that many seconds (600 unless given), saying how
//! many seeds it ran. `WORDS=1` prints where the two refuse, or a node
//! fails, for one reason in different words, which is no failure.
//! `KINDS=1,3` keeps to those bodies ([`build`]) and `OPS=Fillet,Splice`
//! to those edits ([`Op`]). A panic in the kernel is reported as a seed
//! that differs.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, dead_code)]

test_utils::gated_to![
    "crates/editor-core/src/doc.rs",
    "crates/editor-core/src/edit.rs",
    "crates/editor-core/src/refactor.rs",
    "crates/editor-core/src/persist/",
    "crates/editor-core/tests/fixture/",
];

use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, ang, insert, len, on_frame, place, square};
use editor_core::appearance::{Attr, AttrKind, Rgba8};
use editor_core::*;
use geom_core::Tol;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
type E = DocEdit<ProfileProgram>;

/// Whether `at` is an instance, or reads one.
fn reads_a_part(doc: &ProfileDoc, at: RecipeNodeId) -> bool {
    let part = |id| matches!(doc.node(id), Some(Node::InstantiatePart { .. }));
    part(at) || doc.upstream(at).into_iter().any(|id| reads_a_part(doc, id))
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 11
    }
    fn n(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn ap(doc: &ProfileDoc, e: E) -> Result<(ProfileDoc, Vec<Maintenance>), String> {
    doc.apply(&e, Tol::witness())
        .map(|a| (a.doc, a.maintenance))
        .map_err(|e| err(&e, &e))
}
fn err(d: &dyn std::fmt::Debug, s: &dyn std::fmt::Display) -> String {
    let v: String = format!("{d:?}")
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect();
    format!("{v} // {}", strip(&s.to_string()))
}
/// tags out
fn strip(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('(') {
        let (a, b) = rest.split_at(i);
        if let Some(j) = b.find(')') {
            let t = &b[1..j];
            if t.len() >= 3 && t.chars().all(|c| c.is_ascii_hexdigit()) {
                out.push_str(a.trim_end());
                out.push_str("#");
                rest = &b[j + 1..];
                continue;
            }
        }
        out.push_str(a);
        out.push('(');
        rest = &b[1..];
    }
    out.push_str(rest);
    // bare hex tags
    out.split(' ')
        .map(|w| {
            let c: String = w.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            let c = c.trim_end_matches('s').to_string();
            if c.len() >= 4
                && c.chars().all(|c| c.is_ascii_hexdigit())
                && c.chars().any(|c| c.is_ascii_digit())
            {
                "#".to_string()
            } else {
                w.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// a body document: first edits, by kind. Leaves it placed.
fn start(id: &str, apart: bool) -> ProfileDoc {
    let doc = ProfileDoc::empty(DocumentId::derive(id), Tol::witness());
    if !apart {
        return doc;
    }
    let name = VarName::from_static("apart");
    let doc = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: VarDecl::defined(ang(0.7)),
        },
    )
    .0;
    let doc = fixture::step(doc, DocEdit::DeleteVar { var: name.into() }).0;
    let (doc, at) = insert(doc, Node::Space);
    fixture::step(doc, DocEdit::DeleteNode { id: at }).0
}
fn sq(doc: ProfileDoc, cx: f64, h: f64, d: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = on_frame(
        doc,
        [0.; 3],
        [1., 0., 0.],
        [0., 1., 0.],
        vec![square(cx, 0.0, h)],
    );
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(d),
        },
    )
}
fn build(doc: ProfileDoc, kind: usize, store: &mut PartStore) -> ProfileDoc {
    let (doc, body) = sq(doc, 0.0, 0.5, 1.0);
    match kind {
        0 => place(doc, body).0,
        1 => {
            let o = EvalOptions::default();
            let ev = fixture::run(&doc, &o);
            let e = entries(&ev, &doc, body, 0, EntityKind::Edge)
                .into_iter()
                .find(|n| matches!(n.path[0], RoleSeg::LateralEdge(_)))
                .unwrap();
            let (doc, f) = insert(
                doc,
                Node::Fillet {
                    radius: len(0.1),
                    selection: Operand::select(Operand::output(body, 0), vec![e]),
                },
            );
            place(doc, f).0
        }
        2 => {
            let tool = fixture::plane_on(&doc, body, [0., 0., 0.5], [0., 0., 1.]);
            let (doc, s) = insert(
                doc,
                Node::Split {
                    target: Operand::Node(body).into(),
                    tool,
                },
            );
            let v = doc.output(s, 0).unwrap();
            fixture::assemble_world_copies(
                insert(doc, fixture::stood(BodyRead::plain(Operand::Var(v)))).0,
            )
        }
        3 => {
            let (doc, b) = sq(doc, 0.6, 0.3, 0.7);
            let (doc, b) = fixture::stood_in(doc, b, body);
            let (doc, u) = insert(
                doc,
                Node::Union {
                    members: Bodies::spelled(vec![body.into(), b.into()]),
                },
            );
            place(doc, u).0
        }
        4 => {
            let pin = build(start("inner-pin", false), 0, store);
            let r = store.insert(pin, Tol::witness());
            let doc = place(doc, body).0;
            let (doc, _) = insert(doc, fixture::mated_instance(r));
            fixture::assemble_world_copies(doc)
        }
        _ => {
            let plane = fixture::plane_on(&doc, body, [-0.5, 0., 0.], [-1., 0., 0.]);
            let (doc, m) = insert(
                doc,
                Node::Mirror {
                    body: Operand::output(body, 0).into(),
                    plane,
                },
            );
            place(doc, m).0
        }
    }
}

fn entries(
    ev: &Evaluation<f64>,
    doc: &ProfileDoc,
    at: RecipeNodeId,
    port: usize,
    kind: EntityKind,
) -> Vec<StableName> {
    let outs = doc.outputs(at);
    if outs.is_empty() {
        return vec![];
    }
    let Some(t) = ev.table(outs[port % outs.len()]) else {
        return vec![];
    };
    let mut v: Vec<(String, StableName)> = t
        .iter()
        .filter(|(n, _)| n.kind == kind)
        .filter_map(|(n, e)| match e {
            names::Entry::Unique(r) => Some((format!("{r:?}"), n.clone())),
            _ => None,
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v.into_iter().map(|x| x.1).collect()
}

#[derive(Debug, Clone)]
enum Op {
    Fillet(usize, usize, usize),
    Fillet2(usize, usize, usize),
    Paint(usize, usize, usize, bool),
    Unpaint(usize),
    Union(usize, usize),
    Subtract(usize, usize),
    Assemble(usize, usize),
    Cut(usize, usize),
    Mirror(usize),
    Place(usize, usize),
    Row(usize),
    Declare(usize, usize),
    PlaceVar(usize),
    Define(usize, usize, usize),
    CutVar(usize),
    FilletVar(usize, usize),
    Delete(usize),
    Splice(usize),
    Program(usize, usize),
    Rebind(usize, usize, bool),
    TakeOver(usize, usize),
    Repoint(usize, usize),
    Inline(usize),
    Split(usize, bool),
    Flatten(usize),
    Instance,
    SaveLoad,
    Undo,
    Redo,
}
fn draw(r: &mut Rng) -> Op {
    let (a, b, c) = (r.n(1000), r.n(1000), r.n(1000));
    match r.n(46) {
        0..=3 => Op::Fillet(a, b, c),
        4 => Op::Fillet2(a, b, c),
        5..=7 => Op::Paint(a, b, c, r.n(2) == 0),
        8 => Op::Unpaint(a),
        9 => Op::Union(a, b),
        10 => Op::Subtract(a, b),
        11 => Op::Assemble(a, b),
        12..=13 => Op::Cut(a, b),
        14 => Op::Mirror(a),
        15 => Op::Place(a, b),
        16 => Op::Row(a),
        17..=18 => Op::Declare(a, b),
        19 => Op::PlaceVar(a),
        20..=21 => Op::Define(a, b, c),
        22 => Op::CutVar(a),
        23 => Op::FilletVar(a, b),
        24..=26 => Op::Delete(a),
        27..=30 => Op::Splice(a),
        31..=32 => Op::Program(a, b),
        33..=34 => Op::Rebind(a, b, r.n(2) == 0),
        35..=36 => Op::TakeOver(a, b),
        37 => Op::Repoint(a, b),
        38..=39 => Op::Inline(a),
        40..=41 => Op::Split(a, r.n(2) == 0),
        42 => Op::Flatten(a),
        43 => Op::SaveLoad,
        44 => Op::Undo,
        _ => {
            if r.n(2) == 0 {
                Op::Redo
            } else {
                Op::Instance
            }
        }
    }
}

struct W {
    doc: ProfileDoc,
    store: PartStore,
    part: DocRef,
    past: Vec<ProfileDoc>,
    future: Vec<ProfileDoc>,
    ev: Evaluation<f64>,
    cuts: usize,
    note: String,
}
type Out = Result<(ProfileDoc, Vec<Maintenance>), String>;
fn pick<T: Clone>(v: &[T], i: usize) -> Result<T, String> {
    if v.is_empty() {
        Err("nothing".into())
    } else {
        Ok(v[i % v.len()].clone())
    }
}
impl W {
    fn opts(&self) -> EvalOptions {
        with_resolver(self.store.clone())
    }
    fn new(host: usize, part: usize, apart: bool, two: bool) -> W {
        let mut store = PartStore::new();
        let p = build(start("part", false), part, &mut store);
        let r = store.insert(p, Tol::witness());
        let doc = build(start("host", apart), host, &mut store);
        let (doc, _) = insert(doc, fixture::mated_instance(r.clone()));
        let doc = if two {
            insert(doc, fixture::mated_instance(r.clone())).0
        } else {
            doc
        };
        let doc = fixture::assemble_world_copies(doc);
        let ev = fixture::run(&doc, &with_resolver(store.clone()));
        W {
            doc,
            store,
            part: r,
            past: vec![],
            future: vec![],
            ev,
            cuts: 0,
            note: String::new(),
        }
    }
    fn bodies(&self) -> Vec<RecipeNodeId> {
        self.doc
            .ids()
            .into_iter()
            .filter(|&i| {
                !self.doc.outputs(i).is_empty()
                    && self
                        .doc
                        .outputs(i)
                        .iter()
                        .any(|v| self.ev.table(*v).is_some_and(|t| !t.is_empty()))
            })
            .collect()
    }
    fn named(&self) -> Vec<VarId> {
        self.doc
            .var_ids()
            .iter()
            .copied()
            .filter(|&v| {
                self.doc
                    .var_name(v)
                    .is_some_and(|n| n.as_str().starts_with("src"))
            })
            .collect()
    }
    fn var_at(&self, n: RecipeNodeId, port: usize) -> VarId {
        let o = self.doc.outputs(n);
        o[port % o.len()]
    }
    fn go(&mut self, op: &Op) -> Out {
        self.note.clear();
        let doc = self.doc.clone();
        let b = self.bodies();
        let mut m = vec![];
        let tol = Tol::witness();
        let ins = |doc: &ProfileDoc, node: AuthoredNode| {
            ap(
                doc,
                DocEdit::InsertNode {
                    node: Box::new(node),
                    fresh: vec![],
                },
            )
        };
        let single =
            |n: RecipeNodeId| -> Result<Operand, String> { Ok(Operand::Var(self.var_at(n, 0))) };
        // `b` stood in `a`'s space
        let beside = |doc: &ProfileDoc,
                      a: RecipeNodeId,
                      x: RecipeNodeId|
         -> Result<(ProfileDoc, Operand), String> {
            let t = doc.node_space(a).ok_or("no space")?;
            if doc.node_space(x) == Some(t) && a != x {
                return Ok((doc.clone(), single(x)?));
            }
            let (d, _) = ins(
                doc,
                Node::place(
                    BodyRead::plain(single(x)?),
                    Operand::Var(t),
                    stand().bundle(),
                ),
            )?;
            let id = fixture::newest(&d);
            let v = d.output(id, 0).unwrap();
            Ok((d, Operand::Var(v)))
        };
        let d = match op {
            Op::Fillet(n, e, p) | Op::Fillet2(n, e, p) => {
                let n = pick(&b, *n)?;
                let es = entries(&self.ev, &doc, n, *p, EntityKind::Edge);
                let mut names = vec![pick(&es, *e)?];
                if matches!(op, Op::Fillet2(..)) {
                    let o = pick(&es, e * 7 + 3)?;
                    if o != names[0] {
                        names.push(o)
                    }
                }
                names.sort();
                let v = self.var_at(n, *p);
                ins(
                    &doc,
                    Node::Fillet {
                        radius: len(0.05),
                        selection: Operand::select(Operand::Var(v), names),
                    },
                )?
            }
            Op::Paint(n, e, p, _) => {
                let n = pick(&b, *n)?;
                let es = entries(&self.ev, &doc, n, *p, EntityKind::Face);
                ap(
                    &doc,
                    DocEdit::SetAppearance {
                        body: self.var_at(n, *p),
                        name: pick(&es, *e)?,
                        attr: Attr::Color(Rgba8::opaque((*e % 200) as u8, 1, 2)),
                    },
                )?
            }
            Op::Unpaint(i) => {
                let ks: Vec<_> = self.painted();
                let k = pick(&ks, *i)?;
                ap(
                    &doc,
                    DocEdit::ClearAppearance {
                        body: k.0,
                        name: k.1,
                        kind: AttrKind::Color,
                    },
                )?
            }
            Op::Union(x, y) | Op::Subtract(x, y) | Op::Assemble(x, y) => {
                let (x, y) = (pick(&b, *x)?, pick(&b, *y)?);
                let (d, o) = beside(&doc, x, y)?;
                let xo = single(x)?;
                ins(
                    &d,
                    match op {
                        Op::Union(..) => Node::Union {
                            members: Bodies::spelled(vec![xo.into(), o.into()]),
                        },
                        Op::Assemble(..) => Node::Assemble {
                            members: Bodies::spelled(vec![xo.into(), o.into()]),
                        },
                        _ => Node::Subtract {
                            from: xo.into(),
                            tool: Bodies::spelled(vec![o.into()]),
                        },
                    },
                )?
            }
            Op::Cut(n, k) => {
                let n = pick(&b, *n)?;
                let v = self.var_at(n, *k);
                let tool = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    fixture::plane_on(&doc, Operand::Var(v), [0., 0., 0.31], [0., 0., 1.])
                }))
                .map_err(|_| "tool")?;
                ins(
                    &doc,
                    Node::Split {
                        target: Operand::Var(v).into(),
                        tool,
                    },
                )?
            }
            Op::Mirror(n) => {
                let n = pick(&b, *n)?;
                let v = self.var_at(n, 0);
                let plane = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    fixture::plane_on(&doc, Operand::Var(v), [2., 0., 0.], [1., 0., 0.])
                }))
                .map_err(|_| "tool")?;
                ins(
                    &doc,
                    Node::Mirror {
                        body: Operand::Var(v).into(),
                        plane,
                    },
                )?
            }
            Op::Place(n, k) => {
                let n = pick(&b, *n)?;
                ins(
                    &doc,
                    fixture::stood(BodyRead::plain(Operand::Var(self.var_at(n, *k)))),
                )?
            }
            Op::Row(n) => {
                let n = pick(&b, *n)?;
                let d = doc.clone();
                let (d, _, _) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    fixture::linear(d, n, [1., 0., 0.], 3.0, 2)
                }))
                .map_err(|_| "row")?;
                (d, vec![])
            }
            Op::Declare(n, k) => {
                let n = pick(&b, *n)?;
                let name =
                    VarName::new(format!("src{}", self.named().len())).map_err(|_| "name")?;
                ap(
                    &doc,
                    DocEdit::DeclareVar {
                        name,
                        def: VarDecl::source(Operand::Var(self.var_at(n, *k))),
                    },
                )?
            }
            Op::PlaceVar(i) => {
                let v = pick(&self.named(), *i)?;
                ins(&doc, fixture::stood(BodyRead::plain(Operand::Var(v))))?
            }
            Op::CutVar(i) => {
                let v = pick(&self.named(), *i)?;
                let tool = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    fixture::plane_on(&doc, Operand::Var(v), [0., 0., 0.31], [0., 0., 1.])
                }))
                .map_err(|_| "tool")?;
                ins(
                    &doc,
                    Node::Split {
                        target: Operand::Var(v).into(),
                        tool,
                    },
                )?
            }
            Op::FilletVar(i, e) => {
                let v = pick(&self.named(), *i)?;
                let at = doc.operation_of(v).ok_or("gone")?;
                let es = entries(&self.ev, &doc, at, 0, EntityKind::Edge);
                ins(
                    &doc,
                    Node::Fillet {
                        radius: len(0.05),
                        selection: Operand::select(Operand::Var(v), vec![pick(&es, *e)?]),
                    },
                )?
            }
            Op::Define(i, n, k) => {
                let v = pick(&self.named(), *i)?;
                let n = pick(&b, *n)?;
                ap(
                    &doc,
                    DocEdit::DefineVar {
                        var: v.into(),
                        def: VarDecl::source(Operand::Var(self.var_at(n, *k))),
                        fresh: vec![],
                    },
                )?
            }
            Op::Delete(n) => {
                let n = pick(&doc.ids(), *n)?;
                let mut d = doc.clone();
                for id in cascade_delete_order(&doc, n) {
                    let (x, mm) = ap(&d, DocEdit::DeleteNode { id })?;
                    d = x;
                    m.extend(mm);
                }
                (d, m)
            }
            Op::Splice(n) => {
                let n = pick(&doc.ids(), *n)?;
                let plan = continuation::splice(&doc, n)
                    .map_err(|e| {
                        format!("{e:?}")
                            .chars()
                            .take_while(|c| c.is_alphanumeric())
                            .collect::<String>()
                    })?
                    .ok_or("none")?;
                let mut run = Recording::start(&doc, tol);
                plan.apply(&mut run).map_err(|e| err(&e, &e))?;
                let r = run.finish().map_err(|e| err(&e, &e))?;
                (r.doc, r.maintenance)
            }
            Op::Program(n, k) => {
                let ps: Vec<_> = doc
                    .ids()
                    .into_iter()
                    .filter(|&i| matches!(doc.node(i), Some(Node::Profile(_))))
                    .collect();
                let n = pick(&ps, *n)?;
                let Some(Node::Profile(p)) = doc.node(n) else {
                    unreachable!()
                };
                let ids = p.ids.clone();
                let had = ids[0].clone();
                let s = [
                    square(0., 0., 0.4),
                    square(0., 0., 0.4),
                    vec![(-0.4, -0.4), (0.4, -0.4), (0., 0.4)],
                    vec![
                        (-0.4, -0.4),
                        (0., -0.5),
                        (0.4, -0.4),
                        (0.4, 0.4),
                        (-0.4, 0.4),
                    ],
                ][k % 4]
                    .clone();
                let loops = fixture::desc(vec![s]).loops;
                let want = loops[0].authored_steps();
                let mut keep: Vec<Option<StepId>> = had.iter().copied().map(Some).collect();
                if k % 4 == 1 {
                    keep = vec![None; want];
                }
                if keep.len() > want {
                    keep.remove(1 + (k / 4) % (keep.len() - 2));
                }
                while keep.len() < want {
                    keep.insert(2.min(keep.len()), None);
                }
                keep.truncate(want);
                ap(
                    &doc,
                    DocEdit::SetProgram {
                        node: n,
                        loops,
                        ids: vec![keep],
                        fresh: vec![],
                    },
                )?
            }
            Op::Rebind(i, k, sited) => {
                // every selection's and key's name, to another name of the body it is read in
                let mut cs: Vec<(VarId, StableName)> = doc
                    .var_ids()
                    .iter()
                    .filter_map(|&v| match doc.var(v)?.def() {
                        VarDef::Select(s) => Some((s.body.read, s.names[0].clone())),
                        _ => None,
                    })
                    .collect();
                cs.extend(self.painted());
                let (body, from) = pick(&cs, *i)?;
                let at = doc.operation_of(body).ok_or("gone")?;
                let port = doc.outputs(at).iter().position(|v| *v == body).unwrap_or(0);
                let to = pick(&entries(&self.ev, &doc, at, port, from.kind), *k)?;
                ap(
                    &doc,
                    DocEdit::Rebind {
                        body: sited.then_some(body),
                        from,
                        to,
                    },
                )?
            }
            Op::TakeOver(i, n) => {
                let srcs: Vec<VarId> = doc
                    .var_ids()
                    .iter()
                    .copied()
                    .filter(|&v| doc.source(v).is_some())
                    .collect();
                let v = pick(&srcs, *i)?;
                let n = pick(&b, *n)?;
                let mut run = Recording::start(&doc, tol);
                run.take_over(
                    &[v],
                    &Operand::Var(self.var_at(n, 0)),
                    &[],
                    (&self.opts(), &CancelToken::new()),
                    None,
                    &|_| true,
                )
                .map_err(|e| err(&e, &e))?;
                let r = run.finish().map_err(|e| err(&e, &e))?;
                (r.doc, r.maintenance)
            }
            Op::Repoint(i, n) => {
                let seats: Vec<(RecipeNodeId, SlotId)> = doc
                    .ids()
                    .into_iter()
                    .flat_map(|id| {
                        doc.operand_reads(id)
                            .into_iter()
                            .map(move |r| (id, SlotId::Operand(r.seat)))
                    })
                    .collect();
                let (node, slot) = pick(&seats, *i)?;
                let n = pick(&b, *n)?;
                ap(
                    &doc,
                    DocEdit::SetParam {
                        node,
                        slot,
                        value: SlotValue::Read(Operand::Var(self.var_at(n, 0))),
                        fresh: vec![],
                    },
                )?
            }
            Op::Instance => ins(&doc, fixture::mated_instance(self.part.clone()))?,
            Op::Inline(n) => {
                let is: Vec<_> = doc
                    .ids()
                    .into_iter()
                    .filter(|&i| matches!(doc.node(i), Some(Node::InstantiatePart { .. })))
                    .collect();
                let res = Arc::new(self.store.clone()) as Arc<dyn PartResolver>;
                let r = inline(&doc, pick(&is, *n)?, &res, tol).map_err(|e| err(&e, &e))?;
                (r.doc, r.maintenance)
            }
            Op::Split(n, down) => {
                let n = pick(&doc.ids(), *n)?;
                let mut cut = BTreeSet::from([n]);
                if *down {
                    let mut f = vec![n];
                    while let Some(x) = f.pop() {
                        for r in doc.operand_reads(x) {
                            for y in r.reaches {
                                if y != RecipeNodeId::WORLD && cut.insert(y) {
                                    f.push(y)
                                }
                            }
                        }
                    }
                }
                let res = Arc::new(self.store.clone()) as Arc<dyn PartResolver>;
                self.cuts += 1;
                let r = fixture::split_world(
                    &doc,
                    &cut,
                    DocumentId::derive(&format!("cut-{}", self.cuts)),
                    tol,
                    Some(&res),
                )
                .map_err(|e| err(&e, &e))?;
                self.note = persist::save(&r.part, tol).unwrap_or_else(|e| strip(&e.to_string()));
                self.store.insert(r.part, tol);
                let mut mm = r.remainder_maintenance;
                mm.extend(r.part_maintenance);
                (r.remainder, mm)
            }
            Op::Flatten(n) => {
                let is: Vec<_> = doc
                    .ids()
                    .into_iter()
                    .filter(|&i| matches!(doc.node(i), Some(Node::Place { .. })))
                    .collect();
                let r = flatten(&doc, pick(&is, *n)?, tol).map_err(|e| err(&e, &e))?;
                (r.doc, r.maintenance)
            }
            Op::SaveLoad => {
                let t = persist::save(&doc, tol)
                    .map_err(|e| format!("SAVE {}", strip(&e.to_string())))?;
                (
                    persist::load(&t, tol)
                        .map_err(|e| format!("LOAD {}", strip(&e.to_string())))?,
                    vec![],
                )
            }
            Op::Undo => {
                let p = self.past.pop().ok_or("none")?;
                self.future.push(doc);
                self.doc = p;
                self.ev = fixture::run(&self.doc, &self.opts());
                return Ok((self.doc.clone(), vec![]));
            }
            Op::Redo => {
                let p = self.future.pop().ok_or("none")?;
                self.past.push(doc);
                self.doc = p;
                self.ev = fixture::run(&self.doc, &self.opts());
                return Ok((self.doc.clone(), vec![]));
            }
        };
        self.past.push(doc);
        self.future.clear();
        self.doc = d.0.clone();
        self.ev = fixture::run(&self.doc, &self.opts());
        Ok((d.0, fixture::without_anonymous(&d.1)))
    }
    /// keys, by body then by the entity order of the host's log: sorted by attr since names order by id
    fn painted(&self) -> Vec<(VarId, StableName)> {
        let mut v: Vec<_> = self
            .doc
            .appearance()
            .iter()
            .map(|(k, r)| {
                (
                    k.at,
                    format!("{:?}", r.attrs),
                    shape(&k.name),
                    k.name.clone(),
                )
            })
            .collect();
        v.sort_by(|a, b| (a.0, &a.1, &a.2).cmp(&(b.0, &b.1, &b.2)));
        v.into_iter().map(|x| (x.0, x.3)).collect()
    }
}
fn shape(n: &StableName) -> String {
    // ids out
    let mut s = String::new();
    ids_out(&serde_json::to_string(n).unwrap(), &mut s);
    s
}
fn is_id(b: &[u8], i: usize) -> Option<usize> {
    // digits ':' 16hex
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    if j == i || j >= b.len() || b[j] != b':' {
        return None;
    }
    let k = j + 1;
    if k + 16 > b.len() || !b[k..k + 16].iter().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if k + 16 < b.len() && b[k + 16].is_ascii_hexdigit() {
        return None;
    }
    Some(k + 16)
}
fn ids_out(s: &str, out: &mut String) {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if let Some(j) = is_id(b, i) {
            out.push('@');
            i = j;
        } else {
            out.push(b[i] as char);
            i += 1;
        }
    }
}

fn nomint(t: &str) -> String {
    let mut out = String::new();
    let mut skip: Option<usize> = None;
    for l in t.lines() {
        let ind = l.len() - l.trim_start().len();
        if let Some(k) = skip {
            if ind > k {
                continue;
            }
            skip = None;
            continue;
        }
        if l.trim_start().starts_with("\"mint\": {") {
            skip = Some(ind);
            continue;
        }
        if l.contains("\"pin\"") {
            continue;
        }
        ids_out(l, &mut out);
        out.push('\n');
    }
    out
}
fn js(d: &ProfileDoc) -> Value {
    let t = persist::save(d, Tol::witness()).unwrap();
    serde_json::from_str(t.split_once('\n').unwrap().1).unwrap()
}
/// host ids of the one to those of the other, by mint order
struct Map {
    m: BTreeMap<String, String>,
    other: BTreeSet<String>,
    free: std::cell::RefCell<BTreeMap<String, String>>,
}
fn log(doc: &ProfileDoc) -> Vec<String> {
    let v: Value = js(doc);
    fn find(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(o) => {
                if let Some(l) = o.get("log") {
                    if l.is_array() {
                        return Some(l);
                    }
                }
                o.values().find_map(find)
            }
            _ => None,
        }
    }
    find(&v)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            e.as_object()
                .unwrap()
                .values()
                .next()
                .unwrap()
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect()
}
impl Map {
    fn new(a: &ProfileDoc, b: &ProfileDoc) -> Map {
        let (la, lb) = (log(a), log(b));
        let off = lb.len() - la.len();
        assert!(off >= 3 && off <= 6, "logs {} {}", la.len(), lb.len());
        Map {
            m: la.into_iter().zip(lb.iter().skip(off).cloned()).collect(),
            other: lb.into_iter().collect(),
            free: Default::default(),
        }
    }
    fn s(&self, a: &str, b: &str) -> bool {
        let (x, y) = (a.as_bytes(), b.as_bytes());
        let (mut i, mut j) = (0, 0);
        while i < x.len() && j < y.len() {
            match (is_id(x, i), is_id(y, j)) {
                (Some(p), Some(q)) => {
                    let (u, v) = (&a[i..p], &b[j..q]);
                    let ok = self.m.get(u).is_some_and(|w| w == v)
                        || (!self.other.contains(v)
                            && (u == v
                                || (!self.m.contains_key(u)
                                    && self
                                        .free
                                        .borrow_mut()
                                        .entry(u.into())
                                        .or_insert(v.into())
                                        == v)));
                    if !ok {
                        return false;
                    }
                    i = p;
                    j = q;
                }
                (None, None) => {
                    if x[i] != y[j] {
                        return false;
                    }
                    i += 1;
                    j += 1;
                }
                _ => return false,
            }
        }
        i == x.len() && j == y.len()
    }
    fn v(&self, a: &Value, b: &Value, path: &str, out: &mut Vec<String>) {
        match (a, b) {
            (Value::Object(x), Value::Object(y)) => {
                if x.len() != y.len() {
                    out.push(format!("{path}: {} keys / {}", x.len(), y.len()));
                    return;
                }
                for (k, v) in x {
                    if path.is_empty() && k == "id" || k == "mint" {
                        continue;
                    }
                    let k2 = self.m.get(k).cloned().unwrap_or(k.clone());
                    match y.get(&k2) {
                        Some(w) => self.v(v, w, &format!("{path}/{k}"), out),
                        None => out.push(format!("{path}: no {k}")),
                    }
                }
            }
            (Value::Array(x), Value::Array(y)) => {
                if x.len() != y.len() {
                    out.push(format!("{path}: len {} / {}", x.len(), y.len()));
                    return;
                }
                let mut o = vec![];
                for (i, (v, w)) in x.iter().zip(y).enumerate() {
                    self.v(v, w, &format!("{path}/{i}"), &mut o);
                }
                if !o.is_empty() {
                    // as a set
                    let mut left: Vec<&Value> = y.iter().collect();
                    for v in x {
                        let mut hit = None;
                        for (i, w) in left.iter().enumerate() {
                            let mut z = vec![];
                            self.v(v, w, "", &mut z);
                            if z.is_empty() {
                                hit = Some(i);
                                break;
                            }
                        }
                        if let Some(i) = hit {
                            left.remove(i);
                        } else {
                            out.extend(o);
                            return;
                        }
                    }
                }
            }
            (Value::String(x), Value::String(y)) => {
                if !self.s(x, y) && !path.ends_with("/pin") {
                    out.push(format!("{path}: {x} / {y}"))
                }
            }
            _ => {
                if a != b && !path.ends_with("pin") {
                    out.push(format!("{path}: {a} / {b}"))
                }
            }
        }
    }
    fn name(&self, a: &StableName, b: &StableName) -> bool {
        let mut o = vec![];
        self.v(
            &serde_json::to_value(a).unwrap(),
            &serde_json::to_value(b).unwrap(),
            "n",
            &mut o,
        );
        o.is_empty()
    }
}

fn mk(m: &Maintenance) -> (String, Option<String>, Option<StableName>) {
    let v: String = format!("{m:?}")
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect();
    match m {
        Maintenance::Strand { node, name, took } => (
            format!("{v} {took:?}"),
            Some(node.id().0.to_string()),
            Some(name.name().clone()),
        ),
        Maintenance::StrandedSelection {
            var,
            name,
            took,
            readers,
        } => (
            format!("{v} {took:?} {}", readers.len()),
            Some(var.id().0.to_string()),
            Some(name.name().clone()),
        ),
        Maintenance::StrandedAppearance { body, name, took } => (
            format!("{v} {took:?}"),
            Some(body.id().0.to_string()),
            Some(name.name().clone()),
        ),
        other => (format!("{v} {}", strip(&other.to_string())), None, None),
    }
}
fn msay(m: &Maintenance) -> String {
    strip(&m.to_string())
}

/// each level: is it a part's, as the doors ask, against the other host's ids
fn levels(
    a: &ProfileDoc,
    b: &ProfileDoc,
    site: Option<RecipeNodeId>,
    x: &Value,
    y: &Value,
    seen: &mut BTreeSet<String>,
    bad: &mut Vec<String>,
) {
    let id = |v: &Value| -> RecipeNodeId { serde_json::from_value(v["node"].clone()).unwrap() };
    let (n, m) = (id(x), id(y));
    let site = site.unwrap();
    let said = match a.spelled_at(site, n) {
        Some(names::Spelled::Part(_)) => true,
        Some(names::Spelled::Here) => false,
        None => !a.has_minted(n),
    };
    let truth = !b.has_minted(m);
    if said != truth {
        let k = format!(
            "LEVEL at {} says part={said}, is {truth}: {:?} {}",
            kindof(a, site),
            a.spelled_at(site, n),
            x.to_string().chars().take(400).collect::<String>()
        );
        if seen.insert(kindof(a, site)) {
            bad.push(k);
        }
    }
    if truth {
        return;
    }
    fn under(
        a: &ProfileDoc,
        b: &ProfileDoc,
        at: RecipeNodeId,
        read: Option<VarId>,
        x: &Value,
        y: &Value,
        seen: &mut BTreeSet<String>,
        bad: &mut Vec<String>,
    ) {
        match (x, y) {
            (Value::Object(p), Value::Object(q)) => {
                if p.contains_key("node") && p.contains_key("path") {
                    let s = read.and_then(|r| a.read_operation(r)).unwrap_or(at);
                    return levels(a, b, Some(s), x, y, seen, bad);
                }
                for (k, v) in p {
                    if k == "From" {
                        let r: VarId = serde_json::from_value(v["read"].clone()).unwrap();
                        under(a, b, at, Some(r), &v["of"], &q[k]["of"], seen, bad);
                    } else if let Some(w) = q.get(k) {
                        under(a, b, at, None, v, w, seen, bad);
                    }
                }
            }
            (Value::Array(p), Value::Array(q)) => {
                for (v, w) in p.iter().zip(q) {
                    under(a, b, at, None, v, w, seen, bad)
                }
            }
            _ => {}
        }
    }
    under(a, b, n, None, &x["path"], &y["path"], seen, bad);
}
fn compare(a: &W, b: &W, oa: &Out, ob: &Out, words: &mut BTreeMap<String, usize>) -> Vec<String> {
    let mut out = vec![];
    if oa.is_ok() && ob.is_ok() {
        let f = |d: &ProfileDoc| {
            persist::save(d, Tol::witness())
                .map(|_| ())
                .map_err(|e| strip(&e.to_string()))
        };
        match (f(&a.doc), f(&b.doc)) {
            (Ok(()), Ok(())) => {}
            (Err(x), Err(y)) => {
                *words
                    .entry(format!("BOTH REFUSE SAVE S {x}\n       A {y}"))
                    .or_default() += 1;
                return vec![format!("BOTH REFUSE SAVE {x}")];
            }
            (x, y) => return vec![format!("SAVE S {x:?}\n    A {y:?}")],
        }
    }
    match (oa, ob) {
        (Err(x), Err(y)) => {
            if x != y {
                if x.split(" // ").next() == y.split(" // ").next() {
                    *words
                        .entry(format!("ERR  S {x}\n       A {y}"))
                        .or_default() += 1;
                } else if matches!(x.split(" // ").next(), Some("RebindNoReferences")) {
                    *words
                        .entry(format!("REBIND  S {x}\n       A {y}"))
                        .or_default() += 1;
                } else {
                    out.push(format!("refused differently:\n   S {x}\n   A {y}"))
                }
            }
        }
        (Ok(_), Err(y)) => {
            out.push(format!("only apart refuses: {y}"));
            return out;
        }
        (Err(x), Ok(_)) => {
            out.push(format!("only shared refuses: {x}"));
            return out;
        }
        (Ok((_, x)), Ok((_, y))) => {
            let map = Map::new(&a.doc, &b.doc);
            if x.len() != y.len() {
                out.push(format!(
                    "maintenance {} / {}\n  S {:?}\n  A {:?}",
                    x.len(),
                    y.len(),
                    x.iter().map(msay).collect::<Vec<_>>(),
                    y.iter().map(msay).collect::<Vec<_>>()
                ));
            } else {
                let mut left: Vec<_> = y.iter().map(|m| (mk(m), msay(m))).collect();
                for m in x {
                    let (k, at, n) = mk(m);
                    let hit = left.iter().position(|((k2, at2, n2), _)| {
                        k == *k2
                            && match (&at, at2) {
                                (Some(p), Some(q)) => map.s(p, q),
                                (None, None) => true,
                                _ => false,
                            }
                            && match (&n, n2) {
                                (Some(p), Some(q)) => map.name(p, q),
                                (None, None) => true,
                                _ => false,
                            }
                    });
                    match hit {
                        Some(i) => {
                            let (_, s) = left.remove(i);
                            if s != msay(m) {
                                *words
                                    .entry(format!("MAIN S {}\n       A {s}", msay(m)))
                                    .or_default() += 1;
                            }
                        }
                        None => out.push(format!(
                            "maintenance S {k} {} \n not in A {:?}",
                            msay(m),
                            left.iter().map(|l| (&l.0.0, &l.1)).collect::<Vec<_>>()
                        )),
                    }
                }
            }
            if nomint(&a.note) != nomint(&b.note) {
                let d: Vec<_> = a
                    .note
                    .lines()
                    .zip(b.note.lines())
                    .filter(|(x, y)| x != y)
                    .take(4)
                    .map(|(x, y)| format!("     {x}\n     {y}"))
                    .collect();
                out.push(format!(
                    "split parts differ: {} {} lines\n{}",
                    a.note.lines().count(),
                    b.note.lines().count(),
                    d.join("\n")
                ));
            }
        }
    }
    if oa.is_err() {
        return out;
    }
    let map = Map::new(&a.doc, &b.doc);
    let v = js;
    let mut o = vec![];
    map.v(&v(&a.doc), &v(&b.doc), "", &mut o);
    out.extend(
        o.into_iter()
            .take(3)
            .map(|s| format!("doc {}", &s[..s.len().min(700)])),
    );
    // load
    let load = |d: &ProfileDoc| {
        persist::load(&persist::save(d, Tol::witness()).unwrap(), Tol::witness())
            .map(|_| ())
            .map_err(|e| strip(&e.to_string()))
    };
    let (la, lb) = (load(&a.doc), load(&b.doc));
    if la.is_ok() != lb.is_ok() {
        out.push(format!("load S {la:?} A {lb:?}"));
    } else if la.is_err() {
        *words
            .entry(format!("BOTH REFUSE LOAD S {la:?}\n    A {lb:?}"))
            .or_default() += 1;
    }
    for (x, y) in a.doc.ids().into_iter().zip(b.doc.ids()) {
        let e = |w: &W, n| w.ev.node_error(n).map(|e| err(&e.kind, &e.kind));
        let (ea, eb) = (e(a, x), e(b, y));
        if ea != eb {
            if ea.is_some()
                && eb.is_some()
                && ea.as_ref().unwrap().split(" // ").next()
                    == eb.as_ref().unwrap().split(" // ").next()
            {
                *words
                    .entry(format!("NODE S {}\n       A {}", ea.unwrap(), eb.unwrap()))
                    .or_default() += 1;
            } else {
                out.push(format!(
                    "node error at {}: S {ea:?}\n    A {eb:?}",
                    kindof(&a.doc, x)
                ));
            }
        }
        for (p, q) in a.doc.outputs(x).into_iter().zip(b.doc.outputs(y)) {
            match (a.ev.table(p), b.ev.table(q)) {
                (None, None) => {}
                (Some(s), Some(t)) => {
                    let f = |t: &names::NameTable| {
                        let mut v: Vec<_> = t
                            .iter()
                            .map(|(n, e)| (format!("{e:?}"), n.clone()))
                            .collect();
                        v.sort_by(|a, b| a.0.cmp(&b.0));
                        v
                    };
                    let (s, t) = (f(s), f(t));
                    if s.len() != t.len() {
                        out.push(format!("table len at {}", kindof(&a.doc, x)));
                    }
                    if a.doc
                        .read_operation(p)
                        .is_some_and(|at| reads_a_part(&a.doc, at))
                    {
                        let (mut sn, mut lv) = (BTreeSet::new(), vec![]);
                        for (i, j) in s.iter().zip(&t) {
                            if map.name(&i.1, &j.1) {
                                levels(
                                    &a.doc,
                                    &b.doc,
                                    a.doc.read_operation(p),
                                    &serde_json::to_value(&i.1).unwrap(),
                                    &serde_json::to_value(&j.1).unwrap(),
                                    &mut sn,
                                    &mut lv,
                                );
                            }
                        }
                        out.extend(lv);
                    }
                    let mut bad = 0;
                    for (i, j) in s.iter().zip(&t) {
                        if i.0 != j.0 || !map.name(&i.1, &j.1) {
                            bad += 1;
                            if bad == 1 {
                                out.push(format!(
                                    "table at {}: {} {}\n   {} {}",
                                    kindof(&a.doc, x),
                                    i.0,
                                    serde_json::to_string(&i.1).unwrap(),
                                    j.0,
                                    serde_json::to_string(&j.1).unwrap()
                                ));
                            }
                        }
                    }
                }
                (s, t) => out.push(format!("table {} {}", s.is_some(), t.is_some())),
            }
        }
    }
    let l = |w: &W| {
        let mut v: Vec<String> =
            w.ev.appearance
                .losses
                .iter()
                .map(|l| {
                    format!(
                        "{:?} {} {:?}",
                        l.attrs,
                        shape(&l.name),
                        format!("{:?}", l.cause)
                            .chars()
                            .take_while(|c| c.is_alphanumeric())
                            .collect::<String>()
                    )
                })
                .collect();
        v.sort();
        v
    };
    if l(a) != l(b) {
        out.push(format!("losses S {:?} A {:?}", l(a), l(b)));
    }
    let r = |w: &W| {
        w.doc
            .ids()
            .iter()
            .map(|i| format!("{:?}", w.ev.appearance.resolved.get(i)))
            .collect::<Vec<_>>()
    };
    if r(a) != r(b) {
        out.push("resolved appearance differs".into());
    }
    out
}
fn kindof(d: &ProfileDoc, n: RecipeNodeId) -> String {
    format!(
        "{} {:?}",
        d.ids().iter().position(|x| *x == n).unwrap_or(999),
        d.node(n).map(|n| format!("{n:?}")
            .chars()
            .take_while(|c| c.is_alphanumeric())
            .collect::<String>())
    )
}

fn setting<T: std::str::FromStr>(name: &str, or: T) -> T {
    match std::env::var(name) {
        Ok(v) => v
            .parse()
            .unwrap_or_else(|_| panic!("{name}={v} is not read")),
        Err(_) => or,
    }
}
fn word(op: &Op) -> String {
    format!("{op:?}")
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect()
}

#[test]
#[ignore = "a probe, run by hand over a range of seeds"]
fn shared_ids_make_no_difference_over_random_edits() {
    let seeds = setting("SEEDS", "0..20".to_string());
    let (from, to) = seeds.split_once("..").expect("SEEDS=from..to");
    let (from, to): (u64, u64) = (from.parse().unwrap(), to.parse().unwrap());
    let (steps, secs) = (setting("STEPS", 10_usize), setting("SECS", 600_u64));
    let kinds: Option<Vec<usize>> = std::env::var("KINDS")
        .ok()
        .map(|k| k.split(',').map(|k| k.parse().unwrap()).collect());
    let ops = std::env::var("OPS").ok();
    let began = std::time::Instant::now();
    let mut words = BTreeMap::new();
    let (mut accepted, mut refused): (BTreeMap<String, usize>, BTreeMap<String, usize>) =
        Default::default();
    let (mut ran, mut differ) = (0, Vec::new());
    for seed in from..to {
        if began.elapsed().as_secs() > secs {
            break;
        }
        ran += 1;
        let mut hist = vec![];
        let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
            for _ in 0..5 {
                r.next();
            }
            let host = r.n(6);
            let part = if r.n(3) == 0 { r.n(6) } else { host };
            let two = r.n(3) == 0;
            let (host, part) = match &kinds {
                Some(k) => {
                    let kind = k[r.n(k.len())];
                    (kind, kind)
                }
                None => (host, part),
            };
            hist.push(format!("host {host}, part {part}, two copies {two}"));
            let (mut shared, mut apart) = (
                W::new(host, part, false, two),
                W::new(host, part, true, two),
            );
            for _ in 0..steps {
                let op = loop {
                    let op = draw(&mut r);
                    if ops
                        .as_ref()
                        .is_none_or(|o| o.split(',').any(|o| o == word(&op)))
                    {
                        break op;
                    }
                };
                // Pushed before it is run, so that a panic says its edit.
                hist.push(format!("{op:?}"));
                let (x, y) = (shared.go(&op), apart.go(&op));
                *if x.is_ok() {
                    &mut accepted
                } else {
                    &mut refused
                }
                .entry(word(&op))
                .or_default() += 1;
                let found = compare(&shared, &apart, &x, &y, &mut words);
                if !found.is_empty() {
                    return found;
                }
                if x.is_err() {
                    hist.pop();
                }
            }
            vec![]
        }))
        .unwrap_or_else(|e| {
            vec![format!(
                "PANIC {}",
                e.downcast_ref::<String>()
                    .cloned()
                    .or(e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default()
            )]
        });
        if !found.is_empty() {
            differ.push(seed);
            println!("=== seed {seed}: {}", hist.join(" | "));
            for line in found.iter().take(4) {
                println!("  * {}", line.chars().take(1500).collect::<String>());
            }
        }
    }
    println!(
        "ran {ran} seeds of {seeds} in {:?}\naccepted {accepted:?}\nrefused {refused:?}",
        began.elapsed()
    );
    if std::env::var("WORDS").is_ok() {
        for (said, n) in &words {
            println!("{n}x {said}");
        }
    }
    assert!(
        differ.is_empty(),
        "{} seeds differ: {differ:?}",
        differ.len()
    );
}
