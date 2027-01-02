//! **A hyperbola printed past its edge's ends is read between them**: a cone
//! cut by a plane along its axis, the hyperbola they meet in printed on a
//! spline that runs on past both of its vertices. The part between the
//! vertices has to lie on the section within the file's uncertainty.
#![allow(clippy::unwrap_used, clippy::panic)]

use core::fmt::Write as _;

use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane};
use step_import::{
    ImportOptions, InterpretationReading, InterpretationRefusal, StepImport, StepImportError,
    import_step,
};
use sweep::{Revolution, RevolveAxis, revolve, test_support::brick};
use topo::BooleanResult;

use crate::common::{arena_census, at_rest};

/// The cone's radius is `2 − y` over `0 ≤ y ≤ 1.5`, and the plane is
/// `x = −CUT`, away from the wall's seam: the hyperbola is `y = 2 − √(CUT² + z²)`, from the foot at
/// `z = −END` to the one at `z = END`.
const CUT: f64 = 1.0;
const END: f64 = 1.732_050_807_568_877_2;
/// The spans the printed spline has between the edge's ends, and past each.
const SPANS: i32 = 120;
const PAST: i32 = 10;
/// The uncertainty the file states (m).
const STATED: f64 = 1e-5;

/// The cut cone's file, its one hyperbola printed again as a cubic that runs
/// past its ends and stands `wave` uncertainties off the section between
/// them, three times to each side, and nowhere at a vertex.
fn printed(native: &topo::AtRestBody<f64>, wave: f64) -> String {
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(native, &options, Tol::witness()).unwrap();
    let (before, stated) = text.split_once("LENGTH_MEASURE(").unwrap();
    let (_, after) = stated.split_once(')').unwrap();
    let text = format!("{before}LENGTH_MEASURE({STATED:E}){after}");

    let mut next = 1_000_000;
    let mut points = String::new();
    let mut point = |z: f64, y: f64| {
        next += 1;
        writeln!(
            points,
            "#{next}=CARTESIAN_POINT('',({:?},{y:?},{z:?}));",
            -CUT
        )
        .unwrap();
        format!("#{next}")
    };
    let h = 2.0 * END / f64::from(SPANS);
    let phase = 3.0 * core::f64::consts::PI / END;
    let at = |k: i32| {
        let z = h.mul_add(f64::from(k), -END);
        let r = CUT.hypot(z);
        let (s, c) = (phase * z).sin_cos();
        let off = wave * STATED;
        (z, 2.0 - r + off * s, -z / r + off * phase * c)
    };
    let (first, last) = (-PAST, SPANS + PAST);
    let mut net = vec![point(at(first).0, at(first).1)];
    for k in first..last {
        for ((z, y, slope), step) in [(at(k), h / 3.0), (at(k + 1), -h / 3.0)] {
            net.push(point(z + step, slope.mul_add(step, y)));
        }
    }
    net.push(point(at(last).0, at(last).1));
    let mults: Vec<_> = (first..=last)
        .map(|k| if k == first || k == last { "4" } else { "2" })
        .collect();
    let knots: Vec<_> = (first..=last).map(|k| format!("{k}.")).collect();
    let spline = format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.);",
        net.join(","),
        mults.join(","),
        knots.join(",")
    );

    let mut replaced = 0;
    let mut out = String::new();
    for line in text.lines() {
        match line.split_once('=') {
            Some((id, entity)) if entity.contains("B_SPLINE_CURVE") => {
                replaced += 1;
                writeln!(out, "{points}{id}={spline}").unwrap();
            }
            _ => writeln!(out, "{line}").unwrap(),
        }
    }
    assert_eq!(replaced, 1, "the hyperbola is the file's one spline");
    out
}

fn cut_cone() -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let half = [(0.0, 0.0), (2.0, 0.0), (0.5, 1.5), (0.0, 1.5)];
    let outline = ProfileLoop::polygon(half.map(|(x, y)| Point2::new(x, y)));
    let profile = Profile::new(SketchPlane::xy(), vec![outline]);
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let cone = revolve(&profile.validate(tol).unwrap(), axis, Revolution::Full, tol).unwrap();
    let beyond = brick((-5.0, -CUT), (-1.0, 5.0), (-5.0, 5.0), tol);
    match topo::subtract(&cone.body, &at_rest(&beyond), tol).unwrap() {
        BooleanResult::Body(cut) => at_rest(&cut.body),
        BooleanResult::Empty => panic!("the cut leaves a body"),
    }
}

/// A print on the section comes back, and one that waves off it between the
/// edge's vertices by more than the uncertainty refuses as a miss, however
/// well its ends stand.
#[test]
fn a_hyperbola_printed_past_its_ends_is_read_between_them() {
    let native = cut_cone();
    let read = |wave| {
        import_step(
            printed(&native, wave),
            &ImportOptions::default(),
            Tol::witness(),
        )
    };
    match read(0.0) {
        Ok(StepImport::Solid { body, .. }) => {
            assert_eq!(arena_census(&body), arena_census(&native));
        }
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => panic!("the print on the section imports: {}", e.render()),
    }
    for wave in [1.5, 3.0, 10.0] {
        match read(wave) {
            Err(StepImportError::Interpretation {
                refusal:
                    InterpretationRefusal::EvidenceMiss { reading, miss, .. }
                    | InterpretationRefusal::MissInBand { reading, miss, .. },
                ..
            }) => {
                assert_eq!(reading, InterpretationReading::EdgeOnDescription);
                assert!(
                    miss > STATED && miss <= wave * STATED,
                    "{wave}: misses by {miss}"
                );
            }
            other => panic!("{wave} uncertainties off refuses as a miss: {other:?}"),
        }
    }
}
