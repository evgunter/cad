//! **The connectedness check** (CHECKS DS6, LONGTERM-IDEAS I1(0b)):
//! which operation leaves a body in more pieces than the document
//! states.
//!
//! **What is counted** is each `⊔`'s arrivals and the product: the
//! bodies the document says are separate things. A cut's tool is not one,
//! so a row of pins that stand apart is no finding.
//!
//! **What the document states** ([`Stated`]) is read off the recipe,
//! operation by operation. A construction and an instance state what they
//! built. A `⊔` states its arrivals together, and an `∩` every meeting of
//! its members' pieces. Every other operation states what the body it
//! works on states: a `∪` the most any one operand does, since it is the
//! operation that makes one body of them. A holding `solids(x) = n` states
//! `n` for `x`.
//!
//! **Where a finding sits**: a counted body with more pieces than it
//! states is followed back through its operands to the earliest operation
//! of which that is so, which is the one that broke it. Bodies that share
//! that operation share its one finding.
//!
//! It runs no predicate of its own but the shell door's
//! ([`topo::classify_shells`]), which says of each counted body whether
//! its pieces can be counted at all.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use geom_core::{CertifiedBounds, Decide, Tol};
use topo::{ShellClassifyError, ShellRole, classify_shells};

use crate::VarId;
use crate::doc::Doc;
use crate::eval::{Evaluation, Framed, NodeResult, NodeValue, Piece, SplitSide, ValuePayload};
use crate::measure::{AssertionVerdict, Claim, MeasurePrimitive};
use crate::node::{Node, RecipeNodeId};
use crate::operand::BodyRead;
use crate::repetition::Binders;

use super::quieting::Quieting;
use super::{CheckEvidence, CheckFinding, CheckId, ChecksError, FindingSubject};

/// **One body of the evaluation**: an operation's output at one value of
/// the indices it reaches.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct At {
    node: RecipeNodeId,
    port: u8,
    member: Vec<u32>,
}

/// What one body was built as, and what the document states of it.
struct Counted {
    /// Its solids.
    actual: u32,
    /// What the recipe alone states.
    built: u32,
    /// What the recipe and the holding assertions state.
    stated: u32,
    /// The assertion counting this very body.
    asserted: Option<RecipeNodeId>,
    /// The bodies it is made from, whose pieces are its pieces.
    from: Vec<At>,
}

/// Which statement a body is held to.
#[derive(Clone, Copy, PartialEq)]
enum Stated {
    /// The recipe's alone ([`Counted::built`]).
    Built,
    /// The recipe's and the assertions' ([`Counted::stated`]).
    Asserted,
}

impl Counted {
    fn stated(&self, by: Stated) -> u32 {
        match by {
            Stated::Built => self.built,
            Stated::Asserted => self.stated,
        }
    }

    fn exceeds(&self, by: Stated) -> bool {
        self.actual > self.stated(by)
    }
}

/// How an operation's statement follows from its operands'.
#[derive(Clone, Copy)]
enum Follows {
    /// The most any one operand states.
    Most,
    /// Every operand's together.
    Sum,
    /// Every meeting of the operands' pieces.
    Product,
}

impl Follows {
    fn of(self, operands: impl Iterator<Item = u32>) -> u32 {
        match self {
            Self::Most => operands.max().unwrap_or(0),
            Self::Sum => operands.fold(0, u32::saturating_add),
            Self::Product => operands.fold(1, u32::saturating_mul),
        }
    }
}

/// A body an operand reads.
enum Read<'e, T: topo::AtRestPolicy + Decide> {
    /// An operation's output.
    Body(At),
    /// A piece of an instance's part, which the part's own document
    /// states.
    Part(&'e Piece<T>),
}

/// The member a reader stands at, and its environment, bound where an
/// indexed read first asks for it.
struct Reader<T: Decide> {
    at: Member,
    env: OnceCell<crate::expr::VarEnv<T>>,
}

impl<T: Decide> Reader<T> {
    fn at(at: Member) -> Self {
        Self {
            at,
            env: OnceCell::new(),
        }
    }
}

/// A count as the evidence holds it.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or_else(|_| unreachable!("{n} solids, past a u32"))
}

/// **The body at `port` of `value`**: `Some(None)` for a side or a boolean
/// that is ∅, `None` where it holds no body there.
fn body_at<T: topo::AtRestPolicy + Decide>(
    value: &NodeValue<T>,
    port: u8,
) -> Option<Option<&Framed<T>>> {
    match &value.payload {
        ValuePayload::Split { above, below } => {
            match [above, below].into_iter().nth(usize::from(port))? {
                SplitSide::Body(body) => Some(Some(body)),
                SplitSide::Empty => Some(None),
            }
        }
        payload => (port == 0).then(|| payload.one_body()).flatten(),
    }
}

/// The solids of a body, none of ∅.
fn solids<T: topo::AtRestPolicy + Decide>(body: Option<&Framed<T>>) -> usize {
    body.map_or(0, |body| body.body().solids().count())
}

/// A member's indices, each at the value it stands at.
type Member = Vec<(VarId, u32)>;

/// `result`'s values, each at its member's indices: one, at none, for an
/// operation no index reaches.
fn members<T: topo::AtRestPolicy + Decide>(result: &NodeResult<T>) -> Vec<(Member, &NodeValue<T>)> {
    match (result.members(), result.value()) {
        (Some(family), _) => family
            .members
            .iter()
            .map(|(values, value)| (family.member_at(values), value))
            .collect(),
        (None, Some(value)) => vec![(Vec::new(), value)],
        (None, None) => Vec::new(),
    }
}

/// The recipe walked beside its evaluation.
struct Walk<'a, P, T: topo::AtRestPolicy + Decide> {
    doc: &'a Doc<P>,
    ev: &'a Evaluation<T>,
    binders: Binders,
    counted: BTreeMap<At, Counted>,
}

impl<'a, P: crate::ProfilePayload, T: Decide + topo::AtRestPolicy> Walk<'a, P, T> {
    /// Every body of the evaluation counted, each after the bodies it is
    /// made from.
    fn of(doc: &'a Doc<P>, ev: &'a Evaluation<T>) -> Self {
        let mut walk = Self {
            doc,
            ev,
            binders: doc.binders(),
            counted: BTreeMap::new(),
        };
        let asserted = walk.asserted();
        for &node in &ev.order {
            let Some(result) = ev.result(node) else {
                continue;
            };
            for (at, value) in members(result) {
                let member: Vec<u32> = at.iter().map(|&(_, value)| value).collect();
                let reader = Reader::at(at);
                for port in 0..2 {
                    let Some(body) = body_at(value, port) else {
                        continue;
                    };
                    let actual = count(solids(body));
                    let at = At {
                        node,
                        port,
                        member: member.clone(),
                    };
                    let asserted = asserted.get(&at).copied();
                    let counted = walk.count(node, &reader, actual, asserted);
                    walk.counted.insert(at, counted);
                }
            }
        }
        walk
    }

    /// **The bodies a holding `solids(x) = n` counts**, each by the first
    /// assertion in the document that does.
    fn asserted(&self) -> BTreeMap<At, RecipeNodeId> {
        let mut out = BTreeMap::new();
        for id in self.doc.ids() {
            let Some(Node::Assertion(Claim::Value {
                value, relation, ..
            })) = self.doc.node(id)
            else {
                continue;
            };
            let Some((measure, 0)) = self.doc.defined_by(*value) else {
                continue;
            };
            let Some(Node::Measure {
                primitive: MeasurePrimitive::Solids { of },
            }) = self.doc.node(measure)
            else {
                continue;
            };
            if *relation != Quieting::RELATION {
                continue;
            }
            let Some(result) = self.ev.result(id) else {
                continue;
            };
            for (at, value) in members(result) {
                if !matches!(
                    value.payload,
                    ValuePayload::Assertion(AssertionVerdict::Holds { .. })
                ) {
                    continue;
                }
                for read in self.read(&BodyRead::plain(*of), &Reader::at(at)) {
                    if let Read::Body(at) = read {
                        out.entry(at).or_insert(id);
                    }
                }
            }
        }
        out
    }

    /// What `node` states of a body it built of `actual` pieces, read as
    /// the member `reader` stands at.
    fn count(
        &self,
        node: RecipeNodeId,
        reader: &Reader<T>,
        actual: u32,
        asserted: Option<RecipeNodeId>,
    ) -> Counted {
        let selected = |var: VarId| {
            let select = self.doc.selection(var)?;
            Some(self.read(&self.doc.selected_body(select), reader))
        };
        let each = |members: &crate::Bodies<BodyRead<VarId>>| {
            entries(members)
                .into_iter()
                .flat_map(|read| self.read(read, reader))
                .collect::<Vec<_>>()
        };
        let made = match self.doc.node(node) {
            Some(Node::Place { source, .. }) => Some((self.read(source, reader), Follows::Most)),
            Some(Node::Mirror { body, .. }) => Some((self.read(body, reader), Follows::Most)),
            Some(Node::Split { target, .. }) => Some((self.read(target, reader), Follows::Most)),
            Some(Node::Subtract { from, .. }) => Some((self.read(from, reader), Follows::Most)),
            Some(Node::Fillet { selection, .. } | Node::Chamfer { selection, .. }) => {
                selected(*selection).map(|read| (read, Follows::Most))
            }
            Some(Node::Shell { open, .. }) => selected(*open).map(|read| (read, Follows::Most)),
            Some(Node::Union { members }) => Some((each(members), Follows::Most)),
            Some(Node::Intersect { members }) => Some((each(members), Follows::Product)),
            Some(Node::Assemble { members }) => Some((each(members), Follows::Sum)),
            Some(
                Node::Extrude { .. }
                | Node::Revolve { .. }
                | Node::Tube { .. }
                | Node::HollowTube { .. }
                | Node::Loft { .. }
                | Node::Sweep { .. }
                | Node::InstantiatePart { .. }
                | Node::Profile(_)
                | Node::Path(_)
                | Node::Datum { .. }
                | Node::World
                | Node::Space
                | Node::Measure { .. }
                | Node::Assertion(_),
            )
            | None => None,
        };
        let Some((operands, follows)) = made else {
            return Counted {
                actual,
                built: actual,
                stated: actual,
                asserted,
                from: Vec::new(),
            };
        };
        let stated = |by: Stated| {
            follows.of(operands.iter().map(|read| match read {
                Read::Body(at) => self.counted.get(at).map_or(0, |held| held.stated(by)),
                Read::Part(piece) => piece_solids(piece),
            }))
        };
        let (built, stated) = (stated(Stated::Built), stated(Stated::Asserted));
        Counted {
            actual,
            built,
            stated: if asserted.is_some() {
                stated.max(actual)
            } else {
                stated
            },
            asserted,
            from: operands
                .into_iter()
                .filter_map(|read| match read {
                    Read::Body(at) => Some(at),
                    Read::Part(_) => None,
                })
                .collect(),
        }
    }

    /// **The bodies `read` reads**, as the member `reader` stands at reads
    /// them: the member an index picks, every member of a yield read
    /// whole, the reader's own member of any other family. None where the
    /// read does not resolve, which its reader's own refusal says.
    fn read(&self, read: &BodyRead<VarId>, reader: &Reader<T>) -> Vec<Read<'a, T>> {
        let through = self.doc.through_sources(read.read);
        let (var, at) = if through.is_indexed() {
            (self.doc.source_root(through.read), &through.at)
        } else {
            (Some(through.read), &read.at)
        };
        let Some(var) = var else { return Vec::new() };
        if let Some((copy, path)) = self.doc.pick_path(var) {
            return self.picked(copy, &path, reader);
        }
        let Some((node, port)) = self.doc.defined_by(var) else {
            return Vec::new();
        };
        let Some(result) = self.ev.result(node) else {
            return Vec::new();
        };
        let body = |member| Read::Body(At { node, port, member });
        let Some(family) = result.members() else {
            return result
                .value()
                .map(|_| body(Vec::new()))
                .into_iter()
                .collect();
        };
        if !at.is_empty() {
            let env = reader.env.get_or_init(|| {
                let mut env = self.ev.env.clone();
                let at: Vec<(VarId, i64)> = (reader.at.iter())
                    .map(|&(index, value)| (index, i64::from(value)))
                    .collect();
                self.doc.bind_member(&mut env, &at);
                env
            });
            let member: Option<Vec<u32>> = at
                .iter()
                .map(|&index| {
                    let value = crate::expr::eval_var_count(index, env).ok()?;
                    u32::try_from(value).ok()
                })
                .collect();
            return member
                .filter(|member| family.at(member).is_some())
                .map(body)
                .into_iter()
                .collect();
        }
        let own: Option<Vec<u32>> = family
            .over
            .iter()
            .map(|index| Some(reader.at.iter().find(|(held, _)| held == index)?.1))
            .collect();
        match own.filter(|_| self.binders.yielding(var).is_none()) {
            Some(own) => vec![body(own)],
            None => family
                .members
                .iter()
                .map(|(values, _)| body(values.clone()))
                .collect(),
        }
    }

    /// **The bodies a pick reads**: the piece `path` reaches in the copy
    /// `copy`, followed through the copy's placements to the `⊔` that put
    /// it there. A piece a cut or a meet made of a `⊔`'s is that
    /// operation's body.
    fn picked(&self, copy: VarId, path: &[VarId], reader: &Reader<T>) -> Vec<Read<'a, T>> {
        let mut reads = self.read(&BodyRead::plain(copy), reader);
        let mut out = Vec::new();
        for &step in path {
            let mut next = Vec::new();
            for read in reads.into_iter().flat_map(|read| self.placed(read)) {
                let at = match read {
                    Read::Body(at) => at,
                    Read::Part(piece) => {
                        let inner = piece.carry.pieces.as_ref();
                        next.extend(inner.and_then(|held| held.piece(step)).map(Read::Part));
                        continue;
                    }
                };
                match self.doc.node(at.node) {
                    Some(Node::Assemble { members }) => {
                        let reader = self.reader(&at);
                        for member in entries(members) {
                            if member.read == step {
                                next.extend(self.read(member, &reader));
                            }
                        }
                    }
                    Some(Node::InstantiatePart { .. }) => {
                        let held = self
                            .value(&at)
                            .and_then(|value| value.carry.pieces.as_ref());
                        next.extend(held.and_then(|held| held.piece(step)).map(Read::Part));
                    }
                    _ => out.push(Read::Body(at)),
                }
            }
            reads = next;
        }
        out.extend(reads);
        out
    }

    /// `read` followed back through every placement that copies it.
    fn placed(&self, read: Read<'a, T>) -> Vec<Read<'a, T>> {
        let mut out = Vec::new();
        let mut open = vec![read];
        while let Some(read) = open.pop() {
            match &read {
                Read::Body(at) => match self.doc.node(at.node) {
                    Some(Node::Place { source, .. }) => {
                        open.extend(self.read(source, &self.reader(at)));
                    }
                    _ => out.push(read),
                },
                Read::Part(_) => out.push(read),
            }
        }
        out
    }

    /// The reader an operation is at the member `at` names.
    fn reader(&self, at: &At) -> Reader<T> {
        let family = self.ev.result(at.node).and_then(NodeResult::members);
        Reader::at(family.map_or_else(Vec::new, |family| family.member_at(&at.member)))
    }

    /// The value `at` is an output of.
    fn value(&self, at: &At) -> Option<&'a NodeValue<T>> {
        let result = self.ev.result(at.node)?;
        match result.members() {
            Some(family) => family.at(&at.member),
            None => result.value(),
        }
    }

    /// **The bodies the check counts**, each once: every `⊔`'s arrivals,
    /// in document order, then the product. A counted body that is itself
    /// a `⊔`'s is its arrivals', and a part's piece is the part's.
    ///
    /// # Errors
    ///
    /// The standing of the first that has no value.
    fn subjects(&self) -> Result<Vec<At>, ChecksError> {
        let built = |var: VarId| match self.doc.operation_of(var) {
            Some(node) => self.ev.built(node).map_err(ChecksError::Placement),
            None => Ok(()),
        };
        let mut out = Vec::new();
        for id in self.doc.ids() {
            let Some(Node::Assemble { members: arrivals }) = self.doc.node(id) else {
                continue;
            };
            let arrivals = entries(arrivals);
            for arrival in &arrivals {
                built(arrival.read)?;
            }
            for (at, _) in self.ev.result(id).map(members).unwrap_or_default() {
                let reader = Reader::at(at);
                for arrival in &arrivals {
                    out.extend(self.read(arrival, &reader));
                }
            }
        }
        if let Some(var) = self.doc.product() {
            built(var)?;
            out.extend(self.read(&BodyRead::plain(var), &Reader::at(Vec::new())));
        }
        let mut seen = BTreeSet::new();
        Ok(out
            .into_iter()
            .filter_map(|read| match read {
                Read::Body(at) => Some(at),
                Read::Part(_) => None,
            })
            .filter(|at| !matches!(self.doc.node(at.node), Some(Node::Assemble { .. })))
            .filter(|at| self.counted.contains_key(at) && seen.insert(at.clone()))
            .collect())
    }

    /// **The earliest bodies `subject`'s extra pieces come from**, held to
    /// the statement `by`: `subject` followed back through every operand
    /// that itself exceeds what it states, to those none of whose operands
    /// does. Each with the assertion nearest it that counts a body made
    /// from it, itself included.
    fn broken(&self, subject: &At, by: Stated) -> Vec<(At, Option<RecipeNodeId>)> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut open = vec![(subject, None)];
        while let Some((at, said)) = open.pop() {
            let Some(held) = self.counted.get(at).filter(|held| held.exceeds(by)) else {
                continue;
            };
            if !seen.insert(at) {
                continue;
            }
            let said = held.asserted.or(said);
            let exceeds = |at: &&At| self.counted.get(at).is_some_and(|held| held.exceeds(by));
            let earlier: Vec<&At> = held.from.iter().filter(exceeds).collect();
            if earlier.is_empty() {
                out.push((at.clone(), said));
            }
            // The first operand is followed first.
            open.extend(earlier.into_iter().rev().map(|at| (at, said)));
        }
        out
    }

    /// **The assertion that would say `at`'s count was meant**
    /// ([`Quieting::pieces`]), where one can: over a family it is one
    /// claim every member is held to, so its members must agree.
    fn quieting(&self, at: &At) -> Option<Quieting> {
        let actual = self.counted.get(at)?.actual;
        let family = self
            .counted
            .iter()
            .filter(|(held, _)| (held.node, held.port) == (at.node, at.port));
        for (_, held) in family {
            if held.actual != actual {
                return None;
            }
        }
        Some(Quieting::pieces(self.doc.output(at.node, at.port)?, actual))
    }

    /// The subject a finding about `at` names: its operation, and which of
    /// its bodies, a split's half or a family's member.
    fn subject(&self, at: &At) -> FindingSubject {
        let family = self.ev.result(at.node).and_then(NodeResult::members);
        let output_ix = match family.and_then(|family| family.position(&at.member)) {
            Some(place) => count(place),
            None => u32::from(at.port),
        };
        FindingSubject::Output {
            node: at.node,
            output_ix,
        }
    }

    /// The finding that `at` holds more pieces than the statement `by`
    /// holds it to.
    fn finding(&self, at: &At, by: Stated, quiet: Option<RecipeNodeId>) -> CheckFinding {
        let held = &self.counted[at];
        CheckFinding {
            check: CheckId::Connectedness,
            subject: self.subject(at),
            evidence: CheckEvidence::Connectedness {
                actual: held.actual,
                expected: held.stated(by),
                quieting: self.quieting(at),
            },
            quiet,
        }
    }
}

/// The reads a list spells, in order.
fn entries(members: &crate::Bodies<BodyRead<VarId>>) -> Vec<&BodyRead<VarId>> {
    match members {
        crate::Bodies::Family(read) => vec![read],
        crate::Bodies::Spelled(entries) => entries.iter().map(crate::Spell::read).collect(),
    }
}

/// The solids of a part's piece.
fn piece_solids<T: topo::AtRestPolicy + Decide>(piece: &Piece<T>) -> u32 {
    count(piece.bodies.iter().map(|body| solids(body.as_ref())).sum())
}

/// **The connectedness resident's pass**: in the order the counted bodies
/// are read, each that cannot be counted, then each operation that leaves
/// one in more pieces than the document states, loud, and then each an
/// assertion says was meant, quiet, naming it.
///
/// # Errors
///
/// [`ChecksError::Placement`] where a counted body has no value, and
/// [`ChecksError::Band`] where the tolerance forms no band.
// bounds: checks — 2026-08-29, the advisory-check registry: connectedness, the check the registry's
// doors run
pub(super) fn connectedness<
    P: crate::ProfilePayload,
    T: Decide + CertifiedBounds + topo::CertifiedPolicy,
>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    tol: Tol,
) -> Result<Vec<CheckFinding>, ChecksError> {
    let walk = Walk::of(doc, ev);
    let mut findings = Vec::new();
    let mut readable = Vec::new();
    for at in walk.subjects()? {
        match uncountable(&walk, &at, tol)? {
            Some(evidence) => findings.push(CheckFinding {
                check: CheckId::Connectedness,
                subject: walk.subject(&at),
                evidence,
                quiet: None,
            }),
            None => readable.push(at),
        }
    }
    let mut told = BTreeSet::new();
    for at in &readable {
        for (broken, _) in walk.broken(at, Stated::Asserted) {
            if told.insert(broken.clone()) {
                findings.push(walk.finding(&broken, Stated::Asserted, None));
            }
        }
    }
    for at in &readable {
        for (broken, said) in walk.broken(at, Stated::Built) {
            // An unasserted one is loud above, or its pieces are within
            // what an assertion over another operand states.
            if said.is_some() && told.insert(broken.clone()) {
                findings.push(walk.finding(&broken, Stated::Built, said));
            }
        }
    }
    Ok(findings)
}

/// **Why the pieces of the body at `at` cannot be counted**, `None` where
/// they can: every shell's role reads.
// bounds: checks — 2026-08-29, the advisory-check registry: connectedness, the check the registry's
// doors run
fn uncountable<P: crate::ProfilePayload, T: Decide + CertifiedBounds + topo::CertifiedPolicy>(
    walk: &Walk<'_, P, T>,
    at: &At,
    tol: Tol,
) -> Result<Option<CheckEvidence>, ChecksError> {
    let Some(Some(body)) = walk.value(at).and_then(|value| body_at(value, at.port)) else {
        return Ok(None);
    };
    // The shell door takes a finished body: a box scalar's leaf is taken
    // here (`Held::finished`).
    let finished = match body.holding().finished(tol) {
        Ok(finished) => finished,
        Err(findings) => {
            return Ok(Some(CheckEvidence::NotAtRest {
                errors: findings.as_slice().to_vec(),
            }));
        }
    };
    match classify_shells(&*finished, tol) {
        Ok(classes) => {
            debug_assert_eq!(
                classes
                    .iter()
                    .filter(|c| c.role == ShellRole::Outer)
                    .count(),
                solids(Some(body)),
                "a solid is one piece, bounded by one outer shell"
            );
            Ok(None)
        }
        Err(ShellClassifyError::Band { error }) => Err(ChecksError::Band { error }),
        Err(
            source @ (ShellClassifyError::Escalated { .. }
            | ShellClassifyError::ZeroVolume { .. }
            | ShellClassifyError::Straddles { .. }
            | ShellClassifyError::RayInBand { .. }
            | ShellClassifyError::Corner { .. }),
        ) => Ok(Some(CheckEvidence::Escalated { source })),
        Err(
            source @ (ShellClassifyError::Props { .. }
            | ShellClassifyError::Ray { .. }
            | ShellClassifyError::SignUnresolved { .. }),
        ) => Ok(Some(CheckEvidence::Unsupported { source })),
    }
}
