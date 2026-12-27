//! **A loft whose rim crosses its cap is told what the file is off by**
//! (`build::rim_off_its_cap`). A file that prints few digits can leave a
//! wall's end row a little past its cap along one part of the rim and a little
//! short of it along another. The two surfaces then meet along the first part
//! alone, and how far the rest of the rim stands from that is most of the
//! edge's length. No two statements of the file are so far apart.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use step_import::{ImportOptions, StepImportError, import_step};

const RADIUS: f64 = 0.3;
const TOP: f64 = 0.7;
/// How far the upper circle is off the lower one's axis, which leaves the
/// walls on no cone.
const ASIDE: f64 = 0.1;

/// A loft of two circles that share no axis, each of two half turns, whose
/// walls are splines. In the file each wall's end row runs `off` past the cap
/// at its middle and stops `off` short of it at the seams.
fn crossing_rim(off: f64) -> String {
    let circle = |x: f64, r: f64| {
        bulge_loop(vec![
            (Point2::new(x + r, 0.0), 1.0),
            (Point2::new(x - r, 0.0), 1.0),
        ])
    };
    let at = |z| SketchPlane::from_frame(RigidMotion::world_at(Point3::new(0.0, 0.0, z)).unwrap());
    let built = sweep::loft_body::<f64>(
        &[vec![circle(0.0, 0.5)], vec![circle(ASIDE, RADIUS)]],
        &[at(0.0), at(TOP)],
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .expect("the loft builds");
    let body = crate::common::at_rest(&built.body.into_body());
    let text =
        step_export::step_string(&body, &step_export::StepOptions::default(), Tol::witness())
            .expect("the loft exports");
    let mut raised = 0;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            let Some((head, rest)) = line.split_once("CARTESIAN_POINT('', (") else {
                return line.to_owned();
            };
            let (numbers, tail) = rest.split_once(')').unwrap();
            let p: Vec<f64> = numbers
                .split(',')
                .map(|n| n.trim().parse().unwrap())
                .collect();
            // The cap's own origin is inside the rim, and stays.
            let &[x, y, z] = p.as_slice() else {
                return line.to_owned();
            };
            if (z - TOP).abs() > 1e-12 || (x - ASIDE).hypot(y) < 0.9 * RADIUS {
                return line.to_owned();
            }
            raised += 1;
            let z = if y.abs() > 0.5 * RADIUS {
                z + off
            } else {
                z - off
            };
            format!("{head}CARTESIAN_POINT('', ({x:?}, {y:?}, {z:?}){tail}")
        })
        .collect();
    assert!(raised >= 6, "{raised} points of the rim: \n{text}");
    lines.join("\n")
}

fn refused(text: &str, eps_in: f64) -> StepImportError {
    let options = ImportOptions {
        eps_in: Some(eps_in),
    };
    match import_step(text, &options, Tol::witness()) {
        Err(e) => e,
        Ok(_) => panic!("such a rim is no edge that this run builds"),
    }
}

/// Every length in metres that a refusal states.
fn metres(said: &str) -> Vec<f64> {
    let words: Vec<&str> = said.split_whitespace().collect();
    words
        .windows(2)
        .filter(|w| w[1].trim_matches(|c: char| !c.is_alphanumeric()) == "m")
        .filter_map(|w| w[0].parse().ok())
        .collect()
}

/// Off by less than the file states, the file is sound: the edge is one that
/// the kernel does not build at this ε, and every distance said is one that
/// the file's statements are really apart by.
#[test]
fn a_rim_off_its_cap_within_the_files_distance_is_not_the_files_fault() {
    let eps = Tol::witness().eps();
    let off = 100.0 * eps;
    let e = refused(&crossing_rim(off), 1000.0 * eps);
    let StepImportError::NotYetSupported { what, .. } = &e else {
        panic!("the kernel's own lack: {e:?}");
    };
    let said = metres(what);
    assert!(!said.is_empty(), "{what}");
    assert!(
        said.iter().all(|&m| m <= 2.0 * off),
        "no distance past what the rim is off by {off:e}: {what}"
    );
    assert!(
        said.iter().any(|&m| m >= 0.5 * off),
        "how far the rim is off its cap, {off:e}: {what}"
    );
}

/// A file stated closer than it is off by, does miss: by that,
/// and not by the length of the rim.
#[test]
fn a_rim_off_its_cap_past_the_files_distance_is_told_by_how_much() {
    let eps = Tol::witness().eps();
    let off = 1000.0 * eps;
    let e = refused(&crossing_rim(off), 10.0 * eps);
    let StepImportError::Interpretation {
        refusal: step_import::InterpretationRefusal::EvidenceMiss { miss, .. },
        ..
    } = &e
    else {
        panic!("the file misses: {e:?}");
    };
    assert!(
        (0.5 * off..=2.0 * off).contains(miss),
        "off by {off:e}, and told {miss:e}: {e}"
    );
}
