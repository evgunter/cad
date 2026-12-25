//! **A takeover** (A10): copies of a body re-pointed to a result that
//! replaces it, with every reference read in those copies that the
//! result still carries rebound to the result's name for it, in one
//! action. A placement reads its body through a source (VARIABLES VR4),
//! so the re-point is a redefinition of the source, `bracket = F`: one
//! `DefineVar` per source, which every placement reading it follows, and
//! the `Rebind`s it owes.
//!
//! A re-pointed copy reads the result's table. A result that continues
//! the body it copied passes the body's names on, and the old name
//! resolves there. One that gathers it carries the name in
//! (`From { read, of }`), and either can hold it in a `Merged` set: then
//! the old name no longer resolves. A
//! selection in the source itself (a mate's `on` side, `bracket.top`)
//! reads that table too, and is rebound the same way.
//! Resolution does not follow descent on its own (N4, `[identity]`), so
//! the takeover writes the repair as the person would, an explicit
//! [`DocEdit::Rebind`] per reference, for each name that has a
//! successor ([`crate::names::successors`]). A name the result splits,
//! ties or consumes has none, and its reference stays stale with the
//! result's own diagnosis.
//!
//! **Not a refactoring.** A refactoring (`crate::refactor`) rewrites a
//! document into one that evaluates to the same shapes; a takeover
//! changes what the copies show, so it is its own door.
//!
//! **Why it does not read like [`crate::flatten`].** Flatten deletes a
//! copy, so every read of it moves to the shape it copied: each reader's
//! body read is re-authored, and a pose leaf or a pick re-anchored. A
//! takeover keeps the copy, its identity, its bundle and every read of
//! it; only what it carries changes, so only the names inside its
//! readers move. A pick of a copy is never re-pointed (D10
//! `[placement.placement]`), and a caller that would strand one
//! refuses before it gets here (the viewer's `Refusal::StrandedPick`).
//!
//! **What it evaluates.** Reading where a name went needs the result's
//! table, an evaluation of the staged document. The door runs one only
//! when something reads a copy: a selection of the document (of the
//! copy, of a copy of it — a copy carries its source's names as they
//! are, so a placement chain from the copy reads them too — of the source
//! itself, or one that embeds any of their reads), or a reader outside
//! the document that
//! holds a name on one of them (the caller's `held`, a viewer's picks).
//! Otherwise it writes the re-point alone. Its evaluation rides out
//! with the answer ([`TakenOver::evaluation`]) for the run of the
//! finished document to start from.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::edit::{DocEdit, EditError, Recorded, Recording};
use crate::names::{Entry, StableName};
use crate::node::RecipeNodeId;
use crate::program::ProfileProgram;
use crate::var::VarId;
use crate::{Doc, EvalOptions, Evaluation, KeptResults, Maintenance, Operand};
use geom_core::Tol;

/// **One copy a takeover re-pointed**: the read it copied, and the one
/// it copies now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The body read the copy copied before the takeover.
    pub was: VarId,
    /// The body read it copies now: the result's.
    pub now: VarId,
}

/// **What a takeover did**: each copy it re-pointed, where the names
/// of each copy that reads them went, and the evaluation the door read
/// that off, where it made one.
///
/// Every reference the document holds is already rebound by the
/// action's own edits. A reader that holds a name outside the document
/// (a viewer's pick of a face of a copy) follows [`Self::moved`].
#[derive(Clone, Debug, Default)]
pub struct TakenOver {
    /// Each copy re-pointed, and what it copied and copies now.
    pub copies: BTreeMap<RecipeNodeId, Taken>,
    /// Each source redefined, and each source reading one of them, with
    /// the body it read and reads now: a selection in one (a mate's `on`
    /// side) is rebound as a copy's is.
    pub sources: BTreeMap<VarId, Taken>,
    /// Where each name moved, per copy that reads it: a re-pointed
    /// copy, and each copy of a copy down its placement chain. Empty
    /// where the door did not evaluate (nothing read a copy).
    pub moved: Moved,
    /// The door's last evaluation, where it made one that nothing
    /// stopped, with the document
    /// it answers ([`Answered`]): a run of the finished document can
    /// start from it, and it answers that document's names only where
    /// the two are one.
    pub evaluation: Option<Answered>,
}

impl TakenOver {
    /// Whether the takeover re-pointed no copy.
    pub fn is_empty(&self) -> bool {
        self.copies.is_empty()
    }
}

/// **An evaluation with the document it answers**, and the resolver it
/// resolved parts through, kept together as one value from where the
/// evaluation is made: what a reader asks names of is the pair, never
/// the evaluation alone.
///
/// **Provenance is held by the type.** The fields are private and the
/// one constructor evaluates ([`Answered::evaluate`]), so no value pairs
/// an evaluation with a document it is not a run of. A takeover's last
/// round may write rebinds after its last evaluation, so the document
/// the action finishes with need not be the one this answers.
#[derive(Clone, Debug)]
pub struct Answered {
    evaluation: Arc<Evaluation<f64>>,
    doc: Arc<Doc<ProfileProgram>>,
    resolver: Option<Arc<dyn crate::part::PartResolver>>,
}

impl Answered {
    /// **`doc` evaluated** under `opts`, over its `kept` results where the
    /// caller holds some ([`crate::evaluate_kept`]): the one way to make an
    /// `Answered`.
    ///
    /// # Errors
    ///
    /// The run as far as it got, where it stopped.
    pub fn evaluate(
        doc: Arc<Doc<ProfileProgram>>,
        kept: Option<&KeptResults<f64>>,
        cancel: &crate::CancelToken,
        opts: &EvalOptions,
        tol: Tol,
    ) -> Result<Self, crate::Underway<f64>> {
        // What an action tries is no state to go back to until it is
        // recorded, and then a run of the state itself says so.
        let ran = match kept {
            Some(kept) => {
                let over = (kept, crate::RunOf::Preview);
                crate::evaluate_kept(&doc, over, cancel, opts, &crate::RunWatch::new(), tol)
            }
            None => crate::evaluate(&doc, None, cancel, opts, tol),
        };
        let evaluation = Arc::new(ran?);
        Ok(Self {
            evaluation,
            doc,
            resolver: opts.resolver.clone(),
        })
    }

    /// The evaluation.
    pub fn evaluation(&self) -> &Arc<Evaluation<f64>> {
        &self.evaluation
    }

    /// The document it is an evaluation of.
    pub fn doc(&self) -> &Arc<Doc<ProfileProgram>> {
        &self.doc
    }

    /// The resolver it resolved `InstantiatePart` nodes through.
    pub fn resolver(&self) -> &Option<Arc<dyn crate::part::PartResolver>> {
        &self.resolver
    }
}

/// **Where a takeover moved the names a copy holds**: per copy, each
/// name of the old source the result carries as one entity, and the
/// result's name for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moved(pub BTreeMap<RecipeNodeId, BTreeMap<StableName, StableName>>);

impl Moved {
    /// The name `name`, read in `copy` before the takeover, has now;
    /// `None` where the takeover did not move it.
    pub fn of(&self, copy: RecipeNodeId, name: &StableName) -> Option<&StableName> {
        self.0.get(&copy)?.get(name)
    }

    /// Whether no name moved.
    pub fn is_empty(&self) -> bool {
        self.0.values().all(BTreeMap::is_empty)
    }
}

impl Recording<'_, ProfileProgram> {
    /// **Redefine each of `sources` as a read of `result`, and rebind
    /// what read their copies** ([module docs](self)): one
    /// [`DocEdit::DefineVar`] per source (`bracket = F`, VARIABLES VR4),
    /// which re-points every placement reading it, then, where something
    /// reads a copy or selects in the source (a mate's `on` side,
    /// `bracket.top`), one [`DocEdit::Rebind`] per (selection body, name)
    /// whose name has a successor in the result, at whatever depth the
    /// selection embeds a copy's read. `held` says which drawn copies a
    /// reader outside the document holds names on. The staged document is
    /// evaluated under `opts` to read the result's table, over the
    /// document's `kept` results where its caller holds some.
    ///
    /// **A name's successor is read among the carries of each copy's old
    /// source and of `intact`**: the reads the action wrote that hold the
    /// old source's entities as themselves, under its names and where
    /// they stood — the two halves of a split of it, which hold the
    /// entities the split leaves intact. A carry from any other read is
    /// another entity (a mirror's image, a copy elsewhere, an older
    /// split's half the action did not write) and is not asked about.
    ///
    /// Which sources a takeover redefines is the caller's; the copies it
    /// re-points are every placement reading one of them, directly or
    /// through a source defined as a read of it (`spare = bracket`). A
    /// variable that is no source refuses ([`EditError::TakeOverNotASource`]).
    ///
    /// A name held where no selection holds it (an instance record's
    /// `outer`, an appearance key) is not rebound: [`DocEdit::Rebind`]
    /// reaches those only all together, whatever read each is keyed at,
    /// and the copy's old names are its source's, so the repair would
    /// also move a key the source's own read holds under the name (issue
    /// `a-takeover-leaves-payload-names-and-appearance-read-in-the-copy-stale`).
    ///
    /// # Errors
    ///
    /// [`EditError::TakeOverRepeatsCopy`] for a copy two of `sources`
    /// reach, [`EditError::TakeOverNotASource`] for a variable that is
    /// no source, and as [`Self::apply`]'s: the first door that refuses
    /// ends the action.
    pub fn take_over(
        &mut self,
        sources: &[VarId],
        result: &Operand,
        intact: &[VarId],
        (opts, cancel): (&EvalOptions, &crate::CancelToken),
        kept: Option<&KeptResults<f64>>,
        held: &dyn Fn(RecipeNodeId) -> bool,
    ) -> Result<TakenOver, EditError> {
        let mut taken = TakenOver::default();
        for &source in sources {
            if self.doc().source(source).is_none() {
                return Err(EditError::TakeOverNotASource {
                    var: self.doc().spoken_var(source),
                });
            }
            let was = self.doc().through_sources(source).read;
            let copies = self.doc().plain_copies_of(source);
            self.apply(DocEdit::DefineVar {
                var: source.into(),
                def: crate::VarDecl::Source(crate::BodyRead::plain(result.clone())),
                fresh: Vec::new(),
            })?;
            let now = self.doc().through_sources(source).read;
            for (sourced, _) in sources_reading(self.doc(), source) {
                taken.sources.insert(sourced, Taken { was, now });
            }
            for copy in copies {
                if taken.copies.insert(copy, Taken { was, now }).is_some() {
                    return Err(EditError::TakeOverRepeatsCopy {
                        node: self.doc().spoken(copy),
                    });
                }
            }
        }
        let doc = self.doc();
        let chains = chains(doc, &taken);
        // Each body that carries a copy's names as they are, by the
        // re-pointed copy whose names they are.
        let bodies: BTreeMap<VarId, RecipeNodeId> = chains
            .iter()
            .flat_map(|(&node, &root)| doc.outputs(node).into_iter().map(move |var| (var, root)))
            .collect();
        let read_inside = doc.name_carriers().any(|carrier| match carrier {
            crate::doc::NameCarrier::Select { var, name } => {
                doc.selection(var).is_some_and(|select| {
                    bodies.contains_key(&select.body.read)
                        || taken.sources.contains_key(&select.body.read)
                }) || doc
                    .read_of(carrier)
                    .spells(name)
                    .reads
                    .iter()
                    .any(|r| bodies.contains_key(r))
            }
            // Not rebound (above): nothing here to evaluate for.
            crate::doc::NameCarrier::Payload { .. } | crate::doc::NameCarrier::Store { .. } => {
                false
            }
        });
        if !read_inside && !chains.keys().any(|&node| held(node)) {
            return Ok(taken);
        }
        // A body that reads a selection the takeover moves (a fillet of
        // the copy, a mirror whose plane is on it), or reads at any
        // depth a body that does, does not evaluate until that selection
        // is rebound, so a name read in it cannot be checked in that
        // round's run. Only then does the door evaluate again, from that
        // run, and rebind what the body's table now answers; a round
        // that left no such name unchecked is the last, so where nothing
        // reads such a body the door evaluates once.
        // Each round takes the names it moved out of the document, so the
        // rounds end within the depth of the reads.
        let own = KeptResults::default();
        let kept = Some(kept.unwrap_or(&own));
        let mut run = Answered::evaluate(Arc::new(doc.clone()), kept, cancel, opts, self.tol());
        loop {
            let doc = self.doc();
            // Of a run that stopped, what settled: a name it did not get to
            // is unchecked, as one in a body that did not evaluate is.
            let settled;
            let ev = match &run {
                Ok(whole) => &**whole.evaluation(),
                Err(stopped) => {
                    settled = stopped.settled_alone();
                    &settled
                }
            };
            let mut round = rebinds_of(doc, ev, &taken, intact, &chains, &bodies);
            // A pick held outside the document on a chain node is a
            // reader too: where the node's body did not evaluate, where
            // its names went is unchecked as a site's would be.
            round.unchecked |= chains.keys().any(|&node| {
                held(node) && doc.outputs(node).iter().any(|&var| ev.table(var).is_none())
            });
            for edit in &round.edits {
                self.apply(edit.clone())?;
            }
            if round.edits.is_empty() || !round.unchecked {
                taken.moved = round.moved;
                break;
            }
            run = Answered::evaluate(Arc::new(self.doc().clone()), kept, cancel, opts, self.tol());
        }
        // The last run answers the document it ran on, which the last
        // round's rebinds, where it wrote any, have moved on from.
        taken.evaluation = run.ok();
        Ok(taken)
    }
}

/// **One round of a takeover's rebinds, read off `ev`**, and where the
/// names of each chain node moved ([`Moved`]).
///
/// A name read in a chain body (`bodies`, by the re-pointed copy whose
/// names it carries) moved where that copy's successor did
/// ([`crate::names::successors`]) and the body's own table holds the new
/// name as one entity: a mirror and a copy carry every name of the
/// copy, a split those the geometry leaves intact, so the body's table
/// is the one that says. A name read downstream carries such names
/// inside its own, keyed by the body's read, and holds only where its
/// own body's table has the new name as one entity.
fn rebinds_of(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    taken: &TakenOver,
    intact: &[VarId],
    chains: &BTreeMap<RecipeNodeId, RecipeNodeId>,
    bodies: &BTreeMap<VarId, RecipeNodeId>,
) -> Round {
    let one = |var: VarId, to: &StableName| {
        ev.table(var)
            .and_then(|table| table.lookup(to))
            .is_some_and(|entry| matches!(entry, Entry::Unique(_)))
    };
    let successors_of = |taken: &Taken| {
        let reads: Vec<VarId> = core::iter::once(taken.was)
            .chain(intact.iter().copied())
            .collect();
        let (Some(table), Some(op)) = (ev.table(taken.now), doc.operation_of(taken.now)) else {
            return BTreeMap::new();
        };
        // The operations between the result and a body whose names it
        // passed on.
        let passing = doc.passing_reads(taken.now);
        let from = passing.iter().position(|(read, _)| {
            let held = |of: &VarId| doc.through_sources(*of).read == *read;
            reads.iter().any(held)
        });
        let placed = from
            .and_then(|from| doc.placed_part(passing[from].0, &|_| false))
            .and_then(|(part, marked)| (!marked).then_some(part));
        let passing: Vec<RecipeNodeId> = passing[..from.unwrap_or(0)]
            .iter()
            .map(|&(_, op)| op)
            .collect();
        crate::names::successors(table, (op, &passing, placed.as_ref()), &reads)
    };
    // Where each chain body's names moved, whether or not its table
    // could be asked: a name read downstream has somewhere to move by
    // these alone. A source's selections are read in the body it reads
    // now, so a name moved where the result carries it.
    let carried: BTreeMap<VarId, BTreeMap<StableName, StableName>> = bodies
        .iter()
        .filter_map(|(&var, root)| Some((var, successors_of(taken.copies.get(root)?))))
        .chain(
            taken
                .sources
                .iter()
                .map(|(&source, taken)| (source, successors_of(taken))),
        )
        .collect();
    let in_body: BTreeMap<VarId, BTreeMap<StableName, StableName>> = carried
        .iter()
        .map(|(&var, map)| {
            (
                var,
                map.iter()
                    .filter(|(_, to)| one(var, to))
                    .map(|(from, to)| (from.clone(), to.clone()))
                    .collect(),
            )
        })
        .collect();
    // A name with somewhere to move that its body's table could not be
    // asked about: the body did not evaluate in this run.
    let mut unchecked = false;
    let edits = crate::refactor::rebinds_at_sites(doc, |site, name| {
        let body = site?;
        let (candidate, to) = match carried.get(&body) {
            Some(all) => (all.get(name).cloned(), in_body[&body].get(name).cloned()),
            None => (
                crate::names::recarried(name, &carried),
                crate::names::recarried(name, &in_body).filter(|to| one(body, to)),
            ),
        };
        unchecked |= candidate.is_some() && ev.table(body).is_none();
        to
    });
    let moved = Moved(
        chains
            .keys()
            .map(|&node| {
                let map = doc
                    .outputs(node)
                    .iter()
                    .filter_map(|var| in_body.get(var))
                    .flatten()
                    .map(|(from, to)| (from.clone(), to.clone()))
                    .collect();
                (node, map)
            })
            .collect(),
    );
    Round {
        edits,
        moved,
        unchecked,
    }
}

/// **`source` and every source reading it**, at any depth down plain
/// reads (`spare = bracket` reads `bracket`), each with the source it
/// reads, `source` itself with itself: what follows a redefinition of
/// `source`.
pub fn sources_reading<P>(doc: &Doc<P>, source: VarId) -> BTreeMap<VarId, VarId> {
    let mut reached = BTreeMap::from([(source, source)]);
    let mut frontier = vec![source];
    while let Some(at) = frontier.pop() {
        for read in doc.sources_of(at) {
            let plain = doc.source(read).is_some_and(|body| !body.is_indexed());
            if plain && !reached.contains_key(&read) {
                reached.insert(read, at);
                frontier.push(read);
            }
        }
    }
    reached
}

/// **One round of a takeover's rebinds** ([`rebinds_of`]).
struct Round {
    /// The rebinds to write.
    edits: Vec<DocEdit<ProfileProgram>>,
    /// Where the chain nodes' names moved, as far as this round knows.
    moved: Moved,
    /// Whether a name read in a body that did not evaluate had
    /// somewhere to move: the body reads, itself or through the bodies
    /// it reads, a selection this round rebinds, and the next round's
    /// run can ask its table.
    unchecked: bool,
}

/// **Every node that carries a re-pointed copy's names as they are**,
/// by the re-pointed copy: each re-pointed copy itself, and each node
/// down a chain of name-carrying edges from it (a copy of the copy, a
/// mirror, a split or a draft of it, today) walked over the one census of those
/// edges (`names::verbatim_edge`), so a carrying node added there is
/// followed here without being remembered. An instance's copy carries
/// its part's names, read in no body of this document, and starts no
/// chain.
fn chains(doc: &Doc<ProfileProgram>, taken: &TakenOver) -> BTreeMap<RecipeNodeId, RecipeNodeId> {
    carrying_chains(doc, taken.copies.keys().copied())
}

/// **Every node that carries one of `roots`' names as they are**, by the
/// root it carries them from: each root itself, and each node down a
/// chain of name-carrying edges from it (a copy, a mirror, a split, a
/// draft, today) over the one census of those edges (`names::verbatim_edge`). The
/// takeover's chains ([`chains`]) and a delete's hand-back
/// (`continuation`) walk the same reach.
pub(crate) fn carrying_chains<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    roots: impl IntoIterator<Item = RecipeNodeId>,
) -> BTreeMap<RecipeNodeId, RecipeNodeId> {
    let mut chains: BTreeMap<RecipeNodeId, RecipeNodeId> =
        roots.into_iter().map(|root| (root, root)).collect();
    let mut frontier: Vec<RecipeNodeId> = chains.keys().copied().collect();
    while let Some(at) = frontier.pop() {
        let Some(&root) = chains.get(&at) else {
            continue;
        };
        let outs = doc.outputs(at);
        for node in doc.ids() {
            if !chains.contains_key(&node)
                && doc
                    .node(node)
                    .and_then(|held| crate::names::verbatim_edge(doc, held))
                    .and_then(|edge| edge.carried_read())
                    .is_some_and(|read| outs.contains(&doc.through_sources(read).read))
            {
                chains.insert(node, root);
                frontier.push(node);
            }
        }
    }
    chains
}

/// [`fn@take_over`]'s outcome: the action applied, and what it
/// re-pointed.
#[derive(Debug)]
pub struct TakeOverOutcome {
    /// The document the action produced.
    pub doc: Doc<ProfileProgram>,
    /// The edits that produce `doc` from the start.
    pub edits: Vec<DocEdit<ProfileProgram>>,
    /// The maintenance they reported.
    pub maintenance: Vec<Maintenance>,
    /// What the takeover re-pointed.
    pub taken: TakenOver,
}

/// **A takeover, as one action** ([`Recording::take_over`]), its caller
/// holding a name on every copy: it always answers where they moved.
///
/// # Errors
///
/// The first door's refusal; the document is untouched.
pub fn take_over(
    doc: &Doc<ProfileProgram>,
    sources: &[VarId],
    result: &Operand,
    opts: &EvalOptions,
    cancel: &crate::CancelToken,
    tol: Tol,
) -> Result<TakeOverOutcome, EditError> {
    let mut action = Recording::start(doc, tol);
    // A caller of the action holds every name it may be handed back.
    let taken = action.take_over(sources, result, &[], (opts, cancel), None, &|_| true)?;
    let Recorded {
        doc,
        edits,
        maintenance,
        ..
    } = action.finish()?;
    Ok(TakeOverOutcome {
        doc,
        edits,
        maintenance,
        taken,
    })
}
