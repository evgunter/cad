//! **The cone doors under a boolean's operand lanes** — face-level
//! containment on a cone face, and the C5 gate of the face-replacement
//! door asked about the POSE of a routed pair rather than its kinds.
//!
//! Both are ground a cone operand stands on before the verbs admit it:
//! the crossing layer places every landing point with
//! `curved_face_containment`'s placement, and the offset door re-states
//! every boundary edge through the C5 table.
//!
//! - **Face containment on a cone face** answered nothing. It now reads
//!   the double-cone carrier first, then the face's OWN region, read from
//!   its boundary edges (`topo::ruled_region`), never its
//!   surface group's — and the rows hold what a wrong
//!   answer would break: a full frustum's one wall face holds its
//!   wall, a quarter cone holds its quadrant and not the others, the
//!   mirror nappe and the carrier past the slant window are outside,
//!   and the apex-closed face of one full cone holds its wall too.
//! - **The C5 gate** asks the arm about the pose, not only the kind
//!   pair. A wedge's cap holds the axis, where the plane×cone arm serves
//!   the generator pair; offset, it stands off the axis and cuts a
//!   hyperbola, whose exact arc the moved edge takes;
//!   an axis-normal cap, whose circle the arm serves, passes too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common;

use crate::common::approx::band;
use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop};
use revolve_common::*;
use sweep::{Revolution, revolve};
use topo::{Body, FaceContainment, FaceKey};

/// The `revolve_cone` triangle: apex `(0, 1, 0)`, base radius `1` at
/// `y = 0`, half-angle `π/4`. The carrier is `ρ = 1 − y`.
fn triangle() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.0, 1.0),
    ])
}

/// The full cone: its two bands are APEX-CLOSED.
fn cone() -> Body<f64> {
    revolve(
        &validated(vec![triangle()]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// A frustum clear of its (virtual) apex at `(0, 2, 0)`: base radius
/// `1` at `y = 0`, top radius `0.5` at `y = 1`. The carrier is
/// `ρ = 1 − y/2`.
fn frustum() -> Body<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.5, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// The triangle through a quarter turn: ONE cone face over the quadrant
/// `x > 0, z < 0`, two wedge caps through the apex, and the base disc.
fn quarter_cone() -> Body<f64> {
    revolve(
        &validated(vec![triangle()]),
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

fn faces_where(body: &Body<f64>, pred: impl Fn(&geom::Surface<f64>) -> bool) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| body.face_surface(*fk).is_ok_and(&pred))
        .map(|(k, _)| k)
        .collect()
}

fn cone_faces(body: &Body<f64>) -> Vec<FaceKey> {
    faces_where(body, |s| matches!(s, geom::Surface::Cone(_)))
}

/// A point at azimuth `phi` about `y` (`x = ρ cos φ`, `z = ρ sin φ`).
fn at(rho: f64, y: f64, phi: f64) -> Point3<f64> {
    let (s, c) = phi.sin_cos();
    Point3::new(rho * c, y, rho * s)
}

fn contain(body: &Body<f64>, f: FaceKey, q: Point3<f64>) -> Option<FaceContainment> {
    topo::curved_face_containment(body, f, q, band()).expect("containment decides")
}

// -------------------------------------------------------------------
// Face containment on a cone face.
// -------------------------------------------------------------------

/// **The frustum's one wall face holds its wall, and nothing else.**
/// Every carrier point strictly inside the wall, at every azimuth, is
/// `In` the face; the same azimuth on the MIRROR nappe above the virtual
/// apex, the carrier past the slant window, and a point a millimetre off
/// the carrier are `Out`. A trim on the wrong nappe, or a carrier test
/// that read only one nappe as the surface, moves a mirror or
/// off-carrier point into the face.
#[test]
fn the_frustum_wall_face_holds_its_wall_under_face_containment() {
    let body = frustum();
    let bands = cone_faces(&body);
    assert_eq!(
        bands.len(),
        1,
        "a full revolve sweeps its cone wall as one face"
    );
    for k in 0..12 {
        let phi = 0.1 + f64::from(k) * core::f64::consts::TAU / 12.0;
        for y in [0.1, 0.5, 0.9] {
            let p = at(1.0 - y / 2.0, y, phi);
            let verdicts: Vec<_> = bands.iter().map(|&f| contain(&body, f, p)).collect();
            let ins = verdicts
                .iter()
                .filter(|v| **v == Some(FaceContainment::In))
                .count();
            let outs = verdicts
                .iter()
                .filter(|v| **v == Some(FaceContainment::Out))
                .count();
            assert_eq!((ins, outs), (1, 0), "phi {phi}, y {y}: {verdicts:?}");
            for q in [
                // The mirror nappe: `ρ = (y − 2)/2` above the apex.
                at(0.5 * (3.0 - y), 5.0 - y, phi),
                // The carrier below the slant window.
                at(1.0 + y / 2.0, -y, phi),
                // Off the carrier.
                at(1.0 - y / 2.0 + 1e-3, y, phi),
            ] {
                for &f in &bands {
                    assert_eq!(
                        contain(&body, f, q),
                        Some(FaceContainment::Out),
                        "{q:?} is in no band"
                    );
                }
            }
        }
    }
}

/// **The quarter cone holds its own quadrant.** Its one cone face is
/// azimuth-trimmed to `x > 0, z < 0`: a carrier point there is `In`, the
/// same slant station in each of the other three quadrants is `Out`,
/// and so is the mirror nappe above the apex. An arm that read the face
/// as wrapped, or read the window a half-period away (the mirror
/// nappe's chart azimuth), answers `In` somewhere it must not.
#[test]
fn the_quarter_cone_face_holds_its_quadrant_and_no_other() {
    let body = quarter_cone();
    let [f] = cone_faces(&body)[..] else {
        panic!("one cone face");
    };
    let quarter = core::f64::consts::FRAC_PI_2;
    for y in [0.2, 0.5, 0.8] {
        let rho = 1.0 - y;
        let inside = -0.25 * core::f64::consts::PI;
        assert_eq!(
            contain(&body, f, at(rho, y, inside)),
            Some(FaceContainment::In)
        );
        for k in 1..4 {
            let phi = inside + f64::from(k) * quarter;
            assert_eq!(
                contain(&body, f, at(rho, y, phi)),
                Some(FaceContainment::Out),
                "y {y}, phi {phi}"
            );
        }
        assert_eq!(
            contain(&body, f, at(rho, 2.0 - y, inside)),
            Some(FaceContainment::Out),
            "the mirror nappe"
        );
    }
}

/// **The apex-closed face of one full cone holds its whole wall.** The
/// face reaches the apex by its one wrap edge, where every azimuth
/// lands; the apex closure pins its full-period window there. A carrier
/// point at every azimuth is `In` the face. The carrier test still runs
/// FIRST: a point off the cone is `Out` whatever the trim can say.
#[test]
fn the_apex_closed_face_holds_its_wall() {
    let body = cone();
    let [f] = cone_faces(&body)[..] else {
        panic!("a full revolve sweeps its cone wall as one face");
    };
    for k in 0..6 {
        let phi = 0.1 + f64::from(k) * core::f64::consts::TAU / 6.0;
        assert_eq!(
            contain(&body, f, at(0.5, 0.5, phi)),
            Some(FaceContainment::In),
            "phi {phi}"
        );
        assert_eq!(
            contain(&body, f, at(0.5 + 1e-3, 0.5, phi)),
            Some(FaceContainment::Out)
        );
    }
}

/// The triangle or the frustum revolved through `theta` about `y`.
fn swept(frustum_profile: bool, theta: f64) -> Body<f64> {
    let lp = if frustum_profile {
        ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(0.5, 1.0),
            Point2::new(0.0, 1.0),
        ])
    } else {
        triangle()
    };
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// **Partial revolves partition their swept window and hold nothing
/// outside it.** For each sweep angle, on the triangle's cone and the
/// frustum's, a carrier point strictly inside the swept azimuth window
/// is `In` at most ONE cone face and `Out` of no fewer than all but one
/// of them — never `In` twice, never `Out` everywhere — and a carrier
/// point `1e-5` rad past either edge of the window (more in a coarse ε
/// row, where the trim's band is wider) is `In` no face.
/// The window is found from the face data rather than assumed: every
/// in-window probe is asked of every cone face the body has.
///
/// A trim read a half-period away, a window read as wrapped, or a
/// group-scoped window breaks one of the three.
#[test]
fn partial_revolves_partition_their_window_and_hold_nothing_outside() {
    for frustum_profile in [false, true] {
        let rho_at = |y: f64| {
            if frustum_profile {
                1.0 - y / 2.0
            } else {
                1.0 - y
            }
        };
        for theta in [1.0, core::f64::consts::PI, 4.5] {
            let body = swept(frustum_profile, theta);
            let cones = cone_faces(&body);
            assert!(!cones.is_empty());
            // The sweep runs from the profile plane (`z = 0`, `x > 0`)
            // through `theta` about `+y` by the right-hand rule, which is
            // azimuth `−theta` in `at`'s convention.
            let edge_a = 0.0;
            let edge_b = -theta;
            for y in [0.2, 0.5, 0.8] {
                let rho = rho_at(y);
                for k in 1..8 {
                    let phi = edge_b * f64::from(k) / 8.0;
                    let v: Vec<_> = cones
                        .iter()
                        .map(|&f| contain(&body, f, at(rho, y, phi)))
                        .collect();
                    let ins = v
                        .iter()
                        .filter(|x| **x == Some(FaceContainment::In))
                        .count();
                    let outs = v
                        .iter()
                        .filter(|x| **x == Some(FaceContainment::Out))
                        .count();
                    assert!(ins <= 1, "theta {theta}, y {y}, phi {phi}: in twice {v:?}");
                    assert!(
                        outs < cones.len(),
                        "theta {theta}, y {y}, phi {phi}: out of all {v:?}"
                    );
                }
                // `1e-5` rad past the edge, widened in a coarse ε row so the
                // probe stays definitely clear of the trim's band.
                let off = 1e-5_f64.max(1e3 * eps());
                for phi in [edge_a + off, edge_b - off] {
                    for &f in &cones {
                        assert_ne!(
                            contain(&body, f, at(rho, y, phi)),
                            Some(FaceContainment::In),
                            "theta {theta}, y {y}: phi {phi} is outside the sweep"
                        );
                    }
                }
            }
        }
    }
}

// -------------------------------------------------------------------
// The C5 gate, asked about the pose.
// -------------------------------------------------------------------

fn wedge_caps(body: &Body<f64>) -> Vec<FaceKey> {
    faces_where(
        body,
        |s| matches!(s, geom::Surface::Plane { frame, .. } if frame.axis().y.abs() < 0.5),
    )
}

/// The [`frustum`]'s profile through a quarter turn: one cone face, whose
/// two wedge caps hold the axis and meet the wall clear of the apex.
fn quarter_frustum() -> Body<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.5, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// `body` finished, tier 3 with it, and its volume against `want`.
fn weighs(what: &str, body: &Body<f64>, want: f64) {
    let body = topo::test_support::finished(what, body.clone(), Tol::witness());
    crate::common::oracles::weighs(what, &body, want);
}

/// The hyperbola's arcs among `body`'s edges: NURBS carriers.
fn spline_edges(body: &Body<f64>) -> usize {
    body.edges()
        .filter(|(_, e)| {
            matches!(
                body.get_curve_geom(e.curve)
                    .and_then(topo::CurveGeom::certified)
                    .map(geom_brep::EdgeCurve::carrier),
                Some(geom::Curve3::Nurbs(_))
            )
        })
        .count()
}

/// **A wedge cap moved into its cone cuts it in a hyperbola's arc.**
/// Each cap of the quarter frustum holds the axis, so its wall edge is a
/// generator; moved in by `d = 0.05` it stands parallel to the axis off
/// it, and the edge is the hyperbola's exact arc. The body at height `y`
/// is half the segment of the disc of radius `r = 1 − y/2` past the
/// chord at `d`.
#[test]
fn a_wedge_cap_moved_into_its_cone_builds_on_the_hyperbola() {
    let d: f64 = 0.05;
    let body = quarter_frustum();
    let caps = wedge_caps(&body);
    assert_eq!(caps.len(), 2);
    let want = crate::common::oracles::simpson(
        &|y| {
            let r = 1.0 - y / 2.0;
            (r * r * (d / r).acos() - d * (r * r - d * d).sqrt()) / 2.0
        },
        0.0,
        1.0,
    );
    for &cap in &caps {
        let mut work = body.clone();
        let signed = body.get_face(cap).unwrap().sense.signed(-d);
        topo::replace_face_offset(
            &mut work,
            cap,
            signed,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "cap {cap:?} moves in: {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        });
        assert_eq!(spline_edges(&work), 1, "cap {cap:?}: one hyperbola");
        weighs(&format!("the wedge thinned at {cap:?}"), &work, want);
    }
}

/// **A cap through the cone's own apex, moved off it, builds on one
/// hyperbola.** The caps' shared line stands `d` off the axis at the moved
/// cap and meets the double cone twice, as far to one side of the corner's
/// old place at the apex as to the other. The corner goes to the crossing on
/// the cone, however the body is turned. The body at the radius `r = 1 − y`
/// is half the segment of the disc past the chord at `d`, which integrates
/// over `r` from `d` to 1 to `(acos d − 2d√(1 − d²) + d³ ln((1 + √(1 − d²))/d))/6`.
#[test]
fn a_cap_through_the_apex_moved_off_it_builds_on_the_hyperbola() {
    let d: f64 = 0.05;
    let half = (1.0 - d * d).sqrt();
    let want = (d.acos() - 2.0 * d * half + d.powi(3) * ((1.0 + half) / d).ln()) / 6.0;
    let stood = quarter_cone();
    // A rigid motion keeps the faces' keys.
    let caps = wedge_caps(&stood);
    assert_eq!(caps.len(), 2);
    for turn in 0..12 {
        let axis = geom_core::Vec3::new(0.6, -0.3, 0.9 - 0.1 * f64::from(turn)).normalize();
        let pose = geom_core::Affine3::rotation_about_axis(
            Point3::new(0.7, 0.2, -0.4),
            axis,
            0.5 * f64::from(turn),
        );
        let body = topo::transform_rigid(
            &stood,
            &geom_core::test_support::rigid(&pose, Tol::witness()),
        )
        .unwrap();
        for (k, &cap) in caps.iter().enumerate() {
            let mut work = body.clone();
            let signed = body.get_face(cap).unwrap().sense.signed(-d);
            topo::replace_face_offset(
                &mut work,
                cap,
                signed,
                Tol::witness(),
                geom_core::WorkAllowance::ONE,
            )
            .unwrap_or_else(|e| {
                panic!(
                    "pose {turn}, cap {k} moves in: {}",
                    e.render(geom_brep::recourse::Reading::Build)
                )
            });
            assert_eq!(
                spline_edges(&work),
                1,
                "pose {turn}, cap {k}: one hyperbola"
            );
            weighs(
                &format!("the wedge thinned at its cap {k}, pose {turn}"),
                &work,
                want,
            );
        }
    }
}

/// **Every chart of the wedge moved in together keeps its two
/// hyperbolas.** The general door at `t = 0.05`: the caps `x = t` and
/// `z = −t`, the discs `y = t` and `y = 1 − t`, and the wall
/// `ρ = 1 − y/2 − t·√5/2`, which each cap cuts in a hyperbola. The volume
/// is the area of the quarter disc's corner past both caps, integrated
/// over the height.
#[test]
fn a_wedges_charts_moved_in_together_build_on_two_hyperbolas() {
    let t: f64 = 0.05;
    let mut body = quarter_frustum();
    let moves: Vec<topo::ChartMove<f64>> = body
        .faces()
        .map(|(k, f)| topo::ChartMove {
            faces: vec![k],
            distance: f.sense.signed(-t),
        })
        .collect();
    topo::offset_surfaces_together(
        &mut body,
        &moves,
        band(),
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| {
        panic!(
            "the wedge's charts move together: {}",
            e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(spline_edges(&body), 2, "a hyperbola on each cap");
    // The corner past `(t, t)` of the quarter disc of radius `r`: its
    // sector between the caps' ends, less the two triangles.
    let want = crate::common::oracles::simpson(
        &|y| {
            let r = 1.0 - y / 2.0 - t * 1.25_f64.sqrt();
            let end = (r * r - t * t).sqrt();
            r * r * (core::f64::consts::FRAC_PI_4 - (t / r).asin()) - t * (end - t)
        },
        t,
        1.0 - t,
    );
    weighs("the inset wedge", &body, want);
}

/// **A pose the arm serves still passes, and the door then derives
/// the corner.** The base disc is axis-normal, and an axis-normal plane
/// off the apex is the circle the plane×cone arm mints; offset, it stays
/// axis-normal. The gate must not refuse it, and the rim is that circle:
/// each corner slides along the cone's generator it stands on, by
/// `|d|/cos α` along it, rather than being transported off it.
#[test]
fn an_offset_axis_normal_cap_passes_the_pose_gate() {
    let body = quarter_cone();
    let [disc] = faces_where(
        &body,
        |s| matches!(s, geom::Surface::Plane { frame, .. } if frame.axis().y.abs() > 0.5),
    )[..] else {
        panic!("one base disc");
    };
    let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(disc).cloned() else {
        unreachable!("the disc is a plane")
    };
    let (origin, normal) = (frame.origin(), frame.axis());
    for d in [0.05, -0.05] {
        let mut work = body.clone();
        topo::replace_face_offset(
            &mut work,
            disc,
            d,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "d {d}: the disc moves along the cone, got {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        // Every corner of the moved disc lies on the moved plane and on
        // the untouched cone.
        let cone = faces_where(&work, |s| matches!(s, geom::Surface::Cone(_)))[0];
        let cone = work.face_surface(cone).cloned().expect("the cone");
        let mut corners = 0;
        for he in work
            .half_edges()
            .map(|(he, _)| he)
            .filter(|he| work.face_of_half_edge(*he) == Some(disc))
            .collect::<Vec<_>>()
        {
            let p = work.half_edge_start_point(he).expect("a corner");
            if (p - origin).dot(normal).abs() < 1e-9 {
                continue;
            }
            assert!(
                ((p - origin).dot(normal) - d).abs() < 1e-12,
                "d {d}: the corner is on the moved plane"
            );
            // The disc's corner on the axis stays there; the others
            // stay on the untouched cone.
            if geom_brep::implicit_residual(&cone, p).abs() < 1e-9 {
                corners += 1;
            }
        }
        assert_eq!(
            corners, 2,
            "d {d}: the disc's two rim corners are on the cone"
        );
    }
}
