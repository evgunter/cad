//! What is drawn, as one value: the index the picture is made of, the run
//! it is of, and what that run's checks said.
//!
//! Three things are in hand at once while the document moves: the run that
//! landed last, the one whose picture is up, and, where the checks take
//! longer than the picture, the one whose checks were last in. Everything
//! a person sees reads [`Drawn`]; everything that acts, and every pick,
//! reads the session's landed run, and only while that is the run drawn.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Unbounded};
use std::rc::Rc;
use std::sync::Arc;

use pncad::document::RecipeNodeId;

use crate::evalseam::Retired;
use crate::frame::{self, Badge, CheckRow};
use crate::generation::{Generation, Landed};
use crate::nodes::NodeRow;
use crate::pickindex::{LastDrawn, PickIndex, PictureKey, Waited};
use crate::recourse::Offer;
use crate::session::{Current, DocSession, LandedRun};

/// **How long work runs before the window says that it does**, in seconds:
/// before the picture marks a body as one from before the document as it
/// stands, and before a badge says pending. Quicker than that, a mark would
/// only blink.
pub(super) const GLANCE: f64 = 0.2;

/// A wait, for a mark to say once it is long ([`GLANCE`]).
#[derive(Clone, Copy, Debug, Default)]
struct Wait {
    since: Option<f64>,
}

impl Wait {
    /// Whether what `waits` at `now` has for long. A wait goes on from one
    /// frame to the next, whatever it is for by then: checks that a drag
    /// starts again at every step are one wait.
    fn is_long(&mut self, waits: bool, now: f64) -> bool {
        self.since = waits.then(|| self.since.unwrap_or(now));
        self.since.is_some_and(|since| now - since >= GLANCE)
    }

    /// How long until the mark is due, where one is.
    fn due(&self, now: f64) -> Option<f64> {
        self.since
            .map(|since| since + GLANCE - now)
            .filter(|left| *left > 0.0)
    }
}

/// **Since when a run and each node that runs in it have gone on**, for the
/// toolbar to tell of what has for long ([`GLANCE`]).
#[derive(Debug, Default)]
pub(super) struct Telling {
    run: Option<(Generation, f64)>,
    nodes: BTreeMap<RecipeNodeId, f64>,
    /// Whether the run was told of, and whether the one before it was.
    told: bool,
    told_before: bool,
}

/// What to tell of a run that goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Told {
    /// Nothing yet: it may be over at once. Whether the run `before` it was
    /// told of, as this one may well be then.
    Nothing { before: bool },
    /// How far it has come.
    Count,
    /// That, and this node of those that run.
    Naming(RecipeNodeId),
}

impl Telling {
    /// What to tell at `now` of the run of `generation`, in which `running`
    /// run, the first to start ahead. Each run is a wait of its own, so a drag
    /// of quick runs tells nothing.
    pub(super) fn tells(
        &mut self,
        generation: Generation,
        running: &[RecipeNodeId],
        now: f64,
    ) -> Told {
        let since = match self.run {
            Some((of, since)) if of == generation => since,
            _ => {
                *self = Self {
                    run: Some((generation, now)),
                    told_before: self.told,
                    ..Self::default()
                };
                now
            }
        };
        self.nodes.retain(|node, _| running.contains(node));
        for &node in running {
            self.nodes.entry(node).or_insert(now);
        }
        let long = |since: f64| now - since >= GLANCE;
        if !long(since) {
            return Told::Nothing {
                before: self.told_before,
            };
        }
        self.told = true;
        (running.iter())
            .find(|node| long(self.nodes[node]))
            .map_or(Told::Count, |&node| Told::Naming(node))
    }
}

/// **What the checks of one run said**, in words and in the acts they were
/// last read with, so nothing in it holds the run.
#[derive(Debug, Default)]
pub(super) struct ChecksSaid {
    /// What it was read of: the run in its state, and whether its acts
    /// were read with it.
    of: Option<((Landed, u32), bool)>,
    /// The product's badge.
    pub(super) product: Option<Badge>,
    /// What a product that does not gather offers.
    pub(super) recourse: Vec<Offer>,
    /// The at-rest badge, where one is taken.
    pub(super) at_rest: Option<Badge>,
    /// The checks badge; `None` before a run landed.
    pub(super) checks: Option<Badge>,
    /// Whether that badge counts anything, or says why it cannot.
    counts: bool,
    /// The registry's refusal.
    pub(super) refused: Option<String>,
    /// Whether there is a report, and so rows to list or none.
    pub(super) reported: bool,
    /// The Checks window's rows.
    pub(super) rows: Vec<CheckRow>,
    /// Why nothing checks the run, where nothing does.
    pub(super) unchecked: Option<&'static str>,
    /// Its line for the checks of the report that still run.
    pub(super) pending: Option<String>,
    /// Its line for the checks turned off.
    pub(super) skipped: Option<String>,
}

/// **What is drawn** (the module's docs).
#[derive(Debug, Default)]
pub(super) struct Drawn {
    /// The index the picture is made of. `None` for a picture no index
    /// minted the ids of: the startup mesh, an empty one, and the last
    /// picture of a document that was replaced.
    index: Option<Arc<PickIndex>>,
    /// Whether the scene of `index` was refused, so that the picture is
    /// empty and no index minted its ids.
    refused: bool,
    /// The run the picture is of, and the landed one while there is no
    /// index.
    ///
    /// **This is what holds an earlier evaluation**: one while its picture
    /// is up, and no longer.
    run: Option<Arc<LandedRun>>,
    /// The runs a later one replaced whose index is still being built: at
    /// most the one the seam builds and the one it builds next.
    coming: Vec<Arc<LandedRun>>,
    /// The run's requirements ([`DocSession::requirement_rows`]).
    pub(super) requirements: Rc<Vec<(pncad::document::RecipeNodeId, NodeRow)>>,
    /// What the checks said: of the run drawn from when they are in, and
    /// until then of the one before.
    pub(super) said: ChecksSaid,
    /// The wait for the checks of the run drawn.
    checking: Wait,
    /// The wait for the document's own run to be drawn.
    behind: Wait,
    /// Whether the rows' line says they are of an earlier document.
    pub(super) says_behind: bool,
    /// The last body drawn of each node of the picture, drawn or stood in
    /// for: what stands in the place of one that is being worked out again.
    /// It holds the picture's nodes and no others.
    last: LastDrawn,
    /// Since when what is drawn of each node that is being worked out has
    /// been out of date.
    awaited: BTreeMap<RecipeNodeId, f64>,
    /// The nodes marked, each until it is no longer among `awaited`: where
    /// one new body after another is out of date a little less and a little
    /// more than a [`GLANCE`], the mark does not blink.
    marked: BTreeSet<RecipeNodeId>,
    /// When each document was first shown, by the generation asked for it,
    /// from the one after the oldest body drawn on.
    shown: BTreeMap<Generation, f64>,
    /// The time of this frame.
    now: f64,
    /// Where the indexes and the runs that were replaced go.
    retired: Retired,
}

impl Drawn {
    /// Nothing is drawn and nothing said, as before the first document.
    pub(super) fn starts_over(&mut self) {
        self.shows_index(None);
        self.shows_run(None);
        // What frees is kept: to let it go is to wait for it.
        let retired = core::mem::take(&mut self.retired);
        *self = Self {
            retired,
            ..Self::default()
        };
    }

    /// The index the picture is made of.
    pub(super) fn index(&self) -> Option<&Arc<PickIndex>> {
        self.index.as_ref()
    }

    /// The identity of the picture ([`PickIndex::key`]).
    pub(super) fn key(&self) -> Option<PictureKey> {
        (self.index.as_ref())
            .filter(|_| !self.refused)
            .map(|index| index.key())
    }

    /// The scene of the index was refused, or was made.
    pub(super) fn refused(&mut self, refused: bool) {
        self.refused = refused;
    }

    /// The run the picture is of.
    pub(super) fn generation(&self) -> Option<Generation> {
        self.index.as_ref().map(|index| index.generation())
    }

    /// The run everything drawn speaks of.
    pub(super) fn run(&self) -> Option<&LandedRun> {
        self.run.as_deref()
    }

    /// The landed run, while it is the committed document's and the one
    /// drawn.
    pub(super) fn current<'s>(&self, session: &'s DocSession) -> Option<Current<'s>> {
        let drawn = self.run()?.generation();
        session
            .whole_run()
            .filter(|_| session.landed_generation() == Some(drawn))
    }

    /// Whether what is said is of the current run ([`Self::current`]), and so
    /// whether an act beside it can be pressed. The words outlive their run:
    /// they stand while the checks of the one drawn since are out.
    pub(super) fn live(&self, session: &DocSession) -> bool {
        let of = self.said.of.map(|((landed, _), _)| landed.run);
        self.current(session).is_some() && of.is_some() && of == session.landed_generation()
    }

    /// The landed run is `landed`: what is said is of it where it is the
    /// run drawn, with what settled into it since, or nothing is.
    pub(super) fn follow(&mut self, landed: Option<&Arc<LandedRun>>) {
        if self.index.is_none() || self.generation() == landed.map(|run| run.generation()) {
            self.shows_run(landed.cloned());
        }
    }

    /// `run` is the one drawn.
    fn shows_run(&mut self, run: Option<Arc<LandedRun>>) {
        let before = core::mem::replace(&mut self.run, run);
        if let Some(before) = before
            && !(self.run.iter()).any(|run| Arc::ptr_eq(run, &before))
        {
            self.retired.let_go(before);
        }
    }

    /// `index` is the one drawn.
    fn shows_index(&mut self, index: Option<Arc<PickIndex>>) {
        let before = core::mem::replace(&mut self.index, index);
        if let Some(before) = before
            && !(self.index.iter()).any(|index| Arc::ptr_eq(index, &before))
        {
            self.retired.let_go(before);
        }
    }

    /// A later run replaced `run`, which was landed, and whose picture may
    /// still come. Where it is the one drawn, what its checks said by then
    /// is read: a check that takes a frame is in by the next one, which in
    /// a drag has the next run.
    pub(super) fn replaced(&mut self, session: &DocSession, run: Arc<LandedRun>) {
        if self.generation() == Some(run.generation()) {
            self.shows_run(Some(Arc::clone(&run)));
            let requirements = session.requirement_rows_of(&run);
            if !self.read(&run, &requirements, None, false) {
                self.checking = Wait::default();
            }
        }
        self.coming.push(run);
    }

    /// Draw from `index`. `landed` is the landed run, and `builds` says of
    /// a run whether an index of it may still come. An index of no run in
    /// hand is not drawn.
    pub(super) fn draw(
        &mut self,
        index: Option<Arc<PickIndex>>,
        landed: Option<&Arc<LandedRun>>,
        builds: impl Fn(Generation) -> bool,
    ) {
        let run = index.as_ref().map(|index| {
            let of = index.generation();
            (landed.into_iter().chain(&self.run).chain(&self.coming))
                .find(|run| run.generation() == of)
                .cloned()
        });
        match run {
            None => self.nothing(landed),
            Some(Some(run)) => {
                if self.index.as_ref().map(|index| index.key())
                    != index.as_ref().map(|index| index.key())
                {
                    self.remember(index.as_deref());
                }
                self.shows_index(index);
                self.shows_run(Some(run));
            }
            Some(None) => {}
        }
        let gone: Vec<_> = (self.coming)
            .extract_if(.., |run| !builds(run.generation()))
            .collect();
        if !gone.is_empty() {
            self.retired.let_go(gone);
        }
    }

    /// Nothing is drawn: what is said is of the landed run.
    pub(super) fn nothing(&mut self, landed: Option<&Arc<LandedRun>>) {
        self.shows_index(None);
        self.shows_run(landed.cloned());
    }

    /// The bodies of `index` are the last drawn.
    fn remember(&mut self, index: Option<&PickIndex>) {
        let Some(index) = index else {
            return;
        };
        let before = core::mem::replace(&mut self.last, LastDrawn::by(index));
        self.retired.let_go(before);
    }

    /// The last body drawn of each node of the picture.
    pub(super) fn last(&self) -> &LastDrawn {
        &self.last
    }

    /// A frame begins at `now`.
    pub(super) fn begins(&mut self, now: f64) {
        self.now = now;
    }

    /// **Take which nodes are behind the document**, which is `document`'s:
    /// those that `landed` has no result for yet, while it goes on, those
    /// whose last body, or what they read, stands in the place of one it has, and, where a later
    /// run replaced it, those that were.
    pub(super) fn await_nodes(&mut self, landed: Option<&Arc<LandedRun>>, document: Generation) {
        self.shown.entry(document).or_insert(self.now);
        let mut behind: BTreeSet<RecipeNodeId> = BTreeSet::new();
        if let Some(run) = landed {
            if run.goes_on() {
                behind.extend(run.owes());
            }
            if run.overtaken() {
                behind.extend(self.awaited.keys().copied());
            }
            let held = (self.index.iter()).flat_map(|index| index.held());
            behind.extend(
                held.map(pncad::select::NodePick::node)
                    .filter(|&node| self.last.run_of(node) != Some(run.generation())),
            );
            behind.extend(self.index.iter().flat_map(|index| index.awaits()));
        }
        self.awaited.retain(|node, _| behind.contains(node));
        for node in behind {
            // A body is out of date from when the document was changed after
            // it, however late it came in.
            let changed = self.last.run_of(node).and_then(|of| {
                let mut later = (self.shown).range((Excluded(of), Unbounded));
                later.next().map(|(_, at)| *at)
            });
            match changed {
                Some(at) => drop(self.awaited.insert(node, at)),
                None => drop(self.awaited.entry(node).or_insert(self.now)),
            }
        }
        self.marked.retain(|node| self.awaited.contains_key(node));
        self.marked.extend(
            (self.awaited.iter())
                .filter(|(_, since)| self.now - **since >= GLANCE)
                .map(|(&node, _)| node),
        );
        let oldest = self.last.oldest().unwrap_or(document);
        self.shown.retain(|of, _| *of > oldest || *of == document);
    }

    /// **The nodes marked as being worked out**: those behind the document
    /// for a [`GLANCE`].
    pub(super) fn marked(&self) -> &BTreeSet<RecipeNodeId> {
        &self.marked
    }

    /// **The bodies the picture draws faded, and what each waits for**:
    /// those drawn for a marked node.
    pub(super) fn waiting(&self) -> BTreeMap<(RecipeNodeId, u32), Waited> {
        let overtaken = self.run().is_some_and(LandedRun::overtaken);
        (self.index.as_ref()).map_or_else(BTreeMap::new, |index| {
            index.waiting(&self.marked, overtaken)
        })
    }

    /// Let the index go until the next frame, for a row to plant a fault in
    /// the cache's.
    #[cfg(test)]
    pub(super) fn let_go(&mut self) {
        self.index = None;
    }

    /// The runs held besides the landed one.
    #[cfg(test)]
    pub(super) fn earlier(&self, landed: Option<Generation>) -> usize {
        let held: std::collections::BTreeSet<_> = (self.run.iter().chain(&self.coming))
            .map(|run| run.generation())
            .filter(|run| Some(*run) != landed)
            .collect();
        held.len()
    }

    /// **Take what the checks of the run drawn say**, where they are in;
    /// what they said of the run before stands until then, and the badge
    /// says that they run once that has taken long. `listed` is whether
    /// the rows are on screen.
    pub(super) fn read_checks(&mut self, session: &DocSession, listed: bool, now: f64) {
        let Some(run) = self.run.clone() else {
            self.starts_over();
            return;
        };
        self.requirements = Rc::new(session.requirement_rows_of(&run));
        let requirements = Rc::clone(&self.requirements);
        let current = self.current(session);
        let owed = self.read(&run, &requirements, current, listed);
        if self.checking.is_long(owed, now) || self.said.checks.is_none() {
            self.say(&run, &requirements, true);
            if !run.checked() {
                self.said.at_rest = None;
            }
        }
        let of = self.said.of.map(|((landed, _), _)| landed.run);
        let behind = of.is_some_and(|run| run != session.generation());
        self.says_behind = self.behind.is_long(behind, now);
    }

    /// Read what the checks of `run` said, whose requirements are
    /// `requirements`. Whether an answer is still owed, which the badge
    /// does not say here ([`Self::read_checks`]).
    fn read(
        &mut self,
        run: &LandedRun,
        requirements: &[(pncad::document::RecipeNodeId, NodeRow)],
        current: Option<Current<'_>>,
        listed: bool,
    ) -> bool {
        let owed = frame::RequirementCount::of(requirements).pending > 0
            || (run.checks()).is_some_and(|report| !report.pending.is_empty());
        // The badge counts what the rows below list, so it is taken with
        // them. Where they are none and more is owed, it goes on saying
        // nothing found, but never says so of rows that are gone.
        let says = frame::checks_say(run.checks(), frame::RequirementCount::of(requirements));
        if !owed || run.checked() && (says || self.said.counts) {
            self.say(run, requirements, !owed || !says);
        }
        if !run.checked() {
            return owed;
        }
        self.said.at_rest = frame::at_rest_badge(run.at_rest());
        let (doc, evaluation) = run.pair();
        self.said.product = frame::product_badge(run.product_fault(), doc);
        // Read each frame while they can be pressed: what an act is offered
        // as changes as it is tried.
        match current.and_then(Current::gather_refusal) {
            Some(ran) => {
                self.said.recourse =
                    crate::recourse::offers(crate::recourse::Failure::Run(ran)).drawn;
            }
            None if self.said.product.is_none() || current.is_some() => {
                self.said.recourse = Vec::new();
            }
            // They stand, not to be pressed.
            None => {}
        }
        let of = Some((run.state(), current.is_some()));
        // So are the rows' acts, while the rows are on screen.
        if self.said.of == of && !(listed && current.is_some()) {
            return owed;
        }
        self.said.of = of;
        self.said.refused = refusal_of(run);
        self.said.reported = run.checks().is_some();
        self.said.unchecked = run.unchecked();
        self.said.rows = run.checks().map_or_else(Vec::new, |report| {
            frame::check_rows_after(report, (doc, evaluation), current, &self.said.rows)
        });
        self.said.pending = run.checks().and_then(frame::pending_line);
        self.said.skipped = run.checks().and_then(frame::skipped_line);
        owed
    }

    /// The badge says what the checks of `run` found, and, where `pending`,
    /// that more is.
    fn say(
        &mut self,
        run: &LandedRun,
        requirements: &[(pncad::document::RecipeNodeId, NodeRow)],
        pending: bool,
    ) {
        let requirements = frame::RequirementCount::of(requirements);
        self.said.counts = frame::checks_say(run.checks(), requirements);
        self.said.checks = Some(frame::checks_badge(
            run.checks(),
            refusal_of(run).as_deref(),
            requirements,
            pending,
        ));
    }

    /// Whether the checks of the run drawn are not in, so that a badge that
    /// says nothing meanwhile keeps its room.
    pub(super) fn checking(&self) -> bool {
        self.run().is_some_and(|run| !run.checked())
    }

    /// How long until a mark of work under way is due.
    pub(super) fn mark_due(&self, now: f64) -> Option<f64> {
        let marks = (self.awaited.iter())
            .filter(|(node, _)| !self.marked.contains(node))
            .map(|(_, since)| since + GLANCE - now)
            .filter(|left| *left > 0.0);
        ([self.checking.due(now), self.behind.due(now)].into_iter())
            .flatten()
            .chain(marks)
            .reduce(f64::min)
    }
}

/// The registry's refusal of `run`, in words.
fn refusal_of(run: &LandedRun) -> Option<String> {
    let (doc, _) = run.pair();
    (run.checks_refusal()).map(|refusal| crate::nodes::said_in(doc, &refusal.spoken(doc)))
}
