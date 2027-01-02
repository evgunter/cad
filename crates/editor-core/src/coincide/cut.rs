//! **A cut of a document** ([`Cut`]): the document the door proves a row
//! on, holding what the row reads as it was written and nothing else.
//!
//! The door hands a proof its cut and never the document, so a read
//! outside the cut finds nothing there, whoever makes it: no list of what
//! a proof read has to be kept beside the proof, and none can fall
//! behind it. The cut is then what a kept answer is compared by
//! ([`super::kept`]), and two proofs handed equal cuts are one proof.
//!
//! What brings what into a cut is said here once ([`brings`]): the walk
//! that makes a cut follows it, and what an edit changed is read off it
//! ([`Changed`]). It is written by hand, and the compiler cannot check it.
//! A cut that leaves out something a proof needs answers otherwise than
//! the whole document would, the same way every time, so the rows that
//! hold the two alike compare it with a door that cuts nothing
//! (`Cut::whole`), over the shapes of document that they hold.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::ident::DocRef;
use crate::node::{Node, RecipeNodeId};
use crate::part::{PartResolver, ResolveFailure};
use crate::{ProfileDoc, VarId};

/// **What a cut is made for**: the operations and the variables a row is
/// read off.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Seeds {
    pub(super) nodes: BTreeSet<RecipeNodeId>,
    pub(super) vars: BTreeSet<VarId>,
}

/// **A document cut to what some seeds read** (the module docs).
#[derive(Debug)]
pub(super) struct Cut {
    /// The cut, as a document of its own.
    doc: ProfileDoc,
    /// What it was to hold and the document did not.
    absent: Seeds,
    /// How much it holds ([`held`]).
    size: usize,
}

impl Cut {
    /// `doc` cut to what `seeds` read.
    pub(super) fn of(doc: &ProfileDoc, seeds: &Seeds) -> Self {
        let (doc, absent) = cut(doc, seeds);
        let size = held(&doc);
        Self { doc, absent, size }
    }

    /// `doc`, nothing cut from it: what a proof on a cut is held to say
    /// the same as.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) fn whole(doc: &ProfileDoc) -> Self {
        Self {
            doc: doc.clone(),
            absent: Seeds::default(),
            size: held(doc),
        }
    }

    /// **Whether the cut is alike in two documents that differ by
    /// `changed`**: nothing it holds, or was to hold, is among that. The
    /// walk that made it met only what is written alike and brings alike
    /// in both, so it goes the same way in each.
    pub(super) fn stands(&self, changed: &Changed) -> bool {
        let Changed { all, items } = changed;
        !all && items.iter().all(|&at| {
            !has(&self.doc, at)
                && match at {
                    Item::Node(at) => !self.absent.nodes.contains(&at),
                    Item::Var(at) => !self.absent.vars.contains(&at),
                }
        })
    }

    /// The cut, to read.
    pub(super) fn doc(&self) -> &ProfileDoc {
        &self.doc
    }

    /// How much it holds ([`held`]).
    pub(super) fn size(&self) -> usize {
        self.size
    }

    /// Whether the two are written alike, every number by its bits
    /// ([`crate::Doc::bit_eq`]).
    ///
    /// Three things in a document are not compared, and none reaches a
    /// proof: the unit a number is written in, which is how it is shown;
    /// the tables a document derives from its other fields
    /// ([`crate::kept::Kept`]); and whether a walk has marked a nested
    /// name, which says what the walk may skip and nothing of the name.
    pub(super) fn same(&self, other: &Self) -> bool {
        self.absent == other.absent && self.doc.bit_eq(&other.doc)
    }
}

/// **How much `doc` holds**: each node with every variable it reads, one
/// for each number of a program's steps, and each variable with what its
/// definition reads and the entities it names. A profile of a thousand
/// steps holds what a thousand small nodes do.
pub(super) fn held(doc: &ProfileDoc) -> usize {
    let nodes = (doc.nodes.values())
        .map(|node| 1 + node.own_exprs().len() + node.operand_rows().len() + node.mints().len());
    let vars = doc.vars.iter().map(|(&var, held)| {
        let named = match held.def() {
            crate::var::VarDef::Select(select) => select.names.len(),
            _ => 0,
        };
        1 + doc.definition_reads(var).len() + named
    });
    nodes.sum::<usize>() + vars.sum::<usize>()
}

/// One thing that a cut holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Item {
    Node(RecipeNodeId),
    Var(VarId),
}

/// Whether `doc` holds `at`.
fn has(doc: &ProfileDoc, at: Item) -> bool {
    match at {
        Item::Node(at) => doc.nodes.contains_key(&at),
        Item::Var(at) => doc.vars.contains_key(&at),
    }
}

/// Everything `doc` holds.
fn items(doc: &ProfileDoc) -> impl Iterator<Item = Item> + '_ {
    let nodes = doc.nodes.keys().copied().map(Item::Node);
    nodes.chain(doc.vars.keys().copied().map(Item::Var))
}

/// **What `at` brings into a cut of `doc` that holds it**, and the one
/// place that says so: nothing where `doc` does not hold it.
///
/// A node brings what the evaluator says it depends on
/// ([`crate::Doc::upstream`]), every variable it reads and every one it
/// defines. A variable brings the operations a read of it reaches
/// ([`crate::Doc::port_reaches`]), what its definition reads, the
/// operation it is an output of and, for an index and a yield, what their
/// binder brings ([`binder_of`]). What depends on what is the evaluator's
/// to say and is not said again here: a line along a piece reaches the
/// profile that draws the piece, which no variable it reads names.
///
/// A debug build holds every cut to what this is for ([`alike`]).
///
/// Two things more the evaluator and the walk find by a search of the
/// document, and a cut does not bring what they find:
/// - the copies of a body (`crate::mate::copies_of`), which a mate's side
///   is read in. A mate states the pose of a copy outside the cut there
///   too, which nothing in the cut reads; and what a mate outside the cut
///   states is asked of the whole document ([`super::whole`]).
/// - whether an id was minted here ([`crate::Doc::has_minted`]), which a
///   name's refusal is worded by, and whose the name is. No answer holds
///   those words: a replay that refuses leaves a row with that alone. It
///   refuses otherwise than the document does only at a node that the
///   document's own evaluation refused, and such a node decides no row.
fn brings(doc: &ProfileDoc, at: Item) -> BTreeSet<Item> {
    match at {
        Item::Node(at) => {
            let Some(node) = doc.nodes.get(&at) else {
                return BTreeSet::new();
            };
            let read = node.own_exprs().into_iter().copied();
            // A profile's sketched numbers besides, read or not: one that
            // nothing fixes refuses it.
            read.chain(node.operand_rows().into_iter().map(|(_, read)| read))
                .chain(doc.outputs(at))
                .chain(doc.sketched_in(at).iter().copied())
                .map(Item::Var)
                .chain(doc.upstream(at).into_iter().map(Item::Node))
                .collect()
        }
        Item::Var(at) => {
            let Some(def) = doc.vars.get(&at).map(crate::Var::def) else {
                return BTreeSet::new();
            };
            let reads = doc.definition_reads(at).into_iter().map(Item::Var);
            let defined = (def.output().map(|(node, _)| node))
                .or_else(|| def.sketched().map(|number| number.profile));
            let reached = doc.port_reaches(at);
            reads
                .chain(defined.into_iter().chain(reached).map(Item::Node))
                .chain(binder_of(doc, at))
                .collect()
        }
    }
}

/// **What the binder of `at`, an index or a yield, brings**: its every
/// index, since a yield is one member for each value of all of them,
/// whichever it reads, and an index says the one before it and never the
/// one after. For a binder that yields nothing, the first assertion that
/// stands in it besides: with one, what else stands there is evaluated,
/// and without one it is refused.
fn binder_of(doc: &ProfileDoc, at: VarId) -> Vec<Item> {
    let Some(binder) = doc.binder_of(at).or_else(|| doc.yielding(at)) else {
        return Vec::new();
    };
    let stands_in = |node: RecipeNodeId| {
        let reached = doc.node_reach(node);
        let first = reached.chain().and_then(<[_]>::first);
        first.is_some_and(|&index| doc.binder_of(index) == Some(binder))
    };
    let asserting = (doc.yields(binder).is_empty())
        .then(|| {
            (doc.nodes.iter())
                .filter(|(_, node)| matches!(node, Node::Assertion(_)))
                .map(|(&node, _)| node)
                .find(|&node| stands_in(node))
        })
        .flatten();
    (doc.binder_indices(binder).into_iter().map(Item::Var))
        .chain(asserting.map(Item::Node))
        .collect()
}

/// **Whether `cut` says of everything it holds what `doc` does**: what
/// each node depends on, the space it is in and those it reads by name,
/// the indices it is repeated over; and of each variable the operations a
/// read of it reaches, its indices and its binder.
/// Where these are alike, an evaluation schedules, repeats and frames
/// each node on the cut as on the document.
#[cfg(debug_assertions)]
fn alike(cut: &ProfileDoc, doc: &ProfileDoc) -> Result<(), String> {
    let (spaces, spaces_there) = (cut.spaces(), doc.spaces());
    for (at, node) in cut.nodes.iter() {
        let says = |doc: &ProfileDoc, space: Option<&VarId>| {
            let named = doc.spaces_read(node);
            (
                doc.upstream(*at),
                space.copied(),
                named,
                doc.node_reach(*at),
            )
        };
        let (here, there) = (says(cut, spaces.get(at)), says(doc, spaces_there.get(at)));
        if here != there {
            return Err(format!("{at:?} is {here:?} on a cut and {there:?} whole"));
        }
    }
    for &at in cut.vars.keys() {
        let says = |doc: &ProfileDoc| {
            let yields = doc
                .binder_of(at)
                .map(|binder| doc.yields(binder).is_empty());
            let binder = (binder_of(doc, at), yields);
            (doc.port_reaches(at), doc.var_reach(at), binder)
        };
        let (here, there) = (says(cut), says(doc));
        if here != there {
            return Err(format!("{at:?} is {here:?} on a cut and {there:?} whole"));
        }
    }
    Ok(())
}

/// **What two documents hold otherwise**, of what a cut can hold.
#[derive(Debug, Default)]
pub(super) struct Changed {
    /// Whether every cut differs: by the document's id or tolerance.
    all: bool,
    /// What one lacks, what is written otherwise, and what brings
    /// otherwise ([`brings`]).
    items: BTreeSet<Item>,
}

impl Changed {
    /// Whether nothing differs.
    pub(super) fn is_none(&self) -> bool {
        let Self { all, items } = self;
        !all && items.is_empty()
    }

    /// What `a` and `b` hold otherwise, every number by its bits.
    pub(super) fn between(a: &ProfileDoc, b: &ProfileDoc) -> Self {
        let nodes = apart(&a.nodes, &b.nodes, Node::bit_eq);
        let vars = apart(&a.vars, &b.vars, crate::Var::bit_eq);
        let drawn = apart(&a.drawings, &b.drawings, crate::drawing::DrawnWith::bit_eq);
        let mut changed: BTreeSet<Item> = (nodes.into_iter().chain(drawn).map(Item::Node))
            .chain(vars.into_iter().map(Item::Var))
            .collect();
        // What only one holds is among those already.
        let otherwise = items(a)
            .filter(|at| !changed.contains(at) && brings(a, *at) != brings(b, *at))
            .collect::<Vec<Item>>();
        changed.extend(otherwise);
        Self {
            all: a.id != b.id || a.epsilon.to_bits() != b.epsilon.to_bits(),
            items: changed,
        }
    }
}

/// The keys that one of two maps lacks, or whose values are not `alike`.
fn apart<K: Ord + Copy, V>(
    a: &BTreeMap<K, V>,
    b: &BTreeMap<K, V>,
    alike: impl Fn(&V, &V) -> bool,
) -> BTreeSet<K> {
    let differs = |(&key, held): (&K, &V)| {
        (!b.get(&key).is_some_and(|other| alike(held, other))).then_some(key)
    };
    let gone = a.iter().filter_map(differs);
    gone.chain(b.keys().filter(|key| !a.contains_key(key)).copied())
        .collect()
}

/// **`doc` with the nodes and variables `seeds` read, and what those
/// bring in turn** ([`brings`]).
///
/// Left out are the variables' names, the labels, the metadata, the
/// appearance, the product and the mint's history, which no proof reads:
/// a proof is in ids. A binder keeps the yields the cut holds, since
/// another yield beside them is another result; where it holds none of
/// them, it keeps the first, since what stands in a binder that yields
/// nothing is refused.
///
/// Beside it, what was read for and `doc` does not hold.
fn cut(doc: &ProfileDoc, seeds: &Seeds) -> (ProfileDoc, Seeds) {
    let mut absent = Seeds::default();
    // Every field by name, so one added to a document compiles only once
    // it is said here whether a proof reads it.
    let crate::Doc {
        id,
        mint: _,
        nodes: all_nodes,
        vars: all_vars,
        var_names: _,
        epsilon,
        metadata: _,
        appearance: _,
        labels: _,
        product: _,
        // A profile's content key covers its drawing.
        drawings: all_drawings,
        // Derived from the fields above, and empty in the cut.
        kept: _,
    } = doc;
    let mut nodes: BTreeMap<RecipeNodeId, Node<crate::ProfileProgram>> = BTreeMap::new();
    let mut vars: BTreeMap<VarId, crate::Var> = BTreeMap::new();
    let mut next: Vec<Item> = (seeds.nodes.iter().copied().map(Item::Node))
        .chain([Item::Node(RecipeNodeId::WORLD)])
        .chain(seeds.vars.iter().copied().map(Item::Var))
        .collect();
    let mut met: BTreeSet<Item> = next.iter().copied().collect();
    while let Some(at) = next.pop() {
        match at {
            Item::Node(at) => match all_nodes.get(&at) {
                Some(node) => drop(nodes.insert(at, node.clone())),
                None => drop(absent.nodes.insert(at)),
            },
            Item::Var(at) => match all_vars.get(&at) {
                Some(var) => drop(vars.insert(at, var.clone())),
                None => drop(absent.vars.insert(at)),
            },
        }
        next.extend(brings(doc, at).into_iter().filter(|&at| met.insert(at)));
    }
    let held: BTreeSet<VarId> = vars.keys().copied().collect();
    for var in vars.values_mut() {
        var.keep_yields(|yielded| held.contains(&yielded));
    }
    let drawings = (all_drawings.iter())
        .filter(|(profile, _)| nodes.contains_key(profile))
        .map(|(&profile, row)| (profile, row.clone()))
        .collect();
    let cut = crate::Doc {
        id: *id,
        mint: crate::mint::Mint::empty(),
        nodes: nodes.into(),
        vars: vars.into(),
        var_names: BTreeMap::new().into(),
        epsilon: *epsilon,
        metadata: BTreeMap::new(),
        appearance: BTreeMap::new(),
        labels: BTreeMap::new().into(),
        product: None,
        drawings,
        kept: crate::kept::Kept::default(),
    };
    #[cfg(debug_assertions)]
    if let Err(otherwise) = alike(&cut, doc) {
        unreachable!("a cut holds all that a node of it depends on: {otherwise}");
    }
    (cut, absent)
}

/// What a resolver answered for one reference.
#[derive(Debug)]
pub(super) struct Resolved(Result<ProfileDoc, ResolveFailure>);

impl Resolved {
    /// What `resolver` answers for `part`.
    pub(super) fn by(resolver: &dyn PartResolver, part: &DocRef, tol: geom_core::Tol) -> Self {
        Self(resolver.resolve(part, tol))
    }
}

impl Resolved {
    /// How much the part holds ([`held`]).
    pub(super) fn size(&self) -> usize {
        self.doc().map_or(0, held)
    }

    /// The part, where the resolver answered one.
    pub(super) fn doc(&self) -> Option<&ProfileDoc> {
        self.0.as_ref().ok()
    }
}

impl PartialEq for Resolved {
    /// The document as it is written, every number by its bits; a refusal
    /// by which rule failed and what the resolver said.
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Ok(a), Ok(b)) => a.bit_eq(b),
            (Err(a), Err(b)) => a.fault == b.fault && a.message == b.message,
            _ => false,
        }
    }
}

/// **The parts of a cut**: what the resolver answered for each reference
/// the cut instances, at any depth. The replay is handed these and not
/// the resolver, so it reads no other: a part is compared as the document
/// that was read, and not as the pin that names it.
#[derive(Clone, Debug, Default)]
pub(super) struct Parts(BTreeMap<DocRef, Arc<Resolved>>);

impl PartialEq for Parts {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self
                .0
                .iter()
                .zip(&other.0)
                .all(|((a, x), (b, y))| a == b && (Arc::ptr_eq(x, y) || x == y))
    }
}

impl Parts {
    /// The one part `doc`.
    #[cfg(test)]
    pub(super) fn one(part: DocRef, doc: ProfileDoc) -> Self {
        Self(BTreeMap::from([(part, Arc::new(Resolved(Ok(doc))))]))
    }

    /// Each part, by its reference.
    pub(super) fn iter(&self) -> impl Iterator<Item = (&DocRef, &Arc<Resolved>)> {
        self.0.iter()
    }

    /// The parts of `cut`, each as `resolve` answers it.
    pub(super) fn of(cut: &Cut, mut resolve: impl FnMut(&DocRef) -> Arc<Resolved>) -> Self {
        let mut parts = BTreeMap::new();
        let mut next = instanced(&cut.doc);
        while let Some(part) = next.pop() {
            if parts.contains_key(&part) {
                continue;
            }
            let resolved = resolve(&part);
            if let Ok(doc) = &resolved.0 {
                next.extend(instanced(doc));
            }
            parts.insert(part, resolved);
        }
        Self(parts)
    }
}

/// The parts `doc` instances itself.
fn instanced(doc: &ProfileDoc) -> Vec<DocRef> {
    doc.nodes
        .values()
        .filter_map(|node| match node {
            Node::InstantiatePart { doc_ref, .. } => Some(*doc_ref),
            _ => None,
        })
        .collect()
}

impl PartResolver for Parts {
    fn resolve(&self, part: &DocRef, _: geom_core::Tol) -> Result<ProfileDoc, ResolveFailure> {
        match self.0.get(part) {
            Some(resolved) => resolved.0.clone(),
            None => Err(ResolveFailure::unresolved(
                "the coincidence door was asked for a part its cut does not instance",
            )),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support::{ang, len, len2};
    use geom_core::Tol;

    fn inserted(doc: ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
        let edit = crate::DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        };
        let applied = crate::apply(&doc, &edit, Tol::witness()).expect("inserts");
        (applied.doc, applied.record.minted.expect("mints a node"))
    }

    /// A triangle through `points`, drawn on `frame`.
    fn drawn(points: [[f64; 2]; 3], frame: VarId) -> crate::AuthoredNode {
        use crate::{ProgramStep, ProgramTarget};
        let to = |at| ProgramStep::LineTo(ProgramTarget::Point(len2(at)));
        let [a, b, c] = points;
        let start = ProgramStep::LineTo(ProgramTarget::Start);
        Node::Profile(crate::ProfileProgram {
            loops: vec![
                crate::LoopProgram::Chain(vec![ProgramStep::Start(len2(a)), to(b), to(c), start])
                    .into(),
            ],
            ids: Vec::new(),
            on: Some(crate::DrawnOn {
                frame: crate::Operand::Var(frame),
                faces: Vec::new(),
            }),
        })
    }

    /// **A line of another profile brings the profile that draws it**,
    /// which nothing that the revolve is written to read names; and an
    /// edit to that profile leaves no cut of the revolve standing, where
    /// one to a third profile does. Every cut made here is held to the
    /// document besides ([`alike`]).
    #[test]
    fn a_cut_holds_the_profile_that_draws_a_line_it_reads() {
        let tol = Tol::witness();
        let doc = ProfileDoc::empty_derived("cut-line", tol);
        let bundle = crate::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
        let world = crate::Operand::Var(VarId::WORLD);
        let (doc, datum) = inserted(doc, Node::datum(world, bundle));
        let frame = doc.output(datum, 0).unwrap();
        let (doc, turned) = inserted(doc, drawn([[2.0, 0.0], [3.0, 0.0], [2.0, 1.0]], frame));
        let (doc, line) = inserted(doc, drawn([[0.0, 0.0], [0.0, 1.0], [-1.0, 0.5]], frame));
        let (doc, third) = inserted(doc, drawn([[5.0, 0.0], [6.0, 0.0], [5.0, 1.0]], frame));
        let Some(Node::Profile(program)) = doc.node(line) else {
            panic!("a profile")
        };
        let axis = crate::pose2::Pose2Def::along(crate::DrawnPiece {
            step: program.ids[0][1],
            role: crate::PieceRole::Leg,
            member: Vec::new(),
        });
        let revolve = Node::Revolve {
            profile: turned.into(),
            axis: axis.into(),
            angle: ang(core::f64::consts::TAU),
        };
        let (doc, revolve) = inserted(doc, revolve);
        let seeds = Seeds {
            nodes: [revolve].into(),
            ..Seeds::default()
        };
        let cut = Cut::of(&doc, &seeds);
        let holds = |node| cut.doc().nodes.contains_key(&node);
        assert!(holds(line) && !holds(third));
        let moved = |node| {
            let slot = doc.slots(node)[0];
            let edit = crate::DocEdit::SetParam {
                node,
                slot,
                value: len(0.25).into(),
                fresh: Vec::new(),
            };
            crate::apply(&doc, &edit, tol).expect("moves").doc
        };
        assert!(!cut.stands(&Changed::between(&doc, &moved(line))));
        assert!(cut.stands(&Changed::between(&doc, &moved(third))));
    }

    /// A cut holds the numbers sketched in a profile it holds, one that no
    /// step reads among them: a loose one refuses the profile in the cut
    /// as it does in the document. And it holds the profile that a number
    /// it reads is drawn in. A profile's drawing goes with it, so a cut that
    /// holds the profile does not stand where the drawing is another.
    #[test]
    fn a_cut_holds_what_a_sketched_number_stands_on() {
        use crate::{
            Dimension, DocEdit, DocumentId, Formula, FreeVar, LoopProgram, ProfileProgram, VarDecl,
            VarName,
        };
        let apply = |doc: &ProfileDoc, edit| {
            crate::apply(doc, &edit, Tol::witness()).expect("the edit applies")
        };
        let name = VarName::from_static;
        let mut doc = ProfileDoc::empty(DocumentId::derive("a-cut-of-a-sketch"), Tol::witness());
        for read in ["w", "spare"] {
            let def = VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0));
            doc = apply(
                &doc,
                DocEdit::DeclareVar {
                    name: name(read),
                    def,
                },
            )
            .doc;
        }
        let circle = |x, radius| {
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Circle {
                        centre: [x, len(0.0)],
                        radius,
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            })
        };
        let mut minted = Vec::new();
        let of = |var| Formula::named(name(var), Dimension::Length);
        for centre in [of("w"), len(0.0)] {
            let edit = DocEdit::InsertNode {
                node: Box::new(circle(centre, of("w"))),
                fresh: Vec::new(),
            };
            let applied = apply(&doc, edit);
            minted.push(applied.record.minted.expect("a node"));
            doc = applied.doc;
        }
        let [profile, reader] = minted[..] else {
            unreachable!("two were inserted")
        };
        // `spare` is drawn while a step reads it, and then none does.
        for x in ["spare", "w"] {
            let Node::Profile(program) = circle(of(x), of("w")) else {
                unreachable!("a circle is a profile")
            };
            let Some(Node::Profile(held)) = doc.node(profile) else {
                unreachable!("it stands")
            };
            let ids = held
                .ids
                .iter()
                .map(|ids| ids.iter().copied().map(Some).collect());
            let edit = DocEdit::SetProgram {
                node: profile,
                ids: ids.collect(),
                loops: program.loops,
                fresh: Vec::new(),
            };
            doc = apply(&doc, edit).doc;
            let var = name(x).into();
            doc = apply(&doc, DocEdit::Sketch { var, profile }).doc;
        }
        let mut drawing = doc.drawing(profile).expect("it is drawn");
        let beside = drawing.values.values_mut().next().expect("a typed zero");
        *beside = crate::FreeValue::Continuous(7.0);
        let redrawn = apply(&doc, DocEdit::Redraw { profile, drawing }).doc;
        for seed in [profile, reader] {
            let seeds = Seeds {
                nodes: [seed].into(),
                ..Seeds::default()
            };
            let cut = Cut::of(&doc, &seeds);
            assert_eq!(cut.doc.upstream(seed), doc.upstream(seed));
            assert_eq!(cut.doc.loose_in(profile), doc.loose_in(profile));
            assert_eq!(cut.doc.loose_in(profile).len(), 2);
            assert_eq!(cut.doc.drawing(profile), doc.drawing(profile));
            assert!(!cut.stands(&Changed::between(&doc, &redrawn)));
        }
    }
}
