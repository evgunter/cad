//! **Where a body stands, said one way** (D10 `[placement.spaces]`):
//! every body is in one space, and the world is the one the product is
//! read from. [`Stands`] is that fact in words, read off the recipe
//! ([`Doc::node_space`]) and never derived a second time: the
//! Properties, the placement editor's first row, the offers and the faults
//! that name a space and the picture's caption all say it through here.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::BTreeMap;

use pncad::document::{
    Doc, ProfileProgram, RecipeNodeId, Said, Sentence, SpaceIndex, Speaker, VarId,
};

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

/// **A space's name, in its one home**: a space with neither name nor
/// label is said by what stands in it, `the space of
/// Extrude 1`, and an empty one by its kind, `Space`. Two that would read
/// alike are numbered in the document's order, `space 2 of pin` and
/// `Space 2`, as two copies of one body are ([`crate::nodes::called`]).
/// What stands in it is a mention, so the name reads the same where no
/// document is at hand. Any other space reads as its document says it.
pub(crate) fn name_of(doc: &Doc<ProfileProgram>, space: VarId) -> Sentence {
    let by = Speaker::of(doc);
    let index = index_of(doc);
    match index.get(space).filter(|of| of.unnamed) {
        None => Said(&doc.spoken_space(space), by).sentence(),
        Some(of) => match (of.node, of.nth) {
            (Some(of), None) => pncad::document::sentence!("the space of ", by.node(of)),
            (Some(of), Some(nth)) => {
                pncad::document::sentence!(format!("space {nth} of "), by.node(of))
            }
            (None, None) => EMPTY.into(),
            (None, Some(nth)) => format!("{EMPTY} {nth}").into(),
        },
    }
}

/// Every space by what stands in it, in the viewer's words.
fn index_of(doc: &Doc<ProfileProgram>) -> std::sync::Arc<SpaceIndex> {
    doc.space_index(crate::nodes::name_of)
}

/// **The label of the placement editor's one button for the rows a
/// target change leaves behind**: how many read `space`, which it leaves.
pub(crate) fn remove_readers(doc: &Doc<ProfileProgram>, reading: usize, space: VarId) -> String {
    let read = if reading == 1 { "reads" } else { "read" };
    format!(
        "remove the {reading} that {read} {}",
        Stands::at(doc, space).name()
    )
}

/// An empty space's kind, said.
const EMPTY: &str = "Space";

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
            .map(|node| (index_of(doc).get(self.space).and_then(|of| of.node)).unwrap_or(node));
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
        if !listed.is_empty() {
            said.append(", with ".into());
            said.append(crate::nodes::listed_sentences(listed));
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
    // A space's name is told from every other's, so each space is named
    // once, however many of the copies stand in it.
    let mut within: BTreeMap<VarId, Sentence> = BTreeMap::new();
    doc.read_index()
        .placements_of(node)
        .iter()
        .filter_map(|&copy| {
            let space = doc.node_space(copy)?;
            let stands = within
                .entry(space)
                .or_insert_with(|| Stands::at(doc, space).within());
            let mut said = pncad::document::sentence!(by.node(copy), " is ");
            said.append(stands.clone());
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
