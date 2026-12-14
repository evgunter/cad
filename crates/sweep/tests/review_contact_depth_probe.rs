//! REVIEW PROBE (contact-depth review, PR 8634): the end bodies the PR body
//! names asked at the door in every pose, and the counts it reports.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Open, Profile, ProfileLoop, SketchPlane, Start, ValidatedProfile};
use sweep::ExtrudeSide;
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve};

use crate::band_open_mixed_chain::door_in_every_pose;

fn lune() -> ProfileLoop<f64> {
    let tol = Tol::witness();
    Open.at(Point2::new(0.0, 4.0))
        .angle(-std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .line(2.0, tol)
        .unwrap()
        .turn(std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .tangent_arc_to(Point2::new(0.0, 0.0), tol)
        .unwrap()
        .cusp()
        .tangent_arc_to(Start, tol)
        .unwrap()
        .into()
}

fn sphere_cone_crescent() -> ProfileLoop<f64> {
    let tol = Tol::witness();
    let h = std::f64::consts::FRAC_1_SQRT_2;
    Open.at(Point2::new(1.0, 0.0))
        .angle(std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .tangent_arc_to(Point2::new(h, h), tol)
        .unwrap()
        .cusp()
        .line(1.0, tol)
        .unwrap()
        .line_to(Start, tol)
        .unwrap()
        .into()
}

fn sphere_cone_on_axis() -> ProfileLoop<f64> {
    let tol = Tol::witness();
    Open.at(Point2::new(0.0, 1.0))
        .angle(std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .line(std::f64::consts::SQRT_2 - 1.0, tol)
        .unwrap()
        .turn(-3.0 * std::f64::consts::FRAC_PI_4, tol)
        .unwrap()
        .line(1.0, tol)
        .unwrap()
        .cusp()
        .tangent_arc_to(Start, tol)
        .unwrap()
        .into()
}

fn validated(loops: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .expect("the declared-cusp profile validates")
}

fn ask(what: &str, done: topo::AtRestBody<f64>) -> Vec<String> {
    door_in_every_pose(done)
        .into_iter()
        .map(|(pose, report)| format!("{what} / {pose}: {:?}", report.verdict))
        .collect()
}

/// The end bodies in every pose: each verdict printed, and every one must
/// be `Embedded`.
#[test]
#[ignore = "review probe"]
fn review_probe_end_bodies_in_every_pose() {
    let tol = Tol::witness();
    let mut lines = Vec::new();
    let profile = validated(vec![lune()]);
    for d in [1.0, -1.0] {
        let built = extrude(&profile, crate::common::to_offset(d), tol).unwrap();
        lines.extend(ask(&format!("lune extruded {d}"), built.body));
    }
    let plate = bulge_loop(vec![
        (Point2::new(-1.0, -1.0), 0.0),
        (Point2::new(3.0, -1.0), 0.0),
        (Point2::new(3.0, 5.0), 0.0),
        (Point2::new(-1.0, 5.0), 0.0),
    ]);
    let holed = validated(vec![plate, lune()]);
    let built = extrude(
        &holed,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap();
    lines.extend(ask("lune as a hole", built.body));
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let crescent = validated(vec![sphere_cone_crescent()]);
    for (name, revolution) in [
        ("crescent partial", Revolution::Partial(1.0)),
        ("crescent full", Revolution::Full),
    ] {
        let built = revolve(&crescent, axis, revolution, tol).unwrap();
        lines.extend(ask(name, built.body));
    }
    let on_axis = validated(vec![sphere_cone_on_axis()]);
    let built = revolve(&on_axis, axis, Revolution::Full, tol).unwrap();
    lines.extend(ask("sphere-cone on its axis", built.body));
    for l in &lines {
        eprintln!("PROBE {l}");
    }
    assert!(
        lines.iter().all(|l| l.ends_with(": Embedded")),
        "every end body embedded in every pose"
    );
}
