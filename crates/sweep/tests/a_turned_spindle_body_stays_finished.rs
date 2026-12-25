//! **A finished spindle body turned off its axis stays finished**, and
//! its volume is the body's at home.
//!
//! Being finished is intrinsic (`[intrinsic.contingent]`): a rigid motion
//! cannot change it, and the move door (`FinishedBody::moved`) carries
//! every finding family but the session box across one. So a fresh
//! finish of the turned image must agree with the body at home.
//!
//! The bodies hold a spindle sheet face: the apple (a spindle's outer
//! sheet), the lemon (its inner one), and a frustum capped by a spindle
//! sheet, each fully revolved about the sketch `y` axis. Three turns take
//! that axis off every coordinate axis; the turn about `z` keeps it in
//! the sketch plane, where every reading of a meridian's half-plane is
//! exact, and is the control.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::certify::CertifyError;
use geom_brep::edge_nurbs::AnalyticRung3Refusal;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::try_revolved_about_y_at;

fn pv(x: f64, y: f64, bulge: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), bulge)
}

/// A named bulge loop in the sketch.
type Profile = (&'static str, Vec<(Point2<f64>, f64)>);

fn bodies() -> [Profile; 3] {
    let t8 = (core::f64::consts::PI / 8.0).tan();
    [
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
    ]
}

const TURNS: [(&str, [f64; 3], f64); 4] = [
    ("0.7 rad about (1, 2, 3)", [1.0, 2.0, 3.0], 0.7),
    ("0.5 rad about x", [1.0, 0.0, 0.0], 0.5),
    ("2 rad about (0.3, -0.8, 0.5)", [0.3, -0.8, 0.5], 2.0),
    ("1 rad about z (the control)", [0.0, 0.0, 1.0], 1.0),
];

/// Whether the run's ε is near the least the kernel admits, where
/// limb 2's bound on a cone's rim hundreds of metres long ends past it.
fn near_the_least(tol: Tol) -> bool {
    tol.eps() < 3e-12
}

/// Whether a finding is limb 2's kernel limit on an edge, which says
/// nothing of the body.
fn at_the_limit(finding: &topo::ValidationError) -> bool {
    matches!(
        finding,
        topo::ValidationError::EdgeCertification {
            error: CertifyError::AnalyticRung3(AnalyticRung3Refusal::KernelLimit { .. }),
            ..
        }
    )
}

#[test]
fn a_finished_spindle_body_turned_rigidly_finishes_with_its_home_volume() {
    let tol = Tol::witness();
    let mut failures = Vec::new();
    for (name, verts) in bodies() {
        // Near the least ε the frustum's cone rims are at the kernel's
        // limit, whichever door asks: the revolve may refuse it at home,
        // and that body then has no row there.
        let body = match try_revolved_about_y_at(verts, Revolution::Full, tol) {
            Ok(body) => body,
            Err(
                e @ sweep::RevolveError::Op {
                    source:
                        topo::EulerOpError::DescriptionUncertified {
                            error:
                                CertifyError::AnalyticRung3(AnalyticRung3Refusal::KernelLimit {
                                    ..
                                }),
                            ..
                        },
                },
            ) => {
                println!(
                    "SKIPPED at ε = {}: {name} does not revolve: {e:?}",
                    tol.eps()
                );
                continue;
            }
            Err(e) => panic!("{name} revolves: {e:?}"),
        };
        let home = topo::test_support::finished(name, body.clone(), tol);
        let at_home = topo::test_support::pinned_volume(name, &home, tol);
        for (turn, [x, y, z], angle) in TURNS {
            let motion = RigidMotion::rotation_about_normalized_axis(
                Point3::origin(),
                Vec3::new(x, y, z),
                angle,
            )
            .unwrap();
            let image = topo::transform_rigid(&body, &motion).unwrap();
            let what = format!("{name} turned {turn}");
            match topo::test_support::validate_completed(&image, tol) {
                // The same limit, asked of the turned rims
                // (`work/coneslope/a-turned-cones-rim-is-past-limb-2s-limit-near-the-least-eps.md`).
                Err(findings) if near_the_least(tol) && findings.iter().all(at_the_limit) => {
                    println!("SKIPPED at ε = {}: {what}: {findings:?}", tol.eps());
                }
                Err(findings) => failures.push(format!("{what} is refused: {findings:?}")),
                Ok(()) => {
                    let turned = topo::test_support::finished(&what, image, tol);
                    let v = topo::test_support::pinned_volume(&what, &turned, tol);
                    // Each volume is met to the pinned resolution, a mean
                    // boundary displacement, so the two differ by at most
                    // that over the area, twice.
                    let width = 2.0 * topo::test_support::pinned_len(tol) * at_home.surface_area;
                    if (v.volume - at_home.volume).abs() > width {
                        failures.push(format!(
                            "{what}: volume {} against {} at home, past {width}",
                            v.volume, at_home.volume
                        ));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
