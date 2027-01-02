//! **Review of PR 10194**: no door panics on a read whose body is gone,
//! and no read of a live body is refused as gone. A random walk over the
//! edit doors and the refactorings, with deletes among them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::blocks::block;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, len, out, step, stood};
use editor_core::{
    Bodies, BodyRead, CapEnd, DocEdit, EntityKind, Formula, Node, Operand, OperandSlot, ProfileDoc,
    ProfileProgram, RecipeNodeId, SlotId, StableName, VarDecl, VarDef, VarId, VarName,
};
use geom_core::Tol;
use test_utils::fuzz::Rng;

type Edit = DocEdit<ProfileProgram>;
type Read = BodyRead<Formula>;

fn cap(node: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
    }
}

fn name(text: &str) -> VarName {
    VarName::new(text).unwrap()
}

fn insert(node: editor_core::AuthoredNode) -> Edit {
    Edit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    }
}

fn declare(doc: ProfileDoc, text: &str, def: VarDecl) -> (ProfileDoc, VarId) {
    let doc = step(
        doc,
        Edit::DeclareVar {
            name: name(text),
            def,
        },
    )
    .0;
    let var = doc.var_named(text).expect("declared");
    (doc, var)
}

fn pick<T: Copy>(of: &[T], rng: &mut Rng) -> Option<T> {
    (!of.is_empty()).then(|| of[rng.below(of.len())])
}

/// Two blocks, a row, an instance, a named space, a copy, and a source of
/// each: named, of a source, and of a member.
fn start() -> (ProfileDoc, std::sync::Arc<dyn editor_core::PartResolver>) {
    let tol = Tol::witness();
    let mut store = PartStore::default();
    let part = ProfileDoc::empty_derived("rv-10194-part", tol);
    let (part, body) = block(part, (0.0, 1.0), (0.0, 1.0), 1.0);
    let part = fixture::place(part, body).0;
    let doc_ref = store.insert(part, tol);
    let opts = with_resolver(store);

    let doc = ProfileDoc::empty_derived("rv-10194", tol);
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    // Two bodies more in `a`'s space, which an operator reads beside it.
    let (doc, b) = fixture::stood_in(doc, b, a);
    let (doc, c) = fixture::stood_in(doc, a, a);
    let (doc, _, row) = fixture::row(doc, a, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let (doc, bracket) = declare(doc, "bracket", VarDecl::source(Operand::Node(a)));
    let (doc, _) = declare(doc, "spare", VarDecl::source(Operand::Var(bracket)));
    let (doc, grid) = declare(doc, "grid", VarDecl::source(Operand::Node(row)));
    let (doc, _) = declare(
        doc,
        "one",
        VarDecl::Source(BodyRead::indexed(
            Operand::Var(grid),
            vec![Formula::count(1)],
        )),
    );
    let doc = step(doc, insert(stood(Operand::Var(bracket)))).0;
    let (doc, copy) = step(doc, insert(stood(Operand::Node(b))));
    let (doc, _) = declare(doc, "copied", VarDecl::source(Operand::Node(copy.unwrap())));
    let (doc, _) = step(
        doc,
        insert(Node::Union {
            members: Bodies::spelled(vec![
                Operand::Node(b).into(),
                Operand::Node(c).into(),
                Operand::Var(bracket).into(),
            ]),
        }),
    );
    let doc = step(doc, insert(fixture::mated_instance(doc_ref))).0;
    let (doc, space) = step(doc, insert(Node::Space));
    let away = Operand::Var(out(&doc, space.unwrap()));
    let doc = step(
        doc,
        insert(Node::place(
            Read::plain(Operand::Var(bracket)),
            away,
            editor_core::stand().bundle(),
        )),
    )
    .0;
    (doc, opts.resolver.expect("a resolver"))
}

/// One press: an edit, or a refactoring.
#[derive(Debug)]
enum Press {
    Edit(Edit),
    Split(BTreeSet<RecipeNodeId>, usize),
    Inline(RecipeNodeId),
    Flatten(RecipeNodeId),
    TakeOver(VarId, RecipeNodeId),
    /// The viewer's Delete, which hands the readers on.
    Splice(RecipeNodeId),
}

impl Press {
    fn on(
        &self,
        doc: &ProfileDoc,
        resolver: &std::sync::Arc<dyn editor_core::PartResolver>,
    ) -> Result<ProfileDoc, String> {
        let tol = Tol::witness();
        match self {
            Self::Edit(edit) => doc
                .apply(edit, tol)
                .map(|applied| applied.doc)
                .map_err(|e| format!("{e:?} // {e}")),
            Self::Split(cut, n) => editor_core::split(
                doc,
                cut,
                editor_core::DocumentId::derive(&format!("rv-10194-cut-{n}")),
                tol,
                Some(resolver),
                &editor_core::Stop::default(),
            )
            .map(|out| out.remainder)
            .map_err(|e| format!("{e:?} // {e}")),
            Self::Inline(at) => editor_core::inline(doc, *at, resolver, tol)
                .map(|out| out.doc)
                .map_err(|e| format!("{e:?} // {e}")),
            Self::Flatten(at) => editor_core::flatten(doc, *at, tol)
                .map(|out| out.doc)
                .map_err(|e| format!("{e:?} // {e}")),
            Self::Splice(at) => {
                let plan = editor_core::continuation::splice(doc, *at)
                    .map_err(|_| "no plan".to_owned())?
                    .expect("a live node");
                let mut run = editor_core::Recording::start(doc, tol);
                plan.apply(&mut run).map_err(|e| format!("{e:?} // {e}"))?;
                run.finish()
                    .map(|r| r.doc)
                    .map_err(|e| format!("{e:?} // {e}"))
            }
            Self::TakeOver(source, node) => {
                let mut run = editor_core::Recording::start(doc, tol);
                run.take_over(
                    &[*source],
                    &Operand::Node(*node),
                    &[],
                    (
                        &editor_core::EvalOptions::default(),
                        &editor_core::CancelToken::new(),
                    ),
                    None,
                    &|_| false,
                )
                .map_err(|e| format!("{e:?} // {e}"))?;
                run.finish()
                    .map(|r| r.doc)
                    .map_err(|e| format!("{e:?} // {e}"))
            }
        }
    }

    fn kind(&self) -> String {
        let whole = match self {
            Self::Edit(edit) => format!("{edit:?}"),
            Self::Split(..) => "Split".into(),
            Self::Inline(_) => "Inline".into(),
            Self::Flatten(_) => "Flatten".into(),
            Self::TakeOver(..) => "TakeOver".into(),
            Self::Splice(_) => "Splice".into(),
        };
        whole
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect()
    }
}

/// A press of any kind, on what `doc` holds and on what it held.
#[allow(clippy::too_many_lines)] // one arm a door
fn press(doc: &ProfileDoc, n: usize, rng: &mut Rng) -> Option<Press> {
    let nodes: Vec<RecipeNodeId> = doc
        .ids()
        .iter()
        .copied()
        .filter(|&id| id != RecipeNodeId::WORLD)
        .collect();
    if nodes.is_empty() {
        return None;
    }
    let vars: Vec<VarId> = doc.var_ids().to_vec();
    let body = |v: &VarId| {
        matches!(
            doc.var(*v).unwrap().kind(),
            editor_core::VarKind::Body | editor_core::VarKind::Bodies
        )
    };
    let bodies: Vec<VarId> = vars.iter().copied().filter(body).collect();
    // Half the picks are of a read that is gone, where there is one.
    let dead: Vec<VarId> = bodies
        .iter()
        .copied()
        .filter(|&v| doc.unresolved_read(v).is_some())
        .collect();
    let named: Vec<VarId> = vars
        .iter()
        .copied()
        .filter(|&v| doc.var_name(v).is_some())
        .collect();
    let sources: Vec<VarId> = vars
        .iter()
        .copied()
        .filter(|&v| doc.source(v).is_some())
        .collect();
    let spaces: Vec<VarId> = vars
        .iter()
        .copied()
        .filter(|&v| doc.var(v).unwrap().kind() == editor_core::VarKind::Space)
        .collect();
    let of = |rng: &mut Rng, pred: &dyn Fn(&Node<ProfileProgram>) -> bool| {
        let held: Vec<RecipeNodeId> = nodes
            .iter()
            .copied()
            .filter(|&id| doc.node(id).is_some_and(pred))
            .collect();
        pick(&held, rng)
    };
    let list = |n: &Node<ProfileProgram>| {
        matches!(
            n,
            Node::Union { .. }
                | Node::Subtract { .. }
                | Node::Intersect { .. }
                | Node::Assemble { .. }
        )
    };
    let placer =
        |n: &Node<ProfileProgram>| matches!(n, Node::Place { .. } | Node::InstantiatePart { .. });
    let some = |rng: &mut Rng| -> Option<VarId> {
        match rng.below(3) {
            0 | 1 => pick(&dead, rng).or_else(|| pick(&bodies, rng)),
            _ => pick(&bodies, rng),
        }
    };
    let spelled = |rng: &mut Rng, var: VarId| match (rng.below(3), doc.var_name(var)) {
        (0, Some(name)) => Operand::Name(name.clone()),
        _ => Operand::Var(var),
    };
    let read = |rng: &mut Rng| -> Option<Read> {
        let var = some(rng)?;
        let read = spelled(rng, var);
        Some(match rng.below(4) {
            0 => BodyRead::indexed(read, vec![Formula::count(1)]),
            _ => BodyRead::plain(read),
        })
    };
    let members = |rng: &mut Rng| -> Option<Bodies<Formula>> {
        Some(match rng.below(5) {
            0 => Bodies::Family(read(rng)?),
            _ => Bodies::spelled(vec![read(rng)?, read(rng)?]),
        })
    };
    let select = |rng: &mut Rng| -> Option<Operand> {
        Some(Operand::select(
            read(rng)?,
            vec![cap(*nodes.get(rng.below(nodes.len()))?)],
        ))
    };
    let mate = |rng: &mut Rng, own: Option<VarId>| -> Option<editor_core::Mate<Formula>> {
        let on = match own.filter(|_| rng.below(3) > 0) {
            Some(var) => Operand::select(
                Operand::Var(var),
                vec![cap(*nodes.get(rng.below(nodes.len()))?)],
            ),
            None => select(rng)?,
        };
        Some(fixture::opposed(
            fixture::plane(on),
            fixture::plane(select(rng)?),
        ))
    };
    Some(match rng.below(32) {
        0..=2 => Press::Edit(insert(Node::place(
            read(rng)?,
            Operand::Var(match rng.below(2) {
                0 => VarId::WORLD,
                _ => pick(&spaces, rng)?,
            }),
            editor_core::stand().bundle(),
        ))),
        3 => Press::Edit(insert(Node::Union {
            members: members(rng)?,
        })),
        4 => Press::Edit(insert(Node::Subtract {
            from: read(rng)?,
            tool: members(rng)?,
        })),
        5 => Press::Edit(insert(match rng.below(2) {
            0 => Node::Assemble {
                members: members(rng)?,
            },
            _ => Node::Intersect {
                members: members(rng)?,
            },
        })),
        6 => Press::Edit(insert(Node::Shell {
            thickness: len(0.1),
            open: editor_core::ShellOpen::Faces(topo::Opening {
                faces: select(rng)?,
                mode: topo::OpeningMode::Flat,
            }),
        })),
        7 => {
            let pieces: Vec<VarId> = (0..=rng.below(2)).filter_map(|_| some(rng)).collect();
            let copy = some(rng)?;
            Press::Edit(insert(stood(Operand::pick(Operand::Var(copy), pieces))))
        }
        // Of a node some source reads, half the time.
        8..=10 => Press::Edit(Edit::DeleteNode {
            id: match rng.below(2) {
                0 => pick(&sources, rng).and_then(|v| doc.operation_of(v)),
                _ => None,
            }
            .or_else(|| pick(&nodes, rng))?,
        }),
        11 => Press::Edit(Edit::DeleteVar {
            var: pick(&named, rng)?.into(),
        }),
        12 | 13 => Press::Edit(Edit::DeclareVar {
            name: name(&format!("v{n}")),
            def: VarDecl::Source(read(rng)?),
        }),
        14 => Press::Edit(Edit::DefineVar {
            var: pick(&sources, rng)?.into(),
            def: VarDecl::Source(read(rng)?),
            fresh: Vec::new(),
        }),
        15 => Press::Edit(Edit::RenameVar {
            var: pick(&vars, rng)?.into(),
            name: (rng.below(4) > 0).then(|| name(&format!("r{n}"))),
        }),
        16 => Press::Edit(Edit::SetProduct {
            product: some(rng).map(|v| spelled(rng, v)),
        }),
        17 | 18 => {
            // The list written again, a member more or a member less.
            let node = of(rng, &list)?;
            let mut held = match doc.node(node)?.authored(doc) {
                Node::Union { members }
                | Node::Intersect { members }
                | Node::Assemble { members }
                | Node::Subtract { tool: members, .. } => match members {
                    Bodies::Spelled(held) => held,
                    Bodies::Family(read) => vec![editor_core::Spell::all(read)],
                },
                _ => return None,
            };
            if rng.below(2) == 0 && held.len() > 1 {
                held.remove(rng.below(held.len()));
            } else {
                held.push(editor_core::Spell::One(read(rng)?));
            }
            Press::Edit(Edit::SetMembers {
                node,
                members: Bodies::Spelled(held),
            })
        }
        19 | 20 => {
            let node = pick(&nodes, rng)?;
            let rows = doc.node(node)?.operand_rows();
            let (slot, _) = *rows.get(rng.below(rows.len().max(1)))?;
            let var = some(rng)?;
            let read = match (slot, rng.below(3)) {
                (OperandSlot::Space, _) => Operand::Var(pick(&spaces, rng)?),
                (_, 0) => Operand::source(read(rng)?),
                _ => spelled(rng, var),
            };
            Press::Edit(Edit::SetParam {
                node,
                slot: SlotId::Operand(slot),
                value: read.into(),
                fresh: Vec::new(),
            })
        }
        21 => {
            let placement = of(rng, &placer)?;
            let own = doc.copied_read(placement);
            Press::Edit(Edit::AddConstraint {
                placement,
                mate: Box::new(mate(rng, own)?),
                fresh: Vec::new(),
            })
        }
        22 => {
            // The bundle written again as it stands, or with a value less.
            let placement = of(rng, &placer)?;
            let (Node::Place { constraints, .. } | Node::InstantiatePart { constraints, .. }) =
                doc.node(placement)?.authored(doc)
            else {
                return None;
            };
            Press::Edit(Edit::SetConstraints {
                placement,
                constraints,
                fresh: Vec::new(),
            })
        }
        23 => {
            // A node of the document inserted a second time, as a paste or
            // a replay does.
            let node = pick(&nodes, rng)?;
            Press::Edit(insert(doc.node(node)?.authored(doc)))
        }
        24 => {
            let binders: Vec<VarId> = vars
                .iter()
                .copied()
                .filter(|&v| doc.binder_of(v) == Some(v))
                .collect();
            Press::Edit(Edit::SetYields {
                binder: pick(&binders, rng)?.into(),
                yields: some(rng).into_iter().map(Into::into).collect(),
            })
        }
        25 | 26 => {
            let mut cut: BTreeSet<RecipeNodeId> = (0..=rng.below(2))
                .filter_map(|_| pick(&nodes, rng))
                .collect();
            let up: Vec<RecipeNodeId> = cut.iter().flat_map(|&at| doc.upstream(at)).collect();
            cut.extend(up.into_iter().filter(|&id| id != RecipeNodeId::WORLD));
            // Half the time with the copies the cut's bodies stand by.
            Press::Split(
                match rng.below(2) {
                    0 => fixture::with_placements(doc, &cut),
                    _ => cut,
                },
                n,
            )
        }
        27 => Press::Inline(of(rng, &|n| matches!(n, Node::InstantiatePart { .. }))?),
        28 => Press::Flatten(of(rng, &|n| matches!(n, Node::Place { .. }))?),
        29 | 30 => Press::Splice(pick(&nodes, rng)?),
        _ => Press::TakeOver(pick(&sources, rng)?, pick(&nodes, rng)?),
    })
}

/// Whether some variable `text` (a press's own spelling) reads is gone.
fn meets_dead(doc: &ProfileDoc, press: &Press) -> bool {
    let text = format!("{press:?}");
    let names_it = |var: VarId| {
        text.contains(&format!("{var:?}"))
            || doc
                .var_name(var)
                .is_some_and(|name| text.contains(&format!("{name:?}")))
    };
    let dead = |var: VarId| {
        matches!(
            doc.var(var).map(editor_core::Var::def),
            Some(VarDef::Output { .. } | VarDef::Source(_) | VarDef::Pick(_) | VarDef::Select(_))
        ) && doc.unresolved_read(var).is_some()
    };
    let node_dead = |id: RecipeNodeId| {
        doc.node(id)
            .is_some_and(|n| n.operand_rows().iter().any(|&(_, v)| dead(v)))
    };
    doc.var_ids().iter().any(|&v| names_it(v) && dead(v))
        || match press {
            Press::Split(cut, _) => cut.iter().any(|&id| node_dead(id)),
            Press::Inline(id) | Press::Flatten(id) => node_dead(*id),
            _ => false,
        }
}

/// **No door panics, on a read whose body is gone or on any other**, and
/// what an edit took evaluates or fails typed.
#[test]
fn review_no_door_panics_on_a_read_whose_body_is_gone() {
    let walks: u64 = std::env::var("RV_WALKS").map_or(30, |s| s.parse().unwrap());
    let steps: usize = std::env::var("RV_STEPS").map_or(30, |s| s.parse().unwrap());
    let seed: u64 = std::env::var("RV_SEED").map_or(10_194, |s| s.parse().unwrap());
    let (origin, resolver) = start();
    let mut tried = 0;
    let mut met = 0;
    let mut gone = 0;
    let mut stranded = 0;
    let mut kinds: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut panics: BTreeMap<String, usize> = BTreeMap::new();
    for walk in 0..walks {
        let mut rng = Rng::from_seed(seed + walk);
        let mut doc = origin.clone();
        for n in 0..steps {
            let Some(press) = press(&doc, n, &mut rng) else {
                continue;
            };
            tried += 1;
            let dead = meets_dead(&doc, &press);
            met += usize::from(dead);
            let row = kinds.entry(press.kind()).or_default();
            row[0] += 1;
            row[1] += usize::from(dead);
            match catch_unwind(AssertUnwindSafe(|| press.on(&doc, &resolver))) {
                Ok(Ok(next)) => {
                    row[2] += 1;
                    doc = next;
                }
                Ok(Err(said)) => gone += usize::from(said.contains("SourceBodyGone")),
                Err(why) => {
                    let why = why
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| why.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                        .unwrap_or_default();
                    *panics
                        .entry(format!("{}: {why}", press.kind()))
                        .or_default() += 1;
                }
            }
        }
        let ran = catch_unwind(AssertUnwindSafe(|| let_through(&doc, &resolver)));
        match ran {
            Ok((read, passed)) => {
                stranded += read;
                for at in passed {
                    *panics.entry(format!("let through: {at}")).or_default() += 1;
                }
            }
            Err(_) => *panics.entry("evaluation".to_owned()).or_default() += 1,
        }
    }
    println!(
        "tried {tried}, met a dead read {met}, refused as gone {gone}, evaluated over one {stranded}"
    );
    println!("[tried, met dead, took] by kind: {kinds:#?}");
    assert!(panics.is_empty(), "{panics:#?}");
    assert!(met * 5 > tried, "too few met a dead read: {met} of {tried}");
}

/// **A read a delete stranded in a list does not hold the rest of the
/// list**: a member is taken out of a union that also holds a source whose
/// body is gone, and, of two such sources, one at a time.
#[test]
fn review_a_member_leaves_a_union_beside_a_source_whose_body_is_gone() {
    let (doc, union, [x, y, bracket, second]) = stranded_union();
    let written = |held: &[VarId]| {
        doc.apply(
            &Edit::SetMembers {
                node: union,
                members: Bodies::spelled(held.iter().map(|&v| Operand::Var(v).into()).collect()),
            },
            Tol::witness(),
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    };
    assert_eq!(
        written(&[x, y]),
        Ok(()),
        "both dead reads taken out at once"
    );
    let one_live = written(&[x, bracket, second]);
    let one_dead = written(&[x, y, second]);
    assert_eq!((one_live, one_dead), (Ok(()), Ok(())));
}

/// **The viewer's Delete goes on past one too**: a live member's node
/// deleted by continuation out of the same union.
#[test]
fn review_a_delete_hands_on_beside_a_source_whose_body_is_gone() {
    let (doc, _, [x, ..]) = stranded_union();
    let (_, resolver) = start();
    let at = doc.operation_of(x).unwrap();
    let done = Press::Splice(at).on(&doc, &resolver).map(|_| ());
    assert_eq!(done, Ok(()));
}

/// `union(x, y, bracket, second)`, the bodies the two sources read deleted
/// by the document's own delete.
fn stranded_union() -> (ProfileDoc, RecipeNodeId, [VarId; 4]) {
    let doc = ProfileDoc::empty_derived("rv-10194-union", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, x) = fixture::stood_in(doc, a, a);
    let (doc, y) = fixture::stood_in(doc, a, a);
    let (doc, b1) = fixture::stood_in(doc, a, a);
    let (doc, b2) = fixture::stood_in(doc, a, a);
    let (doc, bracket) = declare(doc, "bracket", VarDecl::source(Operand::Node(b1)));
    let (doc, second) = declare(doc, "second", VarDecl::source(Operand::Node(b2)));
    let [x, y] = [x, y].map(|n| out(&doc, n));
    let held = [x, y, bracket, second];
    let (doc, union) = step(
        doc,
        insert(Node::Union {
            members: Bodies::spelled(held.iter().map(|&v| Operand::Var(v).into()).collect()),
        }),
    );
    let doc = [b1, b2]
        .into_iter()
        .fold(doc, |doc, id| step(doc, Edit::DeleteNode { id }).0);
    (doc, union.unwrap(), held)
}

/// **A live read is never refused as gone**: a source of a source, a
/// member of a live row through one, an instance, a body in a named space
/// and a source of a copy whose own body is gone.
#[test]
fn review_a_live_read_is_placed() {
    let (doc, _) = start();
    let part = doc_node(&doc, |n| matches!(n, Node::InstantiatePart { .. }));
    let (doc, _) = declare(doc, "part", VarDecl::source(Operand::Node(part)));
    let place = |doc: &ProfileDoc, read: Read| {
        doc.apply(&insert(stood(read)), Tol::witness())
            .map(|a| a.doc)
            .map_err(|e| e.to_string())
    };
    for text in ["bracket", "spare", "one", "copied", "part"] {
        let read = Read::plain(Operand::Name(name(text)));
        assert_eq!(place(&doc, read).map(|_| ()), Ok(()), "{text}");
    }
    let member = Read::indexed(Operand::Name(name("grid")), vec![Formula::count(0)]);
    assert_eq!(place(&doc, member).map(|_| ()), Ok(()), "grid[0]");
    // The copy that `copied` reads is stranded, and still there to read.
    let copy = doc.operation_of(doc.var_named("copied").unwrap()).unwrap();
    let body = doc
        .operation_of(doc.through_sources(doc.copied_read(copy).unwrap()).read)
        .unwrap();
    let doc = step(doc, Edit::DeleteNode { id: body }).0;
    let read = Read::plain(Operand::Name(name("copied")));
    assert_eq!(place(&doc, read).map(|_| ()), Ok(()), "a stranded copy");
}

/// **What the refusal says to do works, for every source it names**: a
/// named one, one that reads it, a pattern's, and an unnamed one by its id.
#[test]
fn review_the_recourse_works_for_every_source() {
    let doc = ProfileDoc::empty_derived("rv-10194-recourse", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = fixture::row(doc, a, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let (doc, bracket) = declare(doc, "bracket", VarDecl::source(Operand::Node(a)));
    let (doc, spare) = declare(doc, "spare", VarDecl::source(Operand::Var(bracket)));
    let (doc, grid) = declare(doc, "grid", VarDecl::source(Operand::Node(row)));
    let (doc, copy) = step(doc, insert(stood(Operand::Node(a))));
    let unnamed = doc.copied_read(copy.unwrap()).unwrap();
    let doc = [a, row]
        .into_iter()
        .fold(doc, |doc, id| step(doc, Edit::DeleteNode { id }).0);
    let place = |doc: &ProfileDoc, var: VarId| {
        doc.apply(&insert(stood(Operand::Var(var))), Tol::witness())
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    for (what, var) in [
        ("bracket", bracket),
        ("spare", spare),
        ("grid", grid),
        ("unnamed", unnamed),
    ] {
        let said = place(&doc, var).unwrap_err();
        println!("{what}: {said}");
        assert!(
            said.contains("no longer in this document"),
            "{what}: {said}"
        );
        let mended = step(
            doc.clone(),
            Edit::DefineVar {
                var: var.into(),
                def: VarDecl::source(Operand::Node(b)),
                fresh: Vec::new(),
            },
        )
        .0;
        let mended = match what {
            "unnamed" => {
                step(
                    mended,
                    Edit::RenameVar {
                        var: var.into(),
                        name: Some(name("mended")),
                    },
                )
                .0
            }
            _ => mended,
        };
        assert_eq!(place(&mended, var), Ok(()), "{what}");
    }
    let product = doc.apply(
        &Edit::SetProduct {
            product: Some(Operand::Var(bracket)),
        },
        Tol::witness(),
    );
    println!("product: {}", product.map(|_| ()).unwrap_err());
}

fn doc_node(doc: &ProfileDoc, is: impl Fn(&Node<ProfileProgram>) -> bool) -> RecipeNodeId {
    doc.ids()
        .iter()
        .copied()
        .find(|&id| doc.node(id).is_some_and(&is))
        .expect("one")
}

fn evaluated(
    doc: &ProfileDoc,
    resolver: Option<&std::sync::Arc<dyn editor_core::PartResolver>>,
) -> editor_core::Evaluation<f64> {
    editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions {
            resolver: resolver.cloned(),
            ..Default::default()
        },
        Tol::witness(),
    )
}

/// The nodes that read a body that is gone and evaluate all the same.
fn let_through(
    doc: &ProfileDoc,
    resolver: &std::sync::Arc<dyn editor_core::PartResolver>,
) -> (usize, Vec<String>) {
    let ev = evaluated(doc, Some(resolver));
    let mut read = 0;
    let passed = doc
        .ids()
        .iter()
        .copied()
        .filter(|&id| {
            let node = doc.node(id).unwrap();
            // What the node spells, read off its own words and not off
            // `operand_rows`, which evaluation asks.
            let text = format!("{:?}", node.authored(doc));
            let dead = doc.var_ids().into_iter().any(|v| {
                doc.source(v).is_some()
                    && doc.unresolved_read(v).is_some()
                    && (text.contains(&format!("{v:?}"))
                        || doc
                            .var_name(v)
                            .is_some_and(|n| text.contains(&format!("{n:?}"))))
            });
            read += usize::from(dead);
            dead && ev.usable(id).is_ok()
        })
        .map(|id| {
            format!("{:?}", doc.node(id).unwrap().authored(doc))
                .chars()
                .take(60)
                .collect()
        })
        .collect();
    (read, passed)
}

/// **Evaluation says the read a person wrote**: a source or a member by
/// its name; and where nothing read has a name left, that a body or a
/// source was deleted, by no id. The body `dropped` read still stands
/// when `dropped` is deleted, so no sentence may say that it is gone.
#[test]
fn review_evaluation_says_what_the_seat_reads() {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("rv-10194-words", tol);
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, live) = fixture::stood_in(doc, a, a);
    let (doc, held) = fixture::stood_in(doc, a, a);
    let (doc, _, row) = fixture::row(doc, a, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let (doc, bracket) = declare(doc, "bracket", VarDecl::source(Operand::Node(held)));
    let (doc, spare) = declare(doc, "spare", VarDecl::source(Operand::Var(bracket)));
    let (doc, dropped) = declare(doc, "dropped", VarDecl::source(Operand::Node(live)));
    let (doc, grid) = declare(doc, "grid", VarDecl::source(Operand::Node(row)));
    let (doc, copy) = step(doc, insert(stood(Operand::Node(live))));
    let copy = copy.unwrap();
    let anon = doc.copied_read(copy).unwrap();
    let doc = step(
        doc,
        Edit::DefineVar {
            var: anon.into(),
            def: VarDecl::source(Operand::Var(bracket)),
            fresh: Vec::new(),
        },
    )
    .0;
    assert!(doc.var_name(anon).is_none());
    let member = || Read::indexed(Operand::Var(grid), vec![Formula::count(0)]);
    let mut doc = doc;
    let mut at = Vec::new();
    for (what, read) in [
        ("source", Read::plain(Operand::Var(bracket))),
        ("source of a source", Read::plain(Operand::Var(spare))),
        ("deleted source", Read::plain(Operand::Var(dropped))),
        ("member of a named pattern", member()),
        (
            "member of a pattern",
            Read::indexed(Operand::Node(row), vec![Formula::count(0)]),
        ),
        ("a node itself", Read::plain(Operand::Node(held))),
    ] {
        let (next, id) = step(
            doc,
            insert(Node::Union {
                members: Bodies::spelled(vec![Operand::Node(live).into(), read]),
            }),
        );
        doc = next;
        at.push((what, id.unwrap()));
    }
    let (next, placed) = step(
        doc,
        insert(Node::place(
            member(),
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        )),
    );
    doc = next;
    at.push(("a placement of a member", placed.unwrap()));
    at.push(("an unnamed source of a named one", copy));
    let doc = step(
        doc,
        Edit::DeleteVar {
            var: dropped.into(),
        },
    )
    .0;
    let doc = step(doc, Edit::DeleteNode { id: row }).0;
    let doc = step(doc, Edit::DeleteNode { id: held }).0;
    let ev = evaluated(&doc, None);
    let unnamed = "a body or a source that was deleted";
    for (what, id) in at {
        let said = ev
            .node_error(id)
            .unwrap_or_else(|| panic!("{what}: let through"))
            .spoken(&doc, &ev)
            .to_string();
        let reads = match what {
            "source" => "bracket, which",
            "source of a source" => "spare, which",
            "member of a named pattern" | "a placement of a member" => "grid, which",
            _ => unnamed,
        };
        assert!(
            said.contains(&format!(" reads {reads}")),
            "{what} is said as what the seat reads: {said}"
        );
        assert!(!said.contains('#'), "{what} is said by no id: {said}");
    }
    assert!(doc.node(live).is_some(), "the body `dropped` read stands");
}
