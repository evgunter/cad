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
//! instance, then that part's ([`walk_path`]).

use super::{
    BTreeMap, BTreeSet, Dimension, DocEdit, EditError, Formula, Node, ProfileDoc, ProfileProgram,
    ReadMap, RecipeNodeId, Recording, VarDecl, VarId, pose_def, read_at, repointed,
    rewritten_pose_with,
};
use crate::edit::walk_path;
use crate::{BodyRead, KeyCount, Operand, OperandSlot};

/// A path in the part of the instance that goes, from the part's product,
/// as the refactor spells it.
pub(super) type PartPath<'a> = &'a dyn Fn(&[VarId]) -> Vec<VarId>;

/// The selection `var` written over what its body is read as now, for the
/// node it is written at, or for its own name alone.
pub(super) type Reselect<'a, E> =
    &'a dyn Fn(&MovedReads<'_>, VarId, Option<RecipeNodeId>) -> Result<Operand, E>;

/// A node, and its seats that read what moves.
type Reader = (RecipeNodeId, Vec<(OperandSlot, VarId)>);

/// A key as it is written.
type Key = Vec<KeyCount<Formula>>;

/// **How a family's placement says which member each of its copies is of**:
/// what translates a key of the copies into one of what they copy. The
/// placement's own read holds a key whose counts are formulas over the
/// placement's indices, `place(xs[i + 1])`, so a reader's counts of those
/// indices are put in for them.
pub(super) struct CopiedKey {
    /// The placement's indices, outermost first.
    over: Vec<VarId>,
    /// The key that its own read holds.
    key: Key,
    /// How many of the innermost of `over` are each copied one for one: the
    /// count there is the index itself, and the index it is a count of has
    /// as many values as it, as the two are written.
    alike: usize,
}

impl CopiedKey {
    /// Of the copies over the indices `over`, each of the member that the
    /// key of `read` names.
    pub(super) fn new(doc: &ProfileDoc, over: Vec<VarId>, read: &BodyRead<VarId>) -> Self {
        let key = doc.written_body(read, Operand::Var(read.read)).at;
        let pairs: Vec<(VarId, VarId)> = (over.iter().rev().zip(key.iter().rev()))
            .filter_map(|(&index, at)| {
                let one_for_one = at.count == Formula::var(index, Dimension::Count);
                Some((index, at.of.filter(|_| one_for_one)?))
            })
            .collect();
        // How many values an index has, an outer index as the one it stands
        // for.
        let values = |index: VarId| {
            let held = doc.var(index)?.def().index()?;
            let stands = |read: crate::expr::VarRead| {
                let &(_, for_) = pairs.iter().find(|(own, _)| *own == read.var)?;
                Some(Formula::var(for_, Dimension::Count))
            };
            doc.written(&held.count)
                .substitute_vars(&mut { stands })
                .ok()
        };
        let alike = (over.iter().rev().zip(key.iter().rev()))
            .take_while(|&(index, at)| {
                let stands = pairs.iter().find(|(own, _)| own == index);
                stands.is_some_and(|&(own, for_)| {
                    at.of == Some(for_) && (own == for_ || values(own) == values(for_))
                })
            })
            .count();
        Self { over, key, alike }
    }

    /// **`key`, of the copies, as a key of what they copy**: of the member
    /// that the copy is of, of the row that a row of copies is of, and of
    /// all where it is empty. `None` where it names no copy by its own
    /// indices, or where a row of copies is of members that are no row.
    pub(super) fn of_source(&self, key: &[KeyCount<Formula>]) -> Option<Key> {
        if !crate::is_key_of(key.iter().map(KeyCount::index), &self.over, true) {
            return None;
        }
        let (given, rest) = self.over.split_at(key.len());
        let named = self.key.len().checked_sub(rest.len())?;
        if rest.len() > self.alike {
            return None;
        }
        (self.key[..named].iter())
            .map(|at| {
                let mut reads_a_row = false;
                let count = at.count.substitute_vars(&mut |read| {
                    reads_a_row |= rest.contains(&read.var);
                    let place = given.iter().position(|&index| index == read.var)?;
                    Some(key[place].count.clone())
                });
                let count = count.ok().filter(|_| !reads_a_row)?;
                Some(KeyCount { of: at.of, count })
            })
            .collect()
    }
}

/// **The reads a refactor moves**, and what each is now.
///
/// What a definition is now and what a node reads now are two things. A
/// reader of the copy of a list can read the list, or one member of it, and
/// two readers of the copy of an unnamed pick each have a pick of their
/// own. So a step of a path and the key of a name, which say what one list
/// reads, are asked of that list ([`Self::member`]), and never of what the
/// variable is written as elsewhere.
pub(super) struct MovedReads<'a> {
    doc: &'a ProfileDoc,
    /// The copy that goes, and the node defining it.
    copy: VarId,
    gone: RecipeNodeId,
    /// What a read of the copy reads now, in this document's ids where it
    /// was there before.
    onto: BodyRead<VarId>,
    /// Whether what takes the copy's place is no copy, so a pick of the
    /// copy is a read of the member its path starts at.
    member_wise: bool,
    /// How a key of the copy says a member of what takes its place, where
    /// the copy is a family.
    keys: Option<CopiedKey>,
    part_path: PartPath<'a>,
    /// Every variable whose read reaches the copy.
    moved: BTreeSet<VarId>,
    /// What each definition written again is now. The copy is no
    /// definition, and is here only under a name of its own
    /// ([`Self::name_the_copy`]).
    now: ReadMap,
    /// What each node reads now where it read a variable that moves.
    seated: BTreeMap<(RecipeNodeId, VarId), VarId>,
    /// The sources to define over a named source ([`link`]).
    over: Vec<(VarId, VarId)>,
}

impl<'a> MovedReads<'a> {
    /// The reads of `copy`, the output of `gone`, moved onto `onto`:
    /// another copy, or with `member_wise` the list the copy was made of.
    pub(super) fn new(
        doc: &'a ProfileDoc,
        (gone, copy): (RecipeNodeId, VarId),
        onto: BodyRead<VarId>,
        member_wise: bool,
        part_path: PartPath<'a>,
    ) -> Self {
        let mut out = Self {
            doc,
            copy,
            gone,
            onto,
            member_wise,
            keys: None,
            part_path,
            moved: BTreeSet::from([copy]),
            now: ReadMap::new(),
            seated: BTreeMap::new(),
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

    /// The same, a key of the copy translated by `keys`.
    pub(super) fn keyed(self, keys: Option<CopiedKey>) -> Self {
        Self { keys, ..self }
    }

    /// **The key `key` of `read` as what `read` reads now takes it**: of the
    /// copy whole, translated ([`CopiedKey::of_source`]), and of anything
    /// else as it is.
    fn key(&self, read: VarId, key: Key) -> Key {
        match &self.keys {
            Some(keys) if self.reads_whole(read) => keys
                .of_source(&key)
                .unwrap_or_else(|| unreachable!("a flatten asks every key first (`Self::untold`)")),
            _ => key,
        }
    }

    /// `body` as it was written, over what it reads now. A plain read of the
    /// copies is a plain read of what they copy, whose readers each have a
    /// key that says more ([`Self::untold`]).
    pub(super) fn written(&self, body: &BodyRead<VarId>) -> BodyRead<Formula> {
        let key = match body.is_indexed() {
            true => {
                let written = self.doc.written_body(body, Operand::Var(body.read));
                self.key(body.read, written.at)
            }
            false => Vec::new(),
        };
        BodyRead::keyed(self.body(body.read), key)
    }

    /// **The first reader of the copies whose key says no member of what
    /// they copy** ([`CopiedKey::of_source`]), which no edit re-points: a
    /// node, `None` for the product, or a named definition that no node
    /// reads. A source in between is no reader of its own, unless a name
    /// says it.
    pub(super) fn untold(&self) -> Option<Result<Option<RecipeNodeId>, VarId>> {
        let doc = self.doc;
        let keys = self.keys.as_ref()?;
        let told = |body: &BodyRead<VarId>, row: bool| {
            let key = doc.written_body(body, Operand::Var(body.read)).at;
            let said = (!self.reads_whole(body.read)).then(Vec::new);
            let said = said.or_else(|| keys.of_source(&key));
            // A row is read in a list alone.
            said.is_some_and(|said| row || !key.is_empty() || said.is_empty())
        };
        let definition = |var: VarId| match (doc.selection(var), doc.source(var)) {
            (Some(select), _) => told(&select.body, false),
            (None, Some(body)) => {
                body.is_indexed() && told(body, false)
                    || !body.is_indexed() && (doc.var_name(var).is_none() || told(body, false))
            }
            (None, None) => true,
        };
        let own = |node: &Node<ProfileProgram>| {
            (node.body_reads().into_iter()).all(|(seat, read)| {
                let less = node.family_read(seat);
                let out = less.unwrap_or_default().iter();
                let out = out.map(|key| BodyRead {
                    read: read.read,
                    at: key.clone(),
                });
                told(
                    read,
                    less.is_some() && matches!(seat, OperandSlot::Member(_) | OperandSlot::Cut(_)),
                ) && out.into_iter().all(|key| told(&key, true))
            })
        };
        let bad: BTreeSet<VarId> = (self.moved.iter().copied())
            .filter(|&var| !definition(var))
            .collect();
        let reaches_bad = |node: &Node<ProfileProgram>| {
            let mut front: Vec<VarId> = node.operand_rows().iter().map(|&(_, var)| var).collect();
            let mut seen = BTreeSet::new();
            while let Some(var) = front.pop() {
                if bad.contains(&var) {
                    return true;
                }
                if self.moves(var) && seen.insert(var) {
                    front.extend(doc.definition_reads(var));
                }
            }
            false
        };
        let node = (doc.ids().into_iter())
            .filter(|&id| id != self.gone)
            .find(|&id| {
                doc.node(id)
                    .is_some_and(|node| !own(node) || reaches_bad(node))
            });
        let product = || {
            let read = doc.product().filter(|&read| self.moves(read))?;
            (bad.contains(&read) || !told(&BodyRead::plain(read), false)).then_some(Ok(None))
        };
        (node.map(|node| Ok(Some(node))))
            .or_else(product)
            .or_else(|| bad.first().map(|&var| Err(var)))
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
            self.moved.contains(&pick.placement)
                || walk_path(doc, pick.placement, &pick.of).is_ok_and(|walk| {
                    (walk.part.is_some_and(|(instance, _)| instance == self.gone))
                        || (walk.lists.iter().zip(&pick.of))
                            .any(|(_, step)| self.moved.contains(step))
                })
        })
    }

    /// Whether a read of `var` reaches the copy.
    pub(super) fn moves(&self, var: VarId) -> bool {
        self.moved.contains(&var)
    }

    /// **What the node `at` reads now where it read `var`**: `var` itself
    /// where nothing of it moved.
    pub(super) fn member(&self, at: RecipeNodeId, var: VarId) -> VarId {
        (self.seated.get(&(at, var)).or_else(|| self.now.get(&var)))
            .copied()
            .unwrap_or(var)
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
        if let Some(&now) = self.now.get(&var) {
            return Operand::Var(now);
        }
        if var == self.copy {
            let read = self.body(self.onto.read);
            return match self.onto.is_indexed() {
                true => Operand::source(self.doc.written_body(&self.onto, read)),
                false => read,
            };
        }
        if self.doc.var_name(var).is_some() && !self.moves(var) {
            return Operand::Var(var);
        }
        self.definition(var)
    }

    /// The path of `pick`, each step as the list it is a member of reads it
    /// now. One that names no piece stays as it is: a flatten, which can read
    /// a step as a body, has refused it, and an inline writes it as a pick,
    /// which the door refuses.
    fn path(&self, pick: &crate::var::Pick) -> Vec<VarId> {
        let Ok(walk) = walk_path(self.doc, pick.placement, &pick.of) else {
            return pick.of.clone();
        };
        let (own, rest) = pick.of.split_at(walk.lists.len());
        let mut of: Vec<VarId> = (walk.lists.iter().zip(own))
            .map(|(&list, &step)| self.member(list, step))
            .collect();
        match walk.part {
            Some((instance, inner)) if instance == self.gone => {
                let inner = (self.part_path)(&inner);
                of.extend_from_slice(&inner[inner.len() - rest.len()..]);
            }
            _ => of.extend_from_slice(rest),
        }
        of
    }

    /// `var`'s definition over what it reads now.
    fn definition(&self, var: VarId) -> Operand {
        if let Some(source) = self.doc.source(var) {
            return Operand::source(self.written(source));
        }
        let Some(pick) = self.doc.pick(var) else {
            return Operand::Var(var);
        };
        let of = self.path(pick);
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
        reader: Option<RecipeNodeId>,
        reselect: Reselect<'_, E>,
    ) -> Result<Operand, E> {
        let doc = self.doc;
        let mut leaf = |leaf: VarId| -> Result<Option<Operand>, E> {
            if let Some(&now) = self.now.get(&leaf) {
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
                        self.written(&select.body),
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
    /// `old` was: a pose, and each pose and selection under it. The body
    /// under a selection is the reader's own, and stands for nothing.
    fn pair<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        old: VarId,
        new: VarId,
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        let mut pairs = vec![(old, new)];
        while let Some((old, new)) = pairs.pop() {
            if old == new || old == self.copy || self.now.contains_key(&old) {
                continue;
            }
            if let Some((was, is)) = pose_def(self.doc, old).zip(pose_def(current.doc(), new)) {
                let is = is.reads();
                pairs.extend(was.reads().into_iter().filter_map(|(at, &r, _, _)| {
                    let &(_, &t, _, _) = is.iter().find(|&&(there, ..)| there == at)?;
                    Some((r, t))
                }));
            }
            self.stands_for(old, new, &mut |edit| {
                current.apply(edit).map(|_| ()).map_err(refused)
            })?;
        }
        Ok(())
    }

    /// **The named source or pick `var` written again**, whatever reads it.
    /// One that is no pick any more is a source of the body it reads.
    fn name_again<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        var: VarId,
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        // A placement copies one body, so one of a family reads a member.
        let indices = if !self.reads_whole(var) {
            self.doc.indices_to_one(var)
        } else if self.onto.is_indexed() {
            0
        } else {
            current.doc().indices_to_one(self.onto.read)
        };
        let read = self.definition(var);
        let mut named = |current: &mut Recording<'_, ProfileProgram>, made| {
            self.stands_for(var, made, &mut |edit| {
                current.apply(edit).map(|_| ()).map_err(refused)
            })
        };
        let link = body_by_seat(current, read, indices, refused, &mut named)?;
        self.over.extend(link);
        Ok(())
    }

    /// **The copy's name `name` given to a definition of what takes its
    /// place**, which every reader of the copy then reads: what the name
    /// goes to where that is no operation's output.
    pub(super) fn name_the_copy<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        name: &crate::VarName,
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        let (copy, read) = (self.copy, self.body(self.copy));
        let mut named = |current: &mut Recording<'_, ProfileProgram>, made: VarId| {
            for (var, name) in [(copy, None), (made, Some(name.clone()))] {
                let var = var.into();
                (current.apply(DocEdit::RenameVar { var, name })).map_err(refused)?;
            }
            self.now.insert(copy, made);
            Ok(())
        };
        let link = body_by_seat(current, read, 0, refused, &mut named)?;
        self.over.extend(link);
        Ok(())
    }

    /// Whether `var` reads the copy whole, through sources.
    pub(super) fn reads_whole(&self, var: VarId) -> bool {
        self.doc.through_sources(var) == BodyRead::plain(self.copy)
    }

    /// **Every reader of what moves, written again**: each node's seats,
    /// a node after those it reads, so that what a pick reaches through is
    /// written before the pick; the product slot; and each named definition
    /// no seat reads. A named definition is written once and keeps its
    /// name on the new variable.
    ///
    /// # Errors
    ///
    /// What `reselect` refuses, an edit through `refused`, or a named
    /// selection or pose that no node reads and no seat made for it takes,
    /// through `uncarried`.
    pub(super) fn carry<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        reselect: Reselect<'_, E>,
        refused: &dyn Fn(EditError) -> E,
        uncarried: &dyn Fn(VarId) -> E,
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
                let read = self.read(var, Some(node), reselect)?;
                let write = match self.entry_again(current.doc(), (node, slot), var, &read) {
                    Some(list) => list,
                    None => repointed(current.doc(), node, slot, read),
                };
                current.apply(write).map_err(refused)?;
                let now = read_at(current.doc(), node, slot);
                self.seated.insert((node, var), now);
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
        // A pose is written before the named poses and selections it reads,
        // which are written with it.
        for var in doc.definition_order().into_iter().rev() {
            if doc.var_name(var).is_none() || !self.moves(var) || self.now.contains_key(&var) {
                continue;
            }
            self.name_under(current, var, refused)?;
            if doc.selection(var).is_none() && pose_def(doc, var).is_none() {
                continue;
            }
            let read = self.read(var, None, reselect)?;
            let gone = || uncarried(var);
            observed_by_seat(
                current,
                (doc, var),
                read,
                refused,
                &gone,
                &mut |current, made| self.pair(current, var, made, refused),
            )?;
        }
        link(current, core::mem::take(&mut self.over), refused)
    }

    /// **The list or the seat at `slot` of `node` written with its keys
    /// translated** ([`Self::key`]), where it reads `var`, the copies whole:
    /// the entry's own and each that it leaves out. `None` where no key is.
    fn entry_again(
        &self,
        doc: &ProfileDoc,
        (node, slot): (RecipeNodeId, OperandSlot),
        var: VarId,
        read: &Operand,
    ) -> Option<DocEdit<ProfileProgram>> {
        if self.keys.is_none() || !self.reads_whole(var) {
            return None;
        }
        if let OperandSlot::Member(at) | OperandSlot::Cut(at) = slot
            && let Some(mut entries) = crate::continuation::spelled(doc, node)
        {
            let entry = entries.get_mut(at)?;
            let body = |held: &BodyRead<Formula>| {
                BodyRead::keyed(read.clone(), self.key(var, held.at.clone()))
            };
            entry.kept = match &entry.kept {
                crate::Spell::One(held) => crate::Spell::One(body(held)),
                crate::Spell::All { family, less } => crate::Spell::All {
                    family: body(family),
                    less: (less.iter())
                        .map(|key| self.key(var, key.clone()))
                        .collect(),
                },
            };
            let members = crate::Bodies::Spelled(entries.into_iter().map(|e| e.kept).collect());
            return Some(DocEdit::SetMembers { node, members });
        }
        let held = doc.node(node)?;
        let body = held.body_read(slot).filter(|body| body.is_indexed())?;
        let key = doc.written_body(body, Operand::Var(body.read)).at;
        let value = BodyRead::keyed(read.clone(), self.key(var, key));
        Some(DocEdit::SetParam {
            node,
            slot: crate::SlotId::Operand(slot),
            value: crate::SeatRead::from(value).into(),
            fresh: Vec::new(),
        })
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

/// What a definition a seat made does once it is written: it is given its
/// name, which holds it when the seat goes.
type Named<'a, E> = &'a mut dyn FnMut(&mut Recording<'_, ProfileProgram>, VarId) -> Result<(), E>;

/// **The source or pick `read` written by a placement made for it**, which
/// is deleted again once `named`: of one member where `read` is a family of
/// `indices`. A read of another body becomes a source of it.
///
/// A seat that reads a plain read of a source reads that source, which has
/// a name of its own. So a definition that is one is written over what that
/// source reads, and answered with it, to be defined over it by [`link`].
pub(super) fn body_by_seat<E>(
    current: &mut Recording<'_, ProfileProgram>,
    read: Operand,
    indices: usize,
    refused: &dyn Fn(EditError) -> E,
    named: Named<'_, E>,
) -> Result<Option<(VarId, VarId)>, E> {
    let picks = matches!(read, Operand::Pick { .. });
    let mut body = match read {
        Operand::Source(body) => *body,
        read => BodyRead::plain(read),
    };
    let mut over = None;
    if !picks
        && !body.is_indexed()
        && let Operand::Var(source) = body.read
        && current.doc().source(source).is_some()
    {
        over = Some(source);
        let through = current.doc().through_sources(source);
        let read = written_again(current.doc(), through.read);
        body = current.doc().written_body(&through, read);
    }
    let seat = current
        .insert(Node::place(
            BodyRead::indexed(Operand::source(body), vec![Formula::count(0); indices]),
            Operand::Var(VarId::WORLD),
            crate::mate::pin::Placed::identity().bundle(),
        ))
        .map_err(refused)?;
    let source = read_at(current.doc(), seat, OperandSlot::Source);
    let made = match current.doc().source(source).filter(|_| picks) {
        Some(body) => body.read,
        None => source,
    };
    named(current, made)?;
    (current.apply(DocEdit::DeleteNode { id: seat })).map_err(refused)?;
    Ok(over.map(|over| (made, over)))
}

/// **Each source of `links` defined over the named source it reads**
/// ([`body_by_seat`]), once the document is whole: the door asks it of the
/// whole document.
pub(super) fn link<E>(
    current: &mut Recording<'_, ProfileProgram>,
    links: Vec<(VarId, VarId)>,
    refused: &dyn Fn(EditError) -> E,
) -> Result<(), E> {
    for (var, read) in links {
        let define = DocEdit::DefineVar {
            var: var.into(),
            def: VarDecl::Source(BodyRead::plain(Operand::Var(read))),
            fresh: Vec::new(),
        };
        current.apply(define).map_err(refused)?;
    }
    Ok(())
}

/// **The selection or pose `read`, what `var` of `source` is now, written by
/// a node made for it**, which is deleted again once `named`. `uncarried`
/// answers where no such node takes it.
pub(super) fn observed_by_seat<E>(
    current: &mut Recording<'_, ProfileProgram>,
    (source, var): (&ProfileDoc, VarId),
    read: Operand,
    refused: &dyn Fn(EditError) -> E,
    uncarried: &dyn Fn() -> E,
    named: Named<'_, E>,
) -> Result<(), E> {
    use crate::VarKind as K;
    let kind = source.var(var).map(crate::Var::kind);
    let length = || Formula::literal(1.0, crate::Dimension::Length).map_err(|_| uncarried());
    let (node, slot) = match kind {
        // One kind of selection each: the seat says which is written.
        Some(K::Edges) => (
            Node::Fillet {
                radius: length()?,
                selection: read,
            },
            OperandSlot::Selection,
        ),
        Some(K::Faces) => (
            Node::Shell {
                thickness: length()?,
                open: crate::ShellOpen::Faces(topo::Opening {
                    faces: read,
                    mode: topo::OpeningMode::Flat,
                }),
            },
            OperandSlot::Open,
        ),
        Some(kind) if crate::MeasureVerb::Distance.admits(kind) => (
            Node::Measure {
                primitive: crate::measure::MeasurePrimitive::Distance {
                    a: read.clone(),
                    b: read,
                },
            },
            OperandSlot::Measured(crate::MeasureVerb::Distance, 0),
        ),
        _ => return Err(uncarried()),
    };
    let seat = current.insert(node).map_err(|_| uncarried())?;
    let made = read_at(current.doc(), seat, slot);
    named(current, made)?;
    (current.apply(DocEdit::DeleteNode { id: seat })).map_err(refused)?;
    Ok(())
}
