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
    Doc, Node, ProfileProgram, RecipeNodeId, Said, Sentence, SpaceIndex, SpaceOf, Speaker, VarId,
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

/// **Where a body stands**: a space, as its document says it. Its
/// `Display` is its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stands {
    space: VarId,
    name: Sentence,
    /// `name` as text over the document.
    said: String,
    /// Whether the name is a person's own.
    own: bool,
}

/// **A space's name, in its one home**: what a person called it, else
/// what stands in it ([`by_body`]). Two spaces that differ are said
/// differently, so an own name that another space reads as is followed
/// by what stands in it: `bay, the space of copy 1 of Tube 1`.
pub(crate) fn name_of(doc: &Doc<ProfileProgram>, space: VarId) -> Sentence {
    let by = Speaker::of(doc);
    let index = index_of(doc);
    let Some(of) = index.get(space) else {
        return Said(&doc.spoken_space(space), by).sentence();
    };
    // A label is its node's, so it links to it.
    let labelled = doc.operation_of(space).filter(|&node| {
        doc.node(node).is_some_and(Node::is_new_space) && doc.label(node).is_some()
    });
    let own = match labelled {
        Some(node) => Some(pncad::document::sentence!(by.node(node))),
        None => of.own.clone().map(Sentence::from),
    };
    whole(doc, own, of)
}

/// The name of the space `of`, which a person called `own`.
fn whole(doc: &Doc<ProfileProgram>, own: Option<Sentence>, of: &SpaceOf) -> Sentence {
    let Some(mut said) = own else {
        return by_body(doc, of);
    };
    if of.told {
        said.append(", ".into());
        said.append(by_body(doc, of));
    }
    said
}

/// **A space by what stands in it**: `the space of Extrude 1`, and an
/// empty one by its kind, `Space`. One of several that read alike is
/// numbered in the document's order, `space 2 of pin` and `Space 2`, as
/// two copies of one body are ([`crate::nodes::called`]).
fn by_body(doc: &Doc<ProfileProgram>, of: &SpaceOf) -> Sentence {
    let by = Speaker::of(doc);
    match (of.node, of.nth) {
        (Some(of), None) => pncad::document::sentence!("the space of ", by.node(of)),
        (Some(of), Some(nth)) => {
            pncad::document::sentence!(format!("space {nth} of "), by.node(of))
        }
        (None, None) => EMPTY.into(),
        (None, Some(nth)) => format!("{EMPTY} {nth}").into(),
    }
}

/// [`whole`] as text, which the document tells its spaces apart by.
fn whole_text(doc: &Doc<ProfileProgram>, of: &SpaceOf) -> String {
    crate::nodes::said_in(doc, &whole(doc, of.own.clone().map(Sentence::from), of))
}

/// Every space, told from the others in the viewer's words.
fn index_of(doc: &Doc<ProfileProgram>) -> std::sync::Arc<SpaceIndex> {
    doc.space_index(whole_text)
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

impl core::fmt::Display for Stands {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.said)
    }
}

impl Stands {
    /// The space `space` of `doc`.
    #[must_use]
    pub fn at(doc: &Doc<ProfileProgram>, space: VarId) -> Self {
        let name = name_of(doc, space);
        Self {
            space,
            said: crate::nodes::said_in(doc, &name),
            own: index_of(doc).get(space).is_some_and(|of| of.own.is_some()),
            name,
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
        self.said.clone()
    }

    /// [`Self::name`] as it opens a line: a person's own name as they
    /// typed it, and any other capitalised.
    #[must_use]
    pub fn heading(&self) -> String {
        if self.own {
            self.name()
        } else {
            crate::tools::capitalised(&self.said)
        }
    }

    /// The space.
    #[must_use]
    pub fn id(&self) -> VarId {
        self.space
    }

    /// [`Self::name`], what it mentions as mentions.
    #[must_use]
    pub fn sentence(&self) -> &Sentence {
        &self.name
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
    /// space of Extrude 1, not in the world, with Extrude 2`. The list
    /// leaves out a body that the space's name already says. The world's
    /// others are not listed: every product body is there.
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
        let index = index_of(doc);
        let of = index.get(self.space);
        let owner = of.and_then(|of| of.node).or(doc.operation_of(self.space));
        let mut said = if owner == Some(node) {
            let mut said = Sentence::from("in its own space");
            said.append(NOT_IN_THE_WORLD.into());
            said
        } else {
            self.within()
        };
        let mut others = self.others(doc, toggles, node);
        if of.is_none_or(|of| of.told) {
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
