//! **Where a body stands, said one way** (D10 `[placement.spaces]`):
//! every body is in one space, and the world is the one the product is
//! read from. [`Stands`] is that fact in words, read off the recipe
//! ([`Doc::node_space`]) and never derived a second time: the
//! Properties, the placement editor's first row, the offers and the faults
//! that name a space and the picture's caption all say it through here.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{Doc, ProfileProgram, RecipeNodeId, Said, Sentence, Speaker, VarId};

use crate::display::SpaceToggles;

/// How many of the bodies sharing a space a line names before it counts
/// the rest.
const NAMED: usize = 3;

/// **What stands in the world, said**, here and where a fault says so
/// with no document at hand ([`Stands::within`]).
pub(crate) const IN_THE_WORLD: &str = "in the world";

/// What follows a space that is not the world.
const NOT_IN_THE_WORLD: &str = ", not in the world";

/// **Where a body stands**: a space, as its document says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stands {
    space: VarId,
    name: Sentence,
}

/// **A space's name**: as its document says it, but a `new_space()` with
/// neither name nor label by the first body placed into it
/// ([`crate::nodes::placed_into`]), as a construction's is by its
/// construction. The body is a mention, so the name reads the same where
/// no document is at hand.
fn name_of(doc: &Doc<ProfileProgram>, space: VarId) -> Sentence {
    let by = Speaker::of(doc);
    let first = doc
        .operation_of(space)
        .filter(|&node| doc.var_name(space).is_none() && doc.label(node).is_none())
        .and_then(|node| crate::nodes::placed_into(doc, node));
    match first {
        Some(first) => pncad::document::sentence!("the space of ", by.node(first)),
        None => Said(&doc.spoken_space(space), by).sentence(),
    }
}

impl Stands {
    /// The space `space` of `doc`.
    #[must_use]
    pub fn at(doc: &Doc<ProfileProgram>, space: VarId) -> Self {
        Self {
            space,
            name: name_of(doc, space),
        }
    }

    /// Where `node`'s body stands; `None` for a node that is in no space
    /// ([`Doc::node_space`]: a profile, a measure, a space itself).
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<Self> {
        doc.node_space(node).map(|space| Self::at(doc, space))
    }

    /// The space's name alone, for a control that names one among
    /// others: `the world`, `the space of Extrude 1`.
    #[must_use]
    pub fn name(&self) -> String {
        crate::nodes::said(&self.name)
    }

    /// **The space as a target**: `the world`, or `the space of Extrude
    /// 1, not the world`.
    #[must_use]
    pub fn target(&self) -> Sentence {
        let mut said = self.name.clone();
        if self.space != VarId::WORLD {
            said.append(", not the world".into());
        }
        said
    }

    /// **What stands in the space, said**: `in the world`, or `in the
    /// space of Extrude 1, not in the world`.
    #[must_use]
    pub fn within(&self) -> Sentence {
        if self.space == VarId::WORLD {
            return IN_THE_WORLD.into();
        }
        let mut said = Sentence::from("in ");
        said.append(self.name.clone());
        said.append(NOT_IN_THE_WORLD.into());
        said
    }

    /// **Where the selected body stands and what stands there with it**:
    /// `in the world`; `in its own space, not in the world`; or `in the
    /// space of Extrude 1, not in the world, with Extrude 2`. What the
    /// space is said by is not listed again; a space with a name of its
    /// own says nothing of its owner, which is listed. The world's others are not
    /// listed: every product body is there.
    #[must_use]
    pub fn line(
        &self,
        doc: &Doc<ProfileProgram>,
        toggles: &[SpaceToggles],
        node: RecipeNodeId,
    ) -> Sentence {
        if self.space == VarId::WORLD {
            return self.within();
        }
        let owner = doc
            .operation_of(self.space)
            .map(|node| crate::nodes::placed_into(doc, node).unwrap_or(node));
        let mut said = if owner == Some(node) {
            let mut said = Sentence::from("in its own space");
            said.append(NOT_IN_THE_WORLD.into());
            said
        } else {
            self.within()
        };
        let mut others = self.others(doc, toggles, node);
        if doc.var_name(self.space).is_none() {
            others.retain(|&other| Some(other) != owner);
        }
        let by = Speaker::of(doc);
        let mut listed: Vec<Sentence> = others
            .iter()
            .take(NAMED)
            .map(|&other| pncad::document::sentence!(by.node(other)))
            .collect();
        if others.len() > NAMED {
            listed.push(format!("{} more", others.len() - NAMED).into());
        }
        let last = listed.pop();
        let rest = !listed.is_empty();
        if let Some(last) = last {
            said.append(", with ".into());
            said.append(Sentence::joined(listed, ", "));
            if rest {
                said.append(" and ".into());
            }
            said.append(last);
        }
        said
    }

    /// The bodies the default picture draws in this space, `node` aside,
    /// in document order. A profile or a datum is no body.
    fn others(
        &self,
        doc: &Doc<ProfileProgram>,
        toggles: &[SpaceToggles],
        node: RecipeNodeId,
    ) -> Vec<RecipeNodeId> {
        toggles
            .iter()
            .filter(|group| group.space == Some(self.space))
            .flat_map(|group| &group.bodies)
            .filter(|body| body.drawn_by_default && body.node != node)
            .map(|body| body.node)
            .filter(|&other| doc.node(other).is_some_and(crate::world::builds_a_body))
            .collect()
    }
}

/// **Where each copy of `node` stands**: per placement copying it, in
/// document order, the placement and `the copy of Extrude 1 is in the
/// world`. The placement's name is a mention, so the line is the way to
/// it.
#[must_use]
pub fn copies(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<(RecipeNodeId, Sentence)> {
    let by = Speaker::of(doc);
    doc.placements_of(node)
        .into_iter()
        .filter_map(|copy| {
            let mut said = pncad::document::sentence!(by.node(copy), " is ");
            said.append(Stands::of(doc, copy)?.within());
            Some((copy, said))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{IN_THE_WORLD, Stands};
    use pncad::document::{Doc, VarId};

    /// The world's standing is its name's, `in` before it, as every
    /// other space's is. Reds if either is reworded alone.
    #[test]
    fn the_world_is_said_by_its_name() {
        let doc = Doc::empty_derived("world", pncad::geom_core::Tol::witness());
        let world = Stands::at(&doc, VarId::WORLD);
        assert_eq!(IN_THE_WORLD, format!("in {}", world.name()));
        assert_eq!(crate::nodes::said(&world.target()), world.name());
    }
}
