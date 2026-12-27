//! The verdict-vector diff engine (M4 PR 4 spec D2) — built **once**.
//!
//! "What turned at this node, between two runs" has one answer, computed
//! here: [`compare`] over the two runs' records of the node ([`record_in`],
//! a failed node's included), [`compare_at`] beside the node's two
//! standings. Every reader projects that one value and none walks a
//! record itself: [`diff_verdicts`]' [`FlipSet`] (the resolver's
//! `Diagnosis::PredicateFlip` attribution for `Vanished` names) reads the
//! branch's turn ([`NodeComparison::flip`]); the resolver's parting rung
//! reads the branch's parting; the subdivision driver's `FlipEvidence`
//! reads the branch's turn and then the checks' ([`Comparison`]). The
//! engine is cause-agnostic: the same comparison runs whether the two
//! runs differ by a parameter edit, an ε change, or a recipe edit.
//!
//! Why the diff is well-defined (N5): both evaluations carry their
//! verdict logs ([`crate::eval::NodeValue::verdicts`] — k_stats names,
//! definite signs and roles), and D9 replay determinism makes each
//! node's decision sequence a pure function of its inputs.
//!
//! # The branch
//!
//! Every verdict says, from where it was taken, whether it is a
//! **choice** (another sign can change what the node builds or names)
//! or a **check** (it can only make the node refuse):
//! [`geom_core::k_stats::Role`]. The branch reads no check. A node's two
//! runs are read along their choices in decision order, and the flip is
//! the FIRST choice they take differently: after an identical stretch of
//! choices, the same predicate decided with the other sign
//! ([`Comparison::branch`]). Up to that choice the two
//! runs took one path, so the turn is where they parted, and everything
//! after it — however it is permuted, whatever it counts — is downstream
//! of it and is not read. Two runs whose choices part any other way
//! (another predicate at the first difference, or one log ending before
//! the other) name no flip: their paths parted at something the log does
//! not state. The checks are read apart, over the stretch before the
//! branch's first difference, and name a turn only on the condition
//! [`compare`] states ([`Comparison::checks`]).
//!
//! **One recorded path, and what could fake one.** The stretch before
//! the turn is identical choice for choice, so both runs reached the
//! turn by the same logged decisions, provided no unlogged branch
//! steered what was enumerated in between. A pruning query does exactly
//! that: the boolean's sweep and the census prune pairs by box overlap
//! and decide nothing, so two runs can decide one predicate at one place
//! in their logs about two different pairs. A slid block's union decides
//! a plane parallelism first in both runs, `Zero` overlapping and
//! `Positive` disjoint: no slide turns a plane, so those are two pairs,
//! and read as a turn they would name a flip no decision made. So each
//! `bvh` query marks the candidates it hands on
//! ([`geom_core::k_stats::mark_candidates`], [`crate::eval::NodeValue::marks`]),
//! and the walk reads a choice's candidates beside the choices: two runs
//! whose queries handed on other candidates part there, before any
//! turn, and name no flip: the reading names the query and the step
//! instead ([`Parting::Mark`]).
//!
//! **A search's candidates are answers.** A pass that asks of each
//! candidate whether it stands ([`geom_core::k_stats::read_candidate`])
//! records the ones it did not decide clear, each opened by its name and by
//! whether it stands or was left unread, and nothing of a clear one,
//! whichever step said so. So a name one record holds and the other passes
//! by, or holds read otherwise, is a question the two runs came to
//! differently, and the comparison names it ([`PairTurn`]).
//!
//! Three pruning tests written at their call sites mark their outcome
//! the same way ([`geom_core::k_stats::mark_outcome`]): the section
//! certificate's face-pair box test (`topo::boolean::ops`' `walk_pairs`),
//! the n-ary union's hull test (`judged_pairs`), and every `escalate`
//! threshold the blend branches on, each through one home in
//! `sweep::blend::reach` (`sure`, `sure_below`, `fine`). The residue is
//! the box-overlap tests and thresholds still written unmarked at their call sites
//! (`work/doctail/hand-written-box-filters-steer-the-first-turn-unmarked.md`
//! lists them), a pick ([`geom_core::k_stats::steer`]), and an
//! [`geom_core::k_stats::unlogged`] reading. Where one of those steers
//! what follows while every logged decision and mark agrees, a first
//! difference past it can still sit on a different candidate than the
//! one its twin decided.

//! # The two derived forms, in one module
//!
//! A node's verdict log is the substrate, and this module holds BOTH
//! shapes derived from it: the comparison above ([`Comparison`], read
//! by [`FlipSet`])
//! and the ordered STRICT form at the foot of this file
//! ([`VerdictVector`], keyed by [`VerdictVectorKey`]). They answer
//! different questions and neither subsumes the other —
//! [`VerdictVector`]'s docs argue the split — but they share an outcome
//! tag ([`RunStatus`]) and they are read off the same runs, so they are
//! argued against each other here rather than drifting apart in two
//! modules.
//!
//! The ε audit's cross-process seam is a third projection, the
//! per-predicate sign POPULATIONS ([`VerdictSummary`]), persisted
//! because one process hosts one ε. Its diff ([`diff_summaries`])
//! reports where counts moved between signs ([`SummaryShift`]), which
//! is not a flip: instances of one predicate can trade signs (a through
//! slot becoming a blind pocket trades convex corners for concave ones)
//! with no decision turning. A node's escalations
//! ([`crate::eval::NodeValue::escalations`], the frame's other channel)
//! are not persisted either and have no population form: an escalation
//! is a fact about one run at one box, read in hand by the subdivision
//! driver, never a population to compare across runs.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::k_stats::{CandidateRead, Mark, MarkItem, Role, Site, Verdict};
use geom_core::{Decide, Sign};

use crate::eval::{Evaluation, KeyHasher, NodeStanding};
use crate::node::RecipeNodeId;

/// A node's outcome in one run — the tag every derived form carries:
/// [`NodeVerdictDelta`]'s, the population form's
/// [`NodeVerdicts::status`] and the strict form's
/// [`VerdictRow::outcome`]. `Ok`, or the kind of the node's
/// [`NodeStanding`] (`Absent` is its `NotInDocument`), read off
/// [`Evaluation::usable`] by [`status`], so the forms cannot disagree
/// about a node's standing.
///
/// Serializable: it rides in [`VerdictSummary`], the cross-process ε
/// audit's persist-grade seam. Its key tag bytes are chosen at
/// [`VerdictVector::key`], not derived from this enum's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RunStatus {
    /// Evaluated: to a value, or once per member. (A failed node has a
    /// record too, read by `record_in`; this tag is its standing.)
    Ok,
    /// Failed typed.
    Failed,
    /// Poisoned by an upstream failure.
    Poisoned,
    /// No result in the run: the node does not exist in that run's
    /// document.
    Absent,
    /// No result in the run, which was not asked for this node of its
    /// document ([`NodeStanding::NotAsked`]).
    NotAsked,
}

/// **One decision two runs answered with the other sign**: the
/// predicate and the two signs, where one part of a [`Comparison`] turned
/// ([`FirstTurn::Turned`]). The branch's is a node's flip, the pillar's
/// recorded change site and N5's `PredicateFlip` payload; the checks'
/// names a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerdictFlip {
    /// The predicate that turned (k_stats static name).
    pub predicate: geom_core::Predicate,
    /// The sign the old run decided.
    pub from: Sign,
    /// The sign the new run decided.
    pub to: Sign,
}

/// **One candidate of a search two runs came to differently**: clear in one
/// and standing in the other, or read by no reading in one of them
/// ([`geom_core::k_stats::read_candidate`]), where one part of a
/// [`Comparison`] first differs ([`FirstTurn::Stood`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairTurn {
    /// The search.
    pub site: Site,
    /// The candidate, by its place in the lists the search reads.
    pub pair: [u32; 2],
    /// What the old run answered.
    pub from: CandidateRead,
    /// What the new run answered.
    pub to: CandidateRead,
    /// The step it turned at, along the part it was read on
    /// ([`Parting`] says how a step counts).
    pub step: usize,
}

impl PairTurn {
    /// Whether the new run answered: a candidate it left unread is a
    /// question undecided, and no turn.
    #[must_use]
    pub fn answered(&self) -> bool {
        self.to.answered()
    }
}

/// **One run's log as the comparison walks it** ([`compare`]): a node's
/// verdicts and the candidate marks placed among them
/// ([`crate::eval::NodeValue::verdicts`], [`crate::eval::NodeValue::marks`]).
#[derive(Debug, Clone, Copy)]
pub struct Path<'a> {
    /// The verdicts, in decision order.
    pub verdicts: &'a [Verdict],
    /// The candidates the run's pruning queries handed on.
    pub marks: &'a [Mark],
}

/// **One step along a [`Path`]**: a decision, or a candidate a query
/// handed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordStep {
    /// A definite decision, its role among its fields.
    Decision(Verdict),
    /// A candidate a query handed on, or a marked test's answer.
    Candidate {
        /// The query or test.
        site: Site,
        /// What it handed on.
        item: MarkItem,
        /// The role of the decisions it feeds.
        role: Role,
    },
}

impl RecordStep {
    /// The role of the decisions the step is, or feeds.
    #[must_use]
    pub fn role(self) -> Role {
        match self {
            Self::Decision(v) => v.role,
            Self::Candidate { role, .. } => role,
        }
    }
}

impl Path<'_> {
    /// Every step in the order the run met them.
    fn walk(self) -> Vec<RecordStep> {
        let mut marks = self.marks.iter().peekable();
        let mut out = Vec::with_capacity(self.verdicts.len() + self.marks.len());
        let candidate = |m: &Mark| RecordStep::Candidate {
            site: m.site,
            item: m.item,
            role: m.role,
        };
        for (k, v) in self.verdicts.iter().enumerate() {
            while let Some(m) = marks.next_if(|m| m.before <= k) {
                out.push(candidate(m));
            }
            out.push(RecordStep::Decision(*v));
        }
        out.extend(marks.map(candidate));
        out
    }
}

/// **How two runs compare along one part's steps** (the branch or the
/// checks of a [`Comparison`]): read to the first difference and no
/// further, and named for the turn it looks for first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstTurn {
    /// The steps agree throughout.
    Agree,
    /// The first difference is one decision answered with the other
    /// sign.
    Turned(VerdictFlip),
    /// The first difference is one candidate of a search the two runs came
    /// to differently.
    Stood(PairTurn),
    /// The steps part at something that is no turn of a sign
    /// ([`Parting`]). No flip is named.
    Parted(Parting),
}

/// **Where two runs part without a turn**, along one part of a
/// [`Comparison`], each at its `step`: the index, from zero, of the first
/// difference along that part's steps (the branch: the choices and their
/// candidates; the checks: the checks and their candidates before the
/// branch's first difference), in the order each run met them, which is
/// the same index in both runs because every step before it is equal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parting {
    /// One pruning query handed on different candidates, or one marked
    /// test answered otherwise: both runs' steps there are marks of the
    /// one `site`, with different items. The log proves the parting
    /// and not a turn.
    Mark {
        /// The query or test, at the one call that asked it.
        site: Site,
        /// The step it parted at.
        step: usize,
    },
    /// The two steps differ otherwise: two predicates, a decision
    /// against a mark, marks of two different sites, or a check's turn
    /// behind an earlier difference of the whole records ([`compare`]).
    /// Something the log does not state steered the runs apart.
    Step {
        /// The step they parted at.
        step: usize,
    },
    /// One run's steps of this walk run out at `step` and the other's go
    /// on (the record itself may go on with the other walk's steps).
    Ended {
        /// The shorter walk's length.
        step: usize,
    },
}

impl Parting {
    /// The step the paths parted at.
    #[must_use]
    pub fn step(self) -> usize {
        match self {
            Self::Mark { step, .. } | Self::Step { step } | Self::Ended { step } => step,
        }
    }
}

/// **Where two runs' records part, by walk** ([`Comparison::parted`]):
/// the comparison's own [`Parting`], tagged with the walk it was read
/// along, its step counted along that walk; or a check that moved, which
/// no walk reads as a parting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartedAt {
    /// The choices and their candidates parted.
    Choices(Parting),
    /// The checks and their candidates parted, before the choices did.
    Checks(Parting),
    /// Both walks agree and the records do not: the checks are the same,
    /// in the same order, and one of them stands elsewhere against the
    /// choices (answered before a choice in one run and after it in the
    /// other).
    Moved {
        /// The checks the two records share before they differ
        /// ([`FirstDifference::checks`]): the step along the checks.
        step: usize,
    },
}

impl PartedAt {
    /// The step along the walk it is read on (the checks, for a moved
    /// check).
    #[must_use]
    pub fn step(self) -> usize {
        match self {
            Self::Choices(p) | Self::Checks(p) => p.step(),
            Self::Moved { step } => step,
        }
    }
}

impl Comparison {
    /// **Whether a decision turned**, in either part: the one test of it
    /// the readers share.
    #[must_use]
    pub fn turned(&self) -> bool {
        self.branch.turned() || self.checks.turned()
    }

    /// **Whether the new run left undecided what the old one answered**:
    /// nothing turned, and one part first differs at a search's candidate
    /// the new run could not read. Over a leaf that is a question no reading
    /// decided, whether or not the node built.
    #[must_use]
    pub fn unread(&self) -> bool {
        !self.turned() && (self.branch.unread() || self.checks.unread())
    }

    /// **Where the records part, where nothing turned**
    /// ([`Self::turned`]): the branch's parting, else the checks', else a
    /// moved check; `None` where a decision turned, a candidate is unread
    /// ([`Self::unread`]), or the two records are equal.
    #[must_use]
    pub fn parted(&self) -> Option<PartedAt> {
        match (self.branch, self.checks) {
            (FirstTurn::Turned(_) | FirstTurn::Stood(_), _)
            | (_, FirstTurn::Turned(_) | FirstTurn::Stood(_)) => None,
            (FirstTurn::Parted(p), FirstTurn::Agree | FirstTurn::Parted(_)) => {
                Some(PartedAt::Choices(p))
            }
            (FirstTurn::Agree, FirstTurn::Parted(p)) => Some(PartedAt::Checks(p)),
            (FirstTurn::Agree, FirstTurn::Agree) => {
                self.first.map(|f| PartedAt::Moved { step: f.checks })
            }
        }
    }
}

impl FirstTurn {
    /// Whether this part turned: a decision, or a search's candidate the
    /// new run answered.
    #[must_use]
    pub fn turned(self) -> bool {
        match self {
            Self::Turned(_) => true,
            Self::Stood(pair) => pair.answered(),
            Self::Agree | Self::Parted(_) => false,
        }
    }

    /// Whether this part first differs at a candidate the new run left
    /// unread.
    #[must_use]
    pub fn unread(self) -> bool {
        matches!(self, Self::Stood(pair) if !pair.answered())
    }

    /// The decision that turned, where this part turned at one: a choice
    /// in the branch, a check in the checks.
    #[must_use]
    pub fn flip(self) -> Option<VerdictFlip> {
        match self {
            Self::Turned(flip) => Some(flip),
            Self::Agree | Self::Stood(_) | Self::Parted(_) => None,
        }
    }

    /// The query and the step, where the paths part at a mark
    /// ([`Parting::Mark`]) or at a search's candidate ([`Self::Stood`]).
    #[must_use]
    pub fn mark(self) -> Option<(Site, usize)> {
        match self {
            Self::Parted(Parting::Mark { site, step })
            | Self::Stood(PairTurn { site, step, .. }) => Some((site, step)),
            Self::Agree
            | Self::Turned(_)
            | Self::Parted(Parting::Step { .. } | Parting::Ended { .. }) => None,
        }
    }
}

/// **What two runs' records of one node say about each other**, the one
/// comparison every reader of "what turned at this node" projects
/// ([`compare`]). Two parts, each read to its first difference and no
/// further:
///
/// - the **branch**, along the choices and the candidates handed to
///   choices: where the two runs' builds part. Only a choice can change
///   what a node builds, so this is the part a name's vanishing reads.
/// - the **checks**, along the checks and the candidates handed to
///   checks, over the stretch of each record before the branch's first
///   difference (the whole record where the branch agrees). Past its
///   first difference nothing is read: a check cannot change what is
///   built, but it can change which checks follow (a reader that casts
///   one ray after another logs the same names for each), so a later
///   same-named entry can be another question. That first difference is
///   a turn only on the condition [`compare`] states; where it is not,
///   the checks part ([`Parting::Step`], its step counted along the
///   checks), and where the records actually parted is
///   [`Comparison::first`].
///
/// Beside them, where the whole records first differ, and the entries
/// there. Where nothing turned, [`Comparison::parted`] names the walk that
/// parted: what the drive's [`crate::drive::RefusalReason::Parted`] says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comparison {
    /// Along the choices and their candidates.
    pub branch: FirstTurn,
    /// Along the checks and their candidates, before the branch's first
    /// difference.
    pub checks: FirstTurn,
    /// Where the whole records first differ, every step read; `None`
    /// where they are equal.
    pub first: Option<FirstDifference>,
}

/// **Where two whole records first differ**: the step, from zero, and
/// each run's entry there (`None` where its record ended).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstDifference {
    /// The step along the whole record.
    pub step: usize,
    /// The checks and checks' candidates the two records share before
    /// it: the step along the checks.
    pub checks: usize,
    /// The old run's entry.
    pub old: Option<RecordStep>,
    /// The new run's entry.
    pub new: Option<RecordStep>,
}

/// **The comparison of two runs' records** ([`Comparison`]): one walk of
/// each record, split by role.
///
/// The checks' first difference is a turn only where it is also where
/// the whole records first differ: a check behind an earlier difference
/// (one that changed sides of a choice, say) follows a stretch the two
/// runs did not take alike, so it may answer another question, and the
/// checks part there instead. Where both walks agree and the records do
/// not, a check stands elsewhere against the choices: no walk parts, and
/// [`Comparison::parted`] names it [`PartedAt::Moved`]. So records that
/// differ turn, part in one walk, or hold a moved check.
fn env_n(k: &str, d: usize) -> usize {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}
#[must_use]
pub fn compare(old: Path<'_>, new: Path<'_>) -> Comparison {
    let (old, new) = (old.walk(), new.walk());
    let first = first_index(&old, &new).map(|step| FirstDifference {
        step,
        checks: old[..step]
            .iter()
            .filter(|e| e.role() == Role::Check)
            .count(),
        old: old.get(step).copied(),
        new: new.get(step).copied(),
    });
    let choices = |walk: &[RecordStep]| -> Vec<RecordStep> {
        walk.iter()
            .copied()
            .filter(|e| e.role() == Role::Choice)
            .collect()
    };
    let (branch, at) = first_of(&choices(&old), &choices(&new));
    if std::env::var_os("RV_PART").is_some() && matches!(branch, FirstTurn::Parted(_)) {
        let (a, b) = (choices(&old), choices(&new));
        let k = at.unwrap_or(0);
        for i in k.saturating_sub(env_n("RV_BEFORE", 4))..k + env_n("RV_AFTER", 3) {
            println!("PART {i}: {:?}\n   || {:?}", a.get(i), b.get(i));
        }
    }
    // A run's checks, each beside its index along the whole record, before
    // its `at`-th choice step; every check where the branch agrees.
    let stretch = |walk: &[RecordStep]| -> (Vec<usize>, Vec<RecordStep>) {
        let mut seen = 0;
        walk.iter()
            .copied()
            .enumerate()
            .take_while(|&(_, e)| {
                let before = at.is_none_or(|at| seen < at || e.role() != Role::Choice);
                seen += usize::from(e.role() == Role::Choice);
                before
            })
            .filter(|&(_, e)| e.role() == Role::Check)
            .unzip()
    };
    let ((old_at, old_checks), (new_at, new_checks)) = (stretch(&old), stretch(&new));
    let checks = match first_of(&old_checks, &new_checks) {
        (FirstTurn::Turned(_) | FirstTurn::Stood(_), Some(k))
            if !first.is_some_and(|f| old_at[k] == f.step && new_at[k] == f.step) =>
        {
            FirstTurn::Parted(Parting::Step { step: k })
        }
        (read, _) => read,
    };
    Comparison {
        branch,
        checks,
        first,
    }
}

/// The first index at which two sequences differ: where an entry
/// differs, or the shorter's end; `None` where they are equal.
fn first_index<E: PartialEq>(old: &[E], new: &[E]) -> Option<usize> {
    match old.iter().zip(new).position(|(a, b)| a != b) {
        Some(k) => Some(k),
        None if old.len() == new.len() => None,
        None => Some(old.len().min(new.len())),
    }
}

/// The first difference of two runs' steps of one role, and its index
/// along them.
fn first_of(old: &[RecordStep], new: &[RecordStep]) -> (FirstTurn, Option<usize>) {
    let Some(step) = first_index(old, new) else {
        return (FirstTurn::Agree, None);
    };
    if let Some(turn) = pair_turn(old.get(step), new.get(step), step) {
        return (FirstTurn::Stood(turn), Some(step));
    }
    let read = match (old.get(step), new.get(step)) {
        (Some(RecordStep::Decision(a)), Some(RecordStep::Decision(b)))
            if a.predicate == b.predicate =>
        {
            FirstTurn::Turned(VerdictFlip {
                predicate: a.predicate,
                from: a.sign,
                to: b.sign,
            })
        }
        (
            Some(&RecordStep::Candidate { site, .. }),
            Some(&RecordStep::Candidate { site: other, .. }),
        ) if site == other => FirstTurn::Parted(Parting::Mark { site, step }),
        (Some(_), Some(_)) => FirstTurn::Parted(Parting::Step { step }),
        _ => FirstTurn::Parted(Parting::Ended { step }),
    };
    (read, Some(step))
}

/// **The candidate two runs came to differently at one step**, where one
/// of them holds a candidate's name there ([`MarkItem::Named`]) and the
/// other passes the place by, or holds it read otherwise.
///
/// Every step before it is equal, so both runs had closed the same
/// candidates of the same search ([`MarkItem::Closed`]) and were reading on
/// in it: the name the other run lacks is a candidate it decided clear. Two
/// names of one search are read in ascending order, so the lesser is the
/// one the other run passed by. Two names of two searches at one step are
/// no turn: a search opens with its own mark ([`MarkItem::Searched`]),
/// which would differ first.
fn pair_turn(old: Option<&RecordStep>, new: Option<&RecordStep>, step: usize) -> Option<PairTurn> {
    let named = |e: Option<&RecordStep>| match e {
        Some(&RecordStep::Candidate {
            site,
            item: MarkItem::Named(read, pair),
            ..
        }) => Some((site, pair, read)),
        _ => None,
    };
    let clear = CandidateRead::Clear;
    let (site, pair, from, to) = match (named(old), named(new)) {
        (Some((a, p, from)), Some((b, q, to))) if a == b => match p.cmp(&q) {
            core::cmp::Ordering::Less => (a, p, from, clear),
            core::cmp::Ordering::Equal => (a, p, from, to),
            core::cmp::Ordering::Greater => (a, q, clear, to),
        },
        (Some((site, pair, from)), None) => (site, pair, from, clear),
        (None, Some((site, pair, to))) => (site, pair, clear, to),
        (Some(_), Some(_)) | (None, None) => return None,
    };
    Some(PairTurn {
        site,
        pair,
        from,
        to,
        step,
    })
}

/// **One node's comparison between two runs**: each run's standing, and
/// the [`Comparison`] of its records where both runs hold one
/// ([`record_in`]; a poisoned node or one a run lacks holds none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeComparison {
    /// The node's standing in the old run and in the new.
    pub standings: (RunStatus, RunStatus),
    /// Its records' comparison.
    pub records: Option<Comparison>,
}

impl NodeComparison {
    /// The flip the branch names, if the branch turned: the resolver's
    /// view.
    #[must_use]
    pub fn flip(&self) -> Option<VerdictFlip> {
        self.records.and_then(|r| r.branch.flip())
    }
}

/// **`id` compared between two runs** ([`NodeComparison`]).
#[must_use]
pub fn compare_at<T: topo::AtRestPolicy + Decide, U: topo::AtRestPolicy + Decide>(
    old: &Evaluation<T>,
    new: &Evaluation<U>,
    id: RecipeNodeId,
) -> NodeComparison {
    NodeComparison {
        standings: (status(old, id), status(new, id)),
        records: record_in(old, id)
            .zip(record_in(new, id))
            .map(|(a, b)| compare(a, b)),
    }
}

/// One node's verdict delta between two runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeVerdictDelta {
    /// The node's standing in the old run.
    pub old_status: RunStatus,
    /// The node's standing in the new run.
    pub new_status: RunStatus,
    /// The node's flip, where both runs hold its record and the branch
    /// turned ([`NodeComparison::flip`]).
    pub flip: Option<VerdictFlip>,
}

/// The diff engine's output: per-node deltas, only for nodes whose
/// standing differs or that flipped. Deterministic by construction
/// (`BTreeMap`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlipSet {
    /// The differing nodes' deltas, ascending by node id.
    pub nodes: BTreeMap<RecipeNodeId, NodeVerdictDelta>,
}

impl FlipSet {
    /// True when no node's standing differs and none flipped.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The flip at one node, if it flipped.
    pub fn flip_at(&self, node: RecipeNodeId) -> Option<VerdictFlip> {
        self.nodes.get(&node).and_then(|d| d.flip)
    }

    /// Every flip, in node id order.
    pub fn report(&self) -> Vec<(RecipeNodeId, VerdictFlip)> {
        self.nodes
            .iter()
            .filter_map(|(&id, d)| d.flip.map(|f| (id, f)))
            .collect()
    }

    /// The flips at a restricted node set (localization primitive).
    pub fn flips_on_nodes(
        &self,
        nodes: &BTreeSet<RecipeNodeId>,
    ) -> Vec<(RecipeNodeId, VerdictFlip)> {
        self.nodes
            .iter()
            .filter(|(id, _)| nodes.contains(id))
            .filter_map(|(&id, d)| d.flip.map(|f| (id, f)))
            .collect()
    }
}

/// **A node's record in `run`**: what it decided and handed on, whether
/// it evaluated (its value's log, or a family's members' logs in member
/// order) or failed ([`crate::eval::NodeError::verdicts`]). A poisoned
/// node, or one the run does not hold, has none.
pub(crate) fn record_in<T: topo::AtRestPolicy + Decide>(
    run: &Evaluation<T>,
    id: RecipeNodeId,
) -> Option<Path<'_>> {
    match run.stand(id) {
        Ok(stand) => Some(Path {
            verdicts: stand.verdicts(),
            marks: stand.marks(),
        }),
        Err(crate::NodeStanding::Failed { .. }) => run.node_error(id).map(|e| Path {
            verdicts: &e.verdicts,
            marks: &e.marks,
        }),
        Err(_) => None,
    }
}

fn status<T: topo::AtRestPolicy + Decide>(run: &Evaluation<T>, id: RecipeNodeId) -> RunStatus {
    match run.usable(id) {
        Ok(_) => RunStatus::Ok,
        // A family evaluated once per member decided what its members
        // did, each its own verdicts: it ran, as a value does.
        Err(NodeStanding::Members { .. }) => RunStatus::Ok,
        Err(NodeStanding::Failed { .. }) => RunStatus::Failed,
        Err(NodeStanding::Poisoned { .. }) => RunStatus::Poisoned,
        Err(NodeStanding::NotInDocument { .. }) => RunStatus::Absent,
        Err(NodeStanding::NotAsked { .. }) => RunStatus::NotAsked,
    }
}

const SIGNS: [Sign; 3] = [Sign::Negative, Sign::Zero, Sign::Positive];

/// THE sign ladder, in both places a sign is turned into a number: the
/// column a verdict is counted in
/// ([`NodeVerdicts::populations`], indexed Negative/Zero/Positive) and,
/// plus one, the tag byte [`VerdictVector::key`] writes for it. The
/// offset is what the minted keys carry, so it is fixed rather than
/// free; the ladder itself is written once so the two cannot drift.
fn sign_ix(s: Sign) -> usize {
    match s {
        Sign::Negative => 0,
        Sign::Zero => 1,
        Sign::Positive => 2,
    }
}

/// Diffs two evaluations' verdict logs (spec D2 — THE engine, built
/// once): each node's [`compare_at`], kept where the standings differ or
/// the branch turned. Scalar-generic on BOTH sides independently, and
/// the caller chooses what the two runs differ by (parameter edit, ε
/// change, recipe edit). Two runs at two scalars need not log the same
/// decisions: a lane can run a pass, or take a route, the other does not
/// (`work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`
/// measures them), and the candidate marks are not scalar-independent
/// either (an Interval run's boxes cover its whole parameter box, so its
/// pruning queries can hand on candidates an f64 run at one point of
/// that box prunes). Such runs mostly part rather than turn
/// ([`FirstTurn::Parted`]), but not always: where one run skips a
/// same-named decision the other makes, the two can meet that predicate
/// at one step with two signs and read as a turn though no question was
/// answered otherwise (the same row; a marked filter is the repair).
///
/// **It keeps only the branch's turns** ([`NodeComparison::flip`]): a
/// check is never why a name vanished. A node whose branch parts records
/// no flip here, the same as one whose branch agrees. A reader that needs
/// the parting reads [`compare_at`], as the resolver's parting rung does
/// (N5, `Diagnosis::Parted`).
pub fn diff_verdicts<T: topo::AtRestPolicy + Decide, U: topo::AtRestPolicy + Decide>(
    old: &Evaluation<T>,
    new: &Evaluation<U>,
) -> FlipSet {
    let ids: BTreeSet<RecipeNodeId> = old
        .stands()
        .map(|(id, _)| id)
        .chain(new.stands().map(|(id, _)| id))
        .collect();
    let mut out = BTreeMap::new();
    for id in ids {
        let compared = compare_at(old, new, id);
        let ((old_status, new_status), flip) = (compared.standings, compared.flip());
        if old_status != new_status || flip.is_some() {
            out.insert(
                id,
                NodeVerdictDelta {
                    old_status,
                    new_status,
                    flip,
                },
            );
        }
    }
    FlipSet { nodes: out }
}

/// A verdict log's per-predicate sign populations, checks and choices
/// alike — the projection [`verdict_summary`] persists and
/// [`diff_populations`] compares.
fn populations(log: &[Verdict]) -> BTreeMap<geom_core::Predicate, [u32; 3]> {
    let mut m: BTreeMap<geom_core::Predicate, [u32; 3]> = BTreeMap::new();
    for v in log {
        m.entry(v.predicate).or_default()[sign_ix(v.sign)] += 1;
    }
    m
}

/// The population diff ([`diff_summaries`]): per-predicate sign
/// populations cancel matched signs; residuals pair canonically
/// (ascending sign order, old against new) into shifts with
/// multiplicity; unbalanced totals report as divergence. A shift is
/// where counts moved, not a decision that turned (module docs).
#[allow(clippy::type_complexity)]
fn diff_populations(
    pa: &BTreeMap<String, [u32; 3]>,
    pb: &BTreeMap<String, [u32; 3]>,
) -> (Vec<(String, Sign, Sign, u32)>, Vec<(String, u32, u32)>) {
    let mut shifts = Vec::new();
    let mut diverged = Vec::new();
    let predicates: BTreeSet<&String> = pa.keys().chain(pb.keys()).collect();
    for predicate in predicates {
        let ca = pa.get(predicate).copied().unwrap_or_default();
        let cb = pb.get(predicate).copied().unwrap_or_default();
        if ca == cb {
            continue;
        }
        // Residuals after matched signs cancel.
        let mut old_surplus = Vec::new();
        let mut new_surplus = Vec::new();
        for s in SIGNS {
            let (x, y) = (ca[sign_ix(s)], cb[sign_ix(s)]);
            if x > y {
                old_surplus.push((s, x - y));
            } else if y > x {
                new_surplus.push((s, y - x));
            }
        }
        // Canonical pairing: ascending sign order both sides; grouped
        // runs zip into shifts with multiplicity.
        let mut oi = old_surplus.into_iter();
        let mut ni = new_surplus.into_iter();
        let (mut o, mut n) = (oi.next(), ni.next());
        while let (Some((fs, fc)), Some((ts, tc))) = (o, n) {
            let take = fc.min(tc);
            shifts.push((predicate.clone(), fs, ts, take));
            o = if fc > take {
                Some((fs, fc - take))
            } else {
                oi.next()
            };
            n = if tc > take {
                Some((ts, tc - take))
            } else {
                ni.next()
            };
        }
        // Unbalanced totals = an instance-count change.
        let (ta, tb) = (ca.iter().sum::<u32>(), cb.iter().sum::<u32>());
        if ta != tb {
            diverged.push((predicate.clone(), ta, tb));
        }
    }
    (shifts, diverged)
}

/// One node's verdict POPULATIONS in one run — status plus, for each
/// predicate name, its (Negative, Zero, Positive) instance counts.
/// The persist-grade projection of a run's verdict log: everything
/// the population diff needs, nothing else (no values — N2).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeVerdicts {
    /// The node's standing.
    pub status: RunStatus,
    /// Per-predicate sign populations, indexed Negative/Zero/Positive.
    #[serde(with = "crate::persist::strict::populations")]
    pub populations: BTreeMap<String, [u32; 3]>,
}

/// A whole run's verdict populations by node (M4 PR 6 spec D4): the
/// SERIALIZABLE run summary the SetTolerance audit ships between
/// processes. One process hosts one ε, so the two runs of an ε audit
/// can never share an address space; each run summarizes itself with
/// [`verdict_summary`], and [`diff_summaries`] reports where each
/// predicate's sign counts moved.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerdictSummary {
    /// Per-node populations (every node in the run's order).
    #[serde(with = "crate::persist::strict::summary_nodes")]
    pub nodes: BTreeMap<RecipeNodeId, NodeVerdicts>,
}

/// Projects an evaluation onto its serializable verdict populations.
pub fn verdict_summary<T: topo::AtRestPolicy + Decide>(run: &Evaluation<T>) -> VerdictSummary {
    let mut nodes = BTreeMap::new();
    for &id in &run.order {
        let populations: BTreeMap<String, [u32; 3]> = run
            .stand(id)
            .ok()
            .map(|stand| {
                populations(stand.verdicts())
                    .into_iter()
                    .map(|(predicate, counts)| (predicate.name().to_owned(), counts))
                    .collect()
            })
            .unwrap_or_default();
        nodes.insert(
            id,
            NodeVerdicts {
                status: status(run, id),
                populations,
            },
        );
    }
    VerdictSummary { nodes }
}

/// **Where one predicate's counts moved between signs** in a summary
/// diff: `count` more instances decided `to` in the new run, and that
/// many fewer `from`, net (the audit report's row). Not a flip: the
/// instances may be different decisions, one gone and another of the
/// other sign come (module docs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryShift {
    /// The predicate whose counts moved.
    pub predicate: String,
    /// The sign the old run decided more often.
    pub from: Sign,
    /// The sign the new run decided more often.
    pub to: Sign,
    /// How many instances moved (net).
    pub count: u32,
}

/// A predicate whose instance count differs between two summarized
/// runs at one node: it ran a different number of times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryDivergence {
    /// The structurally-diverged predicate.
    pub predicate: String,
    /// Its instance count in the old run.
    pub old_count: u32,
    /// Its instance count in the new run.
    pub new_count: u32,
}

/// One node's delta between two summarized runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryDelta {
    /// The node's standing in the old run (`Absent` when the node has
    /// no row there).
    pub old_status: RunStatus,
    /// The node's standing in the new run.
    pub new_status: RunStatus,
    /// Net count moves between signs, canonical order.
    pub shifts: Vec<SummaryShift>,
    /// Count-changed predicates, ordered by name.
    pub diverged: Vec<SummaryDivergence>,
}

/// The summary diff's output: per node, where its counts moved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SummaryDiff {
    /// The differing nodes' deltas, ascending by node id.
    pub nodes: BTreeMap<RecipeNodeId, SummaryDelta>,
}

impl SummaryDiff {
    /// True when nothing differs: no standing, no count.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Every shift, deterministically ordered — the SetTolerance audit's
    /// report (spec D4/D6.2).
    pub fn report(&self) -> Vec<(RecipeNodeId, SummaryShift)> {
        self.nodes
            .iter()
            .flat_map(|(&id, d)| d.shifts.iter().map(move |f| (id, f.clone())))
            .collect()
    }
}

/// Diffs two runs' serialized verdict summaries — the SetTolerance
/// audit's engine call (M4 PR 6 spec D4): where each node's counts
/// moved ([`diff_populations`]). The summaries typically come from two
/// processes committed to different ε values.
pub fn diff_summaries(old: &VerdictSummary, new: &VerdictSummary) -> SummaryDiff {
    let ids: BTreeSet<RecipeNodeId> = old.nodes.keys().chain(new.nodes.keys()).copied().collect();
    let mut out = BTreeMap::new();
    let empty: BTreeMap<String, [u32; 3]> = BTreeMap::new();
    for id in ids {
        let (old_status, pa) = old
            .nodes
            .get(&id)
            .map_or((RunStatus::Absent, &empty), |n| (n.status, &n.populations));
        let (new_status, pb) = new
            .nodes
            .get(&id)
            .map_or((RunStatus::Absent, &empty), |n| (n.status, &n.populations));
        let (shifts, diverged) = if old_status == RunStatus::Ok && new_status == RunStatus::Ok {
            diff_populations(pa, pb)
        } else {
            (Vec::new(), Vec::new())
        };
        let delta = SummaryDelta {
            old_status,
            new_status,
            shifts: shifts
                .into_iter()
                .map(|(predicate, from, to, count)| SummaryShift {
                    predicate,
                    from,
                    to,
                    count,
                })
                .collect(),
            diverged: diverged
                .into_iter()
                .map(|(predicate, old_count, new_count)| SummaryDivergence {
                    predicate,
                    old_count,
                    new_count,
                })
                .collect(),
        };
        if delta.old_status != delta.new_status
            || !delta.shifts.is_empty()
            || !delta.diverged.is_empty()
        {
            out.insert(id, delta);
        }
    }
    SummaryDiff { nodes: out }
}

// ---------------------------------------------------------------
// The STRICT form of the same substrate.
// ---------------------------------------------------------------

/// One node's row of a [`VerdictVector`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerdictRow {
    /// The node.
    pub node: RecipeNodeId,
    /// Its standing in the run.
    pub outcome: RunStatus,
    /// Every definite decision it made, choices and checks, in decision
    /// order.
    pub verdicts: Vec<Verdict>,
    /// Every candidate a search of its named, standing or unread, in the
    /// order they were read, each at its place among the verdicts
    /// ([`Mark::candidate`]).
    pub named: Vec<Mark>,
}

/// An evaluation's verdict vector: one [`VerdictRow`] per node, in the
/// evaluation's deterministic order.
///
/// Float-free, so equality is exact and means what it says. This is the
/// object leaf certification compares, and the ONLY thing it compares.
///
/// # Why this is not [`NodeVerdicts`], one module over
///
/// Two shapes, two questions, over one substrate — a node's verdict
/// log ([`crate::eval::NodeValue::verdicts`]).
///
/// - **"Is this leaf the witness build?"** wants the STRICTEST
///   available test, because a false yes is a false certificate. Order
///   included, roles included, checks included, outcome tags included,
///   no cancellation anywhere: that is this type, and it is what `drive`
///   gates on.
/// - **"What differs, and what should the report call it?"** wants the
///   first decision that steered the two runs apart — this module's
///   comparison of the two records ([`compare`]: the branch along the
///   choices, the checks before it), which `drive::FlipEvidence`
///   names its turns by.
///
/// That comparison is deliberately WEAKER (each part reads nothing past
/// its first difference), so it can
/// name but must not gate; this form cannot explain a difference it
/// detects, so it gates but does not name. Neither subsumes the other, and neither is a
/// rounding of the other: `crates/editor-core/tests/props_verdict_shapes.rs`
/// is the asymmetry as rows — logs the engine names no flip in whose
/// keys here differ.
///
/// **Which marks the certificate holds.** The names of the candidates that
/// stand or were left unread ([`VerdictRow::named`]) and no other. A name is
/// what a search came to on the candidate, and one left unread is no less a
/// difference than one that stands. Without the names a leaf whose pin
/// rests on another block than its witness's would read as its witness,
/// since the readings of two contacts are alike, verdict for verdict.
///
/// The marks of a pruning query's own list it omits. A leaf is the
/// witness build when its decisions are the witness's, row for row:
/// every decision a pruning query steered is among them, so pruning that
/// differs shows here as rows that differ, and a mark would add nothing
/// a false yes could slip past. A mark is not scalar-independent either
/// (an Interval leaf's boxes cover its box, so its queries can hand on
/// candidates the f64 witness prunes, then decide nothing about them),
/// and hashing marks would refuse leaves that decided exactly what the
/// witness decided. The marks are the naming reading's: they keep the
/// comparison from naming a turn between two different candidates, which
/// a gate that compares whole logs never does.
///
/// **Not the persisted shape.** [`VerdictSummary`] is: it is the one
/// form with a serde derive and the one the strict codecs in
/// `crate::persist::strict` carry, because a cross-process ε audit
/// ships populations. This vector is DERIVED at every use, from a run
/// in hand, and stored nowhere (E10); a certified leaf keeps only its
/// [`VerdictVectorKey`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VerdictVector {
    /// The rows, in evaluation order.
    pub rows: Vec<VerdictRow>,
}

impl VerdictVector {
    /// The vector of an evaluation, in its own `order`.
    ///
    /// Every node of the order gets a row, tagged with [`status`]' four-
    /// way standing — the same standing the population form records.
    /// The verdict rows alone do not separate "this node built and
    /// decided nothing" from "this node failed before deciding
    /// anything", and a certificate that could not tell those apart
    /// would certify a leaf whose build refused; the tag closes that.
    pub fn of<T: topo::AtRestPolicy + Decide>(ev: &Evaluation<T>) -> Self {
        let rows = ev
            .order
            .iter()
            .map(|&node| VerdictRow {
                node,
                outcome: status(ev, node),
                verdicts: ev
                    .stand(node)
                    .map_or_else(|_| Vec::new(), |stand| stand.verdicts().to_vec()),
                named: ev.stand(node).map_or_else(
                    |_| Vec::new(),
                    |stand| {
                        let names = |m: &Mark| m.candidate().is_some();
                        stand.marks().iter().copied().filter(names).collect()
                    },
                ),
            })
            .collect();
        Self { rows }
    }

    /// **Where `self` and `other` differ, by node**, in row order: for
    /// each index both hold whose rows differ, `self`'s row's node (where
    /// the two rows name different nodes, `other`'s is not listed), then
    /// the nodes of the rows the longer vector holds past the shorter's
    /// end. Empty exactly where the vectors are equal.
    #[must_use]
    pub fn differing(&self, other: &Self) -> Vec<RecipeNodeId> {
        let (long, short) = if self.rows.len() >= other.rows.len() {
            (self, other)
        } else {
            (other, self)
        };
        self.rows
            .iter()
            .zip(&other.rows)
            .filter(|(a, b)| a != b)
            .map(|(a, _)| a.node)
            .chain(long.rows[short.rows.len()..].iter().map(|r| r.node))
            .collect()
    }

    /// The vector's content key — the `verdict_vector_key` a certified
    /// leaf carries. Derived, never persisted (E10).
    pub fn key(&self) -> VerdictVectorKey {
        let mut h = KeyHasher::new();
        h.write_tag(0xE6);
        h.write_u64(self.rows.len() as u64);
        for row in &self.rows {
            h.write_id(row.node.0);
            // The tag alphabet is hand-written literals, so the enum's
            // declaration order decides nothing: reordering
            // [`RunStatus`] moves no key. `Ok`/`Failed`/`Poisoned` carry
            // the bytes every key already minted was built from, and
            // the rest are appended rather than inserted. The match is
            // exhaustive, which is what forces a new variant to be given
            // a byte here before it can reach a key.
            h.write_tag(match row.outcome {
                RunStatus::Ok => 1,
                RunStatus::Failed => 2,
                RunStatus::Poisoned => 3,
                RunStatus::Absent => 4,
                RunStatus::NotAsked => 5,
            });
            h.write_u64(row.verdicts.len() as u64);
            for v in &row.verdicts {
                h.write_str(v.predicate.name());
                h.write_tag(sign_tag(v.sign));
                h.write_tag(match v.role {
                    Role::Choice => 1,
                    Role::Check => 2,
                });
            }
            h.write_u64(row.named.len() as u64);
            for m in &row.named {
                h.write_u64(m.before as u64);
                h.write_str(m.site.name);
                if let Some((read, [i, j])) = m.candidate() {
                    h.write_tag(match read {
                        CandidateRead::Clear => 0,
                        CandidateRead::Stands => 1,
                        CandidateRead::Unread => 2,
                        CandidateRead::Undecided => 3,
                    });
                    h.write_u64(u64::from(i));
                    h.write_u64(u64::from(j));
                }
                h.write_tag(match m.role {
                    Role::Choice => 1,
                    Role::Check => 2,
                });
            }
        }
        VerdictVectorKey(h.finish().0)
    }
}

/// The identity of a [`VerdictVector`] — what a certified leaf carries
/// instead of a copy of the vector, since every certified leaf's vector
/// is the witness's by definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VerdictVectorKey(pub u128);

/// The key's bits in hex, as a goldened report spells it.
impl core::fmt::LowerHex for VerdictVectorKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::LowerHex::fmt(&self.0, f)
    }
}

fn sign_tag(s: Sign) -> u8 {
    sign_ix(s) as u8 + 1
}
