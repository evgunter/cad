//! **Whether a pair may meet is a fact about the pair, not its pose.**
//!
//! Each fixture below is two operands with a curved face (a cone wall;
//! an `Approx` cap, which no ray test crosses) clear of a planar operand,
//! turned TOGETHER through a set of
//! rigid poses and scales. Every pose gets the same verdict: every op,
//! in both orders, builds, and weighs what the disjoint operands'
//! closed forms say — the cone frustum's `π∫(r_out² − r_in²) dy`, the
//! boxes' products — never the kernel's own reading of either operand.
//! The world box of a turned face widens by how it is turned, so a
//! verdict read off world-axis box overlap alone flips with the pose.
//!
//! The twin that must NOT clear: the same cone with the bar through
//! its wall builds at every pose, under every op, on the hyperbolas the
//! bar's axis-parallel faces cut. A pair cleared that touches would be a
//! wrong body.
//!
//! The ball rows hold the extent scan's section circle to its own
//! extent: a brick beside a ball whose face carriers cut the sphere in
//! circles that lie off the faces.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::brick;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

use crate::common::approx::box_with_approx_cap;
use crate::common::oracles::simpson;

/// The rigid poses every pair is turned through, together: the
/// identity and three turns about each world axis and about a skew
/// one, all through the origin.
fn poses() -> Vec<(String, Affine3<f64>)> {
    let axes = [
        ("x", Vec3::new(1.0, 0.0, 0.0)),
        ("y", Vec3::new(0.0, 1.0, 0.0)),
        ("z", Vec3::new(0.0, 0.0, 1.0)),
        ("(1,2,3)", Vec3::new(1.0, 2.0, 3.0).normalize()),
    ];
    let mut out = vec![("identity".to_owned(), Affine3::identity())];
    for (name, axis) in axes {
        for angle in [0.3, PI / 4.0, 1.2] {
            out.push((
                format!("{angle:.4} about {name}"),
                Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, angle),
            ));
        }
    }
    out
}

/// The scales the cone pair is built at.
const SCALES: [f64; 3] = [0.1, 1.0, 10.0];

/// An annular frustum about the y axis, scaled by `s`: inner wall a
/// cylinder `r = 0.2`, outer wall the cone from `r = 0.6` at `y = 0`
/// to `r = 0.4` at `y = 0.6`.
fn frustum(s: f64, tol: Tol) -> Body<f64> {
    let lp = bulge_loop(
        [(0.2, 0.0), (0.6, 0.0), (0.4, 0.6), (0.2, 0.6)]
            .into_iter()
            .map(|(r, y)| (Point2::new(r * s, y * s), 0.0))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        tol,
    )
    .unwrap()
    .body
    .into_body()
}

/// [`frustum`]'s volume: `π∫₀^{0.6}((0.6 − y/3)² − 0.2²) dy · s³`
/// `= π·((0.6³ − 0.4³) − 0.024)·s³ = 0.128π·s³`.
fn frustum_volume(s: f64) -> f64 {
    0.128 * PI * s.powi(3)
}

/// A ball of radius `r` about the origin, poled on y.
fn ball(r: f64) -> Body<f64> {
    sweep::test_support::revolved_about_y(
        vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
        Revolution::Full,
        Tol::witness(),
    )
}

fn posed(what: &str, body: &Body<f64>, map: &Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let b = topo::transform_rigid(body, &geom_core::test_support::rigid(map, tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    topo::test_support::finished(what, b, tol)
}

/// One op's body held to every validation tier, to being a legal operand
/// of the next boolean, and to the volume `truth`.
fn assert_builds(label: &str, out: Result<BooleanResult<f64>, BooleanError>, truth: f64) {
    let tol = Tol::witness();
    let out = out.unwrap_or_else(|e| panic!("{label}: refused {e:?}"));
    let BooleanResult::Body(out) = out else {
        panic!("{label}: came back empty");
    };
    assert_eq!(topo::validate(&out.body), Ok(()), "{label}: validate");
    assert_eq!(topo::validate_closed(&out.body), Ok(()), "{label}: closed");
    assert_eq!(
        topo::validate_geometric(&out.body, tol),
        Ok(()),
        "{label}: tier 3"
    );
    sweep::test_support::assert_legal_operand(label, &out.body, tol);
    let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{label}: mass properties {e:?}"));
    assert!(
        (m.enclosure.volume - truth).abs() <= m.enclosure.volume_pad + 1e-9 * truth,
        "{label}: volume {} ± {} against the closed form {truth}",
        m.enclosure.volume,
        m.enclosure.volume_pad
    );
}

/// `a` and `b`, disjoint, under ∪, ∩ and both ∖: each body held to
/// [`assert_builds`]' checks at the closed form, `∩` empty.
fn assert_apart_every_op(
    label: &str,
    (a, v_a): (&AtRestBody<f64>, f64),
    (b, v_b): (&AtRestBody<f64>, f64),
) {
    let tol = Tol::witness();
    let run = |op: &str, out, truth| assert_builds(&format!("{label}, {op}"), out, truth);
    run("∪", topo::union(a, b, tol), v_a + v_b);
    run("a ∖ b", topo::subtract(a, b, tol), v_a);
    run("b ∖ a", topo::subtract(b, a, tol), v_b);
    for (op, out) in [
        ("a ∩ b", topo::intersect(a, b, tol)),
        ("b ∩ a", topo::intersect(b, a, tol)),
    ] {
        assert!(
            matches!(out, Ok(BooleanResult::Empty)),
            "{label}, {op}: disjoint operands meet in nothing, got {:?}",
            out.map(|r| r.body().is_some())
        );
    }
}

#[test]
fn a_cone_wall_clear_of_a_bar_builds_at_every_pose_and_scale() {
    let tol = Tol::witness();
    for s in SCALES {
        let cone = frustum(s, tol);
        let bar = brick::<f64>(
            (0.7 * s, 1.2 * s),
            (0.1 * s, 0.5 * s),
            (-0.2 * s, 0.2 * s),
            tol,
        );
        for (pose, map) in poses() {
            let label = format!("ε {:e}, scale {s}, {pose}", tol.eps());
            assert_apart_every_op(
                &label,
                (&posed("the frustum", &cone, &map, tol), frustum_volume(s)),
                (&posed("the bar", &bar, &map, tol), 0.08 * s.powi(3)),
            );
        }
    }
}

/// The `Approx` cap clears every face of the bar at every pose, so each
/// op reaches the classification, which crosses the cap on its fitted
/// chart (`geom_brep::curve_face::line_patch`, PR 7798), and every op
/// builds to the closed forms: the box `2 × 2 × 1`, the bar
/// `0.5 × 1 × 0.6`.
///
/// The capped box's own probes hold the reading at every pose. The box
/// is `[0, 2]² × [0, 1]`, its cap fitted to `z = 1` within `fit`. A probe
/// inside it that stands off every face by `fit` plus four times the
/// band's escalation reads `In`: past the fit and the band, the fitted
/// chart's side is the plane's. A point on the box or in band of it
/// never reads `In` or `Out`; a point definitely past it reads `Out`, and
/// the one over the cap near a corner is past the hull only along the
/// box's `z` normal (inside it along the anchor axis), so it reads `Out`
/// through the planar-normal candidate alone. A probe near a face
/// stands off it by a multiple of the run's band, past the cap's fit, so
/// it means the same at every ε.
///
/// Every third pose, and every turn about `z` and about the skew axis,
/// which are where a world-axis reading refused: re-certifying the fit
/// per pose is what this row spends.
#[test]
fn an_approx_cap_clear_of_a_bar_reads_alike_at_every_pose() {
    use topo::SolidContainment::{In, Out};
    let tol = Tol::witness();
    let band = crate::common::approx::band();
    let eps = tol.eps();
    let fit = 1e-9;
    let (capped, _) = box_with_approx_cap(0.05, fit);
    let clear = fit + 4.0 * band.escalate();
    let bar = brick::<f64>((2.3, 2.8), (0.5, 1.5), (0.2, 0.8), tol);
    let inside = [
        ("the centre", Point3::new(1.0, 1.0, 0.5)),
        ("just under the cap", Point3::new(1.0, 1.0, 1.0 - clear)),
        (
            "inside, near a side face",
            Point3::new(2.0 - clear, clear, clear),
        ),
    ];
    let unread = [
        ("on the cap", Point3::new(1.0, 1.0, 1.0)),
        (
            "in band over the cap",
            Point3::new(1.0, 1.0, 1.0 + 0.5 * eps),
        ),
        (
            "in band of the corner",
            Point3::new(2.0 + 0.5 * eps, 2.0 + 0.5 * eps, 1.0 + 0.5 * eps),
        ),
    ];
    let outside = [
        ("over the cap", Point3::new(1.0, 1.0, 1.5)),
        ("beside", Point3::new(2.5, 1.0, 0.5)),
        ("far on the diagonal", Point3::new(3.0, 3.0, 3.0)),
        ("just over the cap", Point3::new(1.0, 1.0, 1.0 + clear)),
        ("over the cap near a corner", Point3::new(1.9, 1.9, 1.05)),
    ];
    let walked = poses().into_iter().enumerate().filter(|(i, (pose, _))| {
        i % 3 == 0 || pose.ends_with("about z") || pose.ends_with("about (1,2,3)")
    });
    for (_, (pose, map)) in walked {
        let label = format!("ε {eps:e}, {pose}");
        let box_ = posed("the capped box", &capped, &map, tol);
        for (what, q) in inside {
            let got = topo::point_in_solid(&box_, map.transform_point(q), band, tol);
            assert!(
                matches!(got, Ok(In)),
                "{label}, {what}: inside the box, got {got:?}"
            );
        }
        for (what, q) in unread {
            let got = topo::point_in_solid(&box_, map.transform_point(q), band, tol);
            assert!(
                !matches!(got, Ok(In | Out)),
                "{label}, {what}: on or in band of the box, no side is read, got {got:?}"
            );
        }
        for (what, q) in outside {
            let got = topo::point_in_solid(&box_, map.transform_point(q), band, tol);
            assert!(
                matches!(got, Ok(Out)),
                "{label}, {what}: past the box, got {got:?}"
            );
        }
        assert_apart_every_op(
            &label,
            (&box_, 4.0),
            (&posed("the bar", &bar, &map, tol), 0.3),
        );
    }
}

/// The bar `y ∈ [0.25, 0.35]`, `|z| ≤ 0.05` runs through both sides of
/// the frustum's wall and its bore: over each point of its section the
/// overlap is the two chords between the bore and the cone,
/// `2·(√(R² − z²) − √(0.2² − z²))` at `R = 0.6 − y/3`. The first bite's
/// run borders the piece it leaves on every side, so the second bite's
/// ring is homed by the point-in-face door (`chord_join::ring_in_run`).
/// At 1e-6 every path the parity reads passes a run edge in band, and
/// the same door decides.
///
/// The thirteen poses take the three scales and the four ops in turn,
/// which meets every scale with every op.
#[test]
fn a_bar_through_the_cone_wall_builds_at_every_pose() {
    let tol = Tol::witness();
    let chords =
        |y: f64, z: f64| 2.0 * (((0.6 - y / 3.0).powi(2) - z * z).sqrt() - (0.04 - z * z).sqrt());
    let overlap = simpson(&|y| simpson(&|z| chords(y, z), -0.05, 0.05), 0.25, 0.35);
    for (i, (pose, map)) in poses().into_iter().enumerate() {
        let s = SCALES[i % SCALES.len()];
        let cube = s.powi(3);
        let bar = brick::<f64>((-s, s), (0.25 * s, 0.35 * s), (-0.05 * s, 0.05 * s), tol);
        let a = posed("the frustum", &frustum(s, tol), &map, tol);
        let b = posed("the bar", &bar, &map, tol);
        let (v_a, v_b, v_ab) = (frustum_volume(s), 0.02 * cube, overlap * cube);
        let (op, out, truth) = match i % 4 {
            0 => ("∪", topo::union(&a, &b, tol), v_a + v_b - v_ab),
            1 => ("∩", topo::intersect(&a, &b, tol), v_ab),
            2 => ("a ∖ b", topo::subtract(&a, &b, tol), v_a - v_ab),
            _ => ("b ∖ a", topo::subtract(&b, &a, tol), v_b - v_ab),
        };
        let label = format!("ε {:e}, scale {s}, {pose}, {op}", tol.eps());
        assert_builds(&label, out, truth);
    }
}

#[test]
fn a_brick_beside_a_ball_builds_at_every_pose() {
    let tol = Tol::witness();
    let sphere = ball(1.0);
    let block = brick::<f64>((1.1, 2.0), (-0.3, 0.3), (0.5, 1.5), tol);
    for (pose, map) in poses() {
        assert_apart_every_op(
            &format!("ε {:e}, {pose}", tol.eps()),
            (&posed("the ball", &sphere, &map, tol), 4.0 / 3.0 * PI),
            (&posed("the brick", &block, &map, tol), 0.9 * 0.6),
        );
    }
}
