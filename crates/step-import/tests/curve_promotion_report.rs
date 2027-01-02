//! **The curve-promotion REPORTING surface, exercised end to end**
//! (#327; both PR-#391 reviews measured that deleting the reporting
//! insert in `Within::nurbs` broke nothing, because no test anywhere
//! read `curve_promotions`).
//!
//! Why a `GEOMETRIC_CURVE_SET` fixture and not a solid: promotion is a
//! property of the CARRIER, decided at the sole `NurbsCurve3`
//! construction site, and the wireframe lane reaches that site with
//! nothing else in the way — no adoption ladder, no pcurve mint, no
//! at-rest gate. This fixture states dm1's
//! carrier VERBATIM in form — degree 2, 7 control points, weights
//! `1, ½, …`, knots at multiples of √3, the 3×120° construction,
//! r = 5 mm — as a curve set.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use crate::common::at_rest;

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_import::{ImportOptions, PromotedCurveKind, StepImport, import_step};
use sweep::{ExtrudeSide, Extrusion, extrude};

fn fixture() -> String {
    let path: std::path::PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "fixtures",
        "curveset_rational_circle.step",
    ]
    .iter()
    .collect();
    std::fs::read_to_string(&path).unwrap()
}

/// The promotion is REPORTED: one record, keyed by the carrier entity,
/// naming its kind and carrying a residual that is a real number in
/// metres and inside the file's own ε_in.
#[test]
fn a_certifying_carrier_is_reported_as_data() {
    let import = import_step(fixture(), &ImportOptions::default(), Tol::witness())
        .expect("the curve set imports");
    let eps_in = import.eps_in();
    let promotions = import.curve_promotions();
    assert_eq!(
        promotions.len(),
        1,
        "exactly one carrier certifies in this file, got {promotions:?}"
    );
    let p = promotions[0];
    assert_eq!(
        p.curve, 8,
        "keyed by the CARRIER entity (#8), not the shape"
    );
    assert_eq!(p.kind, PromotedCurveKind::Circle);
    assert_eq!(p.kind.to_string(), "circle");
    assert!(
        p.residual.is_finite() && p.residual >= 0.0 && p.residual <= eps_in,
        "a certified residual in metres inside ε_in: {:e} vs {eps_in:e}",
        p.residual
    );
    // An exact rational-quadratic circle: the residual is rounding.
    assert!(p.residual < 1e-14, "residual {:e}", p.residual);
}

/// And the promotion REACHES THE CARRIER: the wireframe lane hands
/// back `Curve3::Circle`, not the stated NURBS. (Before this pin the
/// wireframe lane promoted silently — it had no report field at all.)
#[test]
fn the_reported_promotion_is_the_carrier_that_ships() {
    let import = import_step(fixture(), &ImportOptions::default(), Tol::witness())
        .expect("the curve set imports");
    let StepImport::Wireframe { ref curves, .. } = import else {
        panic!("a GEOMETRIC_CURVE_SET file is a wireframe");
    };
    assert_eq!(curves.len(), 1);
    let geom::Curve3::Circle(conic_k) = curves[0].carrier else {
        panic!("the carrier must ship as a Circle, got {:?}", curves[0]);
    };
    let frame = conic_k.frame();
    let axis = frame.axis();
    let radius = conic_k.radius();
    assert!((radius - 0.005).abs() < 1e-15, "r = 5 mm: {radius:e}");
    assert!((axis.z.abs() - 1.0).abs() < 1e-12, "axis {axis:?}");
    // The report and the shipped carrier agree about the kind — the
    // record is not a parallel opinion.
    assert_eq!(import.curve_promotions()[0].kind, PromotedCurveKind::Circle);
}

/// The NEGATIVE half, so the report cannot go green by always firing
/// — and the ε_in plumbing, pinned: the same carrier with one control
/// point lifted 0.1 mm off its plane misses the circle past the file's
/// band (the file read no finer than the run's ε, whatever the ε_in it
/// declares), so nothing is promoted, the stated NURBS carrier ships, and
/// nothing is reported.
#[test]
fn past_the_files_band_nothing_is_promoted_and_nothing_is_reported() {
    let lifted = fixture().replace(
        "#4 = CARTESIAN_POINT('', (-0.01, 1.2246467991473532e-18, 0.0));",
        "#4 = CARTESIAN_POINT('', (-0.01, 1.2246467991473532e-18, 0.0001));",
    );
    assert_ne!(lifted, fixture(), "the fixture states the lifted point");
    let options = ImportOptions {
        eps_in: Some(1e-18),
    };
    let import =
        import_step(&lifted, &options, Tol::witness()).expect("the curve set still imports");
    assert!(
        import.curve_promotions().is_empty(),
        "nothing certifies past the band, got {:?}",
        import.curve_promotions()
    );
    let StepImport::Wireframe { ref curves, .. } = import else {
        panic!("a GEOMETRIC_CURVE_SET file is a wireframe");
    };
    assert!(
        matches!(curves[0].carrier, geom::Curve3::Nurbs(_)),
        "the carrier must ship exactly as stated when nothing certifies"
    );
}

/// **A curve that two parts read as two kinds is reported as both.** The
/// two print one plate, one of whose sides is an arc that bows 1 mm,
/// stated as a spline: a circle to the part that declares a fine
/// uncertainty, and a line to the one that declares 2 mm.
#[test]
fn a_curve_two_parts_read_as_two_kinds_is_reported_as_both() {
    let tol = Tol::witness();
    let (r, half) = (10.0_f64, 0.014_142_f64);
    let y = r * half.sin();
    let outline = vec![
        (Point2::new(0.0, -y), 0.0),
        (Point2::new(0.2, -y), (half / 2.0).tan()),
        (Point2::new(0.2, y), 0.0),
        (Point2::new(0.0, y), 0.0),
    ];
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(outline)])
        .validate(tol)
        .unwrap();
    let plate = extrude(&profile, Extrusion::straight(0.1, ExtrudeSide::Along), tol)
        .unwrap()
        .body;
    let options = step_export::StepOptions::default();
    let mut text = step_export::step_string(&at_rest(&plate), &options, tol).unwrap();
    // Each cap's arc as the spline that it is.
    for (circle, z, new) in [("#30", 0.1, 900), ("#71", 0.0, 910)] {
        let from = text.find(&format!("\n{circle} = CIRCLE(")).unwrap() + 1;
        let to = from + text[from..].find('\n').unwrap() + 1;
        let (a, b, c) = (new, new + 1, new + 2);
        let beyond = 0.2 - r * half.cos() + r / half.cos();
        let weight = half.cos();
        let spline = format!(
            "#{a} = CARTESIAN_POINT('', (0.2, {:?}, {z:?}));\n\
             #{b} = CARTESIAN_POINT('', ({beyond:?}, 0.0, {z:?}));\n\
             #{c} = CARTESIAN_POINT('', (0.2, {y:?}, {z:?}));\n\
             {circle} = ( BOUNDED_CURVE() \
             B_SPLINE_CURVE(2, (#{a}, #{b}, #{c}), .UNSPECIFIED., .F., .U.) \
             B_SPLINE_CURVE_WITH_KNOTS((3, 3), (0.0, 1.0), .UNSPECIFIED.) CURVE() \
             GEOMETRIC_REPRESENTATION_ITEM() \
             RATIONAL_B_SPLINE_CURVE((1.0, {weight:?}, 1.0)) REPRESENTATION_ITEM('') );\n",
            -y
        );
        text.replace_range(from..to, &spline);
    }
    // The second part: the same shell, in a context of its own.
    let end = text.rfind("ENDSEC;").unwrap();
    text.insert_str(
        end,
        "#920 = UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(2.0E-3), #157, \
         'distance_accuracy_value', '');\n\
         #921 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) \
         GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#920)) \
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#157, #158, #159)) \
         REPRESENTATION_CONTEXT('Context #2', '3D') );\n\
         #922 = ADVANCED_BREP_SHAPE_REPRESENTATION('', (#156, #929), #921);\n\
         #929 = MANIFOLD_SOLID_BREP('coarse', #151);\n\
         #923 = PRODUCT('coarse', 'coarse', '', (#165));\n\
         #924 = PRODUCT_DEFINITION_FORMATION('', '', #923);\n\
         #925 = PRODUCT_DEFINITION_CONTEXT('part definition', #163, 'design');\n\
         #926 = PRODUCT_DEFINITION('design', '', #924, #925);\n\
         #927 = PRODUCT_DEFINITION_SHAPE('', '', #926);\n\
         #928 = SHAPE_DEFINITION_REPRESENTATION(#927, #922);\n",
    );
    let import = import_step(&text, &ImportOptions::default(), tol)
        .unwrap_or_else(|e| panic!("the two plates import: {}", e.render()));
    let said = import.curve_promotions();
    let kinds: Vec<_> = said.iter().map(|p| (p.curve, p.kind)).collect();
    let (circle, line) = (PromotedCurveKind::Circle, PromotedCurveKind::Line);
    assert_eq!(
        kinds,
        [(30, circle), (30, line), (71, circle), (71, line)],
        "{said:?}"
    );
    for p in said {
        let bows = if p.kind == line {
            9e-4..=2e-3
        } else {
            0.0..=1e-9
        };
        assert!(bows.contains(&p.residual), "at its own residual: {p:?}");
    }
}
