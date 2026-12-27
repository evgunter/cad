//! **A body with a spheroid face refuses for that face's kind**, at tier
//! 3, at the finish and at each reading of it, never by a panic, by a
//! reading of a sphere's or by advice on a geometry that is sound.
//!
//! No door finishes a body with a spheroid, so each body is a sphere's with its surface
//! slot restated as a spheroid of equal radii: point for point the same
//! body, sound as the sphere's is, so a refusal of its geometry is wrong
//! and only one of the kind is right.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::wrap_tip;
use geom::{SpheroidRadii, Surface, SurfaceKind};
use geom_brep::{CertifyError, PcurveCertifyError, WedgeRung};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, dome, finished, lantern, revolved_about_y, sphere_zone};
use topo::construction::Construct;
use topo::{
    Body, FaceKey, JoinReading, PcurveMintError, PointInSolidError, ValidationError, WedgeCheck,
};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// `body` with every sphere restated as the spheroid of its radius both
/// ways, and the faces on one.
fn restated(body: &Body<f64>) -> (Body<f64>, Vec<FaceKey>) {
    stretched(body, 1.0)
}

/// [`restated`], each spheroid's polar radius `stretch` times its
/// sphere's.
fn stretched(body: &Body<f64>, stretch: f64) -> (Body<f64>, Vec<FaceKey>) {
    let mut out = body.clone();
    let mut faces = Vec::new();
    for (face, record) in body.faces() {
        let Ok(&Surface::Sphere { frame, radius }) = body.get_surface(record.surface) else {
            continue;
        };
        let radii = SpheroidRadii::fixture(radius.get(), stretch * radius.get(), tol());
        assert!(topo::test_support::restate_surface(
            &mut out,
            record.surface,
            Surface::Spheroid { frame, radii },
        ));
        faces.push(face);
    }
    assert!(!faces.is_empty(), "the body holds a sphere");
    (out, faces)
}

/// Two unit balls 1.4 apart, met: each face one cap, its rim one cycle,
/// and neither ball's poles on it.
fn lens() -> Body<f64> {
    let ball = |x: f64| {
        let ball = revolved_about_y(
            vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
            Revolution::Full,
            tol(),
        );
        let to = RigidMotion::translation(Vec3::new(x, 0.2, 0.3)).unwrap();
        finished("ball", topo::transform_rigid(&ball, &to).unwrap(), tol())
    };
    let met = topo::intersect(&ball(0.1), &ball(1.5), tol()).unwrap();
    Body::clone(&met.body().unwrap().body)
}

/// The unit hemisphere, its rim in two arcs of one circle: a vertex the
/// two are joined at, where the join reads the faces' class.
fn two_arc_rim() -> Body<f64> {
    let mut body = wrap_tip::hemisphere();
    let rim = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| body.edge_vertices(e).is_some_and(|(a, b)| a == b))
        .expect("the rim is one closed edge");
    let curve = body.get_curve_geom(body.get_edge(rim).unwrap().curve);
    let (t0, t1) = curve.unwrap().certified().unwrap().params();
    body.split_edge(rim, 0.5 * (t0 + t1), tol()).unwrap();
    assert!(
        findings(&body)
            .iter()
            .any(|e| matches!(e, ValidationError::JoinableVertexAtRest { .. })),
        "the sphere's two arcs are one edge"
    );
    body
}

fn findings(body: &Body<f64>) -> Vec<ValidationError> {
    topo::validate_geometric(body, tol()).expect_err("a spheroid face is refused")
}

/// The finding that says `face`'s region is not read.
fn region_unbuilt(face: FaceKey) -> ValidationError {
    ValidationError::FaceRegionUnbuilt {
        face,
        kind: SurfaceKind::Spheroid,
    }
}

/// **A band between two parallels and a dome over a rim and a bore are
/// refused by name**, by `validate_geometric` and by `finish`: the
/// point-in-face door has no arm for the kind, and says so once a face.
///
/// Mutant: `one_region::door_side` holding the kind's refusal
/// unreachable, which panics at both doors.
#[test]
fn a_face_of_two_loops_is_refused_by_name_at_tier_3_and_at_the_finish() {
    for (name, body) in [
        ("band", sphere_zone(0.5, Revolution::Full, tol())),
        ("dome", dome(1.0, tol())),
        ("lantern", lantern(tol())),
    ] {
        topo::validate_geometric(&body, tol()).expect("the sphere's body is sound");
        let (body, faces) = restated(&body);
        let got = findings(&body);
        for &face in &faces {
            let said = got.iter().filter(|e| **e == region_unbuilt(face)).count();
            assert_eq!(said, 1, "{name}: once for {face:?}: {got:?}");
        }
        let refused = topo::finish(topo::Built::of(body), tol());
        assert!(refused.is_err(), "{name}: the finish refuses it");
    }
}

/// **A pole on a spheroid face is not passed in silence**: on a face of
/// one loop nothing but its chart's singular points asks the door for a
/// side, so the finding is theirs. Sound, the lens's poles are off its
/// faces; with a face's sense flipped it holds both of its ball's, which
/// the sphere's body is refused for.
///
/// Mutant: tier 3's singular points read on a sphere and a cone alone,
/// which finds nothing on either lens.
#[test]
fn a_spheroids_poles_are_asked_for_and_reported_unread() {
    let lens = lens();
    let (first, _) = lens.faces().next().unwrap();
    let flipped = lens.flipped_face_sense_for_tests(first, tol()).unwrap();
    assert!(
        findings(&flipped)
            .iter()
            .any(|e| matches!(e, ValidationError::ChartSingularityNotAVertex { face, .. } if *face == first)),
        "the sphere's poles are inside the flipped face"
    );
    for body in [lens, flipped] {
        let (body, faces) = restated(&body);
        let got = findings(&body);
        for face in faces {
            assert!(got.contains(&region_unbuilt(face)), "{face:?}: {got:?}");
        }
    }
}

/// **Every finding on a sound spheroid body names a limit of the kernel**:
/// an edge's certificate, its wedge, its image, its join with the edge it
/// runs on into and the body's volume each refuse on the kind before a
/// margin is read, so none is an undecided reading and none advises on the
/// geometry; and each that is read off one face says that the face is on a
/// spheroid.
///
/// Mutants: the certificate, the wedge fold or the join reading the poison
/// curvature arm; the measures refusing as a spline's.
#[test]
fn every_finding_on_a_sound_spheroid_body_is_of_its_kind() {
    for (name, body) in [
        ("ball", ball_poled_z(1.0, Vec3::zero(), tol())),
        ("dome", dome(1.0, tol())),
        (
            "half band",
            sphere_zone(0.5, Revolution::Partial(1.2), tol()),
        ),
        ("hemisphere", wrap_tip::hemisphere()),
        ("lens", lens()),
        ("two arcs", two_arc_rim()),
    ] {
        let (body, _) = restated(&body);
        let (mut edges, mut images, mut joins) = (0, 0, 0);
        for finding in findings(&body) {
            let of_the_kind = match &finding {
                ValidationError::EdgeCertification { error, .. } => {
                    edges += 1;
                    matches!(
                        error,
                        CertifyError::KindUnbuilt {
                            kind: SurfaceKind::Spheroid
                        }
                    )
                }
                ValidationError::SliverDihedral { check, .. } => {
                    *check == WedgeCheck::Kind(SurfaceKind::Spheroid)
                }
                ValidationError::Pcurve {
                    finding: PcurveMintError::Certify { error, .. },
                } => {
                    images += 1;
                    matches!(
                        error,
                        PcurveCertifyError::UnsupportedChart {
                            chart: SurfaceKind::Spheroid
                        }
                    )
                }
                ValidationError::FaceRegionUnbuilt { kind, .. } => *kind == SurfaceKind::Spheroid,
                ValidationError::JoinUndecidedAtRest { undecided } => {
                    joins += 1;
                    undecided.reading == JoinReading::KindUnbuilt(SurfaceKind::Spheroid)
                }
                _ => false,
            };
            assert!(of_the_kind, "{name}: {finding:?}");
            assert_eq!(
                finding.refusal(),
                Ok(geom_core::ladder::Refusal::Limit),
                "{name}: {finding}"
            );
            let words = finding.to_string();
            assert!(
                words.contains("spheroid")
                    && !words.contains("Recourse")
                    && !words.contains("undecided"),
                "{name}: {words}"
            );
        }
        assert!(edges > 0 && images > 0, "{name}: {edges}, {images}");
        // The rim's split vertex: its other one ends the seam meridian too.
        assert_eq!(joins, usize::from(name == "two arcs"), "{name}");
    }
}

/// **The wedge at a spheroid's edge refuses on the kind**, at the door
/// that every reader of a wedge shares.
#[test]
fn a_wedge_beside_a_spheroid_refuses_on_the_kind() {
    let (body, _) = restated(&dome(1.0, tol()));
    let refused = body
        .edges()
        .filter_map(|(e, _)| topo::edge_wedge(&body, e, band()))
        .filter(|read| {
            matches!(read, geom_brep::WedgeVerdict::InBand(why)
                if why.rung() == WedgeRung::Kind(SurfaceKind::Spheroid))
        })
        .count();
    assert_eq!(refused, 2, "the dome's two rims");
}

/// **A spheroid's body measures, and its other readings name its kind**: a
/// point beside it, and a face against itself.
/// Each says that the face is valid or that there is no way through yet,
/// and none calls it a spline. At equal radii the measures are the
/// sphere's body's.
#[test]
fn a_spheroids_body_is_crossed_and_compared_by_no_door_yet() {
    use topo::test_support as ts;
    let round = dome(1.0, tol());
    let (body, faces) = restated(&round);
    let face = faces[0];
    // Raw door: tier 3 refuses a body with a spheroid face
    // (EdgeCertification), and its measures are the subject.
    let measured = |body: &Body<f64>| {
        // No finer than ε, which the door refuses.
        let to = tol().eps().max(1e-9);
        let settle = topo::Settle::Resolution(geom_core::quantity::Length::from_meters(to));
        let (_, held) = ts::measure_to(body, settle, tol()).expect("the closed forms read it");
        let (lo, hi) = held.volume.expect("an enclosure").pair();
        (0.5 * (lo + hi), held.surface_area)
    };
    let (got, want) = (measured(&body), measured(&round));
    assert!(
        (got.0 - want.0).abs() < 1e-14 && (got.1 - want.1).abs() < 1e-14,
        "{got:?} against {want:?}"
    );
    // Raw door: EdgeCertification, as above.
    ts::measure_unvalidated_structural(&body, tol()).expect("no quadrature is asked for");
    // Raw door: EdgeCertification, as above.
    ts::classify_unvalidated(&body, tol()).expect("its volume has a sign");
    for q in [Point3::new(0.0, 0.0, 0.0), Point3::new(0.1, 0.2, 1.2)] {
        let got = topo::point_in_solid(&body, q, band(), tol());
        assert!(
            matches!(
                got,
                Err(PointInSolidError::KindUnsupported {
                    kind: SurfaceKind::Spheroid,
                    ..
                })
            ),
            "{q:?}: {got:?}"
        );
    }
    // Its rays meet nothing, so the volume's sign answers.
    let far = topo::point_in_solid(&body, Point3::new(5.0, 0.1, 0.2), band(), tol());
    assert!(matches!(far, Ok(topo::SolidContainment::Out)), "{far:?}");
    let whole = topo::boolean::CarrierRegion::face(&body, face);
    let overlap = topo::boolean::region_meeting(whole, whole, band())
        .expect_err("no overlap is read")
        .to_string();
    let region = topo::chart_region_overlap(&body, face, &body, face, band())
        .expect_err("no region is read")
        .to_string();
    for words in [overlap, region] {
        assert!(
            words.contains("spheroid") && words.contains("valid"),
            "{words}"
        );
    }
}

/// **A placed or mirrored spheroid is the image of its points**: a motion
/// carries the chart's place `(u, v)` to itself, and a reflection to
/// `(−u, v)`, the convention every revolved chart keeps.
///
/// Mutant: the reflected axis taken with the other sense, which turns the
/// latitude over.
#[test]
fn a_moved_and_a_mirrored_spheroid_face_hold_their_images() {
    let (body, faces) = stretched(&dome(1.0, tol()), 0.4);
    let motion = RigidMotion::translation(Vec3::new(1.0, 2.0, 3.0)).unwrap();
    let across =
        topo::Reflection::across(Point3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 0.5), tol())
            .unwrap();
    let moved = topo::transform_rigid(&body, &motion).unwrap();
    let mirrored = topo::mirror_body(&body, &across, tol()).unwrap();
    let map = across.to_affine();
    for face in faces {
        let source = body.face_surface(face).unwrap();
        for (u, v) in [(0.3, 0.9), (2.1, -0.4), (5.0, 1.3)] {
            let p = source.eval(u, v);
            let there = moved.face_surface(face).unwrap().eval(u, v);
            assert!(there.distance(p + Vec3::new(1.0, 2.0, 3.0)) < 1e-14);
            let there = mirrored.face_surface(face).unwrap().eval(-u, v);
            assert!(
                there.distance(map.transform_point(p)) < 1e-14,
                "({u}, {v}): {there:?}"
            );
        }
    }
}
