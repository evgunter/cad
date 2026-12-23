//! Rows for the split's whole-face claims
//! ([`super::parallel_face`]).

use geom_core::{Band, Point3, Tol, Vec3};

use super::parallel_face::{FaceClaims, OffSide, ParallelFace, SectorReach};
use super::rules::apply_rule_a;
use super::{PlaneSide, SplitPlane};
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::sector_shape::SlitTips;
use crate::star::{Star, StarFace};

/// How far the slab's side is bent in at its middle vertex. The same
/// bent slab stands in three files, each a row on a different door:
/// this one (the split's mint, and `join::line_claim_rows`, the face's
/// line, through [`bent_slab`]),
/// `tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs`
/// (the face-pair door) and
/// `tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`
/// (the split through its door).
pub(super) const BEND: f64 = 0.01;

/// A slab whose top face (`z = 1`, outward `+z`) is `len` along its side
/// `y = 0` and `deep` deep, with a vertex in the middle of that side, bent
/// in by [`BEND`] there, so that the two walls under it are two faces and
/// the slab a finished body: the top face's corner at the vertex is wider
/// than a half-turn, and cut at a divider.
pub(super) fn bent_slab(len: f64, deep: f64, tol: Tol) -> crate::test_support_fixtures::Prism<f64> {
    let profile = [
        (0.0, 0.0),
        (len / 2.0, BEND),
        (len, 0.0),
        (len, deep),
        (0.0, deep),
    ];
    crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol)
}

/// `star`'s sector `k` as its face stands against `plane`, its claim asked
/// fresh.
fn reached(
    body: &Body<f64>,
    star: &Star<f64>,
    k: usize,
    plane: &SplitPlane<f64>,
    band: Band,
) -> SectorReach<f64> {
    SectorReach::of(body, star, k, &mut FaceClaims::new(plane, band), band).unwrap()
}

/// The face of `star`'s sector `k` in `plane`, or not
/// ([`SectorReach::in_plane_face`]).
fn aligned(
    body: &Body<f64>,
    star: &Star<f64>,
    k: usize,
    plane: &SplitPlane<f64>,
    band: Band,
) -> Result<Option<ParallelFace<f64>>, geom_core::Indeterminate> {
    let ruling = star.bounds[k].dir.get();
    reached(body, star, k, plane, band).in_plane_face(ruling, plane)
}

/// [`bent_slab`] 2 along its side and 100 deep: the body, the side's
/// middle vertex and the top face.
fn deep_slab(tol: Tol) -> (Body<f64>, VertexKey, FaceKey) {
    let fx = bent_slab(2.0, 100.0, tol);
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

/// **A face a hundred deep is not read in a plane that its mid-side
/// corner reads flat.** The slab's top face against a plane along its
/// side through the middle vertex, tilted `0.5ε` per unit, either way:
///
/// at the corner's arm (the side's two edges, each 1 long) the tilt is
/// `0.5ε`, nothing parting from the plane near the vertex, but through the
/// door it is not in the plane: the face's far corners stand `50ε` off the plane
/// at depth 100.
///
/// Red where the door reads the face near the vertex only: the face then
/// reads in the plane.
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
        assert!(
            star.bounds.iter().any(|b| !b.real()),
            "{label}: the wide corner is cut at a divider"
        );
        let over = aligned(&body, &star, k, &plane, band);
        assert!(
            matches!(over, Ok(None)),
            "{label}: a far corner of the face stands past the band: {over:?}"
        );
    }
}

/// **A curved wall is on a side of the plane by its own points' range.** A
/// cone cap 100 tall and 1 in radius, its material inside, read from a
/// vertex of its rim; the plane through the apex and that vertex whose
/// normal is turned off the cap's outward normal there by a sine `s`,
/// about the ruling through them, so that the cap's rim crests about
/// `s²/2` past it:
///
/// - `s = 0`: tangent, the whole cap Below or on it, and across from
///   Above at a point known on it, about 2 off;
/// - a crest of `5ε`: in the band, under `split_sector_on_side`;
/// - a crest of `100ε`: past the band, with no point known there, so the
///   side is not proved and nothing stands across.
///
/// Red where a wall is taken for its tangent plane at the vertex, which
/// stands Below or on the plane, at the cap's reach, at none of them.
#[test]
fn a_curved_wall_is_on_a_side_by_its_own_points_range() {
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
    let StarFace::Tangent(outward) = star.sectors[k].at else {
        panic!("the cap has a tangent plane at its rim")
    };
    let across = outward.vec().cross(Vec3::unit_z()).normalize();
    let read = |crest: f64| {
        let plane = crate::test_support_fixtures::split_plane(
            Point3::origin(),
            outward.vec() + across * (2.0 * crest).sqrt(),
            tol,
        );
        reached(&body, &star, k, &plane, band)
    };
    let eps = band.zero();
    let tangent = read(0.0);
    assert!(tangent.on_side(PlaneSide::Below).is_ok());
    let above = tangent.on_side(PlaneSide::Above);
    let Err(OffSide::Across(margin)) = above else {
        panic!("the far rim stands across: {above:?}")
    };
    let geom_core::ErrorTextReading::Value(off) = margin.diagnostic_f64_for_error_text() else {
        panic!("a point margin: {margin:?}")
    };
    assert!(off.abs() > 1.0, "the far rim, about 2 off: {off}");
    let banded = read(5.0 * eps).on_side(PlaneSide::Below);
    assert!(
        matches!(&banded, Err(OffSide::InBand(diag))
            if diag.predicate == Some("split_sector_on_side")),
        "a crest of 5ε: {banded:?}"
    );
    let past = read(100.0 * eps).on_side(PlaneSide::Below);
    assert!(
        matches!(past, Err(OffSide::Unproved(_))),
        "a crest of 100ε between the points known on the rim: {past:?}"
    );
}

/// **A face holding a lone vertex has no reach from below, and knows the
/// vertex on its region.** A box whose top face holds a ring that is one
/// vertex, read from a corner of that face: the lone vertex is a point of
/// the face no edge reaches, so the fold over the edges is not shown to be
/// the boundary's reach, and the boundary door refuses typed; the face's
/// region lists it as a point known on the face.
///
/// Red where the fold passes a lone-vertex loop over, and where the region
/// leaves the lone vertex out.
#[test]
fn a_face_holding_a_lone_vertex_has_no_reach_from_below_and_knows_it() {
    use crate::cover::{BoundaryReachUnread, boundary_reach_below};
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
    let at = body.resolve_vertex_point(lone, crate::live::Proven);
    let region = crate::face_reach::face_region(&body, top, band).unwrap();
    assert!(
        region.known().iter().any(|k| k.point().equals_exactly(at)),
        "the region knows the lone vertex {at:?}"
    );
}

/// **Null scaffolding on a face's boundary refuses the boundary door, and
/// places no point off the face on its region.** A brick's face with a
/// null edge fanned out of a corner: the boundary door
/// ([`crate::cover::boundary_reach_below`]) refuses it as uncertified; the
/// face's region ([`crate::face_reach::face_region`]) is read, and every
/// point it knows is one it knew before the null edge, the null edge's
/// vertex standing on the corner it left.
///
/// Red where the boundary door passes scaffolding over, and where the
/// region refuses it or places a point of it elsewhere.
#[test]
fn null_scaffolding_refuses_the_boundary_door_and_places_no_point_on_the_region() {
    use crate::cover::{BoundaryReachUnread, boundary_reach_below};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body =
        crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 3.0), tol);
    let face = body.faces().next().map(|(k, _)| k).unwrap();
    let corner = body.face(face).unwrap().boundary().next().unwrap().vertex();
    let pivot = body.resolve_vertex_point(corner, crate::live::Proven);
    let before = crate::face_reach::face_region(&body, face, band).unwrap();
    crate::region::with_null_edge(&mut body, face);
    assert_eq!(
        boundary_reach_below(&body, face, pivot).map(|_| ()),
        Err(BoundaryReachUnread::Uncertified),
        "the boundary door refuses a boundary holding null scaffolding"
    );
    let after = crate::face_reach::face_region(&body, face, band).unwrap();
    assert!(
        after.known().len() > before.known().len(),
        "the null edge's vertex is known: {} points before, {} after",
        before.known().len(),
        after.known().len()
    );
    for k in after.known() {
        assert!(
            before
                .known()
                .iter()
                .any(|b| b.point().equals_exactly(k.point())),
            "{:?} is a point the face knew before the null edge",
            k.point()
        );
    }
}

/// A stepped sector of the cone of half-angle π/4 about `+z` from the
/// origin, through the Euler doors: its apex, the ruling on azimuth 0 out
/// to slant 1, the rim arc there to azimuth π/6, the ruling on from slant
/// 1 to slant 100, the rim arc there to azimuth π/3, and the ruling back
/// to the apex. The two rulings at the apex are 1 and 100 long, so the
/// corner's arm there is 1 and the face reaches 100. Its material is on
/// the side `sense` puts it. The body and its apex vertex.
fn stepped_cone_sector(sense: geom_brep::FaceSense, tol: Tol) -> (Body<f64>, VertexKey) {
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
    let seed = body.mvfs(apex, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: geom::Surface::Cone {
                frame: geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
                half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
            },
            sense,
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

/// **A knife edge at a cone's apex is read along a ruling on the plane.**
/// The stepped sector's short ruling (1 long, on a face reaching 100 from
/// the apex) against the plane through the apex that holds the ruling and
/// is turned about it off the cone's tangent plane:
///
/// - material inside the cone: no knife edge, at any turn;
/// - material outside, not turned: a knife edge;
/// - outside, turned `0.5ε` with the wedge on the sector's side of the
///   ruling: a tangency over the ruling's own length, and a corner over
///   the face's reach, so in band under `split_knife_edge_straddle`, never
///   a corner; turned `100ε`, a corner;
/// - outside, turned `0.5ε` the other way, the wedge on the side of the
///   sheet's other face, which has no boundary and so no known point
///   there: unread.
///
/// Red where the ruling is read at the face's reach alone (the second
/// turn is then a corner), and where the cone's side is not asked.
#[test]
fn a_knife_edge_at_a_cones_apex_is_read_along_its_ruling() {
    use super::{SectorReading, SplitReduceError};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for sense in [
        geom_brep::FaceSense::ALONG,
        geom_brep::FaceSense::ALONG.reversed(),
    ] {
        let (body, vertex) = stepped_cone_sector(sense, tol);
        let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
        let n = star.bounds.len();
        let short = (0..n)
            .find(|&k| star.bounds[k].real() && star.bounds[k].dir.get().y == 0.0)
            .expect("the ruling on azimuth 0 leaves the apex");
        let ruling = star.bounds[short].dir.get();
        let StarFace::Apex(apex) = star.sectors[short].at else {
            panic!("the vertex is the cone's apex")
        };
        let along = apex.normal_along(ruling);
        let round = ruling.cross(along.vec()).normalize();
        for turn in [0.0, 0.5, -0.5, -100.0] {
            let label = format!("{sense:?}, turned {turn}ε");
            let plane = crate::test_support_fixtures::split_plane(
                Point3::origin(),
                along.vec() + round * (turn * band.zero()),
                tol,
            );
            let mut classes = vec![PlaneSide::Above; n];
            classes[short] = PlaneSide::On;
            let got = apply_rule_a(
                &body,
                &plane,
                &star,
                (&mut classes, &mut FaceClaims::new(&plane, band)),
                band,
            );
            if sense.same_sense() || turn == -100.0 {
                assert!(got.is_ok(), "{label}: no knife edge: {got:?}");
            } else if turn == 0.0 {
                assert!(
                    matches!(got, Err(SplitReduceError::KnifeEdge(_))),
                    "{label}: {got:?}"
                );
            } else if turn == 0.5 {
                assert!(
                    matches!(
                        got,
                        Err(SplitReduceError::SliverSector {
                            reading: SectorReading::KnifeEdgeUnread,
                            ..
                        })
                    ),
                    "{label}: {got:?}"
                );
            } else {
                assert!(
                    matches!(&got, Err(SplitReduceError::SliverSector {
                        reading: SectorReading::Escalated(diag),
                        ..
                    }) if diag.predicate == Some("split_knife_edge_straddle")),
                    "{label}: {got:?}"
                );
            }
        }
    }
}

/// **A plane face is in the plane only where its arcs are, as well as
/// its vertices.** The cone cap's lid, a disk of radius 1 bounded by two
/// half circles through its two vertices, against a plane through both
/// vertices turned about that diameter by `θ`: the vertices lie in the
/// plane at every `θ`, and the arcs' crests stand `θ` off it.
///
/// - `θ = 0.5ε`: every point of the disk within the band, in the plane;
/// - `θ = 0.7Kε`: the crests in the band, and no point of the disk past
///   it: refused under `split_sector_coplanar`, though the tilt times the
///   disk's reach from the vertex (2) is past the band;
/// - `θ = 3Kε`: clear, at a crest, the arcs' points known on the face.
///
/// Red where the range is read off the vertices alone, not the edges'
/// covers (the disk then reads in the plane at `0.7Kε` and `3Kε`), and
/// where the face is read clear off its tilt at its reach.
#[test]
fn a_plane_face_is_in_the_plane_only_where_its_arcs_are() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, cap) = crate::test_support_fixtures::cone_cap(0.01f64.atan(), 100.0, tol);
    let vertex = body.vertices().next().map(|(k, _)| k).unwrap();
    let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
    let k = star
        .sectors
        .iter()
        .position(|s| s.face != cap)
        .expect("the rim vertex's star holds the lid");
    let at = body.resolve_vertex_point(vertex, crate::live::Proven);
    let read = |theta: f64| {
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, at.z),
            Vec3::new(0.0, -theta, 1.0),
            tol,
        );
        aligned(&body, &star, k, &plane, band)
    };
    let (eps, kk) = (band.zero(), band.escalate() / band.zero());
    let flat = read(0.5 * eps);
    assert!(matches!(flat, Ok(Some(_))), "0.5ε: in the plane: {flat:?}");
    let banded = read(0.7 * kk * eps);
    assert!(
        matches!(&banded, Err(diag) if diag.predicate == Some("split_sector_coplanar")),
        "0.7Kε: in the band: {banded:?}"
    );
    let bulged = read(3.0 * kk * eps);
    assert!(
        matches!(bulged, Ok(None)),
        "3Kε: clear at both crests: {bulged:?}"
    );
}

/// **A plane face is in the plane only where its arcs are, between the
/// points known on them.** The lid against a plane through its centre
/// turned by `θ` about an axis a half quarter-turn off the diameter
/// through its two vertices: every point known on the lid (its vertices,
/// its arcs' ends and middles) stands `θ/√2` off the plane, and the
/// arcs' crests, between them, stand `θ` off.
///
/// - `θ = 1.3ε`: the known points within the band, the crests past it:
///   not in the plane, refused under `split_sector_coplanar` (the range
///   over the face's cover reaches past `ε`, not past `Kε`);
/// - `θ = 1.3Kε`: the known points in the band, the crests past it: not
///   in the plane, and not clear (no known point is past the band), so
///   refused under `split_sector_coplanar_floor` (the range reaches past
///   `Kε` either way, and its floor is in the band).
///
/// Red where the range is read off the points known on the face rather
/// than its edges' covers (the lid then reads in the plane at both).
#[test]
fn a_plane_face_is_in_the_plane_only_where_its_arcs_are_between_its_known_points() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, cap) = crate::test_support_fixtures::cone_cap(0.01f64.atan(), 100.0, tol);
    let vertex = body.vertices().next().map(|(k, _)| k).unwrap();
    let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
    let k = star
        .sectors
        .iter()
        .position(|s| s.face != cap)
        .expect("the rim vertex's star holds the lid");
    let at = body.resolve_vertex_point(vertex, crate::live::Proven);
    let (eps, kk) = (band.zero(), band.escalate() / band.zero());
    let phi = std::f64::consts::FRAC_PI_4;
    for (theta, predicate) in [
        (1.3 * eps, "split_sector_coplanar"),
        (1.3 * kk * eps, "split_sector_coplanar_floor"),
    ] {
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, at.z),
            Vec3::new(theta * phi.sin(), -theta * phi.cos(), 1.0),
            tol,
        );
        let got = aligned(&body, &star, k, &plane, band);
        assert!(
            matches!(&got, Err(diag) if diag.predicate == Some(predicate)),
            "crests {:e}ε off, known points {:e}ε off: refused under {predicate}: {got:?}",
            theta / eps,
            theta / eps * phi.cos()
        );
    }
}

/// **A curved wall is in the plane where its every point is, however its
/// normal stands at the vertex, and one known only within the band, but
/// not all within it, refuses.** A unit-cylinder wall 100 tall over an
/// azimuth of `w`, and a plane through its corner at `(u, v) = (0, 0)`
/// holding the ruling there, turned `c` about it off the wall's tangent
/// plane, so that the wall stands `c·u − u²/2` off the plane at azimuth
/// `u`. The wall's normal at the corner, levered at its reach (about
/// 100), is apart from the plane's in both:
///
/// - `w = 0.3·√ε`, `c = ±0.2ε`: every point within `0.05ε`, in the plane;
/// - `w = 3.42·√ε`, `c = 0.4155·w`: the farthest point, at `u = c`, stands
///   `1.01ε` off, and every point known on the wall (its corners, and its
///   edges' ends and middles) at most `0.99ε`. No claim over the wall
///   holds and no point known on it shows it off the plane, so the door
///   refuses on the claim's own row.
///
/// Red where the tilt at the vertex is read ahead of the claim, and where
/// a wall no point known on which is past the band reads out of the plane.
#[test]
fn a_curved_wall_oblique_at_its_reach_is_in_the_plane_only_by_its_points() {
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let read = |w: f64, turns: [f64; 2]| {
        let mut body = Body::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.0, w),
            (0.0, 100.0),
            tol,
        );
        let at = Point3::new(1.0, 0.0, 0.0);
        let vertex = body
            .vertex_points()
            .find(|&(_, p)| (p - at).norm() < 1e-12)
            .map(|(k, _)| k)
            .expect("the wall has a corner at (u, v) = (0, 0)");
        let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
        let k = star
            .sectors
            .iter()
            .position(|s| s.face == face)
            .expect("the corner's star holds the wall");
        let StarFace::Tangent(outward) = star.sectors[k].at else {
            panic!("a cylinder wall has a tangent plane at its corner")
        };
        // Off the tangent plane toward the wall's azimuth.
        let across = Vec3::unit_y();
        turns.map(|c| {
            [1.0, -1.0].map(|s| {
                let n = (outward.vec() + across * c) * s;
                let plane = crate::test_support_fixtures::split_plane(at, n, tol);
                aligned(&body, &star, k, &plane, band)
            })
        })
    };
    for got in read(0.3 * eps.sqrt(), [0.2 * eps, -0.2 * eps]).as_flattened() {
        assert!(
            matches!(got, Ok(Some(_))),
            "every point of the wall is within the band: {got:?}"
        );
    }
    let w = 3.42 * eps.sqrt();
    for got in &read(w, [0.4155 * w; 2])[0] {
        assert!(
            matches!(got, Err(diag) if diag.predicate == Some("split_sector_coplanar")),
            "no point of the wall is known past the band: {got:?}"
        );
    }
}

/// **A curved wall's claim is asked at `Interval` as at `f64`.** The wall
/// of the row above over `w = 0.3·√ε`, against its tangent plane at the
/// corner turned `±0.2ε`, is claimed in the plane, and over `w = 3.42·√ε`,
/// its farthest point `1.01ε` off, is not.
#[test]
fn a_curved_wall_is_claimed_in_the_plane_at_interval_as_at_f64() {
    fn claimed<T>() -> Vec<bool>
    where
        T: geom_brep::ScalarLanes + geom_core::Decide + crate::props::AtRestPolicy,
    {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (eps, f) = (band.zero(), T::from_f64);
        let (thin, wide) = (0.3 * eps.sqrt(), 3.42 * eps.sqrt());
        [(thin, 0.2 * eps), (thin, -0.2 * eps), (wide, 0.4155 * wide)]
            .into_iter()
            .map(|(w, turn)| {
                let mut body = Body::<T>::new();
                let wall = cyl_wall_sheet(
                    &mut body,
                    CylFrame::canonical(1.0),
                    (0.0, w),
                    (0.0, 100.0),
                    tol,
                );
                let plane = crate::test_support_fixtures::split_plane(
                    Point3::new(f(1.0), f(0.0), f(0.0)),
                    Vec3::new(f(1.0), f(turn), f(0.0)),
                    tol,
                );
                FaceClaims::new(&plane, band)
                    .beside(&body, [wall, wall])
                    .is_some()
            })
            .collect()
    }
    let want = [true, true, false];
    assert_eq!(claimed::<f64>(), want, "f64");
    assert_eq!(claimed::<geom_core::Interval>(), want, "Interval");
}

/// **An edge of a face in the plane whose far vertex is recorded off it is
/// a disagreement, and refuses**, a line and an arc alike: a cube's top
/// and a cone cap's lid, each in the plane, read from a corner of it with
/// the neighbour across one edge recorded Above. Recorded On, as the split
/// records it, there is no disagreement.
///
/// Red where the edge goes by either act alone.
#[test]
fn an_edge_of_a_face_in_the_plane_ending_off_it_refuses() {
    use super::{SectorReading, SplitReduceError, classify_neighborhood};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let cube = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
    let (lid, _) = crate::test_support_fixtures::cone_cap(0.01f64.atan(), 100.0, tol);
    for (label, body, line) in [("the cube", cube, true), ("the lid", lid, false)] {
        let top = body
            .vertex_points()
            .map(|(_, p)| p.z)
            .fold(f64::NEG_INFINITY, f64::max);
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, top),
            Vec3::unit_z(),
            tol,
        );
        let on = |p: Point3<f64>| (p.z - top).abs() < 1e-9;
        let mut sides: slotmap::SecondaryMap<VertexKey, PlaneSide> = body
            .vertex_points()
            .map(|(v, p)| {
                (
                    v,
                    if on(p) {
                        PlaneSide::On
                    } else {
                        PlaneSide::Below
                    },
                )
            })
            .collect();
        let vertex = body.vertex_points().find(|&(_, p)| on(p)).unwrap().0;
        let read = classify_neighborhood(&body, &plane, &sides, vertex, band);
        assert!(
            !matches!(
                read,
                Err(SplitReduceError::SliverSector {
                    reading: SectorReading::InPlaneFaceEndsOffIt { .. },
                    ..
                })
            ),
            "{label}, as recorded: {read:?}"
        );
        let far = body
            .vertex_orbit_linked(vertex)
            .into_iter()
            .map(|he| {
                let edge = body.half_edges[he].edge;
                let curved = body
                    .proven_edge(edge)
                    .certified()
                    .map(|c| c.carrier().clone());
                (body.proven_half_edge_end(he), curved)
            })
            .find(|(v, c)| {
                sides[*v] == PlaneSide::On && matches!(c, Some(geom::Curve3::Line(_))) == line
            })
            .expect("an edge of the top at the corner")
            .0;
        sides.insert(far, PlaneSide::Above);
        let read = classify_neighborhood(&body, &plane, &sides, vertex, band);
        assert!(
            matches!(
                read,
                Err(SplitReduceError::SliverSector {
                    reading: SectorReading::InPlaneFaceEndsOffIt { far: named },
                    ..
                }) if named == far
            ),
            "{label}, {far:?} recorded off the plane: {read:?}"
        );
    }
}

/// **The claim of a face answers no kernel fault.** A cone cap's lid in the
/// plane, its rim's arcs read lying in it, and the record of the vertices
/// on the plane left empty: the arcs' own reading and the record
/// contradict, and the crossing insertion says so though the lid is proved
/// in the plane.
///
/// Red where the claim is taken over whatever the edge's reading refused.
#[test]
fn a_kernel_fault_on_an_edge_of_a_face_in_the_plane_is_heard() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (mut body, _) = crate::test_support_fixtures::cone_cap(0.01f64.atan(), 100.0, tol);
    let top = body.vertex_points().next().unwrap().1.z;
    let plane =
        crate::test_support_fixtures::split_plane(Point3::new(0.0, 0.0, top), Vec3::unit_z(), tol);
    let claims = &mut FaceClaims::new(&plane, band);
    let arc = body.edges().map(|(k, _)| k).find(|&k| {
        claims
            .beside(&body, crate::wedge_reach::edge_faces(&body, k))
            .is_some()
    });
    assert!(arc.is_some(), "the lid is proved in the plane");
    let mut sides = body.vertices().map(|(v, _)| (v, PlaneSide::On)).collect();
    let got = super::classify::insert_crossings(
        &mut body,
        (&plane, claims),
        (&mut sides, &mut Vec::new(), &slotmap::SecondaryMap::new()),
        tol,
    );
    assert!(
        matches!(
            &got,
            Err(super::SplitReduceError::CrossingEscalated { fault, .. }) if fault.fault().is_some()
        ),
        "the arcs' reading contradicts the record: {got:?}"
    );
}
