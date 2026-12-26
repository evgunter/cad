//! **A STEP placement is built by its axes** (ISO 10303-42's
//! `build_axes` as `RigidMotion::from_stated_directions`). A cylinder of
//! radius 2.5 m, exported at the origin in a file that declares a
//! coincidence distance ε_in, is placed by an
//! `ITEM_DEFINED_TRANSFORMATION` turning it about `z` and standing it at
//! `(700, 700, 0)`, about 990 m out, its reference direction leaning off
//! perpendicular to its axis by nothing, by less than ε_in, and by 4%.
//!
//! The axis is normalized, and the reference projected perpendicular to
//! it and normalized: that is what a STEP placement's two ratio vectors
//! mean, so the map the import records and places by is a rotation
//! whatever they say, and building it is no move to report.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Arc2, Point2, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use step_import::{ImportOptions, NormalizationKind, StepImport, import_step};
use sweep::{ExtrudeSide, Extrusion, extrude};

const RADIUS: f64 = 2.5;

fn tol() -> Tol {
    Tol::witness()
}

/// The file's declared coincidence distance.
const EPS_IN: f64 = 1e-6;

/// The cylinder at the origin, written as a STEP document declaring
/// [`EPS_IN`].
fn exported() -> String {
    exported_at(EPS_IN)
}

/// The cylinder at the origin, written as a STEP document declaring
/// `eps_in`.
fn exported_at(eps_in: f64) -> String {
    let rim = RawLoop::new([(
        Point2::new(RADIUS, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: RADIUS,
            sweep: TAU,
        }),
    )]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::straight(1.0, ExtrudeSide::Along);
    let body = extrude(&profile, depth, tol()).unwrap().body;
    let options = step_export::StepOptions {
        uncertainty_m: Some(eps_in),
        ..step_export::StepOptions::default()
    };
    step_export::step_string(&body, &options, tol()).unwrap()
}

/// `text`'s representation placed into a fresh root by a turn of 0.3
/// rad about `z`, the axis direction `1 + stretch` long and the
/// reference leaning `lean` toward it, standing at `(700, 700, 0)`.
fn placed(text: &str, stretch: f64, lean: f64) -> String {
    let line = text
        .lines()
        .find(|l| l.contains("ADVANCED_BREP_SHAPE_REPRESENTATION"))
        .unwrap();
    let rep = line.split_whitespace().next().unwrap();
    let inner = &line[line
        .find("((")
        .map_or_else(|| line.find("(#").unwrap(), |i| i + 1)..];
    let ids: Vec<&str> = inner
        .split(|c: char| !(c == '#' || c.is_ascii_digit()))
        .filter(|t| t.starts_with('#'))
        .collect();
    let (axis, ctx) = (ids[0], ids[ids.len() - 1]);
    let (s, c) = 0.3_f64.sin_cos();
    let z = 1.0 + stretch;
    let block = format!(
        "#9000 = SHAPE_REPRESENTATION('', ({axis}), {ctx});\n\
         #9001 = ( REPRESENTATION_RELATIONSHIP('','',{rep},#9000) \
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#9002) SHAPE_REPRESENTATION_RELATIONSHIP() );\n\
         #9002 = ITEM_DEFINED_TRANSFORMATION('','',{axis},#9003);\n\
         #9003 = AXIS2_PLACEMENT_3D('',#9004,#9005,#9006);\n\
         #9004 = CARTESIAN_POINT('',(700.0,700.0,0.0));\n\
         #9005 = DIRECTION('',(0.,0.,{z:.17e}));\n\
         #9006 = DIRECTION('',({c:.17e},{s:.17e},{lean:.17e}));\n"
    );
    let at = text.rfind("ENDSEC;").unwrap();
    format!("{}{block}{}", &text[..at], &text[at..])
}

/// The placement the import of `text` recorded, a solid's, having
/// checked that the import reports no move of a placement.
fn placement(text: &str) -> geom_core::Affine3<f64> {
    let imported = match import_step(text, &ImportOptions::default(), tol()) {
        Ok(imported @ StepImport::Solid { .. }) => imported,
        Ok(StepImport::Wireframe { .. }) => panic!("expected a solid"),
        Err(e) => panic!("the placed cylinder refused: {e}"),
    };
    let reported = imported
        .normalizations()
        .iter()
        .filter(|n| matches!(n.kind, NormalizationKind::PlacementSnappedToIdentity { .. }))
        .count();
    assert_eq!(reported, 0, "a placement built by its axes is no move");
    let StepImport::Solid { body, .. } = &imported else {
        unreachable!()
    };
    let reach = body
        .points()
        .map(|(_, p)| (*p - geom_core::Point3::origin()).norm())
        .fold(0.0_f64, f64::max);
    assert!(
        (985.0..1000.0).contains(&reach),
        "the cylinder stands about 990 m out: {reach}"
    );
    imported
        .instances()
        .iter()
        .find_map(|i| i.placement)
        .expect("the instance records the map applied")
        .to_affine()
}

/// However the reference leans, and however long the axis is stated, the
/// map is the turn of 0.3 rad about `z`: the reference's part along the
/// axis is dropped, and a ratio vector's length says nothing.
#[test]
fn a_placement_is_the_turn_its_two_directions_state() {
    let (s, c) = 0.3_f64.sin_cos();
    let want = [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]];
    let text = exported();
    for (stretch, lean) in [
        (0.0, 0.0),
        (1.0, 0.0),
        (0.04, 0.0),
        (0.0, 0.4 * EPS_IN),
        (0.0, 0.04),
    ] {
        let map = placement(&placed(&text, stretch, lean));
        for (got, want) in map.linear.to_cols_array().iter().zip(&want) {
            for (g, w) in got.iter().zip(want) {
                assert!(
                    (g - w).abs() <= 4.0 * f64::EPSILON,
                    "stretch {stretch}, lean {lean}: {got:?} for {want:?}"
                );
            }
        }
        assert_eq!(map.translation.to_array(), [700.0, 700.0, 0.0]);
    }
}

/// **A placement whose reference lies along its axis refuses as it is
/// read**, whichever way round and however long either is: its two
/// directions name no frame, so none is stored as stated.
#[test]
fn a_placement_whose_reference_lies_along_its_axis_refuses() {
    let text = placed(&exported(), 0.0, 0.0);
    let reference = text
        .lines()
        .find(|l| l.starts_with("#9006 ="))
        .expect("the placement's reference");
    for along in [1.0, -1.0, 2.0, 1e-3] {
        let parallel = format!("#9006 = DIRECTION('',(0.,0.,{along:.17e}));");
        let refused = import_step(
            text.replace(reference, &parallel),
            &ImportOptions::default(),
            tol(),
        );
        assert!(
            matches!(
                refused,
                Err(step_import::StepImportError::MalformedRecord { id: 9003, .. })
            ),
            "a reference {along} along its axis: {refused:?}"
        );
    }
}

/// **So does one whose axis is tilted**: the reference is a multiple of an
/// axis off every world axis, each number rounded where it is printed, and
/// the pair states no frame. Red where the reference's part square to its
/// axis is computed from the printed numbers and any nonzero one is a
/// direction: that is the numbers' own rounding, and the cylinder imports
/// with a seam that the file never stated.
#[test]
fn a_placement_whose_reference_lies_along_a_tilted_axis_refuses() {
    let text = placed(&exported(), 0.0, 0.0);
    let line = |id: &str| text.lines().find(|l| l.starts_with(id)).unwrap().to_owned();
    let (axis, reference) = (line("#9005"), line("#9006"));
    let mut rng = test_utils::fuzz::start("a_placement_whose_reference_lies_along_a_tilted_axis");
    let drawn = |_| {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        v.normalize().to_array()
    };
    let mut axes = vec![[1.0, 1.0, 1.0], [0.6, 0.0, 0.8], [0.1, 0.2, 0.3]];
    axes.extend((0..12).map(drawn));
    for [x, y, z] in axes {
        for k in [1.0, -1.0, 2.0, 3.0, 0.1, core::f64::consts::PI] {
            let direction = |id: &str, k: f64| {
                let [x, y, z] = [x * k, y * k, z * k];
                format!("{id} = DIRECTION('',({x:.17e},{y:.17e},{z:.17e}));")
            };
            let parallel = text
                .replace(&axis, &direction("#9005", 1.0))
                .replace(&reference, &direction("#9006", k));
            let read = import_step(&parallel, &ImportOptions::default(), tol());
            assert!(
                matches!(
                    read,
                    Err(step_import::StepImportError::MalformedRecord { id: 9003, .. })
                ),
                "({x}, {y}, {z}) and {k} times it: {read:?}; {}",
                test_utils::fuzz::replay()
            );
        }
    }
}
