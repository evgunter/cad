//! Rows for the split's whole-face parallelism door
//! ([`super::parallel_face`]).

use geom_brep::NormalAlignment;
use geom_core::{Band, Point3, Tol, Vec3};

use super::parallel_face::{
    COPLANAR, COPLANAR_STRADDLE, FaceAlignment, FaceUnreached, SectorReach, face_alignment,
};
use super::rules::{Graze, WallReading, apply_rule_a};
use super::{PlaneSide, SplitPlane};
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::sector_shape::SlitTips;
use crate::star::{Star, StarFace};

/// How far the slab's side is bent in at its middle vertex. The same
/// bent slab stands in three files, each a row on a different door:
/// `splitting/parallel_face_rows.rs` (the split's mint),
/// `tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs`
/// (the face-pair door) and
/// `tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`
/// (the split through its door).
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

/// **A face a hundred deep is not read parallel to a plane that its
/// mid-side corner reads flat.** The slab's top face against a plane along
/// its side through the middle vertex, tilted `0.5ε` per unit, either way:
///
/// - at the corner's arm (the side's two edges, each 1 long) the tilt
///   reads `0.5ε`, a Zero: nothing parts from the plane near the vertex;
/// - through the door, at the face's reach, it reads oblique: the face
///   stands `50ε` off the plane at depth 100.
///
/// Red where the door levers the verdict at the corner's arm: the face
/// then reads parallel.
#[test]
fn a_face_a_hundred_deep_is_not_read_parallel_where_its_mid_side_corner_reads_flat() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, vertex, top) = deep_slab(tol);
    let tips = SlitTips::of(&body);
    for k in [0.5, -0.5] {
        let label = format!("tilt {k}·ε per unit");
        let plane = hinged_plane(k * band.zero(), tol);
        let star = Star::walk(&body, vertex, &tips, band).unwrap();
        let k = star
            .sectors
            .iter()
            .position(|s| s.face == top)
            .expect("the vertex's star holds the top face");
        let sector = &star.sectors[k];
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
        let SectorReach::Tangent(reach) = SectorReach::of(&body, &star, k, band).unwrap() else {
            panic!("a plane face has a tangent plane")
        };
        let over = face_alignment(&reach, plane.normal, band);
        assert!(
            matches!(over, Ok(FaceAlignment::Oblique(_))),
            "{label}: at the face's reach it is not parallel: {over:?}"
        );
    }
}

/// **The face's two reaches are read each for its own sign.** A cone cap
/// 100 tall and 1 in radius, read from a vertex of its rim: its boundary
/// reaches 2 from there (the rim's diameter) and its cover about 100 (the
/// apex). A plane's normal turned off the cap's outward normal there by a
/// sine `s`:
///
/// - `s·100` within the band: parallel, read at the reach from above;
/// - `s·2` past the band: oblique, read at the reach from below;
/// - `s·2` within the band and `s·100` past it: neither, and the two
///   reaches' straddle of the band refuses on its own row.
///
/// Red where the reaches are swapped, where the straddle is served as its
/// Zero, and where the definite sign is read at the reach from above.
///
/// The cap is a fixture no door finishes: its apex is a chart singularity
/// inside the face (`ChartSingularityNotAVertex`), which is what puts its
/// boundary's reach a fiftieth of its cover's. A finished face holds its
/// apex as a vertex, and the least ratio measured on one is 0.906 (an
/// oblique cone's elliptic cap), against the 1/K = 0.1 the straddle
/// needs: the refusal is pinned here on the door, and no finished body
/// found reaches it.
#[test]
fn a_tilt_within_the_band_at_one_reach_and_past_it_at_the_other_refuses() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, cap) = crate::test_support_fixtures::cone_cap(0.01f64.atan(), 100.0, tol);
    let vertex = body.vertices().next().map(|(k, _)| k).unwrap();
    let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
    let k = star
        .sectors
        .iter()
        .position(|s| s.face == cap)
        .expect("the rim vertex's star holds the cap");
    let sector = &star.sectors[k];
    let StarFace::Tangent(outward) = sector.at else {
        panic!("the cap has a tangent plane at its rim")
    };
    let across = outward.vec().cross(Vec3::unit_z()).normalize();
    let SectorReach::Tangent(reach) = SectorReach::of(&body, &star, k, band).unwrap() else {
        panic!("the cap has a tangent plane at its rim")
    };
    let read = |sine: f64| {
        let plane = crate::test_support_fixtures::split_plane(
            Point3::origin(),
            outward.vec() + across * sine,
            tol,
        );
        face_alignment(&reach, plane.normal, band)
    };
    let eps = band.zero();
    let flat = read(0.004 * eps);
    assert!(
        matches!(flat, Ok(FaceAlignment::Parallel(_))),
        "0.4ε at the reach from above is parallel: {flat:?}"
    );
    let steep = read(12.0 * eps);
    assert!(
        matches!(steep, Ok(FaceAlignment::Oblique(_))),
        "24ε at the reach from below is oblique: {steep:?}"
    );
    let between = read(0.2 * eps);
    assert!(
        matches!(&between, Err(diag) if diag.predicate == Some(COPLANAR_STRADDLE)),
        "0.4ε at the reach from below and 20ε at the reach from above straddle the band: \
         {between:?}"
    );
}

/// **A face whose boundary holds a lone vertex has no reach from below,
/// through either boundary door.** A box whose top face holds a ring that
/// is one vertex, read from a corner of that face: the lone vertex is a
/// point of the face no edge reaches, so the fold over the edges is not
/// shown to be the boundary's reach, and both doors refuse typed.
///
/// Red where the fold passes a lone-vertex loop over.
#[test]
fn a_face_holding_a_lone_vertex_has_no_reach_from_below() {
    use crate::cover::{
        BoundaryReachUnread, boundary_reach_below, boundary_reach_below_past_scaffolding,
    };
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, top, lone) = crate::test_support_fixtures::box_with_a_lone_ring(tol);
    let corner = body
        .face(top)
        .unwrap()
        .boundary()
        .map(|member| member.vertex())
        .find(|&v| v != lone)
        .expect("the top face has a corner");
    let pivot = body.resolve_vertex_point(corner, crate::live::Proven);
    assert_eq!(
        boundary_reach_below(&body, top, pivot).map(|_| ()),
        Err(BoundaryReachUnread::LoneVertex)
    );
    assert_eq!(
        boundary_reach_below_past_scaffolding(&body, top, pivot).map(|_| ()),
        Err(BoundaryReachUnread::LoneVertex)
    );
    let star = Star::walk(&body, corner, &SlitTips::default(), band).unwrap();
    let k = star
        .sectors
        .iter()
        .position(|s| s.face == top)
        .expect("the corner's star holds the top face");
    let reach = SectorReach::of(&body, &star, k, band).map(|_| ());
    assert_eq!(
        reach,
        Err(FaceUnreached::Boundary {
            face: top,
            why: BoundaryReachUnread::LoneVertex
        }),
        "the split's reach refuses as the door does"
    );
}

/// **Null scaffolding on a face's boundary refuses the plain boundary
/// door, and is passed over by the door for a face read mid-operation.**
/// A brick's face with a null edge fanned out of a corner: the plain door
/// ([`crate::cover::boundary_reach_below`]) refuses it as uncertified;
/// the split's ([`crate::cover::boundary_reach_below_past_scaffolding`])
/// reads the reach the face had before the null edge, since a null edge
/// holds no point of the face.
///
/// Red where the plain door passes scaffolding over, and where the
/// split's door refuses it.
#[test]
fn null_scaffolding_refuses_the_plain_boundary_door_and_not_the_splits() {
    use crate::cover::{
        BoundaryReachUnread, boundary_reach_below, boundary_reach_below_past_scaffolding,
    };
    let tol = Tol::witness();
    let mut body =
        crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 3.0), tol);
    let face = body.faces().next().map(|(k, _)| k).unwrap();
    let corner = body.face(face).unwrap().boundary().next().unwrap().vertex();
    let pivot = body.resolve_vertex_point(corner, crate::live::Proven);
    let whole = boundary_reach_below(&body, face, pivot).unwrap();
    crate::region::with_null_edge(&mut body, face);
    assert_eq!(
        boundary_reach_below(&body, face, pivot).map(|_| ()),
        Err(BoundaryReachUnread::Uncertified),
        "the plain door refuses a boundary holding null scaffolding"
    );
    let past = boundary_reach_below_past_scaffolding(&body, face, pivot).unwrap();
    assert_eq!(
        format!("{past:?}"),
        format!("{whole:?}"),
        "the split's door reads the reach of the edges that hold a curve"
    );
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
            geom_core::Size::fixture(slant * sin),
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
                half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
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

/// **A graze at a cone's apex is read along its ruling.** The stepped
/// sector's short ruling (1 long, on a face reaching 100 from the apex)
/// against a plane through the apex that holds the ruling and is turned
/// `0.5ε` about it off the cone's tangent plane: the plane is tangent to
/// the cone along the ruling to well inside the band, a graze. Rule (a)
/// reads the two sectors on that ruling grazed along it, at the ruling's
/// reach, and no other.
///
/// Red where the graze is levered at the face's reach: the sine times
/// 100 is `50ε`, and the sectors read clear of a plane that holds their
/// ruling.
#[test]
fn a_graze_at_a_cones_apex_is_read_along_its_ruling() {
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
    let mut classes = vec![PlaneSide::Above; n];
    classes[short] = PlaneSide::On;
    let readings = apply_rule_a(&body, &plane, &star, &mut classes, band).unwrap();
    assert_eq!(readings.len(), n, "one reading a sector");
    for (k, reading) in readings.iter().enumerate() {
        // Sector `k` lies between bounds `k` and `k + 1`.
        let on_the_ruling = k == short || (k + 1) % n == short;
        assert_eq!(
            matches!(reading, WallReading::Grazed(Graze::Ruling(_))),
            on_the_ruling,
            "sector {k} of {n} (on the short ruling: {on_the_ruling}): {reading:?}"
        );
    }
}
