//! **A side code's `On` is a distance, at each site that reads one.**
//!
//! The boolean reads a sector bound's side of a face plane
//! (`boolean::sectors::side_code`), and a Zero there becomes `On`: a
//! verdict, "this bound lies in the plane". A line bound is read at its
//! far vertex, in metres. A direction levered at the sector's SHORTER
//! chord would read a 10 m edge beside a 1 mm one as On while its far
//! end stood hundreds of bands off, and the join would then refuse the
//! pose as a kernel bug.
//!
//! Each fixture poses that: a needle whose short (1 mm) edges set the
//! arm while its long (10 m) edge dips `500·ε` over its length. Under
//! the shorter-chord lever that dip reads `ε/20`, Zero. Read at the far
//! vertex it is definite, and every op answers against ground truth:
//! the analytic overlap volume, tier 3, and point membership in the
//! sliver. A control beside each poses the same dip under 1 m edges,
//! where both readings agree. A dip inside the band still reads On, and
//! the pose is a touch. The splitting lane's twin reads a line edge the
//! same way, through `geom::plane_offset`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use geom_brep::CarrierDesc;
use geom_core::{Band, Point3, Tol, Vec3};
use topo::face_normal::face_carrier_desc;
use topo::{
    AtRestBody, Body, BooleanError, BooleanResult, FaceKey, SolidContainment, intersect,
    mass_properties, point_in_solid, split, subtract, union, validate_geometric,
};

/// The far end's depth, in zero thresholds: definite under a 1 m arm
/// (`DIP/10` zeros) and Zero under a 1 mm one (`DIP/10⁴`).
const DIP: f64 = 500.0;

/// `u·a + v·b + w·c`.
fn at(e: [[f64; 3]; 3], u: f64, v: f64, w: f64) -> Point3<f64> {
    let [a, b, c] = e;
    Point3::new(
        u * a[0] + v * b[0] + w * c[0],
        u * a[1] + v * b[1] + w * c[1],
        u * a[2] + v * b[2] + w * c[2],
    )
}

/// The parallelepiped `u·a + v·b + w·c` over the unit cube
/// (`det[a, b, c] > 0`).
fn parallelepiped(e: [[f64; 3]; 3]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    common::finished(
        "parallelepiped",
        common::mapped_cube(move |u, v, w| at(e, u, v, w), tol),
        tol,
    )
}

/// A needle at the origin: a long edge `(x, y, -dip)` and two edges
/// of scale `s` rising from the tip.
fn needle(x: f64, y: f64, s: f64, rise: [[f64; 3]; 2]) -> [[f64; 3]; 3] {
    let dip = DIP * Tol::witness().eps();
    let [b, c] = rise;
    [
        [x, y, -dip],
        [s * b[0], s * b[1], s * b[2]],
        [s * c[0], s * c[1], s * c[2]],
    ]
}

/// The face of `body` whose outward normal is `n`, to within 1e-3.
fn face_with_normal(body: &Body<f64>, n: [f64; 3]) -> FaceKey {
    let n = Vec3::from_array(n);
    let hits: Vec<FaceKey> = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            matches!(face_carrier_desc(body, k), Some(CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. }))
                if normal.dot(n) > 1.0 - 1e-3)
        })
        .collect();
    assert_eq!(hits.len(), 1, "one face faces {n:?}");
    hits[0]
}

/// `r`'s body, which passes tier 3.
fn body_of(r: Result<BooleanResult<f64>, BooleanError>, what: &str) -> Body<f64> {
    let r = r.unwrap_or_else(|e| {
        panic!(
            "{what}: an answer, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    let b = r
        .body()
        .unwrap_or_else(|| panic!("{what}: a body"))
        .body
        .clone()
        .into_body();
    assert_eq!(
        validate_geometric(&b, Tol::witness()),
        Ok(()),
        "{what}: tier 3"
    );
    b
}

fn contains(body: &Body<f64>, q: Point3<f64>) -> SolidContainment {
    let tol = Tol::witness();
    point_in_solid(body, q, Band::linear(tol).unwrap(), tol).unwrap()
}

/// `det[a, b, c]`.
fn det(e: [[f64; 3]; 3]) -> f64 {
    let [a, b, c] = e;
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

/// The part of the needle `u·a + v·b + w·c` below `z = 0`, where `a`
/// dips `dip` and `b`, `c` rise `b_z`, `c_z`: `det·dip²/(6·b_z·c_z)`.
fn sliver(e: [[f64; 3]; 3]) -> f64 {
    let [a, b, c] = e;
    det(e) * a[2] * a[2] / (6.0 * b[2] * c[2])
}

/// A wedge's sliver across the top: the prism over the unit `along`
/// coordinate on the triangle `(0, 0), (1, 0), (1, rise)` of the other
/// two, as `(volume, corners)` of `point`'s image. `corner(along, s, w)`
/// places the triangle's `(s, w)` at `along`.
fn wedge_sliver(
    e: [[f64; 3]; 3],
    rise: f64,
    corner: impl Fn(f64, f64, f64) -> Point3<f64>,
) -> (f64, Vec<Point3<f64>>) {
    let corners = [0.0, 1.0]
        .into_iter()
        .flat_map(|t| {
            [
                corner(t, 0.0, 0.0),
                corner(t, 1.0, 0.0),
                corner(t, 1.0, rise),
            ]
        })
        .collect();
    (det(e).abs() * rise / 2.0, corners)
}

fn volume(body: &Body<f64>) -> f64 {
    mass_properties(
        &topo::test_support::finished("the measured body", (body).clone(), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume
}

/// The smallest intersection whose volume these rows trust, in m³. The
/// volume door's absolute error on a result spanning these fixtures'
/// ~10 m is up to ~1e-15 m³, measured on exact slivers at ε from 1e-6
/// to 1e-12 (it returns half of a 4e-19 m³ tetrahedron with exact
/// corners, and −3e-16 for a 6e-19 one). A thousand times that keeps
/// a volume check honest. Below it the corner set, which fixes the
/// sliver and so its volume, is the oracle. The door's error is filed:
/// `work/nearpoint/a-planar-face-sums-its-area-about-a-far-carrier-origin`.
const RESOLVED_VOLUME: f64 = 1e-12;

/// How far a measured volume may stand from its closed form, in m³:
/// ten times the volume door's measured absolute error on these
/// fixtures ([`RESOLVED_VOLUME`]'s note), so a sliver is held to its
/// closed form to about 1% of the smallest volume these rows trust, and
/// far tighter on every larger one.
const VOLUME_DOOR_ERROR: f64 = 1e-14;

/// Every op on `(solid, tool)` answers: `solid ∩ tool` has exactly the
/// sliver's `corners` (within the band) and, where the volume door
/// resolves it, the sliver's volume `overlap` (to 1%); every result
/// passes tier 3; and each result holds exactly the points it should of
/// four: `q` inside both, `solid_only` inside the solid alone,
/// `tool_only` inside the tool alone, and a point 60 m away.
fn answers(
    solid: &AtRestBody<f64>,
    tool: &AtRestBody<f64>,
    overlap: f64,
    corners: &[Point3<f64>],
    [q, solid_only, tool_only]: [Point3<f64>; 3],
    what: &str,
) {
    use SolidContainment::{In, Out};
    let tol = Tol::witness();
    let far = Point3::new(60.0, 1.0, 2.0);
    for (body, name, want) in [
        (solid, "the solid", [In, In, Out, Out]),
        (tool, "the tool", [In, Out, In, Out]),
    ] {
        let got = [q, solid_only, tool_only, far].map(|p| contains(body, p));
        assert_eq!(got, want, "{what}: the points in {name}");
    }
    let meet = body_of(intersect(solid, tool, tol), &format!("{what}: ∩"));
    has_corners(&meet, corners, &format!("{what}: ∩"));
    if overlap >= RESOLVED_VOLUME {
        let v = volume(&meet);
        assert!(
            (v - overlap).abs() <= VOLUME_DOOR_ERROR,
            "{what}: ∩ is the sliver: {v:e} vs {overlap:e}"
        );
    }
    let cut = body_of(subtract(solid, tool, tol), &format!("{what}: −"));
    let joined = body_of(union(solid, tool, tol), &format!("{what}: ∪"));
    for (body, op, want) in [
        (&meet, "∩", [In, Out, Out, Out]),
        (&cut, "−", [Out, In, Out, Out]),
        (&joined, "∪", [In, In, In, Out]),
    ] {
        let got = [q, solid_only, tool_only, far].map(|p| contains(body, p));
        assert_eq!(
            got, want,
            "{what}: {op} holds q, the solid's point, the tool's point and the far point as it should"
        );
    }
}

/// `body`'s vertices are exactly `corners`, each within the band.
fn has_corners(body: &Body<f64>, corners: &[Point3<f64>], what: &str) {
    let eps = Tol::witness().eps();
    let points: Vec<Point3<f64>> = body.vertex_points().map(|(_, p)| p).collect();
    assert_eq!(points.len(), corners.len(), "{what}: corners {points:?}");
    for c in corners {
        assert!(
            points.iter().any(|p| p.distance(*c) <= eps),
            "{what}: has the corner {c:?}: {points:?}"
        );
    }
}

/// The needle's sliver below `z = 0`: its tip, its long edge's far end,
/// and where the two short edges from that end cross the plane.
fn needle_corners(e: [[f64; 3]; 3]) -> Vec<Point3<f64>> {
    let [a, b, c] = e;
    let dip = -a[2];
    vec![
        at(e, 0.0, 0.0, 0.0),
        at(e, 1.0, 0.0, 0.0),
        at(e, 1.0, dip / b[2], 0.0),
        at(e, 1.0, 0.0, dip / c[2]),
    ]
}

/// `vtxfac`: the needle's tip on a slab's top face. The dipping edge
/// is read at its far vertex, In, so the tip mints the germs the two
/// long faces' sections need.
#[test]
fn a_pierce_reads_a_dipping_edge_at_its_far_vertex() {
    let tol = Tol::witness();
    let dip = DIP * tol.eps();
    let slab = common::finished(
        "slab",
        common::brick::<f64>((-20.0, 20.0), (-20.0, 20.0), (-5.0, 0.0), tol),
        tol,
    );
    let rise = [[0.0, 1.0, 1.0], [0.0, 0.0, 1.0]];
    for (what, s) in [("1 mm edges", 1e-3), ("control, 1 m edges", 1.0)] {
        let e = needle(10.0, 0.0, s, rise);
        let q = at(e, 0.99, 0.1 * dip / s, 0.1 * dip / s);
        answers(
            &slab,
            &parallelepiped(e),
            sliver(e),
            &needle_corners(e),
            [q, Point3::new(-15.0, -15.0, -2.0), at(e, 0.5, 0.5, 0.5)],
            what,
        );
    }
}

/// `pair_search`: the needle's tip on a block's corner, the dipping
/// edge over the block's top. The pair arm is the needle's 1 mm; the
/// edge is read at its far vertex, In, and the corner mints its germs.
///
/// At ε 1e-12 the control's ∩ is a valid sliver of +5.83e-19 m³ that
/// the door's tier-3 result gate refuses `NegativeVolume`: check 7
/// reads its sign before the interval re-derivation of PR #3977
/// (`boolean-door-adopts-the-finished-body-type` (REACH, closed by PR 3987),
/// §Sequencing 1), which lands first.
#[test]
fn a_vertex_pair_reads_a_dipping_chord_at_its_far_vertex() {
    let tol = Tol::witness();
    let dip = DIP * tol.eps();
    let block = common::finished(
        "block",
        common::brick::<f64>((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol),
        tol,
    );
    let rise = [[-1.0, 0.0, 1.0], [0.0, -1.0, 1.0]];
    for (what, s) in [("1 mm edges", 1e-3), ("control, 1 m edges", 1.0)] {
        let e = needle(7.0, 7.0, s, rise);
        let q = at(e, 0.99, 0.1 * dip / s, 0.1 * dip / s);
        answers(
            &block,
            &parallelepiped(e),
            sliver(e),
            &needle_corners(e),
            [q, Point3::new(15.0, 15.0, -10.0), at(e, 0.5, 0.5, 0.5)],
            what,
        );
    }
}

/// **The wall over the blunt end of a needle's slot is embedded beside the
/// top the slot is cut in**, in both poses above, at both arms: the union's
/// shortest edge, the slot's end, and its two faces asked alone. The top turns
/// 270° at each end of that edge, so no presentation reads it there; the wall is
/// read whole off the top's plane at its edges' ends, and no cell is cut. Red
/// where it is read only in cells: the pair is split before it is told.
#[test]
fn the_wall_over_a_slots_blunt_end_is_embedded_beside_its_top() {
    let tol = Tol::witness();
    let slab = common::finished(
        "slab",
        common::brick::<f64>((-20.0, 20.0), (-20.0, 20.0), (-5.0, 0.0), tol),
        tol,
    );
    let block = common::finished(
        "block",
        common::brick::<f64>((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol),
        tol,
    );
    let across = [[0.0, 1.0, 1.0], [0.0, 0.0, 1.0]];
    let back = [[-1.0, 0.0, 1.0], [0.0, -1.0, 1.0]];
    for (solid, tip, rise) in [(&slab, (10.0, 0.0), across), (&block, (7.0, 7.0), back)] {
        for s in [1e-3, 1.0] {
            let what = format!("{tip:?}, {s} m edges");
            let needle = parallelepiped(needle(tip.0, tip.1, s, rise));
            let joined = union(solid, &needle, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let body = &joined.body().unwrap().body;
            let at = |v| body.vertex_points().find(|&(k, _)| k == v).unwrap().1;
            let long = |e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                at(a).distance(at(b))
            };
            let short = body
                .edges()
                .map(|(e, _)| e)
                .min_by(|&a, &b| long(a).total_cmp(&long(b)))
                .unwrap();
            let report = topo::clearance::embedded(
                &body.geometric(),
                topo::edge_faces(body, short).to_vec(),
                Band::linear(tol).unwrap(),
                topo::clearance::Budgets {
                    max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            );
            assert!(
                matches!(report.verdict, topo::clearance::Embedding::Embedded),
                "{what}: {report:?}"
            );
            assert_eq!(report.receipt.splits, 0, "{what}: {report:?}");
        }
    }
}

/// Delta 2's coplanar lump, at a pierce: a wedge whose corner sits on
/// the block's top, its bottom holding a 1 mm edge on that face and
/// tilting `500·ε` over 10 m. The normals agree at the 1 mm arm, which
/// only proposes coplanar: the long bound reads In at its far vertex,
/// so the sector is not lumped, and every op answers. (Lumped, the
/// bottom went to the carrier ladder, which found the planes definitely
/// apart and refused as a kernel invariant.) The ∩ and the − keep a
/// seam along the 1 mm edge between faces `dip/10` radians apart: its
/// wedge is levered at the faces' 10 m, a corner, so it rests as their
/// `Intersection`.
#[test]
fn a_sector_parallel_at_a_short_arm_is_coplanar_only_if_its_bounds_read_on() {
    let tol = Tol::witness();
    let dip = DIP * tol.eps();
    let block = common::finished(
        "block",
        common::brick::<f64>((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol),
        tol,
    );
    let e = [[10.0, 1.0, -dip], [0.2e-3, 1e-3, 0.0], [0.0, 0.0, 1e-3]];
    let corner = Vec3::new(5.0, 5.0, 0.0);
    let point = move |u, v, w| at(e, u, v, w) + corner;
    let wedge = common::finished("wedge", common::mapped_cube(point, tol), tol);
    let q = point(0.99, 0.5, 0.1 * dip / e[2][2]);
    let (overlap, corners) = wedge_sliver(e, dip / e[2][2], |v, u, w| point(u, v, w));
    answers(
        &block,
        &wedge,
        overlap,
        &corners,
        [q, Point3::new(15.0, 15.0, -10.0), point(0.5, 0.5, 0.5)],
        "tilted wedge",
    );
}

/// The embedding ask on the `∩` of
/// [`a_sector_parallel_at_a_short_arm_is_coplanar_only_if_its_bounds_read_on`]:
/// a sliver 10 m long and 1 mm wide whose top (a piece of the block's
/// `z = 0`) and bottom (the wedge's tilted face) share its 1 mm tip
/// edge and part at 5e-8 rad, so they are within ε of each other for
/// about 20 mm from it and 500ε apart at the far end.
///
/// **It reads `Embedded`.** The question levers the pair's departure
/// at how far the narrower face runs from what the two share
/// (`[topology.tiers]`), read from tier 3's verdict as the farthest
/// each face stands from the tip edge's line: both run the sliver's
/// 10 m from it. The two faces' summed sine there is 500ε, past the
/// band, so the pair is certified. The run is not the 20 mm over which
/// the faces stay within ε of each other: that stretch is a statement
/// about the pair's separation, not about either face, and reading it
/// as the lever is what
/// `the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous`
/// holds open. The verdict and the receipt are the ones the pair's
/// reach read before
/// `the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict`.
///
/// The reading pinned is the one that unit was built to: each face's
/// run the farthest it stands from what the pair shares, the two faces'
/// rates summed. `docs/DESIGN.md` `[topology.tiers]`, as since ruled,
/// reads the narrower face's run to where it first ends, times the sine
/// of the angle between the faces; unit `embed/near-run` turns this row
/// over.
///
/// Before `a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width`
/// it read `Budget(Pairs)` on the top against a long side wall, a face
/// 10 m long and at most 500ε tall that no presentation read. Every pair
/// that shares an edge here is now two flat faces parted at one's vertices,
/// so the walk ends in its first cells, and its pair counts are pinned:
/// they are the same at 1e-9, 1e-6 and 1e-12.
#[test]
fn the_sector_slivers_meet_is_certified_by_the_reach_lever_once_its_faces_are_read() {
    let tol = Tol::witness();
    let dip = DIP * tol.eps();
    let block = common::finished(
        "block",
        common::brick::<f64>((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol),
        tol,
    );
    let e = [[10.0, 1.0, -dip], [0.2e-3, 1e-3, 0.0], [0.0, 0.0, 1e-3]];
    let corner = Vec3::new(5.0, 5.0, 0.0);
    let point = move |u, v, w| at(e, u, v, w) + corner;
    let wedge = common::finished("wedge", common::mapped_cube(point, tol), tol);
    let meet = body_of(intersect(&block, &wedge, tol), "tilted wedge: ∩");
    let geometric = topo::geometric(&meet, tol).expect("the ∩ passes tier 3's local battery");
    let report = topo::clearance::embedded(
        &geometric,
        meet.faces().map(|(k, _)| k).collect(),
        Band::linear(tol).unwrap(),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    assert!(
        matches!(report.verdict, topo::clearance::Embedding::Embedded),
        "the sector's sliver reads Embedded at its faces' run: {report:?}"
    );
    let r = report.receipt;
    assert_eq!(
        (
            r.candidates,
            r.discharged,
            r.violated,
            r.within,
            r.refused,
            r.splits,
            r.certified
        ),
        (15, 15, 0, 0, 0, 0, 9),
        "the sector's sliver's receipt: {report:?}"
    );
}

/// Turns about an axis through the origin: the poses the sector
/// sliver's `∩` is asked in. Two of them (`z 1.1`, `(1,2,3) 0.9`) do not
/// build within two bands: the boolean escalates a wedge vertex in the
/// band of the block's top.
const SLIVER_POSES: [((f64, f64, f64), f64); 9] = [
    ((0.0, 0.0, 1.0), 0.0),
    ((0.0, 0.0, 1.0), 0.3),
    ((0.0, 0.0, 1.0), 1.1),
    ((1.0, 0.0, 0.0), 0.7),
    ((1.0, 2.0, 3.0), 0.9),
    ((0.0, 1.0, 0.0), 2.0),
    ((3.0, -1.0, 2.0), -1.3),
    ((1.0, 1.0, 0.0), 0.5),
    ((2.0, -3.0, 1.0), 2.5),
];

/// `p` turned by `th` about `ax` (Rodrigues).
fn turned(ax: (f64, f64, f64), th: f64, p: Point3<f64>) -> Point3<f64> {
    let n = (ax.0 * ax.0 + ax.1 * ax.1 + ax.2 * ax.2).sqrt();
    let k = Vec3::new(ax.0 / n, ax.1 / n, ax.2 / n);
    let v = Vec3::new(p.x, p.y, p.z);
    let (c, s) = (th.cos(), th.sin());
    let r = v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c));
    Point3::new(r.x, r.y, r.z)
}

/// The sector sliver's `∩` with its far end `depth` apart, turned by
/// `pose`, asked whole; `None` where it does not build by one of the three
/// escalations a pose may meet: a turned fixture's face whose rounded
/// corners are not decided on one plane (`geom_brep::NewellRead::PlaneResidual`, at a
/// fine ε), or the boolean escalating a wedge vertex in the band of the
/// block's top, or the result's merge reading the two faces' planes as
/// parallel in band (two bands deep, their tilt over the run is the
/// band's edge to a rounding). Any other failure fails the row.
fn sliver_asked<T>(
    pose: ((f64, f64, f64), f64),
    depth: f64,
) -> Option<topo::clearance::EmbeddingReport>
where
    T: geom_core::Decide
        + geom_core::Bounds
        + geom_core::CertifiedBounds
        + geom_core::Certifies
        + topo::AtRestPolicy<Finished = AtRestBody<T>>
        + topo::props::CertifiedPolicy
        + geom_brep::ScalarLanes,
{
    let tol = Tol::witness();
    let (ax, th) = pose;
    let lift = |p: Point3<f64>| turned(ax, th, p).map(T::from_f64);
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let block = common::finished(
            "block",
            common::mapped_cube(
                move |u, v, w| lift(Point3::new(20.0 * u, 20.0 * v, 20.0 * w - 20.0)),
                tol,
            ),
            tol,
        );
        let e = [[10.0, 1.0, -depth], [0.2e-3, 1e-3, 0.0], [0.0, 0.0, 1e-3]];
        let corner = Vec3::new(5.0, 5.0, 0.0);
        let wedge = common::finished(
            "wedge",
            common::mapped_cube(move |u, v, w| lift(at(e, u, v, w) + corner), tol),
            tol,
        );
        (block, wedge)
    }));
    let (block, wedge) = match built {
        Ok(operands) => operands,
        Err(panic) => {
            let text = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default();
            if text.contains(geom_brep::NewellRead::PlaneResidual.key()) {
                return None;
            }
            std::panic::resume_unwind(panic);
        }
    };
    let meet = match intersect(&block, &wedge, tol) {
        Ok(BooleanResult::Body(b)) => b.body.clone().into_body(),
        Ok(other) => panic!("the sliver's ∩ is a body: {other:?}"),
        Err(BooleanError::Escalated(..)) => return None,
        Err(BooleanError::Merge(merge))
            if matches!(
                merge.error(),
                topo::MergeCoplanarError::Escalated { diag, .. }
                    if diag.predicate == geom_brep::PlaneEqRead::Parallel.erased()
            ) =>
        {
            return None;
        }
        Err(other) => panic!("the sliver's ∩ builds or escalates: {other:?}"),
    };
    let geometric = topo::geometric(&meet, tol).expect("the ∩ passes tier 3's local battery");
    Some(topo::clearance::embedded(
        &geometric,
        meet.faces().map(|(k, _)| k).collect(),
        Band::linear(tol).unwrap(),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    ))
}

/// The sector sliver's `∩` (the row above) with its far end two bands
/// apart or a hair less: `19.9·ε`, `20·ε`, and `25·ε`. Its two faces
/// share the 1 mm tip edge and part at about `2e-9` rad over 10 m, so
/// beyond about half the run they stand inside the band of each other,
/// and the half of the narrower face the walk's first cut leaves off the
/// edge is never clear by distance. Read by the angle on the strip to
/// the edge (`injective::strip`), levered at the faces' 10 m, the sliver
/// is `Embedded` in every pose that builds, at both scalars. Which poses
/// build is pinned too (printed per depth and scalar): a pose that
/// stops building is a change to read, not a pose to drop.
#[test]
fn a_sector_sliver_two_bands_deep_is_certified_in_every_pose_that_builds() {
    let eps = Tol::witness().eps();
    for depth in [19.9, 20.0, 25.0] {
        for (scalar, ask) in [
            ("f64", sliver_asked::<f64> as fn(_, _) -> _),
            ("Interval", sliver_asked::<geom_core::Interval>),
        ] {
            let mut built = Vec::new();
            for (i, pose) in SLIVER_POSES.into_iter().enumerate() {
                let Some(report) = ask(pose, depth * eps) else {
                    continue;
                };
                built.push(i);
                assert!(
                    matches!(report.verdict, topo::clearance::Embedding::Embedded),
                    "the sliver {depth}ε deep in pose {pose:?} at {scalar} reads Embedded: {report:?}"
                );
            }
            println!("the sliver {depth}ε deep at {scalar}, ε = {eps:e}: poses {built:?} build");
            assert_eq!(
                built,
                sliver_poses_built(depth, scalar, eps),
                "the poses the sliver {depth}ε deep builds in at {scalar}, ε = {eps:e}"
            );
        }
    }
}

/// The poses of [`SLIVER_POSES`] (by index) the sliver `depth`·ε deep
/// builds in at `scalar` and `eps`, as measured at 1e-6, 1e-9 and the least:
/// within two bands the boolean escalates poses 2 and 4, and at the least ε
/// the merge escalates pose 8 at two bands; at a fine ε the
/// turned `Interval` fixtures past pose 1 (pose 2 at 25ε) do not decide
/// their faces' corners on one plane.
fn sliver_poses_built(depth: f64, scalar: &str, eps: f64) -> Vec<usize> {
    let fine_interval = scalar == "Interval" && eps < 1e-10;
    if depth == 20.0 && scalar == "f64" && eps == test_utils::least_eps() {
        return vec![0, 1, 3, 5, 6, 7];
    }
    match (depth > 20.0, fine_interval) {
        (false, false) => vec![0, 1, 3, 5, 6, 7, 8],
        (false, true) => vec![0, 1],
        (true, false) => (0..9).collect(),
        (true, true) => vec![0, 1, 2],
    }
}

/// The plane arm's lever, on a 10 m wedge resting at the origin on a
/// block's top (20 m square), its bottom tilted so the far end stands
/// `5·K·ε` below: `0.5·Kε` at a one-metre arm, in band there, and
/// `5·Kε` at the wedge's far end. The `Rest` door levers the tilt at the
/// pair's consumed extent (at least the wedge's 10 m), where it reads
/// two carriers, and contradicts the contact.
#[test]
fn a_declared_plane_tilt_is_read_across_the_faces() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let dip = 5.0 * band.escalate();
    let block = common::finished(
        "block",
        common::brick::<f64>((-10.0, 10.0), (-10.0, 10.0), (-20.0, 0.0), tol),
        tol,
    );
    let wedge = parallelepiped([[10.0, 0.0, -dip], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let (top, bottom) = (
        face_with_normal(&block, [0.0, 0.0, 1.0]),
        face_with_normal(&wedge, [0.0, 0.0, -1.0]),
    );
    let (ca, cb) = (
        face_carrier_desc(&block, top).unwrap(),
        face_carrier_desc(&wedge, bottom).unwrap(),
    );
    let metre = geom_brep::carrier_eq(&ca, &cb, &geom_brep::ConsumedExtent::arm(1.0), band);
    assert!(
        matches!(
            metre,
            Err(geom_brep::CarrierEqError::Escalated {
                rung: geom_brep::PlaneRung::Parallel,
                ..
            })
        ),
        "at a 1 m arm the tilt reads in band: {metre:?}"
    );
    let door = topo::boolean::rest_pair_verdict(&block, top, &wedge, bottom, band);
    assert!(
        matches!(
            door,
            Ok(topo::RestVerdict::Ruled(topo::RestRuling {
                row: topo::RestRow::TwoCarriers,
                by: Some(_),
            }))
        ),
        "the door reads the tilt across the faces and rules the pair two carriers: {door:?}"
    );
}

/// A 10 m × 1 m wedge whose bottom (`u·(10, 0, rise) + v·(0, 1, 0)`,
/// lifted `lift`) rests on the 20 m block top `z = 0`, with
/// the door's verdict on the pair. The pair's consumed extent is the
/// ball about the mean of the two faces' box centres, `(2.5, 0.25, 0)`,
/// out to the top's far corner: radius `√200 + |(2.5, 0.25)| ≈
/// 16.655 m`.
fn wedge_on_the_top(rise: f64, lift: f64) -> Result<topo::RestVerdict, topo::ContactRefusal> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let block = common::finished(
        "block",
        common::brick::<f64>((-10.0, 10.0), (-10.0, 10.0), (-20.0, 0.0), tol),
        tol,
    );
    let e = [[10.0, 0.0, rise], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let wedge = common::finished(
        "wedge",
        common::mapped_cube(
            move |u, v, w| at(e, u, v, w) + Vec3::new(0.0, 0.0, lift),
            tol,
        ),
        tol,
    );
    let (top, bottom) = (
        face_with_normal(&block, [0.0, 0.0, 1.0]),
        face_with_normal(&wedge, [0.0, 0.0, -1.0]),
    );
    topo::boolean::rest_pair_verdict(&block, top, &wedge, bottom, band)
}

/// The pair's consumed-extent radius ([`wedge_on_the_top`]).
const REACH: f64 = 16.655;

/// **An offset and a tilt each in band are two carriers where a corner
/// stands past the band.** The wedge's bottom stands `0.9·Kε` off the
/// top at the extent's centre (`x = 2.5`), and tilts so that the tilt
/// levered at the extent's radius reads another `0.9·Kε`: each in band,
/// and neither bridges their sum. The far corner stands
/// `0.9·Kε + 7.5 m·tilt ≈ 1.3·Kε` off, a known point of the wedge's face
/// past the band, so the door rules the pair two carriers there.
#[test]
fn a_declared_offset_and_tilt_each_in_band_are_two_carriers_at_a_corner_past_the_band() {
    let k = Band::linear(Tol::witness()).unwrap().escalate();
    let slope = 0.9 * k / REACH;
    let lift = 0.9 * k - 2.5 * slope;
    let far = lift + 10.0 * slope;
    assert!(far > 1.25 * k, "the far corner stands past the band: {far}");
    let door = wedge_on_the_top(10.0 * slope, lift);
    assert!(
        matches!(
            door,
            Ok(topo::RestVerdict::Ruled(topo::RestRuling {
                row: topo::RestRow::TwoCarriers,
                by: Some(_),
            }))
        ),
        "the far corner stands past the band: {door:?}"
    );
}

/// **A tilt in band escalates, and a tilt past it is two carriers.** The
/// wedge pivots on its near edge so its far corner stands `d` off the
/// top, for `d` across `0.3…1.5·Kε`. The door holds each face against
/// the other's plane over its own cover: the wedge's far corner, and the
/// top's corner as far the other side of the pivot, stand `d` off, the
/// farthest of either face's points. In band, so the pair escalates,
/// below `d = Kε`; past it, two carriers at a corner, above.
#[test]
fn a_wedge_sweep_bridges_then_escalates_then_contradicts() {
    let k = Band::linear(Tol::witness()).unwrap().escalate();
    for (d, expect) in [
        (0.3, "escalated"),
        (0.5, "escalated"),
        (0.75, "escalated"),
        (0.9, "escalated"),
        (1.1, "apart"),
        (1.5, "apart"),
    ] {
        let door = wedge_on_the_top(d * k, 0.0);
        let read = match door {
            Err(topo::ContactRefusal::Escalated { .. }) => "escalated",
            Ok(topo::RestVerdict::Ruled(topo::RestRuling {
                row: topo::RestRow::TwoCarriers,
                by: Some(_),
            })) => "apart",
            ref other => panic!("d = {d}·Kε: unexpected {other:?}"),
        };
        assert_eq!(read, expect, "d = {d}·Kε");
    }
}

/// The pierce germ line, read at the sector's reach: a wedge on the
/// block's top whose 1 mm edge lies on that face while its 10 m edge
/// RISES `500·ε` and its third edge descends into the block. The
/// bottom's transition sector meets the top at `dip/10` radians, which
/// the 1 mm arm reads as coplanar; the reach (10 m) reads the germ line.
/// `tool − block` is the sliver above the top, its seam along the 1 mm
/// edge a corner as the wedge row's is; `tool ∩ block` answers.
#[test]
fn a_pierce_germ_line_is_read_at_the_sectors_reach() {
    let tol = Tol::witness();
    let dip = DIP * tol.eps();
    let block = common::finished(
        "block",
        common::brick::<f64>((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol),
        tol,
    );
    let e = [[0.2e-3, 1e-3, 0.0], [10.0, 1.0, dip], [1e-4, 1e-4, -1e-3]];
    let corner = Vec3::new(5.0, 5.0, 0.0);
    let point = move |u, v, w| at(e, u, v, w) + corner;
    let tool = common::finished("tool", common::mapped_cube(point, tol), tol);
    let q = point(0.5, 0.99, 0.1 * dip / -e[2][2]);
    let cut = body_of(subtract(&tool, &block, tol), "tool − block");
    let (sliver, corners) = wedge_sliver(e, dip / -e[2][2], point);
    has_corners(&cut, &corners, "tool − block");
    let v = volume(&cut);
    assert!(
        (v - sliver).abs() <= VOLUME_DOOR_ERROR,
        "tool − block is the sliver: {v:e} vs {sliver:e}"
    );
    assert_eq!(
        contains(&cut, q),
        SolidContainment::In,
        "q, above the top, is in −"
    );
    let meet = body_of(intersect(&tool, &block, tol), "tool ∩ block");
    assert_eq!(contains(&meet, q), SolidContainment::Out, "q is not in ∩");
}

/// A near-coincidence at a vertex pair, which the classification does
/// not settle: a wedge on the block's CORNER whose 1 mm edge lies in the
/// top's plane (outside the face) and whose 10 m edge rises `500·ε`
/// over it. The pair of bottoms agrees at the 1 mm arm, which the glue
/// door did not glue, so the corner refuses there on that reading
/// (`Coincidence(CornerCrossing)`): an unglued Zero is no coplanar lump.
/// Read by its bounds instead, the pair is half a crossing, and
/// the vertex's germs came out odd (a kernel invariant). The same pose
/// under 1 m edges answers. Making the short pose answer is filed:
/// `work/splitdoor/a-vertex-pair-near-coincidence-refuses-where-its-long-edges-decide`.
#[test]
fn a_near_coincident_pair_at_a_corner_refuses_typed() {
    let tol = Tol::witness();
    let dip = DIP * tol.eps();
    let block = common::finished(
        "block",
        common::brick::<f64>((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol),
        tol,
    );
    let edges = |s: f64| {
        [
            [10.0, 1.0, dip],
            [-1e-3 * s, -0.2e-3 * s, 0.0],
            [1e-4 * s, 1e-4 * s, -1e-3 * s],
        ]
    };
    let short = parallelepiped(edges(1.0));
    for (what, r) in [
        ("∩", intersect(&short, &block, tol)),
        ("−", subtract(&short, &block, tol)),
        ("∪", union(&short, &block, tol)),
    ] {
        // The corner reads its faces parallel at the 1 mm arm for a pair
        // the glue door did not glue; at ε = 1e-6, where the 1 mm edges
        // are a thousand bands, an edge contact in band escalates first.
        let corner = matches!(
            r.as_ref().err().and_then(BooleanError::escalated),
            Some((
                topo::BooleanDecision::Coincidence(
                    topo::Coincide::CornerCrossing,
                    topo::DeclarationRead::Moot,
                ),
                diag,
            )) if diag.predicate == topo::FanRead::Parallel.erased()
                && diag.margin.rejected_sign() == Some(geom_core::Sign::Zero)
        );
        assert!(
            corner || (tol.eps() > 1e-9 && matches!(r, Err(BooleanError::Escalated(..)))),
            "{what}: the near-coincidence refuses at the corner's tilt, got {:?}",
            r.as_ref().err()
        );
    }

    let e = edges(1e3);
    let control = parallelepiped(e);
    let meet = body_of(intersect(&control, &block, tol), "control ∩");
    let cut = body_of(subtract(&control, &block, tol), "control −");
    let joined = body_of(union(&control, &block, tol), "control ∪");
    let (vt, vb, vm) = (volume(&control), volume(&block), volume(&meet));
    assert!(
        (vm + volume(&cut) - vt).abs() <= 1e-9 * vt,
        "control: ∩ and − partition the tool"
    );
    assert!(
        (volume(&joined) - (vb + vt - vm)).abs() <= 1e-9 * vb,
        "control: ∪ is block + tool − ∩"
    );
    let inside = at(e, 0.5, 0.1, 0.9);
    assert_eq!(
        contains(&meet, inside),
        SolidContainment::In,
        "control: ∩ holds a point in both"
    );
    assert_eq!(
        contains(&cut, inside),
        SolidContainment::Out,
        "control: − cuts it"
    );
    let outside = at(e, 0.01, 0.9, 0.1);
    assert_eq!(
        contains(&block, outside),
        SolidContainment::Out,
        "control: a point of the tool off the block"
    );
    assert_eq!(
        contains(&cut, outside),
        SolidContainment::In,
        "control: − keeps it"
    );
}

/// A dip inside the band is a real On: the far vertex stands within
/// the band of the face, so the edge lies on it to the tolerance, and
/// the pose is a touch. The needle and the slab share only boundary.
#[test]
fn a_dip_inside_the_band_still_reads_on() {
    let tol = Tol::witness();
    let dip = 0.5 * tol.eps();
    let slab = common::finished(
        "slab",
        common::brick::<f64>((-20.0, 20.0), (-20.0, 20.0), (-5.0, 0.0), tol),
        tol,
    );
    let e = [[10.0, 0.0, -dip], [0.0, 1e-3, 1e-3], [0.0, 0.0, 1e-3]];
    let tool = parallelepiped(e);
    let joined = body_of(union(&slab, &tool, tol), "∪");
    let expect = volume(&slab) + volume(&tool);
    assert!(
        (volume(&joined) - expect).abs() <= 1e-9 * expect,
        "∪ of a touch is the sum: {} vs {expect}",
        volume(&joined)
    );
    let cut = body_of(subtract(&slab, &tool, tol), "−");
    assert!(
        (volume(&cut) - volume(&slab)).abs() <= 1e-9 * volume(&slab),
        "− of a touch leaves the slab: {}",
        volume(&cut)
    );
}

/// The splitting twin: a line edge's class is its far vertex's side,
/// in metres, so the short-armed needle splits, and its below part is
/// the sliver: its corners, and its volume where the door resolves it.
#[test]
fn the_splitting_twin_reads_the_dipping_edge_at_its_far_vertex() {
    let tol = Tol::witness();
    let e = needle(10.0, 0.0, 1e-3, [[0.0, 1.0, 1.0], [0.0, 0.0, 1.0]]);
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Tol::witness(),
    );
    let r = split(&parallelepiped(e), &plane, tol).unwrap();
    let below = r.below.body().expect("a below part");
    has_corners(below, &needle_corners(e), "the below part");
    if sliver(e) >= RESOLVED_VOLUME {
        let v = volume(below);
        assert!(
            (v - sliver(e)).abs() <= VOLUME_DOOR_ERROR,
            "the below part is the sliver: {v} vs {}",
            sliver(e)
        );
    }
}
