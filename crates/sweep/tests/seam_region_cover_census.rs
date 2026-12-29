//! The cover census of a sphere seam region
//! (`geom_brep::props::sphere_region_cover`, and by its faces' areas
//! `geom_brep::props::quad::region_cover_by_area`) leaves two flips unread.
//! Each is refused by another check of tier 3, on the very body, and
//! the census adds nothing to it.
//!
//! `mass_properties` runs neither check, and settles both itself: the
//! lamina off the seam region (`PropsError::SeamRegionSensesDisagree`),
//! and the ringed member's flip off that member's own boundary, as its
//! flux arm reads it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::seam_region_common::{
    flipped, seam_region, sphere_faces, split_at_meridian, split_inside, two_lunes, v,
};
use geom::Surface;
use geom_brep::props::PropsError;
use geom_core::Tol;
use sweep::test_support::{ball_poled, brick, finished};
use topo::{Body, ValidationError};

fn census(e: &ValidationError) -> bool {
    matches!(
        e,
        ValidationError::SeamRegionOvercovered { .. }
            | ValidationError::SeamRegionCoverUnresolved { .. }
    )
}

/// Members whose bits disagree are no cover, so the census does not
/// read them: one half of a both-poles region flipped meets the other
/// across their seam with the material on one side of it, a lamina that
/// check 4 refuses there, and alone.
#[test]
fn one_flipped_sibling_is_check_4s_lamina_and_not_the_census() {
    let tol = Tol::witness();
    let ball = finished(
        "ball",
        ball_poled(1.0, v([0.0; 3]), v([0.0, 1.0, 0.0]), tol),
        tol,
    );
    let block = finished(
        "block",
        brick::<f64>((-3.0, 0.0), (-2.0, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    let mut body = Body::clone(
        &topo::boolean::union(&ball, &block, tol)
            .unwrap()
            .body()
            .unwrap()
            .body,
    );
    let lune = sphere_faces(&body);
    split_at_meridian(&mut body, lune[0], v([1.0, 0.0, 0.0]), tol);
    let faces = sphere_faces(&body);
    assert_eq!(faces.len(), 2, "the lune is split in two");
    for f in faces {
        let errs = topo::validate_geometric(&flipped(&body, &[f]), tol).unwrap_err();
        assert!(
            matches!(errs.as_slice(), [ValidationError::LaminaWedge { .. }]),
            "{f:?} flipped alone is check 4's lamina, and only that: {errs:?}"
        );
        // Raw door: the measured body is a lamina (a flipped band), which tier 3 refuses (LaminaWedge).
        let door = topo::test_support::measure_unvalidated(
            &flipped(&body, &[f]),
            tol,
            topo::test_support::pinned_resolution(tol),
        );
        assert!(
            matches!(
                door,
                Err(topo::MassPropsError::Face {
                    source: PropsError::SeamRegionSensesDisagree,
                    ..
                })
            ),
            "{f:?} flipped alone: the door refuses the lamina off the region: {door:?}"
        );
    }
}

/// A ringed member whose bit flips claims a negative "area", and signed
/// Gauss–Bonnet area is additive, so the census reads its region once.
/// The member's own boundary encodes its side by the sign of its area,
/// and check 6 names it from that read: a bar through a ball leaves the
/// ball's lune holding both rings, and its seam sibling.
#[test]
fn a_flipped_ringed_member_is_named_by_its_own_read_and_not_the_census() {
    let tol = Tol::witness();
    let mut ball = ball_poled(1.0, v([0.0; 3]), v([0.0, 1.0, 0.0]), tol);
    two_lunes(&mut ball, tol);
    let ball = finished("ball", ball, tol);
    let bar = finished(
        "bar",
        brick::<f64>((-2.0, 2.0), (-0.2, 0.25), (0.1, 0.4), tol),
        tol,
    );
    let body = Body::clone(
        &topo::boolean::subtract(&ball, &bar, tol)
            .unwrap()
            .body()
            .unwrap()
            .body,
    );
    let faces = sphere_faces(&body);
    let ringed: Vec<_> = faces
        .iter()
        .copied()
        .filter(|&f| {
            !body
                .faces()
                .find(|(k, _)| *k == f)
                .unwrap()
                .1
                .rings
                .is_empty()
        })
        .collect();
    assert_eq!(faces.len(), 2, "the ball is two faces: {faces:?}");
    assert_eq!(ringed.len(), 1, "one of them holds the rings");
    let (members, bounded) = seam_region(&body, faces[0]);
    assert!(
        members.len() == 2 && bounded,
        "one region of both, with a boundary"
    );
    let errs = topo::validate_geometric(&flipped(&body, &faces), tol).unwrap_err();
    assert!(
        errs.iter().any(|e| matches!(
            e,
            ValidationError::CurvedSenseInverted { face } if *face == ringed[0]
        )),
        "the ringed member is named by its own read: {errs:?}"
    );
    assert!(
        !errs.iter().any(census),
        "the census reads the region once: {errs:?}"
    );
    // Raw door: the measured body is a body with a curved face flipped, which tier 3 refuses (CurvedSenseInverted).
    let door = topo::test_support::measure_unvalidated(
        &flipped(&body, &faces),
        tol,
        topo::test_support::pinned_resolution(tol),
    );
    assert!(
        matches!(
            door,
            Err(topo::MassPropsError::Face {
                face,
                source: PropsError::SenseInverted | PropsError::SenseContradicted,
            }) if faces.contains(&face)
        ),
        "the door refuses the flip by a member's own side: {door:?}"
    );
}

/// `body` less a rod of radius 0.2 along `x` at height 0.3, over the `x` of
/// `span`. Its mouths in the unit ball are no circles, and stand at the
/// azimuths of `+x` and `−x`.
fn drilled(body: Body<f64>, span: (f64, f64), tol: Tol) -> Body<f64> {
    use geom_core::{Affine3, Point2, Point3};
    use profile::{Profile, SketchPlane, test_support::bulge_loop};
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let y = v([0.0, 1.0, 0.0]);
    let turn = Affine3::rotation_about_axis(Point3::origin(), y, core::f64::consts::FRAC_PI_2);
    let at = turn * Affine3::translation(v([0.0, 0.3, span.0]));
    let plane = SketchPlane::from_frame(geom_core::test_support::rigid(&at, tol));
    let rim = [-0.2, 0.2].map(|x| (Point2::new(x, 0.0), 1.0)).to_vec();
    let rim = Profile::new(plane, vec![bulge_loop(rim)])
        .validate(tol)
        .unwrap();
    let along = Extrusion::straight(span.1 - span.0, ExtrudeSide::Along);
    let rod = extrude(&rim, along, tol).unwrap();
    less(body, rod.body.into_body(), tol)
}

fn less(a: Body<f64>, b: Body<f64>, tol: Tol) -> Body<f64> {
    let (a, b) = (finished("a", a, tol), finished("b", b, tol));
    let cut = topo::boolean::subtract(&a, &b, tol).unwrap();
    Body::clone(&cut.body().unwrap().body)
}

/// The unit ball about `y` in two lunes that meet at the azimuths of `±x`,
/// and one more for each azimuth of `cuts`.
fn in_lunes(cuts: &[f64], tol: Tol) -> Body<f64> {
    let mut ball = ball_poled(1.0, v([0.0; 3]), v([0.0, 1.0, 0.0]), tol);
    two_lunes(&mut ball, tol);
    for &at in cuts {
        let along = v([at.cos(), 0.0, at.sin()]);
        assert!(split_inside(&mut ball, along, tol), "a lune is cut at {at}");
    }
    ball
}

/// What the door that validates nothing before it measures refuses.
fn at_the_door(body: &Body<f64>, tol: Tol) -> PropsError {
    refused_at_the_door(body, tol).1
}

/// [`at_the_door`], with the face that is refused.
fn refused_at_the_door(body: &Body<f64>, tol: Tol) -> (topo::FaceKey, PropsError) {
    let to = topo::test_support::pinned_resolution(tol);
    // Raw door: the bodies are ones that tier 3 refuses by their sphere
    // region's census (SeamRegionOvercovered), as a lamina (LaminaWedge) or
    // by a spheroid's kind (EdgeCertification).
    match topo::test_support::measure_unvalidated(body, tol, to) {
        Err(topo::MassPropsError::Face { face, source }) => (face, source),
        other => panic!("{other:?}"),
    }
}

/// `body` passes, and with its `lunes` turned it is refused as claimed
/// `times` times over: by the loops with the bits left as they were, and by
/// the bits alone.
fn claimed_once(body: &Body<f64>, (lunes, times): (usize, usize), tol: Tol) {
    assert_eq!(topo::validate_geometric(body, tol), Ok(()));
    let faces = sphere_faces(body);
    assert_eq!(faces.len(), lunes);
    let inward = flipped(body, &faces);
    let turned = flipped(&body.revert().unwrap(), &faces);
    let face = faces[0];
    assert_eq!(
        topo::validate_geometric(&turned, tol),
        Err(vec![ValidationError::SeamRegionOvercovered { face, times }])
    );
    for turned in [turned, inward] {
        assert_eq!(
            at_the_door(&turned, tol),
            PropsError::SeamRegionOvercovered { times }
        );
    }
}

/// **A ball drilled off its centre is counted, though its lunes' edges are no
/// circles.** Each lune's loop passes both poles, so no face reads its own
/// bit, and with both turned the body measures two balls less its volume, more
/// than the whole ball. One turned alone is a lamina, which the measurement
/// refuses by the region too.
#[test]
fn a_ball_drilled_across_its_seams_with_its_sphere_faces_turned_is_refused() {
    let tol = Tol::witness();
    let body = drilled(in_lunes(&[], tol), (-2.0, 2.0), tol);
    claimed_once(&body, (2, 2), tol);
    for face in sphere_faces(&body) {
        assert_eq!(
            at_the_door(&flipped(&body, &[face]), tol),
            PropsError::SeamRegionSensesDisagree
        );
    }
}

/// **A region whose count refuses is refused by it, whatever its faces
/// read.** Five lunes on a spheroid of equal radii, drilled from one side:
/// the count enters the faces that the rod cuts, and a spheroid's face is not
/// entered. The door names the first face it refuses, and the first here is
/// clear of the rod: its closed form reads it, so the count alone refuses it.
#[test]
fn a_region_whose_count_refuses_is_refused_whatever_its_faces_read() {
    let tol = Tol::witness();
    let mut body = drilled(in_lunes(&[1.0, 2.0, 4.0], tol), (0.0, 2.0), tol);
    let first = sphere_faces(&body)[0];
    let key = body.get_face(first).unwrap().surface;
    let Ok(&Surface::Sphere { frame, radius }) = body.get_surface(key) else {
        panic!("the lunes' sphere");
    };
    let radii = geom::SpheroidRadii::fixture(radius.get(), radius.get(), tol);
    let surface = Surface::Spheroid { frame, radii };
    assert!(topo::test_support::restate_surface(&mut body, key, surface));
    let walk = body
        .cycle_loop(body.get_face(first).unwrap().outer)
        .unwrap();
    let (edges, _) = topo::props::loop_edges(walk).unwrap();
    assert!(
        edges
            .iter()
            .all(|e| matches!(e.carrier, geom::Curve3::Circle { .. })),
        "the first face is clear of the rod"
    );
    assert_eq!(
        refused_at_the_door(&body, tol),
        (
            first,
            PropsError::KindUnbuilt {
                kind: geom::SurfaceKind::Spheroid
            }
        )
    );
}

/// Four lunes of unequal width, one of them clear of the rod: its closed form
/// gives its claim, and the lane gives the others'.
#[test]
fn a_drilled_ball_of_four_lunes_with_its_sphere_faces_turned_is_refused() {
    let tol = Tol::witness();
    let ball = in_lunes(&[1.0, 2.0], tol);
    claimed_once(&drilled(ball, (-2.0, 2.0), tol), (4, 4), tol);
}

/// Two lunes, one of them wider than half the ball, whose foot is cut off: its
/// loop turns once about the axis past the one pole it passes, and the lane's
/// form misses half a sphere for that turn. The lune covers under half the
/// sphere, and the two over half together, so that claimed with the half too
/// many they would overlap.
#[test]
fn a_lune_wider_than_half_the_ball_claims_what_it_covers() {
    use topo::construction::Construct;
    let tol = Tol::witness();
    let mut ball = ball_poled(1.0, v([0.0; 3]), v([0.0, 1.0, 0.0]), tol);
    let whole = sphere_faces(&ball)[0];
    let record = ball.get_face(whole).unwrap().clone();
    let walk = ball.cycle_loop(record.outer).expect("a cycle loop");
    let (_, run) = topo::props::loop_edges(walk).unwrap();
    let wrap = ball.get_half_edge(run[0]).unwrap().edge;
    split_at_meridian(
        &mut ball,
        whole,
        v([2.5_f64.cos(), 0.0, 2.5_f64.sin()]),
        tol,
    );
    // Between two lunes the revolve's meridian is no longer a wrap edge.
    let between = geom_brep::EdgeDescriptionSpec::chart(record.surface);
    ball.restate_stored_edge(wrap, between, tol).unwrap();
    let foot = brick((-2.0, 2.0), (-2.0, -0.5), (-2.0, 2.0), tol);
    let body = drilled(less(ball, foot, tol), (0.0, 2.0), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
    let faces = sphere_faces(&body);
    assert_eq!(faces.len(), 2);
    assert_eq!(
        at_the_door(&flipped(&body, &faces), tol),
        PropsError::SeamRegionOvercovered { times: 2 }
    );
}

/// The ball of [`in_lunes`] less a curved slot of `width` and 0.6 long,
/// sunk along the azimuth `at` from the axis outwards.
fn slotted(at: f64, width: f64, tol: Tol) -> Result<Body<f64>, Vec<ValidationError>> {
    use geom_core::{Point2, Point3};
    use sweep::test_support::{prism_on, sketch_from_axes};
    let (out, up) = (v([at.cos(), 0.0, at.sin()]), v([0.0, 1.0, 0.0]));
    let plane = sketch_from_axes(Point3::origin() + up * 0.1, up.cross(out), up, tol);
    // Two arcs `width` apart, and the two short ends between them.
    let bend = 1.0 / 3.0;
    let slot = vec![
        (Point2::new(-0.3, 0.0), -bend),
        (Point2::new(0.3, 0.0), 0.0),
        (Point2::new(0.3, width), bend),
        (Point2::new(-0.3, width), 0.0),
    ];
    let ball = finished("ball", in_lunes(&[], tol), tol);
    let slot = finished("slot", prism_on(plane, slot, 2.0, tol), tol);
    match topo::boolean::subtract(&ball, &slot, tol) {
        Ok(cut) => Ok(Body::clone(&cut.body().unwrap().body)),
        Err(topo::boolean::BooleanError::ResultInvalid { findings }) => {
            Err(findings.into_findings())
        }
        Err(other) => panic!("{other:?}"),
    }
}

/// **A slot whose width is in the band leaves the ball's side unread**, and is
/// refused for it wherever it lies: inside one lune by that face's own ring,
/// across the seam of two, where no face has a ring, by the count. The faces'
/// areas then make one whole ball either way round, within the band, so
/// nothing tells the turned ones from the right ones. The slot's two long sides
/// may be undecided too: over so many bands of length the search for a place
/// where they meet runs out. That is all that can refuse one of 30 ε, whose
/// ball is read. How narrow a slot the search can read depends on its length
/// and not on ε: one 30 nm wide finishes, and turned it is claimed twice.
#[test]
fn a_slot_in_the_band_is_refused_across_a_seam_as_it_is_inside_a_face() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let sides_alone = |rest: &[ValidationError]| {
        rest.iter()
            .all(|e| matches!(e, ValidationError::LoopSelfMeetingUndecided { .. }))
    };
    let across = slotted(0.0, 14.0 * eps, tol).expect_err("the slot across the seam");
    assert!(
        matches!(
            across.as_slice(),
            [ValidationError::SeamRegionCoverUnresolved { .. }, rest @ ..] if sides_alone(rest)
        ),
        "{across:?}"
    );
    assert!(slotted(1.2, 14.0 * eps, tol).is_err(), "inside one lune");
    match slotted(0.0, 30.0 * eps, tol) {
        Ok(body) => claimed_once(&body, (2, 2), tol),
        Err(findings) => assert!(sides_alone(&findings), "{findings:?}"),
    }
    let body = slotted(0.0, (30.0 * eps).max(3e-8), tol).expect("a slot past the band");
    claimed_once(&body, (2, 2), tol);
}
