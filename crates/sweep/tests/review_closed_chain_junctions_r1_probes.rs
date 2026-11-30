//! Review probes for the closed-chain junction record (R1 lane).
//!
//! The junction record is checked against the BODY's own edge
//! endpoints rather than against the link's `start`/`end` fields, on
//! every closed rim the unit's fixtures mint and on chain shapes the
//! unit's suite does not build: five- and six-arc rims on every door
//! and material side, closed rims whose links are lines AND arcs (a
//! stadium and a rounded square), two closed rims in one request, and
//! request orders that are neither a rotation nor a reversal.
//!
//! The fixtures' material sides are read off the body: each body's
//! volume is pinned at its closed form and every link's convexity
//! verdict is read off the walk.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use sweep::ExtrudeSide;

use crate::common::approx::band;
use geom_core::{Point2, Point3, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::blend::battery::Convexity;
use sweep::blend::build::fillet_edges;
use sweep::blend::{BlendError, BlendRefusal};
use sweep::blend::{Chain, ChainClosure};
use sweep::test_support::keyed::{bored_block_of_arcs, boss_of_arcs, disc_of_arcs, pocket_of_arcs};
use sweep::test_support::{Cap, assert_z_rim_census, walked_chains, wedge_fill};
use sweep::{Extrusion, extrude};
use topo::{Body, EdgeKey, VertexKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

const R: f64 = 0.5;
const RHO: f64 = 0.1;
const L: f64 = 2.0;

/// The plane–cylinder corner torus at wall radius `big_r`, from the
/// HOMED Pappus oracle: the meridian corner `(big_r, 0)` and the two
/// generators leaving it — the cap plane, toward the axis (`inward`,
/// a disc's rim or a pocket's floor) or away from it, and the wall
/// downward — a right angle either way.
fn corner_fill(big_r: f64, rho: f64, inward: bool) -> f64 {
    let along_cap = if inward { (-1.0, 0.0) } else { (1.0, 0.0) };
    wedge_fill((big_r, 0.0), along_cap, (0.0, -1.0), rho)
}

/// An edge's two end vertices, read off the BODY (`he_plus` start and
/// end), not off any link record.
fn body_ends(body: &Body<f64>, e: EdgeKey) -> (VertexKey, VertexKey) {
    let _ = body.get_edge(e).unwrap();
    let (s, t) = body.edge_vertices(e).unwrap();
    (s, t)
}

/// The vertices of the body at which exactly two REQUESTED edges meet
/// — the junctions the walk owes, computed from the body alone.
fn expected_junctions(body: &Body<f64>, requested: &[EdgeKey]) -> Vec<(VertexKey, Vec<EdgeKey>)> {
    let mut at: Vec<(VertexKey, Vec<EdgeKey>)> = Vec::new();
    for &e in requested {
        let (s, t) = body_ends(body, e);
        for v in if s == t { vec![s] } else { vec![s, t] } {
            match at.iter_mut().find(|(k, _)| *k == v) {
                Some((_, es)) => es.push(e),
                None => at.push((v, vec![e])),
            }
        }
    }
    at.into_iter().filter(|(_, es)| es.len() == 2).collect()
}

/// Every junction of every chain names, as `arriving` and `leaving`,
/// exactly the two requested edges the BODY says meet at its vertex;
/// and every such vertex is a junction of exactly one chain.
fn assert_pairing_is_the_bodys(
    body: &Body<f64>,
    requested: &[EdgeKey],
    chains: &[Chain<f64>],
    what: &str,
) {
    let expected = expected_junctions(body, requested);
    let mut seen = 0;
    for chain in chains {
        let links: Vec<_> = chain.links().collect();
        for j in &chain.junctions {
            let (ea, el) = (links[j.arriving()].edge, links[j.leaving()].edge);
            for (role, e) in [("arriving", ea), ("leaving", el)] {
                let (s, t) = body_ends(body, e);
                assert!(
                    s == j.vertex || t == j.vertex,
                    "{what}: the {role} edge {e:?} of junction {:?} does not touch it on the body ({s:?}→{t:?})",
                    j.vertex
                );
            }
            assert_ne!(ea, el, "{what}: two distinct links at a junction");
            let (_, want) = expected
                .iter()
                .find(|(v, _)| *v == j.vertex)
                .unwrap_or_else(|| {
                    panic!(
                        "{what}: junction {:?} is not a two-edge vertex of the request",
                        j.vertex
                    )
                });
            assert!(
                want.contains(&ea) && want.contains(&el),
                "{what}: junction {:?} pairs {ea:?},{el:?}; the body has {want:?} there",
                j.vertex
            );
            seen += 1;
        }
    }
    assert_eq!(
        seen,
        expected.len(),
        "{what}: one junction per two-edge vertex"
    );
}

/// The rims of the unit's closed fixtures, each read off its record:
/// the disc's top cap rim, the bore's top cap rim, the boss's foot and
/// the pocket's floor, of `n` arcs each.
fn disc_rim(n: usize) -> (Body<f64>, Vec<EdgeKey>) {
    let disc = disc_of_arcs(n, R, 1.0, tol());
    let rim = disc.cap_rim(0, Cap::Top);
    assert_z_rim_census(&disc, &rim, Point3::new(0.0, 0.0, 1.0), R, n, "disc");
    (disc.into_body(), rim)
}

fn bore_rim(n: usize) -> (Body<f64>, Vec<EdgeKey>) {
    let bore = bored_block_of_arcs(n, L, 1.0, R, tol());
    let rim = bore.cap_rim(1, Cap::Top);
    assert_z_rim_census(&bore, &rim, Point3::new(L / 2.0, L / 2.0, 1.0), R, n, "bore");
    (bore.into_body(), rim)
}

fn boss_rim(n: usize) -> (Body<f64>, Vec<EdgeKey>) {
    let boss = boss_of_arcs(n, L, R, 1.0, 2.0, tol());
    let rim = boss.foot();
    assert_z_rim_census(&boss, &rim, Point3::new(L / 2.0, L / 2.0, L), R, n, "boss");
    (boss.into_body(), rim)
}

fn pocket_rim(n: usize) -> (Body<f64>, Vec<EdgeKey>) {
    let pocket = pocket_of_arcs(n, L, R, 1.5, tol());
    let rim = pocket.floor();
    assert_z_rim_census(&pocket, &rim, Point3::new(L / 2.0, L / 2.0, 1.5), R, n, "pocket");
    (pocket.into_body(), rim)
}

/// The unit's closed fixtures, N = 2…6 on the disc and 2…5 elsewhere,
/// each with its rim and its expected convexity and volume.
fn fixtures() -> Vec<(String, Body<f64>, Vec<EdgeKey>, Convexity, f64)> {
    let mut v = Vec::new();
    for n in 2..=6 {
        let (body, rim) = disc_rim(n);
        v.push((
            format!("{n}-arc disc"),
            body,
            rim,
            Convexity::Convex,
            PI * R * R,
        ));
    }
    for n in 2..=5 {
        let (body, rim) = bore_rim(n);
        v.push((
            format!("{n}-arc bore"),
            body,
            rim,
            Convexity::Convex,
            L * L - PI * R * R,
        ));
        let (body, rim) = boss_rim(n);
        v.push((
            format!("{n}-arc boss"),
            body,
            rim,
            Convexity::Concave,
            L * L * L + PI * R * R * (1.0 + 2.0 - L),
        ));
        let (body, rim) = pocket_rim(n);
        v.push((
            format!("{n}-arc pocket"),
            body,
            rim,
            Convexity::Concave,
            L * L * L - PI * R * R * (L - 1.5),
        ));
    }
    v
}

/// Request orders the suite does not use: every rotation, the
/// reversal, and an interleave (`0, 2, 4, …, 1, 3, …`) so the seed's
/// neighbours are not its request neighbours.
fn orders(arcs: &[EdgeKey]) -> Vec<Vec<EdgeKey>> {
    let n = arcs.len();
    let mut out: Vec<Vec<EdgeKey>> = (0..n)
        .map(|k| {
            let mut o = arcs.to_vec();
            o.rotate_left(k);
            o
        })
        .collect();
    out.push(arcs.iter().rev().copied().collect());
    let mut inter: Vec<EdgeKey> = arcs.iter().step_by(2).copied().collect();
    inter.extend(arcs.iter().skip(1).step_by(2).copied());
    out.push(inter);
    out
}

/// **The pairing is the body's incidence**, read independently of the
/// link record, over every fixture at N up to 6 and every request
/// order including the interleave.
#[test]
fn r1_every_junction_pairs_exactly_the_two_requested_edges_the_body_has_at_its_vertex() {
    for (name, body, arcs, _, _) in fixtures() {
        for order in orders(&arcs) {
            let chains = walked_chains(&body, &order, RHO, band());
            assert_eq!(chains.len(), 1, "{name}: one chain");
            assert_eq!(chains[0].closure, ChainClosure::Closed, "{name}");
            assert_pairing_is_the_bodys(&body, &order, &chains, &name);
        }
    }
}

/// **Material side and volume off the body**: each fixture's volume is
/// its closed form (so the boolean built what the name says) and every
/// link's convexity verdict is the side the fixture claims.
#[test]
fn r1_fixture_volumes_and_convexities_are_the_bodys() {
    for (name, body, arcs, side, v0) in fixtures() {
        let props = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap();
        assert_eq!(props.enclosure.volume_pad, 0.0, "{name}");
        assert!(
            (props.enclosure.volume - v0).abs() < 1e-12,
            "{name}: V₀ = {} against {v0}",
            props.enclosure.volume
        );
        let chains = walked_chains(&body, &arcs, RHO, band());
        for l in chains[0].links() {
            assert_eq!(l.convexity, side, "{name}: {:?}", l.edge);
        }
    }
}

/// One carve, checked: one band, tier-3 valid, `V₁ − V₀` at the
/// closed form.
fn carve(body: &Body<f64>, arcs: &[EdgeKey], signed: f64, what: &str) {
    let v0 = topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
    )
    .volume;
    let out = fillet_edges(&sweep::test_support::at_rest(body, tol()), arcs, RHO, tol())
        .unwrap_or_else(|e| {
            panic!(
                "{what}: carves, got {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
    assert_eq!(out.band_faces.len(), 1, "{what}: one band");
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
    let p1 = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .unwrap();
    assert_eq!(p1.enclosure.volume_pad, 0.0, "{what}");
    let moved = p1.enclosure.volume - v0;
    assert!(
        (moved - signed).abs() < 1e-13,
        "{what}: V₁ − V₀ = {moved} against {signed}"
    );
}

/// **Five- and six-arc rims carve on every door and side** — the
/// suite carves N ≤ 4 on the ladder and the concave annulus.
#[test]
fn r1_five_and_six_arc_rims_carve_on_both_doors_and_both_sides() {
    for n in [5, 6] {
        let (disc, rim) = disc_rim(n);
        carve(
            &disc,
            &rim,
            -corner_fill(R, RHO, true),
            &format!("{n}-arc disc"),
        );
        let (bore, rim) = bore_rim(n);
        carve(
            &bore,
            &rim,
            -corner_fill(R, RHO, false),
            &format!("{n}-arc bore"),
        );
        let (boss, rim) = boss_rim(n);
        carve(
            &boss,
            &rim,
            corner_fill(R, RHO, false),
            &format!("{n}-arc boss"),
        );
        let (pocket, rim) = pocket_rim(n);
        carve(
            &pocket,
            &rim,
            corner_fill(R, RHO, true),
            &format!("{n}-arc pocket"),
        );
    }
}

/// **Two closed rims in one request** — both rims of a three-arc
/// cylinder: two closed chains, each paired by the body's incidence,
/// and the carve removes two corner tori.
#[test]
fn r1_both_rims_of_a_three_arc_cylinder_walk_into_two_closed_chains_and_carve() {
    let disc = disc_of_arcs(3, R, 1.0, tol());
    let body = topo::test_support::finished("body", disc.body.clone(), tol());
    let mut all = disc.cap_rim_in(&body, 0, Cap::Top);
    all.extend(disc.cap_rim_in(&body, 0, Cap::Bottom));
    assert_eq!(all.len(), 6);
    for (rim, z) in [(&all[..3], 1.0), (&all[3..], 0.0)] {
        assert_z_rim_census(&body, rim, Point3::new(0.0, 0.0, z), R, 3, "a cap rim");
    }
    // Interleave the two rims' arcs so neither chain is contiguous in
    // the request.
    let inter: Vec<EdgeKey> = [0, 3, 1, 4, 2, 5].iter().map(|&i| all[i]).collect();
    let chains = walked_chains(&body, &inter, RHO, band());
    assert_eq!(chains.len(), 2, "two closed chains");
    for c in &chains {
        assert_eq!(c.closure, ChainClosure::Closed);
        assert_eq!(c.junctions.len(), 3);
    }
    assert_pairing_is_the_bodys(&body, &inter, &chains, "both rims");
    let v0 = topo::test_support::pinned_volume("the measured body", &body, tol()).volume;
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &inter,
        RHO,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "both rims carve, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(out.band_faces.len(), 2);
    validate_geometric(&out.body, tol()).unwrap();
    let v1 = topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
        tol(),
    )
    .volume;
    assert!(
        (v1 - v0 + 2.0 * corner_fill(R, RHO, true)).abs() < 1e-13,
        "{}",
        v1 - v0
    );
}

/// The top-rim edges of an extruded body: both ends at station `h`.
fn top_rim(body: &Body<f64>, h: f64) -> Vec<EdgeKey> {
    let z_of = |v: VertexKey| body.get_point(body.get_vertex(v).unwrap().point).unwrap().z;
    body.edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let (s, t) = body_ends(body, k);
            (z_of(s) - h).abs() < 1e-12 && (z_of(t) - h).abs() < 1e-12
        })
        .collect()
}

/// Every joint of `vs` is tangent (line into arc into line).
fn extruded(vs: Vec<(Point2<f64>, f64)>, h: f64) -> Body<f64> {
    let pf = Profile::new(SketchPlane::xy(), vec![bulge_loop(vs)])
        .validate(tol())
        .unwrap();
    extrude(
        &pf,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body
    .into_body()
}

/// A stadium: two lines and two semicircles, CCW.
fn stadium(a: f64, r: f64) -> Body<f64> {
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    extruded(
        vec![v(-a, -r, 0.0), v(a, -r, 1.0), v(a, r, 0.0), v(-a, r, 1.0)],
        1.0,
    )
}

/// A rounded square of half-side `a` and corner radius `c`, CCW: four
/// lines and four quarter arcs.
fn rounded_square(a: f64, c: f64) -> Body<f64> {
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let q = (PI / 8.0).tan();
    extruded(
        vec![
            v(-(a - c), -a, 0.0),
            v(a - c, -a, q),
            v(a, -(a - c), 0.0),
            v(a, a - c, q),
            v(a - c, a, 0.0),
            v(-(a - c), a, q),
            v(-a, a - c, 0.0),
            v(-a, -(a - c), q),
        ],
        1.0,
    )
}

/// **Closed rims whose links are lines AND arcs** — the stadium's
/// four-link rim and the rounded square's eight-link rim — pair by
/// the body's incidence in every request order, and the public door
/// fillets them whole: every line-into-arc junction is judged between
/// the two links that meet there, and the bands share its section.
#[test]
fn r1_mixed_line_and_arc_closed_rims_pair_by_the_bodys_incidence() {
    for (name, body, n) in [
        ("stadium", stadium(0.5, 0.5), 4),
        ("rounded square", rounded_square(1.0, 0.3), 8),
    ] {
        let rim = top_rim(&body, 1.0);
        assert_eq!(rim.len(), n, "{name}: the top rim's links");
        for order in orders(&rim) {
            let chains = walked_chains(&body, &order, RHO, band());
            assert_eq!(chains.len(), 1, "{name}: one chain");
            assert_eq!(chains[0].closure, ChainClosure::Closed, "{name}");
            assert_eq!(chains[0].junctions.len(), n, "{name}");
            assert_pairing_is_the_bodys(&body, &order, &chains, name);
        }
        let out = fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &rim,
            RHO,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{name}: the mixed rim fillets whole, got {e:?}"));
        validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{name}: tier 3: {e:?}"));
        let rec = out.naming.as_ref().expect("the carve's records");
        assert_eq!(rec.blends.len(), n, "{name}: one band face per link");
        assert_eq!(rec.sections.len(), n, "{name}: one section per junction");
    }
}

/// **`rim_of` names every extruded multi-arc rim whole, from every
/// seed** — the two- and three-arc discs whose arcs `extrude` stores
/// on circles that differ in their low bits. The door reads the arcs'
/// shared surface keys and vertices, so those bits do not enter: every
/// arc at the station answers the rim, as a rotation of the first
/// seed's answer.
#[test]
fn r1_rim_of_names_the_extruded_two_and_three_arc_rims_from_every_seed() {
    for n in [2, 3] {
        let body = disc_of_arcs(n, R, 1.0, tol());
        let mut arcs: Vec<EdgeKey> = body
            .edges()
            .filter(|(_, e)| {
                matches!(
                    body.get_curve_geom(e.curve)
                        .and_then(|g| g.certified())
                        .map(|c| c.carrier()),
                    Some(geom::Curve3::Circle(circle @ geom::Circle { .. })) if (circle.frame().origin().z - 1.0).abs() < 1e-9
                )
            })
            .map(|(k, _)| k)
            .collect();
        assert_eq!(arcs.len(), n, "{n}-arc disc: {n} arcs by authoring");
        // Not vacuous: a door that compared carriers would split this rim.
        let bits = |e: EdgeKey| match body
            .get_curve_geom(body.get_edge(e).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .carrier()
        {
            geom::Curve3::Circle(circle) => {
                let center = circle.frame().origin();
                let radius = circle.radius();
                [
                    center.x.to_bits(),
                    center.y.to_bits(),
                    center.z.to_bits(),
                    radius.to_bits(),
                ]
            }
            other => panic!("an arc, got {other:?}"),
        };
        assert!(
            arcs.iter().any(|&e| bits(e) != bits(arcs[0])),
            "{n}-arc disc: the arcs' stored circles differ in bits"
        );
        let first = topo::query::rim_of(&body, arcs[0])
            .unwrap_or_else(|e| panic!("{n}-arc disc: one rim, got {e}"));
        for &seed in &arcs {
            let from_seed = topo::query::rim_of(&body, seed)
                .unwrap_or_else(|e| panic!("{n}-arc disc: from {seed:?}, got {e}"));
            assert_eq!(from_seed[0], seed, "{n}-arc disc: the seed comes first");
            assert!(
                (0..n).any(|k| (0..n).all(|i| first[(i + k) % n] == from_seed[i])),
                "{n}-arc disc: from {seed:?} {from_seed:?} is a rotation of {first:?}"
            );
        }
        let mut answered = first.clone();
        answered.sort();
        arcs.sort();
        assert_eq!(
            answered, arcs,
            "{n}-arc disc: the rim is every arc at the station"
        );
    }
}

/// The rim's links in cycle order off the body, from `rim[0]`.
fn in_cycle_order(body: &Body<f64>, rim: &[EdgeKey]) -> Vec<EdgeKey> {
    let mut ordered = vec![rim[0]];
    let mut at = body_ends(body, rim[0]).1;
    while ordered.len() < rim.len() {
        let next = rim
            .iter()
            .copied()
            .find(|&e| {
                !ordered.contains(&e) && {
                    let (s, t) = body_ends(body, e);
                    s == at || t == at
                }
            })
            .unwrap();
        let (s, t) = body_ends(body, next);
        at = if s == at { t } else { s };
        ordered.push(next);
    }
    ordered
}

/// **An OPEN chain with G1 junctions** — the rounded square's top rim
/// minus one arc (seven links, six tangent junctions) and the
/// stadium's minus one line (three links, two) — walks into one open
/// chain paired by the body's incidence, and the public door refuses
/// it at a run-out END, not at any junction.
#[test]
fn r1_an_open_chain_with_tangent_junctions_pairs_by_incidence_and_refuses_at_a_run_out() {
    for (name, body) in [
        ("rounded square", rounded_square(1.0, 0.3)),
        ("stadium", stadium(0.5, 0.5)),
    ] {
        let rim = top_rim(&body, 1.0);
        let open: Vec<EdgeKey> = in_cycle_order(&body, &rim)[1..].to_vec();
        let chains = walked_chains(&body, &open, RHO, band());
        assert_eq!(chains.len(), 1, "{name}: one open chain");
        assert!(
            matches!(chains[0].closure, ChainClosure::Open { .. }),
            "{name}"
        );
        assert_eq!(chains[0].junctions.len(), open.len() - 1, "{name}");
        assert_pairing_is_the_bodys(&body, &open, &chains, name);
        // The request stops part way along the smooth outline, so the
        // door refuses at an END of the chain as a tangent run requested
        // in part — never at a junction.
        let ends = match chains[0].closure {
            ChainClosure::Open { head, tail } => [head, tail],
            ChainClosure::Closed => unreachable!(),
        };
        match fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &open,
            RHO,
            tol(),
        ) {
            Err(BlendRefusal {
                error:
                    BlendError::UnbuiltEnd(sweep::blend::UnbuiltEnd::RunOut {
                        vertex, odd: None, ..
                    }),
                ..
            }) => assert!(
                ends.contains(&vertex),
                "{name}: refused at an end as a tangent run requested in part, not at a junction"
            ),
            other => panic!("{name}: the open chain refuses at its run-out, got {other:?}"),
        }
    }
}
