//! **The interior-loop guard asks two implicit faces first**, driven from
//! bodies: where each face ends and the rectangle of its surface's chart
//! that holds it are read off the body (`topo::cover::implicit_face`). The
//! stage's own rows are `geom_brep`'s
//! (`pair_section::spline_implicit::faces`, `implicit_rows` and
//! `implicit_fuzz`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::oracles::volume_slack;
use geom::SurfaceKind;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, revolved_about_y, tube_frame};
use sweep::{Revolution, TubeWindow, tube_along_arc};
use topo::{Body, BooleanError};

fn tol() -> Tol {
    Tol::witness()
}

/// The bulb's blend from neck to flare, as the wall of a solid turned about
/// `y`: a ring of 0.55 and a tube of 0.325 about the height 2.58, from the
/// neck's radius there down through a twelfth of a turn.
fn blend() -> Body<f64> {
    let on = |a: f64| Point2::new(0.55 + 0.325 * a.cos(), 2.58 + 0.325 * a.sin());
    let (low, high) = (on(PI + PI / 6.0), on(PI));
    revolved_about_y(
        vec![
            (Point2::new(0.0, low.y), 0.0),
            (low, -(PI / 24.0).tan()),
            (high, 0.0),
            (Point2::new(0.0, high.y), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// The loop's outer wall on its first arc, as a solid elbow of `turned`
/// radians from the axis at the height 3: up, over and down.
fn elbow(turned: f64) -> Body<f64> {
    tube_along_arc(
        tube_frame(
            Point3::new(1.2, 3.0, 0.0),
            -Vec3::unit_z(),
            -Vec3::unit_x(),
            tol(),
        ),
        1.2,
        TubeWindow::Arc {
            t0: 0.0,
            t1: turned,
        },
        0.275,
        tol(),
    )
    .expect("the elbow builds")
    .body
    .into_body()
}

/// **Two surfaces that nearly touch where neither face is say nothing of
/// the two faces.** The bottle's blend and its loop's wall stand 0.4 mm
/// apart at a saddle 0.08 above the one and on the quarter turn the other
/// leaves out, where no reading of the two whole tori settles in its
/// budget. Every pair of the two faces clears by the faces' own reading, and
/// the union builds the two bodies apart.
#[test]
fn a_near_touch_of_two_tori_off_both_faces_is_nothing_to_them() {
    let (a, b) = (
        finished("the blend", blend(), tol()),
        finished("the elbow", elbow(1.5 * PI), tol()),
    );
    let torus = |body: &Body<f64>, face| {
        body.face_surface(face).expect("a face").kind() == SurfaceKind::Torus
    };
    let verdicts: Vec<_> = topo::test_support::no_event_section_report(&a, &b, &[], tol())
        .expect("the section pass reads every pair")
        .into_iter()
        .filter(|(f, g, _)| torus(&a, *f) && torus(&b, *g))
        .map(|(_, _, verdict)| verdict)
        .collect();
    assert!(
        !verdicts.is_empty() && verdicts.iter().all(|v| v == "Ok([Faces])"),
        "{verdicts:?}"
    );
    topo::union(&a, &b, tol()).expect("the union builds");
}

/// **Walls that meet along a rim they are tangent at are not the guard's to
/// refuse**: a quarter bend on another, turned back or square to it, and on
/// a straight pipe, cap on cap. Neither the surfaces' section nor the two
/// faces clears such a pair, whose tangency is on both, and the union builds
/// to the two volumes' sum, each by Pappus.
#[test]
fn bends_and_a_pipe_on_one_rim_build() {
    const R: f64 = 1.2;
    const TUBE: f64 = 0.275;
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    // From the origin along `heading`, turning away from `out`.
    let bend = |heading: Vec3<f64>, out: Vec3<f64>| {
        tube_along_arc(
            tube_frame(Point3::origin() - out * R, out.cross(heading), out, tol()),
            R,
            TubeWindow::Arc {
                t0: 0.0,
                t1: 0.5 * PI,
            },
            TUBE,
            tol(),
        )
        .expect("the bend builds")
        .body
        .into_body()
    };
    let pipe = revolved_about_y(
        vec![
            (Point2::new(0.0, -1.0), 0.0),
            (Point2::new(TUBE, -1.0), 0.0),
            (Point2::new(TUBE, 0.0), 0.0),
            (Point2::new(0.0, 0.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    let quarter = R * 0.5 * PI;
    let up = finished("the bend up", bend(y, -x), tol());
    for (what, below, length) in [
        ("a bend turned back", bend(-y, x), quarter),
        ("a bend square to it", bend(-y, z), quarter),
        ("a pipe", pipe, 1.0),
    ] {
        let below = finished(what, below, tol());
        let r = topo::union(&up, &below, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let b = r.body().unwrap_or_else(|| panic!("{what}: empty"));
        let m = topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol()))
            .expect("the volume integrates")
            .enclosure;
        let want = PI * TUBE * TUBE * (quarter + length);
        assert!(
            (m.volume - want).abs() <= volume_slack(&m, want),
            "{what}: volume {} against {want}",
            m.volume
        );
    }
}

/// `body` turned by `angle` about the line through the origin along `axis`,
/// and moved by `by`.
fn moved(body: &Body<f64>, (axis, angle): (Vec3<f64>, f64), by: Vec3<f64>) -> Body<f64> {
    let to = Affine3::translation(by) * Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    topo::transform_rigid(body, &geom_core::test_support::rigid(&to, tol())).expect("it moves")
}

/// A solid turned about `y`: its profile's corners after the axis's lower
/// point, each with the bulge toward the next.
fn turned(profile: &[(f64, f64, f64)]) -> Body<f64> {
    let on = |&(x, y, bulge): &(f64, f64, f64)| (Point2::new(x, y), bulge);
    revolved_about_y(profile.iter().map(on).collect(), Revolution::Full, tol())
}

/// A rod of radius `r` about `y`, `half` a length to either side.
fn rod(r: f64, half: f64) -> Body<f64> {
    turned(&[
        (0.0, -half, 0.0),
        (r, -half, 0.0),
        (r, half, 0.0),
        (0.0, half, 0.0),
    ])
}

/// What the interior-loop guard reads of the two bodies' curved faces.
fn curved(a: &Body<f64>, b: &Body<f64>) -> Vec<String> {
    let (a, b) = (
        finished("A", a.clone(), tol()),
        finished("B", b.clone(), tol()),
    );
    let flat = |body: &Body<f64>, face| {
        body.face_surface(face).expect("a face").kind() == SurfaceKind::Plane
    };
    topo::test_support::no_event_section_report(&a, &b, &[], tol())
        .expect("the section pass reads every pair")
        .into_iter()
        .filter(|(f, g, _)| !flat(&a, *f) && !flat(&b, *g))
        .map(|(_, _, verdict)| verdict)
        .collect()
}

/// **Two walls that touch inside both faces, to within the band, refuse
/// every op by name.** A ball resting in a hollow of a rod's wall from
/// within, and a thinner rod laid across it from without, each touching at
/// one point off every edge, exactly or a third of ε short or deep. No edge
/// crosses a face, so the no-crossings path's extent scan is all that reads
/// the contact.
#[test]
fn a_contact_inside_both_faces_refuses_by_name() {
    let eps = tol().eps();
    let wall = rod(2.0, 2.0);
    let ball = turned(&[(0.0, -0.5, 1.0), (0.0, 0.5, 0.0)]);
    // Off the seam of the wall, which stands on the plane `z = 0`.
    let out = Vec3::new(0.6, 0.0, 0.8);
    for gap in [0.0, eps / 3.0, -eps / 3.0] {
        for (what, other) in [
            ("a ball within", moved(&ball, (out, 0.4), out * (1.5 - gap))),
            (
                "a rod across",
                moved(&rod(0.5, 1.0), (out, 0.6), out * (2.5 + gap)),
            ),
        ] {
            let (a, b) = (
                finished("the wall", wall.clone(), tol()),
                finished(what, other, tol()),
            );
            for (op, r) in [
                ("∪", topo::union(&a, &b, tol())),
                ("∩", topo::intersect(&a, &b, tol())),
                ("A ∖ B", topo::subtract(&a, &b, tol())),
                ("B ∖ A", topo::subtract(&b, &a, tol())),
            ] {
                assert!(
                    matches!(&r, Err(BooleanError::FallbackExtentUnsupported { what, .. })
                        if what.contains("tangent")),
                    "{what}, {gap:e} off, {op}: {r:?}"
                );
            }
        }
    }
}

/// **A loop round a pole or an apex, or through it, is not cleared**, read
/// off bodies whose faces hold one: a ball's cap and a cone's tip, each
/// against a rod or a ball whose section with it is one loop inside both, in either
/// order. A rod's loop at the pole is certified, so the two faces are not
/// asked; the ball through the apex reads as a touch there, and the faces,
/// asked, do not clear it. Round the apex the loop winds the cone, so it
/// crosses the cone's seam, an edge, and clears as that.
#[test]
fn a_loop_at_a_pole_or_an_apex_is_not_cleared() {
    let half = 0.75_f64.sqrt();
    let cap = turned(&[
        (0.0, 0.5, 0.0),
        (half, 0.5, (PI / 12.0).tan()),
        (0.0, 1.0, 0.0),
    ]);
    let tip = turned(&[(0.0, 0.0, 0.0), (0.5, 1.0, 0.0), (0.0, 1.0, 0.0)]);
    let ball = |r: f64| turned(&[(0.0, -r, 1.0), (0.0, r, 0.0)]);
    let x = Vec3::unit_x();
    // Along `x`, its seam away from the cap.
    let across = |by| moved(&rod(0.3, 1.0), (Vec3::unit_z(), -0.5 * PI), by);
    for (what, a, b, reads) in [
        (
            "a rod across the pole",
            &cap,
            across(Vec3::new(0.0, 1.25, 0.05)),
            "Err(Loop)",
        ),
        (
            "a rod's loop through the pole",
            &cap,
            across(Vec3::new(0.0, 1.0 + 0.08_f64.sqrt(), 0.1)),
            "Err(Loop)",
        ),
        (
            "a ball round the apex",
            &tip,
            moved(&ball(0.3), (x, 1.0), Vec3::new(0.05, 0.0, 0.0)),
            "Ok([Essential(",
        ),
        (
            "a ball through the apex",
            &tip,
            moved(&ball(0.26_f64.sqrt()), (x, 1.0), Vec3::new(-0.5, 0.1, 0.0)),
            "Err(Tangent(",
        ),
    ] {
        for (a, b) in [(a, &b), (&b, a)] {
            let read = curved(a, b);
            assert!(
                !read.is_empty() && read.iter().all(|v| v.starts_with(reads)),
                "{what}: {read:?}"
            );
        }
    }
}

/// The four ops on `a` and `b`, by name.
fn ops(a: &Body<f64>, b: &Body<f64>) -> [(&'static str, Built); 4] {
    let (a, b) = (
        finished("A", a.clone(), tol()),
        finished("B", b.clone(), tol()),
    );
    [
        ("A ∪ B", topo::union(&a, &b, tol())),
        ("A ∩ B", topo::intersect(&a, &b, tol())),
        ("A ∖ B", topo::subtract(&a, &b, tol())),
        ("B ∖ A", topo::subtract(&b, &a, tol())),
    ]
}

type Built = Result<topo::BooleanResult<f64>, BooleanError>;

/// A ring about `y`, whole.
fn ring(major: f64, minor: f64) -> Body<f64> {
    turned(&[(major, -minor, 1.0), (major, minor, 1.0)])
}

/// **A ring touched on its outer equator refuses every op by name, and
/// parts once the two stand apart**: by a ball, at a gap in the band's zero;
/// and by a thinner ring stood upright on it, up to three ε. At thirty ε
/// each pair builds as two solids.
#[test]
fn a_ring_touched_outside_refuses_and_apart_builds() {
    let eps = tol().eps();
    let out = Vec3::new(1.0_f64.cos(), 0.0, 1.0_f64.sin());
    let ball = turned(&[(0.0, -0.2, 1.0), (0.0, 0.2, 0.0)]);
    // Its axis `(−sin 1, 0, cos 1)`, from `y`.
    let across = Vec3::unit_y().cross(Vec3::new(-out.z, 0.0, out.x));
    let upright = moved(&ring(0.3, 0.1), (across, 0.5 * PI), Vec3::zero());
    for (what, other, at, touching) in [
        ("a ball", ball, 1.5, [0.0, 0.3, 0.9]),
        ("a ring", upright, 1.7, [0.0, 0.9, 3.0]),
    ] {
        let stood = |gap: f64| moved(&other, (Vec3::unit_y(), 0.0), out * (at + gap * eps));
        for gap in touching {
            for (op, r) in ops(&ring(1.0, 0.3), &stood(gap)) {
                assert!(
                    matches!(&r, Err(BooleanError::FallbackExtentUnsupported { .. })),
                    "{what}, {gap} ε off, {op}: {r:?}"
                );
            }
        }
        let [(_, union), ..] = ops(&ring(1.0, 0.3), &stood(30.0));
        let union = union.unwrap_or_else(|e| panic!("{what}, apart: {e:?}"));
        let body = &union.body().expect("a body").body;
        assert_eq!(body.solids().count(), 2, "{what}, apart");
    }
}

/// The area two discs share, `d` between their centres.
fn overlap(r: f64, s: f64, d: f64) -> f64 {
    if d >= r + s {
        return 0.0;
    }
    if d <= (r - s).abs() {
        return PI * r.min(s).powi(2);
    }
    let part = |r: f64, s: f64| {
        let x = (d * d + r * r - s * s) / (2.0 * d);
        r * r * (x / r).acos() - x * (r * r - x * x).sqrt()
    };
    part(r, s) + part(s, r)
}

/// **A ball at a cone's apex**: over the tip, whose section winds the cone,
/// every op builds, the four volumes adding up; beside the tip, whose section
/// is a loop inside both faces a millimetre off the apex, every op builds
/// too, each volume the slice-by-slice oracle's. The ball's face reaches
/// both its poles and the cone's its apex, so each is held a whole turn.
///
/// Beside the tip the ball also meets the cone's far nappe, past the apex,
/// which no face reaches. Read over the sphere's own ball, as before the
/// cone pairs read their own region (C3), every op refused at the
/// interior-loop guard (`CurvedPairUnsupported { site: InteriorLoopGuard }`;
/// at a coarse ε the join refused first). Read over the cover, whose window
/// along the cone's axis ends at the apex, the far nappe is no section of
/// the pair's, and every op builds: the row holds each op's volume to its
/// slice-by-slice oracle.
#[test]
fn a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
    let cone = turned(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (0.0, 1.0, 0.0)]);
    let ball = |at| {
        let ball = turned(&[(0.0, -0.2, 1.0), (0.0, 0.2, 0.0)]);
        moved(&ball, (Vec3::unit_y(), 0.0), at)
    };
    // Each at the width the closest claim below asks.
    let volume = |what: &str, r: Built| {
        let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let b = r.body().unwrap_or_else(|| panic!("{what}: empty"));
        crate::common::differential::measured_within(&b.body, tol(), 1e-8)
            .expect("the volume integrates")
            .enclosure
            .volume
    };
    let [union, shared, less, rest] =
        ops(&cone, &ball(Vec3::new(0.05, 1.02, -0.03))).map(|(op, r)| volume(op, r));
    let (cone_is, ball_is) = (2.0 * PI / 3.0, 4.0 / 3.0 * PI * 0.2_f64.powi(3));
    // Slice by slice across `y`: a disc of the cone and a disc of the ball.
    let apart = 0.05_f64.hypot(0.03);
    let steps = 20_000;
    let (low, high) = (0.82, 1.0);
    let wide = (high - low) / f64::from(steps);
    let slices: f64 = (0..steps)
        .map(|k| {
            let y = low + wide * (f64::from(k) + 0.5);
            let of_ball = (0.2_f64.powi(2) - (y - 1.02).powi(2)).max(0.0).sqrt();
            overlap(0.5 * (1.0 - y), of_ball, apart)
        })
        .sum();
    assert!((shared - slices * wide).abs() < 1e-8, "shared {shared}");
    for (what, got, want) in [
        ("∪", union, cone_is + ball_is - shared),
        ("A ∖ B", less, cone_is - shared),
        ("B ∖ A", rest, ball_is - shared),
    ] {
        assert!((got - want).abs() < 1e-6, "{what}: {got} against {want}");
    }
    // Beside the tip: the ball's slices across `y` stand `0.201` off the
    // cone's axis, from `y = 0.82` (the ball reaches to `y = 0.8`, and
    // the overlap starts near `0.84`) to the apex.
    let shared: f64 = (0..steps)
        .map(|k| {
            let y = low + wide * (f64::from(k) + 0.5);
            let of_ball = (0.2_f64.powi(2) - (y - 1.0).powi(2)).max(0.0).sqrt();
            overlap(0.5 * (1.0 - y), of_ball, 0.201)
        })
        .sum::<f64>()
        * wide;
    let beside = ops(&cone, &ball(Vec3::new(0.201, 1.0, 0.0)));
    for ((op, r), want) in beside.into_iter().zip([
        cone_is + ball_is - shared,
        shared,
        cone_is - shared,
        ball_is - shared,
    ]) {
        let what = format!("beside the tip, {op}");
        let got = volume(&what, r);
        assert!((got - want).abs() < 1e-8, "{what}: {got} against {want}");
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod lane_mut {
    #[test]
    fn mut__none__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__cone_ruled_operation__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__cone_sphere_ball__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__cover_as_ball__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__apex_regardless__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__no_window_sweep__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__march_no_window__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__coverage_no_window__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__node_keeps_window__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__window_both_ends__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__stance_by_nearest__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__near_halved__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__hi_dropped__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn mut__lo_dropped__a_ball_at_a_cones_apex_builds_over_it_and_beside_it() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
}
