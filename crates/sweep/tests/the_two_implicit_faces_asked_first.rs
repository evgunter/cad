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
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, revolved_about_y, tube_frame};
use sweep::{Revolution, TubeWindow, tube_along_arc};
use topo::Body;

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
    let verdicts: Vec<_> = topo::test_support::no_event_section_report(&a, &b, tol())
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
