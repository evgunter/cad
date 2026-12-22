//! **Where a body stands, said one way** (D10 `[placement.spaces]`):
//! every body is in one space, and the world is the one the product is
//! read from. [`Stands`] is that fact in words, read off the recipe
//! ([`Doc::node_space`]) and never derived a second time: the
//! Properties, the placement editor's first row, the offers that name a
//! space and the picture's caption all say it through here.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{Doc, ProfileProgram, RecipeNodeId, Said, Sentence, Speaker, VarId};

use crate::display::SpaceToggles;

/// How many of the bodies sharing a space a line names before it counts
/// the rest.
const NAMED: usize = 3;

/// **Where a body stands**: a space, as its document says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stands {
    space: VarId,
    name: Sentence,
}

impl Stands {
    /// The space `space` of `doc`.
    #[must_use]
    pub fn at(doc: &Doc<ProfileProgram>, space: VarId) -> Self {
        Self {
            space,
            name: Said(&doc.spoken_space(space), Speaker::of(doc)).sentence(),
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
        crate::tree::said(&self.name)
    }

    /// **The space, and that it is not the world where it is not**: `the
    /// world`, or `the space of Extrude 1, not the world`.
    #[must_use]
    pub fn said(&self) -> Sentence {
        let mut said = self.name.clone();
        if self.space != VarId::WORLD {
            said.append(", not the world".into());
        }
        said
    }

    /// **Where the selected body stands and what stands there with it**:
    /// `in the world`, or `in the space of Extrude 1, not the world,
    /// with Extrude 1`. The world's others are not listed: every product
    /// body is there.
    #[must_use]
    pub fn line(
        &self,
        doc: &Doc<ProfileProgram>,
        toggles: &[SpaceToggles],
        node: RecipeNodeId,
    ) -> Sentence {
        let mut said = Sentence::from("in ");
        said.append(self.said());
        if self.space == VarId::WORLD {
            return said;
        }
        let others = self.others(doc, toggles, node);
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
            let mut said = pncad::document::sentence!(by.node(copy), " is in ");
            said.append(Stands::of(doc, copy)?.said());
            Some((copy, said))
        })
        .collect()
}
