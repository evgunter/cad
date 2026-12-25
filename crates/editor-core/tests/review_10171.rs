//! **Review of PR 10171**: what a document keeps of itself is never
//! stale, whatever was asked of it before and between the edits.
//!
//! `RV_DUMP=<file>` writes every answer, so two builds can be compared.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fmt::Write as _;

use crate::fixture::{self, stood};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeValue, FreeVar, Label, Node, Operand,
    ProfileDoc, ProfileProgram, RecipeNodeId, VarDecl, VarId, VarName, VarRef,
};
use geom_core::Tol;
use test_utils::fuzz::Rng;

type Edit = DocEdit<ProfileProgram>;

/// One question of a document: which, and of whom.
#[derive(Clone, Copy, Debug)]
enum Q {
    Outputs(RecipeNodeId),
    NodeSpace(RecipeNodeId),
    NodeReach(RecipeNodeId),
    Repeats(RecipeNodeId),
    Copy(RecipeNodeId),
    ReadBy(RecipeNodeId),
    BodyReads(RecipeNodeId),
    SpaceFault(RecipeNodeId),
    VarReach(VarId),
    Placements(VarId),
    Family(VarId),
    Yielding(VarId),
    ExprReach(VarId),
    Value(VarId),
    Env,
    Binders,
    Spaces,
    Faults,
}

fn questions(doc: &ProfileDoc, gone: &(Vec<RecipeNodeId>, Vec<VarId>)) -> Vec<Q> {
    let mut out = vec![Q::Env, Q::Binders, Q::Spaces, Q::Faults];
    let mut nodes = doc.ids().to_vec();
    nodes.extend(gone.0.iter().copied().filter(|id| doc.node(*id).is_none()));
    for id in nodes {
        out.extend([
            Q::Outputs(id),
            Q::NodeSpace(id),
            Q::NodeReach(id),
            Q::Repeats(id),
            Q::Copy(id),
            Q::ReadBy(id),
            Q::BodyReads(id),
            Q::SpaceFault(id),
        ]);
    }
    let mut vars = doc.var_ids().to_vec();
    vars.extend(gone.1.iter().copied().filter(|id| doc.var(*id).is_none()));
    for id in vars {
        out.extend([
            Q::VarReach(id),
            Q::Placements(id),
            Q::Family(id),
            Q::Yielding(id),
            Q::ExprReach(id),
            Q::Value(id),
        ]);
    }
    out
}

fn ask(doc: &ProfileDoc, q: Q) -> String {
    match q {
        Q::Outputs(id) => {
            let ports: Vec<_> = (0..4).map(|port| doc.output(id, port)).collect();
            format!("{:?} {ports:?}", doc.outputs(id))
        }
        Q::NodeSpace(id) => format!("{:?}", doc.node_space(id)),
        Q::NodeReach(id) => {
            let reach = doc.node_reach(id);
            let kept = doc.members(id);
            let chain = reach.chain().unwrap_or_default();
            if !chain.is_empty() {
                let bound: Result<Vec<_>, _> = doc.member_envs::<f64>(chain).collect();
                assert_eq!(
                    kept.map(<[_]>::len),
                    bound.as_ref().ok().map(Vec::len),
                    "{id:?}"
                );
                for (kept, bound) in kept.unwrap_or_default().iter().zip(bound.iter().flatten()) {
                    assert_eq!(kept.at, bound.at, "{id:?}");
                    for var in doc.var_ids() {
                        assert_eq!(
                            doc.count_at(var, Some(kept)),
                            editor_core::eval_var_count(var, &bound.env).ok(),
                            "{id:?} {var:?}"
                        );
                    }
                }
            }
            format!("{reach:?} {kept:?}")
        }
        Q::Repeats(id) => format!("{:?}", doc.repeats_source(id)),
        Q::Copy(id) => format!("{:?}", doc.copy_index().get(id)),
        Q::ReadBy(id) => {
            let index = doc.read_index();
            assert_eq!(index.read_by(id), doc.read_by(id), "{id:?}");
            assert_eq!(index.placements_of(id), doc.placements_of(id), "{id:?}");
            format!("{:?} {:?}", index.read_by(id), index.placements_of(id))
        }
        Q::BodyReads(id) => {
            use editor_core::OperandSlot as O;
            let Some(node) = doc.node(id) else {
                return String::new();
            };
            let rows = node.body_reads();
            let mut out = String::new();
            let mut seats = vec![O::From, O::Target, O::Body, O::Source, O::Members, O::Cuts];
            seats.extend([O::Profile, O::Space]);
            for i in 0..rows.len() + 2 {
                seats.extend([O::Member(i), O::Cut(i)]);
            }
            for seat in seats {
                let listed = rows.iter().find(|(at, _)| *at == seat).map(|(_, r)| *r);
                assert_eq!(node.body_read(seat), listed, "{id:?} {seat:?}");
                write!(out, "{listed:?};").unwrap();
            }
            out
        }
        Q::SpaceFault(id) => format!("{:?}", doc.space_fault(id)),
        Q::VarReach(id) => format!("{:?}", doc.var_reach(id)),
        Q::Placements(id) => format!("{:?}", doc.placements_of_var(id)),
        Q::Family(id) => format!("{:?}", doc.family_through_sources(id)),
        Q::Yielding(id) => format!(
            "{:?} {:?} {:?}",
            doc.yielding(id),
            doc.binder_of(id),
            doc.binder_indices(id)
        ),
        Q::ExprReach(id) => {
            let dim = doc
                .var(id)
                .and_then(|v| v.kind().dimension())
                .unwrap_or(Dimension::Length);
            let read = editor_core::Expr::var(id, dim);
            format!("{:?}", doc.expr_reach(&read))
        }
        Q::Value(id) => {
            let dim = doc
                .var(id)
                .and_then(|v| v.kind().dimension())
                .unwrap_or(Dimension::Length);
            let read = editor_core::Expr::var(id, dim);
            let env = doc.nominal_env();
            format!(
                "{:?} {:?}",
                editor_core::eval::<f64>(&read, env),
                editor_core::eval_count(&read, env)
            )
        }
        Q::Env => {
            let bound = format!("{:?}", doc.var_env::<f64>());
            assert_eq!(format!("{:?}", doc.nominal_env()), bound);
            bound
        }
        Q::Binders => format!("{:?}", doc.binders()),
        Q::Spaces => format!("{:?}", doc.spaces()),
        Q::Faults => format!("{:?}", doc.space_faults()),
    }
}

fn shuffled<T>(mut of: Vec<T>, rng: &mut Rng) -> Vec<T> {
    for i in (1..of.len()).rev() {
        of.swap(i, rng.below(i + 1));
    }
    of
}

fn pick<T: Copy>(of: &[T], rng: &mut Rng) -> Option<T> {
    (!of.is_empty()).then(|| of[rng.below(of.len())])
}

fn formula(doc: &ProfileDoc, vars: &[VarId], rng: &mut Rng) -> Formula {
    let read =
        pick(vars, rng).and_then(|var| Some(Formula::var(var, doc.var(var)?.kind().dimension()?)));
    match (read, rng.below(5)) {
        (Some(read), 0) => Formula::neg(read).unwrap(),
        (Some(read), 1) => {
            let other = pick(vars, rng)
                .and_then(|var| Some(Formula::var(var, doc.var(var)?.kind().dimension()?)));
            Formula::add(read.clone(), other.unwrap_or(read.clone())).unwrap_or(read)
        }
        (Some(read), _) => read,
        (None, _) => Formula::count(3),
    }
}

/// An edit of any kind, of things `doc` holds; many are refused.
fn edit(doc: &ProfileDoc, n: usize, rng: &mut Rng) -> Option<Edit> {
    let nodes: Vec<RecipeNodeId> = doc
        .ids()
        .iter()
        .copied()
        .filter(|&id| id != RecipeNodeId::WORLD)
        .collect();
    let vars: Vec<VarId> = doc.var_ids().to_vec();
    let of_kind = |body: bool| -> Vec<VarId> {
        vars.iter()
            .copied()
            .filter(|&v| {
                let kind = doc.var(v).unwrap().kind();
                if body {
                    kind == editor_core::VarKind::Body
                } else {
                    kind.dimension().is_some()
                }
            })
            .collect()
    };
    let (bodies, numbers) = (of_kind(true), of_kind(false));
    let named: Vec<VarId> = vars
        .iter()
        .copied()
        .filter(|&v| doc.var_name(v).is_some())
        .collect();
    let binders: Vec<VarId> = vars
        .iter()
        .copied()
        .filter(|&v| doc.binder_of(v) == Some(v))
        .collect();
    let indices: Vec<VarId> = vars
        .iter()
        .copied()
        .filter(|&v| doc.binder_of(v).is_some())
        .collect();
    let some_var = |rng: &mut Rng| match rng.below(3) {
        0 => pick(&vars, rng),
        _ => pick(&named, rng).or_else(|| pick(&vars, rng)),
    };
    let read = |rng: &mut Rng| -> Option<BodyRead<Formula>> {
        let body = pick(&bodies, rng)?;
        Some(match rng.below(4) {
            0 => {
                let at = match pick(&indices, rng) {
                    Some(k) if rng.below(2) == 0 => Formula::var(k, Dimension::Count),
                    _ => Formula::count(1),
                };
                BodyRead::indexed(body, vec![at])
            }
            _ => BodyRead::plain(Operand::Var(body)),
        })
    };
    let insert = |node| Edit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    };
    let decl = |rng: &mut Rng| -> Option<VarDecl> {
        Some(match rng.below(6) {
            0 => VarDecl::Free(FreeVar::continuous(Dimension::Length, rng.range(0.5, 2.0))),
            1 => VarDecl::Index {
                count: Formula::count(3),
                after: None,
            },
            2 => VarDecl::Index {
                count: Formula::count(2),
                after: Some(Formula::var(pick(&indices, rng)?, Dimension::Count)),
            },
            3 => VarDecl::Source(read(rng)?),
            _ => VarDecl::defined(formula(doc, &numbers, rng)),
        })
    };
    let members = |rng: &mut Rng| -> Option<Bodies<BodyRead<Formula>>> {
        Some(match rng.below(4) {
            0 => Bodies::Family(read(rng)?),
            _ => Bodies::spelled(vec![read(rng)?, read(rng)?]),
        })
    };
    Some(match rng.below(20) {
        0 | 1 => {
            // A copy of a source whose body was deleted is no signature
            // and panics at the door, before this change and after it.
            let source = read(rng)?;
            let Operand::Var(var) = source.read else {
                return None;
            };
            let root = doc.source_root(var).unwrap_or(var);
            doc.var(root)?;
            insert(stood(source))
        }
        2 => insert(Node::Union {
            members: members(rng)?,
        }),
        3 => insert(Node::Subtract {
            from: read(rng)?,
            tool: members(rng)?,
        }),
        4 => insert(Node::Space),
        5 => Edit::DeleteNode {
            id: pick(&nodes, rng)?,
        },
        6 => Edit::DeleteVar {
            var: some_var(rng)?.into(),
        },
        7 | 8 => Edit::RenameVar {
            var: some_var(rng)?.into(),
            name: match rng.below(3) {
                0 => None,
                1 => pick(&named, rng).and_then(|v| doc.var_name(v).cloned()),
                _ => Some(VarName::new(format!("r{n}")).unwrap()),
            },
        },
        9 | 10 => Edit::DeclareVar {
            name: VarName::new(format!("v{n}")).unwrap(),
            def: decl(rng)?,
        },
        11 => Edit::DefineVar {
            var: some_var(rng)?.into(),
            def: decl(rng)?,
            fresh: Vec::new(),
        },
        12 => {
            // One of its own dimension, which takes more often.
            let var = pick(&numbers, rng)?;
            let dim = |v: VarId| doc.var(v).and_then(|v| v.kind().dimension());
            let alike: Vec<VarId> = numbers
                .iter()
                .copied()
                .filter(|&v| v != var && dim(v) == dim(var))
                .collect();
            let index = doc.binder_of(var).is_some();
            Edit::DefineVar {
                var: var.into(),
                def: match rng.below(3) {
                    0 if !index => VarDecl::Free(match dim(var)? {
                        Dimension::Count => FreeVar::Count { value: 3 },
                        dim => FreeVar::continuous(dim, 1.5),
                    }),
                    _ => VarDecl::defined(Formula::var(pick(&alike, rng)?, dim(var)?)),
                },
                fresh: Vec::new(),
            }
        }
        13 => Edit::SetVarValue {
            var: pick(&numbers, rng)?.into(),
            value: if rng.below(3) == 0 {
                FreeValue::Count(2)
            } else {
                FreeValue::Continuous(rng.range(0.5, 2.0))
            },
        },
        14 => Edit::SetLabel {
            node: pick(&nodes, rng)?,
            label: (rng.below(3) > 0).then(|| Label::new(format!("l{n}")).unwrap()),
        },
        15 => Edit::SetProduct {
            product: pick(&bodies, rng).map(Operand::Var),
        },
        16 | 17 => Edit::SetYields {
            binder: pick(&binders, rng)?.into(),
            yields: (0..=rng.below(2))
                .filter_map(|_| pick(&bodies, rng))
                .map(VarRef::from)
                .collect(),
        },
        18 => Edit::SetMembers {
            node: {
                let unions = |id: &RecipeNodeId| matches!(doc.node(*id), Some(Node::Union { .. }));
                pick(
                    &nodes.iter().copied().filter(unions).collect::<Vec<_>>(),
                    rng,
                )?
            },
            members: members(rng)?,
        },
        _ => {
            let node = pick(&nodes, rng)?;
            let slots = doc.node(node)?.own_slots();
            Edit::SetStructuralParam {
                node,
                slot: *slots.get(rng.below(slots.len().max(1)))?,
                expr: formula(doc, &numbers, rng),
                fresh: Vec::new(),
            }
        }
    })
}

fn dump(line: &str) {
    use std::io::Write as _;
    let Ok(path) = std::env::var("RV_DUMP") else {
        return;
    };
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

/// Every answer of `doc`, in a random order, against the same question
/// asked first of a copy that keeps nothing yet.
fn judge(
    doc: &ProfileDoc,
    gone: &(Vec<RecipeNodeId>, Vec<VarId>),
    rng: &mut Rng,
    what: &str,
    alone: usize,
) {
    let all = questions(doc, gone);
    // Asked in the one order, for the dump.
    let fresh = doc.clone();
    let said: Vec<String> = all.iter().map(|&q| ask(&fresh, q)).collect();
    let order = shuffled((0..all.len()).collect(), rng);
    for (i, &at) in order.iter().enumerate() {
        assert_eq!(ask(doc, all[at]), said[at], "{what}: {:?}", all[at]);
        if i < alone {
            assert_eq!(
                ask(&doc.clone(), all[at]),
                said[at],
                "{what}, alone: {:?}",
                all[at]
            );
        }
    }
    if std::env::var("RV_DUMP").is_ok() {
        for (q, said) in all.iter().zip(&said) {
            dump(&format!("{what} {q:?} {said}"));
        }
    }
}

/// The documents the edits start from: a ring, a grid, a family copied
/// again through a source, a mated and assembled corpus.
fn starts() -> Vec<(String, ProfileDoc)> {
    let mut out: Vec<(String, ProfileDoc)> = crate::corpus::documents()
        .into_iter()
        .map(|d| (d.name.to_owned(), d.doc))
        .collect();
    let doc = ProfileDoc::empty_derived("rv-grid", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index_of(doc, "j", Formula::count(2), Some(i));
    let (doc, k) = fixture::index(doc, "k", 4);
    let (doc, cell) = crate::blocks::block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let slide = |at: VarId| Formula::mul(fixture::scalar_of(at), fixture::len(1.0)).unwrap();
    use editor_core::{Coord, TargetAxis};
    let (doc, grid) = fixture::family_of(
        doc,
        cell,
        vec![
            (Coord::slide(TargetAxis::X), slide(i)),
            (Coord::slide(TargetAxis::Y), slide(j)),
        ],
    );
    let (doc, row) = fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::Z), slide(k))]);
    let (doc, _) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::Family(row.into()),
        },
    );
    let (doc, _) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![BodyRead::indexed(
                grid,
                vec![Formula::count(2), Formula::count(1)],
            )]),
        },
    );
    let (doc, _) = fixture::step(
        doc,
        Edit::DeclareVar {
            name: VarName::new("again").unwrap(),
            def: VarDecl::Source(BodyRead::indexed(
                row,
                vec![Formula::var(k, Dimension::Count)],
            )),
        },
    );
    out.push(("grid".into(), doc));
    out
}

/// **An answer is the document's own, whatever was asked before**: over
/// every corpus document and one of indices, random edits, with some
/// questions asked before each, an undo or redo now and then, and every
/// question after it, against a copy that keeps nothing.
///
/// The seed is one whose edits take in every kind the last line counts. A
/// draw picks a variable by its place among the document's, so a node that
/// comes to read one more moves which edits a seed takes.
#[test]
fn review_no_answer_is_stale_over_random_edits() {
    let steps: usize = std::env::var("RV_STEPS").map_or(8, |s| s.parse().unwrap());
    let seed: u64 = std::env::var("RV_SEED").map_or(1, |s| s.parse().unwrap());
    let (mut took, mut refused) = (std::collections::BTreeMap::new(), 0);
    for (at, (name, doc)) in starts().into_iter().enumerate() {
        let rounds = if name == "grid" { 24 } else { 1 };
        for round in 0..rounds {
            let mut rng = Rng::from_seed(seed + 1_000 * at as u64 + round);
            let mut gone = (Vec::new(), Vec::new());
            let mut history = vec![doc.clone()];
            let mut now = 0;
            for n in 0..steps {
                let what = format!("{name}/{round}/{n}");
                let live = &history[now];
                let before = questions(live, &gone);
                for _ in 0..rng.below(12) {
                    ask(live, before[rng.below(before.len())]);
                }
                match rng.below(8) {
                    0 if now > 0 => now -= 1,
                    1 if now + 1 < history.len() => now += 1,
                    _ => {
                        let Some(edit) = edit(live, n, &mut rng) else {
                            continue;
                        };
                        let kind = format!("{edit:?}");
                        let kind: String = kind
                            .chars()
                            .take_while(char::is_ascii_alphanumeric)
                            .collect();
                        match live.apply(&edit, Tol::witness()) {
                            Ok(applied) => {
                                *took.entry(kind).or_insert(0) += 1;
                                dump(&format!("{what} took {:?}", applied.record));
                                gone.0.extend(live.ids().iter().copied());
                                gone.1.extend(live.var_ids().iter().copied());
                                gone.0.sort_unstable();
                                gone.0.dedup();
                                gone.1.sort_unstable();
                                gone.1.dedup();
                                history.truncate(now + 1);
                                history.push(applied.doc);
                                now += 1;
                            }
                            Err(refusal) => {
                                refused += 1;
                                dump(&format!("{what} refused {refusal:?}"));
                            }
                        }
                    }
                }
                judge(&history[now], &gone, &mut rng, &what, 12);
            }
        }
    }
    println!("took {took:?}, refused {refused}");
    assert!(took.len() >= 11, "too few kinds took: {took:?}");
}

/// **The corpus's own logs, replayed**: every kind of edit a person
/// makes, each answer asked after each.
#[test]
fn review_no_answer_is_stale_over_the_corpus_logs() {
    let mut rng = Rng::from_seed(7);
    for d in crate::corpus::documents() {
        let Some(edits) = d.edits else { continue };
        let mut doc = ProfileDoc::empty(d.doc.id(), Tol::witness());
        let every = (edits.len() / 5).max(1);
        for (n, edit) in edits.iter().chain([&d.bump]).enumerate() {
            doc = doc.apply(edit, Tol::witness()).unwrap().doc;
            if n % every == 0 || n + 2 > edits.len() {
                judge(
                    &doc,
                    &(vec![], vec![]),
                    &mut rng,
                    &format!("{}@{n}", d.name),
                    6,
                );
            }
        }
    }
}

/// **A document written in place between two questions answers for what
/// it holds**, by the doors that mint into one held `&mut`.
#[test]
fn review_an_in_place_write_between_questions_is_seen() {
    let mut rng = Rng::from_seed(3);
    let gone = (Vec::new(), Vec::new());
    for (name, mut doc) in starts() {
        judge(&doc, &gone, &mut rng, &name, 0);
        let program = editor_core::test_support::stored_program(
            &mut doc,
            &fixture::desc(vec![vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]]),
        );
        judge(&doc, &gone, &mut rng, &name, 4);
        drop(program);
    }
}
