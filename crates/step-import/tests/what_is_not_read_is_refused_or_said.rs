//! **Whatever a file states about a shape that the import does not read is
//! refused or reported** (`[import]`): refused where the shape returned
//! would be wrong without it, and otherwise on `passed_over`.
//!
//! The witnesses are written here from FreeCAD's two-part file, cut down to
//! its 1 mm cube, `[0,1]³`, with one more statement beside it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use geom_core::Tol;
use step_import::PassedOverWhy::{NoMaterial, NotThePartsShape, Restated, StatesNoPlace};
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
                i.placement.map_or(0.0, |m| (m.translation.x * 1e3).round())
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
    let said = [(953, Some(954), Restated)];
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
        "{SHEET}#931 = GEOMETRIC_SET('',(#904,#901));\n\
         #940 = GEOMETRICALLY_BOUNDED_SURFACE_SHAPE_REPRESENTATION('',(#931),#{CONTEXT});"
    );
    says(&curves, &[(931, Some(940), NoMaterial)]);
    let plane = format!(
        "{SHEET}#940 = CONSTRUCTIVE_GEOMETRY_REPRESENTATION('',(#903,#{ORIGIN}),#{CONTEXT});"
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
    match refuses(nested) {
        StepImportError::UsesUnplaced {
            id: 751,
            part: 750,
            uses: 2,
            unplaced: 2,
        } => {}
        other => panic!("{}", other.render()),
    }
    // One that has no shape at any level is missing from nothing.
    let empty = nested.replace("#750,#31,$", "#750,#750,$");
    says(&empty, &[]);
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
        owned(&[(86, "MAPPED_ITEM", Restated)])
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
            (247, "PAIR_REPRESENTATION_RELATIONSHIP", NotThePartsShape),
            (299, "PAIR_REPRESENTATION_RELATIONSHIP", NotThePartsShape),
            (312, "INTERPOLATED_CONFIGURATION_SEQUENCE", NotThePartsShape),
        ])
    );
}
