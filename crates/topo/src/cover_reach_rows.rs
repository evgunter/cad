//! **The face reaches read the face's cover**: rows a reading of the
//! boundary alone fails ([`super::face_reach_from`],
//! [`super::face_range_along`], [`super::face_axial_range`],
//! [`super::cone_face_reach`]), and a ruled face with no bounding loop.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

/// The farthest the boundary alone stands from `at`: each boundary
/// edge's cover's far distance, what a boundary-only reach reads.
fn boundary_far(body: &crate::Body<f64>, face: crate::entity::FaceKey, at: Point3<f64>) -> f64 {
    let cover = super::boundary_cover(body, body.proven_face(face)).unwrap();
    cover.distance_range(&geom::cover::Site::Point(at)).1
}

/// **A sphere cap past a hemisphere reaches its rim point's antipode**
/// (GERM's worked case). The unit sphere's cap below latitude 30°,
/// read from a rim point: its rim levers `2ρ ≈ 1.73`, and the cap holds
/// the rim point's antipode, 2 away. The face's cover reads 2.
#[test]
fn a_sphere_cap_past_a_hemisphere_reaches_its_rims_antipode() {
    let z = 0.5_f64;
    let (body, face) = crate::test_support_fixtures::sphere_cap(z, Tol::witness());
    let rim = Point3::new((1.0 - z.powi(2)).sqrt(), 0.0, z);
    let far = super::face_reach_from(&body, face, rim, band())
        .unwrap()
        .length();
    let edge = boundary_far(&body, face, rim);
    assert!(
        edge < 1.8,
        "the fixture: the rim alone reaches {edge} from its point"
    );
    assert!(
        far >= 2.0 - 1e-12,
        "the cap reaches {far} from its rim point, short of the antipode's 2"
    );
}

/// **The ball holding a face is read about the point asked, out to the
/// face's far side**: the cap of [`a_sphere_cap_past_a_hemisphere_reaches_its_rims_antipode`]
/// read from its rim point holds the antipode, 2 away, on its surface to
/// rounding, and leaves a point 2.5 out beyond the antipode outside. Red
/// against the ball the cover names about its own centre (centred off
/// the rim point), and against a radius read from the boundary alone
/// (about 1.73, which leaves the antipode out).
#[test]
fn the_ball_holding_a_face_is_read_about_the_point_asked() {
    let z = 0.5_f64;
    let (body, face) = crate::test_support_fixtures::sphere_cap(z, Tol::witness());
    let rim = Point3::new((1.0 - z.powi(2)).sqrt(), 0.0, z);
    let ball = super::face_ball_about(&body, face, rim, band()).unwrap();
    assert!(
        ball.center().equals_exactly(rim),
        "the ball is read about the point asked"
    );
    let antipode = Point3::origin() - (rim - Point3::origin());
    assert!(
        ball.stand_off(antipode) <= 1e-12,
        "the antipode stands {} off the ball",
        ball.stand_off(antipode)
    );
    let beyond = rim + (antipode - rim) * 1.25;
    assert!(
        ball.stand_off(beyond) > 0.4,
        "a point 2.5 from the rim stands {} off the ball",
        ball.stand_off(beyond)
    );
}

/// **A sphere cap's axial range runs from its rim to its pole**: the cap
/// below `z` holds the south pole, `z + 1` down the axis from its rim,
/// where its boundary reaches nothing, and ends at its rim the other way,
/// for a cap short of a hemisphere and one past it.
#[test]
fn a_sphere_caps_axial_range_runs_from_its_rim_to_its_pole() {
    for z in [-0.5_f64, 0.5] {
        let (body, face) = crate::test_support_fixtures::sphere_cap(z, Tol::witness());
        let rim = Point3::new((1.0 - z.powi(2)).sqrt(), 0.0, z);
        let (below, above) =
            super::face_axial_range(&body, face, rim, Vec3::unit_z(), band()).unwrap();
        let slack = 1e-12 + 8.0 * Tol::witness().eps();
        assert!(
            (below - (z + 1.0)).abs() <= 1e-12 && (0.0..=slack).contains(&above),
            "the cap below z = {z} reaches {below} below its rim and {above} above it"
        );
    }
}

/// **A cone cap holding its apex reaches it along the axis**: the cap
/// of half-angle 1/2 below its rim at `z = 1` holds the apex, which no
/// boundary point reaches. Its window from the apex runs from 0 to 1,
/// and the plane×cone reach from a rim point reaches the apex below it.
#[test]
fn a_cone_cap_holding_its_apex_reaches_it_along_the_axis() {
    let (body, face) = crate::test_support_fixtures::cone_cap(0.5, 1.0, Tol::witness());
    let cone = body.proven_face(face).surface().unwrap().clone();
    let (lo, hi) =
        super::face_range_along(&body, face, Point3::origin(), Vec3::unit_z(), band()).unwrap();
    assert!(
        lo <= 1e-12 && (hi - 1.0).abs() <= 1e-9,
        "the cap's window from its apex is [{lo}, {hi}], not [0, 1]"
    );
    let rim = Point3::new(0.5_f64.tan(), 0.0, 1.0);
    let geom_brep::Reach::Face { below, .. } =
        super::cone_face_reach(&body, face, rim, (&cone, None), band()).unwrap()
    else {
        panic!("a cone face's reach is a face's")
    };
    assert!(
        below >= 1.0 - 1e-9,
        "the reach from the rim runs {below} down the axis, short of the apex"
    );
}

/// **A ruled face whose outer loop is a lone vertex has no cover**: the
/// face is the whole carrier, unbounded, and its lone vertex bounds
/// nothing. A reading that hulled the vertex would answer one point.
#[test]
fn a_ruled_face_on_a_lone_vertex_has_no_cover() {
    for surface in [
        geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        },
        geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        },
        geom::Surface::EllipticCylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            section: geom::SectionAxes::fixture(1.0, 0.5, geom_core::Tol::witness()),
        },
        geom::Surface::Cone {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(0.5),
        },
    ] {
        let mut body = crate::Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        body.set_face_surface(
            seed.face,
            crate::construction::FaceSurface::New {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let got = super::face_cover(&body, seed.face, band());
        assert!(
            matches!(&got, Err(why) if why
                .carrier()
                .expect("a described face's carrier")
                .unknowns()
                .iter()
                .all(|&(_, what)| what == geom::cover::Unknown::Unbounded)),
            "{:?}: a lone-vertex face's cover, got {got:?}",
            surface.kind()
        );
    }
}

/// The minted cover's nearest distance from `p`.
fn minted_near(
    surface: &geom::Surface<f64>,
    boundary: &[(geom::Curve3<f64>, f64, f64)],
    points: &[Point3<f64>],
    p: Point3<f64>,
) -> f64 {
    let cover = super::minted_face_cover(surface, boundary, points, band()).unwrap();
    cover.distance_range(&geom::cover::Site::Point(p)).0
}

/// **A minted elliptic wall's cover holds the wall between its rims**: a
/// quarter wall's middle, far up its ruling from both rims, is in the hull
/// of its boundary alone.
#[test]
fn a_minted_elliptic_walls_cover_holds_its_rulings() {
    use core::f64::consts::FRAC_PI_2;
    use geom_core::UnitVec3;
    let tol = geom_core::Tol::witness();
    let wall = geom::Surface::EllipticCylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        section: geom::SectionAxes::fixture(3.0, 1.0, tol),
    };
    let rim = |z: f64| {
        geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(3.0),
            geom_core::Size::fixture(1.0),
        ))
    };
    let ruling = |u: f64| geom::Curve3::line(wall.eval(u, 0.0), UnitVec3::exact_z());
    let boundary = [
        (rim(0.0), 0.0, FRAC_PI_2),
        (ruling(FRAC_PI_2), 0.0, 4.0),
        (rim(4.0), 0.0, FRAC_PI_2),
        (ruling(0.0), 0.0, 4.0),
    ];
    let points = [wall.eval(0.0, 0.0), wall.eval(FRAC_PI_2, 4.0)];
    for v in [0.5, 2.0, 3.5] {
        let near = minted_near(&wall, &boundary, &points, wall.eval(0.8, v));
        assert!(near <= 1e-12, "the wall at {v} stands {near} off its cover");
    }
}

/// **A minted plane face's cover holds the face**: a unit square's
/// centre, in none of its four edges' covers, is in their convex hull.
/// A cover of the first edge alone, or the union of the four, misses it.
#[test]
fn a_minted_plane_faces_cover_holds_its_interior() {
    use geom_core::UnitVec3;
    let corners = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
    ];
    let boundary: Vec<_> = (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            (geom::Curve3::line(a, UnitVec3::checked(b - a)), 0.0, 1.0)
        })
        .collect();
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let near = minted_near(&plane, &boundary, &corners, Point3::new(0.5, 0.5, 0.0));
    assert!(
        near <= 1e-12,
        "the square's centre stands {near} off its cover"
    );
    // A half disc, its chord first: its arc bulges past its two points,
    // so a point inside it is held only by the hull of both arcs.
    let (a, b) = (Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let half_disc = [
        (geom::Curve3::line(a, UnitVec3::exact_x()), 0.0, 2.0),
        (
            geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            ),
            0.0,
            core::f64::consts::PI,
        ),
    ];
    let near = minted_near(&plane, &half_disc, &[a, b], Point3::new(0.0, 0.5, 0.0));
    assert!(
        near <= 1e-12,
        "the half disc's inside stands {near} off its cover"
    );
}

/// **A minted cone face's cover holds the apex**: a face on a cone
/// lies on rulings that can end at the apex, which its rim's hull does
/// not hold.
#[test]
fn a_minted_cone_faces_cover_holds_its_apex() {
    let (half, h) = (0.5_f64, 1.0_f64);
    let r = h * half.tan();
    let rim = (
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, h),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        ),
        0.0,
        core::f64::consts::TAU,
    );
    let cone = geom::Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(half),
    };
    let near = minted_near(&cone, &[rim], &[Point3::new(r, 0.0, h)], Point3::origin());
    assert!(
        near <= 1e-12,
        "the apex stands {near} off the cone face's cover"
    );
}
