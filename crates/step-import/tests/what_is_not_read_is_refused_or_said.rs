//! **Whatever a file states about a shape that the import does not read is
//! refused or reported** (`[import]`): refused where the shape returned
//! would be wrong without it, and otherwise on `passed_over`.
//!
//! The witnesses are written here from FreeCAD's two-part file, cut down to
//! its 1 mm cube, `[0,1]³`, with one more statement beside it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use geom_core::Tol;
use step_import::PassedOverWhy::{
    Linked, NoMaterial, NoShapeRead, NotThePartsShape, PlacedMoreOften, Restated, StatesNoPlace,
    Unheld, Unknown,
};
use step_import::{
    ImportOptions, PassedOver, PassedOverWhy, StepImport, StepImportError, import_step,
};

/// The cube's representation, solid, shell and first face, and its context.
const CUBE: u64 = 36;
const SOLID: u64 = 37;
const SHELL: u64 = 38;
const FACE: u64 = 39;
const CONTEXT: u64 = 187;
/// The placement at the origin, an item of the cube's representation.
const ORIGIN: u64 = 11;

/// The fixture's cube, placed nowhere, with `records` beside it.
fn beside(records: &str) -> String {
    let text = common::freecad_fixture("twobody_importexport");
    let cut = text.find("#192 = ").expect("the first placement record");
    format!("{}{records}\nENDSEC;\nEND-ISO-10303-21;\n", &text[..cut])
}

/// What `text` imports as: the least x of each solid, and the report.
fn import(text: &str) -> Result<(Vec<f64>, Vec<PassedOver>), StepImportError> {
    match import_step(text, &ImportOptions::default(), Tol::witness())? {
        StepImport::Solid {
            body,
            instances,
            passed_over,
            ..
        } => {
            assert_eq!(body.solids().count(), instances.len());
            let at = |i: &step_import::PlacedInstance| {
                i.placement
                    .map_or(0.0, |m| (m.to_affine().translation.x * 1e3).round())
            };
            Ok((instances.iter().map(at).collect(), passed_over))
        }
        StepImport::Wireframe { .. } => panic!("a solid"),
    }
}

/// The cube comes back alone, and `records` put `said` on the report.
fn says(records: &str, said: &[(u64, Option<u64>, PassedOverWhy)]) {
    let (cubes, passed) = import(&beside(records)).unwrap_or_else(|e| {
        panic!("{records}\nrefused: {}", e.render());
    });
    assert_eq!(cubes, [0.0], "{records}");
    let passed: Vec<_> = passed
        .iter()
        .map(|p| (p.id, p.representation, p.why))
        .collect();
    assert_eq!(passed, said, "{records}");
}

fn refuses(records: &str) -> StepImportError {
    match import(&beside(records)) {
        Err(e) => e,
        Ok((cubes, said)) => panic!("{records}\nimported at {cubes:?}, saying {said:?}"),
    }
}

/// `records` refuse at the item `id`, of the type `keyword`.
fn refuses_item(records: &str, item: u64, name: &str) {
    match refuses(records) {
        StepImportError::UnsupportedEntity { id, keyword } => {
            assert_eq!((id, keyword.as_str()), (item, name), "{records}");
        }
        other => panic!("{records}\n{}", other.render()),
    }
}

/// A square sheet at `z = 5`, face `#920`, which no solid holds.
const SHEET: &str = "\
#901 = CARTESIAN_POINT('',(0.,0.,5.));
#902 = AXIS2_PLACEMENT_3D('',#901,$,$);
#903 = PLANE('',#902);
#904 = CIRCLE('',#902,1.);
#905 = CARTESIAN_POINT('',(1.,0.,5.));
#906 = VERTEX_POINT('',#905);
#907 = EDGE_CURVE('',#906,#906,#904,.T.);
#908 = ORIENTED_EDGE('',*,*,#907,.T.);
#909 = EDGE_LOOP('',(#908));
#910 = FACE_OUTER_BOUND('',#909,.T.);
#920 = ADVANCED_FACE('',(#910),#903,.T.);
";

/// The sheet's surface and curves, with no face made of them.
fn loose() -> &'static str {
    SHEET.split_once("#920 = ").unwrap().0
}

#[test]
fn a_sheet_that_no_solid_holds_refuses() {
    let sheet = |rep: &str| {
        format!(
            "{SHEET}#930 = OPEN_SHELL('',(#920));\n\
             #931 = SHELL_BASED_SURFACE_MODEL('',(#930));\n{rep}"
        )
    };
    let model = "SHELL_BASED_SURFACE_MODEL";
    let held = format!("#940 = MANIFOLD_SURFACE_SHAPE_REPRESENTATION('',(#931),#{CONTEXT});");
    refuses_item(&sheet(&held), 931, model);
    // In no representation at all, though something colours it.
    for rep in [
        "",
        "#940 = MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('',(#941),#187);\n\
         #941 = STYLED_ITEM('colour',(),#931);",
    ] {
        match refuses(&sheet(rep)) {
            StepImportError::Structure { id: 931, what } => {
                assert!(what.contains("no representation holds"), "{what}");
            }
            other => panic!("{}", other.render()),
        }
    }
    // Beside a face of the solid, too.
    let both = held.replace("(#931)", "(#932)");
    let both = format!(
        "#932 = SHELL_BASED_SURFACE_MODEL('',(#930,#933));\n\
         #933 = OPEN_SHELL('',(#{FACE}));\n{both}"
    );
    refuses_item(&sheet(&both), 932, model);
    // A bounded surface in a set, beside a curve.
    let set = format!(
        "{SHEET}#931 = GEOMETRIC_SET('',(#904,#903));\n\
         #940 = GEOMETRICALLY_BOUNDED_SURFACE_SHAPE_REPRESENTATION('',(#931),#{CONTEXT});"
    );
    refuses_item(&set, 931, "GEOMETRIC_SET");
}

#[test]
fn a_shape_stated_over_again_is_said() {
    let of_faces = format!(
        "#930 = OPEN_SHELL('',(#{FACE}));\n\
         #931 = SHELL_BASED_SURFACE_MODEL('',(#930));\n\
         #940 = MANIFOLD_SURFACE_SHAPE_REPRESENTATION('',(#931,#{ORIGIN}),#{CONTEXT});"
    );
    says(&of_faces, &[(931, Some(940), Restated)]);
    let solid = format!("#940 = SHAPE_REPRESENTATION_WITH_PARAMETERS('',(#{SOLID}),#{CONTEXT});");
    says(&solid, &[(SOLID, Some(940), Restated)]);
    // Once, though two representations hold it.
    let twice = format!("{solid}\n{}", solid.replace("#940", "#941"));
    says(&twice, &[(SOLID, Some(940), Restated)]);
}

/// A tessellation is of a shape that was read where a link says so, on the
/// whole or on every face, and refuses where none does.
#[test]
fn a_tessellation_is_said_where_it_is_linked_and_refuses_where_it_is_not() {
    let tessellated = |solid: &str, faces: [&str; 2]| {
        format!(
            "#950 = COORDINATES_LIST('',3,((0.,0.,0.),(1.,0.,0.),(0.,1.,0.)));\n\
             #951 = TRIANGULATED_FACE('',#950,3,((0.,0.,1.)),{},(),((1,2,3)));\n\
             #952 = TRIANGULATED_FACE('',#950,3,((0.,0.,1.)),{},(),((1,2,3)));\n\
             #953 = TESSELLATED_SOLID('',(#951,#952),{solid});\n\
             #954 = TESSELLATED_SHAPE_REPRESENTATION('',(#953),#{CONTEXT});",
            faces[0], faces[1]
        )
    };
    let (solid, face) = (format!("#{SOLID}"), format!("#{FACE}"));
    let said = [(953, Some(954), Linked)];
    says(&tessellated(&solid, ["$", "$"]), &said);
    says(&tessellated("$", [&face, &face]), &said);
    for faces in [["$", "$"], [&face, "$"], ["$", &face]] {
        refuses_item(&tessellated("$", faces), 953, "TESSELLATED_SOLID");
    }
}

/// The part mapped onto itself is the part again; anywhere else, one more.
#[test]
fn a_mapped_copy_refuses_unless_it_is_the_part_where_it_stands() {
    let mapped = |rep: &str, target: &str, source: u64| {
        format!(
            "#960 = REPRESENTATION_MAP(#{ORIGIN},#{source});\n\
             #961 = MAPPED_ITEM('',#960,#962);\n{target}\n\
             #970 = {rep};"
        )
    };
    let complex = format!("( REPRESENTATION('',(#961),#{CONTEXT}) SHAPE_REPRESENTATION() )");
    let at = |x: &str| {
        format!(
            "#962 = AXIS2_PLACEMENT_3D('',#963,$,$);\n\
             #963 = CARTESIAN_POINT('',({x},0.,0.));"
        )
    };
    let said = [(961, Some(970), Restated)];
    says(&mapped(&complex, &at("0."), CUBE), &said);
    refuses_item(&mapped(&complex, &at("5."), CUBE), 961, "MAPPED_ITEM");
    let operator = "#962 = CARTESIAN_TRANSFORMATION_OPERATOR_3D('','',$,$,#963,2.,$);\n\
                    #963 = CARTESIAN_POINT('',(0.,0.,0.));";
    refuses_item(&mapped(&complex, operator, CUBE), 961, "MAPPED_ITEM");
    // A map of a map.
    let twice = |x: &str| {
        format!(
            "{}\n#971 = ( REPRESENTATION('',(#981),#{CONTEXT}) SHAPE_REPRESENTATION() );\n\
             #980 = REPRESENTATION_MAP(#{ORIGIN},#970);\n\
             #981 = MAPPED_ITEM('',#980,#982);\n\
             #982 = AXIS2_PLACEMENT_3D('',#983,$,$);\n\
             #983 = CARTESIAN_POINT('',({x},0.,0.));",
            mapped(&complex, &at("0."), CUBE)
        )
    };
    says(
        &twice("0."),
        &[(961, Some(970), Restated), (981, Some(971), Restated)],
    );
    refuses_item(&twice("5."), 981, "MAPPED_ITEM");
    // A symbol has no shape to copy, wherever it is put.
    let symbol = format!(
        "{}\n#990 = ( REPRESENTATION('',(#{ORIGIN},#991),#{CONTEXT}) SHAPE_REPRESENTATION() );\n\
         #991 = POLYLINE('',(#12,#12));",
        mapped(&complex, &at("5."), 990)
    );
    says(
        &symbol,
        &[(961, Some(970), NoMaterial), (991, Some(990), NoMaterial)],
    );
    // One that maps itself ends.
    let itself = mapped(&complex, &at("5."), 970);
    says(&itself, &[(961, Some(970), NoMaterial)]);
}

#[test]
fn what_bounds_no_material_and_what_is_not_the_parts_shape_is_said() {
    let curves = format!(
        "{}#931 = GEOMETRIC_SET('',(#904,#901));\n\
         #940 = GEOMETRICALLY_BOUNDED_SURFACE_SHAPE_REPRESENTATION('',(#931),#{CONTEXT});",
        loose()
    );
    says(
        &curves,
        &[(931, Some(940), NoMaterial), (903, None, Unheld)],
    );
    let plane = format!(
        "{}#940 = CONSTRUCTIVE_GEOMETRY_REPRESENTATION('',(#903,#{ORIGIN}),#{CONTEXT});",
        loose()
    );
    says(&plane, &[(903, Some(940), NotThePartsShape)]);
    // A property's value and a colour say nothing of where the shape is.
    let values = format!(
        "#940 = REPRESENTATION('volume',(#941),#{CONTEXT});\n\
         #941 = MEASURE_REPRESENTATION_ITEM('',VOLUME_MEASURE(1.),#188);\n\
         #942 = MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('',(#943),#{CONTEXT});\n\
         #943 = STYLED_ITEM('colour',(),#{SHELL});"
    );
    says(&values, &[]);
}

/// The second and later uses of the cube's product by the root's.
fn uses(n: u64) -> String {
    (0..n)
        .map(|i| {
            format!(
                "#{} = NEXT_ASSEMBLY_USAGE_OCCURRENCE('{i}','','',#5,#31,$);\n",
                700 + i
            )
        })
        .collect()
}

/// The cube placed 5 mm along x by relationship `id`, linked to
/// `occurrence` where one is given.
fn place(id: u64, occurrence: Option<u64>) -> String {
    let link = occurrence.map_or(String::new(), |o| {
        format!(
            "#{} = CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{id},#{});\n\
             #{} = PRODUCT_DEFINITION_SHAPE('','',#{o});\n",
            id + 1,
            id + 2,
            id + 2
        )
    });
    format!(
        "#{id} = ( REPRESENTATION_RELATIONSHIP('','',#{CUBE},#10) \
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{t}) \
         SHAPE_REPRESENTATION_RELATIONSHIP() );\n\
         #{t} = ITEM_DEFINED_TRANSFORMATION('','',#{ORIGIN},#{f});\n\
         #{f} = AXIS2_PLACEMENT_3D('',#{p},$,$);\n\
         #{p} = CARTESIAN_POINT('',({},0.,0.));\n{link}",
        5 * (id / 10 - 79),
        t = id + 3,
        f = id + 4,
        p = id + 5,
    )
}

#[test]
fn a_part_used_more_often_than_it_is_placed_refuses() {
    let missing = |records: &str| match refuses(records) {
        StepImportError::UsesUnplaced {
            id,
            part,
            uses,
            unplaced,
        } => {
            assert_eq!(part, 31, "{records}");
            (id, uses, unplaced)
        }
        other => panic!("{records}\n{}", other.render()),
    };
    // Named or not, a placement answers for one use.
    let one = |link| uses(2) + &place(800, link);
    assert_eq!(missing(&one(Some(700))), (701, 2, 1));
    assert_eq!(missing(&one(Some(701))), (700, 2, 1));
    assert_eq!(missing(&one(None)), (701, 2, 1));
    assert_eq!(missing(&uses(3)), (700, 3, 3));
    for links in [[Some(700), Some(701)], [Some(701), None], [None, None]] {
        let both = uses(2) + &place(800, links[0]) + &place(810, links[1]);
        let (cubes, said) = import(&beside(&both)).unwrap();
        assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]), "{links:?}");
    }
    // A part whose own representation is equated to the one with its solid.
    let text = beside(
        &(uses(2)
            + "\
#720 = SHAPE_REPRESENTATION('',(#11),#187);
#721 = SHAPE_REPRESENTATION_RELATIONSHIP('','',#720,#36);"),
    );
    let own = "SHAPE_DEFINITION_REPRESENTATION(#30,#36)";
    assert_eq!(text.matches(own).count(), 1);
    match import(&text.replace(own, "SHAPE_DEFINITION_REPRESENTATION(#30,#720)")) {
        Err(StepImportError::UsesUnplaced {
            id: 700, part: 31, ..
        }) => {}
        Err(other) => panic!("{}", other.render()),
        Ok(_) => panic!("two uses and no placement"),
    }
    // A sub-assembly with no shape of its own, used twice.
    let nested = "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#751 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('a','','',#5,#750,$);
#752 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('b','','',#5,#750,$);
#753 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('c','','',#750,#31,$);
";
    unplaced(nested, (753, 2, 2));
    // Parts that no shape in the file is of are missing, and said.
    let empty = nested.replace("#750,#31,$", "#750,#750,$");
    says(&empty, &[751, 752, 753].map(|id| (id, None, NoShapeRead)));
}

/// An occurrence that states a quantity is that many uses, in either form
/// of its record.
#[test]
fn a_stated_quantity_is_that_many_uses() {
    let complex = "( ASSEMBLY_COMPONENT_USAGE($) NEXT_ASSEMBLY_USAGE_OCCURRENCE() \
                   PRODUCT_DEFINITION_RELATIONSHIP('q','','',#5,#31) PRODUCT_DEFINITION_USAGE() \
                   QUANTIFIED_ASSEMBLY_COMPONENT_USAGE(#701) )";
    let simple = "QUANTIFIED_ASSEMBLY_COMPONENT_USAGE('q','','',#5,#31,$,#701)";
    let many =
        |record: &str, n: &str| format!("#700 = {record};\n#701 = MEASURE_WITH_UNIT({n},#702);\n");
    for record in [complex, simple] {
        let four = many(record, "COUNT_MEASURE(4.)");
        for (placed, unplaced) in [
            (String::new(), 4),
            (place(800, Some(700)), 3),
            (place(800, Some(700)) + &place(810, None), 2),
        ] {
            match refuses(&(four.clone() + &placed)) {
                StepImportError::UsesUnplaced {
                    id: 700,
                    part: 31,
                    uses: 4,
                    unplaced: left,
                } => assert_eq!(left, unplaced, "{record}"),
                other => panic!("{record}\n{}", other.render()),
            }
        }
        // Each of two placed, by links to the one occurrence.
        let two =
            many(record, "COUNT_MEASURE(2.)") + &place(800, Some(700)) + &place(810, Some(700));
        let (cubes, said) = import(&beside(&two)).unwrap();
        assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]), "{record}");
        let one = many(record, "COUNT_MEASURE(1)");
        says(&one, &[(700, None, StatesNoPlace)]);
        for n in [
            "MASS_MEASURE(2.)",
            "COUNT_MEASURE(1.5)",
            "COUNT_MEASURE(0.)",
        ] {
            match refuses(&many(record, n)) {
                StepImportError::MalformedRecord { id: 701, .. } => {}
                other => panic!("{n}\n{}", other.render()),
            }
        }
    }
}

/// A use picked out of a sub-assembly is none of its own, and refuses where
/// it has a placement of its own.
#[test]
fn a_higher_usage_adds_no_use() {
    let picked = uses(1)
        + "#705 = SPECIFIED_HIGHER_USAGE_OCCURRENCE('h','','',#5,#31,$,#700,#700);\n"
        + &place(800, Some(700));
    let (cubes, said) = import(&beside(&picked)).unwrap();
    assert_eq!((cubes, said), (vec![5.0], vec![]));
    match refuses(&(picked + &place(810, Some(705)))) {
        StepImportError::Structure { id: 810, what } => {
            assert!(what.contains("adds none"), "{what}");
        }
        other => panic!("{}", other.render()),
    }
}

#[test]
fn a_parts_one_use_that_is_not_placed_is_said() {
    says(&uses(1), &[(700, None, StatesNoPlace)]);
    // A relationship with no transform is a place: where the part stands.
    let related = uses(1)
        + "#710 = SHAPE_REPRESENTATION_RELATIONSHIP('','',#36,#10);\n\
           #711 = CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#710,#712);\n\
           #712 = PRODUCT_DEFINITION_SHAPE('','',#700);";
    says(&related, &[]);
}

/// What the committed files of other tools state and are not read for: each
/// still imports, and says so.
#[test]
fn the_wild_files_say_what_they_were_not_read_for() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/wild");
    let said = |file: &str| {
        let bytes = std::fs::read(root.join(file)).unwrap();
        match import_step(&bytes, &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { passed_over, .. }) => passed_over
                .into_iter()
                .map(|p| (p.id, p.keyword, p.why))
                .collect::<Vec<_>>(),
            Ok(StepImport::Wireframe { .. }) => panic!("{file}: a solid"),
            Err(e) => panic!("{file}: {}", e.render()),
        }
    };
    let owned = |rows: &[(u64, &str, PassedOverWhy)]| {
        rows.iter()
            .map(|&(id, keyword, why)| (id, keyword.to_owned(), why))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        said("zoo/helix_defaults_negative_extrude_output.step"),
        owned(&[(86, "MAPPED_ITEM", NotThePartsShape)])
    );
    assert_eq!(
        said("stepcode/sg1-c5-214.stp"),
        owned(&[
            (406, "CARTESIAN_POINT", NoMaterial),
            (428, "PLANE", NotThePartsShape),
            (449, "CARTESIAN_POINT", NoMaterial),
        ])
    );
    assert_eq!(
        said("partcad/Arm.step"),
        owned(&[
            (244, "KINEMATIC_JOINT", NotThePartsShape),
            (247, "PAIR_REPRESENTATION_RELATIONSHIP", NotThePartsShape),
            (296, "KINEMATIC_JOINT", NotThePartsShape),
            (299, "PAIR_REPRESENTATION_RELATIONSHIP", NotThePartsShape),
            (312, "INTERPOLATED_CONFIGURATION_SEQUENCE", NotThePartsShape),
        ])
    );
}

/// `record`, a simple one, in the other form that Part 21 has: its own
/// attributes with its keyword, and its supertypes' with theirs.
fn complex(record: &str) -> String {
    let (keyword, rest) = record.split_once('(').unwrap();
    let args = rest.strip_suffix(')').unwrap();
    let (name, own) = args.split_once(',').unwrap_or((args, ""));
    format!("( GEOMETRIC_REPRESENTATION_ITEM() {keyword}({own}) REPRESENTATION_ITEM({name}) )")
}

/// What `records` do in either form of record `#900`.
fn both_forms(record: &str, check: impl Fn(&str)) {
    check(&format!("#900 = {record};\n"));
    check(&format!("#900 = {};\n", complex(record)));
}

/// `id` held by the representation `#940`, of the type `rep`.
fn held(rep: &str, id: u64) -> String {
    format!("#940 = {rep}('',(#{id}),#{CONTEXT});\n")
}

const OF_A_SHAPE: &str = "MANIFOLD_SURFACE_SHAPE_REPRESENTATION";
const OF_ELSE: &str = "DRAUGHTING_MODEL";

/// The name that the importer has for `#900` in either form.
fn refuses_900(records: &str, keyword: &str) {
    match refuses(records) {
        StepImportError::UnsupportedEntity {
            id: 900,
            keyword: k,
        } => {
            assert!(k.contains(keyword), "{k}");
        }
        other => panic!("{records}\n{}", other.render()),
    }
}

/// A shape is one in either form of its record: `REPRESENTATION_ITEM('')`
/// beside it says nothing.
#[test]
fn an_unread_shape_refuses_in_either_form_of_its_record() {
    let points = "#901 = CARTESIAN_POINT('',(0.,0.,5.));\n\
                  #902 = AXIS2_PLACEMENT_3D('',#901,$,$);\n\
                  #905 = CARTESIAN_POINT('',(1.,0.,5.));\n\
                  #950 = COORDINATES_LIST('',3,((0.,0.,0.),(1.,0.,0.),(0.,1.,0.)));\n\
                  #960 = REPRESENTATION_MAP(#11,#36);\n";
    for record in [
        "PLANE('',#902)",
        "B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#901,#905),(#905,#901)),.UNSPECIFIED.,.F.,.F.,.F.,\
         (2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.)",
        "ADVANCED_FACE('',(),#902,.T.)",
        "OPEN_SHELL('',())",
        "SHELL_BASED_SURFACE_MODEL('',())",
        "MANIFOLD_SOLID_BREP('',#902)",
        "EXTRUDED_AREA_SOLID('',#902,#902,1.)",
        "BLOCK('',#902,1.,1.,1.)",
        "TRIANGULATED_FACE('',#950,3,((0.,0.,1.)),$,(),((1,2,3)))",
        "MAPPED_ITEM('',#960,#902)",
    ] {
        let keyword = record.split_once('(').unwrap().0;
        both_forms(record, |item| {
            let item = format!("{points}{item}");
            refuses_900(&(item.clone() + &held(OF_A_SHAPE, 900)), keyword);
            // In a set, which is what it holds.
            both_forms("GEOMETRIC_SET('',(#905,#910))", |set| {
                let set = item.replace("#900", "#910") + set;
                refuses_900(&(set + &held(OF_A_SHAPE, 900)), "GEOMETRIC_SET");
            });
            says(
                &(item + &held(OF_ELSE, 900)),
                &[(900, Some(940), NotThePartsShape)],
            );
        });
    }
}

#[test]
fn what_bounds_no_material_is_said_in_either_form_of_its_record() {
    let points = "#901 = CARTESIAN_POINT('',(0.,0.,5.));\n";
    for record in [
        "CARTESIAN_POINT('',(1.,0.,5.))",
        "DIRECTION('',(1.,0.,0.))",
        "VECTOR('',#901,1.)",
        "PLANAR_BOX('',1.,1.,#901)",
        "EDGE_LOOP('',())",
        "ORIENTED_EDGE('',*,*,#901,.T.)",
        "PATH('',())",
        "VERTEX_SHELL('',#901)",
        "WIRE_SHELL('',())",
        "CURVE_REPLICA('',#901,#901)",
        "POINT_REPLICA('',#901,#901)",
        "BOUNDARY_CURVE('',(),.F.)",
        "DEGENERATE_PCURVE('',#901,#901)",
        "DEFINED_SYMBOL('',#901,#901)",
        "GEOMETRICAL_TOLERANCE_CALLOUT('',())",
        "DATUM_FEATURE_CALLOUT('',())",
        "TESSELLATED_EDGE('',#901,$,(1,2))",
        "TESSELLATED_WIRE('',(),$)",
        "TESSELLATED_VERTEX('',#901,$,1)",
        "GEOMETRIC_CURVE_SET('',(#901))",
    ] {
        both_forms(record, |item| {
            for rep in [OF_A_SHAPE, OF_ELSE] {
                let records = format!("{points}{item}{}", held(rep, 900));
                says(&records, &[(900, Some(940), NoMaterial)]);
            }
        });
    }
    // A colour or a value has no place to be wrong about.
    for record in [
        "CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM('',(),#36,#36,())",
        "MEASURE_REPRESENTATION_ITEM('',VOLUME_MEASURE(1.),#188)",
    ] {
        both_forms(record, |item| {
            for rep in [OF_A_SHAPE, OF_ELSE] {
                says(&(item.to_owned() + &held(rep, 900)), &[]);
            }
        });
    }
}

/// A kind that the importer has never heard of neither refuses nor passes
/// unsaid, whichever sort of record it is.
#[test]
fn an_unknown_kind_is_said_to_be_unknown() {
    let unknown = [(900, Some(940), Unknown)];
    let both = [(940, None, Unknown), (900, Some(940), Unknown)];
    both_forms("INVENTED_ITEM('',#37)", |item| {
        says(&(item.to_owned() + &held(OF_A_SHAPE, 900)), &unknown);
        // Of a drawing, whatever it is, it is not the part's shape.
        says(
            &(item.to_owned() + &held(OF_ELSE, 900)),
            &[(900, Some(940), NotThePartsShape)],
        );
        says(
            &(item.to_owned() + &held("INVENTED_REPRESENTATION", 900)),
            &both,
        );
        // Beside a face of the part in a set, and beside a surface that was
        // not read.
        let set = |other: u64| {
            format!(
                "{}{}#900 = GEOMETRIC_SET('',(#912,#{other}));\n{}",
                loose(),
                item.replace("#900", "#912"),
                held(OF_A_SHAPE, 900)
            )
        };
        says(
            &set(FACE),
            &[(900, Some(940), Unknown), (903, None, Unheld)],
        );
        refuses_900(&set(903), "GEOMETRIC_SET");
    });
    // Beside the record of a face it is one, of a kind that is not known.
    let face = "#900 = ( ADVANCED_FACE((),#11,.T.) INVENTED_FACE() REPRESENTATION_ITEM('') );\n";
    refuses_900(&(face.to_owned() + &held(OF_A_SHAPE, 900)), "ADVANCED_FACE");
    // A representation, in each form, with a surface and with a face of the
    // part.
    let shape = |rep: &str, item: u64| {
        format!("{}#940 = {rep};\n", loose()).replace("ITEM", &item.to_string())
    };
    for rep in [
        "INVENTED_REPRESENTATION('',(#ITEM),#187,$,1.)",
        "INVENTED_BY_ANOTHER_NAME('',(#ITEM),#187)",
        "( INVENTED_REPRESENTATION() REPRESENTATION('',(#ITEM),#187) SHAPE_REPRESENTATION() )",
    ] {
        says(
            &shape(rep, 903),
            &[(940, None, Unknown), (903, Some(940), Unknown)],
        );
        says(
            &shape(rep, FACE),
            &[
                (940, None, Unknown),
                (FACE, Some(940), Restated),
                (903, None, Unheld),
            ],
        );
    }
    // A relationship of two products, and of two representations.
    let relationships = "#700 = INVENTED_USAGE('','','',#5,#31,$);\n\
         #701 = ( INVENTED_USAGE() PRODUCT_DEFINITION_RELATIONSHIP('','','',#5,#31) );\n\
         #702 = PROMISSORY_USAGE_OCCURRENCE('','','',#5,#31,$);\n\
         #703 = INVENTED_RELATIONSHIP('','',#36,#10);";
    says(
        relationships,
        &[700, 701, 702, 703].map(|id| (id, None, Unknown)),
    );
}

/// A representation is one by its form, whatever its name ends in.
#[test]
fn a_representation_is_known_by_its_form() {
    let name = "TESSELLATED_SHAPE_REPRESENTATION_WITH_ACCURACY_PARAMETERS";
    let tessellated = |link: &str| {
        format!(
            "#950 = COORDINATES_LIST('',3,((0.,0.,0.),(1.,0.,0.),(0.,1.,0.)));\n\
             #951 = TRIANGULATED_FACE('',#950,3,((0.,0.,1.)),$,(),((1,2,3)));\n\
             #952 = TESSELLATED_EDGE('',#950,$,(1,2));\n\
             #953 = TESSELLATED_SOLID('',(#951,#952),{link});\n\
             #954 = {name}('',(#953),#{CONTEXT},$,$,$,$);"
        )
    };
    says(
        &tessellated(&format!("#{SOLID}")),
        &[(953, Some(954), Linked)],
    );
    refuses_item(&tessellated("$"), 953, "TESSELLATED_SOLID");
    // An edge that is linked to nothing beside faces that all are.
    let faces = tessellated("$").replace("((0.,0.,1.)),$", &format!("((0.,0.,1.)),#{FACE}"));
    says(&faces, &[(953, Some(954), Linked)]);
    for rep in ["DRAUGHTING_MODEL", "PRESENTATION_VIEW", "PRESENTATION_AREA"] {
        let plane = format!("{}{}", loose(), held(rep, 903));
        says(&plane, &[(903, Some(940), NotThePartsShape)]);
    }
    for (rep, item) in [
        ("DIRECTION_SHAPE_REPRESENTATION", "DIRECTION('',(0.,0.,1.))"),
        ("PLANAR_SHAPE_REPRESENTATION", "PLANE('',#11)"),
    ] {
        let why = if item.starts_with("PLANE") {
            NotThePartsShape
        } else {
            NoMaterial
        };
        both_forms(item, |item| {
            says(
                &(item.to_owned() + &held(rep, 900)),
                &[(900, Some(940), why)],
            );
        });
    }
}

/// Nothing that a drawing holds refuses the file: not a map that cannot be
/// measured, nor one of another type, nor a body that only it shows.
#[test]
fn a_drawings_representation_never_refuses() {
    let map = format!("#960 = REPRESENTATION_MAP(#{ORIGIN},#{CUBE});\n");
    let camera = format!("#960 = CAMERA_USAGE(#{ORIGIN},#{CUBE});\n");
    let mapped = "#900 = MAPPED_ITEM('',#960,#11);\n";
    let unitless = "#941 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) REPRESENTATION_CONTEXT('','') );\n\
                    #940 = DRAUGHTING_MODEL('',(#900),#941);\n";
    let said = [(900, Some(940), NotThePartsShape)];
    for map in [&map, &camera] {
        for rep in [unitless.to_owned(), held(OF_ELSE, 900)] {
            says(&format!("{map}{mapped}{rep}"), &said);
        }
    }
    let solid = format!(
        "#900 = MANIFOLD_SOLID_BREP('',#{SHELL});\n{}",
        held(OF_ELSE, 900)
    );
    says(&solid, &said);
    // A record that the file does not have.
    says(&held(OF_ELSE, 999), &[(940, None, Unknown)]);
}

/// A body that no representation holds refuses, whatever its kind.
#[test]
fn a_body_in_no_representation_refuses() {
    for record in [
        "SOLID_REPLICA('',#37,#11)",
        "BOOLEAN_RESULT('',.UNION.,#37,#37)",
        "BLOCK('',#11,1.,1.,1.)",
        "HALF_SPACE_SOLID('',#11,.T.)",
        "OPEN_SHELL('',())",
        "TRIANGULATED_SURFACE_SET('',#11,3,(),(),())",
    ] {
        both_forms(record, |item| match refuses(item) {
            StepImportError::Structure { id: 900, what } => {
                assert!(what.contains("no representation holds"), "{what}");
            }
            other => panic!("{}", other.render()),
        });
    }
    // One face or surface encloses nothing, whatever else names it.
    for record in [
        "PLANE('',#11)",
        "FACE_SURFACE('',(),#11,.T.)",
        "TRIANGULATED_FACE('',#11,3,(),$,(),())",
    ] {
        both_forms(record, |item| {
            says(item, &[(900, None, Unheld)]);
            let coloured = item.to_owned() + "#941 = STYLED_ITEM('colour',(),#900);";
            says(&coloured, &[(900, None, Unheld)]);
        });
    }
    // A triangulated one that is linked to a face of the part is of it.
    let linked = format!("#900 = TRIANGULATED_FACE('',#11,3,(),#{FACE},(),());");
    says(&linked, &[(900, None, Linked)]);
    // The part's own faces, set down once more.
    let again = format!("#900 = OPEN_SHELL('',(#{FACE}));");
    says(&again, &[(900, None, Restated)]);
}

/// A copy that a map puts where the part itself stands is in the result only
/// where the assembly leaves the part there.
#[test]
fn a_mapped_copy_of_a_part_that_is_placed_elsewhere_refuses() {
    let copy = format!(
        "#960 = REPRESENTATION_MAP(#{ORIGIN},#{CUBE});\n\
         #900 = MAPPED_ITEM('',#960,#{ORIGIN});\n{}",
        held(OF_A_SHAPE, 900)
    );
    let moved = uses(1) + &place(800, Some(700)) + &copy;
    refuses_900(&moved, "MAPPED_ITEM");
    // One statement of the one part, which goes where the part goes.
    let tie = format!("#970 = SHAPE_REPRESENTATION_RELATIONSHIP('','',#940,#{CUBE});\n");
    let (cubes, said) = import(&beside(&(moved + &tie))).unwrap();
    assert_eq!(cubes, [5.0]);
    assert_eq!(
        said.iter().map(|p| (p.id, p.why)).collect::<Vec<_>>(),
        [(900, Restated)]
    );
    // One that a representation which the assembly moves holds: a copy of the
    // part stands where the map has it, but the one that is mapped does not.
    let at = |id, reps: &str| place(id, None).replace("#36,#10)", reps);
    let held = format!(
        "{}{}{}#960 = REPRESENTATION_MAP(#{ORIGIN},#{CUBE});\n\
         #900 = MAPPED_ITEM('',#960,#{ORIGIN});\n{}",
        at(800, "#36,#10)"),
        at(810, "#36,#940)"),
        at(820, "#940,#10)"),
        held(OF_A_SHAPE, 900)
    );
    let held = held.replacen("(5,0.,0.)", "(0.,0.,0.)", 1);
    refuses_900(&held, "MAPPED_ITEM");
}

/// Two products that one representation is shown as: one placement is one's.
const SHARED: &str = "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#751 = PRODUCT_DEFINITION_SHAPE('','',#750);
#752 = SHAPE_DEFINITION_REPRESENTATION(#751,#36);
#753 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('s','','',#5,#750,$);
";

fn unplaced(records: &str, want: (u64, usize, usize)) {
    match refuses(records) {
        StepImportError::UsesUnplaced {
            id, uses, unplaced, ..
        } => {
            assert_eq!((id, uses, unplaced), want, "{records}");
        }
        other => panic!("{records}\n{}", other.render()),
    }
}

#[test]
fn a_placement_answers_for_one_use_of_one_product() {
    let shared = uses(1) + SHARED;
    unplaced(&(shared.clone() + &place(800, Some(700))), (753, 1, 1));
    unplaced(&(shared.clone() + &place(800, Some(753))), (700, 1, 1));
    unplaced(&(shared.clone() + &place(800, None)), (753, 1, 1));
    unplaced(&shared, (700, 1, 1));
    for links in [[Some(700), Some(753)], [Some(753), None], [None, None]] {
        let both = shared.clone() + &place(800, links[0]) + &place(810, links[1]);
        let (cubes, said) = import(&beside(&both)).unwrap();
        assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]), "{links:?}");
    }
    // A second link to one use is not the other's.
    let linked = place(800, Some(700)) + &place(810, Some(700));
    unplaced(&(uses(2) + &linked), (701, 2, 1));
    // Where it is the only use, one copy is more than the uses say.
    let (cubes, said) = import(&beside(&(uses(1) + &linked))).unwrap();
    assert_eq!(cubes, [5.0, 10.0]);
    let said: Vec<_> = said.iter().map(|p| (p.id, p.why)).collect();
    assert_eq!(said, [(700, PlacedMoreOften)]);
}

/// A placement of one part answers for no use of another, whatever it is
/// linked to.
#[test]
fn a_placement_of_one_part_is_no_place_for_another() {
    let records = uses(1)
        + "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#751 = PRODUCT_DEFINITION_SHAPE('','',#750);
#752 = SHAPE_DEFINITION_REPRESENTATION(#751,#753);
#753 = SHAPE_REPRESENTATION('',(#11,#760),#187);
#754 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('s','','',#5,#750,$);
";
    let other = |id, link| place(id, link).replace("#36,#10)", "#753,#10)");
    // The other part is a cube too, whose records are the first one's.
    let solid = common::freecad_fixture("twobody_importexport");
    let solid = solid
        .lines()
        .find_map(|line| line.trim().strip_prefix("#37 = "))
        .unwrap()
        .to_owned();
    let records = format!("{records}#760 = {solid}\n");
    let right = records + &place(800, Some(700)) + &other(810, Some(754));
    let (cubes, said) = import(&beside(&right)).unwrap();
    assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]));
    let wrong = right
        + "#755 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('t','','',#5,#750,$);\n"
        + &place(820, Some(755));
    unplaced(&wrong, (755, 2, 1));
}

/// A part's copies are counted however the file says whose the shape is, and
/// a placement linked to a use of it says so where no record does.
#[test]
fn a_lost_copy_refuses_however_the_parts_shape_is_stated() {
    let shows = "SHAPE_DEFINITION_REPRESENTATION(#30,#36)";
    let shape = "PRODUCT_DEFINITION_SHAPE('','',#31)";
    let read = |from: &str, to: &str, records: &str| {
        let text = beside(records);
        assert_eq!(text.matches(from).count(), 1, "{from}");
        import(&text.replace(from, to))
    };
    let stated = [
        (
            shows,
            "( PROPERTY_DEFINITION_REPRESENTATION(#30,#36) SHAPE_DEFINITION_REPRESENTATION() )",
        ),
        (
            shape,
            "( PRODUCT_DEFINITION_SHAPE() PROPERTY_DEFINITION('','',#31) )",
        ),
        (shows, "PROPERTY_DEFINITION_REPRESENTATION(#30,#36)"),
    ];
    // Stated by a record that is not read, and so by the link alone.
    let unread = (shows, "ID_ATTRIBUTE('',#36)");
    let lost = |from, to, records: &str| match read(from, to, records) {
        Err(StepImportError::UsesUnplaced {
            uses: 2,
            unplaced: 1,
            ..
        }) => {}
        other => panic!("{to}\n{other:?}"),
    };
    let both = uses(2) + &place(800, Some(700)) + &place(810, Some(701));
    for (from, to) in stated.into_iter().chain([unread]) {
        lost(from, to, &(uses(2) + &place(800, Some(700))));
        let (cubes, said) = read(from, to, &both).unwrap();
        assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]), "{to}");
    }
    for (from, to) in stated {
        lost(from, to, &(uses(2) + &place(800, None)));
    }
    // Used by another definition of the same part.
    let view = |records: String| {
        records.replace("#5,#31,$", "#5,#790,$") + "#790 = PRODUCT_DEFINITION('view','',#6,#9);\n"
    };
    unplaced(&view(uses(2) + &place(800, Some(700))), (701, 2, 1));
    let (cubes, said) = import(&beside(&view(both))).unwrap();
    assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]));
}

/// A sub-assembly that no representation is of has nothing to place: its
/// parts are placed into what holds it, once for each use of it.
#[test]
fn a_sub_assembly_of_no_representation_is_its_parts() {
    let nested = "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#751 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('a','','',#5,#750,$);
#753 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('c','','',#750,#31,$);
";
    let again = "#752 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('b','','',#5,#750,$);\n";
    // Another between the two.
    let deep = nested.replace("#750,#31,$", "#760,#31,$")
        + "#760 = PRODUCT_DEFINITION('design','',#6,#9);\n\
           #761 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('d','','',#750,#760,$);\n";
    for records in [nested, &deep] {
        for link in [Some(753), None] {
            let one = records.to_owned() + &place(800, link);
            let (cubes, said) = import(&beside(&one)).unwrap();
            assert_eq!((cubes, said), (vec![5.0], vec![]), "{one}");
            unplaced(&(one.clone() + again), (753, 2, 1));
            let two = one + again + &place(810, link);
            let (cubes, said) = import(&beside(&two)).unwrap();
            assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]), "{two}");
        }
        says(records, &[(753, None, StatesNoPlace)]);
    }
    // Into a product that does not hold it.
    let elsewhere = "\
#770 = PRODUCT_DEFINITION('design','',#6,#9);
#771 = PRODUCT_DEFINITION_SHAPE('','',#770);
#772 = SHAPE_DEFINITION_REPRESENTATION(#771,#773);
#773 = SHAPE_REPRESENTATION('',(#11),#187);
";
    let placed = place(800, Some(753)).replace("#36,#10)", "#36,#773)");
    unplaced(&format!("{nested}{elsewhere}{placed}"), (753, 1, 1));
    // Held by two products that one representation is of: a place in each.
    let two = "\
#752 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('b','','',#770,#750,$);
#770 = PRODUCT_DEFINITION('design','',#6,#9);
#771 = PRODUCT_DEFINITION_SHAPE('','',#770);
#772 = SHAPE_DEFINITION_REPRESENTATION(#771,#10);
";
    let linked = place(800, Some(753)) + &place(810, Some(753));
    let (cubes, said) = import(&beside(&format!("{nested}{two}{linked}"))).unwrap();
    assert_eq!((cubes, said), (vec![5.0, 10.0], vec![]));
    // The placement of its part says which representation is its own, where
    // no record does, so its two uses are counted by that one's placements.
    let into = place(800, Some(753)).replace("#36,#10)", "#36,#756)");
    let up = |id| place(id, None).replace("#36,#10)", "#756,#10)");
    let own = format!("{nested}{again}{into}#756 = SHAPE_REPRESENTATION('',(#11),#187);\n");
    let (cubes, said) = import(&beside(&format!("{own}{}{}", up(810), up(820)))).unwrap();
    assert_eq!((cubes.len(), said), (2, vec![]));
    unplaced(&(own + &up(810)), (752, 2, 1));
    // One that holds itself ends.
    let itself = nested.replace("#5,#750,$", "#750,#750,$");
    let said = import(&beside(&itself)).unwrap().1;
    assert!(!said.is_empty());
}

/// A placement into one product's representation is no other's.
#[test]
fn a_placement_answers_at_its_own_level() {
    // The cube once in the root and once in a sub-assembly, whose
    // representation is `#756`, and which the root holds in place.
    let nested = "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#751 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('a','','',#5,#750,$);
#752 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('b','','',#5,#31,$);
#753 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('c','','',#750,#31,$);
#754 = PRODUCT_DEFINITION_SHAPE('','',#750);
#755 = SHAPE_DEFINITION_REPRESENTATION(#754,#756);
#756 = SHAPE_REPRESENTATION('',(#11),#187);
";
    let sub = |id, link| place(id, link).replace("#36,#10)", "#36,#756)");
    let up = place(820, Some(751)).replace("#36,#10)", "#756,#10)");
    for links in [[Some(753), Some(752)], [None, None], [Some(753), None]] {
        let wrong = format!("{nested}{up}{}{}", sub(800, links[0]), sub(810, links[1]));
        unplaced(&wrong, (752, 2, 1));
        let right = format!("{nested}{up}{}{}", sub(800, links[0]), place(810, links[1]));
        let (cubes, said) = import(&beside(&right)).unwrap();
        assert_eq!((cubes.len(), said), (2, vec![]), "{links:?}");
    }
}

/// A placement into a representation that is shown as no product's may be
/// any use's of its part, and goes to the one that nothing else answers for.
#[test]
fn a_placement_that_fits_two_uses_goes_to_the_one_that_lacks_it() {
    let into = |id, rep| place(id, None).replace("#36,#10)", &format!("#36,#{rep})"));
    let records = "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#751 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('a','','',#5,#750,$);
#752 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('b','','',#5,#31,$);
#753 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('c','','',#750,#31,$);
#756 = SHAPE_REPRESENTATION('',(#11),#187);
";
    for reps in [[756, 10], [10, 756]] {
        let text = beside(&format!(
            "{records}{}{}",
            into(800, reps[0]),
            into(810, reps[1])
        ));
        let (cubes, said) = import(&text).unwrap();
        assert_eq!((cubes.len(), said), (2, vec![]), "{reps:?}");
    }
    unplaced(&format!("{records}{}", into(800, 756)), (753, 2, 1));
}

/// The one use of a part is where the part stands only if nothing moves it:
/// here the one placement of the cube is into another product.
#[test]
fn a_part_that_is_placed_elsewhere_does_not_stand_for_its_use() {
    let elsewhere = uses(1)
        + "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#754 = PRODUCT_DEFINITION_SHAPE('','',#750);
#755 = SHAPE_DEFINITION_REPRESENTATION(#754,#756);
#756 = SHAPE_REPRESENTATION('',(#11),#187);
";
    for link in [Some(700), None] {
        let placed = place(800, link).replace("#36,#10)", "#36,#756)");
        unplaced(&(elsewhere.clone() + &placed), (700, 1, 1));
    }
}

/// Being held by one assembly makes two parts' shapes no one shape, nor does
/// a tie between two representations that two products are shown as.
#[test]
fn a_part_with_no_shape_is_not_its_neighbours() {
    let records = uses(1)
        + "\
#750 = PRODUCT_DEFINITION('design','',#6,#9);
#751 = PRODUCT_DEFINITION_SHAPE('','',#750);
#752 = SHAPE_DEFINITION_REPRESENTATION(#751,#753);
#753 = SHAPE_REPRESENTATION('',(#11),#187);
#754 = SHAPE_REPRESENTATION_RELATIONSHIP('','',#753,#10);
#758 = SHAPE_REPRESENTATION_RELATIONSHIP('','',#753,#36);
#755 = SHAPE_REPRESENTATION_RELATIONSHIP('','',#36,#10);
#756 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('a','','',#5,#750,$);
#757 = NEXT_ASSEMBLY_USAGE_OCCURRENCE('b','','',#5,#750,$);
";
    says(
        &records,
        &[
            (756, None, NoShapeRead),
            (757, None, NoShapeRead),
            (700, None, StatesNoPlace),
        ],
    );
}
