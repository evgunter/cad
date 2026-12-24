//! **The names of a placed part, past the first operation that changes
//! its body** (N1).
//!
//! An instance's copy carries its part's names as the part spells them
//! (ASSEMBLY A3), in ids that this document can have minted too. A
//! placement, a mirror, a draft and a split carry them on so. The first
//! operation that continues such a body ([`super::VerbatimEdge::Continued`])
//! puts the instance's mark on each: `From { read, of }` at the instance,
//! `read` the instance's own copy. The mark says which copy the entity is
//! of and nothing of the operation that wrote it, so an operation put in
//! below that one, or taken away, leaves every name above as it was.

use std::sync::Arc;

use super::emit::NamingError;
use super::role::{EntityKind, NameRef, RoleSeg, StableName};
use super::table::NameTable;
use crate::VarId;
use crate::node::RecipeNodeId;

/// **An instance and its copy**: whose mark a placed part's names take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedPart {
    /// The instance.
    pub instance: RecipeNodeId,
    /// Its output, the copy.
    pub copy: VarId,
}

impl PlacedPart {
    /// `name`, a name of the part, with the mark.
    pub(crate) fn marked(&self, name: NameRef) -> StableName {
        StableName {
            kind: name.kind,
            node: self.instance,
            path: vec![RoleSeg::From {
                read: self.copy,
                of: name,
            }],
        }
    }

    /// `name` as the copy spells it, the piece qualifiers that an
    /// operation put on it kept; `None` where it holds no mark of this
    /// instance's.
    pub(crate) fn unmarked(&self, name: &StableName) -> Option<StableName> {
        match name.path.split_first() {
            Some((RoleSeg::From { read, of }, tail))
                if name.node == self.instance && *read == self.copy =>
            {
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
    let Some(bare) = table.bare() else {
        return Ok(Arc::clone(table));
    };
    table.seal_order();
    let mut out = NameTable::new();
    for (name, row) in table.rows() {
        super::defer::narrow_into(&mut out, bare.passed(name), row.pairs().collect())?;
    }
    out.carry_left(table, |n| bare.passed(n), |e| Some(*e));
    Ok(Arc::new(out))
}
