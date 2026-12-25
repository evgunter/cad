//! **A torus's seam region is claimed once**
//! (`geom_brep::props::quad::torus_region_cover`). A ring torus is closed
//! both ways and has no singular point, so a loop on it bounds a face on
//! either side and no face's loops say which it is. A body whose torus
//! faces each take the rest of the torus claims it more than once, and is
//! refused by that count, at tier 3 and at the measurement's door alike.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_brep::props::PropsError;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{finished, revolved_about_y, rigid_places};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{Body, FaceKey, ValidationError};

/// The donut `R = 1.5`, `r = 0.5` about `y`.
fn donut(tol: Tol) -> Body<f64> {
    let tube = vec![(Point2::new(1.5, -0.5), 1.0), (Point2::new(1.5, 0.5), 1.0)];
    revolved_about_y(tube, Revolution::Full, tol)
}

/// The prism over `section`, each vertex with its bulge, on the plane `at`.
fn prism(at: SketchPlane<f64>, section: Vec<(Point2<f64>, f64)>, h: f64, tol: Tol) -> Body<f64> {
    let section = Profile::new(at, vec![bulge_loop(section)])
        .validate(tol)
        .unwrap();
    extrude(&section, Extrusion::straight(h, ExtrudeSide::Along), tol)
        .unwrap()
        .body
        .into_body()
}

/// Everything with `x` between the two.
fn slab(x0: f64, x1: f64, tol: Tol) -> Body<f64> {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, -6.0));
    let section = vec![p(x0, -5.0), p(x1, -5.0), p(x1, 5.0), p(x0, 5.0)];
    prism(at, section, 12.0, tol)
}

fn less(a: Body<f64>, b: Body<f64>, tol: Tol) -> Body<f64> {
    let (a, b) = (finished("a", a, tol), finished("b", b, tol));
    let cut = topo::subtract(&a, &b, tol).expect("the cut");
    cut.body().expect("a body").body.clone().into_body()
}

/// The donut with a round (`bulge` 1) or a square (0) rod through its tube
/// off the ring's plane, tilted by `tilt` about `x`.
fn drilled(round: bool, tilt: f64, tol: Tol) -> Body<f64> {
    let p = |x, y, b| (Point2::new(x, y), b);
    let section = if round {
        vec![p(-0.15, 0.0, 1.0), p(0.15, 0.0, 1.0)]
    } else {
        vec![
            p(-0.13, -0.13, 0.0),
            p(0.13, -0.13, 0.0),
            p(0.13, 0.13, 0.0),
            p(-0.13, 0.13, 0.0),
        ]
    };
    let along_y = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -core::f64::consts::FRAC_PI_2 + tilt,
    );
    let at = Affine3::translation(Vec3::new(1.5, -2.0, 0.1 - 2.0 * tilt.tan())) * along_y;
    let rod = prism(rigid_places(&[at], tol)[0], section, 4.0, tol);
    less(donut(tol), rod, tol)
}

fn torus_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(Surface::Torus { .. })))
        .collect()
}

/// `body` with the material on its other side everywhere but at its torus
/// faces, each of whose bits is turned back.
fn turned(body: &Body<f64>, tol: Tol) -> Body<f64> {
    torus_faces(body)
        .into_iter()
        .fold(body.revert().unwrap(), |b, f| {
            b.flipped_face_sense_for_tests(f, tol).unwrap()
        })
}

fn volume(what: &str, body: &Body<f64>, tol: Tol) -> f64 {
    let body = finished(what, body.clone(), tol);
    topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// `body` passes, and [`turned`] it is refused as claimed `times` times over
/// and measures nothing.
fn claimed_once(what: &str, body: &Body<f64>, times: usize, tol: Tol) {
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{what}");
    let turned = turned(body, tol);
    let found = topo::validate_geometric(&turned, tol).unwrap_err();
    assert!(
        found.iter().any(|e| matches!(
            e,
            ValidationError::SeamRegionOvercovered { times: t, .. } if *t == times
        )),
        "{what}, its torus faces turned: {found:?}"
    );
    // Raw door: the measured body is a seam region covered twice, which tier 3 refuses (SeamRegionOvercovered).
    let door = topo::test_support::measure_unvalidated(
        &turned,
        tol,
        topo::test_support::pinned_resolution(tol),
    );
    assert!(
        matches!(
            door,
            Err(topo::MassPropsError::Face {
                source: PropsError::SeamRegionOvercovered { times: t },
                ..
            }) if t == times
        ),
        "{what}, its torus faces turned, at the door: {door:?}"
    );
}

/// Part of a ring between two plane caps, its tube two torus faces.
#[test]
fn a_part_ring_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    for angle in [core::f64::consts::FRAC_PI_2, 4.0] {
        let tube = vec![(Point2::new(1.5, -0.5), 1.0), (Point2::new(1.5, 0.5), 1.0)];
        let ring = revolved_about_y(tube, Revolution::Partial(angle), tol);
        let faces = torus_faces(&ring).len();
        assert_eq!(faces, 2);
        claimed_once(&format!("{angle} of the ring"), &ring, faces, tol);
    }
}

/// A donut cut by a plane beside its axis, across both ovals and across
/// one: the pieces closed by the donut's own circles.
#[test]
fn a_cut_donut_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    for c in [0.5, 1.2, 1.6] {
        let piece = less(donut(tol), slab(c, 9.0, tol), tol);
        let faces = torus_faces(&piece).len();
        claimed_once(&format!("the donut less x > {c}"), &piece, faces, tol);
    }
}

/// A rod through the tube leaves two torus faces that share the donut's own
/// circles. With both turned, no edge between them disagrees and, for the
/// round rod, no other check says a word.
#[test]
fn a_drilled_donut_whose_torus_faces_are_turned_is_refused() {
    let tol = Tol::witness();
    for (round, tilt) in [(true, 0.0), (true, 0.3), (false, 0.3)] {
        let body = drilled(round, tilt, tol);
        let faces = torus_faces(&body).len();
        assert_eq!(faces, 2, "round {round}, tilt {tilt}");
        let what = format!("a round ({round}) rod tilted {tilt}");
        claimed_once(&what, &body, faces, tol);
    }
}

/// **A torus face alone is good on either side of its loop**: a small piece
/// off a donut, its one torus face turned, is the rest of the donut.
#[test]
fn a_lone_torus_face_turned_is_the_rest_of_the_donut() {
    let tol = Tol::witness();
    let small = less(donut(tol), slab(-9.0, 1.75, tol), tol);
    assert_eq!(torus_faces(&small).len(), 1);
    let other = turned(&small, tol);
    let big = less(donut(tol), slab(1.75, 9.0, tol), tol);
    let (got, want) = (
        volume("the small piece turned", &other, tol),
        volume("the big piece", &big, tol),
    );
    assert!((got - want).abs() < 1e-7, "{got} is {want}");
    // Its bit alone: the material lies outside, which the volume says.
    let bit = small
        .flipped_face_sense_for_tests(torus_faces(&small)[0], tol)
        .unwrap();
    let found = topo::validate_geometric(&bit, tol).unwrap_err();
    assert!(
        matches!(found.as_slice(), [ValidationError::NegativeVolume { .. }]),
        "{found:?}"
    );
}

/// **Two faces that close the torus claim it once under either bit**: the
/// donut turned inside out is the volume's to refuse.
#[test]
fn a_whole_donut_inside_out_is_the_volumes() {
    let tol = Tol::witness();
    let donut = donut(tol);
    assert_eq!(torus_faces(&donut).len(), 2);
    assert_eq!(topo::validate_geometric(&donut, tol), Ok(()));
    let out = donut.revert().unwrap();
    let found = topo::validate_geometric(&out, tol).unwrap_err();
    assert!(
        matches!(found.as_slice(), [ValidationError::NegativeVolume { .. }]),
        "{found:?}"
    );
}
