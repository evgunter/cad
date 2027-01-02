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
//!
//! Every type compared here derives its equality or says at its `impl`
//! what it leaves out ([`Cut::same`], [`Resolved`]), and none holds an
//! `f64` but a cut, which compares them by their bits. The run's
//! tolerance is not among them: a process commits to one for its life
//! ([`geom_core::Tol`]), and a store lives no longer.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::cut::{Changed, Cut, Parts, Resolved, Seeds, held};
use super::replay::{FromCells, Left};
use super::whole::{Ask, Told, Whole};
use super::{Decided, Proof, Rung};
use crate::ident::DocRef;
use crate::node::RecipeNodeId;
use crate::{ProfileDoc, VarId};

/// **How much is kept** before what was used longest ago goes: of each
/// document held (a cut, a part, a version seen) its nodes and variables
/// with what they read ([`held`]), and each answer with what it asked
/// ([`KeptAnswer::size`]). A part counts once, however many cuts read it.
/// The last run's own are kept however much they are, so what is held is
/// the larger of this and what one document asks. One of these takes 130
/// to 220 bytes in the documents measured, so all of them some 50 MB.
const KEPT: usize = 250_000;

/// How many versions of one document are held, to say what changed since
/// each: the last ones the door was asked of.
const SEEN: usize = 4;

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
    /// The document it was last found to be a cut of ([`Seen`]).
    of: u64,
}

impl KeptAnswer {
    /// Itself, each name it was handed, and each question it asked with
    /// what it was told.
    fn size(&self) -> usize {
        let told = self.asked.iter().map(|(_, told)| 1 + told.size());
        1 + self.inputs.named.len() + told.sum::<usize>()
    }
}

impl KeptCut {
    fn answers(&self) -> impl Iterator<Item = &KeptAnswer> {
        self.answers.values().flatten().map(|answer| &**answer)
    }

    /// What it holds, but for the parts it shares with other cuts.
    fn size(&self) -> usize {
        self.cut.size() + self.answers().map(KeptAnswer::size).sum::<usize>()
    }
}

/// **A document the door was asked of**, whole: what differs in the next
/// one is found once for all the cuts of it.
#[derive(Clone, Debug)]
struct Seen {
    at: u64,
    doc: Arc<ProfileDoc>,
    /// How much it holds ([`held`]).
    size: usize,
}

#[derive(Debug)]
struct Store {
    /// How much is kept ([`KEPT`]).
    most: usize,
    /// Whether every proof is handed the whole document
    /// ([`KeptProofs::uncut`]).
    #[cfg(any(test, feature = "test-support"))]
    uncut: bool,
    cuts: BTreeMap<Seeds, Vec<KeptCut>>,
    parts: BTreeMap<DocRef, Vec<std::sync::Weak<Resolved>>>,
    runs: u64,
    /// The last [`SEEN`] versions of each document that a kept cut is of,
    /// the latest last.
    seen: Vec<Seen>,
}

impl Store {
    fn holding(most: usize) -> Self {
        Self {
            most,
            #[cfg(any(test, feature = "test-support"))]
            uncut: false,
            cuts: BTreeMap::new(),
            parts: BTreeMap::new(),
            runs: 0,
            seen: Vec::new(),
        }
    }

    /// **What is held, by the last run that used it**, each part under the
    /// last of the cuts that read it, and each version of a document under
    /// the last of the cuts of it.
    fn sizes(&self) -> Vec<(u64, usize)> {
        let mut parts: BTreeMap<*const Resolved, (u64, usize)> = BTreeMap::new();
        let mut sizes = Vec::new();
        for held in self.cuts.values().flatten() {
            sizes.push((held.used, held.size()));
            let read = held.answers().filter_map(|a| a.inputs.parts.as_ref());
            for (_, part) in read.flat_map(Parts::iter) {
                let (used, _) = parts
                    .entry(Arc::as_ptr(part))
                    .or_insert_with(|| (0, part.size()));
                *used = held.used.max(*used);
            }
        }
        sizes.extend(parts.into_values());
        sizes.extend(self.seen.iter().filter_map(|seen| {
            let of = self.cuts.values().flatten().filter(|cut| cut.of == seen.at);
            let used = of.map(|cut| cut.used).max()?;
            Some((used, seen.size))
        }));
        sizes
    }
}

/// **The coincidence door's answers, kept from run to run**: a handle,
/// whose clones share one store. An empty one keeps nothing yet, and a
/// door handed it proves every row.
#[derive(Clone, Debug)]
pub struct KeptProofs(Arc<Mutex<Store>>);

impl Default for KeptProofs {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Store::holding(KEPT))))
    }
}

/// One run of the door over the store.
pub(super) struct Run {
    store: KeptProofs,
    at: u64,
    /// The document it is of.
    of: Seen,
    /// What this document holds otherwise than each version of it seen.
    changed: BTreeMap<u64, Changed>,
}

impl KeptProofs {
    /// **A store whose every proof is handed the whole document**, for the
    /// rows that hold a proof on a cut to be the same. It gives no answer
    /// again.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn uncut() -> Self {
        let kept = Self::default();
        kept.lock().uncut = true;
        kept
    }

    fn lock(&self) -> MutexGuard<'_, Store> {
        // Every write below is whole before the lock is let go, so a
        // panic elsewhere leaves nothing half-written.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a run over `doc`.
    pub(super) fn run(&self, doc: &ProfileDoc) -> Run {
        let (at, seen) = {
            let mut store = self.lock();
            store.runs += 1;
            let mut seen = store.seen.clone();
            seen.retain(|seen| seen.doc.id() == doc.id());
            (store.runs, seen)
        };
        let changed: BTreeMap<u64, Changed> = seen
            .iter()
            .map(|seen| (seen.at, Changed::between(&seen.doc, doc)))
            .collect();
        // One written alike, as after an undo, is that one again.
        let same = seen
            .into_iter()
            .find(|seen| changed.get(&seen.at).is_some_and(Changed::is_none));
        let of = same.unwrap_or_else(|| Seen {
            at,
            doc: Arc::new(doc.clone()),
            size: held(doc),
        });
        let mut store = self.lock();
        store.seen.retain(|seen| seen.at != of.at);
        store.seen.push(of.clone());
        let versions = store.seen.iter().filter(|seen| seen.doc.id() == doc.id());
        let mut past = versions.count().saturating_sub(SEEN);
        store.seen.retain(|seen| {
            let goes = past > 0 && seen.doc.id() == doc.id();
            past -= usize::from(goes);
            !goes
        });
        Run {
            store: self.clone(),
            at,
            of,
            changed,
        }
    }

    /// How much is held ([`KEPT`]).
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn held(&self) -> usize {
        self.lock().sizes().into_iter().map(|(_, size)| size).sum()
    }
}

impl Run {
    /// The run's document cut to `seeds`: the kept cut where one is
    /// written alike.
    ///
    /// One made of a document seen lately is, where nothing it holds has
    /// changed since ([`Cut::stands`]), and is then not made again: a
    /// document's rows read much of it over and over, and an edit changes
    /// little.
    ///
    /// It is held from here on, with no answer yet, so that runs side by
    /// side that need an equal cut answer on one.
    pub(super) fn cut(&self, seeds: &Seeds) -> Arc<Cut> {
        #[cfg(any(test, feature = "test-support"))]
        if self.store.lock().uncut {
            return Arc::new(Cut::whole(&self.of.doc));
        }
        let stands = |held: &KeptCut| {
            let changed = self.changed.get(&held.of);
            changed.is_some_and(|changed| held.cut.stands(changed))
        };
        {
            let mut store = self.store.lock();
            let held = store.cuts.get_mut(seeds);
            if let Some(held) = held.and_then(|held| held.iter_mut().find(|held| stands(held))) {
                debug_assert!(
                    held.cut.same(&Cut::of(&self.of.doc, seeds)),
                    "a cut nothing of which changed is made alike"
                );
                self.uses(held);
                return Arc::clone(&held.cut);
            }
        }
        let cut = Arc::new(Cut::of(&self.of.doc, seeds));
        let mut store = self.store.lock();
        let held = self.holding(&mut store, seeds, &cut);
        Arc::clone(&held.cut)
    }

    /// `held`, found to be a cut of this run's document.
    fn uses(&self, held: &mut KeptCut) {
        held.used = held.used.max(self.at);
        held.of = self.of.at;
    }

    /// **What `store` holds of `cut`**: what it held of one written alike,
    /// or nothing yet.
    fn holding<'s>(&self, store: &'s mut Store, seeds: &Seeds, cut: &Arc<Cut>) -> &'s mut KeptCut {
        let cuts = store.cuts.entry(seeds.clone()).or_default();
        let alike = |held: &KeptCut| Arc::ptr_eq(&held.cut, cut) || held.cut.same(cut);
        let at = cuts.iter().position(alike).unwrap_or_else(|| {
            cuts.push(KeptCut {
                cut: Arc::clone(cut),
                answers: BTreeMap::new(),
                used: self.at,
                of: self.of.at,
            });
            cuts.len() - 1
        });
        self.uses(&mut cuts[at]);
        &mut cuts[at]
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
        let held = self.holding(&mut store, seeds, cut);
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
    /// Drops the cuts used longest ago, past what the store keeps, and
    /// none this run used; and each version that no cut left is of.
    fn drop(&mut self) {
        let mut store = self.store.lock();
        store.let_go(self.at);
        let of: BTreeSet<u64> = store.cuts.values().flatten().map(|held| held.of).collect();
        store.seen.retain(|seen| of.contains(&seen.at));
    }
}

impl Store {
    /// Drops the cuts used longest ago, past what is kept, and none that
    /// the run `at` used.
    fn let_go(&mut self, at: u64) {
        let mut sizes = self.sizes();
        let mut held: usize = sizes.iter().map(|(_, size)| size).sum();
        if held <= self.most {
            return;
        }
        // Whole runs go, oldest first: what one run used goes together.
        sizes.sort_unstable();
        let mut past = 0;
        for (used, size) in sizes {
            if used >= at || (held <= self.most && used > past) {
                break;
            }
            held -= size;
            past = used;
        }
        for cuts in self.cuts.values_mut() {
            cuts.retain(|held| held.used > past);
        }
        self.cuts.retain(|_, cuts| !cuts.is_empty());
        self.parts
            .retain(|_, held| held.iter().any(|held| held.strong_count() > 0));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::coincide::stated::Key;
    use crate::coincide::{Component, Construction, NamedCell, Origin, Unreplayed};
    use crate::{DocumentId, MintId};
    use geom_core::Tol;

    fn node(n: u32) -> RecipeNodeId {
        RecipeNodeId(MintId::new(n, 0))
    }

    fn var(n: u32) -> VarId {
        VarId(MintId::new(n, 0))
    }

    /// The row of cell `n`.
    fn row(n: u32) -> Decided {
        Decided {
            cells: vec![NamedCell::Entity {
                input: var(n),
                name: crate::StableName {
                    kind: crate::EntityKind::Face,
                    node: node(n),
                    path: vec![crate::test_support::synthetic_cap(crate::CapEnd::End)],
                },
            }],
            relation: topo::Relation::SameOpposite,
            site: topo::DecisionSite::PlaneLadder,
        }
    }

    fn cells(component: Option<Component>) -> FromCells {
        FromCells::left_at(component)
    }

    fn inputs() -> Inputs {
        Inputs {
            kind: Kind::Edit,
            node: node(1),
            ordinal: Some(0),
            limits: Limits::of(&crate::Stop::default()),
            cells: Some(cells(None)),
            left: Some(Left::unread(Unreplayed::Refused)),
            named: vec![var(1)],
            parts: None,
        }
    }

    fn document(id: &str) -> ProfileDoc {
        ProfileDoc::empty(DocumentId::derive(id), Tol::witness())
    }

    fn proven() -> Answer {
        Answer::Proven(Rung::SameConstruction)
    }

    /// **Each thing a proof is handed beside its cut is compared**: an
    /// answer is given again to the inputs it was kept for, and to none
    /// that differ from them in one field.
    #[test]
    fn an_answer_is_given_to_equal_inputs_alone() {
        let doc = document("kept-inputs");
        let rows = Vec::new();
        let whole = Whole::of(&doc, &rows, Tol::witness());
        let run = KeptProofs::default().run(&doc);
        let seeds = Seeds::default();
        let cut = run.cut(&seeds);
        run.keep((&seeds, &cut), &row(1), (inputs(), Vec::new()), proven());
        let given = |inputs: &Inputs, of: u32| {
            run.answer((&seeds, &cut), &row(of), inputs, &whole)
                .is_some()
        };
        assert!(given(&inputs(), 1), "the inputs it was kept for");
        assert!(!given(&inputs(), 2), "another row");
        let more = crate::Stop {
            member_budget: 1,
            ..crate::Stop::default()
        };
        let factor = core::num::NonZeroU32::new(2).unwrap();
        let longer = crate::Stop {
            allowance: geom_core::WorkAllowance::times(factor),
            ..crate::Stop::default()
        };
        type Change = fn(&mut Inputs, [Limits; 2]);
        let changes: [(&str, Change); 9] = [
            ("kind", |i, _| i.kind = Kind::Node),
            ("node", |i, _| i.node = node(2)),
            ("ordinal", |i, _| i.ordinal = Some(1)),
            ("member budget", |i, [more, _]| i.limits = more),
            ("allowance", |i, [_, longer]| i.limits = longer),
            ("cells", |i, _| i.cells = Some(cells(Some(Component::Axis)))),
            ("left", |i, _| {
                i.left = Some(Left::unread(Unreplayed::ThroughAPart));
            }),
            ("named", |i, _| i.named = Vec::new()),
            ("parts", |i, _| i.parts = Some(Parts::default())),
        ];
        for (what, change) in changes {
            let mut other = inputs();
            change(&mut other, [Limits::of(&more), Limits::of(&longer)]);
            assert!(!given(&other, 1), "another {what}");
        }
    }

    /// **Each thing a cut holds is compared**, and the numbers by their
    /// bits.
    #[test]
    fn a_cut_is_given_again_where_it_is_written_alike_alone() {
        let doc = document("kept-cut");
        let holding = |value: f64| {
            let mut doc = doc.clone();
            let free = crate::FreeVar::continuous(crate::Dimension::Length, value);
            let def = crate::var::WrittenDef::Free(free);
            let mut vars: BTreeMap<VarId, crate::Var> = (*doc.vars).clone();
            vars.insert(var(1), crate::Var::written(def));
            doc.vars = vars.into();
            doc
        };
        let base = holding(0.0);
        let seeds = Seeds {
            vars: [var(1)].into(),
            ..Seeds::default()
        };
        let store = KeptProofs::default();
        let cut = {
            let run = store.run(&base);
            let cut = run.cut(&seeds);
            run.keep((&seeds, &cut), &row(1), (inputs(), Vec::new()), proven());
            cut
        };
        let kept = |doc: &ProfileDoc| Arc::ptr_eq(&store.run(doc).cut(&seeds), &cut);
        assert!(kept(&base.clone()), "the document it was cut from");
        let mut id = base.clone();
        id.id = DocumentId::derive("kept-another");
        let mut tolerance = base.clone();
        tolerance.epsilon *= 2.0;
        let mut witness = base.clone();
        let datum = crate::witness::WitnessDatum {
            schema: 1,
            bytes: vec![1],
        };
        witness.witnesses.insert(RecipeNodeId::WORLD, datum);
        // The world is in every cut, and this is one more output of it.
        let mut output = base.clone();
        let mut vars: BTreeMap<VarId, crate::Var> = (*output.vars).clone();
        let space = crate::Var::output(crate::VarKind::Length, RecipeNodeId::WORLD, 1);
        vars.insert(var(2), space);
        output.vars = vars.into();
        output.kept = crate::kept::Kept::default();
        for (what, other) in [
            ("output of a node it holds", output),
            ("id", id),
            ("tolerance", tolerance),
            ("witness", witness),
            ("sign of a zero", holding(-0.0)),
            ("value", holding(1.0)),
            ("variable", doc.clone()),
        ] {
            assert!(!kept(&other), "another {what}");
            assert!(kept(&base), "and back from another {what}");
        }
        // Past the versions that are held, and with no change found since.
        for value in 1..=2 * SEEN {
            let _ = store.run(&holding(f64::from(u32::try_from(value).unwrap())));
        }
        assert!(kept(&base), "as it was written, however long ago");
        // A cut made before a variable it is for was there.
        let store = KeptProofs::default();
        let run = store.run(&doc);
        let without = run.cut(&seeds);
        run.keep(
            (&seeds, &without),
            &row(1),
            (inputs(), Vec::new()),
            proven(),
        );
        drop(run);
        let with = store.run(&base).cut(&seeds);
        assert!(!Arc::ptr_eq(&with, &without), "the variable is there now");
    }

    /// **Each question asked of the whole is asked again**: an answer
    /// whose question is answered otherwise now is not given, and is where
    /// the question's answer has come back.
    #[test]
    fn an_answer_is_given_while_every_question_it_asked_stands() {
        let doc = document("kept-asks");
        let rows = vec![(node(1), vec![row(1)])];
        let whole = Whole::of(&doc, &rows, Tol::witness());
        let at = |n| Construction {
            origin: Origin::Pose(var(n), None),
            maps: Vec::new(),
        };
        let key = |n| Key::plane(&at(n));
        let asks = [
            (
                Ask::Sense(key(1), key(2)),
                Told::Sense(None),
                Told::Sense(Some(true)),
            ),
            (
                Ask::Class(key(1)),
                Told::Class(vec![(at(1), false)]),
                Told::Class(vec![(at(1), false), (at(2), false)]),
            ),
            (
                Ask::Reached(key(1)),
                Told::Reached(None),
                Told::Reached(Some(var(2))),
            ),
            (
                Ask::OnAPart(node(1)),
                Told::OnAPart(false),
                Told::OnAPart(true),
            ),
            (
                Ask::SlotReading(var(1)),
                Told::SlotReading(None),
                Told::SlotReading(Some((node(1), crate::SlotId::Distance))),
            ),
        ];
        for (ask, now, then) in asks {
            assert!(whole.still(&[(ask.clone(), now)]), "{ask:?} as it is");
            assert!(!whole.still(&[(ask.clone(), then)]), "{ask:?} as it was");
        }
        // How many proven rows rest on a copy, while a row that may is not
        // settled, once it is unproven and once it is proven.
        let resting = |told| whole.still(&[(Ask::Resting(node(1)), Told::Resting(told))]);
        assert!(!resting(None), "no answer is like no answer");
        whole.settle((0, 0), false);
        assert!(resting(Some(0)));
        assert!(!resting(Some(1)));
    }

    /// The answers to `n` rows from `from` on, kept in one run of
    /// `store`, on a cut seeded by `from`.
    fn keep_rows(
        store: &KeptProofs,
        doc: &ProfileDoc,
        (from, n): (u32, u32),
        parts: Option<&Parts>,
    ) {
        let inputs = Inputs {
            named: Vec::new(),
            parts: parts.cloned(),
            ..inputs()
        };
        let run = store.run(doc);
        let seeds = Seeds {
            vars: [var(from)].into(),
            ..Seeds::default()
        };
        let cut = run.cut(&seeds);
        for at in from..from + n {
            let asked = (inputs.clone(), Vec::new());
            run.keep((&seeds, &cut), &row(at), asked, proven());
        }
    }

    /// **What is kept is bounded**: past what a store holds, the runs used
    /// longest ago go, and the last run's own answers never do.
    #[test]
    fn what_is_kept_is_bounded_and_the_last_runs_own_is_not() {
        let doc = document("kept-bound");
        let most = 1_000;
        let store = KeptProofs(Arc::new(Mutex::new(Store::holding(1_000))));
        for run in 0..3 {
            keep_rows(&store, &doc, (1 + run * most, most / 5 * 2), None);
        }
        let held = store.held();
        assert!((800..=1_000).contains(&held), "two runs: {held}");
        keep_rows(&store, &doc, (1 + 3 * most, most + most / 5), None);
        let held = store.held();
        assert!((1_200..1_210).contains(&held), "{held}");
    }

    /// **A part counts once, however many answers read it**, and goes with
    /// the last of them.
    #[test]
    fn a_part_is_counted_once_and_goes_with_its_last_reader() {
        let doc = document("kept-part-bound");
        let store = KeptProofs(Arc::new(Mutex::new(Store::holding(1_000))));
        let mut part = document("kept-part");
        let of = DocRef {
            id: part.id(),
            pin: crate::content_pin(&part, Tol::witness()).unwrap(),
        };
        let def =
            crate::var::WrittenDef::Free(crate::FreeVar::continuous(crate::Dimension::Length, 1.0));
        part.vars = (1..=700)
            .map(|at| (var(at), crate::Var::written(def.clone())))
            .collect::<BTreeMap<_, _>>()
            .into();
        let parts = Parts::one(of, part);
        keep_rows(&store, &doc, (1, 100), Some(&parts));
        keep_rows(&store, &doc, (101, 100), Some(&parts));
        let both = store.held();
        assert!((900..1_000).contains(&both), "one part, read twice: {both}");
        keep_rows(&store, &doc, (1_001, 300), None);
        let last = store.held();
        assert!((300..310).contains(&last), "{last}");
    }

    /// **What a document holds is counted, and not how many nodes**: a
    /// program of many steps, in each cut that holds it; the poses that a
    /// class makes one; and a version of the document, while a cut is of
    /// it.
    #[test]
    fn what_is_held_is_counted() {
        let steps = 500;
        let doc = {
            let doc = document("kept-heavy");
            let to = |at: u32| {
                crate::ProgramTarget::Point(
                    [f64::from(at), 0.0].map(crate::test_support::len).into(),
                )
            };
            let mut chain = vec![crate::ProgramStep::Start(
                [0.0, 0.0].map(crate::test_support::len).into(),
            )];
            chain.extend((1..steps).map(|at| crate::ProgramStep::LineTo(to(at))));
            let profile = crate::Node::Profile(crate::ProfileProgram {
                loops: vec![crate::LoopProgram::Chain(chain).into()],
                ids: Vec::new(),
                on: None,
            });
            let edit = crate::DocEdit::InsertNode {
                node: Box::new(profile),
                fresh: Vec::new(),
            };
            crate::apply(&doc, &edit, Tol::witness()).unwrap().doc
        };
        let steps = steps as usize;
        assert!(
            held(&doc) > 4 * steps,
            "its numbers, each read: {}",
            held(&doc)
        );
        let profile = *doc.nodes.keys().last().unwrap();
        let store = KeptProofs::default();
        let run = store.run(&doc);
        let mut before = store.held();
        for row in 0..3 {
            let seeds = Seeds {
                nodes: [profile].into(),
                vars: [var(9_000 + row)].into(),
            };
            let _ = run.cut(&seeds);
            let now = store.held();
            assert!(
                now - before > 4 * steps,
                "each cut holds it: {before} {now}"
            );
            before = now;
        }
        let seeds = Seeds::default();
        let cut = run.cut(&seeds);
        let ask = |n: u32| {
            let at = |n| Construction {
                origin: Origin::Pose(var(n), None),
                maps: Vec::new(),
            };
            let class = (0..n).map(|n| (at(n), false)).collect();
            vec![(Ask::Class(Key::plane(&at(0))), Told::Class(class))]
        };
        let keeping = |n: u32| {
            let before = store.held();
            run.keep((&seeds, &cut), &row(n), (inputs(), ask(n)), proven());
            store.held() - before
        };
        assert_eq!(keeping(300), keeping(1) + 299, "a class by its poses");
    }

    /// **Two runs side by side answer on one cut**: what one keeps the
    /// other finds, though neither found the cut there.
    #[test]
    fn runs_side_by_side_answer_on_one_cut() {
        let doc = document("kept-side-by-side");
        let (rows, store, seeds) = (Vec::new(), KeptProofs::default(), Seeds::default());
        let whole = Whole::of(&doc, &rows, Tol::witness());
        let runs = [store.run(&doc), store.run(&doc)];
        let cuts = runs.each_ref().map(|run| run.cut(&seeds));
        assert!(Arc::ptr_eq(&cuts[0], &cuts[1]));
        for (n, run) in (1..).zip(&runs) {
            run.keep(
                (&seeds, &cuts[0]),
                &row(n),
                (inputs(), Vec::new()),
                proven(),
            );
        }
        drop(runs);
        let run = store.run(&doc);
        let cut = run.cut(&seeds);
        for n in [1, 2] {
            let held = run.answer((&seeds, &cut), &row(n), &inputs(), &whole);
            assert_eq!(held, Some(proven()), "run {n}'s");
        }
    }

    /// **A row keeps a few answers to one question** ([`VARIANTS`]), the
    /// latest.
    #[test]
    fn a_row_keeps_its_latest_answers_to_one_question() {
        let doc = document("kept-variants");
        let rows = Vec::new();
        let whole = Whole::of(&doc, &rows, Tol::witness());
        let run = KeptProofs::default().run(&doc);
        let seeds = Seeds::default();
        let cut = run.cut(&seeds);
        let at = |ordinal| Inputs {
            ordinal: Some(ordinal),
            ..inputs()
        };
        for ordinal in 0..=VARIANTS {
            run.keep((&seeds, &cut), &row(1), (at(ordinal), Vec::new()), proven());
        }
        let held: Vec<bool> = (0..=VARIANTS)
            .map(|n| {
                run.answer((&seeds, &cut), &row(1), &at(n), &whole)
                    .is_some()
            })
            .collect();
        assert_eq!(held, [false, true, true, true, true]);
    }
}
