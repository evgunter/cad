//! **A node's reads: what its keys hash and all its op reads** (D10).
//!
//! [`seen_reads`] lists a node's reads once, one [`SeenRead`] per read
//! of an operation's port, each with what the read sees of it, resolved
//! once ([`Sight`]): the node's keys hash that list, and its op is
//! handed the same list ([`super::run_op`]) and no evaluation's results.
//! Every operand the op reads it reads through a [`View`] of the list,
//! built from the same sights, and a view holds what the list names and
//! nothing past it. A member read sees one member of its family, and its
//! view of the family holds that member alone; a read of a family whole
//! holds the family. A lookup past a view is refused at the reading node
//! as a missing input ([`NodeErrorKind::MissingInput`]), as a read of an
//! absent result is.
//!
//! Outside the list, by design: the clearance's `f64` rebuild
//! (`super::Witnessing`) and an instance's part run (`OpEnv::parts`).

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

/// **The family a member's view stands for** ([`NodeValue::family`]),
/// opened here alone: a read of the family whole is a read the node's
/// list names ([`Sight::Whole`]), and no reader holding the member's
/// value can name its family past it.
pub(crate) struct FamilyOf<T: topo::AtRestPolicy + Decide>(Arc<FamilyResult<T>>);

impl<T: topo::AtRestPolicy + Decide> FamilyOf<T> {
    /// The member's view of `family` (`members::overlay`).
    pub(crate) fn new(family: Arc<FamilyResult<T>>) -> Self {
        Self(family)
    }

    /// Whether this is `family`, by pointer: no copy was made.
    #[cfg(test)]
    pub(crate) fn shares(&self, family: &Arc<FamilyResult<T>>) -> bool {
        Arc::ptr_eq(&self.0, family)
    }
}

impl<T: topo::AtRestPolicy + Decide> Clone for FamilyOf<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: topo::AtRestPolicy + Decide> core::fmt::Debug for FamilyOf<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("FamilyOf").field(&self.0.node).finish()
    }
}

/// **What a read sees of an operation it reaches**, as the walk notes
/// it ([`seen_reads`]), before it is resolved against what stands.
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

/// **What a read sees of an operation, resolved against the entry that
/// stands**: the one derivation the node's keys hash ([`SeenRead::value`],
/// [`SeenRead::place`]) and its op reads ([`View`]).
#[derive(Clone)]
enum Sight<'v, T: topo::AtRestPolicy + Decide> {
    /// The entry that stands.
    Stands(Stand<'v, T>),
    /// The entry that stands, read whole: the family a member's view
    /// stands for, the family that stands, or the one value where there
    /// is no family. A member read that picks no member (another rank,
    /// a value no member stands at, an operation that is no family) is
    /// the op's to refuse, and sees it so.
    Whole(Stand<'v, T>),
    /// One member of a family.
    Member {
        /// The entry that stands.
        stands: Stand<'v, T>,
        /// The family it is a member of.
        family: &'v FamilyResult<T>,
        /// Its index values.
        values: Vec<i64>,
        /// Its place among the family's bodies.
        place: u32,
        /// Its value.
        member: &'v NodeValue<T>,
    },
}

impl Seen {
    /// **This read resolved against `stands`**, the results' entry for
    /// `at`: its member found once, here.
    fn sight<'v, T: topo::AtRestPolicy + Decide>(
        &self,
        at: RecipeNodeId,
        stands: Stand<'v, T>,
    ) -> Sight<'v, T> {
        match self {
            Self::Stands => Sight::Stands(stands),
            Self::Whole => Sight::Whole(stands),
            Self::Member(values) => match whole(stands) {
                Stand::Family(family) => match member_at(at, &family.members, values) {
                    Ok((place, member)) => Sight::Member {
                        stands,
                        family,
                        values: values.clone(),
                        place,
                        member,
                    },
                    Err(_) => Sight::Whole(stands),
                },
                Stand::Value(_) => Sight::Whole(stands),
            },
        }
    }
}

impl<'v, T: topo::AtRestPolicy + Decide> Sight<'v, T> {
    /// The value the read is of the operation: what the keys hash.
    fn value(&self) -> Stand<'v, T> {
        match self {
            Self::Stands(stands) => *stands,
            Self::Whole(stands) => whole(*stands),
            Self::Member { member, .. } => Stand::Value(member),
        }
    }

    /// The picked member's place, for a member read.
    fn place(&self) -> Option<u32> {
        match self {
            Self::Member { place, .. } => Some(*place),
            Self::Stands(_) | Self::Whole(_) => None,
        }
    }

    /// The entry that stands.
    fn stands(&self) -> Stand<'v, T> {
        match self {
            Self::Stands(stands) | Self::Whole(stands) | Self::Member { stands, .. } => *stands,
        }
    }
}

/// **One read of an operation's output, as its reader sees it**: the
/// variable the read comes through, the operation and port it reaches,
/// and what the read sees of that operation, which is not always the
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
    /// What the read sees of it.
    sight: Sight<'v, T>,
}

impl<'v, T: topo::AtRestPolicy + Decide> SeenRead<'v, T> {
    /// **The value the read sees**: the entry that stands, the family
    /// whole (a family that is no one value among them), or the member
    /// its index picks.
    pub(crate) fn value(&self) -> Stand<'v, T> {
        self.sight.value()
    }

    /// **The picked member's place among its family's bodies**; `None`
    /// for any other read. A reader that reports a seat by its place
    /// reads it (`member_place`), and it moves with the members before
    /// it.
    pub(crate) fn place(&self) -> Option<u32> {
        self.sight.place()
    }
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
    stands: &BTreeMap<RecipeNodeId, Stand<'v, T>>,
    beneath: &dyn Fn(RecipeNodeId) -> Option<Stand<'v, T>>,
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
            let sight = seen.get(&at).unwrap_or(&Seen::Whole).sight(at, standing);
            reads.push(SeenRead {
                seat,
                read: var,
                at,
                port,
                sight,
            });
        }
    }
    let beneath = reads
        .iter()
        .flat_map(|read| axis_profiles(doc, read).map(|profile| (read.seat, profile)))
        .map(|(seat, profile)| {
            let Some(stands) = beneath(profile) else {
                unreachable!("a revolve that stands has its profiles in the results")
            };
            (seat, profile, stands)
        })
        .collect();
    Reads {
        list: reads,
        beneath,
    }
}

/// **The profiles under a read of a revolve's axis** (its port 1), which
/// the axis is read off ([`super::pose`]'s `output`): the one it turns,
/// and the one its line is of where that is another on the same frame.
/// None for any other read.
fn axis_profiles<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    read: &SeenRead<'_, T>,
) -> impl Iterator<Item = RecipeNodeId> {
    let (turned, drawing) = match doc.node(read.at) {
        Some(node @ Node::Revolve { profile, .. }) if read.port == 1 => (
            crate::eval::read_at(doc, crate::OperandSlot::Profile, *profile).ok(),
            doc.axis_line(node)
                .and_then(|(_, line)| doc.profile_of_step(line.piece()?.step)),
        ),
        _ => (None, None),
    };
    turned
        .into_iter()
        .chain(drawing.filter(|&at| Some(at) != turned))
}

/// [`seen_reads`] of a read at a seat that takes no family whole,
/// through the definitions it reads: a pose definition's reads each as
/// [`super::pose::eval_posed`] and [`super::trace::drawn`] read them
/// ([`super::project_selection`]).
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

/// **`stands` read whole**: in a member's view, the family the member
/// stands for ([`NodeValue::family`]); the entry itself otherwise.
fn whole<T: topo::AtRestPolicy + Decide>(stands: Stand<'_, T>) -> Stand<'_, T> {
    match stands {
        Stand::Value(v) => v
            .family
            .as_ref()
            .map_or(stands, |family| Stand::Family(&family.0)),
        Stand::Family(_) => stands,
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

    /// **What the read at `seat` sees**, of every operation it reaches:
    /// each by the one sight the list holds of it.
    pub(crate) fn view(&self, seat: crate::OperandSlot) -> View<'_, T> {
        let mut entries: BTreeMap<RecipeNodeId, Held<'_, T>> = BTreeMap::new();
        // One seat is one read, which sees each operation once (two
        // ports of one operation are seen alike).
        for read in self.list.iter().filter(|read| read.seat == seat) {
            entries
                .entry(read.at)
                .or_insert_with(|| Held::of(&read.sight));
        }
        for (_, at, stands) in self.beneath.iter().filter(|(at, ..)| *at == seat) {
            entries
                .entry(*at)
                .or_insert_with(|| Held::of(&Sight::Stands(*stands)));
        }
        View { entries }
    }
}

/// **Where a reader of several seats finds each one's view**: a node's
/// reads, a view per seat; or a finished evaluation's results, one view
/// for every seat, built once by its reader and borrowed.
pub(crate) enum Seats<'a, T: topo::AtRestPolicy + Decide> {
    /// A node's reads.
    Reads(&'a Reads<'a, T>),
    /// A finished evaluation, whole ([`View::of_evaluation`]).
    Whole(&'a View<'a, T>),
}

impl<'a, T: topo::AtRestPolicy + Decide> Seats<'a, T> {
    /// **The view the read at `seat` reads through.**
    pub(crate) fn view(&self, seat: crate::OperandSlot) -> Cow<'a, View<'a, T>> {
        match self {
            Self::Reads(reads) => Cow::Owned(reads.view(seat)),
            Self::Whole(view) => Cow::Borrowed(view),
        }
    }
}

/// **How a value read in place of its operation's stands**
/// ([`Replacement`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Projected {
    /// A member read out of its family: that member, never the family
    /// read whole. Which one it is, as its names say it; `None` where it
    /// answers its own table, which does not say.
    Member(Option<names::MemberAt>),
    /// A split's half or a copy's piece, standing where its operation
    /// stood.
    Part,
}

/// **A value a projection reads in place of its operation's**
/// ([`View::with_replaced`]).
pub(crate) struct Replacement<T: topo::AtRestPolicy + Decide> {
    /// The operation.
    pub(crate) at: RecipeNodeId,
    /// The value read in its place.
    pub(crate) value: NodeValue<T>,
    /// What the value is of it.
    pub(crate) projected: Projected,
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
    /// Which member of its family it is, where a read picked one
    /// ([`Projected::Member`]).
    picked: Option<names::MemberAt>,
}

impl<'r, T: topo::AtRestPolicy + Decide> Held<'r, T> {
    /// **What a view holds of an operation the read sees as `sight`**:
    /// no member is found again; the sight's is held.
    fn of(sight: &Sight<'r, T>) -> Self {
        let bound = match sight.stands() {
            Stand::Value(v) if v.family.is_some() => Some(v),
            Stand::Value(_) | Stand::Family(_) => None,
        };
        let (value, whole, members) = match sight {
            Sight::Stands(Stand::Value(v)) => (Some(Cow::Borrowed(*v)), None, None),
            Sight::Stands(Stand::Family(family)) | Sight::Whole(Stand::Family(family)) => {
                (None, Some((*family, true)), Some((*family, None)))
            }
            Sight::Whole(Stand::Value(v)) => match whole(Stand::Value(v)) {
                Stand::Family(family) => (
                    Some(Cow::Borrowed(*v)),
                    Some((family, false)),
                    Some((family, None)),
                ),
                Stand::Value(_) => (Some(Cow::Borrowed(*v)), None, None),
            },
            Sight::Member {
                family,
                values,
                member,
                ..
            } => (
                Some(Cow::Borrowed(*member)),
                None,
                Some((*family, Some(values.clone()))),
            ),
        };
        Self {
            value,
            whole,
            members,
            bound,
            picked: None,
        }
    }
}

/// **What an op reads of its operands**: each operation a read reaches,
/// as the read sees it ([`Reads::view`]), and only those. An op holds
/// no other door to an operation's value, so it reads none its keys do
/// not hash. A probe of a finished evaluation reads it whole
/// ([`View::of_evaluation`]).
///
/// Its doors: an operation as one value or a family ([`Self::get`]); a
/// read of it whole ([`Self::family`]), which a splice and a yield take;
/// whether it stands as a family ([`Self::stands_as_family`]), which a
/// carried pose asks; the member a member's evaluation stands at
/// ([`Self::bound`]), whose own names its own read answers; and a
/// member read's member, as it stands ([`Self::member`]) or projected
/// ([`Self::projected_member`]).
pub(crate) struct View<'r, T: topo::AtRestPolicy + Decide> {
    entries: BTreeMap<RecipeNodeId, Held<'r, T>>,
}

impl<T: topo::AtRestPolicy + Decide> Clone for View<'_, T> {
    fn clone(&self) -> Self {
        Self {
            entries: self.entries.clone(),
        }
    }
}

impl<'r, T: topo::AtRestPolicy + Decide> View<'r, T> {
    /// **The op's own value, alone**: what a placement's own side reads
    /// (its copy before placement, a datum's frame before placement),
    /// which is no upstream read.
    pub(crate) fn own(id: RecipeNodeId, value: NodeValue<T>) -> Self {
        Self {
            entries: BTreeMap::from([(
                id,
                Held {
                    value: Some(Cow::Owned(value)),
                    whole: None,
                    members: None,
                    bound: None,
                    picked: None,
                },
            )]),
        }
    }

    /// **A finished evaluation's results, whole**: what a probe or a
    /// report reads after the run, which keys nothing. An operation
    /// that failed, or that the evaluation does not hold, has no value
    /// ([`crate::eval::Evaluation::stand`]).
    pub(crate) fn of_evaluation(ev: &'r crate::eval::Evaluation<T>) -> Self {
        let entries = ev
            .nodes
            .keys()
            .filter_map(|&at| {
                let stands = ev.stand(at).ok()?;
                Some((at, Held::of(&Sight::Stands(stands))))
            })
            .collect();
        Self { entries }
    }

    /// The operation `at` as the view holds it; `None` for one no read
    /// reaches, which every reader refuses as a missing input.
    fn held(&self, at: RecipeNodeId) -> Option<&Held<'r, T>> {
        self.entries.get(&at)
    }

    /// **The operation `at`, as the read sees it**: `None` for one the
    /// view does not hold, which a reader refuses as a missing input.
    pub(crate) fn get(&self, at: RecipeNodeId) -> Option<Stand<'_, T>> {
        let held = self.held(at)?;
        Some(match (&held.value, held.whole) {
            (Some(value), _) => Stand::Value(value),
            (None, Some((family, _))) => Stand::Family(family),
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

    /// **Which member of its family `at` is here**, where the read picked one
    /// by its index ([`Projected::Member`]).
    pub(crate) fn picked(&self, at: RecipeNodeId) -> Option<&names::MemberAt> {
        self.held(at)?.picked.as_ref()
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
    /// The refusal of a read of no family as one; another member than
    /// the one the read picks is no value the view holds, a missing
    /// input.
    fn holder(&self, at: RecipeNodeId, values: &[i64]) -> Result<&FamilyResult<T>, NodeErrorKind> {
        match self.held(at).and_then(|held| held.members.as_ref()) {
            Some((family, None)) => Ok(family),
            Some((family, Some(picked))) if picked == values => Ok(family),
            Some((_, Some(_))) => Err(NodeErrorKind::MissingInput { input: at }),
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
    ) -> Result<Replacement<T>, NodeErrorKind> {
        let family = self.holder(at, values)?;
        let (at, place, value) = member_projected(family, port, values)?;
        let (values, _) = &family.members.members[place as usize];
        Ok(Replacement {
            at,
            value,
            projected: Projected::Member(Some(family.members.member_at(values))),
        })
    }

    /// **This view, each of `replaced` read in place of its operation's
    /// value**, or `None` when `replaced` is empty. A projected member
    /// is that member, never its family read whole; a half or a piece
    /// stands where its operation stood.
    pub(crate) fn with_replaced(&self, replaced: Vec<Replacement<T>>) -> Option<Self> {
        if replaced.is_empty() {
            return None;
        }
        let mut view = self.clone();
        for Replacement {
            at,
            value,
            projected,
        } in replaced
        {
            let Some(held) = self.held(at) else {
                unreachable!("a projection replaces an operation its view holds")
            };
            let held = Held {
                value: Some(Cow::Owned(value)),
                whole: match projected {
                    Projected::Member(_) => None,
                    Projected::Part => held.whole,
                },
                members: held.members.clone(),
                bound: held.bound,
                picked: match projected {
                    Projected::Member(at) => at,
                    Projected::Part => None,
                },
            };
            view.entries.insert(at, held);
        }
        Some(view)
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
        return Ok((
            node,
            index,
            NodeValue {
                family: None,
                ..OpOut::empty_in(member, place.carry)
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeMap;
    use std::sync::Arc;

    use geom_core::Tol;

    use super::{Projected, Replacement, View};
    use crate::RecipeNodeId;
    use crate::eval::{Evaluation, NodeError, NodeErrorKind, NodeResult, NodeValue, Stand};

    fn value() -> NodeValue<f64> {
        NodeValue::hand_built(
            crate::names::NameTable::new(),
            crate::names::FragmentGroups::default(),
            Vec::new(),
        )
    }

    /// **A projected read reads every entry it does not replace where it
    /// stands**: over an evaluation of many values, a failed entry and a
    /// poisoned one, the read's view holds the one replaced value as its
    /// own, every other value reads as the evaluation's own (the very
    /// one, not a copy of it), and the failed and poisoned entries hold
    /// no value. Red if a projected read copies the values it reads
    /// beside the one it replaces.
    #[test]
    fn a_projected_read_reads_every_entry_it_does_not_replace_where_it_stands() {
        let at = |n: u64| RecipeNodeId::new(1, n);
        let values: Vec<RecipeNodeId> = (0..64).map(at).collect();
        let (failed, poisoned, replaced) = (at(64), at(65), values[7]);
        let held: BTreeMap<RecipeNodeId, NodeValue<f64>> =
            values.iter().map(|&id| (id, value())).collect();
        let mut nodes = crate::eval::results::Settled::new();
        nodes.insert(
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
        nodes.insert(poisoned, Arc::new(NodeResult::Poisoned { through: failed }));
        let order = held.keys().chain(nodes.keys()).copied().collect();
        let mut ev = Evaluation::hand_built(
            crate::DocumentId::derive("a projected read"),
            order,
            held,
            Tol::witness(),
        );
        ev.nodes.append(&mut nodes);
        let whole = View::of_evaluation(&ev);
        let read = whole
            .with_replaced(vec![Replacement {
                at: replaced,
                value: value(),
                projected: Projected::Part,
            }])
            .expect("a read that replaces an entry projects");
        for id in &values {
            let (Some(Stand::Value(entry)), Some(NodeResult::Ok(own))) =
                (read.get(*id), ev.nodes.get(id).map(|own| &**own))
            else {
                panic!("the read reads {id:?} as a value");
            };
            assert_eq!(
                std::ptr::eq(entry, own),
                *id != replaced,
                "{id:?} reads as the evaluation's own value unless the read replaces it"
            );
        }
        for id in [failed, poisoned] {
            assert!(read.get(id).is_none(), "{id:?} holds no value");
        }
        assert!(
            whole.with_replaced(Vec::new()).is_none(),
            "a read that replaces nothing projects nothing"
        );
    }
}
