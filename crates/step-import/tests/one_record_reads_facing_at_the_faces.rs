//! **Two records of one surface become one, by what the faces are**
//! (`step_import`'s `one_record`): a face's facing is its record's normal
//! composed with its sense, faces facing opposite ways are never asked,
//! the locus is read at the faces and never at the records' stored
//! origins, and a distance in the file's band refuses at an edge between
//! the two.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::InterpretationReading;
use step_import::{
    ImportOptions, InterpretationRefusal, NormalizationKind, StepImport, StepImportError,
    import_step,
};

use crate::common::freecad_fixture;

fn import_at(text: &str, eps_in: Option<f64>) -> Result<StepImport, StepImportError> {
    let options = ImportOptions { eps_in };
    import_step(text, &options, Tol::witness())
}

fn import(text: &str) -> Result<StepImport, StepImportError> {
    import_at(text, None)
}

/// `text` with `old` replaced by `new`, which must occur.
fn with(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the fixture states {old}");
    text.replace(old, new)
}

/// The one-record joins an import reports.
fn joins(imported: &StepImport) -> Vec<(u64, u64)> {
    imported
        .normalizations()
        .iter()
        .filter_map(|n| match n.kind {
            NormalizationKind::OneRecord { kept, joined, .. } => Some((kept, joined)),
            _ => None,
        })
        .collect()
}

/// The distinct plane surfaces the shipped body wears.
fn planes(imported: &StepImport) -> usize {
    let StepImport::Solid { body, .. } = imported else {
        panic!("a solid")
    };
    let mut planes = std::collections::BTreeSet::new();
    for (_, face) in body.faces() {
        if matches!(
            body.get_surface(face.surface),
            Ok(geom::Surface::Plane { .. })
        ) {
            planes.insert(face.surface);
        }
    }
    planes.len()
}

/// The band's zero the FreeCAD fixtures are read at: their declared
/// 1e-7 mm, floored at the run's ε.
fn zero() -> f64 {
    1e-10_f64.max(Tol::witness().eps())
}

/// FreeCAD states opposite sides of a box on planes of one normal with
/// opposite senses. Those faces face opposite ways, so however coarse
/// the file's band (here up to twice the box's side), they are never
/// asked whether they are one locus: no join, no ambiguity.
#[test]
fn a_boxs_opposite_sides_are_never_asked() {
    for eps_in in [2e-4, 5e-4, 2e-3] {
        match import_at(&freecad_fixture("box"), Some(eps_in)) {
            Ok(imported) => assert!(
                joins(&imported).is_empty(),
                "ε_in {eps_in}: no join of opposite sides: {:?}",
                joins(&imported)
            ),
            Err(e) => assert!(
                !e.render()
                    .contains(&InterpretationReading::OneRecord.to_string()),
                "ε_in {eps_in}: opposite sides are never asked: {}",
                e.render()
            ),
        }
    }
}

/// The union's top face `#202` restated on a plane of the opposite
/// normal with its sense flipped: the same face, facing the same way, so
/// it joins its coplanar sibling as before, its sense restated so its
/// material side is unchanged, and the body is the union's.
#[test]
fn a_face_restated_on_an_antiparallel_record_joins_facing_the_same_way() {
    let restated = with(
        &with(
            &freecad_fixture("fuse_boxes"),
            "#224 = DIRECTION('',(0.,0.,1.));",
            "#224 = DIRECTION('',(0.,0.,-1.));",
        ),
        "#202 = ADVANCED_FACE('',(#203),#221,.T.);",
        "#202 = ADVANCED_FACE('',(#203),#221,.F.);",
    );
    let imported = import(&restated).unwrap_or_else(|e| panic!("imports: {}", e.render()));
    let plain = import(&freecad_fixture("fuse_boxes")).unwrap();
    assert_eq!(joins(&imported).len(), 4, "the four joins stand");
    assert_eq!(planes(&imported), 10, "one surface per flat side");
    let volume = |i: &StepImport| {
        let StepImport::Solid { body, .. } = i else {
            panic!("a solid")
        };
        topo::test_support::pinned_volume(
            "the measured body",
            &topo::test_support::finished(
                "the measured body",
                body.clone().into_body(),
                Tol::witness(),
            ),
            Tol::witness(),
        )
        .volume
    };
    let (v, w) = (volume(&imported), volume(&plain));
    assert!(
        (v - w).abs() <= 1e-12 * w.abs(),
        "the same solid: {v} vs {w}"
    );
}

/// The records' stored origins say nothing: the top's plane record
/// restated with its origin moved within the plane joins as before.
#[test]
fn a_records_origin_off_the_faces_within_the_plane_still_joins() {
    let moved = with(
        &freecad_fixture("fuse_boxes"),
        "#223 = CARTESIAN_POINT('',(0.,0.,1.));",
        "#223 = CARTESIAN_POINT('',(5.,-3.,1.));",
    );
    let imported = import(&moved).unwrap_or_else(|e| panic!("imports: {}", e.render()));
    assert_eq!(joins(&imported).len(), 4, "the four joins stand");
}

/// The top's plane record raised three band zeros off its faces: its
/// faces and its sibling's read in the file's band and share an edge, so
/// the edge refuses that ambiguity, naming a record, with the ε_in that
/// would read the two one.
#[test]
fn a_record_in_the_files_band_of_its_sibling_refuses() {
    let dz_mm = 3.0 * zero() * 1e3;
    let raised = with(
        &freecad_fixture("fuse_boxes"),
        "#223 = CARTESIAN_POINT('',(0.,0.,1.));",
        &format!("#223 = CARTESIAN_POINT('',(0.,0.,{:e}));", 1.0 + dz_mm),
    );
    match import(&raised) {
        Err(StepImportError::Interpretation {
            refusal: InterpretationRefusal::Ambiguous { reading, gap, .. },
            ..
        }) => {
            assert_eq!(reading, InterpretationReading::OneRecord);
            assert!(
                (gap - 3.0 * zero()).abs() <= 0.01 * zero(),
                "the gap is the raise: {gap}"
            );
        }
        other => panic!("an in-band one-record ambiguity, got {other:?}"),
    }
}

/// **Records that part over their faces do not join, though their edges
/// lie on both.** The top's plane records are restated. One is tilted about
/// the x axis through its origin, with every edge left where it is (the
/// first stated, by `#126`, or a later, by `#224`). Or all three move by
/// 0.8 band zeros, two up and one down, which leaves every edge within the
/// zero of each. At an edge they share the file refuses.
#[test]
fn records_that_part_over_their_faces_do_not_join_for_edges_on_both() {
    // A sibling's far corner stands up to 1.5 mm from the record's origin
    // along y.
    let tilt = 3.0 * zero() / 1.5e-3;
    let tilted = |direction: &str| {
        with(
            &freecad_fixture("fuse_boxes"),
            &format!("{direction} = DIRECTION('',(0.,0.,1.));"),
            &format!("{direction} = DIRECTION('',(0.,{tilt:e},1.));"),
        )
    };
    let off_mm = 0.8 * zero() * 1e3;
    let parted = [
        ("#125 = CARTESIAN_POINT('',(0.,0.", off_mm),
        ("#223 = CARTESIAN_POINT('',(0.,0.", -off_mm),
        ("#335 = CARTESIAN_POINT('',(0.5,0.5", off_mm),
    ]
    .into_iter()
    .fold(freecad_fixture("fuse_boxes"), |text, (origin, off)| {
        with(
            &text,
            &format!("{origin},1.));"),
            &format!("{origin},{:e}));", 1.0 + off),
        )
    });
    for (what, text, read) in [
        (
            "#126 tilted",
            tilted("#126"),
            InterpretationReading::EdgeOnDescription,
        ),
        (
            "#224 tilted",
            tilted("#224"),
            InterpretationReading::OneRecord,
        ),
        (
            "the planes parted",
            parted,
            InterpretationReading::OneRecord,
        ),
    ] {
        match import(&text) {
            Err(e) => assert!(
                e.render().contains(&format!("({read})")),
                "{what}: {}",
                e.render()
            ),
            Ok(imported) => panic!("{what}: it imports: {:?}", joins(&imported)),
        }
    }
}
