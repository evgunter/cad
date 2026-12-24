//! **The connectedness check** (CHECKS DS6, LONGTERM-IDEAS I1(0b)):
//! which operation leaves a body in more pieces than the document
//! states.
//!
//! **What is counted** is each `⊔`'s arrivals and the product: the
//! bodies the document says are separate things. A cut's tool is not one,
//! so a row of pins that stand apart is no finding.
//!
//! **What the document states** ([`Counted`]) is read off the recipe,
//! operation by operation. A construction and an instance state what they
//! built. A `∪` states one piece, since it is the operation that makes one
//! body of its operands. A `⊔`, which sets bodies side by side, states its
//! arrivals together, and an `∩` every meeting of its members' pieces.
//! Every other operation states what the body it works on states: a cut
//! what it started with. A holding `solids(x) = n` states `n` for `x`, and
//! nothing for any other body: a boss joined to one of two posts said to
//! be two is a union in two pieces of its own.
//!
//! **Pieces are counted, not followed.** A cut that takes one piece away
//! whole and breaks another in two leaves the count where it was: it is
//! no finding, or, over a body that an earlier cut left in pieces, it is
//! that cut's.
//!
//! **Where a finding sits**: a counted body with more pieces than it
//! states is followed back through its operands to the earliest operation
//! of which that is so, which is the one that broke it. Bodies that share
//! that operation share its one finding.
//!
//! **A copy has as many pieces as what it copies**, so a count of either
//! counts one body ([`Walk::copied`]).
//!
//! **One body has one count.** A finding offers the assertion that its
//! count is meant ([`PiecesAnswer`]): a new one, or, where a failing count
//! of that body is already written, on it or on a copy, a new number in
//! it.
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
use crate::eval::{
    Evaluation, Framed, NodeStanding, NodeValue, Piece, SplitSide, Stand, ValuePayload,
};
use crate::measure::{AssertionVerdict, MeasurePrimitive};
use crate::node::{Node, RecipeNodeId};
use crate::operand::BodyRead;
use crate::repetition::Binders;

use super::at_rest::{Related, counted, counted_since, related};
use super::quieting::{CountedBody, Quieting, Recount};
use super::{CheckEvidence, CheckFinding, CheckId, ChecksError, FindingSubject, PiecesAnswer};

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
    /// What it states with no assertion heard that adds a piece: one that
    /// says a cut left fewer than it started with is heard.
    built: u32,
    /// What the recipe states of it, from what each operand states with
    /// its assertions heard.
    made: u32,
    /// The holding assertion that counts this body, or a copy of it.
    asserted: Option<RecipeNodeId>,
    /// The bodies it is made from, whose pieces are its pieces.
    from: Vec<At>,
}

impl Counted {
    /// What the document states of it: its own holding assertion's count,
    /// which is what it comes out in, else the recipe's.
    fn stated(&self) -> u32 {
        match self.asserted {
            Some(_) => self.actual,
            None => self.made,
        }
    }

    /// Whether it is in more pieces than the document states.
    fn exceeds(&self) -> bool {
        self.actual > self.stated()
    }
}

/// An assertion that counts one body, whatever its verdict.
struct Said {
    id: RecipeNodeId,
    /// Whether it holds, saying the body's count exactly.
    holds: bool,
}

/// How an operation's statement follows from its operands'.
#[derive(Clone, Copy)]
enum Follows {
    /// One piece, whatever they state.
    One,
    /// Every operand's together: a `⊔`'s arrivals, or the one body a cut
    /// or a copy works on.
    Sum,
    /// Every meeting of the operands' pieces.
    Product,
}

impl Follows {
    fn of(self, operands: impl Iterator<Item = u32>) -> u32 {
        match self {
            Self::One => 1,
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

/// `stand`'s values, each at its member's indices: one, at none, for an
/// operation no index reaches.
pub(super) fn members<T: topo::AtRestPolicy + Decide>(
    stand: Stand<'_, T>,
) -> Vec<(Member, &NodeValue<T>)> {
    match stand {
        Stand::Family(family) => family
            .members
            .members
            .iter()
            .map(|(values, value)| (family.members.member_at(values), value))
            .collect(),
        Stand::Value(value) => vec![(Vec::new(), value)],
    }
}

/// The recipe walked beside its evaluation.
struct Walk<'a, P, T: topo::AtRestPolicy + Decide> {
    doc: &'a Doc<P>,
    ev: &'a Evaluation<T>,
    binders: &'a Binders,
    /// The assertions that count each body, in document order: a copy's
    /// under the body it copies ([`Walk::copied`]).
    said: BTreeMap<At, Vec<Said>>,
    counted: BTreeMap<At, Counted>,
}

impl<'a, P: crate::program::ProfilePayload, T: Decide + topo::AtRestPolicy> Walk<'a, P, T> {
    /// Every body of the evaluation counted, each after the bodies it is
    /// made from.
    fn of(doc: &'a Doc<P>, ev: &'a Evaluation<T>) -> Self {
        let mut walk = Self {
            doc,
            ev,
            binders: doc.binders(),
            said: BTreeMap::new(),
            counted: BTreeMap::new(),
        };
        walk.said = walk.assertions();
        for &node in &ev.order {
            let Ok(stand) = ev.stand(node) else {
                continue;
            };
            for (at, value) in members(stand) {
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
                    let asserted = walk
                        .said(&at)
                        .iter()
                        .find(|said| said.holds)
                        .map(|said| said.id);
                    let counted = walk.count(node, &reader, actual, asserted);
                    walk.counted.insert(at, counted);
                }
            }
        }
        walk
    }

    /// **The assertions that count a body**, by the body: each `solids(x)`
    /// related to a number that fails, whatever the relation, and each
    /// holding `solids(x) = n`. A holding one of another relation says no
    /// one count. An equality with no verdict, its number one that cannot
    /// be worked out, is a count that does not hold. Where the body itself
    /// has no value there is nothing to count.
    fn assertions(&self) -> BTreeMap<At, Vec<Said>> {
        let mut out: BTreeMap<At, Vec<Said>> = BTreeMap::new();
        for held in related(self.doc) {
            let MeasurePrimitive::Solids { of } = held.primitive else {
                continue;
            };
            let mut say = |at: &At, holds: bool| {
                let said = out.entry(self.copied(at)).or_default();
                // One assertion over a family of copies of one body counts
                // it once, and holds where it does at each.
                match said.iter_mut().find(|said| said.id == held.id) {
                    Some(said) => said.holds &= holds,
                    None => said.push(Said { id: held.id, holds }),
                }
            };
            let of = BodyRead::plain(*of);
            let stand = match self.ev.stand(held.id) {
                Ok(stand) => stand,
                Err(NodeStanding::Failed { .. } | NodeStanding::Poisoned { .. }) => {
                    if held.relation == Quieting::RELATION {
                        for read in self.read(&of, &Reader::at(Vec::new())) {
                            if let Read::Body(at) = read {
                                say(&at, false);
                            }
                        }
                    }
                    continue;
                }
                Err(
                    NodeStanding::NotEvaluated { .. }
                    | NodeStanding::NotInDocument { .. }
                    | NodeStanding::Members { .. },
                ) => continue,
            };
            for (at, value) in members(stand) {
                let ValuePayload::Assertion(verdict) = &value.payload else {
                    continue;
                };
                let holds = matches!(verdict, AssertionVerdict::Holds { .. });
                if holds && held.relation != Quieting::RELATION {
                    continue;
                }
                if let [Read::Body(at)] = self.read(&of, &Reader::at(at)).as_slice() {
                    say(at, holds);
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
            Some(Node::Place { source, .. }) => Some((self.read(source, reader), Follows::Sum)),
            Some(Node::Mirror { body, .. }) => Some((self.read(body, reader), Follows::Sum)),
            Some(Node::Split { target, .. }) => Some((self.read(target, reader), Follows::Sum)),
            Some(Node::Subtract { from, .. }) => Some((self.read(from, reader), Follows::Sum)),
            Some(Node::Fillet { selection, .. } | Node::Chamfer { selection, .. }) => {
                selected(*selection).map(|read| (read, Follows::Sum))
            }
            Some(Node::Shell { open: faces, .. } | Node::Draft { walls: faces, .. }) => {
                selected(*faces).map(|read| (read, Follows::Sum))
            }
            Some(Node::Union { members }) => Some((each(members), Follows::One)),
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
                made: actual,
                asserted,
                from: Vec::new(),
            };
        };
        let states = |of: fn(&Counted) -> u32| {
            follows.of(operands.iter().map(|read| match read {
                Read::Body(at) => self.counted.get(at).map_or(0, of),
                Read::Part(piece) => piece_solids(piece),
            }))
        };
        let built = states(|held| held.built);
        Counted {
            actual,
            built: match asserted {
                Some(_) => built.min(actual),
                None => built,
            },
            made: states(Counted::stated),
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
        let Ok(stand) = self.ev.stand(node) else {
            return Vec::new();
        };
        let body = |member| Read::Body(At { node, port, member });
        let family = match stand {
            Stand::Value(_) => return vec![body(Vec::new())],
            Stand::Family(family) => &family.members,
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
    /// operation's body. The product's gather walks the same path to the
    /// piece as the copy holds it, moved and named, which no longer says
    /// what operation built it; so this follows the reads instead.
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
        let family = self.ev.stand(at.node).ok().and_then(Stand::family);
        Reader::at(family.map_or_else(Vec::new, |family| family.members.member_at(&at.member)))
    }

    /// The value `at` is an output of.
    fn value(&self, at: &At) -> Option<&'a NodeValue<T>> {
        match self.ev.stand(at.node).ok()? {
            Stand::Family(family) => family.members.at(&at.member),
            Stand::Value(value) => Some(value),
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
            for (at, _) in self.ev.stand(id).map(members).unwrap_or_default() {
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

    /// **The earliest bodies the extra pieces of `at` come from**, `at`
    /// being in more than it is held to: followed back through every
    /// operand that itself exceeds what the document states of it, to
    /// those none of whose operands does.
    fn origins(&self, at: &At) -> Vec<At> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut open = vec![at];
        while let Some(at) = open.pop() {
            if !seen.insert(at) {
                continue;
            }
            let earlier: Vec<&At> = (self.counted[at].from.iter())
                .filter(|at| self.counted.get(at).is_some_and(Counted::exceeds))
                .collect();
            if earlier.is_empty() {
                out.push(at.clone());
            }
            // The first operand is followed first.
            open.extend(earlier.into_iter().rev());
        }
        out
    }

    /// **The findings under `subject` an assertion answers**: each body
    /// whose own assertion keeps it from being one, itself or a body it is
    /// made from whose added pieces it still holds ([`Counted::built`]),
    /// with that assertion. The note stands on the body counted, which is
    /// all the assertion speaks for: an earlier operation that broke it is
    /// quiet, and has none.
    fn answered(&self, subject: &At) -> Vec<(At, RecipeNodeId)> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut open = vec![subject];
        while let Some(at) = open.pop() {
            let Some(held) = self.counted.get(at).filter(|held| held.actual > held.built) else {
                continue;
            };
            if !seen.insert(at) {
                continue;
            }
            if let Some(said) = held.asserted.filter(|_| held.actual > held.made) {
                out.push((at.clone(), said));
            }
            open.extend(held.from.iter().rev());
        }
        out
    }

    /// **The body the one at `at` copies**, itself where it copies none:
    /// through every placement and mirror image of one body, which has as
    /// many pieces as what it is made from.
    fn copied(&self, at: &At) -> At {
        let mut at = at.clone();
        loop {
            let source = match self.doc.node(at.node) {
                Some(Node::Place { source, .. }) => source,
                Some(Node::Mirror { body, .. }) => body,
                _ => return at,
            };
            match self.read(source, &self.reader(&at)).as_slice() {
                [Read::Body(source)] => at = source.clone(),
                _ => return at,
            }
        }
    }

    /// The assertions that count the body at `at`, on it or on a copy.
    fn said(&self, at: &At) -> &[Said] {
        self.said.get(&self.copied(at)).map_or(&[], Vec::as_slice)
    }

    /// **How the document says the count of the body at `at` is meant**
    /// (module docs, "One body has one count").
    fn answer(&self, at: &At) -> PiecesAnswer {
        let Some(held) = self.counted.get(at) else {
            return PiecesAnswer::None;
        };
        let actual = held.actual;
        let mut failing = self.said(at).iter().filter(|said| !said.holds);
        if let Some(first) = failing.next() {
            return match failing.next() {
                None => self.righted(first.id, at, actual),
                Some(_) => PiecesAnswer::Failing(first.id),
            };
        }
        let Some(read) = self.doc.output(at.node, at.port) else {
            return PiecesAnswer::None;
        };
        // Over a family it is one claim every member is held to, so its
        // members must agree, and none have a count of its own.
        let whole = (self.counted.iter())
            .filter(|(held, _)| (held.node, held.port) == (at.node, at.port))
            .all(|(member, held)| held.actual == actual && self.said(member).is_empty());
        let claim = |member| Quieting::pieces(CountedBody { read, member }, actual);
        // What the claim's own edit refuses it beside, a count of a member
        // the family lacks say, is never left for the press to find.
        let beside = |claim: &Quieting| counted_since(self.doc, claim);
        let family = claim(Vec::new());
        if whole && beside(&family).is_none() {
            return PiecesAnswer::Assert(family);
        }
        if !at.member.is_empty() && !self.indexable(at, read) {
            return PiecesAnswer::None;
        }
        let own = claim(at.member.clone());
        match beside(&own) {
            Some(assertion) => PiecesAnswer::Failing(assertion),
            None => PiecesAnswer::Assert(own),
        }
    }

    /// Whether the document can read the one member `at` names of the
    /// family `read` holds, `xs[1]`: a binder yields it, and it reaches
    /// that binder's indices exactly.
    fn indexable(&self, at: &At, read: VarId) -> bool {
        let family = self.ev.stand(at.node).ok().and_then(Stand::family);
        match (family, self.binders.yielding(read)) {
            (Some(family), Some(binder)) => *family.members.over == *self.binders.indices(binder),
            _ => false,
        }
    }

    /// **How the failing `assertion`, the one that counts the body at `at`,
    /// is put right**: `now` for its number, or, where the other members
    /// it counts do not all come out in `now`, a count for each.
    fn righted(&self, assertion: RecipeNodeId, at: &At, now: u32) -> PiecesAnswer {
        let Some(recount) = self.recount(assertion, now) else {
            return PiecesAnswer::Failing(assertion);
        };
        let alike = (self.said.iter())
            .filter(|(_, said)| said.iter().any(|said| said.id == assertion))
            .all(|(at, _)| self.counted.get(at).is_some_and(|held| held.actual == now));
        if alike {
            return PiecesAnswer::Change(recount);
        }
        let read = self.doc.output(at.node, at.port);
        if read.is_some_and(|read| self.indexable(at, read)) {
            PiecesAnswer::Each(assertion)
        } else {
            PiecesAnswer::Failing(assertion)
        }
    }

    /// The `assertion` with `now` for its number, `None` where it is no
    /// equality with a plain number.
    fn recount(&self, assertion: RecipeNodeId, now: u32) -> Option<Recount> {
        let Related {
            relation,
            bound,
            primitive: MeasurePrimitive::Solids { of },
            ..
        } = related(self.doc).find(|held| held.id == assertion)?
        else {
            return None;
        };
        let was = Recount::written(self.doc, bound)?;
        let of = counted(self.doc, *of)?;
        (relation == Quieting::RELATION).then_some(Recount {
            assertion,
            bound,
            of,
            was,
            now,
        })
    }

    /// The subject a finding about `at` names: the body, by the variable
    /// that holds it, and which member of a family.
    fn subject(&self, at: &At) -> FindingSubject {
        let Some(read) = self.doc.output(at.node, at.port) else {
            unreachable!("a read reached {at:?}, so the document holds its output")
        };
        FindingSubject::Output {
            read,
            member: at.member.clone(),
        }
    }

    /// The finding that `at` comes out in more pieces than the recipe
    /// states of it.
    fn finding(&self, at: &At, quiet: Option<RecipeNodeId>) -> CheckFinding {
        let held = &self.counted[at];
        CheckFinding {
            check: CheckId::Connectedness,
            subject: self.subject(at),
            evidence: CheckEvidence::Connectedness {
                actual: held.actual,
                expected: held.made,
                answer: match quiet {
                    Some(_) => PiecesAnswer::None,
                    None => self.answer(at),
                },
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
/// one in more pieces than the document states, loud, and then every one
/// an assertion says is meant, quiet, naming it.
///
/// # Errors
///
/// [`ChecksError::Placement`] where a counted body has no value, and
/// [`ChecksError::Band`] where the tolerance forms no band.
// bounds: checks — 2026-08-29, the advisory-check registry: connectedness, the check the registry's
// doors run
pub(super) fn connectedness<
    P: crate::program::ProfilePayload,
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
    for at in readable.iter().filter(|at| walk.counted[at].exceeds()) {
        for at in walk.origins(at) {
            if told.insert(at.clone()) {
                findings.push(walk.finding(&at, None));
            }
        }
    }
    for (at, said) in readable.iter().flat_map(|at| walk.answered(at)) {
        if told.insert(at.clone()) {
            findings.push(walk.finding(&at, Some(said)));
        }
    }
    Ok(findings)
}

/// **Why the pieces of the body at `at` cannot be counted**, `None` where
/// they can: every shell's role reads.
// bounds: checks — 2026-08-29, the advisory-check registry: connectedness, the check the registry's
// doors run
fn uncountable<
    P: crate::program::ProfilePayload,
    T: Decide + CertifiedBounds + topo::CertifiedPolicy,
>(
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
