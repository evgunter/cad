//! **The delete gesture, met by what is built further on** (DM6,
//! `crates/editor-core/REFERENCES.md`): each reader of the deleted node
//! reads what the node continued, at every seat, and a name that the node
//! carried returns to what it carried wherever a later selection holds it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/editor-core/src/continuation.rs",
    "crates/editor-core/src/names/",
    "crates/editor-core/tests/blocks/",
    "crates/editor-core/tests/fixture/",
];

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::blocks::block;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, ang, len};
use editor_core::names::{EntityKey, Entry};
use editor_core::{
    Bodies, BodyRead, DocEdit, EntityKind, EvalOptions, Evaluation, Maintenance, NameTable, Node,
    Operand, OperandSlot, ProfileDoc, RecipeNodeId, RoleSeg, SlotId, SlotValue, StableName, Took,
    VarId, pose::RoleRead,
};
use geom_core::Tol;

/// `node` deleted by the gesture, and what it reported: `None` where a member
/// of a family would land where no edit writes one.
///
/// # Errors
///
/// The door that refused.
fn try_deleted(
    doc: &ProfileDoc,
    node: RecipeNodeId,
) -> Option<Result<(ProfileDoc, Vec<Maintenance>), String>> {
    let plan = editor_core::continuation::splice(doc, node)
        .ok()?
        .expect("the node is live");
    let mut run = editor_core::Recording::start(doc, Tol::witness());
    let applied = plan.apply(&mut run).and_then(|()| run.finish());
    Some(
        applied
            .map(|r| (r.doc, r.maintenance))
            .map_err(|e| format!("{e}")),
    )
}

/// `node` deleted by the gesture.
fn deleted(doc: &ProfileDoc, node: RecipeNodeId) -> ProfileDoc {
    let done = try_deleted(doc, node).expect("the delete splices");
    done.expect("the plan applies").0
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

/// A shell's one open face.
fn opened(face: StableName) -> Option<topo::Opening<topo::OpenFaces<StableName>>> {
    Some(topo::Opening {
        faces: [face].into(),
        mode: topo::OpeningMode::Flat,
    })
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
                RoleSeg::From { of, .. } | RoleSeg::OfPart(of) | RoleSeg::Member { of, .. },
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
        let start = editor_core::CapEnd::Start;
        let cap = editor_core::test_support::cap_role(&self.doc, self.block, start, Tol::witness());
        fixture::fname(self.block, cap)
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
                (Node::shell(read, len(0.5), opened(open)), None)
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
/// (`work/doctail/an-assemble-deleted-below-an-intersect-strands-its-names.md`).
#[test]
fn every_feature_goes_from_below_every_other() {
    use Step::*;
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
    let rows: Vec<(Step, &[Step])> = gones
        .iter()
        .flat_map(|&gone| nexts.iter().map(move |&next| (gone, next)))
        // No blend carries a fillet's band through a draft.
        .filter(|&row| row != (Fillet(0), &[Draft][..]))
        .filter(|&row| row != (Assemble, &[Intersect][..]))
        .collect();
    all_return(Chain::new, &rows);
    all_return(Chain::placed, &rows);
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
            name.kind == EntityKind::Edge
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

/// **A delete neither rewrites nor reports a name that it did not strand**: a
/// selection in a bevelled block of an edge of another body, which never
/// resolved there, is as it was once the bevel is deleted.
#[test]
fn a_delete_leaves_a_name_that_it_did_not_strand() {
    let mut chain = Chain::new();
    chain.boss();
    let edge = fixture::prism_edges(&chain.doc, chain.boss_extrude(), 4)[1].clone();
    let bevel = chain.bevel(0);
    let held = chain.insert(Node::chamfer(read(bevel), len(0.1), vec![edge.clone()]));
    built(&chain.doc, bevel, &chain.opts).expect("the bevel builds");
    built(&chain.doc, held, &chain.opts).expect_err("the edge is not the block's");
    let (doc, said) = try_deleted(&chain.doc, bevel).unwrap().expect("it applies");
    let names = fixture::selected(&doc, fixture::selection_read(&doc, held));
    assert_eq!(names, [edge]);
    let lost: Vec<_> = said.iter().filter_map(Maintenance::stranded_name).collect();
    assert!(lost.is_empty(), "{lost:?}");
}

/// **A delete says each selection that it loses once** (DM7), however many of
/// its edits take the name: on a union of two and of three, an edge of a boss
/// and the seam at its foot, each held past a bevel of the union, and the
/// boss deleted by its placement, its extrude or its profile. Each is said by
/// the delete of a node where there is one to say, which names what went.
#[test]
fn a_delete_says_each_lost_selection_once() {
    let mut wrong = Vec::new();
    for three in [false, true] {
        let mut c = Chain::new();
        let boss = c.boss();
        let drawn = c.boss_extrude();
        let is_profile = |id: &RecipeNodeId| matches!(c.doc.node(*id), Some(Node::Profile(_)));
        let profile = c.doc.upstream(drawn).into_iter().find(is_profile).unwrap();
        let mut members = vec![c.block, boss];
        if three {
            members.push(c.bar((3.0, 3.5), (1.0, 2.0), (1.0, 3.0)));
        }
        let union = c.unite(&members);
        let of_boss = c.name(&fixture::prism_edges(&c.doc, drawn, 4)[1]);
        let ev = fixture::run(&c.doc, &c.opts);
        let is_foot = |name: &StableName| {
            whole_seam(name) && format!("{name:?}").contains(&format!("{drawn:?}"))
        };
        let table = ev.table_at(union).unwrap();
        let foot = (table.iter().map(|(name, _)| name))
            .find(|name| name.kind == EntityKind::Edge && is_foot(name))
            .unwrap()
            .clone();
        let bevel = c.bevel(2);
        for name in [&of_boss, &foot] {
            c.insert(Node::chamfer(read(bevel), len(0.05), vec![name.clone()]));
        }
        for (what, target) in [
            ("placement", boss),
            ("extrude", drawn),
            ("profile", profile),
        ] {
            let (_, said) = try_deleted(&c.doc, target).unwrap().expect("it applies");
            let lost: Vec<_> = said.iter().filter_map(Maintenance::stranded_name).collect();
            let by_reach = |row: &Maintenance| {
                matches!(
                    row,
                    Maintenance::StrandedSelection {
                        took: Took::Reach,
                        ..
                    }
                )
            };
            if lost.len() != 2 || lost[0] == lost[1] || said.iter().any(by_reach) {
                let rows = lost.len();
                wrong.push(format!("three {three}, the {what}: {rows} rows, {said:#?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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
        Mirror,
        Split,
        Cut,
    }
    use Between::*;
    let axis = editor_core::TargetAxis::X;
    for between in [Nothing, Source, Chamfer, Union, Copy, Mirror, Split, Cut] {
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
                Mirror | Split => {
                    let at = vec![editor_core::Formula::count(0)];
                    let wall = fixture::wall(&chain.doc, chain.block, 1);
                    let plane = RoleRead::plain(fixture::plane(Operand::Select {
                        body: Box::new(BodyRead::indexed(Operand::Node(row), at)),
                        names: vec![fixture::fname(chain.block, wall)],
                    }));
                    if matches!(between, Mirror) {
                        Node::Mirror { body: read, plane }
                    } else {
                        let normal = editor_core::pose::PoseRole::Normal;
                        let slid = editor_core::pose::PoseDef::Slide {
                            along: RoleRead::through(plane.read.clone(), normal),
                            pose: plane,
                            by: len(-1.9),
                        };
                        Node::Split {
                            target: read,
                            tool: RoleRead::plain(Operand::Pose(Box::new(slid))),
                        }
                    }
                }
                Cut => {
                    let (doc, bar) = block(chain.doc.clone(), (1.0, 2.0), (1.0, 2.0), 3.0);
                    let (doc, bar) = fixture::stood_in(doc, bar, row);
                    chain.doc = doc;
                    Node::Subtract {
                        from: read,
                        tool: Bodies::spelled(vec![bar.into()]),
                    }
                }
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
        value: SlotValue::Read(Operand::Node(body).into()),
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

// ---- Every name, by where its entity stands ----

/// Where an entity stands: the corners of a face, or the ends of an edge, in
/// space, to a micron.
type Place = Vec<[i64; 3]>;

fn places(ev: &Evaluation<f64>, var: VarId, table: &NameTable) -> BTreeMap<EntityKey, Place> {
    let Ok(Ok(framed)) = ev.read_body(var, 0) else {
        return BTreeMap::new();
    };
    let body = fixture::in_space(framed);
    let at = |p: geom_core::Point3<f64>| p.to_array().map(|x| (x * 1e6).round() as i64);
    let points: BTreeMap<_, _> = body.vertex_points().map(|(v, p)| (v, at(p))).collect();
    let mut corners: BTreeMap<EntityKey, Place> = BTreeMap::new();
    for (&v, &p) in &points {
        for face in body.faces_of_vertex(v).unwrap_or_default() {
            corners.entry(EntityKey::Face(face)).or_default().push(p);
        }
    }
    let mut out = BTreeMap::new();
    for (_, entry) in table.iter() {
        let Entry::Unique(entity) = entry else {
            continue;
        };
        let mut place = match entity.key {
            EntityKey::Face(_) => corners.get(&entity.key).cloned().unwrap_or_default(),
            EntityKey::Edge(edge) => {
                let (a, b) = body.edge_vertices(edge).expect("a live edge");
                vec![points[&a], points[&b]]
            }
            EntityKey::Vertex(_) | EntityKey::Body => continue,
        };
        place.sort_unstable();
        out.insert(entity.key, place);
    }
    out
}

/// Whether `name` is the whole seam of two faces, whatever carried it in.
fn whole_seam(name: &StableName) -> bool {
    match name.path.as_slice() {
        [RoleSeg::Seam { .. }] => true,
        [RoleSeg::From { of, .. } | RoleSeg::Member { of, .. }] => whole_seam(of.name()),
        _ => false,
    }
}

/// Whether `now` is where an entity named as `was` may stand: a face anywhere
/// in `was`'s plane, a `seam` anywhere on its line, and any other edge on its
/// line and over a part of it. A name says what made the entity (names
/// README, N1), a face's the wall or the cap that it is of and a seam's the
/// two faces that meet there, and with a body gone that trimmed them they can
/// stand on another area of that plane, or another stretch of that line. So
/// this does not tell a face from another of its plane.
fn same_carrier(was: &Place, now: &Place, seam: bool) -> bool {
    let f = |p: [i64; 3]| p.map(|x| x as f64 / 1e6);
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let size = |a: [f64; 3]| dot(a, a).sqrt();
    if let ([a, b], [c, d]) = (was.as_slice(), now.as_slice()) {
        let (from, along) = (f(*a), sub(f(*b), f(*a)));
        let [c, d] = [c, d].map(|&p| sub(f(p), from));
        let [s, t] = [c, d].map(|p| dot(along, p) / dot(along, along));
        return size(cross(along, c)) < 1e-4
            && size(cross(along, d)) < 1e-4
            && (seam || s.max(t) > 1e-6 && s.min(t) < 1.0 - 1e-6);
    }
    let Some(&from) = was.first() else {
        return false;
    };
    let spokes: Vec<_> = was.iter().map(|&p| sub(f(p), f(from))).collect();
    let normal = (spokes.iter())
        .flat_map(|&a| spokes.iter().map(move |&b| cross(a, b)))
        .fold([0.0; 3], |n, m| if size(m) > size(n) { m } else { n });
    now.iter()
        .all(|&p| dot(normal, sub(f(p), f(from))).abs() < 1e-3)
}

/// What became of the names that a delete's readers held.
#[derive(Default, Debug)]
struct Names {
    /// Those that denote their entity, or one that stands where
    /// [`same_carrier`] accepts it.
    held: usize,
    /// Those whose entity went, and that resolve to nothing.
    lost: usize,
    /// Those that resolve to nothing though the entity stands, and spell a
    /// deleted node, which told it or its piece.
    told: usize,
    /// Those that resolve to nothing though the entity stands, and spell no
    /// deleted node.
    missed: Vec<String>,
    /// The faults, each of one of three sorts: a name that denotes an entity
    /// somewhere else; a name that was rewritten and still spells a deleted
    /// node; and a name that spells a deleted node and is not in the report.
    wrong: Vec<String>,
}

/// **Every named face and edge of every body that `target` is upstream of,
/// each held by a selection of its own, and `target` deleted.** Each name is
/// told by where its entity stood before and stands after
/// ([`same_carrier`]), and one that still
/// spells a deleted node has to be as it was and in the delete's report.
///
/// # Errors
///
/// The door that refused the delete.
fn every_name(doc: &ProfileDoc, opts: &EvalOptions, target: RecipeNodeId) -> Result<Names, String> {
    let mut names = Names::default();
    let before = fixture::run(doc, opts);
    let mut below = BTreeSet::from([target]);
    loop {
        let reads = |id: &RecipeNodeId| doc.upstream(*id).iter().any(|at| below.contains(at));
        let more: Vec<_> = (doc.ids().into_iter())
            .filter(|id| !below.contains(id) && reads(id))
            .collect();
        if more.is_empty() {
            break;
        }
        below.extend(more);
    }
    let mut holding = doc.clone();
    let mut held = Vec::new();
    for id in doc.ids().into_iter().filter(|id| below.contains(id)) {
        for (port, var) in (0u8..).zip(doc.outputs(id)) {
            let one_body = matches!(before.read_body(var, 0), Ok(Ok(_)))
                && !matches!(before.read_body(var, 1), Ok(Ok(_)));
            let Some(table) = before.table(var).filter(|_| one_body) else {
                continue;
            };
            for (name, entry) in table.iter() {
                let read = BodyRead::plain(Operand::output(id, port));
                let held_by = match (name.kind, entry) {
                    (EntityKind::Edge, Entry::Unique(_)) => {
                        Node::chamfer(read, len(0.01), vec![name.clone()])
                    }
                    (EntityKind::Face, Entry::Unique(_)) => {
                        Node::shell(read, len(0.01), opened(name.clone()))
                    }
                    _ => continue,
                };
                let (doc, holder) = fixture::insert(holding, held_by);
                holding = doc;
                held.push((var, holder, name.clone()));
            }
        }
    }
    let Some(done) = try_deleted(&holding, target) else {
        return Ok(names);
    };
    let (now, said) = done?;
    let said: BTreeSet<StableName> = said
        .iter()
        .filter_map(|row| match row {
            Maintenance::StrandedSelection { name, .. } => Some(name.name().clone()),
            _ => None,
        })
        .collect();
    let bare = deleted(doc, target);
    let after = fixture::run(&bare, opts);
    let gone: Vec<String> = (doc.ids().into_iter())
        .filter(|&id| bare.node(id).is_none())
        .flat_map(|id| {
            let reads = doc.outputs(id).into_iter().map(|var| format!("{var:?}"));
            reads.chain([format!("{id:?}")])
        })
        .collect();
    let mut stood = BTreeMap::new();
    let mut stands = BTreeMap::new();
    for (was_in, holder, was) in held {
        if now.node(holder).is_none() {
            continue;
        }
        let select = now
            .selection(fixture::selection_read(&now, holder))
            .unwrap();
        let (is_in, [is]) = (select.body.read, select.names.as_slice()) else {
            panic!("one name stays one")
        };
        let table = before.table(was_in).unwrap();
        let old = stood
            .entry(was_in)
            .or_insert_with(|| places(&before, was_in, table));
        let Some(Entry::Unique(entity)) = table.lookup(&was) else {
            unreachable!("held as a row")
        };
        let place = &old[&entity.key];
        let what = || format!("{was}\n   is now {is}\n   stood at {place:?}");
        let spells_gone = {
            let is = format!("{is:?}");
            gone.iter().any(|id| is.contains(id))
        };
        if spells_gone && *is != was {
            names.wrong.push(format!("half rewritten: {}", what()));
        }
        if spells_gone && !said.contains(is) {
            names.wrong.push(format!("strands unsaid: {}", what()));
        }
        // A member read alone has no table of its own, and a body that does
        // not build has none.
        let Some(table) = after.table(is_in).filter(|_| !select.body.is_indexed()) else {
            continue;
        };
        let new = stands
            .entry(is_in)
            .or_insert_with(|| places(&after, is_in, table));
        match table.denotes(is) {
            Some(Entry::Unique(entity)) => {
                let now = &new[&entity.key];
                if now == place
                    || !new.values().any(|p| p == place) && same_carrier(place, now, whole_seam(is))
                {
                    names.held += 1;
                } else {
                    names
                        .wrong
                        .push(format!("another's: {}, at {now:?}", what()));
                }
            }
            _ if new.values().any(|p| p == place) => match spells_gone {
                true => names.told += 1,
                false => names.missed.push(what()),
            },
            _ => names.lost += 1,
        }
    }
    Ok(names)
}

fn read(node: RecipeNodeId) -> BodyRead<editor_core::Formula> {
    Operand::output(node, 0).into()
}

fn listed(of: &[RecipeNodeId]) -> Bodies<editor_core::Formula> {
    Bodies::spelled(of.iter().copied().map(read).collect())
}

impl Chain {
    fn at(&self) -> RecipeNodeId {
        match self.end {
            Operand::Output { node, .. } => node,
            _ => unreachable!("the end is an output"),
        }
    }

    fn unite(&mut self, of: &[RecipeNodeId]) -> RecipeNodeId {
        self.end = Operand::output(
            self.insert(Node::Union {
                members: listed(of),
            }),
            0,
        );
        self.at()
    }

    fn assemble(&mut self, of: &[RecipeNodeId]) -> RecipeNodeId {
        self.end = Operand::output(
            self.insert(Node::Assemble {
                members: listed(of),
            }),
            0,
        );
        self.at()
    }

    fn intersect(&mut self, of: &[RecipeNodeId]) -> RecipeNodeId {
        self.end = Operand::output(
            self.insert(Node::Intersect {
                members: listed(of),
            }),
            0,
        );
        self.at()
    }

    fn cut_by(&mut self, from: RecipeNodeId, tools: &[RecipeNodeId]) -> RecipeNodeId {
        let (from, tool) = (read(from), listed(tools));
        self.end = Operand::output(self.insert(Node::Subtract { from, tool }), 0);
        self.at()
    }

    fn bevel(&mut self, corner: usize) -> RecipeNodeId {
        self.put(Step::Chamfer(corner), 0.0)
    }

    /// `body` placed beside the block, slid by values alone.
    fn shifted(&mut self, body: RecipeNodeId, by: [f64; 3]) -> RecipeNodeId {
        use editor_core::TargetAxis::{X, Y, Z};
        let space = fixture::space(&self.doc, self.beside);
        let slides = [X, Y, Z]
            .into_iter()
            .zip(by)
            .filter(|&(_, by)| by != 0.0)
            .map(|(axis, by)| (editor_core::Coord::slide(axis), len(by)))
            .collect();
        let bundle = editor_core::Placed::unmated(slides).bundle();
        self.insert(Node::place(read(body), Operand::Var(space), bundle))
    }

    fn boss(&mut self) -> RecipeNodeId {
        self.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0))
    }

    /// The extrude of the one body drawn besides the block.
    fn boss_extrude(&self) -> RecipeNodeId {
        let drawn = |id: &RecipeNodeId| {
            *id != self.block && matches!(self.doc.node(*id), Some(Node::Extrude { .. }))
        };
        self.doc.ids().into_iter().find(drawn).expect("a boss")
    }

    fn apart(&mut self) -> RecipeNodeId {
        self.bar((9.0, 10.0), (0.0, 1.0), (0.0, 1.0))
    }

    fn notch(&mut self) -> RecipeNodeId {
        self.bar((1.5, 2.5), (-1.0, 0.5), (-1.0, 4.0))
    }

    fn through(&mut self) -> RecipeNodeId {
        self.bar((3.0, 3.4), (1.0, 2.0), (-1.0, 9.0))
    }
}

/// A recipe, and what is deleted from it, each with how many names strand
/// whose entity stands: what the deleted node made and another has the place
/// of, and a piece that its wall told.
type Recipe = (&'static str, fn() -> (Chain, Vec<(RecipeNodeId, usize)>));

/// The recipes whose names are all looked at.
const RECIPES: &[Recipe] = &[
    ("one extrude is a cut's tool and a union's member", || {
        let mut c = Chain::new();
        let (doc, x) = block(c.doc.clone(), (1.0, 2.0), (1.0, 2.0), 3.0);
        c.doc = doc;
        let tool = c.shifted(x, [0.0, 0.0, -0.5]);
        let member = c.shifted(x, [1.5, 0.0, 1.0]);
        let cut = c.cut_by(c.block, &[tool]);
        let union = c.unite(&[cut, member]);
        let slot = c.bar((3.0, 3.4), (0.3, 0.6), (-1.0, 9.0));
        c.cut_by(union, &[slot]);
        c.bevel(2);
        c.bevel(3);
        (c, vec![(x, 0), (tool, 0), (member, 0), (cut, 0)])
    }),
    (
        "one extrude is a cut's tool and an assemble's member",
        || {
            let mut c = Chain::new();
            let (doc, x) = block(c.doc.clone(), (1.0, 2.0), (1.0, 2.0), 3.0);
            c.doc = doc;
            let tool = c.shifted(x, [0.0, 0.0, -0.5]);
            let member = c.shifted(x, [9.0, 0.0, 0.0]);
            let cut = c.cut_by(c.block, &[tool]);
            c.assemble(&[cut, member]);
            c.bevel(2);
            (c, vec![(x, 0)])
        },
    ),
    ("a cut united with its own tool", || {
        let mut c = Chain::new();
        let tool = c.bar((1.0, 2.0), (1.0, 2.0), (-1.0, 4.0));
        let cut = c.cut_by(c.block, &[tool]);
        c.unite(&[cut, tool]);
        c.bevel(0);
        c.bevel(2);
        (c, vec![(tool, 0)])
    }),
    ("a notched part's copy in a union", || {
        let mut c = Chain::placed();
        let (part, notch) = (c.at(), c.notch());
        let cut = c.cut_by(part, &[notch]);
        let boss = c.bar((3.0, 3.5), (1.0, 2.0), (1.0, 3.0));
        let union = c.unite(&[cut, boss]);
        let slot = c.bar((3.0, 3.4), (-1.0, 0.3), (-1.0, 9.0));
        c.cut_by(union, &[slot]);
        (c, vec![(notch, 3), (boss, 0), (slot, 0)])
    }),
    ("a notched part's copy in an assemble", || {
        let mut c = Chain::placed();
        let (part, notch, apart) = (c.at(), c.notch(), c.apart());
        let cut = c.cut_by(part, &[notch]);
        c.assemble(&[cut, apart]);
        (c, vec![(notch, 0), (apart, 0)])
    }),
    ("a notched part's copy split, and a half united", || {
        let mut c = Chain::placed();
        let (part, notch) = (c.at(), c.notch());
        c.cut_by(part, &[notch]);
        c.put(Step::Split, 0.0);
        let boss = c.bar((3.0, 3.5), (1.0, 2.0), (1.0, 3.0));
        c.unite(&[c.at(), boss]);
        (c, vec![(notch, 0), (boss, 0)])
    }),
    ("a part's copy united, then bevelled and cut", || {
        let mut c = Chain::placed();
        let (part, boss, slot) = (c.at(), c.boss(), c.through());
        c.unite(&[part, boss]);
        let bevel = c.bevel(1);
        c.cut_by(bevel, &[slot]);
        (c, vec![(boss, 0), (bevel, 0)])
    }),
    ("a part's copy united, copied, and united again", || {
        let mut c = Chain::placed();
        let (part, boss) = (c.at(), c.boss());
        let union = c.unite(&[part, boss]);
        let copy = c.shifted(union, [2.0, 0.5, 0.0]);
        let bevel = c.bevel(1);
        c.unite(&[bevel, copy]);
        (c, vec![(boss, 0), (bevel, 2)])
    }),
    ("an assemble in a union, copied and split", || {
        let mut c = Chain::new();
        let (apart, boss) = (c.apart(), c.boss());
        let both = c.assemble(&[c.block, apart]);
        c.shifted(both, [0.0, 5.0, 0.0]);
        c.put(Step::Split, 0.0);
        c.unite(&[both, boss]);
        (c, vec![(apart, 0), (boss, 0)])
    }),
    ("a union read beside its own member", || {
        let mut c = Chain::new();
        let boss = c.boss();
        let union = c.unite(&[c.block, boss]);
        let moved = c.shifted(union, [2.0, 0.5, 0.0]);
        c.unite(&[union, moved]);
        c.bevel(0);
        (c, vec![(boss, 0)])
    }),
    ("a blend in a union, slotted and halved", || {
        let mut c = Chain::new();
        let (boss, notch) = (c.boss(), c.notch());
        let bevel = c.bevel(0);
        let union = c.unite(&[bevel, boss]);
        c.cut_by(union, &[notch]);
        c.put(Step::Split, 0.0);
        c.put(Step::Mirror, 0.0);
        (c, vec![(bevel, 6), (boss, 0), (notch, 0)])
    }),
    ("a cut that is another's tool", || {
        let mut c = Chain::new();
        let (notch, slot) = (c.notch(), c.through());
        let cut = c.cut_by(c.block, &[notch, slot]);
        let slab = c.bar((-1.0, 9.0), (0.2, 9.0), (1.0, 1.7));
        c.cut_by(slab, &[cut]);
        (c, vec![(notch, 0), (cut, 0)])
    }),
];

/// **Every name that a delete's readers hold denotes what it denoted, or
/// strands whole and is reported.**
#[test]
fn every_name_past_a_delete_is_its_entitys_or_is_reported() {
    let mut wrong = Vec::new();
    for (what, recipe) in RECIPES {
        let (chain, targets) = recipe();
        let ev = fixture::run(&chain.doc, &chain.opts);
        for id in chain.doc.ids() {
            assert!(ev.stand(id).is_ok(), "{what}: {:?}", ev.node_error(id));
        }
        for (i, (target, told)) in targets.into_iter().enumerate() {
            match every_name(&chain.doc, &chain.opts, target) {
                Ok(names) => {
                    assert!(names.held > 0, "{what}, {i}");
                    if names.told != told {
                        let now = names.told;
                        wrong.push(format!(
                            "{what}, {i}: {now} are told by what went, not {told}"
                        ));
                    }
                    let bad = names.wrong.into_iter().chain(names.missed);
                    wrong.extend(bad.take(2).map(|e| format!("{what}, {i}: {e}")));
                }
                Err(e) => wrong.push(format!("{what}, {i}: refused, {e}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **What an intersect or a cut says of a piece of an assemble is not
/// returned yet**
/// (`work/doctail/an-assemble-deleted-below-an-intersect-strands-its-names.md`):
/// each such name resolves to nothing, and to nothing else.
#[test]
fn a_name_through_an_assembles_piece_refuses_and_is_no_others() {
    for cut in [false, true] {
        let mut c = Chain::new();
        let (apart, notch) = (c.apart(), c.notch());
        let both = c.assemble(&[c.block, apart]);
        if cut {
            c.cut_by(both, &[notch]);
        } else {
            let all = c.bar((-20.0, 21.0), (-20.0, 20.0), (-20.0, 20.0));
            c.intersect(&[both, all]);
        }
        let names = every_name(&c.doc, &c.opts, apart).expect("it applies");
        assert!(names.wrong.is_empty(), "{}", names.wrong.join("\n"));
        assert!(!names.missed.is_empty(), "the row is done: cut {cut}");
    }
}

/// **A selection of several names is handed over whole**, in whichever order
/// what they return to sorts: an edge of a bevelled block and one of a boss,
/// blended together on their union.
#[test]
fn a_selection_of_two_names_is_handed_over() {
    let mut c = Chain::new();
    let boss = c.boss();
    let drawn = c.boss_extrude();
    let bevel = c.bevel(0);
    let union = c.unite(&[bevel, boss]);
    let rim = fixture::prism_edges(&c.doc, drawn, 4)[1].clone();
    let mut names = vec![c.upright(2), c.name(&rim)];
    names.sort();
    let last = c.insert(Node::chamfer(read(union), len(0.1), names));
    built(&c.doc, last, &c.opts).expect("it builds");
    for gone in [bevel, boss] {
        let (doc, _) = try_deleted(&c.doc, gone).unwrap().expect("it applies");
        let held = fixture::selected(&doc, fixture::selection_read(&doc, last));
        assert_eq!(held.len(), 2);
    }
}

/// **A paint that holds a deleted feature's body is reported** (DM7), though
/// a node that stays minted its name: a face of a bevelled block, painted on
/// the block's union with a boss.
#[test]
fn a_paint_that_spells_a_deleted_node_is_reported() {
    let mut c = Chain::new();
    let (boss, bevel) = (c.boss(), c.bevel(0));
    let union = c.unite(&[bevel, boss]);
    let name = c.name(&c.cap());
    let paint = DocEdit::SetAppearance {
        body: fixture::out(&c.doc, union),
        name: name.clone(),
        attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8::opaque(9, 8, 7)),
    };
    c.doc = c.doc.apply(&paint, Tol::witness()).expect("it paints").doc;
    let (_, said) = try_deleted(&c.doc, bevel).unwrap().expect("it applies");
    let paints = said.iter().filter(|row| {
        matches!(row, Maintenance::StrandedAppearance { name: held, .. } if *held.name() == name)
    });
    assert_eq!(paints.count(), 1, "{said:?}");
}

/// **Random chains, one feature deleted from each**: no name lands off the
/// plane or the line of its entity ([`same_carrier`]), none is half
/// rewritten, none that spells a deleted node goes unsaid, and no delete is
/// refused by a door. What is deleted is any step of the chain, a cut or a
/// union itself included, or the bar or the copy that one reads.
#[test]
fn no_random_delete_moves_a_name_or_strands_one_unsaid() {
    let mut rng = test_utils::fuzz::start("delete-hands-over-every-name");
    let (mut held, mut deletes) = (0, 0);
    for _ in 0..test_utils::fuzz::scaled(40) {
        let mut chain = if rng.below(4) == 0 {
            Chain::placed()
        } else {
            Chain::new()
        };
        let mut ends = vec![chain.at()];
        let mut gone = Vec::new();
        for _ in 0..3 + rng.below(3) {
            let mut next = chain.clone();
            let (kind, end) = (rng.below(12), chain.at());
            let mut span = |lo: f64, hi: f64, least: f64, most: f64| {
                let from = (rng.range(lo, hi) * 100.0).round() / 100.0;
                (
                    from,
                    from + (rng.range(least, most) * 100.0).round() / 100.0,
                )
            };
            let (x, y, z) = (
                span(-0.5, 3.5, 0.3, 3.0),
                span(-0.5, 2.5, 0.3, 3.0),
                span(-0.5, 1.5, 0.5, 3.0),
            );
            let old = ends[rng.below(ends.len())];
            let corner = rng.below(4);
            // A step that a kernel refuses is drawn again as another.
            let put = catch_unwind(AssertUnwindSafe(|| {
                let target = match kind {
                    0 | 1 => next.bevel(corner),
                    2 => next.put(Step::Split, 0.0),
                    3 => next.put(Step::Mirror, 0.0),
                    4 => next.put(Step::Place, 0.0),
                    5 | 6 => {
                        let bar = next.bar(x, y, z);
                        next.unite(&[end, bar]);
                        bar
                    }
                    7 | 8 => {
                        let bar = next.bar(x, y, z);
                        next.cut_by(end, &[bar]);
                        bar
                    }
                    9 => {
                        let copy = next.shifted(old, [x.1, y.1, z.1]);
                        next.unite(&[end, copy]);
                        copy
                    }
                    10 => next.unite(&[end, old]),
                    _ => next.put(Step::Assemble, 20.0),
                };
                let ev = fixture::run(&next.doc, &next.opts);
                let builds = |id| ev.stand(id).is_ok();
                assert!(next.doc.ids().into_iter().all(builds));
                target
            }));
            if let Ok(target) = put {
                ends.push(next.at());
                gone.extend(BTreeSet::from([target, next.at()]));
                chain = next;
            }
        }
        let Some(&target) = gone.get(rng.below(gone.len().max(1))) else {
            continue;
        };
        let names = every_name(&chain.doc, &chain.opts, target)
            .unwrap_or_else(|e| panic!("refused, {e}; {}", test_utils::fuzz::replay()));
        assert!(
            names.wrong.is_empty(),
            "{}\n{}",
            names.wrong.join("\n"),
            test_utils::fuzz::replay()
        );
        held += names.held;
        deletes += 1;
    }
    println!("{deletes} deletes, {held} names held");
}
