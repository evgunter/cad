//! **How a refactor carries the reads of a copy it takes away**: the one
//! home of what [`super::inline`] and [`super::flatten`] do to the
//! document's other readers.
//!
//! A read reaches the copy whole, through sources, through a pick of it or
//! a pick of such a pick, in a selection or a pose over any of these, or
//! by a step of a pick whose path crosses it (a `⊔` that lists it, a copy
//! of it). [`MovedReads`] finds every variable that does, and
//! [`MovedReads::carry`] writes each again over what takes the copy's
//! place, whoever reads it: a node's seat, the product slot, another
//! definition, or nothing but its own name.
//!
//! **A step of a pick's path is spelled in the ids of the document whose
//! list it is a member of**: this document's, until the path enters an
//! instance, then that part's, then a nested part's in turn. [`Stand`] is
//! the walk that says which.

use super::{
    BTreeMap, BTreeSet, DocEdit, EditError, Formula, Node, ProfileDoc, ProfileProgram, ReadMap,
    RecipeNodeId, Recording, VarDecl, VarId, pose_def, read_at, rewritten_pose_with, seat_write,
};
use crate::{BodyRead, Operand, OperandSlot};

/// **Where a path into a body stands**: whose ids its next step is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Stand {
    /// At a body of the document walked, which its next step lists.
    Own(VarId),
    /// In the part of `instance`, after the steps `inner` of it.
    Within {
        /// The instance entered.
        instance: RecipeNodeId,
        /// The steps taken in its part, from the part's product.
        inner: Vec<VarId>,
    },
}

impl Stand {
    /// Where a read of `var` stands, through its sources, its picks and
    /// the placements it copies.
    pub(super) fn of(doc: &ProfileDoc, mut var: VarId) -> Self {
        loop {
            if let Some(pick) = doc.pick(var) {
                return pick
                    .of
                    .iter()
                    .fold(Self::of(doc, pick.placement), |at, &step| {
                        at.step(doc, step)
                    });
            }
            let read = doc.through_sources(var).read;
            if read != var {
                var = read;
                continue;
            }
            match doc.operation_of(var).map(|at| (at, doc.node(at))) {
                Some((_, Some(Node::Place { source, .. }))) => var = source.read,
                Some((instance, Some(Node::InstantiatePart { .. }))) => {
                    return Self::Within {
                        instance,
                        inner: Vec::new(),
                    };
                }
                _ => return Self::Own(var),
            }
        }
    }

    /// Where the path stands after `step`.
    pub(super) fn step(self, doc: &ProfileDoc, step: VarId) -> Self {
        match self {
            Self::Own(_) => Self::of(doc, step),
            Self::Within {
                instance,
                mut inner,
            } => {
                inner.push(step);
                Self::Within { instance, inner }
            }
        }
    }

    /// **The path `of` from `self` with each step as `to` says**, asked
    /// with where the path stands before it.
    pub(super) fn path(
        mut self,
        doc: &ProfileDoc,
        of: &[VarId],
        mut to: impl FnMut(&Self, VarId) -> VarId,
    ) -> Vec<VarId> {
        of.iter()
            .map(|&step| {
                let now = to(&self, step);
                self = core::mem::replace(&mut self, Self::Own(step)).step(doc, step);
                now
            })
            .collect()
    }
}

/// What a step in an instance's part is read as, by the instance and the
/// steps taken in its part before it: `None` where the refactor leaves
/// that part's ids as they are.
pub(super) type PartStep<'a> = &'a dyn Fn(RecipeNodeId, &[VarId], VarId) -> Option<VarId>;

/// The selection `var` written over what its body is read as now, for the
/// reader it is written at.
pub(super) type Reselect<'a, E> =
    &'a dyn Fn(&MovedReads<'_>, VarId, RecipeNodeId) -> Result<Operand, E>;

/// A node, and its seats that read what moves.
type Reader = (RecipeNodeId, Vec<(OperandSlot, VarId)>);

/// **The reads a refactor moves**, and what each is now.
pub(super) struct MovedReads<'a> {
    doc: &'a ProfileDoc,
    /// The copy that goes, and the node defining it.
    copy: VarId,
    gone: RecipeNodeId,
    /// What a read of the copy reads now, in this document's ids where it
    /// was there before.
    onto: VarId,
    /// Whether what takes the copy's place is no copy, so a pick of the
    /// copy is a read of the member its path starts at.
    member_wise: bool,
    part_step: PartStep<'a>,
    /// Every variable whose read reaches the copy.
    moved: BTreeSet<VarId>,
    /// What each variable written again is now.
    now: ReadMap,
    /// Each source written again that reads a named source, with that
    /// source ([`Self::name_again`]).
    over: Vec<(VarId, VarId)>,
}

impl<'a> MovedReads<'a> {
    /// The reads of `copy`, the output of `gone`, moved onto `onto`:
    /// another copy, or with `member_wise` the list the copy was made of.
    pub(super) fn new(
        doc: &'a ProfileDoc,
        (gone, copy): (RecipeNodeId, VarId),
        onto: VarId,
        member_wise: bool,
        part_step: PartStep<'a>,
    ) -> Self {
        let mut out = Self {
            doc,
            copy,
            gone,
            onto,
            member_wise,
            part_step,
            moved: BTreeSet::from([copy]),
            now: ReadMap::from([(copy, onto)]),
            over: Vec::new(),
        };
        // A step is a member some list reads, whatever order the variables
        // were made in, so the walk runs until it finds no more.
        let order = doc.definition_order();
        loop {
            let found: Vec<VarId> = order
                .iter()
                .copied()
                .filter(|&var| !out.moved.contains(&var) && out.reaches(var))
                .collect();
            if found.is_empty() {
                return out;
            }
            out.moved.extend(found);
        }
    }

    /// Whether `var`'s definition reads what is known to move.
    fn reaches(&self, var: VarId) -> bool {
        let doc = self.doc;
        if let Some(body) = doc.source(var) {
            return self.moved.contains(&body.read);
        }
        if let Some(select) = doc.selection(var) {
            return self.moved.contains(&select.body.read);
        }
        if let Some(pose) = pose_def(doc, var) {
            return (pose.reads().iter()).any(|&(_, read, _, _)| self.moved.contains(read));
        }
        doc.pick(var).is_some_and(|pick| {
            let mut crosses = self.moved.contains(&pick.placement);
            Stand::of(doc, pick.placement).path(doc, &pick.of, |at, step| {
                crosses |= match at {
                    Stand::Own(_) => self.moved.contains(&step),
                    Stand::Within { instance, inner } => {
                        (self.part_step)(*instance, inner, step).is_some()
                    }
                };
                step
            });
            crosses
        })
    }

    /// Whether a read of `var` reaches the copy.
    pub(super) fn moves(&self, var: VarId) -> bool {
        self.moved.contains(&var)
    }

    /// What each variable written again is now, the copy among them.
    pub(super) fn now(&self) -> &ReadMap {
        &self.now
    }

    /// Whether `var` reads a copy, which a pick may be of.
    fn is_copy(&self, var: VarId) -> bool {
        self.doc
            .operation_of(var)
            .and_then(|at| self.doc.node(at))
            .is_some_and(Node::makes_a_copy)
    }

    /// Whether `body`, a copy or a pick, is read now as a list and no copy.
    fn is_list(&self, body: VarId) -> bool {
        if body == self.copy {
            return self.member_wise;
        }
        if let Some(source) = self.doc.source(body) {
            return self.is_list(source.read);
        }
        self.doc.pick(body).is_some_and(|pick| {
            self.member_landed(pick.placement, &pick.of)
                .is_some_and(|at| at + 1 == pick.of.len() && !self.is_copy(pick.of[at]))
        })
    }

    /// The step of `of` a pick of `placement` is read from now, where the
    /// placement is read as a list: its members are walked down to the
    /// first that is a copy, or the last.
    fn member_landed(&self, placement: VarId, of: &[VarId]) -> Option<usize> {
        self.is_list(placement).then(|| {
            of.iter()
                .position(|&step| self.is_copy(step))
                .unwrap_or(of.len().saturating_sub(1))
        })
    }

    /// **The member the pick `body` is read from now**, where it is no
    /// longer a pick of the copy: its names are spelled as that member's
    /// own table spells them.
    pub(super) fn member_read(&self, body: VarId) -> Option<VarId> {
        if let Some(source) = self.doc.source(body) {
            return self.member_read(source.read);
        }
        let pick = self.doc.pick(body)?;
        let at = self.member_landed(pick.placement, &pick.of);
        at.map_or_else(
            || self.member_read(pick.placement),
            |at| pick.of.get(at).copied(),
        )
    }

    /// **The body `var` as a reader reads it now**, written so that no
    /// anonymous definition gains a second reader: one written again by
    /// id, a named or an output one that stays by id, and every other
    /// spelled out. A named one that moves is written already
    /// ([`Self::carry`]).
    pub(super) fn body(&self, var: VarId) -> Operand {
        if var == self.copy {
            return self.body(self.onto);
        }
        if let Some(&now) = self.now.get(&var) {
            return Operand::Var(now);
        }
        if self.doc.var_name(var).is_some() && !self.moves(var) {
            return Operand::Var(var);
        }
        self.definition(var)
    }

    /// `var`'s definition over what it reads now.
    fn definition(&self, var: VarId) -> Operand {
        if let Some(source) = self.doc.source(var) {
            return Operand::source(self.doc.written_body(source, self.body(source.read)));
        }
        let Some(pick) = self.doc.pick(var) else {
            return Operand::Var(var);
        };
        let of = Stand::of(self.doc, pick.placement).path(self.doc, &pick.of, |at, step| {
            let moved = match at {
                Stand::Own(_) => self.now.get(&step).copied(),
                Stand::Within { instance, inner } => (self.part_step)(*instance, inner, step),
            };
            moved.unwrap_or(step)
        });
        match self.member_landed(pick.placement, &pick.of) {
            None => Operand::pick(self.body(pick.placement), of),
            Some(at) => match (pick.of.get(at), of.get(at + 1..)) {
                (Some(&member), Some(rest)) if !rest.is_empty() => {
                    Operand::pick(self.body(member), rest.to_vec())
                }
                (Some(&member), _) => self.body(member),
                (None, _) => self.body(pick.placement),
            },
        }
    }

    /// `var` as `reader` reads it now.
    fn read<E>(
        &self,
        var: VarId,
        reader: RecipeNodeId,
        reselect: Reselect<'_, E>,
    ) -> Result<Operand, E> {
        let doc = self.doc;
        let mut leaf = |leaf: VarId| -> Result<Option<Operand>, E> {
            if let Some(&now) = self.now.get(&leaf).filter(|_| leaf != self.copy) {
                return Ok(Some(Operand::Var(now)));
            }
            if !self.moves(leaf) && doc.var_name(leaf).is_some() {
                return Ok(Some(Operand::Var(leaf)));
            }
            if pose_def(doc, leaf).is_some() {
                return Ok(None);
            }
            if let Some(select) = doc.selection(leaf) {
                return if self.moves(leaf) {
                    reselect(self, leaf, reader).map(Some)
                } else {
                    Ok(Some(Operand::select(
                        doc.written_body(&select.body, self.body(select.body.read)),
                        select.names.clone(),
                    )))
                };
            }
            Ok(Some(self.body(leaf)))
        };
        rewritten_pose_with(doc, var, &mut leaf, &mut Ok::<Formula, E>, true)
    }

    /// The named bodies that move under `var`, each after those it reads.
    fn named_under(&self, var: VarId, out: &mut Vec<VarId>) {
        if !self.moves(var) || self.now.contains_key(&var) || out.contains(&var) {
            return;
        }
        for read in self.doc.definition_reads(var) {
            self.named_under(read, out);
        }
        let body = self.doc.source(var).is_some() || self.doc.pick(var).is_some();
        if body && self.doc.var_name(var).is_some() {
            out.push(var);
        }
    }

    /// **The name of `old` moves onto `new`**, and `new` stands for it.
    fn stands_for<E>(
        &mut self,
        old: VarId,
        new: VarId,
        step: &mut dyn FnMut(DocEdit<ProfileProgram>) -> Result<(), E>,
    ) -> Result<(), E> {
        self.now.insert(old, new);
        // The copy's own name goes with its node, which the refactor
        // deletes last.
        if old != self.copy
            && let Some(name) = self.doc.var_name(old).filter(|_| self.moves(old))
        {
            step(DocEdit::DeleteVar { var: old.into() })?;
            step(DocEdit::RenameVar {
                var: new.into(),
                name: Some(name.clone()),
            })?;
        }
        Ok(())
    }

    /// What `new`, just written for `old`, was minted with stands for what
    /// `old` was: a pose's reads and each body read under them.
    pub(super) fn pair<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        old: VarId,
        new: VarId,
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        let mut pairs = vec![(old, new)];
        while let Some((old, new)) = pairs.pop() {
            if old == new || (old != self.copy && self.now.contains_key(&old)) {
                continue;
            }
            let held = current.doc();
            if let (Some(was), Some(is)) = (pose_def(self.doc, old), pose_def(held, new)) {
                let is = is.reads();
                pairs.extend(was.reads().into_iter().filter_map(|(at, &r, _, _)| {
                    let &(_, &t, _, _) = is.iter().find(|&&(there, ..)| there == at)?;
                    Some((r, t))
                }));
            } else if let (Some(was), Some(is)) = (self.doc.selection(old), held.selection(new)) {
                pairs.push((was.body.read, is.body.read));
            } else if let (Some(was), Some(is)) = (self.doc.source(old), held.source(new)) {
                pairs.push((was.read, is.read));
            } else if let (Some(was), Some(is)) = (self.doc.pick(old), held.pick(new))
                && was.of.len() == is.of.len()
            {
                pairs.push((was.placement, is.placement));
            }
            self.stands_for(old, new, &mut |edit| {
                current.apply(edit).map(|_| ()).map_err(refused)
            })?;
        }
        Ok(())
    }

    /// **The named source or pick `var` written again**, whatever reads it:
    /// a definition is minted where a seat reads it, so a placement made
    /// for it and deleted again reads it first. One that is no pick any
    /// more is a source of the body it reads.
    fn name_again<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        var: VarId,
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        let mut definition = self.definition(var);
        let picks = matches!(definition, Operand::Pick { .. });
        // A seat reading a plain read of a source reads that source, so
        // this one is made over what that source reads, and is defined
        // over the source once the document is whole.
        let mut over = None;
        if let Operand::Source(body) = &definition
            && !body.is_indexed()
            && let Operand::Var(read) = body.read
            && current.doc().source(read).is_some()
        {
            over = Some(read);
            definition = written_again(current.doc(), read);
        }
        // A placement copies one body, so one of a family reads a member.
        let family = if self.reads_whole(var) {
            current.doc().member_rank(self.onto)
        } else {
            self.doc.member_rank(var)
        };
        let (scratch, mut now) = source_seat(current, definition, family.unwrap_or(0), refused)?;
        if picks && let Some(source) = current.doc().source(now) {
            now = source.read;
        }
        self.over.extend(over.map(|read| (now, read)));
        let mut step = |edit| current.apply(edit).map(|_| ()).map_err(refused);
        self.stands_for(var, now, &mut step)?;
        step(DocEdit::DeleteNode { id: scratch })
    }

    /// Whether `var` reads the copy whole, through sources.
    pub(super) fn reads_whole(&self, var: VarId) -> bool {
        self.doc.through_sources(var) == BodyRead::plain(self.copy)
    }

    /// **Every reader of what moves, written again**: each node's seats,
    /// a node after those it reads, so that what a pick reaches through is
    /// written before the pick; the product slot; and each named source or
    /// pick no seat reads. A named definition is written once and keeps its
    /// name on the new variable.
    ///
    /// # Errors
    ///
    /// What `reselect` refuses, or an edit through `refused`.
    pub(super) fn carry<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        reselect: Reselect<'_, E>,
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        let doc = self.doc;
        let mut readers: BTreeMap<(usize, usize), Reader> = BTreeMap::new();
        for (at, id) in doc.ids().into_iter().enumerate() {
            let seats: Vec<_> = doc
                .node(id)
                .filter(|_| id != self.gone)
                .map(|node| node.operand_rows())
                .unwrap_or_default()
                .into_iter()
                .filter(|&(_, var)| self.moves(var))
                .collect();
            if !seats.is_empty() {
                // What a node reads has fewer ancestors than it has.
                let depth = crate::doc::strict_ancestors(doc, id).len();
                readers.insert((depth, at), (id, seats));
            }
        }
        for (node, seats) in readers.into_values() {
            for (slot, var) in seats {
                self.name_under(current, var, refused)?;
                let read = self.read(var, node, reselect)?;
                let write = seat_write(current.doc(), node, slot, crate::SlotValue::Read(read));
                current.apply(write).map_err(refused)?;
                let now = read_at(current.doc(), node, slot);
                self.pair(current, var, now, refused)?;
            }
        }
        if let Some(product) = doc.product().filter(|&read| self.moves(read)) {
            self.name_under(current, product, refused)?;
            current
                .apply(DocEdit::SetProduct {
                    product: Some(self.body(product)),
                })
                .map_err(refused)?;
        }
        for var in doc.definition_order() {
            if doc.var_name(var).is_some() {
                self.name_under(current, var, refused)?;
            }
        }
        for (var, read) in core::mem::take(&mut self.over) {
            let def = VarDecl::Source(BodyRead::plain(Operand::Var(read)));
            current
                .apply(DocEdit::DefineVar {
                    var: var.into(),
                    def,
                    fresh: Vec::new(),
                })
                .map_err(refused)?;
        }
        Ok(())
    }

    /// The named selections and poses that move under `var`, itself one of
    /// them where it is.
    pub(super) fn named_selections(&self, var: VarId) -> BTreeSet<VarId> {
        let doc = self.doc;
        let mut out: BTreeSet<VarId> = (doc.definition_reads(var).into_iter())
            .filter(|&read| self.moves(read))
            .flat_map(|read| self.named_selections(read))
            .collect();
        let selects = doc.selection(var).is_some() || pose_def(doc, var).is_some();
        if selects && self.moves(var) && doc.var_name(var).is_some() {
            out.insert(var);
        }
        out
    }

    /// **The named selections and poses that move and no seat reads**, the
    /// node that goes aside: only a seat mints one, so none can be written
    /// again.
    pub(super) fn unread(&self) -> BTreeSet<VarId> {
        let doc = self.doc;
        let mut read: BTreeSet<VarId> = BTreeSet::new();
        let mut frontier: Vec<VarId> = doc
            .ids()
            .into_iter()
            .filter(|&id| id != self.gone)
            .filter_map(|id| doc.node(id))
            .flat_map(Node::operand_rows)
            .map(|(_, var)| var)
            .collect();
        while let Some(var) = frontier.pop() {
            if read.insert(var) {
                frontier.extend(doc.definition_reads(var));
            }
        }
        (self.moved.iter())
            .flat_map(|&var| self.named_selections(var))
            .filter(|var| !read.contains(var))
            .collect()
    }

    /// Writes again each named body that moves under `var`.
    fn name_under<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        var: VarId,
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        let mut named = Vec::new();
        self.named_under(var, &mut named);
        for var in named {
            self.name_again(current, var, refused)?;
        }
        Ok(())
    }
}

/// **The source or pick `var` of `doc` spelled out**, down to what it reads
/// by a name or as an output.
pub(super) fn written_again(doc: &ProfileDoc, var: VarId) -> Operand {
    let read = |var: VarId| match doc.var_name(var) {
        Some(_) => Operand::Var(var),
        None => written_again(doc, var),
    };
    if let Some(source) = doc.source(var) {
        return Operand::source(doc.written_body(source, read(source.read)));
    }
    match doc.pick(var) {
        Some(pick) => Operand::pick(read(pick.placement), pick.of.clone()),
        None => Operand::Var(var),
    }
}

/// **A placement made to read `read`**, and the source it reads it by, of
/// one member where `read` is a family of `indices`: only a seat mints a
/// source or a pick, and the caller deletes the placement once the
/// variable it made has a name.
pub(super) fn source_seat<E>(
    current: &mut Recording<'_, ProfileProgram>,
    read: Operand,
    indices: usize,
    refused: &dyn Fn(EditError) -> E,
) -> Result<(RecipeNodeId, VarId), E> {
    let source = match read {
        source @ Operand::Source(_) => source,
        read => Operand::source(BodyRead::plain(read)),
    };
    let world = current
        .doc()
        .output(RecipeNodeId::WORLD, 0)
        .unwrap_or_else(|| unreachable!("every document has its world"));
    let seat = current
        .insert(Node::place(
            BodyRead::indexed(source, vec![Formula::count(0); indices]),
            Operand::Var(world),
            crate::mate::pin::Placed::identity().bundle(),
        ))
        .map_err(refused)?;
    let made = read_at(current.doc(), seat, OperandSlot::Source);
    Ok((seat, made))
}
