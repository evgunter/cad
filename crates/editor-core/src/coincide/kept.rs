//! **The door's answers, kept** ([`KeptProofs`]): each with everything it
//! was read off, so that it is the answer the door would give now or is
//! not used.
//!
//! An answer is a function of the cut it was proved on, of what it was
//! handed beside the cut ([`Inputs`]) and of what it asked of the whole
//! document ([`Ask`]). It is given again where the cut made of the
//! document now is written alike, the inputs are equal, and every
//! question it asked is answered alike now. All of these are compared as
//! they are, and none by a hash. A canceled question answers nothing and
//! is not kept. One that ran out of a budget did so for its cut and under
//! the limits it was given, which are among its inputs, so it is kept
//! like any other.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::cut::{Cut, Parts, Resolved, Seeds};
use super::replay::{FromCells, Left};
use super::whole::{Ask, Told, Whole};
use super::{Decided, Proof, Rung};
use crate::ident::DocRef;
use crate::node::RecipeNodeId;
use crate::{ProfileDoc, VarId};

/// **How many nodes, variables and answers are kept**, before those used
/// longest ago go. The last run's own are kept however many they are, so
/// what is held is the larger of this and what one document asks.
const KEPT: usize = 100_000;

/// How many answers one row keeps to one question on one cut: they differ
/// in what the whole document said, as a mate elsewhere is moved to and
/// fro.
const VARIANTS: usize = 4;

/// **What a question is of its row.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Whether what its cells are read in proves it.
    Cells,
    /// Whether the node that decided it does.
    Node,
    /// What is left of it, and the edit that would settle it.
    Edit,
}

/// **What a proof is handed beside its cut.**
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Inputs {
    pub(super) kind: Kind,
    /// The node that decided the row.
    pub(super) node: RecipeNodeId,
    /// The row's place among its node's rows at its site, where the
    /// question reads it.
    pub(super) ordinal: Option<usize>,
    /// What its evaluations are held to.
    pub(super) limits: Limits,
    /// What its cells left, for [`Kind::Node`].
    pub(super) cells: Option<FromCells>,
    /// What the row was left with, for [`Kind::Edit`].
    pub(super) left: Option<Left>,
    /// The cut's variables that have a name, for [`Kind::Edit`].
    pub(super) named: Vec<VarId>,
    /// The parts it reads: `None` where it is handed no resolver.
    pub(super) parts: Option<Parts>,
}

/// **What a proof's evaluations may spend**: all a [`crate::Stop`] holds
/// but its token, since a canceled proof is no answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Limits {
    member_budget: u64,
    allowance: geom_core::WorkAllowance,
}

impl Limits {
    pub(super) fn of(stop: &crate::Stop) -> Self {
        // Every field by name, so one added to a stop is said here.
        let &crate::Stop {
            cancel: _,
            member_budget,
            allowance,
        } = stop;
        Self {
            member_budget,
            allowance,
        }
    }
}

/// An answer to a question.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Answer {
    /// Proven, by this rung.
    Proven(Rung),
    /// Not proven, and left with this.
    Left(Left),
    /// Not proven by its cells, which leave this: its node is asked.
    AskNode(FromCells),
    /// An unproven row's whole answer.
    Said(Box<Proof>),
}

#[derive(Debug)]
struct KeptAnswer {
    inputs: Inputs,
    asked: Vec<(Ask, Told)>,
    answer: Answer,
}

#[derive(Debug)]
struct KeptCut {
    cut: Arc<Cut>,
    answers: BTreeMap<Decided, Vec<Arc<KeptAnswer>>>,
    /// The last run that used it.
    used: u64,
}

impl KeptCut {
    fn size(&self) -> usize {
        self.cut.size() + self.answers.values().map(Vec::len).sum::<usize>()
    }
}

#[derive(Debug, Default)]
struct Store {
    cuts: BTreeMap<Seeds, Vec<KeptCut>>,
    parts: BTreeMap<DocRef, Vec<std::sync::Weak<Resolved>>>,
    runs: u64,
}

/// **The coincidence door's answers, kept from run to run**: a handle,
/// whose clones share one store. An empty one keeps nothing yet, and a
/// door handed it proves every row.
#[derive(Clone, Debug, Default)]
pub struct KeptProofs(Arc<Mutex<Store>>);

/// One run of the door over the store.
pub(super) struct Run {
    store: KeptProofs,
    at: u64,
}

impl KeptProofs {
    fn lock(&self) -> MutexGuard<'_, Store> {
        // Every write below is whole before the lock is let go, so a
        // panic elsewhere leaves nothing half-written.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a run.
    pub(super) fn run(&self) -> Run {
        let mut store = self.lock();
        store.runs += 1;
        Run {
            store: self.clone(),
            at: store.runs,
        }
    }

    /// How many nodes, variables and answers are held.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn held(&self) -> usize {
        let store = self.lock();
        store.cuts.values().flatten().map(KeptCut::size).sum()
    }
}

impl Run {
    /// `doc` cut to `seeds`: the kept cut where one is written alike.
    pub(super) fn cut(&self, doc: &ProfileDoc, seeds: &Seeds) -> Arc<Cut> {
        let cut = Cut::of(doc, seeds);
        let mut store = self.store.lock();
        let held = store
            .cuts
            .get_mut(seeds)
            .and_then(|held| held.iter_mut().find(|held| held.cut.same(&cut)));
        match held {
            Some(held) => {
                held.used = self.at;
                Arc::clone(&held.cut)
            }
            None => Arc::new(cut),
        }
    }

    /// `resolved`, the answer for `part`: the kept one where it is equal.
    pub(super) fn part(&self, part: &DocRef, resolved: Resolved) -> Arc<Resolved> {
        let mut store = self.store.lock();
        let held = store.parts.entry(*part).or_default();
        held.retain(|held| held.strong_count() > 0);
        if let Some(held) = held
            .iter()
            .filter_map(std::sync::Weak::upgrade)
            .find(|held| **held == resolved)
        {
            return held;
        }
        let resolved = Arc::new(resolved);
        held.push(Arc::downgrade(&resolved));
        resolved
    }

    /// **The answer kept for `row` on `cut`**, where it was handed
    /// `inputs` and what it asked of the whole is answered alike now.
    pub(super) fn answer(
        &self,
        (seeds, cut): (&Seeds, &Arc<Cut>),
        row: &Decided,
        inputs: &Inputs,
        whole: &Whole<'_>,
    ) -> Option<Answer> {
        let held: Vec<Arc<KeptAnswer>> = {
            let store = self.store.lock();
            let held = store.cuts.get(seeds)?;
            let held = held.iter().find(|held| Arc::ptr_eq(&held.cut, cut))?;
            held.answers.get(row)?.clone()
        };
        held.iter()
            .rev()
            .find(|held| held.inputs == *inputs && whole.still(&held.asked))
            .map(|held| held.answer.clone())
    }

    /// Keeps `answer`.
    pub(super) fn keep(
        &self,
        (seeds, cut): (&Seeds, &Arc<Cut>),
        row: &Decided,
        (inputs, asked): (Inputs, Vec<(Ask, Told)>),
        answer: Answer,
    ) {
        let mut store = self.store.lock();
        let cuts = store.cuts.entry(seeds.clone()).or_default();
        let at = match cuts.iter().position(|held| Arc::ptr_eq(&held.cut, cut)) {
            Some(at) => at,
            None => {
                cuts.push(KeptCut {
                    cut: Arc::clone(cut),
                    answers: BTreeMap::new(),
                    used: self.at,
                });
                cuts.len() - 1
            }
        };
        let held = &mut cuts[at];
        held.used = self.at;
        let answers = held.answers.entry(row.clone()).or_default();
        let kind = inputs.kind;
        if answers.iter().filter(|a| a.inputs.kind == kind).count() >= VARIANTS
            && let Some(oldest) = answers.iter().position(|a| a.inputs.kind == kind)
        {
            answers.remove(oldest);
        }
        answers.push(Arc::new(KeptAnswer {
            inputs,
            asked,
            answer,
        }));
    }
}

impl Drop for Run {
    /// Drops the cuts used longest ago, past [`KEPT`], and none this run
    /// used.
    fn drop(&mut self) {
        let mut store = self.store.lock();
        let mut cuts: Vec<(u64, usize)> = store
            .cuts
            .values()
            .flatten()
            .map(|held| (held.used, held.size()))
            .collect();
        let mut held: usize = cuts.iter().map(|(_, size)| size).sum();
        if held <= KEPT {
            return;
        }
        // Whole runs go, oldest first: what one run used goes together.
        cuts.sort_unstable();
        let mut past = 0;
        for (used, size) in cuts {
            if used >= self.at || (held <= KEPT && used > past) {
                break;
            }
            held -= size;
            past = used;
        }
        for cuts in store.cuts.values_mut() {
            cuts.retain(|held| held.used > past);
        }
        store.cuts.retain(|_, cuts| !cuts.is_empty());
        store
            .parts
            .retain(|_, held| held.iter().any(|held| held.strong_count() > 0));
    }
}
