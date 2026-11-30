//! Rows for the split's whole-face parallelism door
//! ([`super::parallel_face`]).

use geom_brep::NormalAlignment;
use geom_core::{Band, Point3, Tol, Vec3};

use super::parallel_face::{COPLANAR, FaceAlignment, FaceReach, face_alignment};
use super::rules::{WallReading, apply_rule_a};
use super::{PlaneSide, SplitPlane, SplitReduceError, neighborhood};
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::sector_shape::SlitTips;
use crate::star::{Star, StarFace};

/// How far the slab's side is bent in at its middle vertex.
const BEND: f64 = 0.01;

/// A slab whose top face (`z = 1`, outward `+z`) is 2 wide and 100 deep,
/// with a vertex in the middle of its side `y = 0`, the two edges of that
/// side each 1 long. The side is bent in by [`BEND`] there, so that the
/// two walls under it are two faces and the slab a finished body: the
/// top face's corner at the vertex is wider than a half-turn, and cut at
/// a divider. The body, that vertex and the face.
fn deep_slab(tol: Tol) -> (Body<f64>, VertexKey, FaceKey) {
    let profile = [
        (0.0, 0.0),
        (1.0, BEND),
        (2.0, 0.0),
        (2.0, 100.0),
        (0.0, 100.0),
    ];
    let fx = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol);
    (fx.body, fx.top[1], fx.top_face)
}

/// The plane through the slab's middle vertex along its side, tilted off
/// the top face by `theta` per unit of depth: `z = 1 + theta·(y − BEND)`.
fn hinged_plane(theta: f64, tol: Tol) -> SplitPlane<f64> {
    crate::test_support_fixtures::split_plane(
        Point3::new(1.0, BEND, 1.0),
        Vec3::new(0.0, -theta, 1.0),
        tol,
    )
}

/// **A face a hundred deep is not in a plane that its mid-side corner
/// reads flat.** The slab's top face against a plane along its side
/// through the middle vertex, tilted `0.5ε` per unit, either way:
///
/// - at the corner's arm (the side's two edges, each 1 long) the tilt
///   reads `0.5ε`, a Zero: nothing parts from the plane near the vertex;
/// - over the face it stands `50ε` off the plane at depth 100, and the
///   door reads it oblique, at its reach from below as from above;
/// - the split's reading of the vertex does not take the face as a wall
///   in the plane: every bound of its corner is On and none is
///   reclassified, which the split refuses.
///
/// Red where the door levers the verdict at the corner's arm: the face
/// then reads parallel, and the vertex classifies with the face's bounds
/// sent to its material's side.
#[test]
fn a_face_a_hundred_deep_is_not_in_a_plane_its_mid_side_corner_reads_flat() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, vertex, top) = deep_slab(tol);
    let operand = crate::test_support::finished("the slab", body.clone(), tol);
    let tips = SlitTips::of(&body);
    for k in [0.5, -0.5] {
        let label = format!("tilt {k}·ε per unit");
        let plane = hinged_plane(k * band.zero(), tol);
        let star = Star::walk(&body, vertex, &tips, band).unwrap();
        let sector = star
            .sectors
            .iter()
            .find(|s| s.face == top)
            .expect("the vertex's star holds the top face");
        let StarFace::Tangent(n_top) = sector.at else {
            panic!("a plane face has a tangent plane")
        };
        assert!(
            star.bounds.iter().any(|b| !b.real),
            "{label}: the wide corner is cut at a divider"
        );
        let near =
            geom_brep::normal_alignment(COPLANAR, plane.normal.get(), n_top, sector.arm, band);
        assert!(
            matches!(near, Ok(NormalAlignment::Parallel(_))),
            "{label}: at the corner's arm the tilt is a Zero: {near:?}"
        );
        let (sides, _) = crate::vertex_sides(&operand, &plane, tol).unwrap();
        let hood = neighborhood::classify(&body, &plane, &sides, vertex, &tips, band);
        assert!(
            matches!(
                hood,
                Err(SplitReduceError::ConsecutiveOnSectors { vertex: v }) if v == vertex
            ),
            "{label}: the split does not take the face as a wall in the plane: {:?}",
            hood.map(|h| h.classes)
        );
        let reach = FaceReach::from_vertex(&body, vertex, top, band).unwrap();
        let over = face_alignment(&reach, plane.normal, n_top, band);
        assert!(
            matches!(over, Ok(FaceAlignment::Oblique(_))),
            "{label}: over the face it stands 50ε off the plane: {over:?}"
        );
    }
}

/// A stepped sector of the cone of half-angle π/4 about `+z` from the
/// origin, through the Euler doors: its apex, the ruling on azimuth 0 out
/// to slant 1, the rim arc there to azimuth π/6, the ruling on from slant
/// 1 to slant 100, the rim arc there to azimuth π/3, and the ruling back
/// to the apex. The two rulings at the apex are 1 and 100 long, so the
/// corner's arm there is 1 and the face reaches 100. The body and its
/// apex vertex.
fn stepped_cone_sector(tol: Tol) -> (Body<f64>, VertexKey) {
    use crate::construction::{FaceSurface, MefSite, MevSite};
    use core::f64::consts::{FRAC_PI_3, FRAC_PI_4, FRAC_PI_6};
    use geom_brep::EdgeCurveSpec;
    let (sin, cos) = FRAC_PI_4.sin_cos();
    let on =
        |slant: f64, u: f64| Point3::new(slant * sin * u.cos(), slant * sin * u.sin(), slant * cos);
    let rim = |slant: f64| {
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, slant * cos),
            Vec3::unit_z(),
            slant * sin,
            Vec3::unit_x(),
        )
    };
    let apex = Point3::origin();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(apex, true).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: geom::Surface::Cone {
                frame: geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
                half_angle: FRAC_PI_4,
            },
            sense: true,
        },
    )
    .unwrap();
    let (a, a1, b1, b) = (
        on(1.0, 0.0),
        on(1.0, FRAC_PI_6),
        on(100.0, FRAC_PI_6),
        on(100.0, FRAC_PI_3),
    );
    let short = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            a,
            EdgeCurveSpec::line_between(apex, a),
            tol,
        )
        .unwrap();
    let mut last = short.he_minus;
    for (to, curve) in [
        (
            a1,
            EdgeCurveSpec::arc_of_circle(rim(1.0), 0.0, FRAC_PI_6).unwrap(),
        ),
        (b1, EdgeCurveSpec::line_between(a1, b1)),
        (
            b,
            EdgeCurveSpec::arc_of_circle(rim(100.0), FRAC_PI_6, FRAC_PI_3).unwrap(),
        ),
    ] {
        let site = MevSite::Fan {
            he1: last,
            he2: last,
        };
        last = body.mev(site, to, curve, tol).unwrap().he_minus;
    }
    body.mef(
        MefSite::Chords {
            he1: last,
            he2: short.he_plus,
        },
        EdgeCurveSpec::line_between(b, apex),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    (body, seed.vertex)
}

/// **A graze at a cone's apex is read over the face, not at the ruling
/// it is read along.** The stepped sector's short ruling (1 long, on a
/// face reaching 100 from the apex) against a plane through the apex
/// that holds the ruling and is turned `0.5ε` off the cone's tangent
/// plane along it:
///
/// - at the ruling's own reach the two normals' sine reads `0.5ε`, a
///   Zero;
/// - over the face it is `50ε`, and rule (a) reads every sector at the
///   apex clear of the plane.
///
/// Red where the door levers the verdict at a bound's reach: the
/// sectors on the short ruling then read grazed.
#[test]
fn a_graze_at_a_cones_apex_is_read_over_the_face() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, vertex) = stepped_cone_sector(tol);
    let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
    let n = star.bounds.len();
    let short = (0..n)
        .find(|&k| star.bounds[k].real && star.bounds[k].dir.y == 0.0)
        .expect("the ruling on azimuth 0 leaves the apex");
    let ruling = star.bounds[short].dir;
    let StarFace::Apex(apex) = star.sectors[short].at else {
        panic!("the vertex is the cone's apex")
    };
    let along = apex.normal_along(ruling);
    let round = ruling.cross(along.vec()).normalize();
    let plane = crate::test_support_fixtures::split_plane(
        Point3::origin(),
        along.vec() + round * (0.5 * band.zero()),
        tol,
    );
    let near = geom_brep::normal_alignment(
        COPLANAR,
        plane.normal.get(),
        along,
        star.bounds[short].reach.lever(),
        band,
    );
    assert!(
        matches!(near, Ok(NormalAlignment::Parallel(_))),
        "at the ruling's reach the turn is a Zero: {near:?}"
    );
    let mut classes = vec![PlaneSide::Above; n];
    classes[short] = PlaneSide::On;
    let readings = apply_rule_a(&body, &plane, &star, &mut classes, band).unwrap();
    assert_eq!(readings.len(), n, "one reading a sector");
    for (k, reading) in readings.iter().enumerate() {
        assert!(
            matches!(reading, WallReading::Clear(_)),
            "sector {k} of {n} at the apex is clear of the plane over its face: {reading:?}"
        );
    }
}
