//! Review probe for PR 10139 (reviewer's branch only, never merged):
//! coaxial poses the PR's rows do not build, each op's outcome printed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_y, brick, finished, revolved_about_y};
use topo::{AtRestBody, Body};

fn moved() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9)
}

fn placed(what: &str, body: &Body<f64>, pose: Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    finished(
        what,
        topo::transform_rigid(body, &geom_core::test_support::rigid(&pose, tol)).unwrap(),
        tol,
    )
}

/// A 45° cone about `y`, apex at station `apex`, opening up to `top`.
fn tool(apex: f64, top: f64, tol: Tol) -> Body<f64> {
    revolved_about_y(
        vec![
            (Point2::new(0.0, apex), 0.0),
            (Point2::new(top - apex, top), 0.0),
            (Point2::new(0.0, top), 0.0),
        ],
        sweep::Revolution::Full,
        tol,
    )
}

/// The plate `[−2, 2] × [lo, ½] × [−2, 2]` less the tool with its apex at
/// `−½`: a countersink at `lo = −1`, a conical through hole at `lo = −0.2`.
fn sunk(lo: f64, tol: Tol) -> Body<f64> {
    let plate = finished(
        "the plate",
        brick::<f64>((-2.0, 2.0), (lo, 0.5), (-2.0, 2.0), tol),
        tol,
    );
    let sink = finished("the tool", tool(-0.5, 1.0, tol), tol);
    let got = topo::subtract(&plate, &sink, tol).expect("the countersink builds");
    Body::clone(&got.body().expect("material").body)
}

fn torus(c: f64, tol: Tol) -> Body<f64> {
    revolved_about_y(
        vec![(Point2::new(0.7, c), 1.0), (Point2::new(1.3, c), 1.0)],
        sweep::Revolution::Full,
        tol,
    )
}

/// Every op in both orders, each outcome a line; the run panics with the
/// lines so the log shows them.
fn report(what: &str, a: &Body<f64>, b: &Body<f64>, pose: Affine3<f64>, want: [&str; 4]) {
    let tol = Tol::witness();
    let a = placed("a", a, pose, tol);
    let b = placed("b", b, pose, tol);
    let mut lines = vec![format!("eps {}", tol.eps())];
    let [u, i, ab, ba] = want;
    for (order, x, y) in [("a first", &a, &b), ("b first", &b, &a)] {
        for (op, run, want) in [
            ("union", topo::union(x, y, tol), u),
            ("inter", topo::intersect(x, y, tol), i),
            (
                "minus",
                topo::subtract(x, y, tol),
                if order == "a first" { ab } else { ba },
            ),
        ] {
            let got = match run {
                Err(e) => {
                    let s = format!("{e:?}");
                    format!("REFUSED {}", s.chars().take(420).collect::<String>())
                }
                Ok(res) => match res.body() {
                    None => "no material".to_string(),
                    Some(body) => {
                        match topo::mass_properties(
                            &body.body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        ) {
                            Ok(m) => format!(
                                "BUILT V = {:.9} ± {:e}",
                                m.enclosure.volume, m.enclosure.volume_pad
                            ),
                            Err(e) => format!("BUILT, does not measure: {e:?}"),
                        }
                    }
                },
            };
            lines.push(format!("PROBE|{what}|{order}|{op}|want {want}|{got}"));
        }
    }
    panic!("\n{}\n", lines.join("\n"));
}

const BALL: fn(f64) -> f64 = |r| 4.0 / 3.0 * PI * r * r * r;

/// S1: a ball seated in the countersink, tangent to its wall along the
/// circle at station −0.1.
fn seated(pose: Affine3<f64>, what: &str) {
    let tol = Tol::witness();
    let r = 0.8 * FRAC_1_SQRT_2;
    let plate = 24.0 - PI / 3.0;
    report(
        what,
        &sunk(-1.0, tol),
        &ball_poled_y(r, Vec3::new(0.0, 0.3, 0.0), tol),
        pose,
        [
            &format!("{:.9} (two lumps)", plate + BALL(r)),
            "none",
            &format!("{plate:.9}"),
            &format!("{:.9}", BALL(r)),
        ],
    );
}

#[test]
fn review_10139_probe_s1_a_ball_seated_tangent_in_the_countersink() {
    seated(Affine3::identity(), "S1 seated tangent ball");
}

#[test]
fn review_10139_probe_s1m_a_ball_seated_tangent_in_the_countersink_moved() {
    seated(moved(), "S1m seated tangent ball, moved");
}

/// S2: a ball through the conical hole's virtual apex (below the plate, on
/// no face), crossing the wall in the circle at station 0.2.
#[test]
fn review_10139_probe_s2_a_ball_through_a_frustums_virtual_apex_crossing_the_wall() {
    let tol = Tol::witness();
    report(
        "S2 ball through virtual apex, circle on the face",
        &sunk(-0.2, tol),
        &ball_poled_y(0.7, Vec3::new(0.0, 0.2, 0.0), tol),
        Affine3::identity(),
        ["?", "?", "?", "?"],
    );
}

/// S3: a ball through the virtual apex that holds the whole wall of the
/// hole inside it: its sphere meets the cone face nowhere.
#[test]
fn review_10139_probe_s3_a_ball_through_the_virtual_apex_holding_the_whole_wall() {
    let tol = Tol::witness();
    let (c, r) = (0.8_f64, 1.3_f64);
    let slab = |y: f64| PI * (r * r * y - (y - c).powi(3) / 3.0);
    let plate = 16.0 * 0.7 - PI / 3.0 * (1.0 - 0.027);
    let inter = slab(0.5) - slab(-0.2) - PI / 3.0 * (1.0 - 0.027);
    report(
        "S3 ball through virtual apex, wall inside the ball",
        &sunk(-0.2, tol),
        &ball_poled_y(r, Vec3::new(0.0, c, 0.0), tol),
        Affine3::identity(),
        [
            &format!("{:.9}", plate + BALL(r) - inter),
            &format!("{inter:.9}"),
            &format!("{:.9}", plate - inter),
            &format!("{:.9}", BALL(r) - inter),
        ],
    );
}

/// S4: a ball tangent to the hole's cone above the plate, off the face: it
/// dips into the mouth and touches nothing.
#[test]
fn review_10139_probe_s4_a_ball_tangent_to_the_cone_off_the_face() {
    let tol = Tol::witness();
    let r = 2.2 * FRAC_1_SQRT_2;
    let plate = 16.0 * 0.7 - PI / 3.0 * (1.0 - 0.027);
    report(
        "S4 ball tangent to the extended cone, disjoint",
        &sunk(-0.2, tol),
        &ball_poled_y(r, Vec3::new(0.0, 1.7, 0.0), tol),
        Affine3::identity(),
        [
            &format!("{:.9} (two lumps)", plate + BALL(r)),
            "none",
            &format!("{plate:.9}"),
            &format!("{:.9}", BALL(r)),
        ],
    );
}

const TORUS: f64 = 2.0 * PI * PI * 0.09;
const CONE: f64 = PI / 3.0 * 8.0;

/// S5: a torus whose tube grazes the cone's wall from outside.
#[test]
fn review_10139_probe_s5_a_torus_grazing_the_cone_from_outside() {
    let tol = Tol::witness();
    report(
        "S5 torus grazing from outside",
        &tool(0.0, 2.0, tol),
        &torus(1.0 - 0.3 * 2.0_f64.sqrt(), tol),
        Affine3::identity(),
        [
            &format!("{:.9} (two lumps)", CONE + TORUS),
            "none",
            &format!("{CONE:.9}"),
            &format!("{TORUS:.9}"),
        ],
    );
}

/// S5b: a torus inside the cone whose tube grazes its wall.
#[test]
fn review_10139_probe_s5b_a_torus_grazing_the_cone_from_inside() {
    let tol = Tol::witness();
    report(
        "S5b torus grazing from inside",
        &tool(0.0, 2.0, tol),
        &torus(1.0 + 0.3 * 2.0_f64.sqrt(), tol),
        Affine3::identity(),
        [
            &format!("{CONE:.9}"),
            &format!("{TORUS:.9}"),
            &format!("{:.9}", CONE - TORUS),
            "none",
        ],
    );
}

/// S6: a ball inside the cone, tangent to its wall along a circle.
#[test]
fn review_10139_probe_s6_a_ball_inside_the_cone_tangent_to_its_wall() {
    let tol = Tol::witness();
    let r = FRAC_1_SQRT_2;
    report(
        "S6 ball inside the cone, tangent",
        &tool(0.0, 2.0, tol),
        &ball_poled_y(r, Vec3::new(0.0, 1.0, 0.0), tol),
        Affine3::identity(),
        [
            &format!("{CONE:.9}"),
            &format!("{:.9}", BALL(r)),
            &format!("{:.9}", CONE - BALL(r)),
            "none",
        ],
    );
}

/// S7: a ball on the axis holding the whole wall of the hole, clear of
/// the virtual apex: its sphere's two circles stand off the face (above
/// the plate, and on the other nappe).
#[test]
fn review_10139_probe_s7_a_ball_holding_the_whole_wall_clear_of_the_apex() {
    let tol = Tol::witness();
    let (c, r) = (0.8_f64, 1.4_f64);
    let slab = |y: f64| PI * (r * r * y - (y - c).powi(3) / 3.0);
    let plate = 16.0 * 0.7 - PI / 3.0 * (1.0 - 0.027);
    let inter = slab(0.5) - slab(-0.2) - PI / 3.0 * (1.0 - 0.027);
    report(
        "S7 ball holding the wall, clear of the apex",
        &sunk(-0.2, tol),
        &ball_poled_y(r, Vec3::new(0.0, c, 0.0), tol),
        Affine3::identity(),
        [
            &format!("{:.9}", plate + BALL(r) - inter),
            &format!("{inter:.9}"),
            &format!("{:.9}", plate - inter),
            &format!("{:.9}", BALL(r) - inter),
        ],
    );
}
