//! **An edge that meets a face's boundary within the band's zero of its
//! plane crosses that plane there**, however far along itself the crossing
//! is placed ([`pierce_inside`]): the height it passes the boundary at, over
//! the sine of its slope, can put the crossing in the band's gap, which no
//! containment reading decides.
//!
//! Each body here places it there. In those at rest the touch is the one
//! finding, and its record clears the body. In the sunk ones the edges go on
//! into the material, and the touches' sides refuse.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Gated to the readings it checks: the pierce lane, the door it asks and
// the touch analysis that the crossing is left to.
test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/census",
    "crates/topo/src/contain.rs",
    "crates/topo/src/link.rs",
    "crates/topo/src/link",
];

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A block under `z = 0` and a wedge lying on it along one edge.
struct Pair {
    body: Body<f64>,
    /// The block's top, its corner at the profile's first point and its
    /// side from there to the second.
    top: FaceKey,
    corner: VertexKey,
    side: EdgeKey,
    /// The wedge's edge.
    edge: EdgeKey,
}

/// The block on `profile`, and the wedge whose edge passes the origin at the
/// height `over`, runs along `dir` a unit each way, and has its two faces
/// reach out along `reach`.
fn lying(profile: &[(f64, f64)], over: f64, dir: Vec3<f64>, reach: [Vec3<f64>; 2]) -> Pair {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let map = |x, y, z| Point3::new(x, y, z);
    let block = prism_ops(
        &mut body,
        profile,
        (-1.0, 0.0),
        map,
        FaceGeometry::Certified,
        tol,
    );
    let [b, c] = reach;
    let (b, c) = if dir.cross(b).dot(c) > 0.0 {
        (b, c)
    } else {
        (c, b)
    };
    let from = Point3::new(0.0, 0.0, over) - dir;
    let wedge = prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        |x, y, z| from + dir * (2.0 * x) + b * y + c * z,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    Pair {
        body,
        top: block.seed.face,
        corner: block.struts[0].vertex,
        side: block.sides[0].edge,
        edge: wedge.chain[0].edge,
    }
}

fn checked(body: &Body<f64>, records: &ContactRecords) -> Vec<ValidationError> {
    crate::validate_pseudomanifold(body, records, Tol::witness())
        .err()
        .unwrap_or_default()
}

/// What the census finds of `body` with every touch it finds unrecorded put
/// on record, and those touches.
fn recorded(body: &Body<f64>) -> (Vec<TouchSite>, Vec<ValidationError>) {
    let mut sites: Vec<TouchSite> = Vec::new();
    loop {
        let records: ContactRecords = (sites.iter())
            .map(|site| {
                let (x, y) = site.cells();
                crate::Cited::new(crate::Contact::of(x, y).unwrap(), crate::Cites::decided(0))
            })
            .collect();
        let found = checked(body, &records);
        let more: Vec<_> = (found.iter())
            .filter_map(|e| match e {
                ValidationError::UnrecordedContact { contact, .. } => TouchSite::of(contact),
                _ => None,
            })
            .collect();
        if more.is_empty() {
            return (sites, found);
        }
        sites.extend(more);
    }
}

/// Whether the crossing of `edge` and `face`'s plane is in the band of the
/// face's boundary: what the containment door refuses. `false` where the edge
/// does not cross the plane.
fn placed_in_band(body: &Body<f64>, face: FaceKey, edge: EdgeKey) -> bool {
    let geo = snapshot(body);
    let e = geo.edges.iter().find(|e| e.key == edge).unwrap();
    let f = geo.faces.iter().find(|f| f.key == face).unwrap();
    let r = [e.p0, e.p1].map(|p| geom::plane_offset(f.origin, f.normal, p));
    if r[0] * r[1] >= 0.0 {
        return false;
    }
    let t = pierce_span(e, f, r, band(), &mut Vec::<Indeterminate>::new());
    let q = e.p0 + e.dir.get() * (t.unwrap().unwrap() * e.len);
    let (face, normal) = f.plane();
    matches!(
        contfp(body, face, normal, q, band()),
        Err(ContainError::Escalated { .. })
    )
}

/// The heights the edge passes the boundary at, in ε: over it, on it and
/// under it.
const HEIGHTS: [f64; 3] = [0.2, 0.0, -0.2];

/// A slope that puts the crossing 4ε along from a height of 0.2ε.
const SIN: f64 = 0.05;

/// A direction that leaves `(x, y)`, a unit vector, downwards at [`SIN`].
fn down(x: f64, y: f64) -> Vec3<f64> {
    let cos = (1.0 - SIN * SIN).sqrt();
    Vec3::new(x * cos, y * cos, -SIN)
}

/// **An edge that passes a corner of the face clears on its record, whichever
/// side of it the corner is**: the block's corner against a wall's lower
/// edge, the wall standing outside it. Red where the placed crossing is asked
/// which cell holds it: at two of the three heights it stands 4ε off the
/// corner, and the census refuses in band.
#[test]
fn an_edge_past_a_corner_is_the_corners_touch() {
    let r = std::f64::consts::FRAC_1_SQRT_2;
    for height in HEIGHTS {
        let pair = lying(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            height * band().zero(),
            down(-r, r),
            [Vec3::new(-r, -r, 0.0), Vec3::new(0.0, 0.0, 1.0)],
        );
        let in_band = placed_in_band(&pair.body, pair.top, pair.edge);
        assert_eq!(in_band, height != 0.0, "{height}");
        let (sites, found) = recorded(&pair.body);
        assert_eq!(
            sites,
            [TouchSite::VertexOnEdge(pair.corner, pair.edge)],
            "{height}"
        );
        assert_eq!(found, [], "{height}");
    }
}

/// **So does one that crosses a side of the face**, with no corner near: a
/// ridge lying across the block's rim.
#[test]
fn an_edge_across_a_side_is_the_sides_touch() {
    for height in HEIGHTS {
        let pair = lying(
            &[(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)],
            height * band().zero(),
            down(0.0, -1.0),
            [Vec3::new(0.8, 0.0, 0.6), Vec3::new(-0.8, 0.0, 0.6)],
        );
        let in_band = placed_in_band(&pair.body, pair.top, pair.edge);
        assert_eq!(in_band, height != 0.0, "{height}");
        let (sites, found) = recorded(&pair.body);
        let [TouchSite::EdgeCross(a, b)] = sites[..] else {
            panic!("{height}: {sites:?}")
        };
        assert!(
            [(a, b), (b, a)].contains(&(pair.side, pair.edge)),
            "{height}: {sites:?}"
        );
        assert_eq!(found, [], "{height}");
    }
}

/// **A corner in the band's gap of the edge refuses on its own distance**,
/// 3ε·cos 30°, and not on how far along the edge the crossing is placed, 6ε.
#[test]
fn a_corner_in_the_gap_refuses_on_its_own_distance() {
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let (eps, cos) = (band().zero(), 0.75_f64.sqrt());
    let pair = lying(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        3.0 * eps,
        Vec3::new(-r * cos, r * cos, -0.5),
        [Vec3::new(-r, -r, 0.0), Vec3::new(0.0, 0.0, 1.0)],
    );
    assert!(placed_in_band(&pair.body, pair.top, pair.edge));
    let found = checked(&pair.body, &ContactRecords::default());
    let (edge, top) = (EntityId::Edge(pair.edge), EntityId::Face(pair.top));
    let margins: Vec<f64> = (found.iter())
        .filter_map(|e| match e {
            ValidationError::CensusEscalated { a, b, cause }
                if [(*a, *b), (*b, *a)].contains(&(edge, top)) =>
            {
                match cause.margin.diagnostic_f64_for_error_text() {
                    geom_core::ErrorTextReading::Value(m) => Some(m),
                    _ => None,
                }
            }
            _ => None,
        })
        .collect();
    assert!(!margins.is_empty(), "{found:?}");
    for m in margins {
        assert!((m.abs() - 3.0 * eps * cos).abs() < 0.01 * eps, "{found:?}");
    }
}

/// A prism under `z = 0` and a spike sunk in its top, point down. The
/// spike's three edges pass the top's corners, or cross its sides, so near
/// them that each one's crossing is placed in the band's gap. No vertex of
/// either is near the other's boundary but those corners, on those edges.
fn spiked(depth: f64, at_sides: bool) -> (Body<f64>, FaceKey, [EdgeKey; 3]) {
    let tol = Tol::witness();
    let eps = band().zero();
    let tri = [(0.0, 0.0), (1.1, 0.0), (0.3, 0.9)];
    let centre = (1.4 / 3.0, 0.3);
    let apex = Point3::new(centre.0, centre.1, -depth);
    let through = [0, 1, 2].map(|i| {
        let (p, q): ((f64, f64), (f64, f64)) = (tri[i], tri[(i + 1) % 3]);
        let t = if at_sides { 0.4 } else { 0.0 };
        let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
        let run = (x - centre.0).hypot(y - centre.1);
        // The crossing 4ε off, or as far as a height in the zero puts it.
        let over = (4.0 * depth / run).min(0.9) * eps;
        Point3::new(x, y, if i == 1 { -over } else { over })
    });
    let mut body = Body::<f64>::new();
    let prism = prism_ops(
        &mut body,
        &tri,
        (-1.5 * depth, 0.0),
        |x, y, z| Point3::new(x, y, z),
        FaceGeometry::Certified,
        tol,
    );
    // A level of the spike: its corners on the three lines through the apex.
    let at = |x: f64, y: f64, z: f64| {
        let p = through.iter().find(|p| p.x == x && p.y == y).unwrap();
        let level = if z == 0.0 { -0.5 * depth } else { depth };
        apex + (*p - apex) * ((level - apex.z) / (p.z - apex.z))
    };
    let spike = prism_ops(
        &mut body,
        &through.map(|p| (p.x, p.y)),
        (0.0, 1.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    let edges = [0, 1, 2].map(|i| spike.struts[i].edge);
    (body, prism.seed.face, edges)
}

/// Every crossing that [`placed_in_band`] finds between two solids.
fn crossings_in_band(body: &Body<f64>) -> usize {
    let geo = snapshot(body);
    let solid = |id| census_entity_solid(body, id);
    (geo.edges.iter())
        .flat_map(|e| geo.faces.iter().map(move |f| (e.key, f.key)))
        .filter(|&(e, f)| solid(EntityId::Edge(e)) != solid(EntityId::Face(f)))
        .filter(|&(e, f)| placed_in_band(body, f, e))
        .count()
}

/// `body`, sunk, refuses as an interference with every touch on record, and
/// leaves no reading in band.
fn refuses_sunk(body: &Body<f64>, what: &str) {
    let (sites, found) = recorded(body);
    assert!(!sites.is_empty(), "{what}");
    assert!(
        (found.iter()).any(|e| census_interference_solids(body, e).is_some()),
        "{what}: {found:?}"
    );
    assert!(
        !(found.iter()).any(|e| matches!(e, ValidationError::CensusEscalated { .. })),
        "{what}: {found:?}"
    );
}

/// **A body sunk past the boundary refuses**, with every touch on record: a
/// crossing left to its touch hides no overlap.
#[test]
fn a_spike_sunk_through_the_boundary_refuses() {
    for depth in [0.2, 0.02] {
        for at_sides in [false, true] {
            let what = format!("{depth} deep, at sides {at_sides}");
            let (body, top, edges) = spiked(depth, at_sides);
            for edge in edges {
                assert!(placed_in_band(&body, top, edge), "{what}");
            }
            refuses_sunk(&body, &what);
        }
    }
}

/// **So does a pair that no vertex inside tells**: one bar through another,
/// touching at edges alone, so that the touches' sides are all that refuses
/// it. Two edges of the first pass the second's sharp edges 0.9ε inside them
/// or outside, and so cross the two faces there 4.5ε on. The sharp edges cross
/// the first's faces 1.3ε from its edges.
#[test]
fn a_bar_through_a_bar_refuses_on_its_touches() {
    let tol = Tol::witness();
    for off in [0.9, -0.9] {
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)],
            (-12.0, 12.0),
            |y, z, x| Point3::new(x, y, z),
            FaceGeometry::Certified,
            tol,
        );
        let corner = 1.0 + off * band().zero();
        prism_ops(
            &mut body,
            &[(5.0, 0.0), (0.0, corner), (-5.0, 0.0), (0.0, -corner)],
            (-5.0, 5.0),
            |x, y, z| Point3::new(x, y, z),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        assert_eq!(crossings_in_band(&body), 8, "{off}");
        refuses_sunk(&body, &format!("{off}"));
    }
}
