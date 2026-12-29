//! Rows of [`parted_by_a_wall`]: a bar whose ridge crosses a brick's rim, and
//! two tall blocks side by side.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, brick, describe_as_intersections, prism_ops};

/// Opens upward from its ridge.
const WEDGE: [(f64, f64); 3] = [(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)];

/// A block with a groove along its top, whose bottom is the edge: its two
/// faces there open upward as [`WEDGE`]'s do, and the block is under them.
const GROOVE: [(f64, f64); 7] = [
    (0.0, 0.0),
    (-0.1, 0.15),
    (-0.3, 0.15),
    (-0.3, -0.3),
    (0.3, -0.3),
    (0.3, 0.15),
    (0.1, 0.15),
];

/// The unit cube and a bar of `section`, whose first corner's edge runs from
/// `x = from`, at `high` over the cube's top, out over the side `x = 0` to
/// `x = −0.3`, at `far` over it; with that edge and the rim it crosses.
fn over_the_rim(
    section: &[(f64, f64)],
    (from, high): (f64, f64),
    far: f64,
) -> (Body<f64>, (EdgeKey, EdgeKey)) {
    let unit = (0.0, 1.0);
    let mut body = brick::<f64>(unit, unit, unit, Tol::witness());
    let start = Point3::new(from, 0.5, 1.0 + high);
    let end = Point3::new(-0.3, 0.5, 1.0 + far);
    let along = (end - start).normalize();
    let level = Vec3::new(0.0, 0.0, 1.0).cross(along).normalize();
    let up = along.cross(level);
    prism_ops(
        &mut body,
        section,
        (0.0, (end - start).norm()),
        |u, v, w| start + level * u + up * v + along * w,
        FaceGeometry::Certified,
        Tol::witness(),
    );
    describe_as_intersections(&mut body, Tol::witness());
    let edge = |p: Point3<f64>, q: Point3<f64>| {
        let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-13;
        line_edges(&body)
            .into_iter()
            .find(|e| near(e.p0, p) && near(e.p1, q) || near(e.p0, q) && near(e.p1, p))
            .unwrap()
            .key
    };
    let rim = edge(Point3::new(0.0, 0.0, 1.0), Point3::new(0.0, 1.0, 1.0));
    let edges = (edge(start, end), rim);
    (body, edges)
}

/// What the wall reading says of two edges' faces.
fn wall_between(
    body: &Body<f64>,
    geo: &Geo<f64>,
    (a, b): (EdgeKey, EdgeKey),
    band: Band,
) -> TouchSides {
    let (a, b) = (geo.line_edge(a).unwrap(), geo.line_edge(b).unwrap());
    let sides = (TouchPart::Edge(a), TouchPart::Edge(b));
    parted_by_a_wall(body, geo, sides, ee_cross_point(a, b), band)
}

/// What the wall reading says of the crossing, and what the touch does.
fn read((body, (a, b)): &(Body<f64>, (EdgeKey, EdgeKey))) -> (TouchSides, TouchSides) {
    let band = Band::linear(Tol::witness()).unwrap();
    let geo = snapshot(body);
    let site = TouchSite::EdgeCross(*a, *b);
    (
        wall_between(body, &geo, (*a, *b), band),
        site.verdict(body, &geo, &Ties::default(), band),
    )
}

/// **A ridge that ends near the rim it crosses rests on the top it is in the
/// zero band of**, however near: its end is half a zero band under the cube's
/// top, and it rises over the side. Red, unread, where the touch is read by
/// its links alone, whose rays carry the ridge on past its end and through the
/// top.
#[test]
fn a_ridge_that_ends_beside_the_rim_rests() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for from in [12.0, 50.0, 1e3, 1e5] {
        for rise in [0.0, 1e-3, 1e-2] {
            // Where the ridge meets the rim at all, within half a zero.
            if from * rise / 0.3 > 1.0 {
                continue;
            }
            let (wall, touch) = read(&over_the_rim(&WEDGE, (from * zero, -0.5 * zero), rise));
            assert!(wall.is_rest(), "{from} zeros in, rising {rise}: {wall:?}");
            assert!(touch.is_rest(), "{from} zeros in, rising {rise}: {touch:?}");
        }
    }
}

/// **No depth past the zero band is a rest**: the ridge's end in the band's
/// gap under the top, and well under it. Red where the wall is read over less
/// than the whole of each face.
#[test]
fn a_ridge_that_ends_deeper_is_no_rest() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for from in [12.0, 50.0, 1e3] {
        for deep in [1.5, 3.0, 10f64.sqrt(), 20.0, 1e3] {
            let under = (from * zero, -deep * zero);
            let (wall, touch) = read(&over_the_rim(&WEDGE, under, 1e-2));
            assert!(!wall.is_rest(), "{from} zeros in, {deep} deep: {wall:?}");
            // The rim itself is met in band at most: at the ridge's height
            // there.
            if deep > 2.0 {
                assert!(!touch.is_rest(), "{from} zeros in, {deep} deep: {touch:?}");
            }
        }
    }
}

/// **Two faces in front of a wall do not say where their material is**: a
/// groove's bottom crosses the rim with both its faces over the top, and the
/// block it is cut in is under them, inside the cube. Red where the wedge about the edge is
/// not asked.
#[test]
fn a_groove_over_the_rim_is_no_rest() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for from in [50.0 * zero, 0.2] {
        let (wall, touch) = read(&over_the_rim(&GROOVE, (from, 0.0), 0.0));
        assert!(!wall.is_rest(), "from {from}: {wall:?}");
        assert!(!touch.is_rest(), "from {from}: {touch:?}");
    }
}

/// Prisms 20 tall over `sections`, each a solid of its own.
fn beside_each_other(sections: &[&[(f64, f64)]]) -> Body<f64> {
    let mut body = Body::<f64>::new();
    for section in sections {
        let mut block = Body::<f64>::new();
        prism_ops(
            &mut block,
            section,
            (0.0, 20.0),
            Point3::new,
            FaceGeometry::Certified,
            Tol::witness(),
        );
        describe_as_intersections(&mut block, Tol::witness());
        crate::instance::graft_disjoint(&mut body, &block).unwrap();
    }
    body
}

/// The first of two blocks side by side, its touching side on `x = 0` and
/// 0.5 wide, starting `before` ahead of the seam's foot.
fn first(before: f64) -> [(f64, f64); 4] {
    [(-0.5, -before), (0.0, -before), (0.0, 0.5), (-0.5, 0.5)]
}

/// The second, its side leaning by `lean` into the first at its far end.
fn second(lean: f64) -> [(f64, f64); 4] {
    [(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (-lean, 0.5)]
}

/// The two.
fn side_by_side(before: f64, lean: f64) -> Body<f64> {
    beside_each_other(&[&first(before), &second(lean)])
}

/// The line edges of `body` up the seam's foot.
fn up_the_foot(geo: &Geo<f64>) -> Vec<&EdgeGeo<f64>> {
    let near = |p: Point3<f64>| p.x.abs() < 1e-12 && p.y.abs() < 1e-12;
    let edges = geo.edges.iter();
    edges.filter(|e| near(e.p0) && near(e.p1)).collect()
}

/// What tier 3′ finds of the sides of the two blocks' edges up the foot.
fn foot_sides(lean: f64) -> Option<ValidationError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let body = side_by_side(0.0, lean);
    let geo = snapshot(&body);
    let edges = up_the_foot(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    ee_overlap_sides(&body, &geo, (a, b), (0.0, a.len), band)
}

/// What the second block's edge reads of the first's side that it lies in.
fn side_beside_the_foot(lean: f64) -> TouchSides {
    let band = Band::linear(Tol::witness()).unwrap();
    let body = side_by_side(0.5, lean);
    let geo = snapshot(&body);
    let edges = up_the_foot(&geo);
    let [edge] = edges[..] else {
        panic!("one edge: {}", edges.len())
    };
    let mut faces = geo.faces.iter().filter(|f| {
        let on_side = |p: &Point3<f64>| p.x.abs() < 1e-12;
        f.normal.x > 0.5 && f.boundary.iter().all(|v| on_side(&geo.vmap[v]))
    });
    let side = faces.find(|f| ![edge.f_plus, edge.f_minus].contains(&f.key));
    let p = Point3::new(0.0, 0.0, 10.0);
    edge_in_face_sides(&body, &geo, edge, side.unwrap().key, p, band)
}

/// **Two tall blocks whose narrow sides lean within the zero band as far as
/// they run rest on each other**, along the edges they share and where one's
/// edge lies in the other's side. Red where the sides are read by their
/// directions at the seam's length alone, over which the lean is 40 times as
/// far.
#[test]
fn a_narrow_side_that_leans_within_the_band_rests_up_a_tall_seam() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for lean in [0.0, 0.1, 0.3, 0.5, 0.9] {
        let sides = foot_sides(lean * zero);
        assert_eq!(sides, None, "{lean} zeros");
        let side = side_beside_the_foot(lean * zero);
        assert!(side.is_rest(), "{lean} zeros, in the side: {side:?}");
    }
}

/// **No lean past the zero band rests**: the second block's far corner in the
/// band's gap within the first, and past it. Red where a wall is taken to part
/// two faces that it does not part over the whole of them.
#[test]
fn a_narrow_side_that_leans_past_the_band_is_no_rest() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for lean in [1.5, 3.0, 9.0, 11.0, 20.0, 1e3, 1e5] {
        assert!(foot_sides(lean * zero).is_some(), "{lean} zeros");
        let side = side_beside_the_foot(lean * zero);
        assert!(!side.is_rest(), "{lean} zeros, in the side: {side:?}");
    }
}

/// **A wall answers for the materials beside its edges, and for nothing else
/// of the two solids**: the second block's sides rest at the foot, and an arm
/// of it that comes over the first's end and down into it is found by the
/// arm's own pairs. Red where the foot's rest answers for the two solids.
#[test]
fn an_arm_that_reaches_round_the_wall_is_found_by_its_own_pairs() {
    let band = Band::linear(Tol::witness()).unwrap();
    let arm = [
        (0.0, 0.0),
        (0.5, 0.0),
        (0.5, 0.8),
        (-0.3, 0.8),
        (-0.3, 0.25),
        (-0.1, 0.25),
        (-0.1, 0.6),
        (-0.9 * band.zero(), 0.6),
    ];
    let body = beside_each_other(&[&first(0.0), &arm]);
    let (sides, crossing) = foot_and_census(&body);
    assert_eq!(sides, None, "the foot rests");
    assert!(crossing, "the arm is in the first block");
}

/// **A third solid through the same place is found by its own pairs**, the
/// two that a wall parts resting at the foot still.
#[test]
fn a_third_solid_through_the_seam_is_found_by_its_own_pairs() {
    let band = Band::linear(Tol::witness()).unwrap();
    let third = [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)];
    let body = beside_each_other(&[&first(0.0), &second(0.9 * band.zero()), &third]);
    let (sides, crossing) = foot_and_census(&body);
    assert_eq!(sides, None, "the foot rests");
    assert!(crossing, "the third is in both");
}

/// What tier 3′ finds of the sides up the foot, and whether the census, with
/// every contact it asks for recorded, finds the solids in one another.
fn foot_and_census(body: &Body<f64>) -> (Option<ValidationError>, bool) {
    let band = Band::linear(Tol::witness()).unwrap();
    let geo = snapshot(body);
    let edges = up_the_foot(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    let sides = ee_overlap_sides(body, &geo, (a, b), (0.0, a.len), band);
    let said = crate::validate_pseudomanifold(body, &ContactRecords::default(), Tol::witness());
    let crossing = said.unwrap_err().iter().any(|e| {
        matches!(
            e,
            ValidationError::InstanceInterference { .. }
                | ValidationError::TouchInterference { .. }
                | ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeFacePierce { .. },
                    ..
                }
        )
    });
    (sides, crossing)
}
