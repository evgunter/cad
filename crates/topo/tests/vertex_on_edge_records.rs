//! **The `(vertex, edge)` contact record at the census, both
//! directions.** Two bodies placed in one arena with nothing refined:
//! a vertex of one rests on an edge's interior of the other, which no
//! v-v or v-on-f record can name. The record backs the event itself,
//! and the bound of an edge/edge or edge-on-face overlap the event
//! ends; a record with no such event is stale.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::Tol;
use topo::{
    Body, Cell, CensusContact, ContactPairError, ContactRecords, EdgeKey, StaleDeclaration,
    ValidationError, VertexKey, validate_pseudomanifold,
};

/// `a ∪ b`, carrying their records.
fn united(
    a: &topo::AtRestBody<f64>,
    b: &topo::AtRestBody<f64>,
    tol: Tol,
) -> Result<topo::BooleanResult<f64>, topo::BooleanError> {
    topo::boolean_op_with(
        topo::BooleanOp::Union,
        a,
        b,
        topo::SweepStrategy::Realized,
        tol,
    )
}

/// `a` = the unit cube and `c` = x∈(0.5,1.5), y∈(−1,0), z∈(−1,0), in
/// one arena: `c`'s top-front edge lies along `a`'s bottom-front edge
/// over x∈(0.5,1). Each edge's interior holds the other's end there:
/// `c`'s corner (0.5,0,0) and `a`'s corner (1,0,0).
fn edge_touch() -> Body<f64> {
    let tol = Tol::witness();
    let mut body = common::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let c = common::brick((0.5, 1.5), (-1.0, 0.0), (-1.0, 0.0), tol);
    topo::graft_disjoint_all_keyed(&mut body, &c).unwrap();
    body
}

fn point(body: &Body<f64>, v: VertexKey) -> [f64; 3] {
    let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    [p.x, p.y, p.z]
}

/// Two points that agree to within rounding: the fixtures' corners are
/// written as decimals, and a rotated one lands an ulp off.
fn same(p: [f64; 3], q: [f64; 3]) -> bool {
    p.iter().zip(q).all(|(x, y)| (x - y).abs() < 1e-12)
}

fn vertex_at(body: &Body<f64>, at: [f64; 3]) -> VertexKey {
    body.vertices()
        .map(|(k, _)| k)
        .find(|&k| same(point(body, k), at))
        .unwrap_or_else(|| panic!("a vertex at {at:?}"))
}

fn edge_between(body: &Body<f64>, p: [f64; 3], q: [f64; 3]) -> EdgeKey {
    body.edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let [s, t] = ends_unsorted(body, k);
            (same(s, p) && same(t, q)) || (same(s, q) && same(t, p))
        })
        .unwrap_or_else(|| panic!("an edge {p:?}–{q:?}"))
}

fn errors(body: &Body<f64>, records: &ContactRecords) -> Vec<ValidationError> {
    validate_pseudomanifold(body, records, Tol::witness())
        .err()
        .unwrap_or_default()
}

/// A vertex resting on an edge's interior.
#[derive(Clone, Copy, Debug)]
struct Rest {
    vertex: VertexKey,
    edge: EdgeKey,
}

fn ve(vertex: VertexKey, edge: EdgeKey) -> Rest {
    Rest { vertex, edge }
}

/// Each `(vertex, edge)` pair as a record of `body`.
fn records(body: &Body<f64>, rows: &[Rest]) -> ContactRecords {
    common::records(
        body,
        rows.iter()
            .map(|r| (Cell::Vertex(r.vertex), Cell::Edge(r.edge))),
    )
}

/// The `(vertex, edge)` rows `rows`, and the edge-edge record of
/// `edge_touch`'s overlap, as records of `body`: the overlap is a pair
/// whose interiors meet, owed its own record (D1), which its two
/// bounds' records confirm.
fn with_overlap(body: &Body<f64>, rows: &[Rest]) -> ContactRecords {
    let a_edge = edge_between(body, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let c_edge = edge_between(body, [0.5, 0.0, 0.0], [1.5, 0.0, 0.0]);
    common::records(
        body,
        rows.iter()
            .map(|r| (Cell::Vertex(r.vertex), Cell::Edge(r.edge)))
            .chain([(Cell::Edge(a_edge), Cell::Edge(c_edge))]),
    )
}

/// The two records `edge_touch` needs, in the order its bounds come.
fn edge_touch_records(body: &Body<f64>) -> [Rest; 2] {
    let a_edge = edge_between(body, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let c_edge = edge_between(body, [0.5, 0.0, 0.0], [1.5, 0.0, 0.0]);
    [
        ve(vertex_at(body, [0.5, 0.0, 0.0]), a_edge),
        ve(vertex_at(body, [1.0, 0.0, 0.0]), c_edge),
    ]
}

/// **Unrecorded direction.** With no records, both resting vertices
/// and the overlap between them refuse; with both records and the
/// overlap's own the body certifies, and without the overlap's the
/// overlap refuses; with one, its own event and the overlap it bounds
/// refuse and the other event does not. Red when pass 2, or the overlap's
/// one-vertex bound, reads only the face rung and never the record.
#[test]
fn a_vertex_on_edge_record_backs_its_event_and_the_overlap_it_bounds() {
    let body = edge_touch();
    let [at_a, at_c] = edge_touch_records(&body);
    let on_edge = |es: &[ValidationError]| -> Vec<(VertexKey, EdgeKey)> {
        es.iter()
            .filter_map(|e| match e {
                ValidationError::UnrecordedContact {
                    contact: CensusContact::VertexOnEdge { vertex, edge },
                    ..
                } => Some((*vertex, *edge)),
                _ => None,
            })
            .collect()
    };
    let overlaps = |es: &[ValidationError]| {
        es.iter()
            .filter(|e| {
                matches!(
                    e,
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeEdgeOverlap { .. },
                        ..
                    }
                )
            })
            .count()
    };

    let none = errors(&body, &ContactRecords::default());
    let mut found = on_edge(&none);
    found.sort();
    let mut want = vec![(at_a.vertex, at_a.edge), (at_c.vertex, at_c.edge)];
    want.sort();
    assert_eq!(
        found, want,
        "no records: both resting vertices refuse: {none:?}"
    );
    assert_eq!(
        overlaps(&none),
        1,
        "no records: the overlap refuses: {none:?}"
    );

    let both = with_overlap(&body, &[at_a, at_c]);
    assert_eq!(
        errors(&body, &both),
        vec![],
        "both records: the body certifies"
    );
    let bounds_alone = errors(&body, &records(&body, &[at_a, at_c]));
    assert_eq!(
        (overlaps(&bounds_alone), bounds_alone.len()),
        (1, 1),
        "both bounds but no edge-edge record: the overlap refuses: {bounds_alone:?}"
    );

    for (kept, dropped) in [(at_a, at_c), (at_c, at_a)] {
        let one = with_overlap(&body, &[kept]);
        let es = errors(&body, &one);
        assert_eq!(
            on_edge(&es),
            vec![(dropped.vertex, dropped.edge)],
            "one record: only the other event refuses: {es:?}"
        );
        assert_eq!(
            overlaps(&es),
            1,
            "one record: the overlap it bounds refuses: {es:?}"
        );
    }
}

/// **Stale direction.** A record whose vertex does not rest on the
/// edge, whose vertex ends the edge, or whose edge is dead is stale,
/// typed as the vertex-on-edge kind. Red when the confirm pass leaves
/// the kind out, witnesses a record from the line alone (the first far
/// vertex is on `a`'s bottom-front line, outside its span), or from the
/// span alone (the third projects inside the span, off the line).
#[test]
fn a_vertex_on_edge_record_without_its_event_is_stale() {
    let body = edge_touch();
    let records = edge_touch_records(&body);
    let a_edge = records[0].edge;
    for (label, body, bad) in [
        (
            "on the line, past the span",
            &body,
            ve(vertex_at(&body, [1.5, 0.0, 0.0]), a_edge),
        ),
        (
            "off the line",
            &body,
            ve(vertex_at(&body, [1.5, -1.0, -1.0]), a_edge),
        ),
        (
            "off the line, inside the span",
            &body,
            ve(vertex_at(&body, [0.5, -1.0, -1.0]), a_edge),
        ),
    ] {
        let set = with_overlap(body, &[records.as_slice(), &[bad]].concat());
        let es = errors(body, &set);
        assert_eq!(
            es,
            vec![ValidationError::StaleContactDeclaration {
                declaration: StaleDeclaration::VertexOnEdge {
                    vertex: bad.vertex,
                    edge: bad.edge,
                },
            }],
            "{label}"
        );
    }
    // A vertex ending the edge is incident to it: structure, which no
    // record can name.
    let end = vertex_at(&body, [0.0, 0.0, 0.0]);
    assert_eq!(
        topo::Contact::new(&body, Cell::Vertex(end), Cell::Edge(a_edge)),
        Err(ContactPairError::Incident([
            Cell::Vertex(end),
            Cell::Edge(a_edge)
        ])),
        "the edge's own end"
    );
}

/// **The edge-on-face bound a record holds.** A wedge's apex edge
/// lies in the cube's x = 1 face, from (1, 0.5, 0.5), which rests in
/// the face, to (1, 0.5, 1), which rests on the face's top edge. The
/// overlap's upper bound is the wedge's vertex there, backed by its
/// `(vertex, edge)` record onto an edge that bounds the face. Red when
/// the edge-on-face bound reads v-on-f and v-v records only: the
/// overlap refuses `UnrecordedContact` with both records present.
#[test]
fn an_edge_on_face_overlap_ending_on_the_faces_edge_is_bounded_by_the_record() {
    let tol = Tol::witness();
    let mut body = common::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let wedge = common::prism_z::<f64>(&[(1.0, 0.5), (2.0, 0.2), (2.0, 0.8)], 0.5, 1.0, tol);
    topo::graft_disjoint_all_keyed(&mut body, &wedge.body).unwrap();
    let low = vertex_at(&body, [1.0, 0.5, 0.5]);
    let high = vertex_at(&body, [1.0, 0.5, 1.0]);
    let side = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            let outer = body.get_face(f).unwrap().outer;
            let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
                return false;
            };
            body.loop_cycle(first)
                .unwrap()
                .iter()
                .all(|&h| point(&body, body.get_half_edge(h).unwrap().start)[0] == 1.0)
        })
        .expect("the cube's x = 1 face");
    let rim = edge_between(&body, [1.0, 0.0, 1.0], [1.0, 1.0, 1.0]);
    let records = common::records(
        &body,
        [
            (Cell::Vertex(low), Cell::Face(side)),
            (Cell::Vertex(high), Cell::Edge(rim)),
        ],
    );
    assert_eq!(
        errors(&body, &records),
        vec![],
        "both records: the seat certifies"
    );
    let without = common::records(&body, [(Cell::Vertex(low), Cell::Face(side))]);
    let es = errors(&body, &without);
    assert!(
        es.iter().any(|e| matches!(
            e,
            ValidationError::UnrecordedContact {
                contact: CensusContact::VertexOnEdge { vertex, edge },
                ..
            } if (*vertex, *edge) == (high, rim)
        )),
        "without the record its event refuses: {es:?}"
    );
}

/// `a ∪ c` of [`edge_touch`]'s bricks: the union splits each rim where
/// the other's corner rests, and its output stage's join makes each rim
/// one edge again, so its two v-v records become `(vertex, edge)`
/// records.
fn joined_edge_touch(tol: Tol) -> topo::BooleanBody<f64> {
    let a = common::finished(
        "a",
        common::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    let c = common::finished(
        "c",
        common::brick::<f64>((0.5, 1.5), (-1.0, 0.0), (-1.0, 0.0), tol),
        tol,
    );
    let topo::BooleanResult::Body(y) = topo::union(&a, &c, tol).expect("a ∪ c") else {
        panic!("a ∪ c came back empty");
    };
    y
}

/// The two end points of `edge`, in `he_plus`-forward order.
fn ends_unsorted(body: &Body<f64>, edge: EdgeKey) -> [[f64; 3]; 2] {
    <[_; 2]>::from(body.edge_vertices(edge).expect("a live edge")).map(|v| point(body, v))
}

/// The two end points of `edge`, sorted.
fn ends(body: &Body<f64>, edge: EdgeKey) -> [[f64; 3]; 2] {
    let mut ends = ends_unsorted(body, edge);
    ends.sort_by(|p, q| p.partial_cmp(q).unwrap());
    ends
}

/// **Edge-split lineage**: a carried `(vertex, edge)` record lands on
/// the piece of its split edge the vertex rests on. `c`'s corner
/// (0.5, 0, 0) rests on `a`'s joined rim x∈(0, 1), and `a`'s corner
/// (1, 0, 0) on `c`'s, x∈(0.5, 1.5). A slab across one rim, clear of
/// the other brick, splits it at two points on one side of the corner,
/// and the record follows the corner onto the piece between the
/// nearer cut and the rim's far end: (0.3, 0, 0)–(1, 0, 0), and
/// (0.5, 0, 0)–(1.2, 0, 0). The result certifies 3′ with the carried
/// records. Red when the record stays on the edge's original key: the
/// piece it names does not hold the corner (`StaleContactDeclaration`),
/// and the corner's event is unrecorded. Both slabs read "past the
/// split"; the next row reads both sides and the split vertex itself.
#[test]
fn a_vertex_on_edge_record_follows_its_vertex_onto_a_piece_of_a_split_edge() {
    let tol = Tol::witness();
    let y = joined_edge_touch(tol);
    for (at, rim, slab, piece) in [
        (
            [0.5, 0.0, 0.0],
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            (0.2, 0.3),
            [[0.3, 0.0, 0.0], [1.0, 0.0, 0.0]],
        ),
        (
            [1.0, 0.0, 0.0],
            [[0.5, 0.0, 0.0], [1.5, 0.0, 0.0]],
            (1.2, 1.3),
            [[0.5, 0.0, 0.0], [1.2, 0.0, 0.0]],
        ),
    ] {
        let corner = vertex_at(&y.body, at);
        let (_, joined) = y
            .contacts()
            .vertex_edge()
            .find(|&(v, _)| v == corner)
            .expect("the join leaves the corner's (vertex, edge) record");
        assert_eq!(ends(&y.body, joined), rim, "the joined rim");
        let s = common::finished(
            "slab",
            common::brick::<f64>(slab, (-0.5, 0.5), (-0.5, 0.5), tol),
            tol,
        );
        let topo::BooleanResult::Body(out) =
            united(&y.body, &s, tol).unwrap_or_else(|e| panic!("slab {slab:?}: {e:?}"))
        else {
            panic!("slab {slab:?}: empty");
        };
        let onto: Vec<_> = out
            .contacts()
            .vertex_edge()
            .filter(|&(v, _)| v == corner)
            .map(|(_, e)| ends(&out.body, e))
            .collect();
        assert_eq!(
            onto,
            vec![piece],
            "slab {slab:?}: the corner's record lands on its piece"
        );
        assert_eq!(
            errors(&out.body, out.contacts()),
            vec![],
            "slab {slab:?}: the result certifies"
        );
    }
}

/// **Edge-split lineage on both sides of a split, and at it.** `c`, a
/// corner prism hanging below `b` = x∈(0, 1), y∈(−0.5, 0.5),
/// z∈(0, 1), touches `b`'s edge along y at the origin; `b ∪ c`, joined,
/// holds the corner's `(vertex, edge)` record on that edge, whichever
/// way the edge runs. A slab across the edge clear of `c` splits it
/// twice on one side of the corner: at y∈(0.2, 0.3) the record stays on
/// the piece from (0, −0.5, 0), at y∈(−0.3, −0.2) it moves to the piece
/// to (0, 0.5, 0) — one of the two reads "before the split" and the
/// other "past it", in either edge direction. A slab whose face y = 0
/// cuts the edge at the corner itself turns the record into a v-v
/// record with the split's vertex. Every result certifies 3′. Red when
/// lineage never moves a record, always moves it, or reads the split
/// vertex as a side (the piece then does not hold the corner, or the
/// corner sits on the split vertex unrecorded).
///
/// Not pinned: the in-band arm (`VertexOnVertex`). A corner within ε
/// of a split vertex along the edge is also within ε of it in space,
/// and the reduction's own coincidence test meets that first.
#[test]
fn a_vertex_on_edge_record_stays_before_a_split_moves_past_it_and_meets_it() {
    let tol = Tol::witness();
    // A right-handed triple with every ray below z = 0: the prism
    // touches `b` at its corner alone.
    let rays = [[1.0, 0.3, -1.0], [1.0, -0.3, -1.0], [0.2, 0.0, -1.0]];
    let c = crate::union_flush_onto_edge_contact::corner_prism(rays, 0.5, tol);
    let b = common::finished(
        "b",
        common::brick::<f64>((0.0, 1.0), (-0.5, 0.5), (0.0, 1.0), tol),
        tol,
    );
    let topo::BooleanResult::Body(y) = topo::union(&b, &c, tol).expect("b ∪ c") else {
        panic!("b ∪ c came back empty");
    };
    let corner = vertex_at(&y.body, [0.0, 0.0, 0.0]);
    assert_eq!(
        y.contacts()
            .vertex_edge()
            .map(|(v, e)| (v, ends(&y.body, e)))
            .collect::<Vec<_>>(),
        vec![(corner, [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]])],
        "the join leaves the corner's record on b's edge"
    );
    let near = |p: [[f64; 3]; 2], q: [[f64; 3]; 2]| {
        p.iter()
            .flatten()
            .zip(q.iter().flatten())
            .all(|(x, y)| (x - y).abs() < 1e-12)
    };
    for (slab, piece) in [
        ((0.2, 0.3), Some([[0.0, -0.5, 0.0], [0.0, 0.2, 0.0]])),
        ((-0.3, -0.2), Some([[0.0, -0.2, 0.0], [0.0, 0.5, 0.0]])),
        ((0.0, 0.3), None),
    ] {
        // The cut at the corner keeps clear of `c` by staying above
        // z = 0; its bottom is then flush with `b`'s.
        let z = if piece.is_some() {
            (-0.5, 0.5)
        } else {
            (0.0, 0.5)
        };
        let s = common::finished("slab", common::brick::<f64>((-0.5, 0.5), slab, z, tol), tol);
        let topo::BooleanResult::Body(out) =
            united(&y.body, &s, tol).unwrap_or_else(|e| panic!("slab {slab:?}: {e:?}"))
        else {
            panic!("slab {slab:?}: empty");
        };
        let onto: Vec<_> = out
            .contacts()
            .vertex_edge()
            .filter(|&(v, _)| v == corner)
            .map(|(_, e)| ends(&out.body, e))
            .collect();
        match piece {
            Some(piece) => assert!(
                onto.len() == 1 && near(onto[0], piece),
                "slab {slab:?}: the corner's record lands on {piece:?}, got {onto:?}"
            ),
            None => {
                assert!(
                    onto.is_empty(),
                    "slab {slab:?}: no (vertex, edge) record: {onto:?}"
                );
                assert!(
                    out.contacts().vertex_vertex().any(|(a, b)| {
                        let other = if a == corner {
                            b
                        } else if b == corner {
                            a
                        } else {
                            return false;
                        };
                        point(&out.body, other) == [0.0, 0.0, 0.0]
                    }),
                    "slab {slab:?}: the corner pairs with the split's vertex: {:?}",
                    out.contacts()
                );
            }
        }
        assert_eq!(
            errors(&out.body, out.contacts()),
            vec![],
            "slab {slab:?}: the result certifies"
        );
    }
}

/// The unit cube and a box touching it at one point, (0.5, 0, 1): the
/// box's edge runs along (0, 1, 1)/√2 through that point, which is its
/// own edge's midpoint, and its material opens away from the cube on
/// both sides of the cube's top-front edge, so the two edges cross skew
/// there and the bodies meet nowhere else. Built by the boolean: the
/// union crosses the two edges and records the two
/// vertices it cut them at.
fn skew_crossing(tol: Tol) -> topo::BooleanBody<f64> {
    let cube = common::finished(
        "cube",
        common::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let (u, v, w) = ([-r, -0.5, 0.5], [r, -0.5, 0.5], [0.0, r, r]);
    let box_ = common::finished(
        "box",
        common::mapped_cube::<f64>(
            |x, y, z| {
                let at = |k: usize| 0.5 * (x * u[k] + y * v[k] + (z - 0.5) * w[k]);
                geom_core::Point3::new(0.5 + at(0), at(1), 1.0 + at(2))
            },
            tol,
        ),
        tol,
    );
    let topo::BooleanResult::Body(out) = topo::union(&cube, &box_, tol).expect("cube ∪ box")
    else {
        panic!("cube ∪ box came back empty");
    };
    out
}

/// **A crossing the join makes is an edge-edge record.** The union of
/// [`skew_crossing`] cuts each edge at (0.5, 0, 1), where they cross,
/// and its output stage joins both cut vertices away: each edge is
/// whole again and the crossing's v-v record is an edge-edge record on
/// the two edges, which backs the crossing at rest. Red when the output
/// stage does not join (two joinable vertices and their v-v record are
/// left), and when a pair landing on two edges records nothing: 3′
/// refuses `EdgeEdgeCross` at the crossing (no vertex is left there for
/// any other record to name).
#[test]
fn a_crossing_the_join_makes_is_an_edge_edge_record() {
    let tol = Tol::witness();
    let joined = skew_crossing(tol);
    assert_eq!(joined.naming.edge_joins.len(), 2, "both cut vertices join");
    assert_eq!(
        topo::joinable_vertices(
            &joined.body,
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap()
        )
        .unwrap(),
        vec![],
        "no joinable vertex is left"
    );
    let cube_edge = edge_between(&joined.body, [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]);
    assert!(
        joined.contacts().vertex_vertex().next().is_none(),
        "no vertex is left at the crossing"
    );
    assert!(
        joined
            .contacts()
            .edge_edge()
            .any(|(a, b)| a == cube_edge || b == cube_edge),
        "the crossing is an edge-edge record on the cube's edge: {:?}",
        joined.contacts()
    );
    assert_eq!(
        errors(&joined.body, joined.contacts()),
        vec![],
        "the joined union certifies"
    );
}

/// [`skew_crossing`]'s records carried into `y ∪ slab`, as a recipe
/// re-entering `y` hands them back.
fn crossing_into(y: &topo::BooleanBody<f64>, slab: (f64, f64), tol: Tol) -> topo::BooleanBody<f64> {
    let s = common::finished(
        "slab",
        common::brick::<f64>(slab, (-0.5, 0.5), (0.5, 1.5), tol),
        tol,
    );
    let topo::BooleanResult::Body(out) =
        united(&y.body, &s, tol).unwrap_or_else(|e| panic!("slab {slab:?}: {e:?}"))
    else {
        panic!("slab {slab:?}: empty");
    };
    out
}

/// **An edge-edge record carries into a later op, onto the piece of a
/// split edge that holds the crossing.** [`skew_crossing`]'s record is
/// carried into a union with a slab over the cube's top-front edge,
/// clear of the box. A slab at x∈(0.9, 0.95) leaves the edge whole
/// past the crossing: the record stays on the edge it named, cut back
/// to (0, 0, 1)–(0.9, 0, 1). A slab at x∈(0.02, 0.08) splits the edge
/// before the crossing: the record moves to the piece
/// (0.08, 0, 1)–(1, 0, 1). Each result certifies 3′. Red when the door
/// drops carried edge-edge rows (the crossing is unrecorded:
/// `EdgeEdgeCross`), and when split lineage leaves the record on the
/// split edge's own key (the slab before the crossing: the record names
/// the leading piece, which the box does not cross, and is stale).
#[test]
fn an_edge_edge_record_carries_onto_the_piece_of_a_split_edge_that_holds_it() {
    let tol = Tol::witness();
    let y = skew_crossing(tol);
    assert_eq!(
        y.contacts().edge_edge().count(),
        1,
        "the crossing's record: {:?}",
        y.contacts()
    );
    for (slab, piece) in [
        ((0.9, 0.95), ([0.0, 0.0, 1.0], [0.9, 0.0, 1.0])),
        ((0.02, 0.08), ([0.08, 0.0, 1.0], [1.0, 0.0, 1.0])),
    ] {
        let out = crossing_into(&y, slab, tol);
        let held = edge_between(&out.body, piece.0, piece.1);
        assert!(
            out.contacts()
                .edge_edge()
                .any(|(a, b)| a == held || b == held),
            "slab {slab:?}: the record lands on {piece:?}: {:?}",
            out.contacts()
        );
        assert_eq!(
            errors(&out.body, out.contacts()),
            vec![],
            "slab {slab:?}: the result certifies"
        );
    }
}

/// **A split that lands on the crossing turns the edge-edge record into
/// a vertex-on-edge record.** [`skew_crossing`]'s record carried into a
/// union with a slab one of whose faces is the plane x = 0.5, through
/// the crossing: the slab splits the cube's top-front edge at (0.5, 0,
/// 1), on the box's edge, which lies in that plane and stays whole. The
/// split's vertex is recorded on the box's edge, a vertex-on-edge
/// record, and each result certifies 3′, the slab on either side of the
/// crossing. A slab across it, x∈(0.3, 0.7), buries the crossing in its
/// material: no record is left there, and the result certifies. Red
/// when split lineage drops a minted vertex that rests on the other
/// edge (3′ refuses `VertexOnEdge` there).
#[test]
fn a_split_at_the_crossing_records_its_vertex_on_the_other_edge() {
    let tol = Tol::witness();
    let y = skew_crossing(tol);
    let across = crossing_into(&y, (0.3, 0.7), tol);
    assert_eq!(
        across.contacts(),
        &ContactRecords::default(),
        "the slab buries the crossing"
    );
    assert_eq!(errors(&across.body, across.contacts()), vec![]);
    for slab in [(0.5, 0.6), (0.4, 0.5), (0.5, 0.95)] {
        let out = crossing_into(&y, slab, tol);
        let at_crossing: Vec<_> = out
            .contacts()
            .vertex_edge()
            .filter(|&(v, _)| same(point(&out.body, v), [0.5, 0.0, 1.0]))
            .collect();
        assert_eq!(
            at_crossing.len(),
            1,
            "slab {slab:?}: one vertex-on-edge record at the crossing: {:?}",
            out.contacts()
        );
        assert_eq!(
            errors(&out.body, out.contacts()),
            vec![],
            "slab {slab:?}: the result certifies"
        );
    }
}

/// **A split that lands on the other edge's end turns that end's
/// vertex-on-edge record into a vertex-vertex record.** Two boxes
/// touching along a collinear overlap: `a`'s top-front edge runs
/// x∈[0, 1] and `b`'s bottom-back edge x∈[0.5, 1.5], both on y = 0,
/// z = 1, and the union leaves both edges whole with a vertex-on-edge
/// record at each bound and the overlap's edge-edge record. All three
/// are carried into a union with a thin plate tilted off the axes whose
/// face passes through `a`'s end (1, 0, 1) and that enters only `b`: the
/// plate splits `b`'s edge there, and the split's vertex meets `a`'s end
/// vertex. The bound at (1, 0, 1) lands on that pair, citing the bound's
/// own record (the minted vertex is an image of `b`'s edge, D1), and the
/// result certifies 3′. Red when the carry reads the split edge's
/// pieces alone (3′ refuses `VertexVertex` there).
#[test]
fn a_split_at_the_other_edges_end_records_a_vertex_vertex_pair() {
    let tol = Tol::witness();
    let a = common::finished(
        "a",
        common::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    let b = common::finished(
        "b",
        common::brick::<f64>((0.5, 1.5), (-1.0, 0.0), (1.0, 2.0), tol),
        tol,
    );
    let topo::BooleanResult::Body(y) = topo::union(&a, &b, tol).expect("a ∪ b") else {
        panic!("a ∪ b came back empty");
    };
    assert_eq!(
        y.contacts().vertex_edge().count(),
        2,
        "a bound at each end of the overlap"
    );
    // The plate: a 0.8 × 0.8 × 0.1 slab whose face is the plane through
    // (1, 0, 1) with normal n ∝ (1, −0.3, 0.3); `a` lies wholly on the
    // face's back side, touching it only at (1, 0, 1).
    let unit = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        v.map(|c| c / l)
    };
    let cross = |p: [f64; 3], q: [f64; 3]| {
        [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ]
    };
    let n = unit([1.0, -0.3, 0.3]);
    let u = unit(cross(n, [0.0, 0.0, 1.0]));
    let v = cross(n, u);
    let plate = common::finished(
        "plate",
        common::mapped_cube::<f64>(
            |x, yy, z| {
                let at = |k: usize| {
                    [1.0, 0.0, 1.0][k]
                        + 0.8 * ((x - 0.5) * u[k] + (yy - 0.5) * v[k])
                        + 0.1 * z * n[k]
                };
                geom_core::Point3::new(at(0), at(1), at(2))
            },
            tol,
        ),
        tol,
    );
    let near_end = y
        .contacts()
        .rows()
        .iter()
        .position(|r| {
            matches!(r.cells(), [topo::Cell::Vertex(v), topo::Cell::Edge(_)]
                if same(point(&y.body, v), [1.0, 0.0, 1.0]))
        })
        .expect("the bound at (1, 0, 1)");
    let topo::BooleanResult::Body(out) = united(&y.body, &plate, tol).expect("y ∪ plate") else {
        panic!("y ∪ plate came back empty");
    };
    let at_end = |k: VertexKey| same(point(&out.body, k), [1.0, 0.0, 1.0]);
    let record = u32::try_from(near_end).unwrap();
    assert!(
        out.contacts().rows().iter().any(|r| {
            matches!(r.cells(), [topo::Cell::Vertex(a), topo::Cell::Vertex(b)]
                if at_end(a) && at_end(b))
                && r.cites
                    .iter()
                    .any(|c| c == topo::Backing::Carried { input: 0, record })
        }),
        "a vertex-vertex record at (1, 0, 1) citing the bound there: {:?}",
        out.contacts()
    );
    assert_eq!(
        errors(&out.body, out.contacts()),
        vec![],
        "the result certifies"
    );
}

/// **A carried edge-edge row is validated at the door**, as its
/// siblings are, and a pair naming one edge twice is no record at all.
/// No gate confirms such a row, so the operand holds it unconfirmed
/// (`topo::test_support::unconfirmed`). Red when the door reads carried
/// e-e rows unchecked.
#[test]
fn a_carried_edge_edge_row_whose_key_does_not_resolve_refuses_at_the_door() {
    let tol = Tol::witness();
    let y = skew_crossing(tol);
    let s = common::finished(
        "slab",
        common::brick::<f64>((0.02, 0.08), (-0.5, 0.5), (0.5, 1.5), tol),
        tol,
    );
    let (live, _) = y
        .contacts()
        .edge_edge()
        .next()
        .expect("the crossing's record");
    let row = topo::Contact::new(&y.body, Cell::Edge(live), Cell::Edge(EdgeKey::default()))
        .expect("a dangling key bounds nothing");
    let held = topo::test_support::unconfirmed::holding(
        &y.body,
        [topo::Cited::new(row, topo::Cites::decided(0))]
            .into_iter()
            .collect(),
    );
    let got = united(&held, &s, tol).map(|_| ());
    assert!(
        matches!(
            got,
            Err(topo::BooleanError::InvalidInput {
                operand: topo::Operand::A,
                what: "a carried record's edge key does not resolve",
            })
        ),
        "a dangling edge key: {got:?}"
    );
    assert_eq!(
        topo::Contact::new(&y.body, Cell::Edge(live), Cell::Edge(live)),
        Err(topo::ContactPairError::OneCell(Cell::Edge(live))),
        "a pair naming one edge twice is no record to carry"
    );
}

/// **Edge-edge records at the census, both directions.** Without its
/// record the joined crossing refuses `EdgeEdgeCross`; a record on two
/// edges whose interiors do not meet is stale, typed as the edge-edge
/// kind; and a record on [`edge_touch`]'s two overlapping edges is
/// witnessed by the overlap. Red when the crossing lane ignores the
/// record, the confirm pass leaves the kind out, or the confirm reads an
/// overlap as no meeting.
#[test]
fn an_edge_edge_record_backs_its_crossing_and_is_stale_without_one() {
    let tol = Tol::witness();
    let joined = skew_crossing(tol);
    let unrecorded: ContactRecords = joined
        .contacts()
        .rows()
        .iter()
        .filter(|c| !matches!(c.kind(), topo::ContactKind::EdgeEdge(..)))
        .cloned()
        .collect();
    let es = errors(&joined.body, &unrecorded);
    assert!(
        es.iter().any(|e| matches!(
            e,
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeEdgeCross { .. },
                ..
            }
        )),
        "without its record the crossing refuses: {es:?}"
    );
    let apart = topo::Contact::new(
        &joined.body,
        Cell::Edge(edge_between(&joined.body, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0])),
        Cell::Edge(edge_between(&joined.body, [0.0, 1.0, 1.0], [1.0, 1.0, 1.0])),
    )
    .unwrap();
    let mut stale = joined.contacts().clone();
    stale.extend([topo::Cited::new(apart, topo::Cites::decided(0))]);
    let topo::ContactKind::EdgeEdge(apart_a, apart_b) = apart.kind() else {
        unreachable!("two edges")
    };
    assert_eq!(
        errors(&joined.body, &stale),
        vec![ValidationError::StaleContactDeclaration {
            declaration: StaleDeclaration::EdgeEdge {
                a: apart_a,
                b: apart_b,
            },
        }],
        "a record whose edges do not meet is stale"
    );
    let body = edge_touch();
    let [at_a, at_c] = edge_touch_records(&body);
    let mut overlap = records(&body, &[at_a, at_c]);
    overlap.extend(
        common::records(&body, [(Cell::Edge(at_a.edge), Cell::Edge(at_c.edge))])
            .rows()
            .iter()
            .cloned(),
    );
    assert_eq!(
        errors(&body, &overlap),
        vec![],
        "an overlap witnesses its record"
    );
}

/// **A carried `(vertex, edge)` row is validated at the door**, as its
/// v-v and v-on-f siblings are: a key that does not resolve in its
/// operand, held unconfirmed (`topo::test_support::unconfirmed`),
/// refuses `InvalidInput` before anything runs. Red when
/// the door reads carried v-on-e rows unchecked (the row would reach the
/// substitution door and leave silently).
#[test]
fn a_carried_vertex_on_edge_row_whose_key_does_not_resolve_refuses_at_the_door() {
    let tol = Tol::witness();
    let y = joined_edge_touch(tol);
    let corner = vertex_at(&y.body, [0.5, 0.0, 0.0]);
    let s = common::finished(
        "slab",
        common::brick::<f64>((0.2, 0.3), (-0.5, 0.5), (-0.5, 0.5), tol),
        tol,
    );
    let row = topo::Contact::new(
        &y.body,
        Cell::Vertex(corner),
        Cell::Edge(EdgeKey::default()),
    )
    .expect("a dangling key bounds nothing");
    let held = topo::test_support::unconfirmed::holding(
        &y.body,
        [topo::Cited::new(row, topo::Cites::decided(0))]
            .into_iter()
            .collect(),
    );
    let got = united(&held, &s, tol).map(|_| ());
    assert!(
        matches!(
            got,
            Err(topo::BooleanError::InvalidInput {
                operand: topo::Operand::A,
                what: "a carried record's edge key does not resolve",
            })
        ),
        "{got:?}"
    );
}

/// **The edge-on-face bound where the face's own vertex rests on the
/// edge.** A wedge's apex edge lies along the cube's top-face diagonal
/// from (−0.5, −0.5, 1) to (0.5, 0.5, 1): it enters the face at the
/// face's corner (0, 0, 1), which rests on the edge's interior, and ends
/// at a vertex inside the face. With the corner's `(vertex, edge)`
/// record and the end's vertex-on-face record, the overlap is bounded at
/// both ends and the body certifies. Red when the edge-on-face bound
/// where the edge holds no vertex reads only the face rung: the overlap
/// refuses `EdgeFaceOverlap` though its event is recorded.
#[test]
fn an_edge_on_face_bound_at_the_faces_vertex_is_bounded_by_its_record() {
    let tol = Tol::witness();
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let mut wedge = Body::<f64>::new();
    common::prism_ops(
        &mut wedge,
        &[(0.0, 0.0), (0.2, 0.3), (-0.2, 0.3)],
        (-r, r),
        |a, b, t| geom_core::Point3::new(r * (t - a), r * (t + a), 1.0 + b),
        common::FaceGeometry::Certified,
        tol,
    );
    common::describe_as_intersections(&mut wedge, tol);
    let mut body = common::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    topo::graft_disjoint_all_keyed(&mut body, &wedge).unwrap();
    let corner = vertex_at(&body, [0.0, 0.0, 1.0]);
    let apex = edge_between(&body, [-0.5, -0.5, 1.0], [0.5, 0.5, 1.0]);
    let end = vertex_at(&body, [0.5, 0.5, 1.0]);
    let top = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            let outer = body.get_face(f).unwrap().outer;
            let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
                return false;
            };
            let corners: Vec<_> = body
                .loop_cycle(first)
                .unwrap()
                .iter()
                .map(|&h| point(&body, body.get_half_edge(h).unwrap().start))
                .collect();
            corners.len() == 4 && corners.iter().all(|p| (p[2] - 1.0).abs() < 1e-12)
        })
        .expect("the cube's top");
    let records = common::records(
        &body,
        [
            (Cell::Vertex(end), Cell::Face(top)),
            (Cell::Vertex(corner), Cell::Edge(apex)),
        ],
    );
    assert_eq!(
        errors(&body, &records),
        vec![],
        "both bounds recorded: the seat certifies"
    );
}

/// A division of a hand lineage into `pieces` and the cells `minted`
/// between them, nothing removed.
fn divided(pieces: Vec<Cell>, minted: Vec<Cell>) -> topo::Fate {
    topo::Fate::Divided(topo::Division {
        pieces,
        minted,
        removed: vec![],
    })
}

/// **A kept pair the census reads as contradicted is unread.** Two
/// bricks in one arena, one inside the other's footprint, their bottoms
/// on one plane with one sense, and a face–face record of the two
/// bottoms through a hand lineage that divides the first into itself:
/// the census finds the touch but contradicts the record's class, and
/// the carry refuses `Unread` rather than land or consume. Only a
/// removed member's reading takes a contradicted touch as found. Red
/// where that reading leaks to kept pairs.
#[test]
fn a_kept_pair_read_as_contradicted_is_unread() {
    let tol = Tol::witness();
    let mut body: Body<f64> = common::brick((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol);
    let inner: Body<f64> = common::brick((0.5, 1.5), (0.5, 1.5), (0.0, 0.5), tol);
    topo::graft_disjoint_all_keyed(&mut body, &inner).unwrap();
    let bottoms: Vec<Cell> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(
                body.face_surface(f),
                Ok(topo::Surface::Plane { frame, .. })
                    if frame.axis().z == -1.0 && frame.origin().z == 0.0
            )
        })
        .map(Cell::Face)
        .collect();
    let [x, y] = bottoms[..] else {
        panic!("two bottoms: {bottoms:?}")
    };
    let one = common::records(&body, [(x, y)]);
    let lineage = topo::Lineage::new()
        .with(x, divided(vec![x], vec![]))
        .unwrap();
    let got = one.carried_through(
        0,
        &lineage,
        &body,
        geom_core::Band::linear(tol).unwrap(),
        Some(topo::RegionLane::certified()),
    );
    assert!(
        matches!(got, Err(topo::CarryRefusal::Unread { record: 0, .. })),
        "the contradicted kept pair is unread: {got:?}"
    );
}

/// The face on z = 0 of `body` facing up (+z) or down (−z) that has a
/// boundary point within 0.5 of `x_mid` in x.
fn z0_face(body: &Body<f64>, x_mid: f64, up: bool) -> Cell {
    let fs: Vec<Cell> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(
                body.face_surface(f),
                Ok(topo::Surface::Plane { frame, .. })
                    if frame.origin().z == 0.0
                        && frame.axis().z == if up { 1.0 } else { -1.0 }
            )
        })
        .filter(|&f| {
            body.half_edges().any(|(h, _)| {
                body.face_of_half_edge(h) == Some(f)
                    && body
                        .half_edge_start_point(h)
                        .is_some_and(|p| (p.x - x_mid).abs() <= 0.5)
            })
        })
        .map(Cell::Face)
        .collect();
    let [f] = fs[..] else {
        panic!("one face at x={x_mid} up={up}: {fs:?}")
    };
    f
}

/// A face–face record of P's bottom (−z, x∈[0,1]) and Q's top (+z,
/// x∈[3,4]) on z = 0, apart, carried through a hand lineage that keeps
/// P's bottom as its one piece (or, `edge_piece`, P's top-front edge,
/// whose pair with Q's top reads with no region door) and names removed
/// the z = 0 face of a third brick R spanning `r_x`, above z = 0
/// (`r_up` false) or below it. Read through `region`.
fn removed_member_read(
    r_x: (f64, f64),
    r_up: bool,
    region: Option<topo::RegionLane<f64>>,
    edge_piece: bool,
) -> Result<usize, topo::CarryRefusal> {
    let tol = Tol::witness();
    let mut body: Body<f64> = common::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let q: Body<f64> = common::brick((3.0, 4.0), (0.0, 1.0), (-1.0, 0.0), tol);
    topo::graft_disjoint_all_keyed(&mut body, &q).unwrap();
    let x = z0_face(&body, 0.5, false);
    let y = z0_face(&body, 3.5, true);
    let r: Body<f64> = if r_up {
        common::brick(r_x, (0.0, 1.0), (-1.0, 0.0), tol)
    } else {
        common::brick(r_x, (0.0, 1.0), (0.0, 1.0), tol)
    };
    let Cell::Face(r_face) = z0_face(&r, f64::midpoint(r_x.0, r_x.1), r_up) else {
        unreachable!("z0_face finds a face")
    };
    let keys = topo::graft_disjoint_all_keyed(&mut body, &r).unwrap();
    let rf = Cell::Face(keys.face(r_face).expect("R's face grafted"));
    let one = common::records(&body, [(x, y)]);
    let lineage = topo::Lineage::new()
        .with(
            x,
            topo::Fate::Divided(topo::Division {
                pieces: vec![if edge_piece {
                    Cell::Edge(edge_between(&body, [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]))
                } else {
                    x
                }],
                minted: vec![],
                removed: vec![rf],
            }),
        )
        .unwrap();
    one.carried_through_removing(
        0,
        &lineage,
        &body,
        &[(&body, vec![rf])],
        geom_core::Band::linear(tol).unwrap(),
        region,
    )
    .map(|(c, _)| c.cell_pairs().count())
}

/// **A removed member consumes a record only where the touch is found
/// on it.** The record of `removed_member_read` lands on no kept pair.
/// A removed member far from both faces, facing up as Q's top does or
/// down, touches nothing: the record refuses `Stale` either way (the
/// census's sense door does not stand in for the overlap). A removed
/// member over Q's top, facing up as it does, holds the touch, though
/// the census would rule its sense out as a rest: the record is
/// consumed. Read through no region door, with a kept piece whose pair
/// reads without one, the removed member's overlap is unread and the
/// record refuses `Unread`. Red where a sense ruling counts as found
/// (the first), where it counts as not found (the second), and where an
/// unread reading counts as found (the third).
#[test]
fn a_removed_member_consumes_only_where_the_touch_is_found_on_it() {
    let certified = Some(topo::RegionLane::certified());
    for r_up in [true, false] {
        assert_eq!(
            removed_member_read((6.0, 7.0), r_up, certified, false),
            Err(topo::CarryRefusal::Stale { record: 0 }),
            "a removed member touching nothing, facing up: {r_up}"
        );
    }
    assert_eq!(
        removed_member_read((3.2, 3.8), true, certified, false),
        Ok(0),
        "a removed member over the touch, senses aligned, holds it"
    );
    assert!(
        matches!(
            removed_member_read((3.2, 3.8), true, None, true),
            Err(topo::CarryRefusal::Unread { record: 0, .. })
        ),
        "an unread removed member refuses"
    );
}

/// **What an op removed settles a touch that a kept piece leaves unread, and
/// the piece is handed back to be read.** P's bottom and Q's top overlap in a
/// strip 3ε wide, so whether they share an area does not decide. The record of
/// them, P's bottom kept as a piece of itself beside a removed member: over Q's
/// top the member holds the touch, nothing lands, and P's bottom is answered as
/// unread. Q's top is not: the op did not change it. Away from it the kept pair
/// refuses as unread. All of it holds of a face that the op made in P's place
/// too. Red where the kept pair refuses before the member is asked, where what
/// it left unread is not said, where a cell that the op did not cut is handed
/// back too, and where a new cell's pair that did not read is forgotten.
///
/// Where the two meet along a line alone they share no area, and that is
/// decided. The member settles the record and no piece is handed back; away
/// from it the record is stale. Red where such a pair is left unread.
#[test]
fn a_removed_member_settles_what_a_kept_piece_leaves_unread() {
    let tol = Tol::witness();
    let brick = |x, z| common::brick(x, (0.0, 1.0), z, tol);
    let overlaps = [(3.0 * tol.eps(), true), (0.0, false)];
    let member = [((1.2, 1.8), true), ((6.0, 7.0), false)];
    let each = (overlaps.into_iter())
        .flat_map(|by| member.map(|at| (by, at)))
        .flat_map(|(by, at)| [(by, at, false), (by, at, true)]);
    for ((by, in_band), (r_x, settled), new) in each {
        let what = format!("an overlap of {by}, the member at {r_x:?}, made {new}");
        let mut body: Body<f64> = brick((0.0, 1.0), (0.0, 1.0));
        let q = brick((1.0 - by, 2.0), (-1.0, 0.0));
        topo::graft_disjoint_all_keyed(&mut body, &q).unwrap();
        let (x, y) = (z0_face(&body, 0.0, false), z0_face(&body, 2.0, true));
        let r = brick(r_x, (0.0, 1.0));
        let Cell::Face(r_face) = z0_face(&r, r_x.0, false) else {
            unreachable!("z0_face finds a face")
        };
        let keys = topo::graft_disjoint_all_keyed(&mut body, &r).unwrap();
        let removed = Cell::Face(keys.face(r_face).expect("R's face grafted"));
        let fate = topo::Fate::Divided(topo::Division {
            pieces: if new { vec![] } else { vec![x] },
            minted: if new { vec![x] } else { vec![] },
            removed: vec![removed],
        });
        let got = common::records(&body, [(x, y)]).carried_through_removing(
            0,
            &topo::Lineage::new().with(x, fate).unwrap(),
            &body,
            &[(&body, vec![removed])],
            geom_core::Band::linear(tol).unwrap(),
            Some(topo::RegionLane::certified()),
        );
        if settled {
            let (records, unread) = got.expect("the member settles it");
            assert!(records.is_empty(), "nothing lands: {what}");
            // The piece, and not the face it rested on.
            let left = if in_band { vec![x] } else { vec![] };
            assert_eq!(unread, left, "{what}");
        } else {
            let refusal = if in_band {
                topo::CarryRefusal::Unread {
                    record: 0,
                    cells: topo::Contact::new(&body, x, y).unwrap().cells(),
                }
            } else {
                topo::CarryRefusal::Stale { record: 0 }
            };
            assert_eq!(got.map(|(c, _)| c.len()), Err(refusal), "{what}");
        }
    }
}

/// **Two corners that an op minted, one on the bound of each of two faces that
/// rest on each other, are held by that rest.** Q stands on P, flush. Each of
/// the two faces is divided, by a hand lineage, into itself and a corner minted
/// in it: the corners at one point of the rest's bound, and the record lands on
/// the two faces alone. The corners of two other bricks at one point elsewhere,
/// which no rest holds: the carry refuses the meeting, which nothing backs. Red
/// where two minted corners are never held, and where any rest holds them.
#[test]
fn two_minted_corners_are_held_by_a_rest_that_they_bound() {
    let tol = Tol::witness();
    let unit = (0.0, 1.0);
    let mut body: Body<f64> = common::brick(unit, unit, (-1.0, 0.0), tol);
    for (x, y, z) in [
        (unit, unit, unit),
        ((4.0, 5.0), unit, unit),
        ((5.0, 6.0), (1.0, 2.0), (1.0, 2.0)),
    ] {
        let more = common::brick(x, y, z, tol);
        topo::graft_disjoint_all_keyed(&mut body, &more).unwrap();
    }
    let (top, rest) = (z0_face(&body, 0.5, true), z0_face(&body, 0.5, false));
    // The two corners at `p`, one of each of the two bricks there.
    let corners = |p: [f64; 3]| {
        let at = |v: &topo::Vertex| {
            let q = body.get_point(v.point).expect("a stored point");
            [q.x, q.y, q.z] == p
        };
        let there = body.vertices().filter(|(_, v)| at(v));
        let there: Vec<Cell> = there.map(|(v, _)| Cell::Vertex(v)).collect();
        <[Cell; 2]>::try_from(there).expect("two corners")
    };
    let carried = |[a, b]: [Cell; 2]| {
        let into = |face, corner| {
            topo::Fate::Divided(topo::Division {
                pieces: vec![face],
                minted: vec![corner],
                removed: vec![],
            })
        };
        let lineage = topo::Lineage::new().with(top, into(top, a)).unwrap();
        let lineage = lineage.with(rest, into(rest, b)).unwrap();
        let one = common::records(&body, [(top, rest)]);
        let band = geom_core::Band::linear(tol).unwrap();
        let certified = Some(topo::RegionLane::certified());
        let carried = one.carried_through(0, &lineage, &body, band, certified);
        carried.map(|c| {
            c.rows()
                .iter()
                .map(|r| r.record.cells())
                .collect::<Vec<_>>()
        })
    };
    let faces = topo::Contact::new(&body, top, rest).unwrap().cells();
    assert_eq!(carried(corners([1.0, 1.0, 0.0])), Ok(vec![faces]));
    let elsewhere = carried(corners([5.0, 1.0, 1.0]));
    assert!(
        matches!(
            elsewhere,
            Err(topo::CarryRefusal::MintedMeeting { record: 0, .. })
        ),
        "a meeting that no rest holds: {elsewhere:?}"
    );
}

/// **A cell minted on the bound of a resting piece takes no record beside the
/// piece's own.** Q rests on P's top, z = 0, over P's edge at x = 1. P's top is
/// divided, by a hand lineage, with that edge as the cell minted in it. Where
/// the piece is P's top itself, whose rest on Q the edge bounds, the record
/// lands on the two faces alone. Where the piece is an edge that Q does not
/// reach, the minted edge holds what is left of the touch, and takes the
/// record. Red where the minted edge takes a second record of one rest, and
/// where a minted cell never takes one.
#[test]
fn a_cell_minted_on_a_resting_pieces_bound_takes_no_record_of_its_own() {
    let tol = Tol::witness();
    let mut body: Body<f64> = common::brick((0.0, 1.0), (0.0, 1.0), (-1.0, 0.0), tol);
    let q: Body<f64> = common::brick((0.5, 1.5), (0.2, 0.8), (0.0, 1.0), tol);
    topo::graft_disjoint_all_keyed(&mut body, &q).unwrap();
    let top = z0_face(&body, 0.5, true);
    let rest = z0_face(&body, 1.0, false);
    let bound = Cell::Edge(edge_between(&body, [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]));
    let far = Cell::Edge(edge_between(&body, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
    let one = common::records(&body, [(top, rest)]);
    let landed = |piece: Cell| {
        let fate = topo::Fate::Divided(topo::Division {
            pieces: vec![piece],
            minted: vec![bound],
            removed: vec![],
        });
        let lineage = topo::Lineage::new().with(top, fate).unwrap();
        let band = geom_core::Band::linear(tol).unwrap();
        let certified = Some(topo::RegionLane::certified());
        let carried = one
            .carried_through(0, &lineage, &body, band, certified)
            .expect("the record lands");
        let rows = carried.rows().iter();
        rows.map(|r| r.record.cells()).collect::<Vec<_>>()
    };
    let faces = topo::Contact::new(&body, top, rest).unwrap().cells();
    let line = topo::Contact::new(&body, bound, rest).unwrap().cells();
    assert_eq!(landed(top), [faces], "the piece's rest holds its bound");
    assert_eq!(landed(far), [line], "no piece rests: the minted edge does");
}
