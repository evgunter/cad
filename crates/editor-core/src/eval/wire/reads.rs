//! **A node's reads: what its keys hash and all its op reads** (D10).
//!
//! [`seen_reads`] lists a node's reads once, one [`SeenRead`] per read
//! of an operation's port, each as its reader sees it; the node's keys
//! hash that list. Its op is handed the same list ([`super::run_op`])
//! and no evaluation's results: every operand it reads it reads through
//! a [`View`] of the list, and a view holds what the list names and
//! nothing past it. A member read sees one member of its family, and its
//! view of the family holds that member alone; a read of a family whole
//! holds the family. So the op reads past the value that stands only
//! where the list does, and a value its keys do not hash is no value it
//! can name. A lookup past a view is a kernel bug, refused loudly.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::Decide;

use super::{
    OpOut, ValuePayload, member_at, member_port, member_read, names, selection_member, value_as,
    wrong_operand,
};
use crate::eval::slots::SlotValues;
use crate::eval::{FamilyResult, NodeErrorKind, NodeValue, Stand};
use crate::node::{Node, RecipeNodeId};
use crate::program::ProfileProgram;
/// **What a read sees of an operation it reaches** ([`SeenRead`]).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seen {
    /// The value standing in the results: the operation's own, or in a
    /// member's evaluation the member bound at the reader's indices.
    Stands,
    /// The family whole.
    Whole,
    /// The member of the family at these index values.
    Member(Vec<i64>),
}

impl Seen {
    /// **The value this read is of `stands`**, the results' entry for
    /// the operation, and the member's place among its family's bodies
    /// where it is a member.
    ///
    /// A member read that picks no member (another rank, a value no
    /// member stands at, an operation that is no family) is the op's to
    /// refuse; it sees the family, which holds whatever any read of it
    /// reaches.
    fn of<'v, T: topo::AtRestPolicy + Decide>(
        &self,
        at: RecipeNodeId,
        stands: Stand<'v, T>,
    ) -> (Stand<'v, T>, Option<u32>) {
        match self {
            Self::Stands => (stands, None),
            Self::Whole => (whole(stands), None),
            Self::Member(values) => {
                let whole = whole(stands);
                match family(whole).map(|family| member_at(at, &family.members, values)) {
                    Some(Ok((place, member))) => (Stand::Value(member), Some(place)),
                    Some(Err(_)) | None => (whole, None),
                }
            }
        }
    }
}

/// **One read of an operation's output, as its reader sees it**: the
/// variable the read comes through, the operation and port it reaches,
/// and the value the read is of that operation, which is not always the
/// results' entry. In a member's evaluation that entry is the member
/// bound at the reader's own indices, and a read that takes the family
/// whole, or picks another member, reads past it.
///
/// What a node's keys hash of its upstream, and what anything gathered
/// from "the operations a node reads" is gathered from
/// ([`seen_reads`]).
pub(crate) struct SeenRead<'v, T: topo::AtRestPolicy + Decide> {
    /// The seat the read is made at.
    pub seat: crate::OperandSlot,
    /// The variable the read comes through, which its reader's names
    /// and carried records cite: a body's own read and a source of it
    /// reach one output and name apart.
    pub read: crate::VarId,
    /// The operation read.
    pub at: RecipeNodeId,
    /// Its output.
    pub port: u8,
    /// The value the read sees: the entry that stands, the family
    /// whole (a family that is no one value among them), or the member
    /// its index picks.
    pub value: Stand<'v, T>,
    /// The picked member's place among its family's bodies; `None` for
    /// any other read. A reader that reports a seat by its place reads
    /// it (`member_place`), and it moves with the members before it.
    pub place: Option<u32>,
    /// The entry that stands in the results for the operation.
    stands: Stand<'v, T>,
    /// How the read sees it.
    seen: Seen,
}

/// **`node`'s reads of the operations upstream of it**, one per read in
/// field order, each once per operation and port its variable reaches
/// ([`crate::doc::Doc::read_ports`]), as the read sees it
/// ([`SeenRead`]); `stands` holds the results' entry of every operation
/// upstream. The one place a read's upstream is chosen, by the
/// resolvers the op itself reads through ([`member_read`],
/// [`selection_read`]).
///
/// A read of a yield, which is a family to every reader, sees it whole
/// where it picks no member; a pose definition sees what each of its reads sees, a
/// selection of a member that member; two reads of one operation
/// through one variable that see it differently see it whole. A read
/// whose member does not resolve is the op's to refuse, and sees the
/// family whole. A placement's constraint side reading its own copy is
/// no upstream read (`Doc::upstream_of`'s one exemption, the same
/// predicate).
pub(crate) fn seen_reads<'v, T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    node: &Node<ProfileProgram>,
    doc: &crate::doc::Doc<ProfileProgram>,
    (stands, beneath): (
        &BTreeMap<RecipeNodeId, Stand<'v, T>>,
        &dyn Fn(RecipeNodeId) -> Option<Stand<'v, T>>,
    ),
    vals: &SlotValues<T>,
    params: &crate::expr::VarEnv<T>,
) -> Reads<'v, T> {
    let mut reads = Vec::new();
    for (seat, var) in node.operand_rows() {
        if crate::mate::solve::own_copy_side(doc, id, seat, var) {
            continue;
        }
        let ports = doc.read_ports(var);
        let mut seen: BTreeMap<RecipeNodeId, Seen> = BTreeMap::new();
        let mut note = |at: RecipeNodeId, as_seen: Seen| {
            seen.entry(at)
                .and_modify(|held| {
                    if *held != as_seen {
                        *held = Seen::Whole;
                    }
                })
                .or_insert(as_seen);
        };
        match member_read(node, doc, (seat, var), vals, params) {
            Ok(Some((family, values))) => {
                for &(at, _) in &ports {
                    let member = at == family;
                    note(
                        at,
                        if member {
                            Seen::Member(values.clone())
                        } else {
                            Seen::Whole
                        },
                    );
                }
            }
            // A yield is a family to every reader (D10 `[repetition]`):
            // a read of one that picks no member reads it whole.
            Ok(None) if !doc.family_through_sources(var) => {
                see(doc, seat, var, params, &mut note, &mut Vec::new());
            }
            Ok(None) | Err(_) => ports.iter().for_each(|&(at, _)| note(at, Seen::Whole)),
        }
        for (at, port) in ports {
            let Some(&standing) = stands.get(&at) else {
                unreachable!("every operation a node reads is in its upstream")
            };
            // An operation the walk named no view of is seen whole.
            let (value, place) = seen.get(&at).unwrap_or(&Seen::Whole).of(at, standing);
            reads.push(SeenRead {
                seat,
                read: var,
                at,
                port,
                value,
                place,
                stands: standing,
                seen: seen.get(&at).cloned().unwrap_or(Seen::Whole),
            });
        }
    }
    let beneath = reads
        .iter()
        .filter_map(|read| {
            let profile = axis_profile(doc, read)?;
            let Some(stands) = beneath(profile) else {
                unreachable!("a revolve that stands has its profile in the results")
            };
            Some((read.seat, profile, stands))
        })
        .collect();
    Reads {
        list: reads,
        beneath,
    }
}

/// **The profile under a read of a revolve's axis** (its port 1), which
/// the axis is read off ([`super::pose`]'s `output`): `None` for any
/// other read.
fn axis_profile<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    read: &SeenRead<'_, T>,
) -> Option<RecipeNodeId> {
    match doc.node(read.at)? {
        Node::Revolve { profile, .. } if read.port == 1 => {
            crate::eval::read_at(doc, crate::OperandSlot::Profile, *profile).ok()
        }
        _ => None,
    }
}

/// [`seen_reads`] of a read at a seat that takes no family whole,
/// through the definitions it reads: a pose definition's reads each as
/// [`pose::eval_posed`] and [`trace::drawn`] read them
/// ([`project_selection`]).
fn see<T: Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    params: &crate::expr::VarEnv<T>,
    note: &mut impl FnMut(RecipeNodeId, Seen),
    walked: &mut Vec<crate::VarId>,
) {
    if walked.contains(&var) {
        return;
    }
    walked.push(var);
    if let Some(crate::VarDef::Pose(def)) = doc.var(var).map(crate::Var::def) {
        for (_, &read, _, _) in def.reads() {
            see(doc, slot, read, params, note, walked);
        }
        return;
    }
    let as_seen = match selection_read(doc, slot, var, params) {
        Ok(Some((family, values))) => {
            note(family, Seen::Member(values));
            return;
        }
        Err(_) => Seen::Whole,
        // A member read of a source below a seat is projected by no
        // reader ([`project_selection`] projects a selection's alone),
        // so it is seen whole: the family holds the entry that stands
        // and the member alike, whichever a reader comes to read.
        Ok(None) if doc.through_sources(var).is_indexed() => Seen::Whole,
        Ok(None) => Seen::Stands,
    };
    for (at, _) in doc.read_ports(var) {
        note(at, as_seen.clone());
    }
}

/// **The member a read below a seat picks**: a selection's, by its own
/// indices ([`selection_member`]); `None` for any other read.
pub(super) fn selection_read<T: Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    params: &crate::expr::VarEnv<T>,
) -> Result<Option<(RecipeNodeId, Vec<i64>)>, NodeErrorKind> {
    match doc.selection(var) {
        Some(select) => selection_member(doc, slot, select, params),
        None => Ok(None),
    }
}

/// [`Stand::whole`]'s read: in a member's view, the family the member
/// stands for ([`NodeValue::family`]); the entry itself otherwise.
fn whole<T: topo::AtRestPolicy + Decide>(stands: Stand<'_, T>) -> Stand<'_, T> {
    match stands {
        Stand::Value(v) => v.family.as_deref().map_or(stands, Stand::Family),
        Stand::Family(_) => stands,
    }
}

/// The family `stands` is, if it is one.
fn family<T: topo::AtRestPolicy + Decide>(stands: Stand<'_, T>) -> Option<&FamilyResult<T>> {
    match stands {
        Stand::Value(_) => None,
        Stand::Family(family) => Some(family),
    }
}

/// **A node's reads** ([`seen_reads`]): its keys' list, and the views
/// its op reads its operands through. Built by [`seen_reads`] alone.
pub(crate) struct Reads<'v, T: topo::AtRestPolicy + Decide> {
    list: Vec<SeenRead<'v, T>>,
    /// **The profile under each read of a revolve's axis**, by the
    /// read's seat: the axis is the lift of a line through its profile's
    /// plane, read off the profile, and the revolve's keys hash its
    /// profile's, so the reader's keys, which hash the revolve's, fix it.
    beneath: Vec<(crate::OperandSlot, RecipeNodeId, Stand<'v, T>)>,
}

impl<'v, T: topo::AtRestPolicy + Decide> Reads<'v, T> {
    /// The list, in field order: what the node's keys hash.
    pub(crate) fn list(&self) -> &[SeenRead<'v, T>] {
        &self.list
    }

    /// **What the read at `seat` sees**, of every operation it reaches.
    pub(crate) fn view(&self, seat: crate::OperandSlot) -> View<'_, T> {
        View::of(
            self.list.iter().filter(|read| read.seat == seat),
            self.beneath.iter().filter(|(at, ..)| *at == seat),
        )
    }

    /// **What every read sees**, for a node that reads each operation
    /// through one view: two reads that see one operation apart clash,
    /// and a reader of a clash is a kernel bug (`run_op` projects such a
    /// node read by read).
    pub(crate) fn view_all(&self) -> View<'_, T> {
        View::of(self.list.iter(), self.beneath.iter())
    }
}

/// **An operation as a view holds it**: one value, or the family read
/// whole, or one member of it.
#[derive(Clone)]
struct Held<'r, T: topo::AtRestPolicy + Decide> {
    /// What a read of it as one value answers: the entry that stands, a
    /// member its read picks, a projected member or half; `None` for a
    /// family that is no one value.
    value: Option<Cow<'r, NodeValue<T>>>,
    /// The family a read of it whole reads, and whether the family is
    /// what stands (a family outside its binder) rather than the family
    /// of the member that stands.
    whole: Option<(&'r FamilyResult<T>, bool)>,
    /// The members a member read of it may take: every member of a
    /// family read whole, the one member a member read picks.
    members: Option<(&'r FamilyResult<T>, Option<Vec<i64>>)>,
    /// The entry that stands, where it is one member's view of its
    /// family: in a member's evaluation, the member the reader stands at.
    bound: Option<&'r NodeValue<T>>,
}

#[derive(Clone)]
enum Entry<'r, T: topo::AtRestPolicy + Decide> {
    Held(Held<'r, T>),
    /// Two reads that see the operation apart, in one view.
    Clash,
}

/// **An operation as a read sees it, by kind**: one value, or a family
/// that is no one value.
pub(crate) enum Got<'a, T: topo::AtRestPolicy + Decide> {
    /// One value.
    Value(&'a NodeValue<T>),
    /// A family that is no one value.
    Family(&'a FamilyResult<T>),
}

impl<'a, T: topo::AtRestPolicy + Decide> Got<'a, T> {
    /// **`at` in a finished evaluation, read whole**: `None` where it
    /// holds no value.
    pub(crate) fn in_evaluation(
        ev: &'a crate::eval::Evaluation<T>,
        at: RecipeNodeId,
    ) -> Option<Self> {
        match ev.nodes.get(&at)? {
            crate::eval::NodeResult::Ok(value) => Some(Self::Value(value)),
            crate::eval::NodeResult::Members(family) => Some(Self::Family(family)),
            crate::eval::NodeResult::Failed(_) | crate::eval::NodeResult::Poisoned { .. } => None,
        }
    }
}

/// **What an op reads of its operands**: each operation a read reaches,
/// as the read sees it ([`Reads::view`]), and only those. An op holds
/// no other door to an operation's value, so it reads none its keys do
/// not hash. A probe of a finished evaluation reads it whole
/// ([`View::of_evaluation`]).
pub(crate) struct View<'r, T: topo::AtRestPolicy + Decide> {
    entries: BTreeMap<RecipeNodeId, Entry<'r, T>>,
    /// Whether this is a finished evaluation's whole results, where an
    /// operation absent is one with no value; in an op's view it is a
    /// read past the list.
    finished: bool,
}

impl<T: topo::AtRestPolicy + Decide> Clone for View<'_, T> {
    fn clone(&self) -> Self {
        Self {
            entries: self.entries.clone(),
            finished: self.finished,
        }
    }
}

impl<'r, T: topo::AtRestPolicy + Decide> View<'r, T> {
    fn of<'a: 'r, 'v: 'a>(
        reads: impl Iterator<Item = &'a SeenRead<'v, T>>,
        beneath: impl Iterator<Item = &'a (crate::OperandSlot, RecipeNodeId, Stand<'v, T>)>,
    ) -> Self {
        let mut entries: BTreeMap<RecipeNodeId, (Entry<'r, T>, Option<&'a Seen>)> = BTreeMap::new();
        for read in reads {
            let held = Entry::Held(Held::of(read.stands, &read.seen, read.at));
            entries
                .entry(read.at)
                .and_modify(|(entry, seen)| {
                    if *seen != Some(&read.seen) {
                        *entry = Entry::Clash;
                    }
                })
                .or_insert((held, Some(&read.seen)));
        }
        for &(_, at, stands) in beneath {
            entries
                .entry(at)
                .or_insert((Entry::Held(Held::of(stands, &Seen::Stands, at)), None));
        }
        Self {
            entries: entries
                .into_iter()
                .map(|(at, (entry, _))| (at, entry))
                .collect(),
            finished: false,
        }
    }

    /// **The op's own value, alone**: what a placement's own side reads
    /// (its copy before placement, a datum's frame before placement),
    /// which is no upstream read.
    pub(crate) fn own(id: RecipeNodeId, value: NodeValue<T>) -> Self {
        Self {
            entries: BTreeMap::from([(
                id,
                Entry::Held(Held {
                    value: Some(Cow::Owned(value)),
                    whole: None,
                    members: None,
                    bound: None,
                }),
            )]),
            finished: false,
        }
    }

    /// **A finished evaluation's results, whole**: what a probe or a
    /// report reads after the run, which keys nothing. An operation
    /// that failed, or that the evaluation does not hold, has no value.
    pub(crate) fn of_evaluation(ev: &'r crate::eval::Evaluation<T>) -> Self {
        let entries = ev
            .nodes
            .iter()
            .filter_map(|(&at, result)| {
                let held = match result {
                    crate::eval::NodeResult::Ok(v) => Held {
                        value: Some(Cow::Borrowed(v)),
                        whole: None,
                        members: None,
                        bound: None,
                    },
                    crate::eval::NodeResult::Members(family) => Held {
                        value: None,
                        whole: Some((family, true)),
                        members: Some((family, None)),
                        bound: None,
                    },
                    crate::eval::NodeResult::Failed(_)
                    | crate::eval::NodeResult::Poisoned { .. } => return None,
                };
                Some((at, Entry::Held(held)))
            })
            .collect();
        Self {
            entries,
            finished: true,
        }
    }

    fn held(&self, at: RecipeNodeId) -> Option<&Held<'r, T>> {
        match self.entries.get(&at) {
            Some(Entry::Held(held)) => Some(held),
            Some(Entry::Clash) => unreachable!(
                "two reads in one view see {at:?} apart: the op reads them read by read"
            ),
            None if self.finished => None,
            None => unreachable!(
                "an op read {at:?}, which no read of its node's list reaches: its keys do not \
                 hash it"
            ),
        }
    }

    /// **The operation `at`, as the read sees it**: `None` only for an
    /// operation a finished evaluation holds no value of.
    pub(crate) fn get(&self, at: RecipeNodeId) -> Option<Got<'_, T>> {
        let held = self.held(at)?;
        Some(match (&held.value, held.whole) {
            (Some(value), _) => Got::Value(value),
            (None, Some((family, _))) => Got::Family(family),
            (None, None) => unreachable!("a held operation is a value or a family"),
        })
    }

    /// **The family a read of `at` reads whole** (D10 `[repetition]`):
    /// the family that stands at `at` outside its binder, or, in a
    /// member's view, the family the member stands for; `None` where the
    /// read sees one value — a member it picks, or a projected one.
    pub(crate) fn family(&self, at: RecipeNodeId) -> Option<&FamilyResult<T>> {
        self.held(at)?.whole.map(|(family, _)| family)
    }

    /// **The member `at` stands as, where its entry is one member's
    /// view of its family**: in a member's evaluation, the member the
    /// reader stands at. `None` for every other entry.
    pub(crate) fn bound(&self, at: RecipeNodeId) -> Option<&NodeValue<T>> {
        self.held(at)?.bound
    }

    /// **Whether `at` stands as a family** outside its binder: in a
    /// member's view `at` is that member's value, and this is `false`.
    pub(crate) fn stands_as_family(&self, at: RecipeNodeId) -> bool {
        self.held(at)
            .is_some_and(|held| held.value.is_none() && held.whole.is_some_and(|(_, out)| out))
    }

    /// **The family a member read of `at` at `values` takes its member
    /// out of**: the family read whole, or the one member the read picks.
    ///
    /// # Errors
    ///
    /// The refusal of a read of no family as one.
    fn holder(&self, at: RecipeNodeId, values: &[i64]) -> Result<&FamilyResult<T>, NodeErrorKind> {
        match self.held(at).and_then(|held| held.members.as_ref()) {
            Some((family, None)) => Ok(family),
            Some((family, Some(picked))) if picked == values => Ok(family),
            Some((_, Some(picked))) => unreachable!(
                "an op read member {values:?} of {at:?}, whose read picks member {picked:?}: its \
                 keys do not hash it"
            ),
            None => Err(match value_as(self, at, crate::eval::family::FAMILY) {
                Ok(value) => wrong_operand(value, at, crate::eval::family::FAMILY),
                Err(refusal) => refusal,
            }),
        }
    }

    /// **The member of `at` at `values`**: its place among its family's
    /// members and its own value.
    ///
    /// # Errors
    ///
    /// [`Self::holder`]'s, and [`member_at`]'s of values no member
    /// stands at.
    pub(crate) fn member(
        &self,
        at: RecipeNodeId,
        values: &[i64],
    ) -> Result<(u32, &NodeValue<T>), NodeErrorKind> {
        member_at(at, &self.holder(at, values)?.members, values)
    }

    /// **The member of `at` at `values`, as a read of its port `port`
    /// holds it** ([`member_projected`]).
    ///
    /// # Errors
    ///
    /// [`Self::holder`]'s and [`member_projected`]'s.
    pub(crate) fn projected_member(
        &self,
        at: RecipeNodeId,
        port: u8,
        values: &[i64],
    ) -> Result<(RecipeNodeId, u32, NodeValue<T>), NodeErrorKind> {
        member_projected(self.holder(at, values)?, port, values)
    }

    /// **This view, each of `replaced` (an operation, the output it
    /// projects, the value, and whether the value is a member read out
    /// of its family) read in place of its operation's value**, or
    /// `None` when `replaced` is empty. A projected member is that
    /// member, never its family read whole; a half or a piece stands
    /// where its operation stood.
    pub(crate) fn with_replaced(
        &self,
        replaced: Vec<(RecipeNodeId, u32, NodeValue<T>, bool)>,
    ) -> Option<Self> {
        if replaced.is_empty() {
            return None;
        }
        // One view holds one body per operation: a node reading two
        // bodies of one operation is projected read by read
        // (`run_op`'s `per_operand`).
        for (i, (at, index, ..)) in replaced.iter().enumerate() {
            if replaced[..i].iter().any(|(a, b, ..)| a == at && b != index) {
                unreachable!(
                    "a node read two bodies of {at:?} into one view: project it read by read"
                );
            }
        }
        let mut view = self.clone();
        for (at, _, value, member) in replaced {
            let Some(held) = self.held(at) else {
                unreachable!("a projection replaces an operation its view holds")
            };
            let held = Held {
                value: Some(Cow::Owned(value)),
                whole: if member { None } else { held.whole },
                members: held.members.clone(),
                bound: held.bound,
            };
            view.entries.insert(at, Entry::Held(held));
        }
        Some(view)
    }
}

impl<'r, T: topo::AtRestPolicy + Decide> Held<'r, T> {
    /// **`stands` as the read sees it** (`seen`).
    fn of(stands: Stand<'r, T>, seen: &Seen, at: RecipeNodeId) -> Self {
        let bound = match stands {
            Stand::Value(v) if v.family.is_some() => Some(v),
            Stand::Value(_) | Stand::Family(_) => None,
        };
        Self {
            bound,
            ..Self::seen(stands, seen, at)
        }
    }

    /// [`Self::of`] but for the member the entry stands for.
    fn seen(stands: Stand<'r, T>, seen: &Seen, at: RecipeNodeId) -> Self {
        let read_whole = |stands: Stand<'r, T>| match (stands, whole(stands)) {
            (Stand::Value(v), Stand::Family(family)) => Self {
                value: Some(Cow::Borrowed(v)),
                whole: Some((family, false)),
                members: Some((family, None)),
                bound: None,
            },
            (Stand::Family(family), _) => Self {
                value: None,
                whole: Some((family, true)),
                members: Some((family, None)),
                bound: None,
            },
            (Stand::Value(v), Stand::Value(_)) => Self {
                value: Some(Cow::Borrowed(v)),
                whole: None,
                members: None,
                bound: None,
            },
        };
        match seen {
            Seen::Stands => match stands {
                Stand::Value(v) => Self {
                    value: Some(Cow::Borrowed(v)),
                    whole: None,
                    members: None,
                    bound: None,
                },
                Stand::Family(family) => Self {
                    value: None,
                    whole: Some((family, true)),
                    members: Some((family, None)),
                    bound: None,
                },
            },
            Seen::Whole => read_whole(stands),
            Seen::Member(values) => match family(whole(stands)) {
                Some(family) => match member_at(at, &family.members, values) {
                    Ok((_, member)) => Self {
                        value: Some(Cow::Borrowed(member)),
                        whole: None,
                        members: Some((family, Some(values.clone()))),
                        bound: None,
                    },
                    // A member read that picks no member is the op's
                    // to refuse, and sees the family whole.
                    Err(_) => read_whole(stands),
                },
                None => read_whole(stands),
            },
        }
    }
}
/// **The member of `family` at the index values `at`, as a read of its
/// port `port` holds it** (`xs[i]`, D10 `[repetition]`): the member's own
/// body at that port, alone at output 0, named as the family names it at
/// its place ([`names::name_member`]), with the member's own carry; the
/// empty value at a place that holds no body. The member alone is read:
/// no other member's body is gathered.
///
/// # Errors
///
/// [`NodeErrorKind::MemberOutOfRange`] where no member stands at `at`;
/// [`member_port`]'s refusal of a member that holds no body.
pub(super) fn member_projected<T: topo::AtRestPolicy + Decide>(
    family: &FamilyResult<T>,
    port: u8,
    at: &[i64],
) -> Result<(RecipeNodeId, u32, NodeValue<T>), NodeErrorKind> {
    let node = family.node;
    let (index, member) = member_at(node, &family.members, at)?;
    let place = member_port(node, member, port)?;
    let values: Vec<u32> = family.members.members[index as usize].0.clone();
    let Some(body) = place.body else {
        // An absent member is the empty value, as its one read sees it:
        // each seat takes it as it takes an empty result.
        let empty = OpOut::<T>::empty();
        return Ok((
            node,
            index,
            NodeValue {
                payload: empty.payload,
                outputs: empty.outputs.into(),
                carry: place.carry,
                family: None,
                ..member.clone()
            },
        ));
    };
    let table = names::name_member(
        node,
        &family.members.member_at(&values),
        place.names.table(),
        Some(body.body()),
    )
    .map_err(NodeErrorKind::Naming)?;
    let names = crate::eval::OutputNames::new(table, Arc::default());
    Ok((
        node,
        index,
        NodeValue {
            payload: ValuePayload::Body(body),
            outputs: Arc::new([names]),
            carry: place.carry,
            family: None,
            ..member.clone()
        },
    ))
}
