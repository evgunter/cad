//! **A body with a spheroid face is read at rest as the sphere's it is**:
//! each body is a sphere's with its surface slot restated as a spheroid of
//! equal radii, point for point the same body, so tier 3, the finish and
//! each reading of it answer what they answer of the sphere's. What no
//! reader takes yet, a ray's crossing with the face, refuses by the face's
//! kind and calls it valid.
//!
//! A spheroid of two radii has other edges than its sphere's, so its bodies
//! are the revolve's
//! (`an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::wrap_tip;
use geom::{SpheroidRadii, Surface, SurfaceKind};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, dome, finished, lantern, revolved_about_y, sphere_zone};
use topo::construction::Construct;
use topo::{Body, FaceKey, PointInSolidError, ValidationError};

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
    body
}

/// What tier 3 finds on `body`, each by its text less the numbers, which
/// a spheroid's own arithmetic rounds apart from its sphere's.
fn findings(body: &Body<f64>) -> Vec<String> {
    let found = topo::validate_geometric(body, tol())
        .err()
        .unwrap_or_default();
    let words = |e: &ValidationError| e.to_string().replace(|c: char| c.is_ascii_digit(), "");
    found.iter().map(words).collect()
}

/// **Tier 3 and the finish answer of a spheroid's body what they answer of
/// its sphere's**: on faces of no loop, of one, of two and of a wedge's
/// four, with a pole on the face, off it and at a vertex. Each sphere's is
/// sound, but the two arcs of one circle, whose vertex both refuse as one
/// that joins.
#[test]
fn tier_3_answers_a_spheroids_body_as_its_spheres() {
    for (name, body) in [
        ("ball", ball_poled_z(1.0, Vec3::zero(), tol())),
        ("band", sphere_zone(0.5, Revolution::Full, tol())),
        (
            "half band",
            sphere_zone(0.5, Revolution::Partial(1.2), tol()),
        ),
        ("dome", dome(1.0, tol())),
        ("lantern", lantern(tol())),
        ("hemisphere", wrap_tip::hemisphere()),
        ("two arcs", two_arc_rim()),
    ] {
        let (stood, _) = restated(&body);
        assert_eq!(findings(&stood), findings(&body), "{name}");
        let sound = name != "two arcs";
        assert_eq!(findings(&body).is_empty(), sound, "{name}: the sphere's");
        let refused = topo::finish(topo::Built::of(stood), tol()).is_err();
        assert_eq!(refused, !sound, "{name}: the finish");
    }
}

/// **An edge that runs aslant on a spheroid has no image on its chart yet**,
/// and tier 3 refuses the lens's rim for that alone, once for each face,
/// where the sphere's is sound.
#[test]
fn an_edge_aslant_on_a_spheroid_is_refused_as_unbuilt() {
    let lens = lens();
    assert!(findings(&lens).is_empty(), "the sphere's");
    let found = findings(&restated(&lens).0);
    assert_eq!(found.len(), 2, "{found:?}");
    for said in found {
        assert!(
            said.contains("cannot yet map a boundary of a face on a spheroid"),
            "{said}"
        );
    }
}

/// **A pole inside a spheroid face is found there**, as it is on the
/// sphere's: the lens's poles are off its faces, and a face with its sense
/// flipped is the rest of its ball, both poles with it.
///
/// Mutant: tier 3's singular points read on a sphere and a cone alone.
#[test]
fn a_pole_inside_a_spheroid_face_is_found() {
    let lens = lens();
    let (first, _) = lens.faces().next().unwrap();
    let flipped = lens.flipped_face_sense_for_tests(first, tol()).unwrap();
    for body in [flipped.clone(), restated(&flipped).0] {
        let found = topo::validate_geometric(&body, tol()).expect_err("a pole is inside");
        let poles = found.iter().filter(|e| {
            matches!(e, ValidationError::ChartSingularityNotAVertex { face, .. } if *face == first)
        });
        assert_eq!(poles.count(), 2, "{found:?}");
    }
}

/// **A wedge beside a spheroid reads as beside its sphere**, at the door
/// that every reader of a wedge shares.
#[test]
fn a_wedge_beside_a_spheroid_reads_as_beside_its_sphere() {
    let body = dome(1.0, tol());
    let (stood, _) = restated(&body);
    let mut crossed = 0;
    for (e, _) in body.edges() {
        let read = |b: &Body<f64>| {
            topo::edge_wedge(b, e, band()).map(|read| match read {
                geom_brep::WedgeVerdict::InBand(why) => panic!("{e:?}: {why:?}"),
                read => std::mem::discriminant(&read),
            })
        };
        assert_eq!(read(&stood), read(&body), "{e:?}");
        crossed += usize::from(read(&stood).is_some());
    }
    assert!(crossed >= 2, "the dome's two rims");
}

/// **A spheroid's face overlaps itself**, by the carrier's door and by the
/// chart's, as its sphere's does.
#[test]
fn a_spheroids_face_overlaps_itself() {
    let sphere = dome(1.0, tol());
    let (body, faces) = restated(&sphere);
    let face = faces[0];
    for body in [&sphere, &body] {
        let whole = topo::boolean::CarrierRegion::face(body, face);
        let meeting = topo::boolean::region_meeting(whole, whole, band()).unwrap();
        assert!(meeting.at_least(topo::boolean::RegionMeets::Area).unwrap());
        let region = topo::chart_region_overlap(body, face, body, face, band());
        assert!(
            matches!(region, Ok(topo::ChartOverlap::PositiveArea)),
            "{region:?}"
        );
    }
}

/// **A spheroid's body measures as its sphere's**: volume and area.
#[test]
fn a_spheroids_body_measures_as_its_spheres() {
    let sphere = dome(1.0, tol());
    let measured = |body: &Body<f64>| {
        let settle = topo::Settle::Resolution(geom_core::quantity::Length::from_meters(
            tol().eps().max(1e-9),
        ));
        let (_, held) = topo::test_support::measure_to(body, settle, tol()).unwrap();
        let (lo, hi) = held.volume.unwrap().pair();
        [0.5 * (lo + hi), held.surface_area]
    };
    let (got, want) = (measured(&restated(&sphere).0), measured(&sphere));
    for (got, want) in got.into_iter().zip(want) {
        assert!((got - want).abs() < 1e-14, "{got} against {want}");
    }
}

/// **A point whose rays cross a spheroid's face is refused by the face's
/// kind**; one with a ray that meets nothing is placed by the volume's sign.
#[test]
fn a_ray_across_a_spheroid_refuses_by_its_kind() {
    let (body, _) = restated(&dome(1.0, tol()));
    let placed = |q| topo::point_in_solid(&body, q, band(), tol());
    let inside = placed(Point3::new(0.0, 0.0, 0.0));
    assert!(
        matches!(
            inside,
            Err(PointInSolidError::KindUnsupported {
                kind: SurfaceKind::Spheroid,
                ..
            })
        ),
        "{inside:?}"
    );
    for q in [Point3::new(0.1, 0.2, 1.2), Point3::new(5.0, 0.1, 0.2)] {
        let out = placed(q);
        assert!(
            matches!(out, Ok(topo::SolidContainment::Out)),
            "{q:?}: {out:?}"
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
