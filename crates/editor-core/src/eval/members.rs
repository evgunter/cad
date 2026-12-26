//! **Per-member evaluation** (D10 `[repetition]`): an operation whose
//! reads reach an index is evaluated once per value of the indices it
//! reaches, and its value is the family of those members.
//!
//! Each member is the operation evaluated as any other node is
//! ([`super::eval_node`]), over the environment with its indices bound
//! to the member's values and every definition reaching them bound again
//! ([`crate::Doc::bind_member`]), and over the results with each
//! operation it reads as a member replaced by that member
//! ([`Overlay`]). A read of a family whole — a list entry spliced in,
//! `…xs`, a product — reads the family the member stands for
//! ([`super::NodeValue::family`], as the node's list of reads sees it)
//! through the one door,
//! [`super::FamilyResult::bodies`]: the family of bodies its read
//! gathers at a port, one place per member in index order, `None` at a
//! member that holds no body there. An indexed read `xs[i]`, a
//! selection's among them, reads member `i` alone and gathers nothing.
//! So one operation may read a family plainly at one seat and whole at
//! another. A member that refuses refuses the family, naming the member.
//!
//! Every family is no one value: its result is [`NodeResult::Members`],
//! its members and nothing whole, bodies included. It keeps each
//! member's whole value ([`Members`]), which is what a reader of one
//! member reads, and what the memo serves a member from; a gathered
//! family is named `Member { at, of }` over each member's own names,
//! each body at its member's place ([`crate::names::name_family`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::Decide;

use super::memo::KeyHasher;
use super::results::Results;
use super::{
    ContentKey, NamingKey, NodeError, NodeErrorKind, NodeResult, NodeStep, NodeValue, tag,
};
use crate::doc::Doc;
use crate::node::RecipeNodeId;
use crate::program::ProfileProgram;
use crate::repetition::MemberCountFault;
use crate::var::VarId;

/// **A family's members**, in index order, outermost index first.
#[derive(Debug, Clone)]
pub struct Members<T: topo::AtRestPolicy + Decide> {
    /// The indices the family reaches, outermost first.
    pub over: Arc<[VarId]>,
    /// Each member: its index values, one per index of `over`, and its
    /// value, in ascending order of the values, so a member is found by
    /// them in logarithmic time.
    pub members: Vec<(Vec<u32>, NodeValue<T>)>,
}

impl<T: topo::AtRestPolicy + Decide> Members<T> {
    /// Whether these are `theirs`, each the very result: a result served
    /// again shares its log with the one it is.
    pub(super) fn are(&self, theirs: &Self) -> bool {
        let same = |(ours, theirs): (&(_, NodeValue<T>), &(_, NodeValue<T>))| {
            Arc::ptr_eq(&ours.1.verdicts, &theirs.1.verdicts)
        };
        self.over == theirs.over
            && self.members.len() == theirs.members.len()
            && self.members.iter().zip(&theirs.members).all(same)
    }

    /// The member at `at`, the values of `over` in order.
    #[must_use]
    pub fn at(&self, at: &[u32]) -> Option<&NodeValue<T>> {
        self.position(at).map(|i| &self.members[i].1)
    }

    /// The member standing at the values `bound` gives the indices of
    /// `over`, where it gives every one.
    fn bound_at(&self, bound: &BTreeMap<VarId, u32>) -> Option<&NodeValue<T>> {
        let at: Option<Vec<u32>> = self
            .over
            .iter()
            .map(|index| bound.get(index).copied())
            .collect();
        self.at(&at?)
    }

    /// **The place of the member at `at`**, its index values: its
    /// position among the members, which is its body's place in the
    /// family's names and among the bodies its read gathers.
    pub(crate) fn position(&self, at: &[u32]) -> Option<usize> {
        self.members
            .binary_search_by(|(values, _)| values.as_slice().cmp(at))
            .ok()
    }

    /// Each member's index values, paired with the indices they are of:
    /// what its names' `Member` segment holds.
    pub(crate) fn member_at(&self, values: &[u32]) -> crate::names::MemberAt {
        self.over
            .iter()
            .copied()
            .zip(values.iter().copied())
            .collect()
    }
}

/// **Each member of `chain`**, outermost index first and one at a time:
/// its index values, and `base` at it — each index bound to its value
/// by `bind`, outer before inner, so an inner index's count is evaluated
/// over `counts` of the environment with every outer index bound. The
/// one place a family's members are listed: the evaluator's lanes and
/// [`Doc::member_envs`] both read them here.
///
/// Lazy: it holds one environment per index of `chain`, never one per
/// member, so a reader that stops at a member binds none past it.
///
/// # Errors
///
/// An item is [`MemberCountFault::Count`] where an index's count does
/// not evaluate, and [`MemberCountFault::OutOfRange`] where it
/// evaluates outside [`MemberCountFault::ADMITS`]; nothing follows it.
/// A count of zero gives no member.
pub(crate) fn members<'a, P: crate::program::ProfilePayload, E: Clone + 'a, C: Decide + 'a>(
    doc: &'a Doc<P>,
    base: E,
    chain: &'a [VarId],
    counts: impl Fn(&E) -> &crate::expr::VarEnv<C> + 'a,
    bind: impl Fn(&mut E, &[(VarId, i64)]) + 'a,
) -> impl Iterator<Item = Result<(Vec<i64>, E), MemberCountFault>> + 'a {
    listing(doc, base, chain, counts, bind).filter_map(|step| match step {
        Ok(Listed::Member(values, at)) => Some(Ok((values, at))),
        Ok(Listed::Within) => None,
        Err(fault) => Some(Err(fault)),
    })
}

/// One step of a listing: a member, or an outer index's value bound
/// with the indices within it still to list.
enum Listed<E> {
    Member(Vec<i64>, E),
    Within,
}

/// [`members`], one item per index value bound: a member where the
/// value is the innermost index's, [`Listed::Within`] where it is an
/// outer one's. So a reader counting listing steps counts each as it
/// happens, however many outer values bind no member.
fn listing<'a, P: crate::program::ProfilePayload, E: Clone + 'a, C: Decide + 'a>(
    doc: &'a Doc<P>,
    base: E,
    chain: &'a [VarId],
    counts: impl Fn(&E) -> &crate::expr::VarEnv<C> + 'a,
    bind: impl Fn(&mut E, &[(VarId, i64)]) + 'a,
) -> impl Iterator<Item = Result<Listed<E>, MemberCountFault>> + 'a {
    // `levels[d]` is the environment with the indices above `chain[d]`
    // bound, the next value of `chain[d]` and its count.
    let count_of = move |index: VarId, env: &E| -> Result<i64, MemberCountFault> {
        let Some(def) = doc.var(index).and_then(|v| v.def().index()) else {
            unreachable!("a reach chain holds indices alone")
        };
        let count = crate::expr::eval_count(&def.count, counts(env))
            .map_err(|source| MemberCountFault::Count { index, source })?;
        if MemberCountFault::ADMITS.contains(&count) {
            Ok(count)
        } else {
            Err(MemberCountFault::OutOfRange { index, count })
        }
    };
    let mut levels: Vec<(E, i64, i64)> = Vec::with_capacity(chain.len());
    let mut first = Some(base);
    let mut done = false;
    core::iter::from_fn(move || {
        if done {
            return None;
        }
        if let Some(base) = first.take() {
            let Some(&outer) = chain.first() else {
                done = true;
                return Some(Ok(Listed::Member(Vec::new(), base)));
            };
            match count_of(outer, &base) {
                Ok(count) => levels.push((base, 0, count)),
                Err(fault) => {
                    done = true;
                    return Some(Err(fault));
                }
            }
        }
        loop {
            let depth = levels.len();
            let Some((env, next, count)) = levels.last_mut() else {
                done = true;
                return None;
            };
            if *next == *count {
                levels.pop();
                continue;
            }
            let value = *next;
            *next += 1;
            let mut at = env.clone();
            bind(&mut at, &[(chain[depth - 1], value)]);
            if depth == chain.len() {
                let values = levels.iter().map(|(_, next, _)| next - 1).collect();
                return Some(Ok(Listed::Member(values, at)));
            }
            match count_of(chain[depth], &at) {
                Ok(count) => {
                    levels.push((at, 0, count));
                    return Some(Ok(Listed::Within));
                }
                Err(fault) => {
                    done = true;
                    return Some(Err(fault));
                }
            }
        }
    })
}

/// **The listing steps `chain`'s members take**: every index value
/// bound while they are listed by [`members`]' own walk over `env`, no
/// member evaluated. `None` as soon as the steps pass `remaining`, so
/// a charge never lists further than the budget it is charged against.
/// A count that faults ends the listing where the family's evaluation
/// refuses it.
///
/// # Errors
///
/// [`super::Canceled`] where `cancel` is set before a step.
pub(super) fn listing_steps(
    doc: &Doc<ProfileProgram>,
    env: &crate::expr::VarEnv<f64>,
    chain: &[VarId],
    remaining: u64,
    cancel: &super::CancelToken,
) -> Result<Option<u64>, super::Canceled> {
    let mut steps = 0u64;
    for step in listing(
        doc,
        env.clone(),
        chain,
        |env: &crate::expr::VarEnv<f64>| env,
        // Only an outer index's binding is read, by the counts within
        // it; a member's environment is never built.
        |env: &mut crate::expr::VarEnv<f64>, at| {
            if at.iter().all(|(index, _)| Some(index) != chain.last()) {
                doc.bind_member(env, at);
            }
        },
    ) {
        if cancel.is_canceled() {
            return Err(super::Canceled);
        }
        if step.is_err() {
            break;
        }
        steps += 1;
        if steps > remaining {
            return Ok(None);
        }
    }
    Ok(Some(steps))
}

/// **`results` as every member of one family reads them**, before its
/// own members are put in ([`Self::at`]): each failed entry read as
/// poisoned through it, which is all a reader asks of a failed
/// operation (it stands as the nearest failed ancestor of whatever reads
/// it), and every family a member may stand in for.
struct Overlay<'a, T: topo::AtRestPolicy + Decide> {
    poisoned: Results<'a, T>,
    families: Vec<(RecipeNodeId, &'a Arc<super::FamilyResult<T>>)>,
}

impl<'a, T: topo::AtRestPolicy + Decide> Overlay<'a, T> {
    /// Over `results`, of which the family reads `beneath`.
    fn new(results: &'a Results<'a, T>, beneath: impl IntoIterator<Item = RecipeNodeId>) -> Self {
        let mut poisoned = BTreeMap::new();
        let mut families = Vec::new();
        for (id, result) in (beneath.into_iter()).filter_map(|id| Some((id, results.get(&id)?))) {
            match result {
                NodeResult::Failed(_) => {
                    poisoned.insert(id, NodeResult::Poisoned { through: id });
                }
                NodeResult::Members(family) => families.push((id, family)),
                NodeResult::Ok(_) | NodeResult::Poisoned { .. } => {}
            }
        }
        Self {
            poisoned: Results::over(results, poisoned),
            families,
        }
    }

    /// **The results at one member**: each family a member of whose
    /// stands at `bound` replaced by that member, which keeps the family
    /// for the seats that read it whole ([`super::NodeValue::family`]). A
    /// family over indices this member does not bind all of is read as
    /// it stands, which the yield rules confine to a read of it whole.
    fn at(&self, bound: &BTreeMap<VarId, u32>) -> Results<'_, T> {
        let members = self
            .families
            .iter()
            .filter_map(|&(id, family)| {
                let member = family.members.bound_at(bound)?;
                Some((
                    id,
                    NodeResult::Ok(NodeValue {
                        family: Some(super::wire::FamilyOf::new(Arc::clone(family))),
                        ..member.clone()
                    }),
                ))
            })
            .collect();
        Results::over(&self.poisoned, members)
    }
}

/// **The node `id`, evaluated once per member** of the indices `chain`
/// it reaches, its value the family of them, over the results of what
/// the node reads, directly or through others; `eval_member` evaluates
/// it at one member's environment, results, prior value (the prior
/// run's member, of `prior`'s), lane and index values.
///
/// # Errors
///
/// [`super::Unsettled::Canceled`] where `cancel` is set before a member, and
/// [`super::Unsettled::Waits`] where one waits for another run: a family
/// is as large as its counts admit, so it yields to cancelation member
/// by member as the walk does node by node.
#[allow(clippy::too_many_arguments)] // eval_node's inputs, and the chain
pub(super) fn eval_family<T: topo::AtRestPolicy + Decide>(
    doc: &Doc<ProfileProgram>,
    env: &crate::expr::VarEnv<T>,
    id: RecipeNodeId,
    chain: &[VarId],
    (results, beneath): (&Results<'_, T>, BTreeSet<RecipeNodeId>),
    prior: super::FamilyPrior<'_, T>,
    cancel: &super::CancelToken,
    op_env: &super::wire::OpEnv<'_, T>,
    eval_member: impl Fn(
        &crate::expr::VarEnv<T>,
        &Results<'_, T>,
        super::NodePrior<'_, T>,
        &super::wire::OpEnv<'_, T>,
        &[(VarId, i64)],
    ) -> Result<NodeStep<T>, super::Unsettled>,
) -> Result<NodeStep<T>, super::Unsettled> {
    let refuse = |kind, record: geom_core::k_stats::Recorded| NodeStep {
        result: NodeResult::Failed(NodeError {
            node: id,
            kind,
            escalations: Arc::new(Vec::new()),
            verdicts: Arc::new(record.verdicts),
            marks: Arc::new(record.marks),
            sym: Arc::default(),
            keys: None,
        }),
        reused: false,
        written: None,
    };
    let fail = |kind| refuse(kind, geom_core::k_stats::Recorded::default());
    let listed = members(
        doc,
        (env.clone(), op_env.lane.nominal.clone()),
        chain,
        |(params, _): &(crate::expr::VarEnv<T>, crate::expr::VarEnv<f64>)| params,
        |(params, nominal): &mut (crate::expr::VarEnv<T>, crate::expr::VarEnv<f64>), at| {
            doc.bind_member(params, at);
            doc.bind_member(nominal, at);
        },
    );
    let overlay = Overlay::new(results, beneath);
    let mut members = Vec::new();
    let mut reused = true;
    // Once a member refuses: the refusal said, and the family's record,
    // which is its members' in member order, a refused one's up to where
    // it refused. A member only unfinished is said where none is wrong,
    // so the members after it are asked too.
    let mut refused: Option<(NodeErrorKind, _, geom_core::k_stats::Recorded)> = None;
    for member in listed {
        if cancel.is_canceled() {
            return Err(super::Unsettled::Canceled);
        }
        let (value, (member_env, nominal)) = match member {
            Ok(member) => member,
            Err(fault) => return Ok(fail(fault.node_error())),
        };
        let at: Vec<(VarId, i64)> = chain.iter().copied().zip(value.iter().copied()).collect();
        let narrow: Vec<u32> = value
            .iter()
            .map(|&v| {
                u32::try_from(v).unwrap_or_else(|_| {
                    unreachable!("an admitted count is within u32 (`MemberCountFault::OutOfRange`)")
                })
            })
            .collect();
        let bound: BTreeMap<VarId, u32> =
            chain.iter().copied().zip(narrow.iter().copied()).collect();
        let member_op_env = super::wire::OpEnv {
            #[cfg(any(test, feature = "test-support"))]
            twist: op_env.twist,
            boolean_sweep: op_env.boolean_sweep,
            allowance: op_env.allowance,
            remedies: op_env.remedies,
            looks: op_env.looks,
            parts: op_env.parts,
            lane: super::wire::LaneEnv {
                params: &member_env,
                nominal: &nominal,
                witness: None,
                pass_two: op_env.lane.pass_two,
            },
            mints: op_env.mints,
        };
        let over = overlay.at(&bound);
        // Each member is looked up at its own keys: in the evaluation's
        // family by its values, or in the drive's store.
        let prior_member = match prior {
            super::FamilyPrior::Store(store, box_) => super::NodePrior::Store(store, box_),
            super::FamilyPrior::Kept(over, wake) => super::NodePrior::Kept(over, wake),
            super::FamilyPrior::None | super::FamilyPrior::Held(..) => {
                let mut held = prior.each().map(|family| family.members.at(&narrow));
                super::NodePrior::either(held.next().flatten(), held.next().flatten())
            }
        };
        let step = eval_member(&member_env, &over, prior_member, &member_op_env, &at)?;
        reused &= step.reused;
        match step.result {
            NodeResult::Ok(value) => {
                if let Some((.., log)) = &mut refused {
                    log.extend(&recorded(&value.verdicts, &value.marks));
                }
                members.push((narrow, value));
            }
            // A family of families is one member per value of all its
            // indices (`chain` is every index the node reaches), so a
            // member is one value.
            NodeResult::Members(_) => {
                unreachable!("a member binds every index its node reaches, so it is one value")
            }
            // The escalations stay the family's own.
            NodeResult::Failed(e) => {
                let wrong = !e.kind.is_unfinished();
                let own = recorded(&e.verdicts, &e.marks);
                // The loops the refusing member wrote are the family's
                // to draw in its place (`Evaluation::written`).
                let said = (
                    NodeErrorKind::MemberRefused {
                        at,
                        source: Box::new(e.kind),
                    },
                    step.written,
                );
                refused = Some(match refused.take() {
                    None => {
                        let mut log = geom_core::k_stats::Recorded::default();
                        for (_, v) in &members {
                            log.extend(&recorded(&v.verdicts, &v.marks));
                        }
                        log.extend(&own);
                        (said.0, said.1, log)
                    }
                    Some((kind, written, mut log)) => {
                        log.extend(&own);
                        if wrong {
                            (said.0, said.1, log)
                        } else {
                            (kind, written, log)
                        }
                    }
                });
                if wrong {
                    break;
                }
            }
            poisoned @ NodeResult::Poisoned { .. } => {
                return Ok(NodeStep {
                    result: poisoned,
                    reused: false,
                    written: None,
                });
            }
        }
    }
    if let Some((kind, written, log)) = refused {
        return Ok(NodeStep {
            written,
            ..refuse(kind, log)
        });
    }
    // Every member served, under an earlier family's keys, is that family:
    // its names and its gathers are the ones it holds.
    let keys = family_keys(&members);
    if reused
        && let Some(family) = prior.each().find(|family| {
            (family.content_key, family.naming_key) == keys && *family.members.over == *chain
        })
    {
        return Ok(NodeStep {
            result: NodeResult::Members(Arc::new(family.served())),
            reused,
            written: None,
        });
    }
    let members = Members {
        over: chain.into(),
        members,
    };
    // A family whose names do not gather refuses as one value's would.
    let result = match family_value(id, members) {
        Ok(result) => result,
        Err(kind) => return Ok(fail(kind)),
    };
    Ok(NodeStep {
        result,
        reused,
        written: None,
    })
}

/// A member's verdicts and marks, as the family's record takes them.
fn recorded(
    verdicts: &[geom_core::k_stats::Verdict],
    marks: &[geom_core::k_stats::Mark],
) -> geom_core::k_stats::Recorded {
    geom_core::k_stats::Recorded {
        verdicts: verdicts.to_vec(),
        escalations: Vec::new(),
        marks: marks.to_vec(),
    }
}

/// **A member's content key**: its operation's at the member's values,
/// then the values (D9: a node reading an index keys by its content key
/// and the index values).
pub(super) fn member_key(key: ContentKey, at: &[(VarId, i64)]) -> ContentKey {
    if at.is_empty() {
        return key;
    }
    let mut h = KeyHasher::new();
    h.write_u64(key.0 as u64);
    h.write_u64((key.0 >> 64) as u64);
    h.write_tag(tag::member::AT);
    h.write_u64(at.len() as u64);
    for word in at_words(at) {
        h.write_u64(word);
    }
    h.finish()
}

/// A member's place as words: each index's id and its value, in chain
/// order. What a member's content key and its mint scope both feed.
pub(super) fn at_words(at: &[(VarId, i64)]) -> impl Iterator<Item = u64> + '_ {
    at.iter().flat_map(|&(index, value)| {
        [
            u64::from(index.0.ordinal()),
            index.0.digest(),
            value.cast_unsigned(),
        ]
    })
}

/// **A family's keys**: its members', in order. A member's content key
/// holds its place ([`member_key`]).
fn family_keys<T: topo::AtRestPolicy + Decide>(
    members: &[(Vec<u32>, super::NodeValue<T>)],
) -> (ContentKey, NamingKey) {
    let mut content = KeyHasher::new();
    let mut naming = KeyHasher::new();
    content.write_tag(tag::member::FAMILY);
    naming.write_tag(tag::member::FAMILY);
    for (_, value) in members {
        for (h, key) in [
            (&mut content, value.content_key.0),
            (&mut naming, value.naming_key.0),
        ] {
            h.write_u64(key as u64);
            h.write_u64((key >> 64) as u64);
        }
    }
    (content.finish(), NamingKey(naming.finish().0))
}

/// **The family's result** ([`NodeResult::Members`]): its members, and
/// what they carry together; no whole value, a family of bodies among
/// them, which a read of one of its ports gathers
/// ([`super::FamilyResult::bodies`]), gathered here at each port its
/// members hold bodies at ([`super::FamilyResult::ports`]).
///
/// # Errors
///
/// The gather's refusal, a family whose names do not gather
/// ([`crate::names::name_family`]), as one value's naming refuses it.
pub(super) fn family_value<T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    members: Members<T>,
) -> Result<NodeResult<T>, NodeErrorKind> {
    let (content_key, naming_key) = family_keys(&members.members);
    // A family carries its members' carries together, each member's
    // as its own: every member is evaluated on its own, so its records
    // are keyed in its own arena, a boolean member's riding its payload.
    let carry = super::Carry::of_family(
        members
            .members
            .iter()
            .map(|(_, value)| value.carry.clone())
            .collect(),
    );
    let coincidences: Vec<crate::coincide::NamedCoincidence> = members
        .members
        .iter()
        .flat_map(|(_, value)| value.coincidences.iter().cloned())
        .collect();
    let mut log = geom_core::k_stats::Recorded::default();
    for (_, value) in &members.members {
        log.extend(&geom_core::k_stats::Recorded {
            verdicts: value.verdicts.to_vec(),
            escalations: value.escalations.to_vec(),
            marks: value.marks.to_vec(),
        });
    }
    let family = super::FamilyResult {
        node: id,
        members: Arc::new(members),
        carry,
        coincidences: coincidences.into(),
        verdicts: Arc::new(log.verdicts),
        escalations: Arc::new(log.escalations),
        marks: Arc::new(log.marks),
        content_key,
        naming_key,
        sym: Arc::default(),
        gathered: super::Gathered::default(),
        whole: Arc::default(),
    };
    for &port in family.ports() {
        family.bodies(port)?;
    }
    Ok(NodeResult::Members(Arc::new(family)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::cell::Cell;

    use geom_core::Tol;

    use super::*;
    use crate::eval::{CancelToken, NodeStep, parts, wire};

    /// A document declaring the index `k = index(count)`, and `k`.
    fn indexed(count: i64) -> (Doc<ProfileProgram>, VarId) {
        let tol = Tol::witness();
        let doc = Doc::<ProfileProgram>::empty_derived("members-cancel", tol);
        let name = crate::VarName::new("k").unwrap();
        let doc = doc
            .apply(
                &crate::DocEdit::DeclareVar {
                    name: name.clone(),
                    def: crate::VarDecl::Index {
                        count: crate::Formula::count(count),
                        after: None,
                    },
                },
                tol,
            )
            .unwrap()
            .doc;
        let k = doc.var_named(name.as_str()).unwrap();
        (doc, k)
    }

    /// `doc`'s family over `k`, each member a hand-built value, with
    /// `on_member` run at each member's values before it evaluates; and
    /// how many members evaluated.
    fn family(
        doc: &Doc<ProfileProgram>,
        k: VarId,
        cancel: &CancelToken,
        on_member: impl Fn(&[(VarId, i64)]),
    ) -> (Result<NodeStep<f64>, crate::eval::Unsettled>, usize) {
        let tol = Tol::witness();
        let env = doc.var_env::<f64>();
        let nominal = doc.var_env::<f64>();
        let parts = parts::Reached::awaiting([], tol);
        let op_env = wire::OpEnv {
            #[cfg(any(test, feature = "test-support"))]
            twist: None,
            boolean_sweep: topo::SweepStrategy::Realized,
            allowance: geom_core::WorkAllowance::ONE,
            remedies: None,
            looks: false,
            parts: &parts,
            lane: wire::LaneEnv {
                params: &env,
                nominal: &nominal,
                witness: None,
                pass_two: crate::eval::PassTwo::SkippedAtF64,
            },
            mints: geom_core::sym::MintScope::current(),
        };
        let evaluated = Cell::new(0usize);
        let id = RecipeNodeId::new(0, test_utils::refusal::tagged(1));
        let step = eval_family(
            doc,
            &env,
            id,
            &[k],
            (&Results::of(&BTreeMap::new()), BTreeSet::new()),
            crate::eval::FamilyPrior::None,
            cancel,
            &op_env,
            |_, _, _, _, at| {
                on_member(at);
                evaluated.set(evaluated.get() + 1);
                Ok(NodeStep {
                    result: NodeResult::Ok(NodeValue::hand_built(
                        crate::names::NameTable::new(),
                        crate::names::FragmentGroups::default(),
                        Vec::new(),
                    )),
                    reused: false,
                    written: None,
                })
            },
        );
        (step, evaluated.get())
    }

    /// **A family yields to cancelation member by member**: the token
    /// set while member 2 of ten evaluates stops the family before
    /// member 3, typed. Red if the family checks the token only between
    /// nodes — it then evaluates all ten — or reports a value.
    #[test]
    fn a_family_canceled_by_a_member_stops_before_the_next() {
        let (doc, k) = indexed(10);
        let cancel = CancelToken::new();
        let (step, evaluated) = family(&doc, k, &cancel, |at| {
            if at == [(k, 2)] {
                cancel.cancel();
            }
        });
        assert!(step.is_err(), "a canceled family holds no result");
        assert_eq!(evaluated, 3, "members 0, 1 and 2 evaluated, and no other");
    }

    /// An uncanceled family evaluates every member, in index order.
    #[test]
    fn an_uncanceled_family_evaluates_every_member() {
        let (doc, k) = indexed(5);
        let cancel = CancelToken::new();
        let seen = Cell::new(0i64);
        let (step, evaluated) = family(&doc, k, &cancel, |at| {
            assert_eq!(at, [(k, seen.get())], "members in index order");
            seen.set(seen.get() + 1);
        });
        let Ok(NodeStep {
            result: NodeResult::Members(family),
            ..
        }) = step
        else {
            panic!("a family of five evaluates");
        };
        assert_eq!(evaluated, 5, "one evaluation per member");
        assert_eq!(family.members.members.len(), 5, "five members held");
    }

    /// **Every view of a family is the family it was read from**: each
    /// member's view points back at the one `Arc` the results hold, as
    /// does the family read as it stands where a member binds none of
    /// its indices. Red if the overlay copies the family into a view.
    #[test]
    fn every_view_of_a_family_shares_its_family() {
        let (doc, k) = indexed(3);
        let (step, _) = family(&doc, k, &CancelToken::new(), |_| {});
        let Ok(NodeStep {
            result: NodeResult::Members(held),
            ..
        }) = step
        else {
            panic!("a family of three evaluates");
        };
        let id = held.node;
        let results = BTreeMap::from([(id, Arc::new(NodeResult::Members(Arc::clone(&held))))]);
        let results = Results::of(&results);
        let overlay = Overlay::new(&results, [id]);
        for at in 0..3 {
            let over = overlay.at(&BTreeMap::from([(k, at)]));
            let Some(NodeResult::Ok(view)) = over.get(&id) else {
                panic!("member {at} stands as one value");
            };
            let back = view
                .family
                .as_ref()
                .expect("a member's view keeps its family");
            assert!(
                back.shares(&held),
                "member {at}'s view points at the family the results hold"
            );
        }
        let unbound = overlay.at(&BTreeMap::new());
        let Some(NodeResult::Members(unbound)) = unbound.get(&id) else {
            panic!("a family whose indices are not bound stands as a family");
        };
        assert!(
            Arc::ptr_eq(unbound, &held),
            "a family read as it stands is the family the results hold"
        );
    }

    /// **A member reads every entry it does not replace where it
    /// stands**: over a base of many values, a failed entry and a
    /// family, each member's results hold the member of the family alone
    /// of their own, every value read is the base's own entry (the very
    /// one, not a copy of it), and the failed entry reads as poisoned
    /// through itself. Red if a member's results copy the map they stand
    /// over.
    #[test]
    fn a_member_reads_every_entry_it_does_not_replace_where_it_stands() {
        let (doc, k) = indexed(3);
        let (step, _) = family(&doc, k, &CancelToken::new(), |_| {});
        let Ok(NodeStep {
            result: NodeResult::Members(held),
            ..
        }) = step
        else {
            panic!("a family of three evaluates");
        };
        let at = |n: u64| RecipeNodeId::new(1, n);
        let values: Vec<RecipeNodeId> = (0..64).map(at).collect();
        let failed = at(64);
        let mut results: crate::eval::results::Settled<f64> = values
            .iter()
            .map(|&id| {
                let value = NodeValue::hand_built(
                    crate::names::NameTable::new(),
                    crate::names::FragmentGroups::default(),
                    Vec::new(),
                );
                (id, Arc::new(NodeResult::Ok(value)))
            })
            .collect();
        results.insert(
            failed,
            Arc::new(NodeResult::Failed(NodeError {
                node: failed,
                kind: NodeErrorKind::MissingInput { input: failed },
                escalations: Arc::new(Vec::new()),
                verdicts: std::sync::Arc::default(),
                marks: std::sync::Arc::default(),
                sym: Arc::default(),
                keys: None,
            })),
        );
        results.insert(held.node, Arc::new(NodeResult::Members(Arc::clone(&held))));
        let results = Results::of(&results);
        let overlay = Overlay::new(&results, values.iter().copied().chain([failed, held.node]));
        for member in 0..3 {
            let over = overlay.at(&BTreeMap::from([(k, member)]));
            assert_eq!(
                over.replaced(),
                1,
                "member {member}'s results hold its member of the family alone"
            );
            assert!(
                matches!(over.get(&held.node), Some(NodeResult::Ok(_))),
                "member {member} reads its member of the family"
            );
            for id in &values {
                let (Some(read), Some(base)) = (over.get(id), results.get(id)) else {
                    panic!("member {member} reads {id:?}");
                };
                assert!(
                    std::ptr::eq(read, base),
                    "member {member} reads {id:?} as the base's own entry"
                );
            }
            assert!(
                matches!(
                    over.get(&failed),
                    Some(NodeResult::Poisoned { through }) if *through == failed
                ),
                "member {member} reads the failed entry as poisoned through it"
            );
        }
    }
}
