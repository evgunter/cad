//! Adversarial review probes for M7-2, adopted by merge from the
//! `review/m7-2` branch (authorship kept). The two `a1_*torus*` probes
//! that failed deliberately there now assert the fix.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, StepImportError, import_step};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/freecad/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// `text` with `stated` replaced by `planted`, once `text` is seen to
/// state it: a plant that hits nothing tests the sound file.
fn planted(text: &str, stated: &str, planted: &str) -> String {
    assert!(
        text.contains(stated),
        "the fixture no longer states {stated}"
    );
    text.replace(stated, planted)
}

/// The refusal of `text`, which must be the at-rest gate's and say `what`.
fn refused_at_rest(text: &str, what: &str) {
    match import_step(text, &ImportOptions::default(), Tol::witness()) {
        Err(e) => {
            let s = e.render();
            assert!(
                s.contains("at-rest validation gate") && s.contains(what),
                "expected the at-rest gate to say {what:?}: {s}"
            );
        }
        Ok(_) => panic!("imported, where the gate must say {what:?}"),
    }
}

/// The volume of the solid `text` imports as.
fn imported_volume(text: &str) -> f64 {
    match import_step(text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => {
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
        }
        Ok(_) => panic!("wireframe"),
        Err(e) => panic!("must import: {}", e.render()),
    }
}

/// A3, **retired** (the #89 in-band landing): at eps=1e-7 cone_trunc
/// imports AND all three tiers are green. The landing was a
/// dimensional-metering defect, not a scale/ε fact: `du_of_rims`
/// metered the cone's rim-level difference — already a slant LENGTH —
/// by `× arm`, manufacturing an area-dimensioned margin
/// (5.590169943747308e-7 = separation √5/2 mm × arm 0.5 mm, m²) that
/// sat inside `Band { 1e-7, 1e-6 }`. Metered honestly (bare), the
/// margin is the rim separation itself, ≈1.118e-3 m — decisively out
/// of that band. Scale-linearity of the fixed margin is pinned at
/// `geom-brep/tests/rim_dim_scale_twins.rs`.
#[test]
fn a3_cone_trunc_all_tiers_green_at_1e7_landing_retired() {
    let eps = geom_core::Tol::witness().get().eps;
    if eps != 1e-7 {
        println!("a3: SKIP (needs CAD_TOLERANCE_EPS=1e-7, have {eps:e})");
        return;
    }
    let imp = import_step(
        fixture("cone_trunc"),
        &ImportOptions::default(),
        Tol::witness(),
    )
    .unwrap();
    let StepImport::Solid { body, .. } = imp else {
        panic!("wireframe")
    };
    assert_eq!(topo::validate(&*body), Ok(()));
    assert_eq!(topo::validate_closed(&*body), Ok(()));
    let g = topo::validate_geometric(&*body, Tol::witness());
    println!("a3 tier3 result: {g:?}");
    assert_eq!(g, Ok(()), "the in-band landing is retired: tier 3 is green");
}

/// A3 sweep: every FreeCAD fixture imports as a solid that all three
/// tiers pass, at every ε.
#[test]
fn a3_sweep_all_tiers() {
    for name in [
        "box",
        "cylinder",
        "cone_trunc",
        "cone_apex",
        "sphere",
        "torus",
        "box_hole",
        "fuse_boxes",
        "box_fillet_edge",
        "box_fillet_corner",
        "compound_two",
        "box_importexport",
        "twobody_importexport",
    ] {
        match import_step(fixture(name), &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => {
                assert_eq!(topo::validate(&*body), Ok(()), "{name}");
                assert_eq!(topo::validate_closed(&*body), Ok(()), "{name}");
                assert_eq!(
                    topo::validate_geometric(&*body, Tol::witness()),
                    Ok(()),
                    "{name}"
                );
            }
            Ok(_) => panic!("{name}: wireframe"),
            Err(e) => panic!("{name}: refused: {}", e.render()),
        }
    }
}

/// A1, **resolved**: an inside-out torus (face sense flipped, loop
/// left alone) is REFUSED typed. The whole torus adopts as its one
/// stated face, and the curved sense gate reads its winding off the
/// loop's cyclic order — the only place a fundamental polygon's
/// winding lives — through the face's chart Green form, so the
/// inversion is a disagreement between the face's bit and its loop.
#[test]
fn a1_inside_out_torus_cannot_slip_through() {
    let text = planted(
        &fixture("torus"),
        "#17 = ADVANCED_FACE('',(#18),#38,.T.);",
        "#17 = ADVANCED_FACE('',(#18),#38,.F.);",
    );
    let err = import_step(&text, &ImportOptions::default(), Tol::witness())
        .expect_err("an inside-out torus must not import at all");
    let text = err.render();
    assert!(
        text.contains("a curved face is inside-out"),
        "the refusal must name the inversion: {text}"
    );
}

/// A1, **resolved**: the same inversion stated the other way — loop
/// reversed via `FACE_BOUND .F.`, sense left alone — refuses too.
#[test]
fn a1_reversed_bound_torus() {
    let text = planted(
        &fixture("torus"),
        "#18 = FACE_BOUND('',#19,.T.);",
        "#18 = FACE_BOUND('',#19,.F.);",
    );
    let err = import_step(&text, &ImportOptions::default(), Tol::witness())
        .expect_err("a reversed-bound torus is inside out and must not import");
    assert!(
        err.render().contains("a curved face is inside-out"),
        "{err_at}",
        err_at = err.render()
    );
}

/// A1 control: a box face with its sense flipped, which nothing
/// normalizes, is refused by the at-rest gate.
#[test]
fn a1_control_box_face_sense_flip() {
    let text = planted(
        &fixture("box"),
        "#17 = ADVANCED_FACE('',(#18),#52,.F.);",
        "#17 = ADVANCED_FACE('',(#18),#52,.T.);",
    );
    refused_at_rest(&text, "a flat face's boundary runs the wrong way round");
}

/// A1 control: sphere with flipped face sense (EdgeFreeSphere path) is
/// the ball's complement.
#[test]
fn a1_control_sphere_sense_flip() {
    let text = planted(
        &fixture("sphere"),
        "#17 = ADVANCED_FACE('',(#18),#22,.T.);",
        "#17 = ADVANCED_FACE('',(#18),#22,.F.);",
    );
    refused_at_rest(&text, "a solid encloses negative volume");
}

/// A1, **resolved**: neither single flip reaches a volume at all now —
/// there is no body to measure, which is the point. (Before the fix
/// both produced `+1.2337005501361696e-9`, bit-identical to the
/// correct torus.)
#[test]
fn a1_flipped_torus_volume() {
    for (label, from, to) in [
        (
            "sense",
            "#17 = ADVANCED_FACE('',(#18),#38,.T.);",
            "#17 = ADVANCED_FACE('',(#18),#38,.F.);",
        ),
        (
            "bound",
            "#18 = FACE_BOUND('',#19,.T.);",
            "#18 = FACE_BOUND('',#19,.F.);",
        ),
    ] {
        let text = planted(&fixture("torus"), from, to);
        let err = import_step(&text, &ImportOptions::default(), Tol::witness())
            .err()
            .unwrap_or_else(|| panic!("a1vol {label}: imported, so it was laundered"));
        println!("a1vol {label}: refused — {err_at}", err_at = err.render());
    }
}

/// A1: the CONSISTENTLY inverted statement — sense AND bound both
/// flipped — is a consistent face whose normal opposes the torus's
/// surface normal (ISO 10303-42's `same_sense`), so its material is
/// outside the tube: the complement of the ring, an inside-out outer
/// shell. It adopts as stated, its bit and its loop agree, and the
/// at-rest gate refuses the solid's negative volume.
#[test]
fn a1_double_flipped_torus() {
    let text = fixture("torus")
        .replace(
            "#17 = ADVANCED_FACE('',(#18),#38,.T.);",
            "#17 = ADVANCED_FACE('',(#18),#38,.F.);",
        )
        .replace(
            "#18 = FACE_BOUND('',#19,.T.);",
            "#18 = FACE_BOUND('',#19,.F.);",
        );
    let err = import_step(&text, &ImportOptions::default(), Tol::witness())
        .expect_err("the ring's complement is no solid to import");
    assert!(
        err.render().contains("a solid encloses negative volume"),
        "{err_at}",
        err_at = err.render()
    );
}

/// A1, **resolved**: the original imports; the sense-flip does not.
#[test]
fn a1_flipped_torus_body_sense() {
    let Ok(StepImport::Solid { body, .. }) =
        import_step(fixture("torus"), &ImportOptions::default(), Tol::witness())
    else {
        panic!("the stated torus imports")
    };
    let senses: Vec<bool> = body.faces().map(|(_, f)| f.sense.same_sense()).collect();
    println!("a1sense orig: senses={senses:?}");
    let flipped = planted(
        &fixture("torus"),
        "#17 = ADVANCED_FACE('',(#18),#38,.T.);",
        "#17 = ADVANCED_FACE('',(#18),#38,.F.);",
    );
    assert!(
        import_step(&flipped, &ImportOptions::default(), Tol::witness()).is_err(),
        "the sense-flip has no body to carry a sense at all"
    );
}

/// A1, **resolved**: the bound-flip torus has no body either.
#[test]
fn a1_bound_flip_torus_senses() {
    let text = planted(
        &fixture("torus"),
        "#18 = FACE_BOUND('',#19,.T.);",
        "#18 = FACE_BOUND('',#19,.F.);",
    );
    assert!(import_step(&text, &ImportOptions::default(), Tol::witness()).is_err());
}

/// A1 control: a reversed FACE_BOUND on a box face is refused.
#[test]
fn a1_control_box_bound_flip() {
    let text = planted(
        &fixture("box"),
        "#18 = FACE_BOUND('',#19,.F.);",
        "#18 = FACE_BOUND('',#19,.T.);",
    );
    let err = import_step(&text, &ImportOptions::default(), Tol::witness())
        .expect_err("a reversed bound must not import");
    assert!(
        matches!(err, StepImportError::Topology { id: 21, .. })
            && err.render().contains("traversed exactly twice per shell"),
        "{}",
        err.render()
    );
}

/// A1: inside-out cone_apex plants (sense flip; bound flip).
#[test]
fn a1_inside_out_cone_apex() {
    let orig = fixture("cone_apex");
    for (label, from, to) in [
        (
            "sense",
            "#17 = ADVANCED_FACE('',(#18),#38,.T.);",
            "#17 = ADVANCED_FACE('',(#18),#38,.F.);",
        ),
        (
            "bound",
            "#18 = FACE_BOUND('',#19,.T.);",
            "#18 = FACE_BOUND('',#19,.F.);",
        ),
    ] {
        let text = orig.replace(from, to);
        assert_ne!(text, orig, "{label}: replacement must hit");
        match import_step(&text, &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => {
                let v = topo::mass_properties(
                    &topo::test_support::finished(
                        "the measured body",
                        body.clone().into_body(),
                        Tol::witness(),
                    ),
                    Tol::witness(),
                    topo::test_support::pinned_resolution(Tol::witness()),
                )
                .map(|p| p.enclosure.volume);
                println!(
                    "a1ca {label}: imported t3={:?} vol={:?}",
                    topo::validate_geometric(&*body, Tol::witness()),
                    v
                );
                panic!("a1ca {label}: an inside-out cone_apex must refuse pre-body (M6-6 rider)");
            }
            Ok(_) => panic!("wireframe"),
            Err(e) => {
                let s = e.render();
                println!("a1ca {label} refused: {}", &s[..s.len().min(110)]);
                // PINNED (M6-6): the sense flip refuses with the
                // orientation-inverted diagnosis, pre-body. (The bound
                // flip already refused structurally — traversal parity
                // — before the rider; that arm stays a typed refusal.)
                if label == "sense" {
                    assert!(
                        s.contains("ORIENTATION-INVERTED"),
                        "sense flip must carry the orientation-inverted diagnosis: {s}"
                    );
                }
            }
        }
    }
}

/// A1: sense-flipped cone_apex — the body never exists to carry the
/// flip: the chart-singularity normalization reads the stated sense
/// against the side of the loop its seam lies on and refuses an
/// inverted face PRE-BODY.
#[test]
fn a1_cone_apex_flip_senses() {
    let text = planted(
        &fixture("cone_apex"),
        "#17 = ADVANCED_FACE('',(#18),#38,.T.);",
        "#17 = ADVANCED_FACE('',(#18),#38,.F.);",
    );
    let err = import_step(&text, &ImportOptions::default(), Tol::witness())
        .err()
        .unwrap_or_else(|| panic!("an inside-out cone_apex must refuse pre-body (M6-6 rider)"));
    let s = err.render();
    println!("a1cas refused: {}", &s[..s.len().min(110)]);
    assert!(
        s.contains("ORIENTATION-INVERTED") && s.contains("#17"),
        "the refusal must name the face and the inversion: {s}"
    );
}

/// A1 control: sense-flipped cylinder lateral face (no normalization).
#[test]
fn a1_control_cylinder_sense_flip() {
    let orig = fixture("cylinder");
    let text = orig.replace(
        "#17 = ADVANCED_FACE('',(#18),#45,.T.);",
        "#17 = ADVANCED_FACE('',(#18),#45,.F.);",
    );
    assert_ne!(text, orig);
    // PINNED (M6-6): the live hole this control found — a flipped
    // cylinder lateral imported tier-3 GREEN with positive volume —
    // is closed from both sides: the kernel's check-6 curved arm
    // refuses the body, and the import rider refuses pre-body.
    let err = import_step(&text, &ImportOptions::default(), Tol::witness())
        .err()
        .unwrap_or_else(|| panic!("an inside-out cylinder wall must refuse pre-body (M6-6 rider)"));
    let s = err.render();
    println!("a1cyl refused: {}", &s[..s.len().min(110)]);
    assert!(
        s.contains("ORIENTATION-INVERTED") && s.contains("#17"),
        "the refusal must name the face and the inversion: {s}"
    );
}

/// A5, **resolved**: an edge whose carrier leaves the coincident plane
/// does not adopt. The arc lifts its face off the plane its neighbour
/// `#88` stands on, so one-record keeps the two `PLANE` entities two
/// records; two records of one locus meet in no line at the file's band,
/// and the import refuses typed at interpretation, naming the edge
/// between them, instead of returning a body only tier 3 would catch.
#[test]
fn a5_off_locus_arc_between_coincident_planes() {
    let text = planted(
        &fixture("fuse_boxes"),
        "#209 = LINE('',#210,#211);",
        "#209 = CIRCLE('',#900,0.25);\n\
         #900 = AXIS2_PLACEMENT_3D('',#901,#902,#903);\n\
         #901 = CARTESIAN_POINT('',(0.75,1.,1.));\n\
         #902 = DIRECTION('',(0.,1.,0.));\n\
         #903 = DIRECTION('',(1.,0.,0.));",
    );
    let err = import_step(&text, &ImportOptions::default(), Tol::witness())
        .expect_err("an off-locus carrier must not adopt as a conventional curve");
    let s = err.render();
    assert!(
        matches!(err, StepImportError::Interpretation { id: 110, .. }),
        "expected the typed interpretation refusal naming the edge: {s}"
    );
    println!("a5a refused: {}", &s[..s.len().min(200)]);
}

/// A5(b): two planes 1e-8 m apart, which a box edge lies between. A run
/// whose ε is wider than that reads them as one plane, and the solid is
/// the unmoved one to within it. Any finer run refuses.
#[test]
fn a5_nearly_coincident_planes_refuse() {
    const APART: f64 = 1e-8;
    let stated = fixture("fuse_boxes");
    let text = planted(
        &stated,
        "#335 = CARTESIAN_POINT('',(0.5,0.5,1.));",
        "#335 = CARTESIAN_POINT('',(0.5,0.5,1.00001));",
    );
    if Tol::witness().get().eps > APART {
        let (moved, unmoved) = (imported_volume(&text), imported_volume(&stated));
        assert!(
            (moved - unmoved).abs() <= 1e-4 * unmoved,
            "{moved:e} against {unmoved:e}"
        );
    } else {
        let err = import_step(&text, &ImportOptions::default(), Tol::witness())
            .expect_err("two planes a run can tell apart meet in no edge");
        assert!(
            matches!(err, StepImportError::Interpretation { .. }),
            "{err:?}"
        );
    }
}

fn own_fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../step-export/tests/fixtures/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// A4: planted WRONG outer designation — the inner pip ring marked
/// FACE_OUTER_BOUND and the true outer demoted to FACE_BOUND. The
/// cross-check must refuse typed.
#[test]
fn a4_wrong_outer_designation_refuses() {
    let mut text = own_fixture("die_pips");
    for (from, to) in [
        (
            "#39 = FACE_OUTER_BOUND('', #38, .T.);",
            "#39 = FACE_BOUND('', #38, .T.);",
        ),
        (
            "#50 = FACE_BOUND('', #49, .T.);",
            "#50 = FACE_OUTER_BOUND('', #49, .T.);",
        ),
    ] {
        text = planted(&text, from, to);
    }
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Err(StepImportError::Topology { id, what }) => {
            assert_eq!(id, 51, "the refusal names the face");
            assert!(
                what.contains("stated FACE_OUTER_BOUND is not the bound"),
                "{what}"
            );
        }
        other => panic!("a wrong outer designation must refuse typed, got {other:?}"),
    }
}

/// A4: BOTH rings demoted to plain FACE_BOUND on the own-dialect pip
/// face: inference alone picks the true outer, so the solid is the one
/// the file with its outer bound stated reads as.
#[test]
fn a4_inference_on_demoted_bounds() {
    let stated = own_fixture("die_pips");
    let text = planted(
        &stated,
        "#39 = FACE_OUTER_BOUND('', #38, .T.);",
        "#39 = FACE_BOUND('', #38, .T.);",
    );
    let (inferred, unmoved) = (imported_volume(&text), imported_volume(&stated));
    assert_eq!(inferred.to_bits(), unmoved.to_bits(), "{inferred:e}");
}

/// A6: prefixed ANGLE refuses where an angle is stated; other length prefixes scale
/// (the "prefix is data" claim); a second, different length scale
/// refuses.
#[test]
fn a6_unit_edges() {
    let orig = fixture("box");
    // (a) prefixed radian: the block states no angle, so nothing asks
    // for the unit; a cone does, and names it.
    let prefixed = |text: &str| {
        let t = text.replace("SI_UNIT($,.RADIAN.)", "SI_UNIT(.MILLI.,.RADIAN.)");
        assert_ne!(t, text);
        import_step(&t, &ImportOptions::default(), Tol::witness())
    };
    if let Err(e) = prefixed(&orig) {
        panic!("a unit that nothing is stated in refuses: {}", e.render());
    }
    match prefixed(&fixture("cone_trunc")) {
        Err(StepImportError::UnsupportedUnit { id, .. }) => {
            assert_eq!(id, 70, "the refusal names the prefixed radian");
        }
        Err(e) => panic!(
            "a prefixed radian must refuse as a unit, got {}",
            e.render()
        ),
        Ok(_) => panic!("a cone in a prefixed radian must refuse"),
    }
    // (b) MICRO length: the volume scales by 1e-18 against MILLI's 1e-9,
    // where the run's ε is finer than the box's 1e-6 m edges. One that is
    // not refuses to say how the edges' faces meet.
    let t = planted(
        &orig,
        "SI_UNIT(.MILLI.,.METRE.)",
        "SI_UNIT(.MICRO.,.METRE.)",
    );
    if Tol::witness().get().eps < 1e-6 {
        let v = imported_volume(&t);
        assert!((v - 1e-18).abs() <= 1e-9 * 1e-18, "{v:e}");
    } else {
        let err = import_step(&t, &ImportOptions::default(), Tol::witness())
            .expect_err("a box no longer than the run's ε must refuse");
        assert!(
            err.render()
                .contains("how the edge's two surfaces meet is undecided"),
            "{}",
            err.render()
        );
    }
}

/// A6: a second, different length scale in one file must refuse.
#[test]
fn a6_two_length_scales_refuse() {
    let orig = fixture("box");
    let t = orig.replace(
        "#167 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );",
        "#167 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.CENTI.,.METRE.) );",
    );
    assert_ne!(t, orig);
    match import_step(&t, &ImportOptions::default(), Tol::witness()) {
        Err(StepImportError::UnsupportedUnit { id, found }) => {
            assert_eq!(id, 167, "the refusal names the second length unit");
            assert!(found.contains("second, different length unit"), "{found}");
        }
        other => panic!("two length scales in one file must refuse, got {other:?}"),
    }
}
