//! **A cut of a document** ([`Cut`]): the document the door proves a row
//! on, holding what the row reads as it was written and nothing else.
//!
//! The door hands a proof its cut and never the document, so a read
//! outside the cut finds nothing there, whoever makes it: no list of what
//! a proof read has to be kept beside the proof, and none can fall
//! behind it. The cut is then what a kept answer is compared by
//! ([`super::kept`]), and two proofs handed equal cuts are one proof.
//!
//! What goes in is decided here once ([`cut`]). A cut that leaves out
//! something a proof needs answers otherwise than the whole document
//! would, the same way every time, so the rows that hold the two alike
//! compare it with a door that cuts nothing ([`Cut::whole`]). It cannot
//! answer for a document that has changed since.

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
}

impl Cut {
    /// `doc` cut to what `seeds` read.
    pub(super) fn of(doc: &ProfileDoc, seeds: &Seeds) -> Self {
        let (doc, absent) = cut(doc, seeds);
        Self { doc, absent }
    }

    /// `doc`, nothing cut from it: what a proof on a cut is held to say
    /// the same as.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) fn whole(doc: &ProfileDoc) -> Self {
        Self {
            doc: doc.clone(),
            absent: Seeds::default(),
        }
    }

    /// **Whether the cut is alike in two documents that differ by
    /// `changed`**: nothing it holds, or was to hold, is among that. A cut
    /// is made by reading its seeds, what those read, what each node
    /// defines and what is found by a search ([`Found`]), so where all of
    /// that is alike it is made alike.
    pub(super) fn stands(&self, changed: &Changed) -> bool {
        let Changed { all, nodes, vars } = changed;
        !all && nodes
            .iter()
            .all(|at| !self.doc.nodes.contains_key(at) && !self.absent.nodes.contains(at))
            && vars
                .iter()
                .all(|at| !self.doc.vars.contains_key(at) && !self.absent.vars.contains(at))
    }

    /// The cut, to read.
    pub(super) fn doc(&self) -> &ProfileDoc {
        &self.doc
    }

    /// How many nodes and variables it holds.
    pub(super) fn size(&self) -> usize {
        self.doc.nodes.len() + self.doc.vars.len()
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
        self.doc.bit_eq(&other.doc)
    }
}

/// **What two documents hold otherwise**, of what a cut can hold.
#[derive(Debug, Default)]
pub(super) struct Changed {
    /// Whether every cut differs: by the document's id or tolerance.
    all: bool,
    /// The nodes that one lacks, or whose text, witness or outputs differ.
    nodes: BTreeSet<RecipeNodeId>,
    /// The variables that one lacks, that are written otherwise, or of
    /// which a search finds otherwise ([`Found`]).
    vars: BTreeSet<VarId>,
}

impl Changed {
    /// Whether nothing differs.
    pub(super) fn is_none(&self) -> bool {
        let Self { all, nodes, vars } = self;
        !all && nodes.is_empty() && vars.is_empty()
    }

    /// What `a` and `b` hold otherwise, every number by its bits.
    pub(super) fn between(a: &ProfileDoc, b: &ProfileDoc) -> Self {
        let mut nodes = apart(&a.nodes, &b.nodes, Node::bit_eq);
        nodes.extend(apart(&a.witnesses, &b.witnesses, |a, b| a == b));
        let mut vars = apart(&a.vars, &b.vars, crate::Var::bit_eq);
        for var in &vars {
            for doc in [a, b] {
                let output = doc.vars.get(var).and_then(|var| var.def().output());
                nodes.extend(output.map(|(node, _)| node));
            }
        }
        vars.extend(apart(&Found::all(a), &Found::all(b), PartialEq::eq));
        Self {
            all: a.id != b.id || a.epsilon.to_bits() != b.epsilon.to_bits(),
            nodes,
            vars,
        }
    }
}

/// **What a variable means that neither it nor what it reads says**, and
/// a search of the document finds. A cut holds it, and two documents that
/// find it otherwise differ at the variable, though it is written alike
/// in both.
#[derive(Debug, PartialEq, Eq)]
enum Found {
    /// Of an index and of a yield: its binder, whose every index a yield
    /// is made over, whichever it reads.
    Binder {
        /// Its indices, outermost first: each says the one before it, and
        /// none the one after.
        indices: Vec<VarId>,
        /// Where it yields nothing, the first assertion that stands in it:
        /// with one, what else stands in it is evaluated, and without one
        /// it is refused.
        asserting: Option<RecipeNodeId>,
    },
    /// Of a line along a piece: the profile that draws the piece, which
    /// need not be the one that is turned about it.
    Drawn(RecipeNodeId),
}

impl Found {
    /// Of `var` in `doc`.
    fn of(doc: &ProfileDoc, var: VarId) -> Option<Self> {
        let binder = doc.binder_of(var).or_else(|| doc.yielding(var));
        if let Some(binder) = binder {
            let stands_in = |&at: &RecipeNodeId| {
                let reached = doc.node_reach(at);
                let first = reached.chain().and_then(<[_]>::first);
                first.is_some_and(|&index| doc.binder_of(index) == Some(binder))
            };
            let mut assertions = (doc.nodes.iter())
                .filter(|(_, node)| matches!(node, Node::Assertion(_)))
                .map(|(&at, _)| at);
            return Some(Self::Binder {
                indices: doc.binder_indices(binder),
                asserting: (doc.yields(binder).is_empty())
                    .then(|| assertions.find(stands_in))
                    .flatten(),
            });
        }
        let piece = doc.vars.get(&var)?.def().pose2()?.piece()?;
        doc.profile_of_step(piece.step).map(Self::Drawn)
    }

    /// Of every variable of `doc`.
    fn all(doc: &ProfileDoc) -> BTreeMap<VarId, Self> {
        let of = |&var: &VarId| Some((var, Self::of(doc, var)?));
        doc.vars.keys().filter_map(of).collect()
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

/// **`doc` with the nodes and variables `seeds` read, and what those read
/// in turn**: a variable with what its definition reads, the operation
/// it is an output of and what a search finds of it ([`Found`]), a node
/// with every variable it reads and every one it defines.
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
        witnesses,
        metadata: _,
        appearance: _,
        labels: _,
        product: _,
        // Derived from the fields above, and empty in the cut.
        kept: _,
    } = doc;
    let mut nodes: BTreeMap<RecipeNodeId, Node<crate::ProfileProgram>> = BTreeMap::new();
    let mut vars: BTreeMap<VarId, crate::Var> = BTreeMap::new();
    let mut to_nodes: Vec<RecipeNodeId> = seeds.nodes.iter().copied().collect();
    to_nodes.push(RecipeNodeId::WORLD);
    let mut to_vars: Vec<VarId> = seeds.vars.iter().copied().collect();
    loop {
        if let Some(at) = to_vars.pop() {
            if vars.contains_key(&at) {
                continue;
            }
            let Some(var) = all_vars.get(&at) else {
                absent.vars.insert(at);
                continue;
            };
            vars.insert(at, var.clone());
            to_vars.extend(doc.definition_reads(at));
            to_nodes.extend(var.def().output().map(|(node, _)| node));
            match Found::of(doc, at) {
                Some(Found::Binder { indices, asserting }) => {
                    to_vars.extend(indices);
                    to_nodes.extend(asserting);
                }
                Some(Found::Drawn(profile)) => to_nodes.push(profile),
                None => {}
            }
        } else if let Some(at) = to_nodes.pop() {
            if nodes.contains_key(&at) {
                continue;
            }
            let Some(node) = all_nodes.get(&at) else {
                absent.nodes.insert(at);
                continue;
            };
            nodes.insert(at, node.clone());
            to_vars.extend(node.own_exprs());
            to_vars.extend(node.operand_rows().into_iter().map(|(_, read)| read));
            to_vars.extend(doc.outputs(at));
        } else {
            break;
        }
    }
    let held: BTreeSet<VarId> = vars.keys().copied().collect();
    for var in vars.values_mut() {
        var.keep_yields(|yielded| held.contains(&yielded));
    }
    let witnesses = witnesses
        .iter()
        .filter(|(node, _)| nodes.contains_key(node))
        .map(|(&node, witness)| (node, witness.clone()))
        .collect();
    let cut = crate::Doc {
        id: *id,
        mint: crate::mint::Mint::empty(),
        nodes: nodes.into(),
        vars: vars.into(),
        var_names: BTreeMap::new().into(),
        epsilon: *epsilon,
        witnesses,
        metadata: BTreeMap::new(),
        appearance: BTreeMap::new(),
        labels: BTreeMap::new().into(),
        product: None,
        kept: crate::kept::Kept::default(),
    };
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
    /// How many nodes and variables the part holds.
    pub(super) fn size(&self) -> usize {
        self.doc().map_or(0, |doc| doc.nodes.len() + doc.vars.len())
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
