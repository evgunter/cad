//! **What the records of one instance say that it is**, each question
//! answered by one enum and one function.
//!
//! A complex instance is all of its records together: a supertype's
//! (`REPRESENTATION_ITEM('')`, `BOUNDED_CURVE()`) says only that some other
//! record is there to say more. A keyword that no list here has is not
//! guessed at. It reads as unknown, and what is unknown is reported by its
//! name: the importer can neither say that the shape returned is wrong for
//! it nor say nothing of it.

use crate::parse::{Instance, StepFile, Value};

/// The instances that `instance`'s records reference.
pub(super) fn references(instance: &Instance) -> Vec<u64> {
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

/// What one record says of its instance, the weakest first: of an
/// instance's records the strongest is what the instance is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Says<K> {
    /// A supertype's record, which says that another one says more.
    More,
    /// A keyword that no list has.
    Unknown,
    /// This.
    Is(K),
}

/// What `instance` is, by what `says` reads in each keyword; `None` where
/// none of them is known.
fn strongest<K: Ord + Copy>(instance: &Instance, says: impl Fn(&str) -> Says<K>) -> Option<K> {
    match instance.records.iter().map(|(kw, _)| says(kw)).max() {
        Some(Says::Is(kind)) => Some(kind),
        _ => None,
    }
}

/// What a representation's item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Item {
    /// Nothing about where a shape is: a frame, a style or a value.
    NoPlace,
    /// A curve, a point, a direction or an annotation: it is somewhere, and
    /// bounds no material.
    NoMaterial,
    /// A set of other items, which is what they are.
    Set,
    /// A copy of a representation's items (`MAPPED_ITEM`).
    Copy,
    /// A body, a sheet or a surface.
    Shape(Made),
}

/// How an [`Item::Shape`] is stated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Made {
    /// A surface with no bound of its own.
    Surface,
    /// A face, by its own surface and bounds.
    Face,
    /// One face, by triangles.
    TriangulatedFace,
    /// By the faces it is a set of.
    OfFaces,
    /// By triangles or facets.
    Tessellated,
    /// A solid.
    Solid,
}

/// What `instance` is as an item, or `None` for a kind that is not known.
pub(super) fn item(instance: &Instance) -> Option<Item> {
    strongest(instance, |kw| {
        use Item::{Copy, NoMaterial, NoPlace, Set, Shape};
        Says::Is(match kw {
            "REPRESENTATION_ITEM"
            | "GEOMETRIC_REPRESENTATION_ITEM"
            | "TOPOLOGICAL_REPRESENTATION_ITEM"
            | "TESSELLATED_ITEM"
            | "REPOSITIONED_TESSELLATED_ITEM" => return Says::More,
            "AXIS1_PLACEMENT"
            | "AXIS2_PLACEMENT_2D"
            | "AXIS2_PLACEMENT_3D"
            | "PLACEMENT"
            | "CARTESIAN_TRANSFORMATION_OPERATOR"
            | "CARTESIAN_TRANSFORMATION_OPERATOR_2D"
            | "CARTESIAN_TRANSFORMATION_OPERATOR_3D"
            | "STYLED_ITEM"
            | "OVER_RIDING_STYLED_ITEM"
            | "CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM"
            | "MEASURE_REPRESENTATION_ITEM"
            | "VALUE_REPRESENTATION_ITEM"
            | "DESCRIPTIVE_REPRESENTATION_ITEM"
            | "QUALIFIED_REPRESENTATION_ITEM"
            | "BOOLEAN_REPRESENTATION_ITEM"
            | "INTEGER_REPRESENTATION_ITEM"
            | "REAL_REPRESENTATION_ITEM"
            | "RATIONAL_REPRESENTATION_ITEM"
            | "LOGICAL_REPRESENTATION_ITEM"
            | "BINARY_REPRESENTATION_ITEM"
            | "DATE_REPRESENTATION_ITEM"
            | "COMPOUND_REPRESENTATION_ITEM"
            | "VALUE_RANGE" => NoPlace,
            "POINT"
            | "CARTESIAN_POINT"
            | "POINT_ON_CURVE"
            | "POINT_ON_SURFACE"
            | "POINT_IN_VOLUME"
            | "POINT_REPLICA"
            | "DEGENERATE_PCURVE"
            | "EVALUATED_DEGENERATE_PCURVE"
            | "DIRECTION"
            | "VECTOR"
            | "CURVE"
            | "LINE"
            | "CONIC"
            | "CIRCLE"
            | "ELLIPSE"
            | "PARABOLA"
            | "HYPERBOLA"
            | "CLOTHOID"
            | "CIRCULAR_INVOLUTE"
            | "BOUNDED_CURVE"
            | "POLYLINE"
            | "TRIMMED_CURVE"
            | "COMPOSITE_CURVE"
            | "COMPOSITE_CURVE_ON_SURFACE"
            | "COMPOSITE_CURVE_SEGMENT"
            | "BOUNDARY_CURVE"
            | "OUTER_BOUNDARY_CURVE"
            | "BOUNDED_PCURVE"
            | "BOUNDED_SURFACE_CURVE"
            | "PCURVE"
            | "SURFACE_CURVE"
            | "SEAM_CURVE"
            | "INTERSECTION_CURVE"
            | "OFFSET_CURVE_2D"
            | "OFFSET_CURVE_3D"
            | "CURVE_REPLICA"
            | "B_SPLINE_CURVE"
            | "B_SPLINE_CURVE_WITH_KNOTS"
            | "RATIONAL_B_SPLINE_CURVE"
            | "BEZIER_CURVE"
            | "UNIFORM_CURVE"
            | "QUASI_UNIFORM_CURVE"
            | "GEOMETRIC_CURVE_SET"
            | "VERTEX"
            | "VERTEX_POINT"
            | "EDGE"
            | "EDGE_CURVE"
            | "ORIENTED_EDGE"
            | "SUBEDGE"
            | "SEAM_EDGE"
            | "PATH"
            | "OPEN_PATH"
            | "ORIENTED_PATH"
            | "LOOP"
            | "EDGE_LOOP"
            | "POLY_LOOP"
            | "VERTEX_LOOP"
            | "FACE_BOUND"
            | "FACE_OUTER_BOUND"
            | "CONNECTED_EDGE_SET"
            | "WIRE_SHELL"
            | "VERTEX_SHELL"
            | "EDGE_BASED_WIREFRAME_MODEL"
            | "SHELL_BASED_WIREFRAME_MODEL"
            | "COORDINATES_LIST"
            | "TESSELLATED_CURVE_SET"
            | "TESSELLATED_POINT_SET"
            | "TESSELLATED_EDGE"
            | "TESSELLATED_CONNECTING_EDGE"
            | "CUBIC_BEZIER_TESSELLATED_EDGE"
            | "TESSELLATED_VERTEX"
            | "TESSELLATED_WIRE"
            | "PLANAR_EXTENT"
            | "PLANAR_BOX"
            | "TEXT_LITERAL"
            | "COMPOSITE_TEXT"
            | "DEFINED_SYMBOL"
            | "DEFINED_CHARACTER_GLYPH"
            | "ANNOTATION_FILL_AREA"
            | "FILL_AREA_STYLE_HATCHING"
            | "FILL_AREA_STYLE_TILES"
            | "ANNOTATION_OCCURRENCE"
            | "ANNOTATION_CURVE_OCCURRENCE"
            | "ANNOTATION_FILL_AREA_OCCURRENCE"
            | "ANNOTATION_PLANE"
            | "ANNOTATION_POINT_OCCURRENCE"
            | "ANNOTATION_SYMBOL"
            | "ANNOTATION_SYMBOL_OCCURRENCE"
            | "ANNOTATION_TEXT"
            | "ANNOTATION_TEXT_CHARACTER"
            | "ANNOTATION_TEXT_OCCURRENCE"
            | "ANNOTATION_PLACEHOLDER_OCCURRENCE"
            | "DRAUGHTING_ANNOTATION_OCCURRENCE"
            | "TESSELLATED_ANNOTATION_OCCURRENCE"
            | "LEADER_CURVE"
            | "LEADER_TERMINATOR"
            | "DIMENSION_CURVE"
            | "DIMENSION_CURVE_TERMINATOR"
            | "PROJECTION_CURVE"
            | "TERMINATOR_SYMBOL"
            | "DRAUGHTING_CALLOUT"
            | "DRAUGHTING_ELEMENTS"
            | "LEADER_DIRECTED_CALLOUT"
            | "PROJECTION_DIRECTED_CALLOUT"
            | "DIMENSION_CURVE_DIRECTED_CALLOUT"
            | "STRUCTURED_DIMENSION_CALLOUT"
            | "GEOMETRICAL_TOLERANCE_CALLOUT"
            | "DATUM_FEATURE_CALLOUT"
            | "DATUM_TARGET_CALLOUT"
            | "SURFACE_CONDITION_CALLOUT"
            | "CAMERA_MODEL"
            | "CAMERA_MODEL_D2"
            | "CAMERA_MODEL_D3"
            | "CAMERA_MODEL_D3_MULTI_CLIPPING"
            | "CAMERA_MODEL_D3_WITH_HLHSR"
            | "CAMERA_MODEL_WITH_LIGHT_SOURCES"
            | "CAMERA_IMAGE"
            | "CAMERA_IMAGE_2D_WITH_SCALE"
            | "CAMERA_IMAGE_3D_WITH_SCALE"
            | "LIGHT_SOURCE"
            | "LIGHT_SOURCE_AMBIENT"
            | "LIGHT_SOURCE_DIRECTIONAL"
            | "LIGHT_SOURCE_POSITIONAL"
            | "LIGHT_SOURCE_SPOT" => NoMaterial,
            "GEOMETRIC_SET" | "TESSELLATED_GEOMETRIC_SET" => Set,
            "MAPPED_ITEM" => Copy,
            "SURFACE"
            | "ELEMENTARY_SURFACE"
            | "PLANE"
            | "CYLINDRICAL_SURFACE"
            | "CONICAL_SURFACE"
            | "SPHERICAL_SURFACE"
            | "TOROIDAL_SURFACE"
            | "DEGENERATE_TOROIDAL_SURFACE"
            | "DUPIN_CYCLIDE_SURFACE"
            | "SWEPT_SURFACE"
            | "SURFACE_OF_LINEAR_EXTRUSION"
            | "SURFACE_OF_REVOLUTION"
            | "FIXED_REFERENCE_SWEPT_SURFACE"
            | "SURFACE_CURVE_SWEPT_SURFACE"
            | "BOUNDED_SURFACE"
            | "B_SPLINE_SURFACE"
            | "B_SPLINE_SURFACE_WITH_KNOTS"
            | "RATIONAL_B_SPLINE_SURFACE"
            | "BEZIER_SURFACE"
            | "UNIFORM_SURFACE"
            | "QUASI_UNIFORM_SURFACE"
            | "RECTANGULAR_TRIMMED_SURFACE"
            | "RECTANGULAR_COMPOSITE_SURFACE"
            | "SURFACE_PATCH"
            | "CURVE_BOUNDED_SURFACE"
            | "OFFSET_SURFACE"
            | "ORIENTED_SURFACE"
            | "SURFACE_REPLICA" => Shape(Made::Surface),
            "FACE" | "FACE_SURFACE" | "ADVANCED_FACE" | "ORIENTED_FACE" | "SUBFACE" => {
                Shape(Made::Face)
            }
            "CONNECTED_FACE_SET"
            | "CONNECTED_FACE_SUB_SET"
            | "OPEN_SHELL"
            | "CLOSED_SHELL"
            | "ORIENTED_OPEN_SHELL"
            | "ORIENTED_CLOSED_SHELL"
            | "SHELL_BASED_SURFACE_MODEL"
            | "FACE_BASED_SURFACE_MODEL" => Shape(Made::OfFaces),
            "TESSELLATED_FACE"
            | "TRIANGULATED_FACE"
            | "COMPLEX_TRIANGULATED_FACE"
            | "CUBIC_BEZIER_TRIANGULATED_FACE" => Shape(Made::TriangulatedFace),
            "TESSELLATED_SURFACE_SET"
            | "TRIANGULATED_SURFACE_SET"
            | "COMPLEX_TRIANGULATED_SURFACE_SET"
            | "TESSELLATED_STRUCTURED_ITEM"
            | "TESSELLATED_SHELL"
            | "TESSELLATED_SOLID" => Shape(Made::Tessellated),
            "SOLID_MODEL"
            | "MANIFOLD_SOLID_BREP"
            | "BREP_WITH_VOIDS"
            | "FACETED_BREP"
            | "SWEPT_AREA_SOLID"
            | "SWEPT_FACE_SOLID"
            | "EXTRUDED_AREA_SOLID"
            | "REVOLVED_AREA_SOLID"
            | "EXTRUDED_FACE_SOLID"
            | "REVOLVED_FACE_SOLID"
            | "SURFACE_CURVE_SWEPT_AREA_SOLID"
            | "SURFACE_CURVE_SWEPT_FACE_SOLID"
            | "SWEPT_DISK_SOLID"
            | "SOLID_REPLICA"
            | "CSG_SOLID"
            | "BOOLEAN_RESULT"
            | "HALF_SPACE_SOLID"
            | "BOXED_HALF_SPACE"
            | "BLOCK"
            | "RIGHT_ANGULAR_WEDGE"
            | "RECTANGULAR_PYRAMID"
            | "RIGHT_CIRCULAR_CONE"
            | "RIGHT_CIRCULAR_CYLINDER"
            | "ECCENTRIC_CONE"
            | "ELLIPSOID"
            | "SPHERE"
            | "TORUS"
            | "FACETED_PRIMITIVE"
            | "TETRAHEDRON"
            | "CONVEX_HEXAHEDRON"
            | "CYCLIDE_SEGMENT_SOLID" => Shape(Made::Solid),
            _ => return Says::Unknown,
        })
    })
}

/// What a representation is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Of {
    /// A part's shape, or a piece of one.
    Shape,
    /// Something else that a file states about a part: a drawing, a
    /// feature, a property, a mechanism, construction geometry.
    SomethingElse,
    /// The two-dimensional image of an edge on its surface, which belongs
    /// to the edge.
    Pcurve,
}

/// **The items of the representation that `instance` is**, if it is one: a
/// record, whatever its name, that begins with a name, a list of items and
/// a context. Every subtype's does, those that this importer has never
/// heard of too.
pub(super) fn representation<'a>(file: &StepFile, instance: &'a Instance) -> Option<Vec<u64>> {
    let form = |args: &'a [Value]| match args {
        [
            Value::Str(_) | Value::Null,
            Value::List(items),
            Value::Ref(context),
            ..,
        ] if file.data.get(context).is_some_and(is_context) => Some(items),
        _ => None,
    };
    let items = instance.records.iter().find_map(|(_, args)| form(args))?;
    Some(
        (items.iter())
            .filter_map(|item| match item {
                Value::Ref(id) => Some(*id),
                _ => None,
            })
            .collect(),
    )
}

/// Whether `instance` is a representation's context: a record that begins
/// with two texts, its identifier and its type.
fn is_context(instance: &Instance) -> bool {
    instance.records.iter().any(|(_, args)| {
        matches!(
            args.as_slice(),
            [Value::Str(_) | Value::Null, Value::Str(_) | Value::Null, rest @ ..]
                if !rest.iter().any(|v| matches!(v, Value::Str(_) | Value::Ref(_)))
        )
    })
}

/// What the representation `instance` is of, or `None` for a kind that is
/// not known. One that is of a shape and of something else at once (a
/// drawing's model, which AP242 writes as both) is the other thing's. So one
/// that is of a shape and of a kind that is not known may be either.
pub(super) fn of(instance: &Instance) -> Option<Of> {
    // Alone, the plain supertype is a property's; beside others it says
    // that they say more.
    let alone = instance.records.len() == 1;
    let says = |kw: &str| {
        Says::Is(match kw {
            "REPRESENTATION" if alone => Of::SomethingElse,
            "REPRESENTATION"
            | "CHARACTERIZED_OBJECT"
            | "CHARACTERIZED_REPRESENTATION"
            | "REPRESENTATION_WITH_PARAMETERS" => return Says::More,
            "SHAPE_REPRESENTATION"
            | "SHAPE_REPRESENTATION_WITH_PARAMETERS"
            | "ADVANCED_BREP_SHAPE_REPRESENTATION"
            | "ELEMENTARY_BREP_SHAPE_REPRESENTATION"
            | "FACETED_BREP_SHAPE_REPRESENTATION"
            | "MANIFOLD_SURFACE_SHAPE_REPRESENTATION"
            | "MANIFOLD_SUBSURFACE_SHAPE_REPRESENTATION"
            | "NON_MANIFOLD_SURFACE_SHAPE_REPRESENTATION"
            | "BEVELED_SHEET_REPRESENTATION"
            | "COMPOSITE_SHEET_REPRESENTATION"
            | "GEOMETRICALLY_BOUNDED_SURFACE_SHAPE_REPRESENTATION"
            | "GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION"
            | "EDGE_BASED_WIREFRAME_SHAPE_REPRESENTATION"
            | "SHELL_BASED_WIREFRAME_SHAPE_REPRESENTATION"
            | "TOPOLOGICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION"
            | "CSG_SHAPE_REPRESENTATION"
            | "TESSELLATED_SHAPE_REPRESENTATION"
            | "TESSELLATED_SHAPE_REPRESENTATION_WITH_ACCURACY_PARAMETERS" => Of::Shape,
            "CONSTRUCTIVE_GEOMETRY_REPRESENTATION"
            | "SHAPE_DIMENSION_REPRESENTATION"
            | "DIRECTION_SHAPE_REPRESENTATION"
            | "LOCATION_SHAPE_REPRESENTATION"
            | "PATH_SHAPE_REPRESENTATION"
            | "PLANAR_SHAPE_REPRESENTATION"
            | "FACE_SHAPE_REPRESENTATION"
            | "TEXT_STRING_REPRESENTATION"
            | "DRAUGHTING_MODEL"
            | "TESSELLATED_ANNOTATION_MODEL"
            | "MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION"
            | "MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_AREA"
            | "MECHANICAL_DESIGN_SHADED_PRESENTATION_REPRESENTATION"
            | "MECHANICAL_DESIGN_SHADED_PRESENTATION_AREA"
            | "MECHANICAL_DESIGN_PRESENTATION_REPRESENTATION_WITH_DRAUGHTING"
            | "MECHANICAL_DESIGN_AND_DRAUGHTING_MODEL"
            | "PRESENTATION_REPRESENTATION"
            | "PRESENTATION_VIEW"
            | "PRESENTATION_AREA"
            | "DRAWING_SHEET_REVISION"
            | "PRODUCT_DATA_REPRESENTATION_VIEW"
            | "VIEW_VOLUME"
            | "SYMBOL_REPRESENTATION"
            | "DRAUGHTING_SYMBOL_REPRESENTATION"
            | "DRAUGHTING_SUBFIGURE_REPRESENTATION"
            | "GENERIC_CHARACTER_GLYPH_SYMBOL"
            | "MATERIAL_PROPERTY_REPRESENTATION"
            | "TOLERANCE_ZONE_REPRESENTATION"
            | "KINEMATIC_TOPOLOGY_STRUCTURE"
            | "KINEMATIC_TOPOLOGY_DIRECTED_STRUCTURE"
            | "KINEMATIC_TOPOLOGY_NETWORK_STRUCTURE"
            | "KINEMATIC_TOPOLOGY_SUBSTRUCTURE"
            | "KINEMATIC_TOPOLOGY_TREE_STRUCTURE"
            | "KINEMATIC_LINK_REPRESENTATION"
            | "RIGID_LINK_REPRESENTATION"
            | "LINEAR_FLEXIBLE_LINK_REPRESENTATION"
            | "MECHANISM_REPRESENTATION"
            | "LINK_MOTION_REPRESENTATION_ALONG_PATH"
            | "KINEMATIC_PATH_DEFINED_BY_CURVES"
            | "INTERPOLATED_CONFIGURATION_REPRESENTATION" => Of::SomethingElse,
            "DEFINITIONAL_REPRESENTATION" => Of::Pcurve,
            _ => return Says::Unknown,
        })
    };
    let kind = strongest(instance, says)?;
    let unknown = (instance.records.iter()).any(|(kw, _)| says(kw) == Says::Unknown);
    (kind != Of::Shape || !unknown).then_some(kind)
}

/// The definition, a product's or a use's, that `instance` is the shape of
/// (`PRODUCT_DEFINITION_SHAPE`, whose attributes a complex record has under
/// its supertype).
pub(super) fn shape_of(instance: &Instance) -> Option<u64> {
    let is = |(kw, _): &(String, Vec<Value>)| kw == "PRODUCT_DEFINITION_SHAPE";
    instance.records.iter().any(is).then_some(())?;
    (instance.records.iter()).find_map(|(kw, args)| match (kw.as_str(), args.as_slice()) {
        ("PRODUCT_DEFINITION_SHAPE" | "PROPERTY_DEFINITION", [_, _, Value::Ref(of)]) => Some(*of),
        _ => None,
    })
}

/// The property that `instance` states and the representation that it states
/// it by, a shape's among them.
pub(super) fn stated_by(instance: &Instance) -> Option<(u64, u64)> {
    (instance.records.iter()).find_map(|(kw, args)| match (kw.as_str(), args.as_slice()) {
        (
            "SHAPE_DEFINITION_REPRESENTATION" | "PROPERTY_DEFINITION_REPRESENTATION",
            [Value::Ref(property), Value::Ref(rep)],
        ) => Some((*property, *rep)),
        _ => None,
    })
}

/// What a relationship says of the assembly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Relation {
    /// Nothing: it adds no use of a part, and moves none.
    NoUse,
    /// It ties two representations: of one shape in one frame, or, with a
    /// transformation, of one placed in the other.
    Tie,
    /// One product uses another.
    Use,
    /// It picks one use out of a sub-assembly's, and adds none.
    Picked,
}

/// What the relationship `instance` says, or `None` for a kind that is not
/// known.
pub(super) fn relation(instance: &Instance) -> Option<Relation> {
    let alone = instance.records.len() == 1;
    strongest(instance, |kw| {
        Says::Is(match kw {
            "PRODUCT_DEFINITION_RELATIONSHIP" if alone => Relation::NoUse,
            "ASSEMBLY_COMPONENT_USAGE" if alone => Relation::Use,
            "PRODUCT_DEFINITION_RELATIONSHIP"
            | "PRODUCT_DEFINITION_USAGE"
            | "ASSEMBLY_COMPONENT_USAGE" => return Says::More,
            "MAKE_FROM_USAGE_OPTION"
            | "ENGINEERING_MAKE_FROM"
            | "PRODUCT_DEFINITION_SUBSTITUTE"
            | "DESIGN_MAKE_FROM_RELATIONSHIP"
            | "PAIR_REPRESENTATION_RELATIONSHIP"
            | "KINEMATIC_LINK_REPRESENTATION_ASSOCIATION"
            | "SUPPLIED_PART_RELATIONSHIP"
            | "MECHANICAL_DESIGN_AND_DRAUGHTING_RELATIONSHIP" => Relation::NoUse,
            "REPRESENTATION_RELATIONSHIP"
            | "SHAPE_REPRESENTATION_RELATIONSHIP"
            | "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION"
            | "CONSTRUCTIVE_GEOMETRY_REPRESENTATION_RELATIONSHIP" => Relation::Tie,
            "NEXT_ASSEMBLY_USAGE_OCCURRENCE" | QUANTIFIED => Relation::Use,
            "SPECIFIED_HIGHER_USAGE_OCCURRENCE" => Relation::Picked,
            _ => return Says::Unknown,
        })
    })
}

/// The occurrence that states how many of its part it is.
pub(super) const QUANTIFIED: &str = "QUANTIFIED_ASSEMBLY_COMPONENT_USAGE";
