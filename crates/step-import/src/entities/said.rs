//! **What a file states about a shape and the import does not read**: it
//! refuses, or it stands in the report ([`PassedOver`]).
//!
//! The test is whether what is returned would be wrong without it. A
//! representation of a part's shape that holds a surface, a tessellated
//! body or another copy, none of which the returned shape has, is a part
//! of the file's model gone missing, so it refuses. What restates a shape
//! that was read, what bounds no material (a curve, a point, an
//! annotation), and what a representation of something else holds change
//! nothing in the shape returned, so they are said. Of a kind that the
//! importer does not know neither can be said, so it is said to be unknown.
//!
//! The item decides, and not the representation's keyword alone: one
//! keyword covers both (a `GEOMETRICALLY_BOUNDED_SURFACE_SHAPE_REPRESENTATION`
//! may hold three curves and no surface). What a record is, is [`kinds`]'
//! to say, and how a product's uses are matched to placements [`uses`]'.

mod kinds;
mod uses;

pub(super) use uses::linked;

use std::collections::{BTreeMap, BTreeSet};

use self::kinds::{Item, Made, Of, references};
use super::{ContentRoots, Edge, PartBands, ReadAs, Resolver, as_identity, instance_name};
use crate::error::StepImportError;
use crate::parse::{Instance, StepFile, Value};
use crate::{PassedOver, PassedOverWhy};

/// What the shape pass and the assembly's placements made of the file.
pub(super) struct Read<'a> {
    pub(super) r: &'a Resolver<'a>,
    pub(super) file: &'a StepFile,
    pub(super) roots: &'a ContentRoots,
    pub(super) bands: &'a PartBands<'a>,
    /// The solid and wireframe records that were read.
    pub(super) shapes: &'a [u64],
    /// The assembly's placements.
    pub(super) edges: &'a [Edge],
}

/// **Refuses or reports every item, body and use of a part that the import
/// did not read** (module docs).
///
/// # Errors
///
/// [`StepImportError::UnsupportedEntity`] for an item of a shape
/// representation that states a shape which was not read,
/// [`StepImportError::Structure`] for a body that is in no representation,
/// and [`uses::matched`]'s.
pub(super) fn unread(read: &Read<'_>) -> Result<(), StepImportError> {
    let ties = uses::Ties::of(read.file, read.edges);
    let standing = Standing::of(read.edges);
    items(read, &ties, &standing)?;
    uses::matched(read, &ties, &standing)
}

/// Where the assembly's placements leave each representation's content.
struct Standing {
    /// The representations that something places.
    placed: BTreeSet<u64>,
    /// Those of them that a path of placements which move nothing leads up
    /// from: their content comes back where they have it.
    held_in_place: BTreeSet<u64>,
    /// Those that a placement on some path up from them moves.
    moved: BTreeSet<u64>,
}

impl Standing {
    fn of(edges: &[Edge]) -> Self {
        let mut into: BTreeMap<u64, Vec<&Edge>> = BTreeMap::new();
        for edge in edges {
            into.entry(edge.into).or_default().push(edge);
        }
        let placed: BTreeSet<u64> = edges.iter().map(|e| e.rep).collect();
        // Down from `left`, by the placements that `by` admits.
        let below = |mut left: Vec<u64>, by: &dyn Fn(&Edge) -> bool| {
            let mut reached = BTreeSet::new();
            while let Some(rep) = left.pop() {
                for edge in into.get(&rep).into_iter().flatten() {
                    if by(edge) && reached.insert(edge.rep) {
                        left.push(edge.rep);
                    }
                }
            }
            reached
        };
        let tops = into.keys().filter(|rep| !placed.contains(rep)).copied();
        let held_in_place = below(tops.collect(), &|e| e.map.is_none());
        let first: Vec<u64> = (edges.iter().filter(|e| e.map.is_some()))
            .map(|e| e.rep)
            .collect();
        let mut moved = below(first.clone(), &|_| true);
        moved.extend(first);
        Self {
            placed,
            held_in_place,
            moved,
        }
    }

    /// Whether some copy of `rep`'s content comes back where `rep` has it.
    fn in_place(&self, rep: u64) -> bool {
        !self.placed.contains(&rep) || self.held_in_place.contains(&rep)
    }

    /// Whether every copy of it does.
    fn all_in_place(&self, rep: u64) -> bool {
        !self.moved.contains(&rep)
    }
}

/// The levels that a restated shape may be nested: a tessellated solid, its
/// shell, its faces and their geometry are four.
// work-bound: cap — past it the item is not read as restating anything, and refuses or is said as any other
const NESTED: usize = 8;

/// Whether an item states a shape over again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Again {
    /// It does, as this says.
    Yes(PassedOverWhy),
    /// It states one that was not read.
    No,
    /// All of it that is known does, and it holds a kind that is not.
    Unknown,
}

/// What [`items`] reads the file's items against.
struct Items<'r, 'a> {
    read: &'r Read<'a>,
    ties: &'r uses::Ties,
    standing: &'r Standing,
    /// Every record that the shapes read are made of.
    held: BTreeSet<u64>,
    /// What each item asked so far came to.
    known: BTreeMap<u64, Again>,
}

impl Items<'_, '_> {
    /// The instance `id`, if the file has it.
    fn get(&self, id: u64) -> Option<&Instance> {
        self.read.file.data.get(&id)
    }

    /// **Whether the shape `id` is stated over again**: it is a record of
    /// one that was read, or a set of such faces, or a tessellation linked
    /// to one. A tessellation that is linked to none may be of anything.
    fn again(&mut self, id: u64, levels: usize) -> Again {
        if self.held.contains(&id) {
            return Again::Yes(PassedOverWhy::Restated);
        }
        if let Some(&known) = self.known.get(&id) {
            return known;
        }
        let Some((instance, kind)) = self.get(id).map(|i| (i, kinds::item(i))) else {
            return Again::No;
        };
        let parts = references(instance);
        let tessellated = matches!(
            kind,
            Some(Item::Shape(Made::Tessellated | Made::TriangulatedFace))
        );
        let of_parts = tessellated || matches!(kind, Some(Item::Set | Item::Shape(Made::OfFaces)));
        if levels == 0 || !of_parts {
            return Again::No;
        }
        // A record that comes back to itself restates nothing.
        self.known.insert(id, Again::No);
        let shape = |i: &Instance| matches!(kinds::item(i), Some(Item::Shape(_) | Item::Set));
        let linked = |part: &u64| self.held.contains(part) && self.get(*part).is_some_and(shape);
        let answer = if tessellated && parts.iter().any(linked) {
            Again::Yes(PassedOverWhy::Linked)
        } else {
            let mut all = None;
            let mut unknown = false;
            for part in parts {
                match self.get(part).map(kinds::item) {
                    Some(Some(Item::Shape(_) | Item::Set)) => {}
                    Some(Some(_)) => continue,
                    Some(None) | None => {
                        unknown = true;
                        continue;
                    }
                }
                all = match (all, self.again(part, levels - 1)) {
                    (_, Again::No) => {
                        all = Some(Again::No);
                        break;
                    }
                    (_, Again::Unknown) => {
                        unknown = true;
                        all
                    }
                    (Some(Again::Yes(PassedOverWhy::Linked)), _) => all,
                    (_, yes) => Some(yes),
                };
            }
            match all {
                Some(Again::No) => Again::No,
                _ if unknown => Again::Unknown,
                Some(yes) => yes,
                None => Again::No,
            }
        };
        self.known.insert(id, answer);
        answer
    }

    /// **The most that item `id` states**, of itself, by what a set holds
    /// or by what is mapped into it: a shape if anything there is one.
    /// `None` is a kind that is not known.
    fn states(&self, id: u64) -> Option<Item> {
        let mut seen = BTreeSet::from([id]);
        let mut left = vec![id];
        let (mut most, mut unknown) = (Item::NoPlace, false);
        while let Some(id) = left.pop() {
            let Some(instance) = self.get(id) else {
                unknown = true;
                continue;
            };
            let below = match kinds::item(instance) {
                Some(Item::Shape(made)) => return Some(Item::Shape(made)),
                Some(Item::Set) => references(instance),
                Some(Item::Copy) => match self.mapped(id, instance) {
                    Some(copy) if self.read.roots.reps.contains_key(&copy.source) => {
                        return Some(Item::Shape(Made::Solid));
                    }
                    copy => {
                        let items = copy
                            .and_then(|copy| self.get(copy.source))
                            .and_then(|i| kinds::representation(self.read.file, i));
                        let Some(items) = items else {
                            unknown = true;
                            continue;
                        };
                        items
                    }
                },
                Some(plain) => {
                    most = most.max(plain);
                    continue;
                }
                None => {
                    unknown = true;
                    continue;
                }
            };
            left.extend(below.into_iter().filter(|&part| seen.insert(part)));
        }
        (!unknown).then_some(most)
    }

    /// What the `MAPPED_ITEM` `id` maps and onto what, if its records and
    /// its map's say so.
    fn mapped(&self, id: u64, instance: &Instance) -> Option<Mapped> {
        let (map, target) = instance.records.iter().find_map(|(kw, args)| {
            match (kw.as_str(), args.as_slice()) {
                ("MAPPED_ITEM", [.., Value::Ref(map), Value::Ref(target)]) => Some((*map, *target)),
                _ => None,
            }
        })?;
        // A subtype of the map begins as the map does.
        (self.get(map)?.records.iter()).find_map(|(_, args)| match args.as_slice() {
            [Value::Ref(origin), Value::Ref(source), ..] => Some(Mapped {
                id,
                origin: *origin,
                source: *source,
                target,
            }),
            _ => None,
        })
    }

    /// **Whether `copy`, an item of the shape representation `into`, puts
    /// the shape that it maps where the shape returned has it already**:
    /// the map moves nothing, and either the two representations are tied as
    /// one shape in one frame, or the assembly leaves a copy of the one, and
    /// every copy of the other, where it is.
    fn lies_on_itself(&self, copy: &Mapped, into: u64) -> Result<bool, StepImportError> {
        let r = self.read.r;
        for frame in [copy.origin, copy.target] {
            let instance = r.instance(copy.id, frame)?;
            if !matches!(instance.records.as_slice(), [(kw, _)] if kw == "AXIS2_PLACEMENT_3D") {
                return Ok(false);
            }
        }
        let band = self.read.bands.of_placed(copy.source)?;
        let (from, onto) = ((copy.source, copy.origin), (into, copy.target));
        let motion = r.placed_pair(copy.id, from, onto, band)?;
        Ok(as_identity(&motion, band).0
            && (self.ties.tied(copy.source, into)
                || (self.standing.in_place(copy.source) && self.standing.all_in_place(into))))
    }

    /// **Why nothing is known to be wrong without item `id` of the shape
    /// representation `rep`**, or `None` where the shape returned lacks it.
    fn in_a_shape(&mut self, rep: u64, id: u64) -> Result<Option<PassedOverWhy>, StepImportError> {
        Ok(match self.states(id) {
            None => match self.again(id, NESTED) {
                Again::Yes(why) => Some(why),
                Again::No | Again::Unknown => Some(PassedOverWhy::Unknown),
            },
            Some(Item::Shape(_)) => {
                let copy = self.get(id).and_then(|i| match kinds::item(i) {
                    Some(Item::Copy) => self.mapped(id, i),
                    _ => None,
                });
                if let Some(copy) = copy {
                    // What it maps is itself judged where its own
                    // representation holds it.
                    return Ok(self
                        .lies_on_itself(&copy, rep)?
                        .then_some(PassedOverWhy::Restated));
                }
                match self.again(id, NESTED) {
                    Again::Yes(why) => Some(why),
                    Again::Unknown => Some(PassedOverWhy::Unknown),
                    Again::No => None,
                }
            }
            Some(_) => Some(PassedOverWhy::NoMaterial),
        })
    }

    /// Why item `id` of a representation that is of no part's shape changes
    /// nothing: `other` where it is a shape of its own, or not known.
    fn elsewhere(&mut self, id: u64, other: PassedOverWhy) -> PassedOverWhy {
        match self.get(id).and_then(kinds::item) {
            Some(Item::NoPlace | Item::NoMaterial) => PassedOverWhy::NoMaterial,
            Some(Item::Copy) | None => other,
            Some(Item::Set | Item::Shape(_)) => match (self.again(id, NESTED), self.states(id)) {
                (Again::Yes(why), _) => why,
                (_, Some(Item::NoMaterial | Item::NoPlace)) => PassedOverWhy::NoMaterial,
                _ => other,
            },
        }
    }
}

/// A `MAPPED_ITEM`: representation `source`, its frame `origin` put onto
/// `target`.
struct Mapped {
    id: u64,
    origin: u64,
    source: u64,
    target: u64,
}

/// Every item that the file states in a representation which the shape pass
/// does not read, and every body that no representation holds.
fn items(read: &Read<'_>, ties: &uses::Ties, standing: &Standing) -> Result<(), StepImportError> {
    let Read { r, file, .. } = *read;
    let mut items = Items {
        read,
        ties,
        standing,
        held: reach(file, read.shapes.iter().copied()),
        known: BTreeMap::new(),
    };
    let stated = stated(file);
    let mut said = BTreeSet::new();
    let mut say = |id: u64, instance: &Instance, representation, why| {
        // Once, though two representations hold it.
        if said.insert(id) {
            r.pass_over(PassedOver {
                id,
                keyword: instance_name(&instance.records),
                representation,
                why,
            });
        }
    };
    for (&rep, instance) in &file.data {
        let Some(held) = kinds::representation(file, instance) else {
            continue;
        };
        let of = kinds::of(instance);
        // The shape pass refused each item of these that it could not read.
        if ReadAs::of(instance).is_some() || of == Some(Of::Pcurve) {
            continue;
        }
        let (mut told, mut incomplete) = (Vec::new(), false);
        for id in held {
            let named = match (file.data.get(&id), of) {
                (Some(named), _) => named,
                // Only a part's shape has to have all that it names.
                (None, Some(Of::Shape)) => r.instance(rep, id)?,
                (None, _) => {
                    incomplete = true;
                    continue;
                }
            };
            if kinds::item(named) == Some(Item::NoPlace) {
                continue;
            }
            let why = match of {
                Some(Of::Shape) => items.in_a_shape(rep, id)?.ok_or_else(|| {
                    StepImportError::UnsupportedEntity {
                        id,
                        keyword: instance_name(&named.records),
                    }
                })?,
                Some(Of::SomethingElse | Of::Pcurve) => {
                    items.elsewhere(id, PassedOverWhy::NotThePartsShape)
                }
                None => items.elsewhere(id, PassedOverWhy::Unknown),
            };
            told.push((id, named, why));
        }
        if incomplete || (of.is_none() && !told.is_empty()) {
            say(rep, instance, None, PassedOverWhy::Unknown);
        }
        for (id, named, why) in told {
            say(id, named, Some(rep), why);
        }
    }
    for (id, instance, why) in unheld(&mut items, &stated)? {
        say(id, instance, None, why);
    }
    Ok(())
}

/// Every record that an item of some representation is made of. A style is
/// of the thing it styles, and does not state it.
pub(super) fn stated(file: &StepFile) -> BTreeSet<u64> {
    let held = (file.data.values()).filter_map(|i| kinds::representation(file, i));
    reach(
        file,
        held.flatten().filter(|id| {
            (file.data.get(id)).is_some_and(|i| kinds::item(i) != Some(Item::NoPlace))
        }),
    )
}

/// The shapes that no representation holds, each the largest that it is
/// part of, and why the shape returned is not wrong without it. A surface or
/// a face alone encloses nothing, and is said; what is made of faces that
/// were not read is a body or a sheet.
///
/// # Errors
///
/// [`StepImportError::Structure`] for such a body or sheet.
fn unheld<'a>(
    items: &mut Items<'_, 'a>,
    stated: &BTreeSet<u64>,
) -> Result<Vec<(u64, &'a Instance, PassedOverWhy)>, StepImportError> {
    let mut loose: BTreeMap<u64, (&'a Instance, Made)> = BTreeMap::new();
    for (&id, instance) in &items.read.file.data {
        if let Some(Item::Shape(made)) = kinds::item(instance)
            && !items.held.contains(&id)
            && !stated.contains(&id)
        {
            loose.insert(id, (instance, made));
        }
    }
    let within: BTreeSet<u64> = (loose.values())
        .flat_map(|(instance, _)| references(instance))
        .collect();
    let mut said = Vec::new();
    for (id, (instance, made)) in loose {
        if within.contains(&id) {
            continue;
        }
        let why = match (made, items.again(id, NESTED)) {
            (Made::Surface | Made::Face, _) => PassedOverWhy::Unheld,
            (_, Again::Yes(why)) => why,
            (Made::TriangulatedFace, _) => PassedOverWhy::Unheld,
            (_, Again::Unknown) => PassedOverWhy::Unknown,
            (_, Again::No) => {
                return Err(StepImportError::Structure {
                    id,
                    what: "a body or a sheet that no representation holds — refusing rather \
                           than guessing whether it is model content",
                });
            }
        };
        said.push((id, instance, why));
    }
    Ok(said)
}

/// Every record that `from` leads to, itself included.
fn reach(file: &StepFile, from: impl IntoIterator<Item = u64>) -> BTreeSet<u64> {
    let mut reached = BTreeSet::new();
    let mut left: Vec<u64> = from.into_iter().collect();
    while let Some(id) = left.pop() {
        if reached.insert(id)
            && let Some(instance) = file.data.get(&id)
        {
            left.extend(references(instance));
        }
    }
    reached
}
