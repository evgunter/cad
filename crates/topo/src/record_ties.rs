//! **A recorded tie is read as shared, and only there**
//! (`[topology.tiers]`, the finished body): two vertices a confirmed
//! record ties are one shared vertex to the injectivity question, and
//! every other place of both faces is still examined. In-crate, because
//! the pinches are moved onto point keys of their own
//! ([`Body::move_vertices`]) and the ties are kept on the verdict by hand.

#![allow(clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::clearance::{Embedding, GATE_BUDGETS, embedded};
use crate::rest_facts::RecordTies;
use crate::{AtRestBody, Body, BooleanResult, VertexKey};
use geom_core::{Band, Point3, Tol};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("the witness tolerance has a band")
}

const TOP: [f64; 3] = [1.0, 1.0, 1.0];
const BOTTOM: [f64; 3] = [1.0, 1.0, 0.0];

/// **A cube of side `side` resting on the plane through `at` with normal
/// `m`, on `m`'s side.**
fn cube_at(at: [f64; 3], m: [f64; 3], side: f64) -> AtRestBody<f64> {
    let unit = |v: [f64; 3]| {
        let n = v.iter().map(|c| c * c).sum::<f64>().sqrt();
        v.map(|c| c / n)
    };
    let m = unit(m);
    let u = unit([m[1], -m[0], 0.0]);
    let w = [
        m[1] * u[2] - m[2] * u[1],
        m[2] * u[0] - m[0] * u[2],
        m[0] * u[1] - m[1] * u[0],
    ];
    let cube = crate::test_support::mapped_cube::<f64>(
        move |x, y, z| {
            let (a, b, c) = (side * (x - 0.5), side * (y - 0.5), side * z);
            Point3::new(
                at[0] + a * u[0] + b * w[0] + c * m[0],
                at[1] + a * u[1] + b * w[1] + c * m[1],
                at[2] + a * u[2] + b * w[2] + c * m[2],
            )
        },
        tol(),
    );
    crate::finish(crate::Built::of(cube), tol()).expect("the cube finishes")
}

/// **The L-prism pinched by a small tilted cube at each end of its reflex
/// edge**, [`TOP`] and [`BOTTOM`]: one solid that keeps one vertex per
/// cone at each pinch, on one point key. Built and finished by the
/// Boolean, so its gate passed.
fn two_pinches() -> Body<f64> {
    let prism = crate::test_support::prism::<f64>(
        &[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ],
        1.0,
        tol(),
    );
    let prism = crate::finish(crate::Built::of(prism.body), tol()).expect("the prism finishes");
    let union = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match crate::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the pinched union finishes at the gate: {other:?}"),
    };
    let top = union(&prism, &cube_at(TOP, [1.0, 1.3, 0.7], 0.5));
    union(&top, &cube_at(BOTTOM, [1.0, 1.3, -0.7], 0.5)).into_body()
}

/// The two vertices of `body` at `at`.
fn at_pinch(body: &Body<f64>, at: [f64; 3]) -> [VertexKey; 2] {
    let copies: Vec<VertexKey> = body
        .vertex_points()
        .filter(|(_, p)| p.equals_exactly(Point3::from_array(at)))
        .map(|(v, _)| v)
        .collect();
    copies
        .try_into()
        .unwrap_or_else(|c| panic!("one vertex per cone at {at:?}: {c:?}"))
}

/// The question the gate asks of `body`'s one solid, over the runs tier
/// 3 would keep ([`crate::Geometric::fixture`]) and the vertex ties
/// `tied`, kept as tier 3′ keeps a confirmed record's.
fn verdict(body: &Body<f64>, tied: &[[VertexKey; 2]]) -> Embedding {
    let fixture = crate::Geometric::fixture(body);
    let mut facts = fixture.facts().clone();
    facts.keep_record_ties(
        body,
        RecordTies {
            vertices: tied.to_vec(),
            ..RecordTies::default()
        },
        band(),
    );
    let of = crate::Geometric::new(body, Arc::new(facts));
    let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
    let [solid] = solids.as_slice() else {
        panic!("the two pinches are one solid: {solids:?}");
    };
    let faces = body.faces_of_solid(*solid).expect("the solid resolves");
    embedded(&of, faces, band(), GATE_BUDGETS).verdict
}

/// **Two vertices a record ties are one shared vertex, and the faces at
/// them are still asked everywhere else.** The prism pinched at both ends
/// of its reflex edge, each pinch's second vertex moved onto a point key
/// of its own, so no point key states either meeting. Tied by record at
/// both, the solid is embedded. Tied at one, the question finds the other
/// pinch, a meeting no tie states, and answers `Crosses` there: the tie
/// excused its own place and nothing else of the faces that hold it (the
/// prism's two walls hold both pinches).
#[test]
fn a_recorded_vertex_tie_is_shared_and_only_there() {
    let mut body = two_pinches();
    let [ta, tb] = at_pinch(&body, TOP);
    let [ba, bb] = at_pinch(&body, BOTTOM);
    for v in [tb, bb] {
        let key = body.get_vertex(v).expect("a live vertex").point;
        let p = *body.get_point(key).expect("the vertex's point resolves");
        body.move_vertices(&[v], p)
            .expect("the vertex moves onto a key of its own");
    }
    let key = |v: VertexKey| body.get_vertex(v).expect("a live vertex").point;
    assert!(
        key(ta) != key(tb) && key(ba) != key(bb),
        "each pinch's two vertices are on two point keys"
    );
    let both = verdict(&body, &[[ta, tb], [ba, bb]]);
    assert!(
        matches!(both, Embedding::Embedded),
        "both pinches tied by record: {both:?}"
    );
    let holds = |face, at: [f64; 3]| {
        body.face(face).is_some_and(|f| {
            f.boundary().any(|m| {
                body.vertex_points()
                    .any(|(v, p)| v == m.vertex() && p.equals_exactly(Point3::from_array(at)))
            })
        })
    };
    for (tied, other, at) in [([ta, tb], BOTTOM, "bottom"), ([ba, bb], TOP, "top")] {
        let one = verdict(&body, &[tied]);
        let Embedding::Crosses(crossing) = &one else {
            panic!("tied at one pinch, the {at} one is a meeting no tie states: {one:?}");
        };
        let (a, b) = crossing.faces;
        assert!(
            holds(a, other) && holds(b, other),
            "the crossing is at the untied {at} pinch: {crossing:?}"
        );
    }
}

/// The prism over the triangle with its corner at `c` and its sides at
/// `d0` and `d1` degrees, over z ∈ `z`, finished.
fn wedge(c: (f64, f64), (d0, d1): (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let at = |deg: f64| {
        let r = deg.to_radians();
        (c.0 + r.cos(), c.1 + r.sin())
    };
    let prism = crate::test_support::prism_z::<f64>(&[c, at(d0), at(d1)], z.0, z.1, tol());
    crate::finish(crate::Built::of(prism.body), tol()).expect("a wedge finishes")
}

/// `a ∪ b`, built and finished by the Boolean, each operand's records
/// carried in.
fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match crate::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the union builds: {other:?}"),
    }
}

/// `body` finished again over `records`.
fn refinished(
    body: &Body<f64>,
    records: crate::ContactRecords,
) -> Result<AtRestBody<f64>, crate::NotFinished> {
    crate::finish(crate::Built::of(body.clone()).recording(records), tol())
}

/// `body`'s records but the edge–edge records `drop` names.
fn without(
    body: &AtRestBody<f64>,
    drop: impl Fn(crate::EdgeKey, crate::EdgeKey) -> bool,
) -> crate::ContactRecords {
    body.records()
        .rows()
        .iter()
        .filter(|r| !matches!(r.record.kind(), crate::ContactKind::EdgeEdge(a, b) if drop(a, b)))
        .cloned()
        .collect()
}

/// **No edge tie is inferred from two others.** Three wedges on one
/// line (0°–60°, 90°–120°, 150°–210°, z ∈ (0.5, 1.5)) united with a
/// cutter (50°–160°, z ∈ (0.5, 1)): one solid holding three edges on the
/// line above the cutter, an edge–edge record per pair. With every record
/// the gate finishes it and its tie reading names the three as one
/// class. With any one pair's record dropped, the other two still group
/// the three, and the gate refuses naming the pair no record states
/// (`EdgeUnrecordedPair`).
#[test]
fn a_class_of_tied_edges_needs_a_record_for_every_pair() {
    let line = |d| wedge((0.0, 0.0), d, (0.5, 1.5));
    let pinch = united(
        &united(&line((0.0, 60.0)), &line((90.0, 120.0))),
        &line((150.0, 210.0)),
    );
    let cut = united(&pinch, &wedge((0.0, 0.0), (50.0, 160.0), (0.5, 1.0)));
    let body: &Body<f64> = &cut;
    assert_eq!(body.solids().count(), 1, "the cutter makes one solid");
    let pairs: Vec<_> = cut.records().edge_edge().collect();
    let read = crate::census::self_ties(body, cut.records(), false, band());
    assert!(
        read.unread.is_empty() && read.sides.is_empty(),
        "every pair recorded, nothing refuses: {read:?}"
    );
    assert!(
        read.ties.edges.iter().any(|class| class.len() == 3),
        "the three edges above the cutter are one class: {read:?}"
    );
    let above: Vec<_> = pairs
        .iter()
        .copied()
        .filter(|&(a, b)| {
            read.ties
                .edges
                .iter()
                .any(|class| class.len() == 3 && class.iter().any(|&(e, _)| e == a || e == b))
        })
        .collect();
    assert_eq!(above.len(), 3, "a record per pair of the three: {pairs:?}");
    // A vertex resting inside an edge of the class is not cut there: the
    // edge is read as one with the other two.
    let (e, _) = read
        .ties
        .edges
        .iter()
        .find(|class| class.len() == 3)
        .and_then(|class| class.first().copied())
        .expect("the class of three");
    let apart = body
        .vertex_points()
        .map(|(v, _)| v)
        .find_map(|v| crate::Contact::new(body, crate::Cell::Vertex(v), crate::Cell::Edge(e)).ok())
        .expect("a vertex apart from the edge");
    let mut on_tied = cut.records().clone();
    on_tied.push(crate::Cited::new(apart, crate::Cites::decided(0)));
    let tied = crate::census::self_ties(body, &on_tied, false, band());
    assert!(
        tied.unread
            .iter()
            .any(|&(_, _, kind)| kind == crate::UnreadTie::VertexTiedEdge)
            && tied.ties.on_edges.is_empty(),
        "a vertex inside an edge of the class refuses: {tied:?}"
    );
    for (a, b) in above {
        let refused = refinished(body, without(&cut, |x, y| (x, y) == (a, b)));
        let Err(refusal) = refused else {
            panic!("dropping ({a:?}, {b:?}) leaves a tie no record states, and the gate passed");
        };
        assert!(
            format!("{refusal:?}").contains("EdgeUnrecordedPair"),
            "dropping ({a:?}, {b:?}): {refusal:?}"
        );
    }
}

/// **A recorded edge tie is shared, and only there.** A wedge touched
/// along two of its vertical edges, at `(0, 0)` and `(1, 0)`, by two
/// other wedges, all three joined into one solid by a block below the
/// touches: its face `y = 0` holds both touch lines. With both lines'
/// records the gate finishes it; with the second line's dropped, the
/// first line's tie still reads as shared, and the gate finds the second
/// line, a meeting no tie states, at `x = 1` (`BoundaryMeetsItself`).
#[test]
fn a_recorded_edge_tie_is_shared_and_only_there() {
    let base = wedge((0.0, 0.0), (0.0, 90.0), (0.5, 1.5));
    let left = wedge((0.0, 0.0), (200.0, 250.0), (0.5, 1.5));
    let right = wedge((1.0, 0.0), (270.0, 330.0), (0.5, 1.5));
    let block = crate::test_support::prism_z::<f64>(
        &[(-0.5, -0.5), (1.5, -0.5), (1.5, 0.5), (-0.5, 0.5)],
        0.5,
        1.0,
        tol(),
    );
    let block = crate::finish(crate::Built::of(block.body), tol()).expect("the block finishes");
    let two = united(&united(&base, &left), &right);
    let joined = united(&two, &block);
    let body: &Body<f64> = &joined;
    assert_eq!(body.solids().count(), 1, "the block makes one solid");
    let read = crate::census::self_ties(body, joined.records(), false, band());
    assert_eq!(
        read.ties.edges.len(),
        2,
        "each touch line is a tie of two edges end to end: {read:?}"
    );
    let x_of = |e: crate::EdgeKey| {
        let (s, _) = crate::query::edge_ends(body, e);
        body.vertex_points()
            .find(|&(v, _)| v == s)
            .map(|(_, p)| p.x)
            .expect("a live edge end")
    };
    let second = |a, b| (x_of(a) - 1.0).abs() < 1e-9 && (x_of(b) - 1.0).abs() < 1e-9;
    assert!(
        joined.records().edge_edge().any(|(a, b)| second(a, b)),
        "the second line holds an edge–edge record"
    );
    let refused = refinished(body, without(&joined, second));
    match refused {
        Err(refusal) => {
            let at_second = refusal.as_slice().iter().any(|f| match f {
                crate::ValidationError::BoundaryMeetsItself { witness, .. } => witness
                    .trim_start_matches('(')
                    .split(',')
                    .next()
                    .and_then(|x| x.parse::<f64>().ok())
                    .is_some_and(|x| (x - 1.0).abs() < 1e-9),
                _ => false,
            });
            assert!(
                at_second,
                "the second line, untied, crosses at x = 1: {refusal:?}"
            );
        }
        Ok(_) => panic!("the second line's meeting is stated by no tie, and the gate passed"),
    }
}

/// **The box `[0, 1] × [−1, 0] × [−1, 0]` with a wedge's corner resting
/// inside its edge along `y = z = 0` at each of `xs`**: each wedge over
/// the triangle cornered at `(x, 0)` with sides at 45° and 135°, over
/// `z ∈ (0, 0.5)`, so its cone stands off the box's material and meets
/// the edge at the corner alone. A slab under the box and a bar through
/// the wedges' far parts join them into one solid, clear of the corners.
/// United by the Boolean, each corner's record carried in.
fn corners_on_an_edge(xs: &[f64]) -> AtRestBody<f64> {
    let block = |(x0, x1): (f64, f64), (y0, y1): (f64, f64), (z0, z1): (f64, f64)| {
        let b = crate::test_support::prism_z::<f64>(
            &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
            z0,
            z1,
            tol(),
        );
        crate::finish(crate::Built::of(b.body), tol()).expect("a block finishes")
    };
    let joined = united(
        &united(
            &block((0.0, 1.0), (-1.0, 0.0), (-1.0, 0.0)),
            &block((0.1, 0.9), (-0.5, 1.0), (-0.9, -0.5)),
        ),
        &block((-0.5, 1.5), (0.5, 1.0), (-0.8, 0.25)),
    );
    xs.iter().fold(joined, |body, &x| {
        united(&body, &wedge((x, 0.0), (45.0, 135.0), (0.0, 0.5)))
    })
}

/// **A vertex a record ties inside an edge is one shared vertex with the
/// point it rests on, and only there.** The box with two wedge corners
/// resting inside its edge, at `x = 1/4` and `x = 3/4`: one solid, a
/// vertex–edge record at each corner. With both records the gate
/// finishes it, each corner read as the point it rests on, the edge's
/// rim cut there on both its faces. With the second corner's record
/// dropped, the first still reads as shared, and the gate finds the
/// second, a meeting no tie states, at `x = 3/4` (`BoundaryMeetsItself`).
#[test]
fn a_recorded_vertex_on_an_edge_is_shared_and_only_there() {
    let both = corners_on_an_edge(&[0.25, 0.75]);
    let body: &Body<f64> = &both;
    assert_eq!(body.solids().count(), 1, "the corners make one solid");
    let read = crate::census::self_ties(body, both.records(), false, band());
    assert!(
        read.unread.is_empty() && read.sides.is_empty() && read.ties.on_edges.len() == 2,
        "each corner is a vertex tied inside the edge, nothing refuses: {read:?}"
    );
    let x_of = |v: VertexKey| {
        body.vertex_points()
            .find(|&(w, _)| w == v)
            .map(|(_, p)| p.x)
            .expect("a live vertex")
    };
    let second = |r: &crate::Cited<crate::Contact>| matches!(r.record.kind(), crate::ContactKind::VertexEdge(v, _) if (x_of(v) - 0.75).abs() < 1e-9);
    assert!(
        both.records().rows().iter().any(second),
        "the second corner holds a vertex–edge record"
    );
    let records: crate::ContactRecords = both
        .records()
        .rows()
        .iter()
        .filter(|r| !second(r))
        .cloned()
        .collect();
    match refinished(body, records) {
        Err(refusal) => {
            let at_second = refusal.as_slice().iter().any(|f| match f {
                crate::ValidationError::BoundaryMeetsItself { witness, .. } => witness
                    .trim_start_matches('(')
                    .split(',')
                    .next()
                    .and_then(|x| x.parse::<f64>().ok())
                    .is_some_and(|x| (x - 0.75).abs() < 1e-6),
                _ => false,
            });
            assert!(
                at_second,
                "the second corner, untied, meets the edge at x = 3/4: {refusal:?}"
            );
        }
        Ok(_) => panic!("the second corner's meeting is stated by no tie, and the gate passed"),
    }
}

// ---- Review probes (reviewer A, PR 8729). Not for merge.

/// A finished block.
fn rv_block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let b = crate::test_support::prism_z::<f64>(
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        z.0,
        z.1,
        tol(),
    );
    crate::finish(crate::Built::of(b.body), tol()).expect("a block finishes")
}

/// The unit box with `part` grafted into its solid, and the record of
/// the part's vertex at `(apex, 0, 0)` inside the box's edge `y = z = 0`.
fn rv_box_and(part: &Body<f64>, apex: f64) -> (Body<f64>, crate::ContactRecords) {
    let mut body =
        crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let before: std::collections::BTreeSet<VertexKey> = body.vertices.keys().collect();
    let keep = crate::census::census_cell_solid(&body, crate::Cell::Vertex(*before.first().unwrap()))
        .unwrap();
    let gone = crate::instance::graft_disjoint(&mut body, part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    let p = |v: VertexKey| body.vertex_points().find(|&(w, _)| w == v).unwrap().1;
    let apex_v = body
        .vertices
        .keys()
        .find(|v| !before.contains(v) && (p(*v) - Point3::new(apex, 0.0, 0.0)).norm() < 1e-12)
        .expect("the part's apex");
    let edge = body
        .edges()
        .map(|(k, _)| k)
        .find(|&e| {
            let [a, b] = <[_; 2]>::from(crate::query::edge_ends(&body, e));
            before.contains(&a)
                && [a, b].iter().all(|&v| p(v).y.abs() + p(v).z.abs() < 1e-12)
        })
        .expect("the edge y = z = 0");
    let rec = crate::Contact::new(&body, crate::Cell::Vertex(apex_v), crate::Cell::Edge(edge))
        .unwrap();
    let records = [crate::Cited::new(rec, crate::Cites::decided(0))]
        .into_iter()
        .collect();
    (body, records)
}

/// The wedge below the box with its apex at `(a, 0, 0)`, locally away.
fn rv_wedge(a: f64) -> AtRestBody<f64> {
    let prism = crate::test_support::prism_z::<f64>(
        &[(a, 0.0), (a - 0.4, -0.4), (a + 0.4, -0.4)],
        -0.3,
        0.0,
        tol(),
    );
    crate::finish(crate::Built::of(prism.body), tol()).expect("a wedge finishes")
}

fn rv_report(name: &str, r: &Result<AtRestBody<f64>, crate::NotFinished>) -> bool {
    match r {
        Ok(_) => {
            eprintln!("PROBE {name}: Ok");
            true
        }
        Err(e) => {
            eprintln!("PROBE {name}: refused {:?}", e.as_slice().first());
            false
        }
    }
}

/// 1a / Q3: the corner's part also crosses the edge's two faces, on the
/// far piece (x in [0.7, 0.8]) and close to the foot (x in [0.52, 0.6]).
#[test]
fn rv_probe_corner_part_crosses_the_edges_faces_elsewhere() {
    let alone = rv_wedge(0.5);
    let (body, records) = rv_box_and(&alone, 0.5);
    let ctl = crate::census::self_ties(&body, &records, false, band());
    eprintln!("PROBE control ties: on_edges {:?} unread {:?} sides {:?}", ctl.ties.on_edges, ctl.unread, ctl.sides);
    rv_report("control: wedge alone", &refinished(&body, records));
    {
        let fixture = crate::Geometric::fixture(&body);
        let mut facts = fixture.facts().clone();
        facts.keep_record_ties(&body, RecordTies { on_edges: ctl.ties.on_edges.clone(), ..RecordTies::default() }, band());
        let of = crate::Geometric::new(&body, Arc::new(facts));
        let solid = body.solids().next().unwrap().0;
        let v = embedded(&of, body.faces_of_solid(solid).unwrap(), band(), GATE_BUDGETS).verdict;
        eprintln!("PROBE control question alone: {v:?}");
        let of = crate::Geometric::new(&body, Arc::new(crate::Geometric::fixture(&body).facts().clone()));
        let v = embedded(&of, body.faces_of_solid(solid).unwrap(), band(), GATE_BUDGETS).verdict;
        eprintln!("PROBE control question, no tie: {v:?}");
    }
    let mut crossed_ok = Vec::new();
    for (x, y) in [((0.7, 0.8), (-0.35, 0.4)), ((0.52, 0.6), (-0.1, 0.4)), ((0.505, 0.51), (-0.01, 0.05))] {
        let part = united(&rv_wedge(0.5), &rv_block(x, y, (-0.2, 0.5)));
        let (body, records) = rv_box_and(&part, 0.5);
        let ties = crate::census::self_ties(&body, &records, false, band());
        eprintln!("PROBE {x:?}: ties on_edges {:?} unread {:?} sides {:?}", ties.ties.on_edges, ties.unread, ties.sides);
        if rv_report(&format!("crossing at {x:?}"), &refinished(&body, records.clone())) {
            crossed_ok.push(x);
        }
        // The question alone, the tie handed over as tier 3' would.
        let fixture = crate::Geometric::fixture(&body);
        let mut facts = fixture.facts().clone();
        facts.keep_record_ties(&body, RecordTies { on_edges: ties.ties.on_edges.clone(), ..RecordTies::default() }, band());
        let of = crate::Geometric::new(&body, Arc::new(facts));
        let solid = body.solids().next().unwrap().0;
        let v = embedded(&of, body.faces_of_solid(solid).unwrap(), band(), GATE_BUDGETS).verdict;
        eprintln!("PROBE question alone at {x:?}: {v:?}");
    }
    assert!(crossed_ok.is_empty(), "a crossing body read Ok: {crossed_ok:?}");
}

/// 1c / 1d: feet near an edge end, and several corners given out of order.
#[test]
fn rv_probe_feet_near_ends_and_out_of_order() {
    for xs in [&[0.75, 0.25][..], &[0.75, 0.25, 0.5][..], &[0.02][..], &[0.98, 0.02][..]] {
        let body = corners_on_an_edge(xs);
        let read = crate::census::self_ties(&body, body.records(), false, band());
        eprintln!("PROBE xs {xs:?}: on_edges {} unread {:?} sides {:?}", read.ties.on_edges.len(), read.unread, read.sides);
        rv_report(&format!("refinish {xs:?}"), &refinished(&body, body.records().clone()));
    }
}

/// 1b: a forged vertex–edge record, the vertex off the edge.
#[test]
fn rv_probe_forged_record_is_stale() {
    let body = corners_on_an_edge(&[0.25]);
    let b: &Body<f64> = &body;
    let read = crate::census::self_ties(b, body.records(), false, band());
    let (_, e) = read.ties.on_edges[0];
    let p = |v: VertexKey| b.vertex_points().find(|&(w, _)| w == v).unwrap().1;
    // Every vertex of the solid off the edge, forged onto it.
    let mut ok = 0;
    for v in b.vertices.keys().collect::<Vec<_>>() {
        let Ok(c) = crate::Contact::new(b, crate::Cell::Vertex(v), crate::Cell::Edge(e)) else { continue };
        if p(v).y.abs() + p(v).z.abs() < 1e-9 { continue; }
        let mut recs = body.records().clone();
        recs.push(crate::Cited::new(c, crate::Cites::decided(0)));
        if rv_report(&format!("forged {:?}", p(v)), &refinished(b, recs)) { ok += 1; }
    }
    assert_eq!(ok, 0);
}
