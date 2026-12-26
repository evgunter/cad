//! **Where a name read in one body went, in a table that carries that
//! body in through one or more reads** (N1, N3): the successor query a
//! takeover rebinds its references by (`crate::take_over`).
//!
//! An operation that gathers bodies carries an entity of an input in as
//! `From { read, of }`, and one that continues a body passes its name on
//! (N1). Where either merges faces or edges, the entity is one member of
//! a `Merged` set. A name `of` has a **successor** in a table,
//! among the reads the query is asked about, when exactly one carry of
//! it from one of those reads is found, alone or as a member of its
//! set, and the row holding it is unique. A fragment of it, a
//! borders-qualified piece, a tie, or two carries of it (two rows, or
//! two members of one set, from one read or from two), is no successor:
//! which entity the name now means is a choice, and the reference stays
//! stale for the person to make it (N5's `Rebind`).
//!
//! Which reads hold a body's entities as themselves is the caller's to
//! say (`Recording::take_over`); this query answers for the carries of
//! the reads it is handed, and nothing deeper.
//!
//! **Why this is not `merged.rs`'s walk.** That walk reads a set
//! through its descent wrappers (`From` of any read, and `Inner`) to
//! list the set's constituents; a successor is read through neither.
//! An `Inner` is a shell's twin of a face, another face. A `From` of
//! another read is a carry through some other operation: the entity
//! there is that operation's, and it is the body's only where that
//! operation carried it whole and once, which is a successor question
//! about that operation's own table, not this one's. What the two share
//! is only the one-level shape of a carry and of a set.
//!
//! So a result answers here only for what it carries of the reads it is
//! asked about directly. A fused pattern's union reads the body through
//! its family, carrying each face once per member, so its takeover has
//! no successor for any face (issue
//! `work/doors/a-fused-patterns-takeover-rebinds-nothing.md`). A copy
//! of a copy carries its source's names as they are, with no carry at
//! all; the door follows those placement chains itself
//! (`crate::take_over`).

use std::collections::BTreeMap;

use super::role::{RoleSeg, StableName};
use super::table::{Entry, NameTable};
use crate::VarId;
use crate::node::RecipeNodeId;

/// **The successor in `table` of each name it carries on from any of
/// `reads` under another name**, keyed by that name. `op` is the
/// operation whose table it is, and `passing` those that passed one of
/// the reads' names on to it, `op` first, empty where none did. `placed`
/// is the placed part whose names the read holds bare, where it does: what
/// `op` carries of it holds the part's mark ([`super::PlacedPart`]).
///
/// A carry counts when a row's whole path is `[From { read, of }]`,
/// written by `op` with `read` among `reads`, or `[Merged(set)]` with
/// such a carry among the set. Only `op`'s own `From` is asked: one tool
/// that cuts twice is carried in by each cut, and the earlier cut's walls
/// are that cut's. Where names were passed on, a row whose name no
/// passing operation wrote is the read's own, and so is such a member of
/// a set that one of them merged. A row with more segments (a fragment, a
/// borders qualifier) carries a piece of `of` and does not count. A name
/// counted twice (by two rows, or by two members of one set), or whose
/// one row is tied, has no successor and is left out, and so is one that
/// kept its name.
pub fn successors(
    table: &NameTable,
    (op, passing, placed): (RecipeNodeId, &[RecipeNodeId], Option<&super::PlacedPart>),
    reads: &[VarId],
) -> BTreeMap<StableName, StableName> {
    let carried_in = |name: &'_ StableName| match name.path.as_slice() {
        [RoleSeg::From { read, of }] if name.node == op && reads.contains(read) => {
            Some(of.name().clone())
        }
        _ => (!passing.is_empty() && !passing.contains(&name.node)).then(|| {
            placed
                .and_then(|part| part.unmarked(name))
                .unwrap_or_else(|| name.clone())
        }),
    };
    let mut found: BTreeMap<StableName, Vec<(&StableName, bool)>> = BTreeMap::new();
    for (row, entry) in table.iter() {
        let unique = matches!(entry, Entry::Unique(_));
        let carried: Vec<StableName> = match row.path.as_slice() {
            [RoleSeg::Merged(set)] if row.node == op || passing.contains(&row.node) => {
                set.iter().filter_map(carried_in).collect()
            }
            _ => carried_in(row).into_iter().collect(),
        };
        for of in carried {
            found.entry(of).or_default().push((row, unique));
        }
    }
    found
        .into_iter()
        .filter_map(|(of, rows)| match rows.as_slice() {
            [(row, true)] if **row != of => Some((of, (*row).clone())),
            _ => None,
        })
        .collect()
}

/// **Where a rewrite carries a name carried in from a read**: the name
/// `of`, carried in from `read`, carries instead, or `None` where it
/// stays. The one question [`recarried_by`]'s walk asks: the takeover
/// answers it from a successor map ([`recarried`]), a delete's splice
/// from the names themselves (`continuation`).
pub(crate) trait Carries {
    /// What `of`, carried in from `read`, carries instead.
    fn carried(&self, read: VarId, of: &StableName) -> Option<StableName>;
}

impl<M: core::borrow::Borrow<BTreeMap<StableName, StableName>>> Carries for BTreeMap<VarId, M> {
    fn carried(&self, read: VarId, of: &StableName) -> Option<StableName> {
        self.get(&read)
            .and_then(|map| map.borrow().get(of))
            .cloned()
    }
}

/// **`name` with every entity it carries in from one of `moved`'s
/// reads carried on**: each `From { read, of }` segment, at any depth,
/// whose `read` is a key of `moved` and whose `of` that read's map
/// holds, carries the mapped name instead. `None` where nothing it
/// carries moved.
pub(crate) fn recarried<M: core::borrow::Borrow<BTreeMap<StableName, StableName>>>(
    name: &StableName,
    moved: &BTreeMap<VarId, M>,
) -> Option<StableName> {
    recarried_by(name, moved, &|_| false)
}

/// **`name` with every entity it carries in carried as `carries`
/// says**: each `From { read, of }` segment, at any depth, `carries`
/// answers for carries its answer instead. `None` where nothing moved.
/// A level `part` marks is another document's, whose reads `carries` does
/// not answer for: it is kept.
pub(crate) fn recarried_by<C: Carries + ?Sized>(
    name: &StableName,
    carries: &C,
    part: &dyn Fn(super::Level<'_>) -> bool,
) -> Option<StableName> {
    let Ok(now) = name.clone().rewrite_path(&mut Recarry { carries, part });
    (now != *name).then_some(now)
}

/// [`recarried_by`]'s walk: a carry is answered from the pair it is, its
/// read and its name ([`super::SegRewrite::carried`]); every other carried
/// name but a part's is descended, for the carries inside it.
struct Recarry<'m, C: Carries + ?Sized> {
    carries: &'m C,
    part: &'m dyn Fn(super::Level<'_>) -> bool,
}

impl<C: Carries + ?Sized> super::SegRewrite for Recarry<'_, C> {
    type Error = core::convert::Infallible;

    /// A successor stays in its document: a section id is kept.
    fn section(
        &mut self,
        s: crate::node::SectionId,
    ) -> Result<crate::node::SectionId, Self::Error> {
        Ok(s)
    }

    fn strut(&mut self, s: crate::node::StrutId) -> Result<crate::node::StrutId, Self::Error> {
        Ok(s)
    }

    fn file(&mut self, file: crate::FileId) -> Result<crate::FileId, Self::Error> {
        Ok(file)
    }

    fn carried(&mut self, level: super::Level<'_>) -> Result<super::Carry, Self::Error> {
        let to = level
            .read
            .and_then(|read| self.carries.carried(read, level.name));
        Ok(match to {
            Some(to) => super::Carry::Replace(to),
            None if (self.part)(level) => super::Carry::Keep,
            None => super::Carry::Descend,
        })
    }

    fn descended(
        &mut self,
        n: &StableName,
        walked: StableName,
    ) -> Result<Option<StableName>, Self::Error> {
        Ok((walked != *n).then_some(walked))
    }

    fn index(&mut self, index: VarId) -> Result<VarId, Self::Error> {
        Ok(index)
    }
}

#[cfg(test)]
mod a_successor_is_one_whole_unique_row {
    #![allow(clippy::expect_used)]
    use super::{recarried, successors};
    use crate::VarId;
    use crate::names::role::{EntityKind, NameRef, Qualifier, RoleSeg, StableName};
    use crate::names::table::{EntityKey, EntityRef, NameTable};
    use crate::node::RecipeNodeId;
    use std::collections::BTreeMap;

    const READ: VarId = VarId::new(0, 7);
    const OTHER: VarId = VarId::new(0, 8);
    /// The operation whose table is read: [`from`]'s.
    const OP: RecipeNodeId = RecipeNodeId::new(0, 2);

    fn name(node: u64, path: Vec<RoleSeg>) -> StableName {
        StableName {
            kind: EntityKind::Body,
            node: RecipeNodeId::new(0, node),
            path,
        }
    }

    /// The copied body's own entity `i`.
    fn own(i: u32) -> StableName {
        name(100 + u64::from(i), vec![RoleSeg::OutputBody])
    }

    fn from(read: VarId, of: StableName) -> StableName {
        name(
            2,
            vec![RoleSeg::From {
                read,
                of: NameRef::new(of),
            }],
        )
    }

    fn ent(i: u32) -> EntityRef {
        EntityRef {
            body: i,
            key: EntityKey::Body,
        }
    }

    /// Each row shape against what it carries: a whole `From` row and a
    /// set holding the carry count; a fragment, a tie, a carry of
    /// another read and a name two rows hold do not.
    #[test]
    fn each_row_shape_against_its_carry() {
        let mut table = NameTable::new();
        let whole = from(READ, own(0));
        let set = name(
            2,
            vec![RoleSeg::Merged(vec![
                from(READ, own(1)),
                from(OTHER, own(9)),
            ])],
        );
        let piece = name(
            2,
            vec![
                RoleSeg::From {
                    read: READ,
                    of: NameRef::new(own(2)),
                },
                RoleSeg::Fragment(Qualifier::Borders(vec![own(9)])),
            ],
        );
        let elsewhere = from(OTHER, own(4));
        let twice = [
            name(
                2,
                vec![RoleSeg::Merged(vec![
                    from(READ, own(5)),
                    from(OTHER, own(6)),
                ])],
            ),
            name(
                2,
                vec![RoleSeg::Merged(vec![
                    from(READ, own(5)),
                    from(OTHER, own(7)),
                ])],
            ),
        ];
        for (i, row) in [&whole, &set, &piece, &elsewhere, &twice[0], &twice[1]]
            .into_iter()
            .enumerate()
        {
            table
                .insert(row.clone(), ent(u32::try_from(i).expect("a few rows")))
                .expect("distinct rows");
        }
        table
            .insert_tied(from(READ, own(3)), vec![ent(10), ent(11)])
            .expect("a tie");
        let found = successors(&table, (OP, &[], None), &[READ]);
        assert_eq!(
            found,
            BTreeMap::from([(own(0), whole.clone()), (own(1), set.clone())]),
            "the whole row and the set; not the piece, the tie, the other read or the name two rows hold"
        );
    }

    /// **A set with members from two of the reads asked about**: each
    /// member's name has the set's row as its successor, as a set with
    /// members from one read does. Asked about one read alone, only that
    /// read's member does. Goes red if a set's members are counted
    /// against the first read only.
    #[test]
    fn a_set_with_members_from_two_reads_succeeds_each() {
        let mut table = NameTable::new();
        let set = name(
            2,
            vec![RoleSeg::Merged(vec![
                from(READ, own(1)),
                from(OTHER, own(2)),
            ])],
        );
        table.insert(set.clone(), ent(0)).expect("one row");
        assert_eq!(
            successors(&table, (OP, &[], None), &[READ, OTHER]),
            BTreeMap::from([(own(1), set.clone()), (own(2), set.clone())]),
            "both members, through the one set"
        );
        assert_eq!(
            successors(&table, (OP, &[], None), &[OTHER]),
            BTreeMap::from([(own(2), set)]),
            "asked about one read, its member alone"
        );
    }

    /// **One name carried from two of the reads asked about** — by two
    /// rows, or by two members of one set — has no successor: the query
    /// does not say which carry is the entity. Asked about one of the
    /// reads, each such name has its one carry back. Goes red if a set's
    /// carries of one name are counted once per row rather than once per
    /// carry, or if only the first read is asked about.
    #[test]
    fn a_name_carried_from_two_reads_has_no_successor() {
        let mut rows = NameTable::new();
        let first = from(READ, own(3));
        let second = from(OTHER, own(3));
        rows.insert(first.clone(), ent(0)).expect("distinct rows");
        rows.insert(second, ent(1)).expect("distinct rows");
        assert!(
            successors(&rows, (OP, &[], None), &[READ, OTHER]).is_empty(),
            "two rows carry the name: none"
        );
        assert_eq!(
            successors(&rows, (OP, &[], None), &[READ]),
            BTreeMap::from([(own(3), first)]),
            "one read asked about: its row"
        );

        let mut set = NameTable::new();
        let both = name(
            2,
            vec![RoleSeg::Merged(vec![
                from(READ, own(4)),
                from(OTHER, own(4)),
            ])],
        );
        set.insert(both.clone(), ent(0)).expect("one row");
        assert!(
            successors(&set, (OP, &[], None), &[READ, OTHER]).is_empty(),
            "two members of one set carry the name: none"
        );
        assert_eq!(
            successors(&set, (OP, &[], None), &[OTHER]),
            BTreeMap::from([(own(4), both)]),
            "one read asked about: the set"
        );
    }

    /// **One tool that cuts twice is carried in by each cut**, under one
    /// read: only the asked operation's own carry is the tool's entity.
    /// Goes red if a carry is matched by its read alone, which finds two.
    #[test]
    fn an_earlier_cuts_carry_of_the_read_is_not_the_reads() {
        let mut table = NameTable::new();
        let own_cut = from(READ, own(0));
        let mut earlier = own_cut.clone();
        earlier.node = RecipeNodeId::new(0, 3);
        table.insert(own_cut.clone(), ent(0)).expect("a row");
        table.insert(earlier, ent(1)).expect("another row");
        assert_eq!(
            successors(&table, (OP, &[OP, RecipeNodeId::new(0, 3)], None), &[READ]),
            BTreeMap::from([(own(0), own_cut)]),
        );
    }

    /// **Where names were passed on**, a name that a row still holds moved
    /// nowhere, and one that any of the passing operations merged has that
    /// row as its successor. Goes red if a bare name is not read as the
    /// body's own, or if a name in two sets is answered.
    #[test]
    fn a_name_passed_on_moves_only_into_a_merge() {
        let earlier = RecipeNodeId::new(0, 3);
        let merged = |node: RecipeNodeId, set: Vec<StableName>| StableName {
            kind: EntityKind::Body,
            node,
            path: vec![RoleSeg::Merged(set)],
        };
        let mut table = NameTable::new();
        let sets = [
            merged(OP, vec![own(1), from(OTHER, own(9))]),
            merged(earlier, vec![own(2), own(3)]),
            merged(OP, vec![own(3), own(4)]),
        ];
        table.insert(own(0), ent(0)).expect("a row");
        for (row, i) in sets.iter().zip(1..) {
            table.insert(row.clone(), ent(i)).expect("a row");
        }
        let passing = [OP, earlier];
        assert_eq!(
            successors(&table, (OP, &passing, None), &[READ]),
            BTreeMap::from([
                (own(1), sets[0].clone()),
                (own(2), sets[1].clone()),
                (own(4), sets[2].clone()),
            ]),
        );
        assert!(
            successors(&table, (OP, &[], None), &[READ]).is_empty(),
            "nothing is passed on by an operation that gathers"
        );
    }

    /// A carry of a moved read is replaced at any depth; one of an
    /// unmoved read with the same inner name is left alone.
    #[test]
    fn a_carry_is_recarried_through_its_read_alone() {
        let to = name(5, vec![RoleSeg::OutputBody]);
        let moved = BTreeMap::from([(READ, BTreeMap::from([(own(0), to.clone())]))]);
        let deep = from(OTHER, from(READ, own(0)));
        assert_eq!(
            recarried(&deep, &moved),
            Some(from(OTHER, from(READ, to))),
            "two levels down"
        );
        assert_eq!(
            recarried(&from(OTHER, own(0)), &moved),
            None,
            "another read's"
        );
    }

    /// A carry followed, in the same path, by a set of names that are
    /// not carries: the carry is recarried on its own read, and the
    /// names after it are not read as carried in by that read.
    #[test]
    fn a_carry_beside_a_borders_set_is_recarried_on_its_own_read() {
        let to = name(5, vec![RoleSeg::OutputBody]);
        let moved = BTreeMap::from([(
            READ,
            BTreeMap::from([
                (own(0), to.clone()),
                (own(9), name(6, vec![RoleSeg::OutputBody])),
            ]),
        )]);
        let piece = |of: StableName| {
            name(
                2,
                vec![
                    RoleSeg::From {
                        read: READ,
                        of: NameRef::new(of),
                    },
                    RoleSeg::Fragment(Qualifier::Borders(vec![own(9)])),
                ],
            )
        };
        assert_eq!(
            recarried(&piece(own(0)), &moved),
            Some(piece(to)),
            "the carry moves; the wall it borders, read in no `From`, does not"
        );
    }
}
