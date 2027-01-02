//! **The names of a placed part** (N1).
//!
//! An instance's copy is a second one of its part, so the instance marks
//! each name of it, once and for all of its readers: [`RoleSeg::OfPart`] at
//! the instance, over the part's own name in the part's own ids. A part
//! that holds a part is marked by its own instance first, in its own
//! document, so a name in it has one mark for each instance on the way, the
//! outermost first.
//!
//! What stands under a mark is the part's, whatever its ids say: a mint
//! chain starts empty in every document, so a part and its host can have
//! minted one id. *Not yet:* a placement and a mirror mark their copies too
//! (N1). What stands under theirs will be this document's
//! (`work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`).

use std::collections::BTreeSet;
use std::convert::Infallible;
use std::sync::Arc;

use super::emit::NamingError;
use super::role::{Carry, Level, NameRef, RoleSeg, SegRewrite, StableName};
use super::table::{Fate, NameTable};
use crate::node::RecipeNodeId;

/// **An instance**: whose mark a placed part's names hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedPart {
    /// The instance.
    pub instance: RecipeNodeId,
}

impl PlacedPart {
    /// **`name`, a name of the part in the part's ids, as the copy has it**:
    /// with the instance's mark, which is how this document names the
    /// entity.
    #[must_use]
    pub fn marked(&self, name: impl Into<NameRef>) -> StableName {
        let name = name.into();
        StableName {
            kind: name.kind,
            node: self.instance,
            path: vec![RoleSeg::OfPart(name)],
        }
    }

    /// **`name` as the part spells it**, the piece qualifiers that an
    /// operation put on it kept; `None` where it is no name of this
    /// instance's copy.
    #[must_use]
    pub fn unmarked(&self, name: &StableName) -> Option<StableName> {
        match name.path.split_first() {
            Some((RoleSeg::OfPart(of), tail)) if name.node == self.instance => {
                let mut bare = of.name().clone();
                if tail.is_empty() {
                    return Some(bare);
                }
                bare.path.extend(tail.iter().cloned());
                Some(super::canonical::form(bare))
            }
            _ => None,
        }
    }

    /// `table`, a part's, as the instance's copy holds it: the mark on
    /// every name.
    fn marked_table(&self, table: &NameTable) -> Result<NameTable, NamingError> {
        table.seal_order();
        let mark = |name: &NameRef| NameRef::new(self.marked(name.clone()));
        let mut out = NameTable::made_from(table, mark, |e| Fate::Here(*e));
        for (name, row) in table.rows() {
            super::defer::narrow_into(&mut out, mark(name), row.pairs().collect())?;
        }
        Ok(out)
    }
}

/// **`table`, of something that came in through the instances `marks`**,
/// innermost first: with the mark of each on its names.
pub(crate) fn marked_through(
    table: &Arc<NameTable>,
    marks: &[RecipeNodeId],
) -> Result<Arc<NameTable>, NamingError> {
    let mut out = Arc::clone(table);
    for &instance in marks {
        out = Arc::new(PlacedPart { instance }.marked_table(&out)?);
    }
    Ok(out)
}

/// **A name that leaves out an instance's mark** ([`left_out`]).
pub(crate) struct LeftOut {
    /// The instance, one of this document's.
    pub(crate) instance: RecipeNodeId,
    /// The one name that it is with the marks on; `None` where it is several.
    pub(crate) marked: Option<StableName>,
}

/// **Whether `name`, which `table` does not hold, is a name in it with
/// marks left out**, the mark of an instance of this document's among them:
/// what a document saved before an instance marked its copy's names holds.
/// The marks may be missing wherever in the name they stand. A name that has
/// every mark of this document's and lacks one inside a part is another
/// name, and no document that a save wrote holds one.
///
/// Not where this document has `minted` every id that this would take for a
/// part's: a part and its host can have minted one, and the name is then the
/// host's, for all that it says. One id that is not the host's is enough to
/// tell it for a part's.
pub(crate) fn left_out(
    table: &NameTable,
    name: &StableName,
    minted: &dyn Fn(RecipeNodeId) -> bool,
) -> Option<LeftOut> {
    if table.denotes(name).is_some() {
        return None;
    }
    let (bare, has) = Bared::of(name);
    let own = Own::of(name);
    let mut found: Option<LeftOut> = None;
    for held in table.denoting().filter(|held| held.kind == name.kind) {
        let (held_bare, marks) = Bared::of(held);
        if held_bare != bare || !has.is_subset(&marks) {
            continue;
        }
        let held_own = Own::of(held);
        let Some(&instance) = held_own.marks.difference(&own.marks).next() else {
            continue;
        };
        if own.nodes.difference(&held_own.nodes).all(|&id| minted(id)) {
            continue;
        }
        match &mut found {
            Some(found) => found.marked = None,
            None => {
                found = Some(LeftOut {
                    instance,
                    marked: Some(held.clone()),
                });
            }
        }
    }
    found
}

/// A name with every mark in it taken off, and the instances whose they were.
struct Bared(BTreeSet<RecipeNodeId>);

impl Bared {
    fn of(name: &StableName) -> (StableName, BTreeSet<RecipeNodeId>) {
        let mut off = Self(BTreeSet::new());
        let walked = match name.clone().rewrite_path(&mut off) {
            Ok(walked) => walked,
            Err(never) => match never {},
        };
        (Self::head_off(walked), off.0)
    }

    /// `name`, whose path has been walked, without the mark at its head.
    fn head_off(name: StableName) -> StableName {
        let instance = name.node;
        PlacedPart { instance }.unmarked(&name).unwrap_or(name)
    }
}

/// The ids of a name that are this document's to read: the nodes of the names
/// in it that no mark is over, and the instances whose marks those hold.
struct Own {
    nodes: BTreeSet<RecipeNodeId>,
    marks: BTreeSet<RecipeNodeId>,
}

impl Own {
    fn of(name: &StableName) -> Self {
        let mut own = Self {
            nodes: BTreeSet::from([name.node]),
            marks: BTreeSet::new(),
        };
        match name.clone().rewrite_path(&mut own) {
            Ok(_) => own,
            Err(never) => match never {},
        }
    }
}

/// The locators of a name that only its marks are read of stay.
macro_rules! locators_stay {
    () => {
        fn section(&mut self, s: crate::SectionId) -> Result<crate::SectionId, Infallible> {
            Ok(s)
        }

        fn strut(&mut self, s: crate::StrutId) -> Result<crate::StrutId, Infallible> {
            Ok(s)
        }

        fn file(&mut self, file: crate::FileId) -> Result<crate::FileId, Infallible> {
            Ok(file)
        }

        fn index(&mut self, index: crate::VarId) -> Result<crate::VarId, Infallible> {
            Ok(index)
        }
    };
}

impl SegRewrite for Bared {
    type Error = Infallible;

    fn carried(&mut self, _: Level<'_>) -> Result<Carry, Infallible> {
        Ok(Carry::Descend)
    }

    fn marked(&mut self, instance: RecipeNodeId, _: &StableName) -> Result<Carry, Infallible> {
        self.0.insert(instance);
        Ok(Carry::Descend)
    }

    fn descended(
        &mut self,
        _: &StableName,
        walked: StableName,
    ) -> Result<Option<StableName>, Infallible> {
        Ok(Some(Self::head_off(walked)))
    }

    locators_stay!();
}

impl SegRewrite for Own {
    type Error = Infallible;

    fn carried(&mut self, level: Level<'_>) -> Result<Carry, Infallible> {
        self.nodes.insert(level.name.node);
        Ok(Carry::Descend)
    }

    fn marked(&mut self, instance: RecipeNodeId, _: &StableName) -> Result<Carry, Infallible> {
        self.marks.insert(instance);
        Ok(Carry::Keep)
    }

    locators_stay!();
}

#[cfg(test)]
mod a_mark_left_out {
    #![allow(clippy::expect_used)]
    use super::*;
    use crate::names::role::{CapEnd, EntityKind, Qualifier};
    use crate::names::table::{EntityKey, EntityRef};

    /// Two instances of this document's, and a node that only a part minted.
    const HERE: [RecipeNodeId; 2] = [RecipeNodeId::new(0, 1), RecipeNodeId::new(0, 2)];
    const THEIRS: RecipeNodeId = RecipeNodeId::new(0, 9);

    /// The part's own names, as it spells them.
    fn theirs(end: CapEnd) -> StableName {
        StableName {
            kind: EntityKind::Body,
            node: THEIRS,
            path: vec![RoleSeg::Cap(end, crate::names::RegionRef::Section)],
        }
    }

    fn on(copy: usize, name: StableName) -> StableName {
        let instance = HERE[copy];
        PlacedPart { instance }.marked(name)
    }

    /// `a`, the part of it bordering `b`.
    fn bordering(mut a: StableName, b: StableName) -> StableName {
        a.path.push(RoleSeg::Fragment(Qualifier::Borders(vec![b])));
        a
    }

    fn asked(rows: &[StableName], name: &StableName) -> Option<LeftOut> {
        let mut table = NameTable::new();
        for (body, row) in (0..).zip(rows) {
            let key = EntityKey::Body;
            table
                .insert(row.clone(), EntityRef { body, key })
                .expect("one row each");
        }
        left_out(&table, name, &|id| HERE.contains(&id))
    }

    /// **The one name that it can be is offered, and of two neither**: the
    /// refusal still says that the mark is missing. Red where the first that
    /// is found is offered.
    #[test]
    fn a_name_that_two_copies_have_is_offered_neither() {
        let bare = theirs(CapEnd::End);
        let copies = [0, 1].map(|copy| on(copy, bare.clone()));
        let one = asked(&copies[..1], &bare).expect("told");
        assert_eq!(one.marked.as_ref(), Some(&copies[0]));
        let two = asked(&copies, &bare).expect("told");
        assert_eq!(two.marked, None);
    }

    /// **A name that says another copy is not one with a mark left out**,
    /// although it leaves out one elsewhere. Red where the marks that a name
    /// has are not held to the row's.
    #[test]
    fn a_name_of_another_copy_lacks_no_mark_of_this_one() {
        let (end, start) = (theirs(CapEnd::End), theirs(CapEnd::Start));
        let row = |copy| bordering(on(copy, end.clone()), on(copy, start.clone()));
        let of = |copy| bordering(on(copy, end.clone()), start.clone());
        let told = asked(&[row(0)], &of(0));
        assert!(told.is_none(), "its own instance's mark is on it");
        assert!(asked(&[row(0)], &of(1)).is_none());
        let bare = bordering(end.clone(), on(1, start.clone()));
        assert!(asked(&[row(0)], &bare).is_none());
    }
}
