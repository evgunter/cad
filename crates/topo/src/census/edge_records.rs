//! **A record that names an edge is a meeting read for its sides** (C2),
//! as one of a vertex on a face or on a vertex is: pairs of bodies whose
//! every meeting is on record, and that no vertex tells apart, so nothing
//! but the reading at the records does.
//!
//! In each sunk pair one body passes through the other, touched only at
//! edges: no vertex of either is inside the other, neither lies in the
//! other's box, and no edge pierces a face. Each resting pair has the same
//! kinds of record, and clears.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Gated to the readings it checks: the census and the touch analysis.
test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/census/",
    "crates/topo/src/link.rs",
    "crates/topo/src/link/",
];

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};

type Section<'a> = &'a [(f64, f64)];

/// A diamond of half-width 1.
const DIAMOND: Section<'static> = &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
const SQUARE: Section<'static> = &[(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];

/// Which way a bar runs, its section in the two axes after it.
#[derive(Clone, Copy, Debug)]
enum Along {
    X,
    Y,
    Z,
}

/// A bar of `section` over `[from, to]` of its axis, moved by `by`.
#[derive(Clone, Copy)]
struct Bar<'a>(Along, Section<'a>, (f64, f64), [f64; 3]);

/// The two bars in one body, turned out of the axes where asked.
fn pair(bars: [Bar<'_>; 2], turned: bool) -> Body<f64> {
    built(bars, move |[x, y, z]| {
        if !turned {
            return Point3::new(x, y, z);
        }
        let ((s, c), (t, d)) = (0.7_f64.sin_cos(), 2.1_f64.sin_cos());
        let (x, z) = (c * x - s * z, s * x + c * z);
        Point3::new(x, d * y - t * z, t * y + d * z)
    })
}

/// The two bars in one body, its points moved by `at`.
fn built(bars: [Bar<'_>; 2], at: impl Fn([f64; 3]) -> Point3<f64>) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    for Bar(along, section, ends, by) in bars {
        prism_ops(
            &mut body,
            section,
            ends,
            |u, v, w| {
                let p = match along {
                    Along::X => [w, u, v],
                    Along::Y => [v, w, u],
                    Along::Z => [u, v, w],
                };
                at([p[0] + by[0], p[1] + by[1], p[2] + by[2]])
            },
            FaceGeometry::Certified,
            tol,
        );
    }
    describe_as_intersections(&mut body, tol);
    body
}

fn checked(body: &Body<f64>, records: &ContactRecords) -> Vec<ValidationError> {
    crate::validate_pseudomanifold(body, records, Tol::witness())
        .err()
        .unwrap_or_default()
}

fn record(site: TouchSite) -> crate::Cited<crate::Contact> {
    let (x, y) = site.cells();
    crate::Cited::new(crate::Contact::of(x, y).unwrap(), crate::Cites::decided(0))
}

/// Every touch the census finds unrecorded in `body`, put on record until
/// it finds no more.
fn all_on_record(body: &Body<f64>) -> (Vec<TouchSite>, ContactRecords) {
    let mut sites = Vec::new();
    loop {
        let records: ContactRecords = sites.iter().copied().map(record).collect();
        let more: Vec<_> = checked(body, &records)
            .iter()
            .filter_map(|e| match e {
                ValidationError::UnrecordedContact { contact, .. } => TouchSite::of(contact),
                _ => None,
            })
            .collect();
        if more.is_empty() {
            return (sites, records);
        }
        sites.extend(more);
    }
}

/// How many touches of each kind: a vertex on an edge, two edges that
/// cross, two that overlap, an edge in a face, and any other.
fn kinds(sites: &[TouchSite]) -> [usize; 5] {
    let mut n = [0; 5];
    for site in sites {
        n[match site {
            TouchSite::VertexOnEdge(..) => 0,
            TouchSite::EdgeCross(..) => 1,
            TouchSite::EdgeEdge(..) => 2,
            TouchSite::EdgeInFace(..) => 3,
            TouchSite::VertexVertex(..)
            | TouchSite::VertexOnFace(..)
            | TouchSite::EdgeAtFace(..) => 4,
        }] += 1;
    }
    n
}

/// Each sunk pair, with its touches by kind ([`kinds`]). The last has an
/// overlap, whose sides pass 5 reads too.
fn sunk() -> Vec<(&'static str, [Bar<'static>; 2], [usize; 5])> {
    use Along::{X, Z};
    let still = [0.0; 3];
    let long = (-5.0, 5.0);
    vec![
        (
            "two diamond bars crossed, each edge of one through an edge of the other",
            [Bar(X, DIAMOND, long, still), Bar(Z, DIAMOND, long, still)],
            [0, 6, 0, 0, 0],
        ),
        (
            "the same, one bar ending at an edge of the other",
            [
                Bar(X, DIAMOND, (-1.0, 5.0), still),
                Bar(Z, DIAMOND, long, still),
            ],
            [2, 4, 0, 1, 0],
        ),
        (
            "a blade through a slab, inscribed in its section",
            [
                Bar(X, SQUARE, (-1.0, 1.0), still),
                Bar(X, &[(1.0, 0.25), (-1.0, 0.5), (0.0, -1.0)], long, still),
            ],
            [0, 6, 0, 3, 0],
        ),
        (
            "a blade through a slab, one edge along the slab's",
            [
                Bar(X, SQUARE, (-1.0, 1.0), still),
                Bar(X, &[(1.0, 0.25), (-1.0, 1.0), (0.0, -1.0)], long, still),
            ],
            [2, 4, 1, 2, 0],
        ),
    ]
}

/// Each resting pair, with its touches by kind.
fn resting() -> Vec<(&'static str, [Bar<'static>; 2], [usize; 5])> {
    use Along::{X, Y};
    let long = (-5.0, 5.0);
    let lower = Bar(X, DIAMOND, long, [0.0; 3]);
    let over = [0.0, 0.0, 2.0];
    vec![
        (
            "one ridge across another",
            [lower, Bar(Y, DIAMOND, long, over)],
            [0, 1, 0, 0, 0],
        ),
        (
            "a bar's corner on a ridge",
            [lower, Bar(Y, DIAMOND, (0.0, 5.0), over)],
            [1, 0, 0, 0, 0],
        ),
        (
            "one ridge along another",
            [lower, Bar(X, DIAMOND, (-2.0, 7.0), over)],
            [2, 0, 1, 0, 0],
        ),
        (
            "a ridge across a slab's top",
            [Bar(X, SQUARE, long, [0.0; 3]), Bar(Y, DIAMOND, long, over)],
            [0, 2, 0, 1, 0],
        ),
    ]
}

/// **A sunk pair refuses on its records' sides alone**, and every one of
/// its touches reads a crossing. Red where the gate leaves the kinds that
/// name an edge out of what it reads: each pair with no overlap then
/// clears unread. (An overlap's sides pass 5 reads, recorded or not.)
#[test]
fn a_pair_sunk_at_its_recorded_edges_refuses() {
    let band = Band::linear(Tol::witness()).unwrap();
    for (what, bars, want) in sunk() {
        for turned in [false, true] {
            let body = pair(bars, turned);
            let (sites, records) = all_on_record(&body);
            assert_eq!(kinds(&sites), want, "{what}, turned {turned}: {sites:?}");
            let geo = snapshot(&body);
            let declared = Declared::index(&geo, &records);
            let ties = Ties::of(&declared, &[]);
            for site in sites {
                let read = site.verdict(&body, &geo, &ties, band);
                assert_eq!(read, TouchSides::Crossing, "{what}: {site:?}");
            }
            let found = checked(&body, &records);
            let wedges =
                |e: &ValidationError| matches!(e, ValidationError::CoincidentWedgesOverlap { .. });
            let refused = !found.is_empty()
                && (found.iter())
                    .all(|e| wedges(e) || matches!(e, ValidationError::TouchInterference { .. }))
                && found.iter().any(wedges) == (want[2] > 0);
            assert!(refused, "{what}, turned {turned}: {found:?}");
        }
    }
}

/// **A pair at rest with the same kinds on record clears.**
#[test]
fn a_pair_resting_at_its_recorded_edges_clears() {
    for (what, bars, want) in resting() {
        for turned in [false, true] {
            let body = pair(bars, turned);
            let (sites, records) = all_on_record(&body);
            assert_eq!(kinds(&sites), want, "{what}, turned {turned}: {sites:?}");
            assert_eq!(checked(&body, &records), [], "{what}, turned {turned}");
        }
    }
}

/// **A stale record ties nothing**, whatever its kind: beside a rest on
/// record it is one finding, its own, and no touch is read at its cells.
#[test]
fn a_stale_edge_record_is_one_finding() {
    use Along::{X, Y};
    let over = [0.0, 0.0, 2.0];
    let bars = [
        Bar(X, DIAMOND, (-5.0, 5.0), [0.0; 3]),
        Bar(Y, DIAMOND, (0.0, 5.0), over),
    ];
    let body = pair(bars, false);
    let (sites, records) = all_on_record(&body);
    let [TouchSite::VertexOnEdge(corner, ridge)] = sites[..] else {
        panic!("{sites:?}")
    };
    let geo = snapshot(&body);
    let solid = |id| census_entity_solid(&body, id);
    let lower = solid(EntityId::Edge(ridge));
    let edges = geo.edges.iter().map(|e| e.key);
    // The upper bar's far end, along the ridge, and its two upper sides,
    // whose planes the ridge crosses away from them.
    let faces = (geo.faces.iter())
        .filter(|f| !f.boundary.contains(&corner))
        .map(|f| f.key);
    let far: Vec<EdgeKey> = edges
        .clone()
        .filter(|&e| e != ridge && solid(EntityId::Edge(e)) == lower)
        .collect();
    let upper: Vec<EdgeKey> = edges
        .filter(|&e| solid(EntityId::Edge(e)) != lower)
        .collect();
    let stale = (far.iter().map(|&e| TouchSite::VertexOnEdge(corner, e)))
        .chain(upper.iter().map(|&e| TouchSite::EdgeCross(ridge, e)))
        .chain(
            faces
                .filter(|&f| solid(EntityId::Face(f)) != lower)
                .map(|f| TouchSite::EdgeInFace(ridge, f)),
        );
    for site in stale {
        let mut with = records.clone();
        with.extend([record(site)]);
        let declaration = record(site).record.kind().stale();
        assert_eq!(
            checked(&body, &with),
            [ValidationError::StaleContactDeclaration { declaration }],
            "{site:?}"
        );
    }
}
