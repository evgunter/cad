//! **The door's rows, asked** ([`Door`]): each row's questions in turn,
//! each on the cut it reads, answered by what is kept ([`super::kept`])
//! or proved.
//!
//! A row is asked up to three questions ([`Kind`]). Whether what its
//! cells are read in proves it, on the cut of those; where that does not,
//! whether the node that decided it does, on that node's cut; and for a
//! row left unproven, what separates its cells and which edit would
//! settle it. So an edit that changes one of a union's members asks again
//! the rows of that member, and of the others only those that need the
//! union's own decision, which reads every member.
//!
//! Questions of one kind are asked smallest cut first: a node is then
//! first replayed in a cut with little beside it, and a row that costs
//! much waits for those that do not.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use super::cut::{Cut, Parts, Resolved, Seeds};
use super::kept::{Answer, Inputs, KeptProofs, Kind, Limits, Run};
use super::replay::{self, FromCells, Left, Session};
use super::whole::{Asking, Rows, Whole};
use super::{
    Canceled, Decided, NamedCell, Proof, Reading, Rung, Unreplayed, constructions, drawn, edit,
    edits_settle, first_rung, left_of, recourse_of, traced, unproven,
};
use crate::ident::DocRef;
use crate::{ProfileDoc, VarId};

/// A row's place: its node's among the nodes, and its own among that
/// node's rows.
type At = (usize, usize);

/// What the door makes of each row, in the shape of its nodes.
type Settled = Vec<Vec<Option<Proof>>>;

/// **The door over one document's rows.**
pub(super) struct Door<'a> {
    doc: &'a ProfileDoc,
    rows: &'a Rows,
    whole: Whole<'a>,
    resolver: Option<&'a Arc<dyn crate::part::PartResolver>>,
    tol: geom_core::Tol,
    limits: Limits,
    run: Run,
    /// Each cut made so far, by what it was made for.
    cuts: RefCell<BTreeMap<Seeds, Arc<Cut>>>,
    /// Each part resolved so far.
    parts: RefCell<BTreeMap<DocRef, Arc<Resolved>>>,
}

/// The rows no rung proves, and what is left of each.
type Unsettled = Vec<(At, Left)>;

/// A question: its row, the cut it is asked on, and what it is handed
/// beside it.
struct Question {
    at: At,
    seeds: Seeds,
    cut: Arc<Cut>,
    inputs: Inputs,
}

impl<'a> Door<'a> {
    pub(super) fn new(
        (doc, rows): (&'a ProfileDoc, &'a Rows),
        resolver: Option<&'a Arc<dyn crate::part::PartResolver>>,
        (tol, limits): (geom_core::Tol, Limits),
        kept: &KeptProofs,
    ) -> Self {
        Self {
            doc,
            rows,
            whole: Whole::of(doc, rows, tol),
            resolver,
            tol,
            limits,
            run: kept.run(doc),
            cuts: RefCell::default(),
            parts: RefCell::default(),
        }
    }

    /// Every row's answer, given again or proved.
    pub(super) fn prove(&self, stop: &crate::Stop) -> Result<Vec<Vec<Proof>>, Canceled> {
        let kept = self.already();
        let settled = if kept.iter().flatten().all(Option::is_some) {
            kept
        } else {
            // Every part a replay reads: `already` asked each row's first
            // question, and only that one replays a part.
            let parts = self.parts.borrow().clone();
            let parts = parts
                .iter()
                .filter_map(|(part, resolved)| Some((part, resolved.doc()?)));
            replay::in_session(self.doc, parts, self.tol, stop, |session| {
                self.settle(Some(&Asker {
                    session,
                    stop,
                    tol: self.tol,
                }))
            })?
        };
        Ok(settled
            .into_iter()
            .map(|rows| {
                rows.into_iter()
                    .map(|proof| {
                        proof.unwrap_or_else(|| {
                            unreachable!("a door that may ask settles every row or is canceled")
                        })
                    })
                    .collect()
            })
            .collect())
    }

    /// Every row's answer that is kept, and `None` for the rest.
    pub(super) fn already(&self) -> Settled {
        self.settle(None)
            .unwrap_or_else(|Canceled| unreachable!("a door that asks nothing is not canceled"))
    }

    /// **Each row's answer**: a kept one, else `asker`'s, `None` where
    /// there is neither.
    fn settle(&self, asker: Option<&Asker<'_>>) -> Result<Settled, Canceled> {
        let (mut settled, left) = self.by_rungs(asker)?;
        let said = left.into_iter().map(|(at, left)| self.said(at, left));
        for (question, answer) in self.answers(said, asker)? {
            if let Answer::Said(proof) = answer {
                settled[question.at.0][question.at.1] = Some(*proof);
            }
        }
        Ok(settled)
    }

    /// **What the rungs answer of each row**: the proven ones, and what is
    /// left of every other, whose edit is not looked for yet.
    fn by_rungs(&self, asker: Option<&Asker<'_>>) -> Result<(Settled, Unsettled), Canceled> {
        let mut settled: Settled = self
            .rows
            .iter()
            .map(|(_, rows)| vec![None; rows.len()])
            .collect();
        let mut left = Unsettled::new();
        let mut proven = |at: At, answer, left: &mut Unsettled| match answer {
            Answer::Proven(rung) => {
                self.whole.settle(at, true);
                settled[at.0][at.1] = Some(Proof::Structural(rung));
                None
            }
            Answer::Left(why) => {
                self.whole.settle(at, false);
                left.push((at, why));
                None
            }
            Answer::AskNode(cells) => Some(cells),
            Answer::Said(_) => unreachable!("only the edit's question says a whole answer"),
        };
        let places =
            (0..self.rows.len()).flat_map(|n| (0..self.rows[n].1.len()).map(move |k| (n, k)));
        let mut deciding: Vec<(At, FromCells)> = Vec::new();
        for (question, answer) in self.answers(places.map(|at| self.by_cells(at)), asker)? {
            if let Some(cells) = proven(question.at, answer, &mut left) {
                deciding.push((question.at, cells));
            }
        }
        let deciding = deciding
            .into_iter()
            .map(|(at, cells)| self.by_node(at, cells));
        for (question, answer) in self.answers(deciding, asker)? {
            proven(question.at, answer, &mut left);
        }
        Ok((settled, left))
    }

    /// **The rung that proves each row**, `None` for one that none does and
    /// whose edit is not looked for: a test's question of many rows, for a
    /// document that stands on no part.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) fn rungs(&self, stop: &crate::Stop) -> Result<Vec<Vec<Option<Rung>>>, Canceled> {
        let tol = self.tol;
        let (settled, _) =
            replay::in_session(self.doc, core::iter::empty(), tol, stop, |session| {
                self.by_rungs(Some(&Asker { session, stop, tol }))
            })?;
        let rung = |proof: Option<Proof>| match proof {
            Some(Proof::Structural(rung)) => Some(rung),
            Some(Proof::Unproven { .. }) | None => None,
        };
        Ok((settled.into_iter())
            .map(|rows| rows.into_iter().map(rung).collect())
            .collect())
    }

    /// **The answers to `questions`**, smallest cut first: the kept ones,
    /// and `asker`'s to the rest, each kept as soon as it is given.
    fn answers(
        &self,
        questions: impl Iterator<Item = Question>,
        asker: Option<&Asker<'_>>,
    ) -> Result<Vec<(Question, Answer)>, Canceled> {
        let mut questions: Vec<Question> = questions.collect();
        // Stable: the rows of one cut keep their order.
        questions.sort_by(|a, b| (a.cut.size(), &a.seeds).cmp(&(b.cut.size(), &b.seeds)));
        let mut edits: Option<(Arc<Cut>, Inputs, edit::Edits<'_>)> = None;
        let mut answers = Vec::with_capacity(questions.len());
        for question in questions {
            let Question {
                at,
                seeds,
                cut,
                inputs,
            } = &question;
            let row = &self.rows[at.0].1[at.1];
            let held = self.run.answer((seeds, cut), row, inputs, &self.whole);
            let answer = match (held, asker) {
                (Some(answer), _) => answer,
                (None, None) => continue,
                (None, Some(asker)) => {
                    if asker.stop.cancel.is_canceled() {
                        return Err(Canceled);
                    }
                    let (answer, asked) = self.whole.recorded(|whole| match inputs.kind {
                        Kind::Cells => Self::ask_cells(asker, &question, (row, whole)),
                        Kind::Node => Self::ask_node(asker, &question, row),
                        Kind::Edit => {
                            let shared = edits.take().filter(|(held, of, _)| {
                                Arc::ptr_eq(held, cut)
                                    && of.named == inputs.named
                                    && of.parts == inputs.parts
                            });
                            let (_, _, edits) = edits.insert(shared.unwrap_or_else(|| {
                                let edits = edit::Edits::new(
                                    (cut.doc(), &inputs.named),
                                    handed(inputs),
                                    self.tol,
                                    asker.stop,
                                    asker.session,
                                );
                                (Arc::clone(cut), inputs.clone(), edits)
                            }));
                            Self::ask_edit(asker, edits, &question, (row, whole))
                        }
                    });
                    let answer = answer?;
                    self.run
                        .keep((seeds, cut), row, (inputs.clone(), asked), answer.clone());
                    answer
                }
            };
            answers.push((question, answer));
        }
        Ok(answers)
    }

    /// `doc` cut to `seeds`, made once.
    fn cut(&self, seeds: &Seeds) -> Arc<Cut> {
        if let Some(cut) = self.cuts.borrow().get(seeds) {
            return Arc::clone(cut);
        }
        let cut = self.run.cut(seeds);
        self.cuts
            .borrow_mut()
            .insert(seeds.clone(), Arc::clone(&cut));
        cut
    }

    /// The parts of `cut`, each resolved once; `None` with no resolver.
    fn parts(&self, cut: &Cut) -> Option<Parts> {
        let resolver = self.resolver?;
        Some(Parts::of(cut, |part| {
            if let Some(resolved) = self.parts.borrow().get(part) {
                return Arc::clone(resolved);
            }
            let resolved = self
                .run
                .part(part, Resolved::by(resolver.as_ref(), part, self.tol));
            self.parts.borrow_mut().insert(*part, Arc::clone(&resolved));
            resolved
        }))
    }

    /// The question `kind` of the row at `at`, on the cut of its cells,
    /// and of its node where `deciding`.
    fn question(&self, at: At, kind: Kind, deciding: bool) -> Question {
        let (node, rows) = &self.rows[at.0];
        let row = &rows[at.1];
        let mut seeds = of_cells(row);
        if deciding {
            seeds.nodes.insert(*node);
        }
        let cut = self.cut(&seeds);
        Question {
            at,
            seeds,
            cut,
            inputs: Inputs {
                kind,
                node: *node,
                ordinal: None,
                limits: self.limits,
                cells: None,
                left: None,
                named: Vec::new(),
                parts: None,
            },
        }
    }

    /// The place of the row at `(n, k)` among its node's rows at its site.
    fn ordinal(&self, (n, k): At) -> usize {
        let rows = &self.rows[n].1;
        rows[..k].iter().filter(|r| r.site == rows[k].site).count()
    }

    fn by_cells(&self, at: At) -> Question {
        let mut question = self.question(at, Kind::Cells, false);
        // An at-rest row is read off its two copies alone, never at the
        // node it stands under, and is the one row replayed on a part.
        if replay::reads_copies(&self.rows[at.0].1[at.1]) {
            question.inputs.parts = self.parts(&question.cut);
        }
        question
    }

    fn by_node(&self, at: At, cells: FromCells) -> Question {
        let mut question = self.question(at, Kind::Node, true);
        question.inputs.cells = Some(cells);
        question.inputs.ordinal = Some(self.ordinal(at));
        question
    }

    fn said(&self, at: At, left: Left) -> Question {
        let deciding = self.rows[at.0].1[at.1].site != topo::DecisionSite::CensusAtRest;
        let mut question = self.question(at, Kind::Edit, deciding);
        question.inputs.ordinal = Some(self.ordinal(at));
        question.inputs.left = Some(left);
        question.inputs.named = question
            .cut
            .doc()
            .var_ids()
            .into_iter()
            .filter(|&var| self.doc.var_name(var).is_some())
            .collect::<Vec<VarId>>();
        question.inputs.parts = self.parts(&question.cut);
        question
    }

    /// The first rung, and what the cells' own bodies prove; for an
    /// at-rest row, all the replay reads of it.
    fn ask_cells(
        asker: &Asker<'_>,
        question: &Question,
        (row, whole): (&Decided, &Asking<'_>),
    ) -> Result<Answer, Canceled> {
        let (cut, node) = (&question.cut, question.inputs.node);
        let doc = cut.doc();
        let walked = constructions(doc, row, asker.tol);
        let traced = traced(doc, whole, row, &walked, asker.tol);
        if first_rung(doc, whole, row, &walked, traced, asker.tol) {
            return Ok(Answer::Proven(Rung::SameConstruction));
        }
        let left = |why| Ok(Answer::Left(replay::unread(row, why)));
        let read = Reading::of(doc, whole, row, &walked, traced, asker.tol);
        if row.site == topo::DecisionSite::CensusAtRest {
            // The census is not re-run: its row is read off the copies.
            if !replay::reads_copies(row) {
                return left(Unreplayed::NotReplayed);
            }
            let resolver = handed(&question.inputs);
            return Ok(said(
                asker.session.by_its_copies(cut, row, &read, resolver)?,
            ));
        }
        if whole.on_a_part(node) {
            return left(Unreplayed::ThroughAPart);
        }
        Ok(asker
            .session
            .by_its_cells(cut, row, &read)?
            .map_or_else(Answer::AskNode, Answer::Proven))
    }

    /// The row's own margin, at the node that decided it.
    fn ask_node(asker: &Asker<'_>, question: &Question, row: &Decided) -> Result<Answer, Canceled> {
        let Inputs {
            node,
            ordinal,
            cells: Some(cells),
            ..
        } = &question.inputs
        else {
            unreachable!("a node is asked of a row its cells left")
        };
        let at = (*node, row, ordinal.unwrap_or_default());
        Ok(said(asker.session.by_its_node(&question.cut, at, cells)?))
    }

    /// What separates an unproven row's cells, and the edit that would
    /// settle it, checked.
    fn ask_edit(
        asker: &Asker<'_>,
        edits: &mut edit::Edits<'_>,
        question: &Question,
        (row, whole): (&Decided, &Asking<'_>),
    ) -> Result<Answer, Canceled> {
        let doc = question.cut.doc();
        let Inputs {
            node,
            ordinal,
            left,
            ..
        } = &question.inputs;
        let Some(left) = left.clone() else {
            unreachable!("an edit is looked for on what a row was left with")
        };
        let walked = constructions(doc, row, asker.tol);
        let drawn = drawn(doc, traced(doc, whole, row, &walked, asker.tol));
        let (component, axes) = left_of(doc, whole, (row, &walked), &left);
        let (settling, untried) = if edits_settle(drawn, component) {
            edits.settling(
                (*node, row, ordinal.unwrap_or_default()),
                whole,
                &walked,
                &edit::Residue {
                    left: component,
                    reads: left.reads,
                    axes,
                    gap: left.gap,
                },
            )?
        } else {
            (None, Vec::new())
        };
        let recourse = recourse_of(drawn, component, left.recourse, settling);
        Ok(Answer::Said(Box::new(unproven(
            (walked, axes),
            left.replay,
            recourse,
            untried,
        ))))
    }
}

/// **What a door that may prove asks with.** A question is asked with
/// this, its cut and an [`Asking`], and never with the [`Door`], which
/// holds the document: what it reads of that is on its cut or recorded.
pub(super) struct Asker<'s> {
    session: &'s Session<'s>,
    stop: &'s crate::Stop,
    tol: geom_core::Tol,
}

/// The parts `inputs` hands a replay, as the resolver it reads them
/// through.
fn handed(inputs: &Inputs) -> Option<Arc<dyn crate::part::PartResolver>> {
    let parts = inputs.parts.clone()?;
    Some(Arc::new(parts))
}

/// A replay's answer, to keep.
fn said(proved: Result<Rung, Left>) -> Answer {
    match proved {
        Ok(rung) => Answer::Proven(rung),
        Err(left) => Answer::Left(left),
    }
}

/// What `row`'s cells are read in.
fn of_cells(row: &Decided) -> Seeds {
    let mut seeds = Seeds::default();
    for cell in &row.cells {
        match cell {
            NamedCell::Entity { input, .. } | NamedCell::Tool { input, .. } => {
                seeds.vars.insert(*input);
            }
            NamedCell::Piece { profile, .. } => {
                seeds.nodes.insert(*profile);
            }
        }
    }
    seeds
}
