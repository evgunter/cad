//! **The delete gesture, met by what is built further on** (DM6,
//! `crates/editor-core/REFERENCES.md`): each reader of the deleted node
//! reads what the node continued, at every seat, and a name that the node
//! carried returns to what it carried wherever a later selection holds it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, ang, len};
use editor_core::{
    Bodies, BodyRead, DocEdit, EvalOptions, Node, Operand, OperandSlot, ProfileDoc, RecipeNodeId,
    RoleSeg, SlotId, SlotValue, StableName, pose::RoleRead,
};
use geom_core::Tol;

/// `node` deleted by the gesture.
fn deleted(doc: &ProfileDoc, node: RecipeNodeId) -> ProfileDoc {
    let plan = editor_core::continuation::splice(doc, node)
        .expect("the delete splices")
        .expect("the node is live");
    let mut run = editor_core::Recording::start(doc, Tol::witness());
    plan.apply(&mut run).expect("the plan applies");
    run.finish().expect("the action finishes").doc
}

/// The faces and the volume of `node`'s body, or why it has none.
fn built(doc: &ProfileDoc, node: RecipeNodeId, opts: &EvalOptions) -> Result<(usize, f64), String> {
    let ev = fixture::run(doc, opts);
    let value = ev
        .usable(node)
        .map_err(|_| format!("{:?}", ev.node_error(node).map(|e| &e.kind)))?;
    let body = value.payload.output_body(0).expect("a body").body();
    let finished = topo::test_support::finished("the body", body.clone(), Tol::witness());
    let volume = topo::test_support::pinned_volume("the body", &finished, Tol::witness()).volume;
    Ok((body.faces().count(), volume))
}

// ---- A chain, a feature at a time ----

/// A document in the making: a block `[0,4] × [0,3] × [0,2]` and the body
/// that the chain on it ends in.
#[derive(Clone)]
struct Chain {
    doc: ProfileDoc,
    block: RecipeNodeId,
    /// What the planes are read off and the tools stand beside: the block,
    /// or for a placed part's a copy of the document's own.
    beside: RecipeNodeId,
    end: Operand,
    opts: EvalOptions,
}

/// What one step of a chain does to the body that it ends in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// The block's upright edge at this corner, blended.
    Chamfer(usize),
    Fillet(usize),
    Shell,
    Draft,
    /// A box through the body.
    Cut,
    /// A slot across the middle of the block's top front edge.
    Notch,
    /// One of the pieces of that edge, blended.
    Piece,
    /// The half that holds the block's far corner.
    Split,
    Mirror,
    Place,
    /// Beside a boss on the block's top, or a box that holds it all.
    Union,
    Intersect,
    Assemble,
}

impl Chain {
    fn new() -> Self {
        let doc = ProfileDoc::empty_derived("delete-hands-over", Tol::witness());
        let (doc, block) = block(doc, (0.0, 4.0), (0.0, 3.0), 2.0);
        Self {
            doc,
            block,
            beside: block,
            end: Operand::output(block, 0),
            opts: EvalOptions::default(),
        }
    }

    /// The block as a part's, placed in a document that draws the same one.
    fn placed() -> Self {
        let drawn = |id: &str| {
            let doc = ProfileDoc::empty_derived(id, Tol::witness());
            let (doc, block) = block(doc, (0.0, 4.0), (0.0, 3.0), 2.0);
            let (doc, stood) = fixture::insert(doc, fixture::stood(block));
            let product = Some(Operand::Node(stood));
            let doc = doc.apply(&DocEdit::SetProduct { product }, Tol::witness());
            (doc.expect("applies").doc, block, stood)
        };
        let mut store = PartStore::new();
        let part = store.insert(drawn("delete-hands-over-part").0, Tol::witness());
        let (host, block, beside) = drawn("delete-hands-over-host");
        let (doc, copy) = fixture::insert(host, fixture::mated_instance(part));
        Self {
            doc,
            block,
            beside,
            end: Operand::output(copy, 0),
            opts: with_resolver(store),
        }
    }

    fn insert(&mut self, node: editor_core::AuthoredNode) -> RecipeNodeId {
        let (doc, id) = fixture::insert(self.doc.clone(), node);
        self.doc = doc;
        id
    }

    /// A box in the block's space.
    fn bar(&mut self, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> RecipeNodeId {
        let (doc, bar) = block(self.doc.clone(), x, y, z.1 - z.0);
        let (doc, placed) = fixture::slid(doc, self.beside, bar, [0.0, 0.0, z.0]);
        self.doc = doc;
        placed
    }

    /// The end's names that `wanted` answers for, of what each names once
    /// what carried it in is taken off, and the qualifiers left.
    fn named(&self, wanted: impl Fn(&StableName, &[RoleSeg]) -> bool) -> Vec<StableName> {
        let ev = fixture::run(&self.doc, &self.opts);
        let var = match &self.end {
            Operand::Output { node, port } => self.doc.output(*node, *port).unwrap(),
            other => panic!("{other:?}"),
        };
        let table = ev.table(var).unwrap_or_else(|| {
            let node = self.doc.operation_of(var).unwrap();
            panic!(
                "the chain builds: {:?}",
                ev.node_error(node).map(|e| &e.kind)
            )
        });
        let names = table.iter().map(|(name, _)| name).filter(|name| {
            let mut at: &StableName = name;
            let mut pieces: &[RoleSeg] = &[];
            while let [
                RoleSeg::From { of, .. } | RoleSeg::Copy(of) | RoleSeg::Member { of, .. },
                rest @ ..,
            ] = at.path.as_slice()
            {
                at = of.name();
                pieces = if rest.is_empty() { pieces } else { rest };
            }
            match at
                .path
                .iter()
                .position(|seg| matches!(seg, RoleSeg::Fragment(_)))
            {
                Some(cut) => {
                    let whole = StableName {
                        path: at.path[..cut].to_vec(),
                        ..(*at).clone()
                    };
                    wanted(&whole, &at.path[cut..])
                }
                None => wanted(at, pieces),
            }
        });
        names.cloned().collect()
    }

    /// The end's name for the block's `of`, whole.
    fn name(&self, of: &StableName) -> StableName {
        let mut found = self.named(|whole, pieces| whole == of && pieces.is_empty());
        assert_eq!(found.len(), 1, "the end keeps it once: {found:?}");
        found.remove(0)
    }

    /// The block's upright edge at `corner`.
    fn upright(&self, corner: usize) -> StableName {
        self.name(&fixture::prism_edges(&self.doc, self.block, 4)[3 * corner + 2])
    }

    fn cap(&self) -> StableName {
        fixture::fname(self.block, RoleSeg::Cap(editor_core::CapEnd::Start))
    }

    /// Puts `step` on the end, and answers the node a person deletes to
    /// take it out again. `at` keeps what two steps add apart.
    fn put(&mut self, step: Step, at: f64) -> RecipeNodeId {
        let read = BodyRead::plain(self.end.clone());
        let (x, y) = ((at, at + 0.5), (1.0, 2.0));
        let boss = (1.0, 3.0);
        let (node, gone) = match step {
            Step::Chamfer(corner) => {
                let edge = self.upright(corner);
                (Node::chamfer(read, len(0.25), vec![edge]), None)
            }
            Step::Fillet(corner) => {
                let edge = self.upright(corner);
                (Node::fillet(read, len(0.25), vec![edge]), None)
            }
            Step::Shell => {
                let open = self.name(&self.cap());
                (Node::shell(read, len(0.5), vec![open]), None)
            }
            Step::Draft => {
                let wall = fixture::fname(self.block, fixture::wall(&self.doc, self.block, 3));
                let wall = self.name(&wall);
                let base = Operand::select(Operand::output(self.beside, 0), vec![self.cap()]);
                let up = Operand::select(
                    Operand::output(self.beside, 0),
                    vec![fixture::prism_edges(&self.doc, self.block, 4)[2].clone()],
                );
                let neutral = fixture::plane(base);
                (
                    Node::draft(read, vec![wall], neutral, fixture::axis(up), ang(0.03)),
                    None,
                )
            }
            Step::Cut => {
                let tool = self.bar(x, y, (-1.0, 4.0));
                (
                    Node::Subtract {
                        from: read,
                        tool: Bodies::spelled(vec![tool.into()]),
                    },
                    Some(tool),
                )
            }
            Step::Notch => {
                let tool = self.bar((1.5, 2.5), (-1.0, 0.5), (-1.0, 4.0));
                let node = Node::Subtract {
                    from: read,
                    tool: Bodies::spelled(vec![tool.into()]),
                };
                (node, Some(tool))
            }
            Step::Piece => {
                let front = fixture::prism_edges(&self.doc, self.block, 4)[1].clone();
                let piece = self.named(|whole, pieces| *whole == front && !pieces.is_empty());
                (Node::chamfer(read, len(0.25), piece[..1].to_vec()), None)
            }
            Step::Split => {
                let plane =
                    fixture::plane_on(&self.doc, self.beside, [2.1, 0.0, 0.0], [1.0, 0.0, 0.0]);
                (
                    Node::Split {
                        target: read,
                        tool: plane,
                    },
                    None,
                )
            }
            Step::Mirror => {
                let wall = fixture::fname(self.block, fixture::wall(&self.doc, self.block, 1));
                let wall = Operand::select(Operand::output(self.beside, 0), vec![wall]);
                (
                    Node::Mirror {
                        body: read,
                        plane: RoleRead::plain(fixture::plane(wall)),
                    },
                    None,
                )
            }
            Step::Place => (fixture::stood(read), None),
            Step::Union => {
                let other = self.bar(x, y, boss);
                let members = Bodies::spelled(vec![read, other.into()]);
                (Node::Union { members }, Some(other))
            }
            Step::Intersect => {
                let other = self.bar((-20.0, 20.0), (-20.0, 20.0), (-20.0, 20.0));
                let members = Bodies::spelled(vec![read, other.into()]);
                (Node::Intersect { members }, Some(other))
            }
            Step::Assemble => {
                let other = self.bar(x, (10.0, 11.0), boss);
                let members = Bodies::spelled(vec![read, other.into()]);
                (Node::Assemble { members }, Some(other))
            }
        };
        let made = self.insert(node);
        self.end = Operand::output(made, 0);
        gone.unwrap_or(made)
    }
}

/// `gone`, then `next`, then a chamfer of the block's far upright edge as the
/// end names it: `gone` deleted, against the chain that never had it.
fn returns(on: fn() -> Chain, gone: Step, next: &[Step]) -> Result<(), String> {
    let chain = |gone: Option<Step>| {
        let mut chain = on();
        let gone = gone.map(|step| chain.put(step, 1.1));
        for (i, &step) in next.iter().enumerate() {
            chain.put(step, 2.5 + 0.6 * f64::from(u32::try_from(i).unwrap()));
        }
        let last = chain.put(Step::Chamfer(2), 0.0);
        (chain, gone, last)
    };
    let what = format!("{gone:?} below {next:?}");
    let (with, taken, last) = chain(Some(gone));
    built(&with.doc, last, &with.opts).unwrap_or_else(|e| panic!("{what} builds: {e}"));
    let after = built(&deleted(&with.doc, taken.unwrap()), last, &with.opts);
    let (without, _, last) = chain(None);
    let without = built(&without.doc, last, &without.opts);
    agree(&what, &after, &without)
}

/// Whether `after` is the body that `without` is, by its faces and its volume.
fn agree(
    what: &str,
    after: &Result<(usize, f64), String>,
    without: &Result<(usize, f64), String>,
) -> Result<(), String> {
    match (after, without) {
        (Ok(a), Ok(b)) if a.0 == b.0 && (a.1 - b.1).abs() < 1e-9 => Ok(()),
        (_, Err(e)) => panic!("{what}: without it, {e}"),
        _ => Err(format!("{what}: {after:?}, without it {without:?}")),
    }
}

#[track_caller]
fn all_return(on: fn() -> Chain, rows: &[(Step, &[Step])]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|&(gone, next)| returns(on, gone, next).err())
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A name read past the next feature holds when the feature below it is
/// deleted**, where every feature between passes names on.
#[test]
fn a_name_holds_past_a_feature_that_passes_it_on() {
    use Step::{Chamfer, Draft, Mirror};
    all_return(
        Chain::new,
        &[
            (Chamfer(0), &[Chamfer(1)]),
            (Chamfer(0), &[Mirror]),
            (Chamfer(0), &[Draft]),
        ],
    );
}

/// **A gather left with one body hands back the names that it carried**,
/// wherever a later feature reads them.
#[test]
fn a_deleted_gathers_names_return_past_what_reads_it() {
    use Step::{Chamfer, Intersect, Mirror, Union};
    all_return(
        Chain::new,
        &[(Union, &[Chamfer(1)]), (Intersect, &[Mirror])],
    );
}

/// **A gather handed another member carries its names by that member**, and
/// a selection of the gather's follows.
#[test]
fn a_gather_handed_another_body_keeps_the_selections_past_it() {
    use Step::{Chamfer, Draft, Intersect, Union};
    all_return(Chain::new, &[(Chamfer(0), &[Union]), (Draft, &[Intersect])]);
}

/// **A piece keeps its qualifier**: a notch divides the block's front edge
/// above a union, and one of the pieces is blended.
#[test]
fn a_piece_of_what_a_deleted_gather_carried_returns_as_a_piece() {
    all_return(Chain::new, &[(Step::Union, &[Step::Notch, Step::Piece])]);
}

/// **Every feature deleted from below every other**, over the block and over
/// a part's copy of it.
///
/// *Not yet*: a ⊔ below an intersect
/// (`work/doctail/an-assemble-deleted-below-an-intersect-strands-its-names.md`),
/// and a gather over a part's copy, whose names the operation that then comes
/// first over the copy marks
/// (`work/perf/an-instance-marks-the-names-of-its-own-copy.md`).
#[test]
fn every_feature_goes_from_below_every_other() {
    use Step::*;
    let gathers = [Union, Intersect, Assemble];
    let gones = [
        Chamfer(0),
        Fillet(0),
        Shell,
        Draft,
        Cut,
        Union,
        Intersect,
        Assemble,
    ];
    let nexts: [&[Step]; 15] = [
        &[],
        &[Chamfer(1)],
        &[Draft],
        &[Cut],
        &[Split],
        &[Mirror],
        &[Place],
        &[Union],
        &[Intersect],
        &[Assemble],
        &[Union, Mirror],
        &[Chamfer(1), Union],
        &[Union, Intersect],
        &[Union, Place],
        &[Chamfer(1), Union, Cut],
    ];
    let rows = |placed: bool| -> Vec<(Step, &[Step])> {
        gones
            .iter()
            .flat_map(|&gone| nexts.iter().map(move |&next| (gone, next)))
            // No blend carries a fillet's band through a draft.
            .filter(|&row| row != (Fillet(0), &[Draft][..]))
            .filter(|&row| row != (Assemble, &[Intersect][..]))
            .filter(|(gone, _)| !placed || !gathers.contains(gone))
            .collect()
    };
    all_return(Chain::new, &rows(false));
    all_return(Chain::placed, &rows(true));
}

/// **A name that the deleted node minted stays as it is**: it strands, and
/// is no other entity's.
#[test]
fn a_name_that_a_deleted_gather_minted_stays_as_it_is() {
    let mut chain = Chain::new();
    let boss = chain.put(Step::Union, 1.1);
    let Operand::Output { node: union, .. } = chain.end else {
        unreachable!("the end is an output")
    };
    chain.put(Step::Chamfer(1), 0.0);
    let ev = fixture::run(&chain.doc, &chain.opts);
    let foot = (ev.table_at(union).expect("it builds").iter())
        .map(|(name, _)| name)
        .find(|name| {
            name.kind == editor_core::EntityKind::Edge
                && !matches!(name.path.first(), Some(RoleSeg::From { .. }))
        })
        .expect("the union makes the boss's foot")
        .clone();
    let read = BodyRead::plain(chain.end.clone());
    let last = chain.insert(Node::chamfer(read, len(0.1), vec![foot.clone()]));
    let doc = deleted(&chain.doc, boss);
    let held = fixture::selected(&doc, fixture::selection_read(&doc, last));
    assert_eq!(held, [foot]);
}

/// **One pose that reads the deleted union and what stands on it** is handed
/// over in one edit, and the name it holds further on returns once: a split
/// of the block by a wall as a chamfer of the union has it, slid along the
/// same wall's normal as the union has it.
#[test]
fn a_pose_that_reads_a_deleted_gather_and_past_it_is_handed_over() {
    let mut chain = Chain::new();
    let block = Operand::output(chain.block, 0);
    let wall = fixture::fname(chain.block, fixture::wall(&chain.doc, chain.block, 1));
    let boss = chain.put(Step::Union, 1.1);
    let read = |chain: &Chain| {
        RoleRead::plain(fixture::plane(Operand::select(
            chain.end.clone(),
            vec![chain.name(&wall)],
        )))
    };
    let direct = read(&chain);
    chain.put(Step::Chamfer(0), 0.0);
    let slid = editor_core::pose::PoseDef::Slide {
        pose: read(&chain),
        along: RoleRead::through(direct.read, editor_core::pose::PoseRole::Normal),
        by: len(-1.9),
    };
    let split = chain.insert(Node::Split {
        target: block.into(),
        tool: RoleRead::plain(Operand::Pose(Box::new(slid))),
    });
    let ev = fixture::run(&chain.doc, &chain.opts);
    assert!(ev.stand(split).is_ok(), "{:?}", ev.node_error(split));
    let doc = deleted(&chain.doc, boss);
    let ev = fixture::run(&doc, &chain.opts);
    assert!(ev.stand(split).is_ok(), "{:?}", ev.node_error(split));
}

/// **A delete repairs no name but what its own node carried**: a selection
/// that never resolved, by the name that a part's copy has only past an
/// operation, is as it was once some other body is deleted.
#[test]
fn a_delete_leaves_a_name_that_it_did_not_strand() {
    let mut chain = Chain::placed();
    let copy = chain.end.clone();
    chain.put(Step::Chamfer(1), 0.0);
    let past = chain.upright(2);
    let read = BodyRead::plain(copy);
    let held = chain.insert(Node::chamfer(read, len(0.25), vec![past.clone()]));
    let other = chain.bar((8.0, 9.0), (0.0, 1.0), (0.0, 1.0));
    let doc = deleted(&chain.doc, other);
    let names = fixture::selected(&doc, fixture::selection_read(&doc, held));
    assert_eq!(names, [past]);
}

/// **One member of a family handed back** gives its names as the member's
/// own to what reads it alone, itself or through a source, and as that
/// member's to what carries it on.
#[test]
fn a_feature_deleted_from_one_member_gives_its_names_back() {
    /// What stands between the fillet and the last chamfer.
    #[derive(Clone, Copy, Debug)]
    enum Between {
        Nothing,
        Source,
        Chamfer,
        Union,
        Copy,
    }
    use Between::*;
    let axis = editor_core::TargetAxis::X;
    for between in [Nothing, Source, Chamfer, Union, Copy] {
        let build = |filleted: bool| {
            let mut chain = Chain::new();
            let (doc, _, row) = fixture::row(chain.doc.clone(), chain.block, ("k", 2), axis, 10.0);
            chain.doc = doc;
            let edges = fixture::prism_edges(&chain.doc, chain.block, 4);
            let [near, mut next, mut far] = [2, 5, 8].map(|i| edges[i].clone());
            let at = vec![editor_core::Formula::count(0)];
            let mut read = BodyRead::indexed(Operand::Node(row), at);
            let gone = filleted.then(|| {
                let fillet = chain.insert(Node::fillet(read.clone(), len(0.25), vec![near]));
                chain.end = Operand::output(fillet, 0);
                read = chain.end.clone().into();
                next = chain.name(&next);
                far = chain.name(&far);
                fillet
            });
            let first = match between {
                Nothing => {
                    let last = chain.insert(Node::chamfer(read, len(0.25), vec![far]));
                    return (chain, gone, last);
                }
                Source => {
                    let name = editor_core::VarName::new("one").unwrap();
                    let edit = DocEdit::DeclareVar {
                        name: name.clone(),
                        def: editor_core::VarDecl::Source(read),
                    };
                    let applied = chain.doc.apply(&edit, Tol::witness());
                    chain.doc = applied.expect("declares").doc;
                    let read = Operand::Name(name);
                    let last = chain.insert(Node::chamfer(read, len(0.25), vec![far]));
                    return (chain, gone, last);
                }
                Chamfer => Node::chamfer(read, len(0.25), vec![next]),
                Union => {
                    let (doc, bar) = block(chain.doc.clone(), (1.0, 2.0), (1.0, 2.0), 3.0);
                    let (doc, bar) = fixture::stood_in(doc, bar, row);
                    chain.doc = doc;
                    let members = Bodies::spelled(vec![read, bar.into()]);
                    Node::Union { members }
                }
                Copy => fixture::stood(read),
            };
            let first = chain.insert(first);
            chain.end = Operand::output(first, 0);
            let last = chain.put(Step::Chamfer(2), 0.0);
            (chain, gone, last)
        };
        let (with, gone, last) = build(true);
        built(&with.doc, last, &with.opts).expect("it builds");
        let after = built(&deleted(&with.doc, gone.unwrap()), last, &with.opts);
        let (without, _, last) = build(false);
        let without = built(&without.doc, last, &without.opts);
        agree(&format!("{between:?}"), &after, &without).unwrap();
    }
}

// ---- A read and a list in one step ----

/// Reads `node`'s `from` off `body`.
fn repoint(chain: &mut Chain, node: RecipeNodeId, body: RecipeNodeId) {
    let edit = DocEdit::SetParam {
        node,
        slot: SlotId::Operand(OperandSlot::From),
        value: SlotValue::Read(Operand::Node(body)),
        fresh: Vec::new(),
    };
    chain.doc = chain.doc.apply(&edit, Tol::witness()).expect("applies").doc;
}

fn cut(chain: &mut Chain, from: RecipeNodeId, tools: &[RecipeNodeId]) -> RecipeNodeId {
    chain.insert(Node::Subtract {
        from: Operand::Node(from).into(),
        tool: Bodies::spelled(tools.iter().map(|&t| Operand::Node(t).into()).collect()),
    })
}

/// A block with four holes in a row, a cut each: the chain, its tools and
/// its cuts.
fn holes() -> (Chain, [RecipeNodeId; 4], [RecipeNodeId; 4]) {
    let mut chain = Chain::new();
    let tools = [0.4, 1.2, 2.0, 2.8].map(|x| chain.bar((x, x + 0.4), (1.0, 2.0), (-1.0, 4.0)));
    let mut body = chain.block;
    let cuts = tools.map(|tool| {
        body = cut(&mut chain, body, &[tool]);
        body
    });
    (chain, tools, cuts)
}

/// The block less `n` of its holes' boxes, by faces and volume.
fn with_holes(n: usize) -> (usize, f64) {
    (6 + 4 * n, 24.0 - 0.8 * f64::from(u32::try_from(n).unwrap()))
}

#[track_caller]
fn is_with_holes(doc: &ProfileDoc, node: RecipeNodeId, n: usize) {
    let (faces, volume) = built(doc, node, &EvalOptions::default()).expect("it builds");
    let want = with_holes(n);
    assert_eq!(faces, want.0);
    assert!((volume - want.1).abs() < 1e-9, "{volume}, not {}", want.1);
}

/// **A cut in the middle of a chain goes with its tool, and the next cut
/// cuts what it cut.** The next one's tools are a written-out list that
/// loses nothing, and its `from` is rewritten.
#[test]
fn a_middle_cut_deleted_on_its_tool_leaves_a_chain_that_builds() {
    let (chain, tools, cuts) = holes();
    let doc = deleted(&chain.doc, tools[1]);
    assert!(doc.node(cuts[1]).is_none(), "the cut goes with its tool");
    is_with_holes(&doc, cuts[3], 3);
}

/// **A fillet put into the chain and deleted leaves the document's nodes
/// as they were.**
#[test]
fn a_fillet_put_into_a_chain_and_deleted_leaves_it_as_it_was() {
    let (mut chain, _, cuts) = holes();
    let was = chain.doc.clone();
    let edge = fixture::prism_edges(&chain.doc, chain.block, 4)[2].clone();
    let fillet = chain.insert(Node::fillet(Operand::Node(cuts[1]), len(0.25), vec![edge]));
    repoint(&mut chain, cuts[2], fillet);
    let doc = deleted(&chain.doc, fillet);
    assert_eq!(doc.ids(), was.ids());
    for id in was.ids() {
        assert_eq!(doc.node(id), was.node(id), "{id}");
    }
    is_with_holes(&doc, cuts[3], 4);
}

/// **A cut that loses a tool and has its `from` rewritten gets both**: one
/// tool cuts alone, and again beside another in the cut after it.
#[test]
fn a_cut_that_loses_a_tool_and_what_it_cuts_gets_both_edits() {
    let mut chain = Chain::new();
    let block = chain.block;
    let both = chain.bar((0.4, 0.8), (1.0, 2.0), (-1.0, 4.0));
    let other = chain.bar((1.2, 1.6), (1.0, 2.0), (-1.0, 4.0));
    let first = cut(&mut chain, block, &[both]);
    let second = cut(&mut chain, first, &[both, other]);
    is_with_holes(&chain.doc, second, 2);
    let doc = deleted(&chain.doc, both);
    assert!(doc.node(first).is_none());
    is_with_holes(&doc, second, 1);
}
