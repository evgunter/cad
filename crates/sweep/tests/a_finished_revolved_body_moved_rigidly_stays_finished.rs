//! **A finished revolved body moved by a random rigid motion stays
//! finished, with its home volume** — the counterexample search beside
//! `a_turned_spindle_body_stays_finished`'s static table.
//!
//! The profiles hold a spindle sheet face (the apple, the lemon, the
//! frustum's cap), each revolved fully and through a part turn. A motion
//! is a turn about a random axis, then a shift of up to 250 m along each
//! axis, so the body stays clear of the session box. A profile not
//! finished at home at the run's ε has no subject and is said so.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::try_revolved_about_y_at;

test_utils::gated_to![
    "crates/geom-brep/src/props/",
    "crates/geom-brep/src/chart_singularity.rs",
    "crates/topo/src/props.rs",
    "crates/topo/src/props/",
    "crates/topo/src/validate.rs",
    "crates/topo/src/transform.rs",
    "crates/sweep/src/revolve/",
];

fn pv(x: f64, y: f64, bulge: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), bulge)
}

#[test]
fn a_finished_revolved_body_moved_rigidly_stays_finished_with_its_home_volume() {
    let tol = Tol::witness();
    let mut rng = test_utils::fuzz::start("a revolved body moved rigidly");
    let t8 = (core::f64::consts::PI / 8.0).tan();
    let profiles = [
        ("the apple", vec![pv(0.0, -200.0, 1.6), pv(0.0, 200.0, 0.0)]),
        ("the lemon", vec![pv(0.0, -300.0, 0.5), pv(0.0, 300.0, 0.0)]),
        (
            "the frustum with a spindle cap",
            vec![
                pv(0.0, -100.0, 0.0),
                pv(300.0, -100.0, 0.0),
                pv(200.0, 200.0, 0.8 * t8),
                pv(0.0, 320.0, 0.0),
            ],
        ),
    ];
    let revolutions = [
        ("fully", Revolution::Full),
        ("through 1.1 rad", Revolution::Partial(1.1)),
        ("through -2.3 rad", Revolution::Partial(-2.3)),
    ];
    let motions = test_utils::fuzz::scaled(3);
    let mut failures = Vec::new();
    let mut read = 0;
    for (name, verts) in &profiles {
        for (how, rev) in revolutions {
            let what = format!("{name} revolved {how}");
            let Ok(body) = try_revolved_about_y_at(verts.clone(), rev, tol) else {
                println!("NO SUBJECT at ε = {}: {what} does not revolve", tol.eps());
                continue;
            };
            if topo::test_support::validate_completed(&body, tol).is_err() {
                println!(
                    "NO SUBJECT at ε = {}: {what} is not finished at home",
                    tol.eps()
                );
                continue;
            }
            let home = topo::test_support::finished(&what, body.clone(), tol);
            let at_home = topo::test_support::pinned_volume(&what, &home, tol);
            let width = 2.0 * topo::test_support::pinned_len(tol) * at_home.surface_area;
            for _ in 0..motions {
                let axis = Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                );
                let angle = rng.range(-3.1, 3.1);
                let shift = Vec3::new(
                    rng.range(-250.0, 250.0),
                    rng.range(-250.0, 250.0),
                    rng.range(-250.0, 250.0),
                );
                let Ok(turn) =
                    RigidMotion::rotation_about_normalized_axis(Point3::origin(), axis, angle)
                else {
                    continue;
                };
                let motion = RigidMotion::translation(shift)
                    .unwrap()
                    .compose(turn)
                    .unwrap();
                let image = topo::transform_rigid(&body, &motion).unwrap();
                let placed = format!("{what}, turned {angle} about {axis:?}, shifted {shift:?}");
                read += 1;
                match topo::test_support::validate_completed(&image, tol) {
                    Err(findings) => failures.push(format!("{placed} is refused: {findings:?}")),
                    Ok(()) => {
                        let moved = topo::test_support::finished(&placed, image, tol);
                        let v = topo::test_support::pinned_volume(&placed, &moved, tol).volume;
                        if (v - at_home.volume).abs() > width {
                            failures.push(format!(
                                "{placed}: volume {v} against {} at home, past {width}",
                                at_home.volume
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("{read} placements read");
    assert!(
        failures.is_empty(),
        "{}\n{}",
        failures.join("\n"),
        test_utils::fuzz::replay()
    );
}
