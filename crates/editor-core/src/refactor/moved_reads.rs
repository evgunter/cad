//! **How a refactor carries the reads of the copies it takes away**: the one
//! home of what [`super::inline`], [`super::flatten`] and [`super::split`] do
//! to the document's other readers.
//!
//! An inline and a flatten take one copy, and a split every one its cut
//! holds. A read reaches the copy whole, through sources, through a pick of it or
//! a pick of such a pick, in a selection or a pose over any of these, or
//! by a step of a pick whose path crosses it (a `⊔` that lists it, a copy
//! of it). [`MovedReads`] finds every variable that does, and
//! [`MovedReads::carry`] writes each again over what takes that copy's
//! place, whoever reads it: a node's seat, the product slot, another
//! definition, or nothing but its own name.
//!
//! **A step of a pick's path is spelled in the ids of the document whose
//! list it is a member of**: this document's, until the path enters an
//! instance, then that part's ([`walk_path`]).

use super::{
    BTreeMap, BTreeSet, DocEdit, EditError, Formula, Node, ProfileDoc, ProfileProgram, ReadMap,
    RecipeNodeId, Recording, VarDecl, VarId, pose_def, read_at, repointed, rewritten_pose_with,
};
use crate::edit::walk_path;
use crate::{BodyRead, Operand, OperandSlot};

/// A path in the part of the instance that goes, from the part's product,
/// as the refactor spells it.
pub(super) type PartPath<'a> = &'a dyn Fn(&[VarId]) -> Vec<VarId>;

/// The selection `var` written over what its body is read as now, for the
/// node it is written at, or for its own name alone.
pub(super) type Reselect<'a, E> =
    &'a dyn Fn(&MovedReads<'_>, VarId, Option<RecipeNodeId>) -> Result<Operand, E>;

/// **What a read of a copy that goes reads now**: `read`, or the piece
/// `within` of it.
pub(super) struct Onto {
    /// The body, in this document's ids where it was there before.
    pub(super) read: BodyRead<VarId>,
    /// The path of the piece in it, empty for the whole.
    pub(super) within: Vec<VarId>,
}

/// **What a refactor takes away**, and where a reader of it goes.
pub(super) struct Taken<'a> {
    /// The nodes that go. Their own reads are the refactor's.
    pub(super) nodes: BTreeSet<RecipeNodeId>,
    /// Each body of theirs that a reader may keep reading, and as what.
    pub(super) onto: BTreeMap<VarId, Onto>,
    /// The variables over what goes that are none of [`MovedReads`]'s: one
    /// that goes too, or that is defined afresh under its own id.
    pub(super) aside: BTreeSet<VarId>,
    /// Each step through a list that goes, as the part holds it.
    pub(super) steps: ReadMap,
    /// A path in the part of an instance that goes.
    pub(super) part_path: PartPath<'a>,
}

impl<'a> Taken<'a> {
    /// One copy, the output of `gone`, whose readers read `onto`.
    pub(super) fn one(
        (gone, copy): (RecipeNodeId, VarId),
        onto: BodyRead<VarId>,
        part_path: PartPath<'a>,
    ) -> Self {
        let onto = Onto {
            read: onto,
            within: Vec::new(),
        };
        Self {
            nodes: BTreeSet::from([gone]),
            onto: BTreeMap::from([(copy, onto)]),
            aside: BTreeSet::new(),
            steps: ReadMap::new(),
            part_path,
        }
    }
}

/// A node, and its seats that read what moves.
type Reader = (RecipeNodeId, Vec<(OperandSlot, VarId)>);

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
    taken: Taken<'a>,
    /// Whether what takes a copy's place is no copy, so a pick of the
    /// copy is a read of the member its path starts at.
    member_wise: bool,
    /// Every variable whose read reaches what goes.
    moved: BTreeSet<VarId>,
    /// What each definition written again is now. A copy is no
    /// definition, and is here only under a name of its own
    /// ([`Self::name_the_copy`]).
    now: ReadMap,
    /// What each node reads now where it read a variable that moves.
    seated: BTreeMap<(RecipeNodeId, VarId), VarId>,
    /// The sources to define over a named source ([`link`]).
    over: Vec<(VarId, VarId)>,
}

impl<'a> MovedReads<'a> {
    /// The reads of what is `taken`, moved onto another copy, or with
    /// `member_wise` onto the list the copy was made of.
    pub(super) fn new(doc: &'a ProfileDoc, taken: Taken<'a>, member_wise: bool) -> Self {
        let mut out = Self {
            doc,
            moved: taken.onto.keys().copied().collect(),
            taken,
            member_wise,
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
                .filter(|&var| !out.moved.contains(&var) && !out.taken.aside.contains(&var))
                .filter(|&var| out.reaches(var))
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
        // Its names are of what goes, whether or not its body is written
        // again.
        if let Some(select) = doc.selection(var) {
            return self.moved.contains(&select.body.read)
                || (doc.operation_of(select.body.read))
                    .is_some_and(|at| self.taken.nodes.contains(&at));
        }
        if let Some(pose) = pose_def(doc, var) {
            return (pose.reads().iter()).any(|&(_, read, _, _)| self.moved.contains(read));
        }
        doc.pick(var).is_some_and(|pick| {
            self.moved.contains(&pick.placement)
                || walk_path(doc, pick.placement, &pick.of).is_ok_and(|walk| {
                    (walk.part).is_some_and(|(instance, _)| self.taken.nodes.contains(&instance))
                        || (walk.lists.iter().zip(&pick.of)).any(|(list, step)| {
                            self.taken.nodes.contains(list) || self.moved.contains(step)
                        })
                })
        })
    }

    /// Whether a read of `var` reaches what goes.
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
        if self.taken.onto.contains_key(&body) {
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
        if let Some(onto) = self.taken.onto.get(&var) {
            let read = self.body(onto.read.read);
            let read = match onto.read.is_indexed() {
                true => Operand::source(self.doc.written_body(&onto.read, read)),
                false => read,
            };
            return match onto.within.as_slice() {
                [] => read,
                within => Operand::pick(read, within.to_vec()),
            };
        }
        if self.doc.var_name(var).is_some() && !self.moves(var) {
            return Operand::Var(var);
        }
        self.definition(var)
    }

    /// The path of `pick`, each step as the list it is a member of reads it
    /// now, and through a list that goes as the part holds it. One that names no piece stays as it is: a flatten, which can read
    /// a step as a body, has refused it, and an inline writes it as a pick,
    /// which the door refuses.
    fn path(&self, pick: &crate::var::Pick) -> Vec<VarId> {
        let Ok(walk) = walk_path(self.doc, pick.placement, &pick.of) else {
            return pick.of.clone();
        };
        let (own, rest) = pick.of.split_at(walk.lists.len());
        let mut of: Vec<VarId> = (walk.lists.iter().zip(own))
            .map(|(&list, &step)| match self.taken.nodes.contains(&list) {
                true => self.taken.steps.get(&step).copied().unwrap_or(step),
                false => self.member(list, step),
            })
            .collect();
        match walk.part {
            Some((instance, inner)) if self.taken.nodes.contains(&instance) => {
                let inner = (self.taken.part_path)(&inner);
                of.extend_from_slice(&inner[inner.len() - rest.len()..]);
            }
            _ => of.extend_from_slice(rest),
        }
        of
    }

    /// `var`'s definition over what it reads now.
    fn definition(&self, var: VarId) -> Operand {
        if let Some(source) = self.doc.source(var) {
            return Operand::source(self.doc.written_body(source, self.body(source.read)));
        }
        let Some(pick) = self.doc.pick(var) else {
            return Operand::Var(var);
        };
        let of = self.path(pick);
        match self.member_landed(pick.placement, &pick.of) {
            // A piece of what is a piece now is one pick, by the one path.
            None => match self.body(pick.placement) {
                Operand::Pick {
                    placement,
                    of: outer,
                } => Operand::pick(*placement, outer.into_iter().chain(of).collect()),
                body => Operand::pick(body, of),
            },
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
        // A copy's own name goes with its node, which the refactor
        // deletes last.
        if !self.taken.onto.contains_key(&old)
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
            if old == new || self.taken.onto.contains_key(&old) || self.now.contains_key(&old) {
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
        let indices = match self.whole(var) {
            None => self.doc.indices_to_one(var),
            Some(onto) if onto.read.is_indexed() => 0,
            Some(onto) => current.doc().indices_to_one(onto.read.read),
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

    /// **The name `name` of `copy` given to a definition of what takes its
    /// place**, which every reader of the copy then reads: what the name
    /// goes to where that is no operation's output.
    pub(super) fn name_the_copy<E>(
        &mut self,
        current: &mut Recording<'_, ProfileProgram>,
        (copy, name): (VarId, &crate::VarName),
        refused: &dyn Fn(EditError) -> E,
    ) -> Result<(), E> {
        let read = self.body(copy);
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

    /// What takes the place of the copy that `var` reads whole, through
    /// sources, where it reads one so.
    fn whole(&self, var: VarId) -> Option<&Onto> {
        let read = self.doc.through_sources(var);
        (self.taken.onto.get(&read.read)).filter(|_| read == BodyRead::plain(read.read))
    }

    /// Whether `var` reads a copy that goes whole, through sources.
    pub(super) fn reads_whole(&self, var: VarId) -> bool {
        self.whole(var).is_some()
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
                .filter(|_| !self.taken.nodes.contains(&id))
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
                let write = repointed(current.doc(), node, slot, read);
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
