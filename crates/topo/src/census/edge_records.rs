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
    "crates/topo/src/census",
    "crates/topo/src/link.rs",
    "crates/topo/src/link",
];

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use test_utils::fuzz;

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
            let refused = if want[2] == 0 {
                matches!(found[..], [ValidationError::TouchInterference { .. }])
            } else {
                matches!(found[..], [ValidationError::CoincidentWedgesOverlap { .. }])
            };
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
    // The far end of the upper bar, the one of its faces along the ridge.
    let line = geo.edges.iter().find(|e| e.key == ridge).unwrap().dir.get();
    let faces = (geo.faces.iter())
        .filter(|f| f.normal.dot(line).abs() < 0.1 && !f.boundary.contains(&corner))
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

/// One drawn sunk pair: a slab and a blade inscribed in its section, or two
/// crossed bars, under a drawn affine map; sizes from `small` up.
fn drawn(rng: &mut fuzz::Rng, small: f64) -> (Body<f64>, String) {
    use Along::{X, Z};
    let len = |rng: &mut fuzz::Rng| rng.log_uniform(small, 1.0);
    let map: Vec<Vec3<f64>> = loop {
        let m: Vec<_> = (0..3)
            .map(|_| {
                Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                )
                .normalize()
            })
            .collect();
        if m[0].cross(m[1]).dot(m[2]) > 0.2 {
            break m;
        }
    };
    let (a, b, c) = (len(rng), len(rng), len(rng));
    let ends =
        |rng: &mut fuzz::Rng, past: f64| (-past - rng.range(0.1, 5.0), past + rng.range(0.1, 5.0));
    let (what, section, over, bars_of): (_, Vec<(f64, f64)>, Vec<(f64, f64)>, _);
    if rng.below(2) == 0 {
        // Crossed: `y` reaches `a` in both, `z` reaches `b`, `x` reaches `c`.
        what = "crossed";
        section = vec![(a, 0.0), (0.0, b), (-a, 0.0), (0.0, -b)];
        over = vec![(c, 0.0), (0.0, a), (-c, 0.0), (0.0, -a)];
        bars_of = (X, ends(rng, c), Z, ends(rng, b));
    } else {
        what = "blade";
        let on = |rng: &mut fuzz::Rng| rng.range(-0.9, 0.9);
        section = vec![(a, -b), (a, b), (-a, b), (-a, -b)];
        let mut p = vec![
            (a, b * on(rng)),
            (a * on(rng), b),
            (-a, b * on(rng)),
            (a * on(rng), -b),
        ];
        if rng.below(2) == 0 {
            p.remove(rng.below(4));
        }
        over = p;
        bars_of = (X, (-c, c), X, ends(rng, c));
    }
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let jitter = |rng: &mut fuzz::Rng, (x, y): (f64, f64)| {
        let r = (x * x + y * y).sqrt();
        let d = rng.range(-0.97, 0.97) * eps / r;
        (x + d * x, y + d * y)
    };
    let over: Vec<(f64, f64)> = over.into_iter().map(|p| jitter(rng, p)).collect();
    let said = format!("{what} a={a:e} b={b:e} c={c:e} {bars_of:?} {over:?} {map:?}");
    let body = built(
        [
            Bar(bars_of.0, &section, bars_of.1, [0.0; 3]),
            Bar(bars_of.2, &over, bars_of.3, [0.0; 3]),
        ],
        |[x, y, z]| Point3::origin() + map[0] * x + map[1] * y + map[2] * z,
    );
    (body, said)
}

#[test]
fn probe_drawn() {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let n: usize = std::env::var("N").map_or(1000, |n| n.parse().unwrap());
    let mut rng = fuzz::start("edge_records_drawn");
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for _ in 0..n {
        let (body, said) = {
            let k = [1e2, 1e3, 1e4, 1e5][rng.below(4)];
            let Ok((b, s)) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                drawn(&mut rng, k * eps)
            })) else {
                *count.entry("unbuilt".into()).or_default() += 1;
                continue;
            };
            (b, format!("{} >{k:e}ε {s}", s.split(' ').next().unwrap()))
        };
        let (sites, records) = all_on_record(&body);
        let found = checked(&body, &records);
        let took = placed(&body);
        *count
            .entry(format!("PLACED in band: {}", took.min(9)))
            .or_default() += 1;
        let mut k: Vec<String> = found
            .iter()
            .map(|e| {
                format!("{e:?}")
                    .split([' ', '{'])
                    .next()
                    .unwrap()
                    .to_string()
            })
            .collect();
        k.dedup();
        let what = said.split(' ').take(2).collect::<Vec<_>>().join(" ");
        let k: Vec<String> = if found
            .iter()
            .any(|e| census_interference_solids(&body, e).is_some())
        {
            vec!["interference".into()]
        } else {
            k
        };
        *count
            .entry(format!("{what} {:?} {}", kinds(&sites), k.join("+")))
            .or_default() += 1;
        if found.is_empty() {
            let num = |tag: &str| -> f64 {
                let t = said.split(tag).nth(1).unwrap();
                t.split(' ').next().unwrap().parse().unwrap()
            };
            let least = num(" a=").min(num(" b=")).min(num(" c=")) / eps;
            let band = Band::linear(Tol::witness()).unwrap();
            let geo = snapshot(&body);
            let declared = Declared::index(&geo, &records);
            let ties = Ties::of(&declared, &[]);
            let mut said = std::collections::BTreeSet::new();
            for site in &sites {
                let kind = format!("{site:?}");
                let kind = kind.split('(').next().unwrap().to_string();
                said.insert(format!(
                    "{kind}:{:?}",
                    site.verdict(&body, &geo, &ties, band)
                ));
            }
            shown += 1;
            eprintln!("PASSES {what} least/ε={least:.0} {said:?}");
        }
    }
    eprintln!("passes {shown}");
    for (k, n) in count {
        eprintln!("{n:6} {k}");
    }
    panic!("counted");
}

/// How many edge-face crossings of the two bars are placed in the band and
/// left to a touch.
fn placed(body: &Body<f64>) -> usize {
    let band = Band::linear(Tol::witness()).unwrap();
    let geo = snapshot(body);
    let mut n = 0;
    for e in &geo.edges {
        for f in &geo.faces {
            if census_entity_solid(body, EntityId::Edge(e.key))
                == census_entity_solid(body, EntityId::Face(f.key))
            {
                continue;
            }
            let r = [e.p0, e.p1].map(|p| geom::plane_offset(f.origin, f.normal, p));
            if r[0] * r[1] >= 0.0 || r.iter().any(|r| r.abs() < band.escalate()) {
                continue;
            }
            let Some(Some(t)) = pierce_span(e, f, r, band, &mut Vec::<Indeterminate>::new()) else {
                continue;
            };
            let q = e.p0 + e.dir.get() * (t * e.len);
            let (face, normal) = f.plane();
            let mut no = PairFindings::stand_in();
            if matches!(
                contfp(body, face, normal, q, band),
                Err(ContainError::Escalated { .. })
            ) && meets_boundary_on_plane(body, &geo, e, f, band, &mut no)
            {
                n += 1;
            }
        }
    }
    n
}
