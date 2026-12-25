//! **The names of a placed part, past the first operation that changes
//! its body** (N1).
//!
//! An instance's copy carries its part's names as the part spells them
//! (ASSEMBLY A3), in ids that this document can have minted too. A
//! placement, a mirror, a draft and a split carry them on so. The first
//! operation that continues such a body ([`super::VerbatimEdge::Continued`])
//! puts the instance's mark on each: [`RoleSeg::Copy`] at the instance. The
//! mark says which copy the entity is of and nothing of the operation that
//! wrote it, so an operation put in below that one, or taken away, leaves
//! every name above as it was.
//!
//! A part can hold a part. A piece picked out of a copy has the marks of the
//! instances inside that copy already ([`marked_through`]), so its names are
//! those of the copy's part and one mark more says the rest.
//!
//! *Not yet:* the instance writes the mark itself, on every name of its
//! copy (N1). Until then [`Bare`] says whose names a table holds bare.

use std::sync::Arc;

use super::emit::NamingError;
use super::role::{EntityKind, NameRef, RoleSeg, StableName};
use super::table::{Fate, NameTable};
use crate::node::RecipeNodeId;

/// **An instance**: whose mark a placed part's names take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedPart {
    /// The instance.
    pub instance: RecipeNodeId,
}

impl PlacedPart {
    /// `name`, a name of the part, with the mark.
    pub(crate) fn marked(&self, name: NameRef) -> StableName {
        StableName {
            kind: name.kind,
            node: self.instance,
            path: vec![RoleSeg::Copy(name)],
        }
    }

    /// `name` as the copy spells it, the piece qualifiers that an
    /// operation put on it kept; `None` where it holds no mark of this
    /// instance's.
    pub(crate) fn unmarked(&self, name: &StableName) -> Option<StableName> {
        match name.path.split_first() {
            Some((RoleSeg::Copy(of), tail)) if name.node == self.instance => {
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
}

/// **Whose names a table holds bare**: every row but those that a node in
/// `since` minted is the part's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Bare {
    /// The instance the names came in through.
    pub(crate) part: PlacedPart,
    /// The splits that they came through since, which name what they
    /// divide.
    pub(crate) since: Vec<RecipeNodeId>,
}

impl Bare {
    /// `name` as an operation that continues the body spells it. A body
    /// row, and a name that a split minted, is this document's already.
    pub(crate) fn passed(&self, name: &NameRef) -> NameRef {
        if name.kind == EntityKind::Body || self.since.contains(&name.node) {
            return name.clone();
        }
        NameRef::new(self.part.marked(name.clone()))
    }
}

/// **`table` as an operation that continues its body takes it**: with the
/// mark on each name of a placed part, where the table holds them bare,
/// and otherwise itself.
pub(crate) fn continued_table(table: &Arc<NameTable>) -> Result<Arc<NameTable>, NamingError> {
    match table.bare() {
        None => Ok(Arc::clone(table)),
        Some(bare) => marked_table(table, bare).map(Arc::new),
    }
}

/// **`table`, of a piece reached through the instances `entered`**,
/// outermost first: with the mark of each on its names, and none bare.
pub(crate) fn marked_through(
    table: &NameTable,
    entered: &[Bare],
) -> Result<NameTable, NamingError> {
    let mut out = table.clone().holding(None);
    for bare in entered.iter().rev() {
        out = marked_table(&out, bare)?;
    }
    Ok(out)
}

/// `table` with the mark on each name that `bare` says is its part's.
fn marked_table(table: &NameTable, bare: &Bare) -> Result<NameTable, NamingError> {
    table.seal_order();
    // It holds none bare.
    let mut out = NameTable::made_from(table, None, |n| bare.passed(n), |e| Fate::Here(*e));
    for (name, row) in table.rows() {
        super::defer::narrow_into(&mut out, bare.passed(name), row.pairs().collect())?;
    }
    Ok(out)
}
