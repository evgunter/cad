//! **What a file states about a shape and the import does not read**: it
//! refuses, or it stands in the report ([`PassedOver`]).
//!
//! The test is whether what is returned would be wrong without it. A
//! representation of a part's shape that holds a surface, a tessellated
//! body or another copy, none of which the returned shape has, is a part
//! of the file's model gone missing, so it refuses. What restates a shape
//! that was read, what bounds no material (a curve, a point, an
//! annotation), and what a representation of something else holds change
//! nothing in the shape returned, so they are said.
//!
//! The item decides, and not the representation's keyword alone: one
//! keyword covers both (a `GEOMETRICALLY_BOUNDED_SURFACE_SHAPE_REPRESENTATION`
//! may hold three curves and no surface).

use std::collections::{BTreeMap, BTreeSet};

use super::{
    ContentRoots, Edge, PartBands, Representation, Resolver, SolidKeyword, as_real, as_ref,
    instance_name,
};
use crate::error::StepImportError;
use crate::parse::{Instance, StepFile, Value};
use crate::{PassedOver, PassedOverWhy};

/// Whether some record of `instance` has a keyword that `is` answers for.
fn any(instance: &Instance, is: impl Fn(&str) -> bool) -> bool {
    instance.records.iter().any(|(kw, _)| is(kw))
}

/// The instances that `instance`'s records reference.
fn references(instance: &Instance) -> Vec<u64> {
    let mut out = Vec::new();
    let mut values: Vec<&Value> = instance.records.iter().flat_map(|(_, args)| args).collect();
    while let Some(value) = values.pop() {
        match value {
            Value::Ref(id) => out.push(*id),
            Value::List(inner) | Value::Typed(_, inner) => values.extend(inner),
            _ => {}
        }
    }
    out
}

/// Whether `kw` states nothing about where a shape is: a frame, a style,
/// or a value of a property.
fn no_shape(kw: &str) -> bool {
    kw.starts_with("AXIS")
        || matches!(kw, "STYLED_ITEM" | "OVER_RIDING_STYLED_ITEM")
        || kw.ends_with("REPRESENTATION_ITEM")
}

/// Whether `kw` states a curve, a point or an annotation: it is somewhere,
/// and bounds no material.
fn no_material(kw: &str) -> bool {
    matches!(
        kw,
        "CARTESIAN_POINT"
            | "POINT_ON_CURVE"
            | "POINT_ON_SURFACE"
            | "VERTEX_POINT"
            | "LINE"
            | "POLYLINE"
            | "CIRCLE"
            | "ELLIPSE"
            | "PARABOLA"
            | "HYPERBOLA"
            | "EDGE_CURVE"
            | "TRIMMED_CURVE"
            | "COMPOSITE_CURVE"
            | "SURFACE_CURVE"
            | "SEAM_CURVE"
            | "INTERSECTION_CURVE"
            | "OFFSET_CURVE_3D"
            | "B_SPLINE_CURVE"
            | "B_SPLINE_CURVE_WITH_KNOTS"
            | "BEZIER_CURVE"
            | "UNIFORM_CURVE"
            | "QUASI_UNIFORM_CURVE"
            | "GEOMETRIC_CURVE_SET"
            | "EDGE_BASED_WIREFRAME_MODEL"
            | "SHELL_BASED_WIREFRAME_MODEL"
            | "TESSELLATED_CURVE_SET"
            | "TESSELLATED_POINT_SET"
            | "TEXT_LITERAL"
            | "COMPOSITE_TEXT"
            | "LEADER_DIRECTED_CALLOUT"
            | "DRAUGHTING_CALLOUT"
    ) || kw.starts_with("ANNOTATION_")
        || kw.ends_with("_ANNOTATION_OCCURRENCE")
        || kw.starts_with("CAMERA_MODEL")
}

/// Whether `kw` states a body or a sheet whole, which a part's shape could
/// be.
fn body(kw: &str) -> bool {
    SolidKeyword::of(kw).is_some()
        || matches!(
            kw,
            "SHELL_BASED_SURFACE_MODEL"
                | "FACE_BASED_SURFACE_MODEL"
                | "FACETED_BREP"
                | "EXTRUDED_AREA_SOLID"
                | "REVOLVED_AREA_SOLID"
                | "EXTRUDED_FACE_SOLID"
                | "REVOLVED_FACE_SOLID"
                | "SWEPT_DISK_SOLID"
                | "CSG_SOLID"
                | "TESSELLATED_SOLID"
                | "TESSELLATED_SHELL"
        )
}

/// Whether `kw` states a set of faces and nothing more of its own.
fn made_of_faces(kw: &str) -> bool {
    matches!(
        kw,
        "SHELL_BASED_SURFACE_MODEL"
            | "FACE_BASED_SURFACE_MODEL"
            | "CONNECTED_FACE_SET"
            | "OPEN_SHELL"
            | "CLOSED_SHELL"
            | "ORIENTED_OPEN_SHELL"
            | "ORIENTED_CLOSED_SHELL"
    )
}

/// Whether `instance` is a representation of a shape, by its keywords.
fn of_a_shape(instance: &Instance) -> bool {
    any(instance, |kw| {
        kw.ends_with("SHAPE_REPRESENTATION") || kw == "SHAPE_REPRESENTATION_WITH_PARAMETERS"
    })
}

/// Whether [`super::resolve_shape`] reads the representation `instance`,
/// refusing each of its items that it cannot.
fn is_read(instance: &Instance) -> bool {
    matches!(
        instance.records.as_slice(),
        [(kw, _)] if matches!(
            kw.as_str(),
            "ADVANCED_BREP_SHAPE_REPRESENTATION"
                | "SHAPE_REPRESENTATION"
                | "GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION"
        )
    )
}

/// The levels that a restated shape may be nested: a tessellated solid, its
/// shell, its faces and their geometry are four.
// work-bound: cap — past it the item is not read as restating anything, and refuses or is said as any other
const NESTED: usize = 8;

/// What [`unread`] reads the file's items against.
struct Items<'r, 'a> {
    r: &'r Resolver<'a>,
    file: &'a StepFile,
    roots: &'r ContentRoots,
    /// Every record that the shapes read are made of.
    held: BTreeSet<u64>,
    /// Whether an item restates a shape that was read.
    restated: BTreeMap<u64, bool>,
}

impl Items<'_, '_> {
    /// **Whether item `id` states a shape over again**: it is a record of
    /// one that was read, or a set of such faces, or a tessellation linked
    /// to one. A tessellation that is linked to none may be of anything.
    fn restates(&mut self, id: u64, levels: usize) -> bool {
        if self.held.contains(&id) {
            return true;
        }
        if let Some(&known) = self.restated.get(&id) {
            return known;
        }
        let Some(instance) = self.file.data.get(&id) else {
            return false;
        };
        if levels == 0 {
            return false;
        }
        // A record that comes back to itself restates nothing.
        self.restated.insert(id, false);
        let mut parts = references(instance);
        let tessellated = |i: &Instance| {
            any(i, |kw| {
                kw.contains("TESSELLATED") || kw.contains("TRIANGULATED")
            })
        };
        let answer = if tessellated(instance) {
            if parts.iter().any(|part| self.held.contains(part)) {
                true
            } else {
                parts.retain(|part| self.file.data.get(part).is_some_and(tessellated));
                !parts.is_empty() && parts.iter().all(|&part| self.restates(part, levels - 1))
            }
        } else {
            any(instance, made_of_faces)
                && !parts.is_empty()
                && parts.iter().all(|&part| self.restates(part, levels - 1))
        };
        self.restated.insert(id, answer);
        answer
    }

    /// Whether representation `rep` states a shape, itself or by what is
    /// mapped into it.
    fn states_a_shape(&self, from: u64, rep: u64) -> Result<bool, StepImportError> {
        let mut seen = BTreeSet::from([rep]);
        let mut left = vec![rep];
        while let Some(rep) = left.pop() {
            if self.roots.reps.contains_key(&rep) {
                return Ok(true);
            }
            for &item in &self.r.representation(from, rep)?.items {
                let instance = self.r.instance(rep, item)?;
                if let Some((_, [_, map])) = mapped(instance) {
                    let (_, source) = self.map_of(item, *map)?;
                    if seen.insert(source) {
                        left.push(source);
                    }
                } else if !any(instance, |kw| no_shape(kw) || no_material(kw)) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The `REPRESENTATION_MAP` that item `id` names: its origin and the
    /// representation that it maps.
    fn map_of(&self, id: u64, map: u64) -> Result<(u64, u64), StepImportError> {
        let expected = "REPRESENTATION_MAP(#origin, #representation)";
        let [origin, source] = self.r.simple(id, map, "REPRESENTATION_MAP")? else {
            return Err(StepImportError::MalformedRecord { id: map, expected });
        };
        Ok((
            as_ref(map, origin, expected)?,
            as_ref(map, source, expected)?,
        ))
    }

    /// **Why the `MAPPED_ITEM` `id` of representation `into` changes
    /// nothing**, if it does not: it maps no shape, or it maps one onto
    /// itself. Anywhere else it is one more copy.
    fn mapped_changes_nothing(
        &self,
        id: u64,
        [target, map]: [u64; 2],
        into: u64,
        bands: &PartBands<'_>,
    ) -> Result<Option<PassedOverWhy>, StepImportError> {
        let (origin, source) = self.map_of(id, map)?;
        if !self.states_a_shape(id, source)? {
            return Ok(Some(PassedOverWhy::NoMaterial));
        }
        for frame in [origin, target] {
            if !any(self.r.instance(id, frame)?, |kw| kw == "AXIS2_PLACEMENT_3D") {
                return Ok(None);
            }
        }
        // A mapped sheet or tessellation is itself judged where its own
        // representation holds it.
        let band = bands.of_placed(source)?;
        let (_, identity, _) = self
            .r
            .placed_pair(id, (source, origin), (into, target), band)?;
        Ok(identity.then_some(PassedOverWhy::Restated))
    }
}

/// A `MAPPED_ITEM`'s record: its target and its map.
fn mapped(instance: &Instance) -> Option<(&str, [&u64; 2])> {
    instance
        .records
        .iter()
        .find_map(|(kw, args)| match (kw.as_str(), args.as_slice()) {
            ("MAPPED_ITEM", [.., Value::Ref(map), Value::Ref(target)]) => {
                Some((kw.as_str(), [target, map]))
            }
            _ => None,
        })
}

/// **Every item that the file states in a representation which the shape
/// pass does not read, and every body that no representation holds**:
/// refused where the shape returned lacks it, and otherwise put on the
/// resolver's report, once each. `shapes` are the solid and wireframe
/// records that were read.
///
/// # Errors
///
/// [`StepImportError::UnsupportedEntity`] for an item of a shape
/// representation that states a shape which was not read, and
/// [`StepImportError::Structure`] for a body that is in no representation.
pub(super) fn unread(
    r: &Resolver<'_>,
    file: &StepFile,
    roots: &ContentRoots,
    bands: &PartBands<'_>,
    shapes: impl IntoIterator<Item = u64>,
) -> Result<(), StepImportError> {
    let mut items = Items {
        r,
        file,
        roots,
        held: BTreeSet::new(),
        restated: BTreeMap::new(),
    };
    reach(file, shapes, &mut items.held);
    let mut stated = BTreeSet::new();
    let mut said = BTreeSet::new();
    for (&rep, instance) in &file.data {
        if is_read(instance) || any(instance, |kw| kw == "DEFINITIONAL_REPRESENTATION") {
            continue;
        }
        let Some(held) = representation(r, rep, instance) else {
            continue;
        };
        let shape = of_a_shape(instance);
        for &item in &held.items {
            let named = r.instance(rep, item)?;
            if any(named, no_shape) {
                continue;
            }
            let why = if let Some((_, [&target, &map])) = mapped(named) {
                items.mapped_changes_nothing(item, [target, map], rep, bands)?
            } else if any(named, no_material) || of_no_material(file, named) {
                Some(PassedOverWhy::NoMaterial)
            } else {
                items
                    .restates(item, NESTED)
                    .then_some(PassedOverWhy::Restated)
            };
            let why = match why {
                Some(why) => why,
                None if shape => {
                    return Err(StepImportError::UnsupportedEntity {
                        id: item,
                        keyword: instance_name(&named.records),
                    });
                }
                None => PassedOverWhy::NotThePartsShape,
            };
            reach(file, [item], &mut stated);
            if said.insert(item) {
                r.pass_over(PassedOver {
                    id: item,
                    keyword: instance_name(&named.records),
                    representation: Some(rep),
                    why,
                });
            }
        }
    }
    let orphan = file.data.iter().find(|&(id, instance)| {
        any(instance, body) && !items.held.contains(id) && !stated.contains(id)
    });
    if let Some((&id, _)) = orphan {
        return Err(StepImportError::Structure {
            id,
            what: "a body or a sheet that no representation holds — refusing rather than \
                   guessing whether it is model content",
        });
    }
    Ok(())
}

/// A representation the shape pass does not read. One whose items are unset
/// states none, and a record that only shares the ending is no
/// representation.
fn representation(
    r: &Resolver<'_>,
    id: u64,
    instance: &Instance,
) -> Option<std::rc::Rc<Representation>> {
    any(instance, |kw| {
        kw.ends_with("REPRESENTATION") || kw == "SHAPE_REPRESENTATION_WITH_PARAMETERS"
    })
    .then(|| r.representation(id, id).ok())
    .flatten()
}

/// Whether `instance` is a set of curves and points alone.
fn of_no_material(file: &StepFile, instance: &Instance) -> bool {
    let parts = references(instance);
    any(instance, |kw| {
        matches!(kw, "GEOMETRIC_SET" | "TESSELLATED_GEOMETRIC_SET")
    }) && parts
        .iter()
        .all(|part| file.data.get(part).is_some_and(|i| any(i, no_material)))
}

/// Adds to `reached` every record that `from` leads to, itself included.
fn reach(file: &StepFile, from: impl IntoIterator<Item = u64>, reached: &mut BTreeSet<u64>) {
    let mut left: Vec<u64> = from.into_iter().collect();
    while let Some(id) = left.pop() {
        if reached.insert(id)
            && let Some(instance) = file.data.get(&id)
        {
            left.extend(references(instance));
        }
    }
}

/// **Every use of a part has to have a place**: an occurrence that no
/// placement is stated for refuses where its part is used more than once,
/// since the shape returned has too few of them, and is said where that is
/// the part's one use, which is returned where the part itself states it.
///
/// `named` is the occurrence of each relationship that a file links to one.
/// The link is description, so a placement that is only not linked still
/// counts: it answers for one use of the part that it places.
///
/// An occurrence is as many uses as the quantity that it states
/// ([`quantity`]), and one where it states none. A
/// `SPECIFIED_HIGHER_USAGE_OCCURRENCE` is none: it picks one use out of a
/// sub-assembly, by the occurrence of the sub-assembly and the one in it,
/// and both are counted already. A placement of its own would move that
/// one use from where the other two put it, which is no more copies, so it
/// refuses.
///
/// # Errors
///
/// [`StepImportError::UsesUnplaced`], and what [`quantity`] and a placed
/// higher usage refuse as.
pub(super) fn occurrences(
    r: &Resolver<'_>,
    file: &StepFile,
    roots: &ContentRoots,
    edges: &[Edge],
    named: &BTreeMap<u64, u64>,
) -> Result<(), StepImportError> {
    // What the file's records say, as they stand: a record of another form
    // links nothing.
    let mut uses: BTreeMap<u64, Vec<(u64, Option<u64>)>> = BTreeMap::new();
    let mut parts_of: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    let mut shape_of: BTreeMap<u64, u64> = BTreeMap::new();
    let mut shown: Vec<(u64, u64)> = Vec::new();
    let mut equated: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    let mut linked: Vec<(u64, u64)> = Vec::new();
    for (&id, instance) in &file.data {
        let occurrence = any(instance, |kw| {
            matches!(kw, "NEXT_ASSEMBLY_USAGE_OCCURRENCE" | QUANTIFIED)
        });
        // Its last attribute, whether the record is simple or complex.
        let stated =
            instance
                .records
                .iter()
                .find_map(|(kw, args)| match (kw.as_str(), args.last()) {
                    (QUANTIFIED, Some(Value::Ref(quantity))) => Some(*quantity),
                    _ => None,
                });
        let moved = any(instance, |kw| {
            kw == "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION"
        });
        for (kw, args) in &instance.records {
            match (kw.as_str(), args.as_slice()) {
                (
                    "NEXT_ASSEMBLY_USAGE_OCCURRENCE"
                    | "PRODUCT_DEFINITION_RELATIONSHIP"
                    | QUANTIFIED,
                    [_, _, _, Value::Ref(whole), Value::Ref(part), ..],
                ) if occurrence => {
                    uses.entry(*part).or_default().push((id, stated));
                    parts_of.entry(*whole).or_default().push(*part);
                }
                ("PRODUCT_DEFINITION_SHAPE", [_, _, Value::Ref(of)]) => {
                    shape_of.insert(id, *of);
                }
                ("SHAPE_DEFINITION_REPRESENTATION", [Value::Ref(shape), Value::Ref(rep)]) => {
                    shown.push((*shape, *rep));
                }
                (
                    "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION",
                    [Value::Ref(relationship), Value::Ref(shape)],
                ) => {
                    linked.push((*relationship, *shape));
                }
                (
                    "SHAPE_REPRESENTATION_RELATIONSHIP" | "REPRESENTATION_RELATIONSHIP",
                    [_, _, Value::Ref(one), Value::Ref(other)],
                ) if !moved => {
                    equated.entry(*one).or_default().push(*other);
                    equated.entry(*other).or_default().push(*one);
                }
                _ => {}
            }
        }
    }
    let moves: BTreeSet<u64> = edges.iter().map(|e| e.id).collect();
    for (relationship, shape) in linked {
        let of = shape_of.get(&shape).and_then(|of| file.data.get(of));
        if moves.contains(&relationship)
            && of.is_some_and(|i| any(i, |kw| kw == "SPECIFIED_HIGHER_USAGE_OCCURRENCE"))
        {
            return Err(StepImportError::Structure {
                id: relationship,
                what: "a placement of one use of a part within a sub-assembly, which the \
                       sub-assembly's own placements put somewhere already — it moves that \
                       use and adds none, which this importer does not read",
            });
        }
    }
    if uses.is_empty() {
        return Ok(());
    }
    let mut reps_of: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();
    for (shape, rep) in shown {
        let Some(&part) = shape_of.get(&shape) else {
            continue;
        };
        let reps = reps_of.entry(part).or_default();
        let mut left = vec![rep];
        while let Some(rep) = left.pop() {
            if reps.insert(rep) {
                left.extend(equated.get(&rep).into_iter().flatten());
            }
        }
    }
    let mut placed: BTreeMap<u64, usize> = BTreeMap::new();
    let mut unmoved = BTreeSet::new();
    for (relationship, occurrence) in named {
        if moves.contains(relationship) {
            *placed.entry(*occurrence).or_default() += 1;
        } else {
            unmoved.insert(*occurrence);
        }
    }
    let mut unlinked: BTreeMap<u64, usize> = BTreeMap::new();
    for edge in edges.iter().filter(|e| !named.contains_key(&e.id)) {
        *unlinked.entry(edge.rep).or_default() += 1;
    }
    for (&part, uses) in &uses {
        if !has_content(part, &parts_of, &reps_of, roots) {
            continue;
        }
        // The spare placements answer for the first uses in the file.
        let mut spare: usize = reps_of
            .get(&part)
            .into_iter()
            .flatten()
            .filter_map(|rep| unlinked.get(rep))
            .sum();
        let (mut total, mut unplaced, mut first) = (0_usize, 0_usize, None);
        for &(occurrence, stated) in uses {
            let many = stated.map_or(Ok(1), |q| quantity(r, occurrence, q))?;
            total = total.saturating_add(many);
            let left = many.saturating_sub(placed.get(&occurrence).copied().unwrap_or(0));
            let missing = left.saturating_sub(spare);
            spare = spare.saturating_sub(left);
            if missing > 0 {
                unplaced = unplaced.saturating_add(missing);
                first.get_or_insert(occurrence);
            }
        }
        let Some(occurrence) = first else {
            continue;
        };
        if total > 1 {
            return Err(StepImportError::UsesUnplaced {
                id: occurrence,
                part,
                uses: total,
                unplaced,
            });
        }
        // A relationship with no transform says that the part stands in its
        // holder where it stands in its own representation.
        if unmoved.contains(&occurrence) {
            continue;
        }
        r.pass_over(PassedOver {
            id: occurrence,
            keyword: instance_name(&r.instance(part, occurrence)?.records),
            representation: None,
            why: PassedOverWhy::StatesNoPlace,
        });
    }
    Ok(())
}

/// The occurrence that states how many of its part it is.
const QUANTIFIED: &str = "QUANTIFIED_ASSEMBLY_COMPONENT_USAGE";

/// **How many uses the measure `id` of `occurrence` states**: a whole
/// number, one at least.
///
/// # Errors
///
/// [`StepImportError::MalformedRecord`] for a quantity that counts nothing,
/// such as a mass or half a part: how many copies it asks for is a guess.
fn quantity(r: &Resolver<'_>, occurrence: u64, id: u64) -> Result<usize, StepImportError> {
    let expected = "a count of the part's copies: MEASURE_WITH_UNIT(COUNT_MEASURE(n), #unit), \
                    n a whole number, one at least";
    let refuse = StepImportError::MalformedRecord { id, expected };
    let stated = r
        .instance(occurrence, id)?
        .records
        .iter()
        .find_map(|(kw, args)| match (kw.as_str(), args.first()) {
            ("MEASURE_WITH_UNIT", Some(Value::Typed(measure, value)))
                if matches!(measure.as_str(), "COUNT_MEASURE" | "NUMERIC_MEASURE") =>
            {
                value.first()
            }
            _ => None,
        });
    let Some(value) = stated else {
        return Err(refuse);
    };
    let n = as_real(id, value, expected)?;
    // Past any number of placements that a file could state, all are alike.
    if n >= 1.0 && n.fract() == 0.0 {
        Ok(n as usize)
    } else {
        Err(refuse)
    }
}

/// Whether product definition `part`, or one that it is assembled from, has
/// a shape that was read.
fn has_content(
    part: u64,
    parts_of: &BTreeMap<u64, Vec<u64>>,
    reps_of: &BTreeMap<u64, BTreeSet<u64>>,
    roots: &ContentRoots,
) -> bool {
    let mut seen = BTreeSet::new();
    let mut left = vec![part];
    while let Some(part) = left.pop() {
        if !seen.insert(part) {
            continue;
        }
        let reps = reps_of.get(&part);
        if reps.is_some_and(|reps| reps.iter().any(|rep| roots.reps.contains_key(rep))) {
            return true;
        }
        left.extend(parts_of.get(&part).into_iter().flatten());
    }
    false
}
