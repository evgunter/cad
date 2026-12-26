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

use std::sync::Arc;

use super::emit::NamingError;
use super::role::{NameRef, RoleSeg, StableName};
use super::table::{Fate, NameTable};
use crate::node::RecipeNodeId;

/// **An instance**: whose mark a placed part's names hold.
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
            path: vec![RoleSeg::OfPart(name)],
        }
    }

    /// `name` as the part spells it, the piece qualifiers that an
    /// operation put on it kept; `None` where it holds no mark of this
    /// instance's.
    pub(crate) fn unmarked(&self, name: &StableName) -> Option<StableName> {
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
