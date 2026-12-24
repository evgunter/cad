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

use pncad::document::{Doc, Node, ProfileProgram, RecipeNodeId, Said, Sentence, Speaker, VarId};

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
/// label is said by what stands in it ([`unnamed`]), `the space of
/// Extrude 1`, and an empty one by its kind, `Space`. Two that would read
/// alike are numbered in the document's order, `space 2 of pin` and
/// `Space 2`, as two copies of one body are ([`crate::nodes::called`]).
/// What stands in it is a mention, so the name reads the same where no
/// document is at hand. Any other space reads as its document says it.
pub(crate) fn name_of(doc: &Doc<ProfileProgram>, space: VarId) -> Sentence {
    let by = Speaker::of(doc);
    let spoken = || Said(&doc.spoken_space(space), by).sentence();
    if space == VarId::WORLD || doc.var_name(space).is_some() {
        return spoken();
    }
    let unnamed = unnamed(doc);
    let Some(&(_, of)) = unnamed.iter().find(|(at, _)| *at == space) else {
        return spoken();
    };
    let said = |of: Option<RecipeNodeId>| of.map(|node| crate::nodes::name_of(doc, node));
    let own = said(of);
    let alike: Vec<VarId> = (unnamed.iter())
        .filter(|(_, of)| said(*of) == own)
        .map(|&(at, _)| at)
        .collect();
    let nth = (alike.iter().position(|&at| at == space))
        .filter(|_| alike.len() > 1)
        .map(|at| at + 1);
    match (of, nth) {
        (Some(of), None) => pncad::document::sentence!("the space of ", by.node(of)),
        (Some(of), Some(nth)) => {
            pncad::document::sentence!(format!("space {nth} of "), by.node(of))
        }
        (None, None) => EMPTY.into(),
        (None, Some(nth)) => format!("{EMPTY} {nth}").into(),
    }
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

/// **The spaces with neither name nor label, in the document's order**,
/// each with what stands in it: a construction's its construction, and a
/// `new_space()` the first body placed into it, `None` for one that is
/// empty.
fn unnamed(doc: &Doc<ProfileProgram>) -> Vec<(VarId, Option<RecipeNodeId>)> {
    let standing = doc.spaces();
    doc.ids()
        .into_iter()
        .filter_map(|node| {
            if !doc.node(node).is_some_and(Node::is_new_space) {
                let own = *standing.get(&node)?;
                return (doc.operation_of(own) == Some(node)).then_some((own, Some(node)));
            }
            let space = doc.outputs(node).first().copied()?;
            (doc.label(node).is_none()).then(|| (space, first_placed(doc, &standing, space)))
        })
        .filter(|&(space, _)| doc.var_name(space).is_none())
        .collect()
}

/// **The first body placed into `space`**, in the document's order, each
/// standing as `standing` says ([`Doc::spaces`]); `None` where none is.
fn first_placed(
    doc: &Doc<ProfileProgram>,
    standing: &BTreeMap<RecipeNodeId, VarId>,
    space: VarId,
) -> Option<RecipeNodeId> {
    doc.copies()
        .into_iter()
        .find(|copy| standing.get(copy) == Some(&space))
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
        let owner = doc.operation_of(self.space).map(|node| {
            let made = doc.node(node).is_some_and(Node::is_new_space);
            made.then(|| first_placed(doc, &doc.spaces(), self.space))
                .flatten()
                .unwrap_or(node)
        });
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
