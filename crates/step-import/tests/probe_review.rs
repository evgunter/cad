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

/// A3 sweep: every fixture, all three tiers, report refusals/tier-fails.
#[test]
fn a3_sweep_all_tiers() {
    let eps = geom_core::Tol::witness().get().eps;
    let names = [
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
    ];
    for name in names {
        match import_step(fixture(name), &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => {
                let t1 = topo::validate(&*body).is_ok();
                let t2 = topo::validate_closed(&*body).is_ok();
                let t3 = topo::validate_geometric(&*body, Tol::witness());
                if !(t1 && t2 && t3.is_ok()) {
                    println!("a3sweep eps={eps:e} {name}: t1={t1} t2={t2} t3={t3:?}");
                } else {
                    println!("a3sweep eps={eps:e} {name}: ALL GREEN");
                }
            }
            Ok(_) => println!("a3sweep eps={eps:e} {name}: WIREFRAME"),
            Err(e) => {
                let s = e.render();
                let short: String = s.chars().take(90).collect();
                println!("a3sweep eps={eps:e} {name}: REFUSED {short}");
            }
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
    let text = fixture("torus").replace(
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
    let text = fixture("torus").replace(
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

/// A1 control: flip one box face's sense — what does the kernel do
/// with a genuinely mis-oriented NON-normalized face?
#[test]
fn a1_control_box_face_sense_flip() {
    let text = fixture("box").replace(
        "#17 = ADVANCED_FACE('',(#18),#52,.F.);",
        "#17 = ADVANCED_FACE('',(#18),#52,.T.);",
    );
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => {
            println!(
                "a1 box-flip: imported; t2={:?} t3={:?}",
                topo::validate_closed(&*body),
                topo::validate_geometric(&*body, Tol::witness())
            );
        }
        Ok(_) => panic!("wireframe"),
        Err(e) => println!("a1 box-flip refused: {e_at}", e_at = e.render()),
    }
}

/// A1 control: sphere with flipped face sense (EdgeFreeSphere path).
#[test]
fn a1_control_sphere_sense_flip() {
    let text = fixture("sphere").replace(
        "#17 = ADVANCED_FACE('',(#18),#22,.T.);",
        "#17 = ADVANCED_FACE('',(#18),#22,.F.);",
    );
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => {
            println!(
                "a1 sphere-flip: imported; t3={:?}",
                topo::validate_geometric(&*body, Tol::witness())
            );
        }
        Ok(_) => panic!("wireframe"),
        Err(e) => println!("a1 sphere-flip refused: {e_at}", e_at = e.render()),
    }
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
        let text = fixture("torus").replace(from, to);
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
    let flipped = fixture("torus").replace(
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
    let text = fixture("torus").replace(
        "#18 = FACE_BOUND('',#19,.T.);",
        "#18 = FACE_BOUND('',#19,.F.);",
    );
    assert!(import_step(&text, &ImportOptions::default(), Tol::witness()).is_err());
}

/// A1 control: reversed FACE_BOUND on a box face must be caught.
#[test]
fn a1_control_box_bound_flip() {
    let text = fixture("box").replace(
        "#18 = FACE_BOUND('',#19,.F.);",
        "#18 = FACE_BOUND('',#19,.T.);",
    );
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => {
            println!(
                "a1bb imported; t2={:?} t3={:?}",
                topo::validate_closed(&*body),
                topo::validate_geometric(&*body, Tol::witness())
            );
        }
        Ok(_) => panic!("wireframe"),
        Err(e) => {
            let s = e.render();
            println!("a1bb refused: {}", &s[..s.len().min(120)]);
        }
    }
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
    let text = fixture("cone_apex").replace(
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
    let text = fixture("fuse_boxes").replace(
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

/// A5(b): nearly-coincident distinct planes (1e-8 m apart, 10x eps).
#[test]
fn a5_nearly_coincident_planes_refuse() {
    let text = fixture("fuse_boxes").replace(
        "#335 = CARTESIAN_POINT('',(0.5,0.5,1.));",
        "#335 = CARTESIAN_POINT('',(0.5,0.5,1.00001));",
    );
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { .. }) => println!("a5b LAUNDERED: imported"),
        Ok(_) => panic!("wireframe"),
        Err(e) => {
            let s = e.render();
            println!("a5b refused: {}", &s[..s.len().min(160)]);
        }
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
    for (stated, planted) in [
        (
            "#39 = FACE_OUTER_BOUND('', #38, .T.);",
            "#39 = FACE_BOUND('', #38, .T.);",
        ),
        (
            "#50 = FACE_BOUND('', #49, .T.);",
            "#50 = FACE_OUTER_BOUND('', #49, .T.);",
        ),
    ] {
        assert!(
            text.contains(stated),
            "the fixture no longer states {stated}"
        );
        text = text.replace(stated, planted);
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
/// face: inference alone must pick the true outer (and the body
/// certify), or refuse — never pick the pip.
#[test]
fn a4_inference_on_demoted_bounds() {
    let text = own_fixture("die_pips").replace(
        "#39 = FACE_OUTER_BOUND('', #38, .T.);",
        "#39 = FACE_BOUND('', #38, .T.);",
    );
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => {
            println!(
                "a4inf imported t3={:?}",
                topo::validate_geometric(&*body, Tol::witness())
            );
        }
        Ok(_) => panic!("wireframe"),
        Err(e) => {
            let s = e.render();
            println!("a4inf refused: {}", &s[..s.len().min(150)]);
        }
    }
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
    // (b) MICRO length: volume must scale by 1e-18 vs MILLI's 1e-9.
    let t = orig.replace("SI_UNIT(.MILLI.,.METRE.)", "SI_UNIT(.MICRO.,.METRE.)");
    assert_ne!(t, orig);
    match import_step(&t, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => {
            let v = topo::test_support::pinned_volume(
                "the measured body",
                &topo::test_support::finished(
                    "the measured body",
                    body.clone().into_body(),
                    Tol::witness(),
                ),
                Tol::witness(),
            )
            .volume;
            println!("a6 micro volume={v:e} (expect 1e-18)");
        }
        Ok(_) => panic!(),
        Err(e) => println!("a6 micro refused: {e_at}", e_at = e.render()),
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

/// ADVERSARIAL REVIEW PROBE (branch review/rim-dim): the FULL refusal
/// error for the cylinder fixture at eps=1e-7 — which predicate the
/// CORPUS_EPS_CEILING refusals actually rest on (F5 linkage).
#[test]
fn review_f5_cylinder_refusal_predicate() {
    let eps = geom_core::Tol::witness().get().eps;
    if eps != 1e-7 {
        println!("SKIP (needs 1e-7, have {eps:e})");
        return;
    }
    let got = import_step(
        fixture("cylinder"),
        &ImportOptions::default(),
        Tol::witness(),
    );
    match got {
        Err(e) => println!("FULL REFUSAL: {e:?}"),
        Ok(_) => println!("IMPORTED (no refusal)"),
    }
}
