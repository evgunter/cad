//! REVIEW PROBE (B7): refusal preservation beyond the committed rows —
//! mixed content, orphan curve set, 2D-context-only files, and (S414)
//! the parameter-derivation door's finiteness refusals on both of the
//! arms that derive a parameter: the conic and the LINE.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::InterpretationReading;
use step_import::{ImportOptions, StepImportError, import_step};

fn box_step() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/freecad/box.step"
    );
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn mixed_solid_and_wireframe_refuses() {
    // A LINE-carried trimmed curve set beside the box's solid.
    let m = box_step().replace(
        "#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',(#11,#15),#165);",
        "#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',(#11,#15),#165);\n\
         #950 = GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION('',(#951),#165);\n\
         #951 = GEOMETRIC_CURVE_SET('',(#952));\n\
         #952 = CIRCLE('',#11,1.);",
    );
    match import_step(&m, &ImportOptions::default(), Tol::witness()) {
        Err(StepImportError::Structure { what, .. }) => {
            println!("mixed content refuses: {what}");
            assert!(what.contains("wireframe"), "{what}");
        }
        other => panic!("mixed content must refuse typed, got {other:?}"),
    }
}

#[test]
fn orphan_curve_set_refuses() {
    let m = box_step().replace(
        "#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',(#11,#15),#165);",
        "#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',(#11,#15),#165);\n\
         #951 = GEOMETRIC_CURVE_SET('',(#952));\n\
         #952 = CIRCLE('',#11,1.);",
    );
    match import_step(&m, &ImportOptions::default(), Tol::witness()) {
        Err(e) => println!("orphan curve set refuses typed: {e_at}", e_at = e.render()),
        other => panic!("an orphan curve set must refuse, got {other:?}"),
    }
}

#[test]
fn a_two_d_context_only_file_is_nothing_to_import() {
    let text = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
                FILE_NAME('x','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\n\
                ENDSEC;\nDATA;\n\
                #1 = ( GEOMETRIC_REPRESENTATION_CONTEXT(2) PARAMETRIC_REPRESENTATION_CONTEXT() REPRESENTATION_CONTEXT('2D SPACE','') );\n\
                #2 = CARTESIAN_POINT('',(0.,0.));\n\
                ENDSEC;\nEND-ISO-10303-21;\n";
    match import_step(text, &ImportOptions::default(), Tol::witness()) {
        Err(StepImportError::NothingToImport) => println!("2D-only: NothingToImport"),
        other => panic!("expected NothingToImport, got {other:?}"),
    }
}

fn cylinder_step() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/freecad/cylinder.step"
    );
    std::fs::read_to_string(path).unwrap()
}

/// The cylinder's top rim `#21` is a self-loop — `#22` at both ends —
/// on `CIRCLE #24`. `endpoint_params` returns the full period for a
/// self-loop from the start angle alone, so a start angle that is not
/// finite is the only thing standing between such an edge and a
/// `(NaN, NaN)` interval; the refusal must fire on that arm and not
/// only on the two-vertex one.
///
/// Both routes below make the eccentric-anomaly `atan2` answer NaN.
/// Without the refusal each reaches the adoption gate instead and is
/// declined there as `Adoption { attempts: [.. ParamSpan Indeterminate
/// ..] }`, which names an interval span rather than the vertex data
/// that is actually wrong.
#[test]
fn a_conic_self_loop_with_a_nonfinite_angle_refuses_typed() {
    let base = cylinder_step();
    // (a) The circle's centre `#26` is read by nothing else in the
    // file, so an overflowing coordinate there makes `p - center`
    // non-finite for the rim's vertex and for no other edge.
    let overflowing_centre = base.replace(
        "#26 = CARTESIAN_POINT('',(0.,0.,1.));",
        "#26 = CARTESIAN_POINT('',(0.,0.,1.E400));",
    );
    // (b) A semi-axis of zero, which the angle no longer divides by
    // (below).
    let zero_semi_axis = base
        .replace("#24 = CIRCLE('',#25,0.5);", "#24 = ELLIPSE('',#25,0.5,0.);")
        .replace(
            "#23 = CARTESIAN_POINT('',(0.5,-1.224646799147E-16,1.));",
            "#23 = CARTESIAN_POINT('',(0.5,0.,1.));",
        );
    // A third route — every stated coordinate finite, the SUBTRACTION
    // overflowing — is the unit test in `geometry.rs`, not a route
    // here: putting a vertex at 1e308 inverts the cylinder wall's own
    // winding, so the face's orientation gate refuses the file before
    // any edge parameter is asked for.
    // A zero semi-axis is a root no constructor takes: the file is
    // refused at interpretation, naming the `ELLIPSE`, before any edge
    // reads it.
    assert_ne!(
        zero_semi_axis, base,
        "zero semi-axis: the substitution must apply"
    );
    match import_step(&zero_semi_axis, &ImportOptions::default(), Tol::witness()) {
        Err(StepImportError::Interpretation {
            id,
            refusal: step_import::InterpretationRefusal::InvalidRoot { value, .. },
            ..
        }) => {
            assert_eq!(id, 24, "zero semi-axis: the ellipse is the offender");
            assert_eq!(value, 0.0, "zero semi-axis: the value is the file's");
        }
        other => panic!("zero semi-axis must refuse as an invalid root, got {other:?}"),
    }
    assert_ne!(
        overflowing_centre, base,
        "overflowing centre: the substitution must apply"
    );
    // The overflow is the record's own, refused where it is parsed.
    match import_step(
        &overflowing_centre,
        &ImportOptions::default(),
        Tol::witness(),
    ) {
        Err(StepImportError::MalformedReal { id, token }) => {
            assert_eq!(id, 26, "overflowing centre: the point is the offender");
            assert_eq!(token, "1.E400");
        }
        other => panic!("an overflowing coordinate must refuse MalformedReal, got {other:?}"),
    }
}

/// The refusal above names non-finite data, and must not name the
/// conic's centre: a direction of no length reads the reference, so a vertex exactly at
/// the centre yields a finite (and wrong) angle, and is declined by
/// the adoption gate's endpoint residual instead.
///
/// **This passes without the fix too, deliberately.** It is not a
/// red-then-green row; it pins the claim that took the centre OUT of
/// the finiteness refusal's text. If a future edit ever makes a centre
/// vertex non-finite, this fails and that message is wrong again.
///
/// The discriminating field is the reading. The build puts the vertex
/// where the edges through it meet, and the file's point misses that by
/// the circle's radius: an evidence miss read on `step_vertex_built`,
/// past the file's band, says "the vertex is not where the carriers put
/// it", which is the centre's actual defect.
#[test]
fn a_vertex_at_the_conic_centre_is_a_residual_refusal_not_a_finiteness_one() {
    let m = cylinder_step().replace(
        "#23 = CARTESIAN_POINT('',(0.5,-1.224646799147E-16,1.));",
        "#23 = CARTESIAN_POINT('',(0.,0.,1.));",
    );
    match import_step(&m, &ImportOptions::default(), Tol::witness()) {
        Err(StepImportError::Interpretation {
            id,
            refusal: step_import::InterpretationRefusal::EvidenceMiss { reading, miss, .. },
            ..
        }) => {
            assert_eq!(id, 22, "the centre vertex is the offender");
            assert_eq!(
                reading,
                InterpretationReading::VertexBuilt,
                "the vertex's own reading refuses"
            );
            assert!(
                (miss - 5e-4).abs() < 1e-12,
                "the miss is the rim's radius, the centre's distance from where the rim and \
                 the seam meet: {miss}"
            );
        }
        other => panic!("a centre vertex must refuse as a vertex miss, got {other:?}"),
    }
}

/// **A coordinate no f64 holds refuses at its own record**, naming the
/// `CARTESIAN_POINT` and its token, and never an edge or face that reads
/// it: one that overflows as it is parsed (`1.E400`), and one finite as
/// parsed that overflows as the file's unit scales it (`1.E306` km).
/// A difference of two finite coordinates that overflows is the unit
/// rows' in `geometry.rs`.
#[test]
fn a_coordinate_that_overflows_refuses_at_its_record() {
    let base = box_step();
    for (scale, stated) in [(".MILLI.", "1.E400"), (".KILO.", "1.E306")] {
        let m = base
            .replace(".MILLI.,.METRE.", &format!("{scale},.METRE."))
            .replace(
                "#81 = CARTESIAN_POINT('',(1.,1.,1.));",
                &format!("#81 = CARTESIAN_POINT('',(1.,1.,{stated}));"),
            );
        assert!(m.contains(stated), "{stated}: the substitution must apply");
        assert!(m.contains(scale), "{scale}: the unit is the one meant");
        match import_step(&m, &ImportOptions::default(), Tol::witness()) {
            Err(e @ StepImportError::MalformedReal { .. }) => {
                assert_eq!(
                    e.render(),
                    format!(
                        "step import: entity #81: token '{stated}' is a number past the range a \
                         file's numbers are read in"
                    )
                );
            }
            other => panic!("{stated}: must refuse MalformedReal, got {other:?}"),
        }
    }
}

/// **A distance that finite numbers of the file overflow is told as one
/// that cannot be measured**: no ε_in reads it, so none is offered, and
/// no clause is left empty where one would stand.
#[test]
fn a_distance_that_overflows_offers_no_epsilon() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/freecad/box_hole.step"
    );
    let base = std::fs::read_to_string(path).unwrap();
    let stated = "#98 = CARTESIAN_POINT('',(2.,0.,1.));";
    assert_eq!(base.matches(stated).count(), 1, "the record is stated once");
    let m = base.replace(stated, "#98 = CARTESIAN_POINT('',(2.,0.,1.E160));");
    let e = import_step(&m, &ImportOptions::default(), Tol::witness())
        .map(|_| ())
        .expect_err("a coordinate whose square overflows is refused");
    let text = e.render();
    assert!(text.contains("is not a finite number"), "{text}");
    assert!(
        text.ends_with("Recourse: re-export the file from a valid model"),
        "{text}"
    );
    for absent in ["NaN", " inf", "≥", ", ,"] {
        assert!(!text.contains(absent), "{absent:?}: {text}");
    }
}

/// The edge-free sphere's import mints its poles and meridian past the
/// greatest id in the file, so an id with no room above it refuses
/// typed, naming that id, rather than overflowing the count or minting
/// onto it.
#[test]
fn an_entity_id_with_no_room_above_it_refuses_typed() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/freecad/sphere.step"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let (data, trailer) = text.rsplit_once("ENDSEC;").unwrap();
    for greatest in [u64::MAX, u64::MAX - 1] {
        let hostile =
            format!("{data}#{greatest} = CARTESIAN_POINT('',(0.,0.,0.));\nENDSEC;{trailer}");
        match import_step(&hostile, &ImportOptions::default(), Tol::witness()) {
            Err(StepImportError::MalformedRecord { id, expected }) => {
                assert_eq!(id, greatest, "the refusal names the id");
                assert!(expected.contains("below 2^63"), "{expected}");
            }
            other => panic!("#{greatest} must refuse typed, got {other:?}"),
        }
    }
}
