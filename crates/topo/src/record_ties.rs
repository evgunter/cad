//! **A recorded tie is read as shared, and only there**
//! (`[topology.tiers]`, the finished body): two vertices a confirmed
//! record ties are one shared vertex to the injectivity question, and
//! every other place of both faces is still examined. In-crate, because
//! the pinches are moved onto point keys of their own
//! ([`Body::move_vertices`]) and the ties are kept on the verdict by hand.

#![allow(clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::clearance::{Embedding, GATE_BUDGETS, embedded};
use crate::rest_facts::{RecordTies, TiePoint};
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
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
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let union = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match crate::union(a, b, tol()) {
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the pinched union finishes at the gate: {other:?}"),
    };
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let top = union(&prism, &cube_at(TOP, [1.0, 1.3, 0.7], 0.5));
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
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
    verdict_tied(
        body,
        RecordTies {
            vertices: tied.to_vec(),
            ..RecordTies::default()
        },
    )
}

/// The question the gate asks of `body`'s one solid over `ties`, kept as
/// tier 3′ keeps a confirmed record's.
fn verdict_tied(body: &Body<f64>, ties: RecordTies<f64>) -> Embedding {
    verdict_within(body, ties, GATE_BUDGETS)
}

/// [`verdict_tied`] within `budgets`.
fn verdict_within(
    body: &Body<f64>,
    ties: RecordTies<f64>,
    budgets: crate::clearance::Budgets,
) -> Embedding {
    let fixture = crate::Geometric::fixture(body);
    let mut facts = fixture.facts().clone();
    facts.keep_record_ties(body, ties, band());
    let of = crate::Geometric::new(body, Arc::new(facts));
    let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
    let [solid] = solids.as_slice() else {
        panic!("the two pinches are one solid: {solids:?}");
    };
    let faces = body.faces_of_solid(*solid).expect("the solid resolves");
    embedded(&of, faces, band(), budgets).verdict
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
        let (a, b) = crossing.faces();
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
fn united<F: crate::FinishedBody>(a: &F, b: &F) -> <F::Scalar as crate::AtRestPolicy>::Finished
where
    F::Scalar: geom_core::Bounds,
{
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    match crate::union(a, b, tol()) {
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        Ok(BooleanResult::Body(r)) => r.body,
        Ok(_) => panic!("the union is a body"),
        Err(e) => panic!("the union builds: {e:?}"),
    }
}

/// A record of each of `pairs`, each decided, as a confirmed record is
/// cited.
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
fn decided(pairs: &[(crate::Cell, crate::Cell)]) -> crate::ContactRecords {
    pairs
        .iter()
        .map(|&(a, b)| {
            crate::Cited::new(
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                crate::Contact::of(a, b).expect("two cells apart"),
                crate::Cites::decided(0),
            )
        })
        .collect()
}

/// `body` finished again over `records`.
fn refinished(
    body: &Body<f64>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: crate::ContactRecords,
) -> Result<AtRestBody<f64>, crate::NotFinished> {
    crate::finish(crate::Built::of(body.clone()).recording(records), tol())
}

/// Whether a refinish is refused and never tells a crossing: every finding
/// an undecided embedding (`EmbeddingUncertified`), none a meeting.
fn refused_never_told_crossing(refinish: &Result<AtRestBody<f64>, crate::NotFinished>) -> bool {
    refinish.as_ref().err().is_some_and(|e| {
        e.as_slice()
            .iter()
            .all(|f| matches!(f, crate::ValidationError::EmbeddingUncertified { .. }))
    })
}

/// `body`'s records but the edge–edge records `drop` names.
fn without(
    body: &AtRestBody<f64>,
    drop: impl Fn(crate::EdgeKey, crate::EdgeKey) -> bool,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
) -> crate::ContactRecords {
    body.records()
        .rows()
        .iter()
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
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
/// the three, and the finish refuses naming the pair no record states:
/// tier 3′ hands the gate the two edges' coincidence, and with no
/// edge–edge record of it the gate refuses that pair
/// (`UnrecordedContact`) before any tie is read.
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
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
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
            refusal.as_slice().iter().any(|f| matches!(
                f,
                crate::ValidationError::UnrecordedContact {
                    contact: crate::CensusContact::EdgeEdgeOverlap { a: x, b: y },
                    ..
                } if (*x, *y) == (a, b) || (*x, *y) == (b, a)
            )),
            "dropping ({a:?}, {b:?}) refuses that pair unrecorded: {refusal:?}"
        );
    }
}

/// **A recorded edge tie is shared, and only there.** A wedge touched
/// along two of its vertical edges, at `(0, 0)` and `(1, 0)`, by two
/// other wedges, all three joined into one solid by a block below the
/// touches: its face `y = 0` holds both touch lines. With both lines'
/// records the gate finishes it; with the second line's dropped, the
/// first line's tie still reads as shared, and the finish refuses the
/// second line, a coincidence no record states, at `x = 1`
/// (`UnrecordedContact`, before the embedding question is asked).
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
                crate::ValidationError::UnrecordedContact {
                    contact: crate::CensusContact::EdgeEdgeOverlap { .. },
                    witness,
                    ..
                } => witness
                    .trim_start_matches('(')
                    .split(',')
                    .next()
                    .and_then(|x| x.parse::<f64>().ok())
                    .is_some_and(|x| (x - 1.0).abs() < 1e-9),
                _ => false,
            });
            assert!(
                at_second,
                "the second line, unrecorded, refuses at x = 1: {refusal:?}"
            );
        }
        Ok(_) => panic!("the second line's meeting is stated by no tie, and the gate passed"),
    }
}

/// **An end pin is kept only at a vertex no tie names**
/// (`injective::Facts::end_pins`). A pin is one edge's carrier from its
/// own vertex's stored point, and a tie reads that vertex as one with
/// another point, so the composed corner read is handed no pin there. Each
/// body holds real ties: two pinches tied by record on point keys of their
/// own, wedge corners resting inside an edge, pyramid apexes resting inside
/// a face, and two wedges' edges tied end to end. On every face, each end of
/// each whole rim holds a pin exactly where neither its vertex nor its edge
/// is in a tie. Red if a pin is kept at a class of vertices, at a vertex
/// tied inside an edge or a face, which its own faces name as itself, or on
/// a tied edge.
#[test]
fn an_end_pin_is_withheld_at_every_tied_vertex_and_nowhere_else() {
    let mut pinched = two_pinches();
    let pairs = [at_pinch(&pinched, TOP), at_pinch(&pinched, BOTTOM)];
    // Read before the move, which changes no point: a tie by record alone
    // is one tier 3 would have joined.
    let facts = crate::geometric(&pinched, tol()).expect("the pinched body passes tier 3");
    let mut facts = facts.facts().clone();
    for [_, v] in pairs {
        let key = pinched.get_vertex(v).expect("a live vertex").point;
        let p = *pinched.get_point(key).expect("the vertex's point resolves");
        (pinched.move_vertices(&[v], p)).expect("the vertex moves onto a key of its own");
    }
    let ties = RecordTies {
        vertices: pairs.to_vec(),
        ..RecordTies::default()
    };
    facts.keep_record_ties(&pinched, ties, band());
    let corners = corners_on_an_edge(&[0.25, 0.75]);
    let apexes = apexes_on_a_face(&[0.25, 0.75]);
    let lines = united(
        &wedge((0.0, 0.0), (0.0, 90.0), (0.5, 1.5)),
        &wedge((0.0, 0.0), (200.0, 250.0), (0.5, 1.5)),
    );
    let block = block((-0.5, 1.5), (-0.5, 0.5), (0.5, 1.0));
    let lines = united(&lines, &block);
    for (what, of) in [
        ("pinches", crate::Geometric::new(&pinched, Arc::new(facts))),
        ("corners on an edge", corners.geometric()),
        ("apexes on a face", apexes.geometric()),
        ("edges end to end", lines.geometric()),
    ] {
        let ties = of.facts().record_ties();
        let mut tied: std::collections::BTreeSet<VertexKey> =
            ties.vertices.iter().flatten().copied().collect();
        tied.extend(ties.on_edges.iter().map(|&(v, _)| v));
        tied.extend(ties.on_faces.iter().map(|&(v, _)| v));
        assert!(!tied.is_empty(), "{what}: the body holds a tie");
        let lined: std::collections::BTreeSet<crate::EdgeKey> =
            ties.edges.iter().flatten().map(|&(e, _)| e).collect();
        let (mut withheld, mut kept) = (0, 0);
        for (face, boundary) in crate::clearance::gate_boundaries(&of).expect("each face reads") {
            for rim in &boundary.edges {
                // A piece of a cut rim is named by no edge of the body.
                if of.body().edge(rim.key).is_none() {
                    assert_eq!(boundary.pins_held(rim), Some([false; 2]), "{what}: a piece");
                    continue;
                }
                let ends = <[_; 2]>::from(crate::query::edge_ends(of.body(), rim.key));
                // A tied edge's rim is read on its class's carrier: neither
                // of its pins is kept, whatever its far end is.
                let whole = !lined.contains(&rim.key);
                let free = ends.map(|v| whole && !tied.contains(&v));
                assert_eq!(
                    boundary.pins_held(rim),
                    Some(free),
                    "{what}: {face:?}'s rim {:?} from {ends:?}, tied {tied:?}",
                    rim.key
                );
                withheld += free.iter().filter(|f| !**f).count();
                kept += free.iter().filter(|f| **f).count();
            }
        }
        assert!(
            withheld > 0 && kept > 0,
            "{what}: {withheld} pins withheld, {kept} kept"
        );
    }
}

/// **An open edge whose two ends a record ties is read on its span**
/// (`injective::Rim::tied_ends`): its names close it, and its carrier's two
/// ends stand apart by the tie's own distance, so it is read by no lap. A
/// reading of the facts alone: a brick's edge with its own two ends kept as
/// a tie, which no valid body holds. One that did would hold an open edge
/// whose ends stand within the band of each other and nowhere near it
/// between, which no fixture here poses. The other edges are closed by no
/// name. Red if a rim is read by laps wherever its names close it.
#[test]
fn an_open_edge_with_tied_ends_is_read_by_no_lap() {
    let body = block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let (edge, _) = body.edges().next().expect("an edge");
    let (a, b) = crate::query::edge_ends(&body, edge);
    let mut facts = body.geometric().facts().clone();
    let ties = RecordTies {
        vertices: vec![[a, b]],
        ..RecordTies::default()
    };
    facts.keep_record_ties(&body, ties, band());
    let of = crate::Geometric::new(&body, Arc::new(facts));
    let mut read = 0;
    for (_, boundary) in crate::clearance::gate_boundaries(&of).expect("each face reads") {
        for rim in &boundary.edges {
            let own = rim.key == edge;
            assert_eq!(rim.ends[0] == rim.ends[1], own, "closed by name: {rim:?}");
            assert_eq!(rim.tied_ends, own, "by a tie alone: {rim:?}");
            assert!(!rim.read_by_laps(), "an open edge has no lap: {rim:?}");
            read += usize::from(own);
        }
    }
    assert_eq!(read, 2, "the edge's two faces");
}

/// **An open arc whose two ends a tie names as one is no whole turn of its
/// chart line** (`injective::Iso::full`): a face's rim along it is covered
/// from end to end, never all the way round. Each edge in turn of a torus
/// patch bounded by coordinate lines, its own two ends kept as a tie: a
/// reading of the facts alone, as above. Red if an arc closed by its names
/// is read as its whole line.
#[test]
fn an_open_arc_with_tied_ends_is_not_its_whole_chart_line() {
    let (body, face) = crate::boxes::tests::torus_wall(
        Point3::new(1.7, -2.3, 0.45),
        geom_core::Vec3::unit_z(),
        geom_core::Vec3::unit_x(),
        2.0,
        0.5,
        (0.3, 1.9),
        (-0.7, 0.8),
    );
    for (edge, _) in body.edges() {
        let (a, b) = crate::query::edge_ends(&body, edge);
        let ties = RecordTies {
            vertices: vec![[a, b]],
            ..RecordTies::default()
        };
        let ties = crate::clearance::PointTies::of_tied(&body, &ties);
        let (_, boundary, _) =
            crate::clearance::boundary_of(&body, face, &ties).expect("the patch lifts");
        let rim = boundary.edges.iter().find(|r| r.key == edge);
        let rim = rim.expect("the patch holds the edge");
        assert!(rim.ends[0] == rim.ends[1] && rim.tied_ends, "{rim:?}");
        for u in &rim.uses {
            let iso = u.iso.expect("the edge runs along a coordinate line");
            assert!(!iso.full, "an arc is no whole line: {rim:?}");
        }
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
    let mut parts = vec![
        block((0.0, 1.0), (-1.0, 0.0), (-1.0, 0.0)),
        block((0.1, 0.9), (-0.5, 1.0), (-0.9, -0.5)),
        block((-0.5, 1.5), (0.5, 1.0), (-0.8, 0.25)),
    ];
    parts.extend(
        xs.iter()
            .map(|&x| wedge((x, 0.0), (45.0, 135.0), (0.0, 0.5))),
    );
    all_united(&parts)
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
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let second = |r: &crate::Cited<crate::Contact>| matches!(r.record.kind(), crate::ContactKind::VertexEdge(v, _) if (x_of(v) - 0.75).abs() < 1e-9);
    assert!(
        both.records().rows().iter().any(second),
        "the second corner holds a vertex–edge record"
    );
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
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

/// `a` ∪ `b` ∪ … in order.
fn all_united(parts: &[AtRestBody<f64>]) -> AtRestBody<f64> {
    parts[1..]
        .iter()
        .fold(parts[0].clone(), |body, part| united(&body, part))
}

/// The block over `x × y × z`, finished.
fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    block_at::<f64>(x, y, z)
}

/// [`block`] at a scalar of its own.
fn block_at<T: geom_core::Decide + crate::AtRestPolicy>(
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
) -> T::Finished {
    let b = crate::test_support::prism_z::<T>(
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        z.0,
        z.1,
        tol(),
    );
    crate::finish(crate::Built::of(b.body), tol()).expect("a block finishes")
}

/// **The box `[0, 1] × [−1, 0] × [−1, 0]` with a pyramid's apex resting
/// inside its top face at `(x, −1/2, 0)` for each of `xs`**: each pyramid over the triangle of radius 0.3 about
/// `(x, −1/2, 1/2)`, so where it rests its cone stands off the box's
/// material and meets the top at the apex alone. A post beside the box
/// and a bar through the pyramids' bases join them into one solid, clear
/// of the apexes. United by the Boolean, each apex's record carried in.
fn apexes_on_a_face(xs: &[f64]) -> AtRestBody<f64> {
    let [_, tied] = apexes_at::<f64>(3, xs, united);
    tied
}

/// [`apexes_on_a_face`] at a scalar of its own, each pyramid of `n`
/// sides, beside the box, post and bar united before any pyramid.
/// `unite` is [`united`] at that scalar.
fn apexes_at<T: geom_core::Decide + crate::AtRestPolicy>(
    n: usize,
    xs: &[f64],
    unite: fn(&T::Finished, &T::Finished) -> T::Finished,
) -> [T::Finished; 2] {
    let pyramid = |x: f64| {
        let base: Vec<[f64; 3]> = (0..n)
            .map(|i| {
                #[allow(clippy::cast_precision_loss)] // a handful of sides
                let turn = i as f64 / n as f64;
                let (s, c) = f64::to_radians(330.0 - 360.0 * turn).sin_cos();
                [x + 0.3 * c, -0.5 + 0.3 * s, 0.5]
            })
            .collect();
        crate::test_support_meeting::posed_pyramid_kept::<T>(
            &base,
            [x, -0.5, 0.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        )
        .expect("a pyramid finishes")
    };
    let bare = unite(
        &unite(
            &block_at::<T>((0.0, 1.0), (-1.0, 0.0), (-1.0, 0.0)),
            &block_at::<T>((0.9, 1.3), (-0.6, -0.4), (-0.5, 0.6)),
        ),
        &block_at::<T>((-0.5, 1.5), (-0.6, -0.4), (0.4, 0.6)),
    );
    let tied = xs
        .iter()
        .fold(bare.clone(), |body, &x| unite(&body, &pyramid(x)));
    [bare, tied]
}

/// **A vertex a record ties inside a face is one shared vertex with the
/// point it rests on, and only there.** The box with two pyramid apexes
/// resting inside its top face, at `x = 1/4` and `x = 3/4`: one solid, a
/// vertex–face record at each apex. With both records the gate finishes
/// it, each apex read as a puncture of the top. With the second apex's
/// record dropped, the first still reads as shared, and the gate finds
/// the second, a meeting no tie states, at `x = 3/4`
/// (`BoundaryMeetsItself`).
#[test]
fn a_recorded_vertex_on_a_face_is_shared_and_only_there() {
    let both = apexes_on_a_face(&[0.25, 0.75]);
    let body: &Body<f64> = &both;
    assert_eq!(body.solids().count(), 1, "the apexes make one solid");
    let read = crate::census::self_ties(body, both.records(), false, band());
    assert!(
        read.unread.is_empty() && read.sides.is_empty() && read.ties.on_faces.len() == 2,
        "each apex is a vertex tied inside the top, nothing refuses: {read:?}"
    );
    let x_of = |v: VertexKey| {
        body.vertex_points()
            .find(|&(w, _)| w == v)
            .map(|(_, p)| p.x)
            .expect("a live vertex")
    };
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let second = |r: &crate::Cited<crate::Contact>| matches!(r.record.kind(), crate::ContactKind::VertexFace(v, _) if (x_of(v) - 0.75).abs() < 1e-9);
    assert!(
        both.records().rows().iter().any(second),
        "the second apex holds a vertex–face record"
    );
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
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
                "the second apex, untied, meets the top at x = 3/4: {refusal:?}"
            );
        }
        Ok(_) => panic!("the second apex's meeting is stated by no tie, and the gate passed"),
    }
}

/// A parallelepiped `o + u·a + v·b + w·c`.
pub(crate) type Part = ([f64; 3], [f64; 3], [f64; 3], [f64; 3]);

/// A part with its corner at `o`, turned away from the unit cube's edge
/// `y = z = 0` that `o` rests inside.
fn resting(o: [f64; 3]) -> Part {
    (o, [0.1, -0.3, -0.3], [-0.1, -0.3, -0.3], [0.0, -0.2, -0.5])
}

/// The body of `part`.
fn part_body((o, a, b, c): Part) -> Body<f64> {
    crate::test_support_fixtures::mapped_cube::<f64>(
        move |u, v, w| {
            let k = |i: usize| o[i] + u * a[i] + v * b[i] + w * c[i];
            Point3::new(k(0), k(1), k(2))
        },
        tol(),
    )
}

/// **`other` grafted into `body`'s one solid**, its shells that solid's.
/// Returns `other`'s vertex at `at`.
fn graft_into_the_solid(body: &mut Body<f64>, other: &Body<f64>, at: [f64; 3]) -> VertexKey {
    let keep = body.solids().map(|(s, _)| s).next().expect("one solid");
    let before: Vec<VertexKey> = body.vertices.keys().collect();
    let gone = crate::instance::graft_disjoint(body, other).expect("it grafts");
    for sh in body.solids.remove(gone).expect("its solid").shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    body.vertex_points()
        .find(|(v, p)| !before.contains(v) && p.equals_exactly(Point3::from_array(at)))
        .map(|(v, _)| v)
        .expect("its vertex there")
}

/// **The unit cube and `parts`, one solid**: each part's shell grafted
/// into the cube's solid. Returns the body, each part's corner at its
/// `o`, and the cube's edge along `y = z = 0`. Tier 1 refuses a solid of
/// several outer shells, so these bodies are asked of the question
/// directly, never finished.
pub(crate) fn cube_and_parts(parts: &[Part]) -> (Body<f64>, Vec<VertexKey>, crate::EdgeKey) {
    let mut body =
        crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let point = |body: &Body<f64>, v: VertexKey| {
        body.vertex_points()
            .find(|&(w, _)| w == v)
            .map(|(_, p)| p)
            .expect("a live vertex")
    };
    let edge = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&body, e);
            [s, t].iter().all(|&v| {
                let p = point(&body, v);
                p.y == 0.0 && p.z == 0.0
            })
        })
        .expect("the cube's edge along y = z = 0");
    let corners = parts
        .iter()
        .map(|&part| graft_into_the_solid(&mut body, &part_body(part), part.0))
        .collect();
    (body, corners, edge)
}

/// **A vertex tied inside an edge is read where it rests and nowhere
/// else, wherever it lies along the edge.** The unit cube with parts
/// cornered inside its edge `y = z = 0`, turned away from its material,
/// each tied to the edge as tier 3′ keeps a confirmed vertex–edge record,
/// asked of the question directly:
///
/// - one part at `x = 1/2`, tied: embedded; untied: a meeting no tie
///   states (`Crosses`);
/// - two and three parts, their ties listed out of the edge's order: the
///   cuts are read in the edge's order, embedded;
/// - one tied part and a block crossing the face `y = 0` away from the
///   edge, or the edge on either piece of its cut rim: `Crosses`, the tie
///   excusing its own point and nothing else;
/// - a tie whose vertex rests on the edge's line past its end, which no
///   confirmed record states: the cut does not read, and the question
///   refuses naming it.
#[test]
fn a_vertex_tied_inside_an_edge_is_read_where_it_rests_and_nowhere_else() {
    let tied = |order: &[usize], corners: &[VertexKey], edge| RecordTies {
        on_edges: order.iter().map(|&i| (corners[i], edge)).collect(),
        ..RecordTies::default()
    };
    let crossing_face = (
        [0.7, -0.1, 0.3],
        [0.1, 0.0, 0.0],
        [0.0, 0.3, 0.0],
        [0.0, 0.0, 0.2],
    );
    let crossing_piece = |x: f64| {
        (
            [x, -0.1, -0.1],
            [0.05, 0.0, 0.0],
            [0.0, 0.2, 0.0],
            [0.0, 0.0, 0.2],
        )
    };
    let rows: [(&str, Vec<Part>, &[usize], bool); 7] = [
        ("one tied", vec![resting([0.5, 0.0, 0.0])], &[0], true),
        ("one untied", vec![resting([0.5, 0.0, 0.0])], &[], false),
        (
            "two, listed out of order",
            vec![resting([0.25, 0.0, 0.0]), resting([0.75, 0.0, 0.0])],
            &[1, 0],
            true,
        ),
        (
            "three, listed out of order",
            vec![
                resting([0.25, 0.0, 0.0]),
                resting([0.75, 0.0, 0.0]),
                resting([0.5, 0.0, 0.0]),
            ],
            &[1, 2, 0],
            true,
        ),
        (
            "tied, and a block through the face y = 0",
            vec![resting([0.5, 0.0, 0.0]), crossing_face],
            &[0],
            false,
        ),
        (
            "tied, and a block through the edge past the cut",
            vec![resting([0.5, 0.0, 0.0]), crossing_piece(0.55)],
            &[0],
            false,
        ),
        (
            "tied, and a block through the edge before the cut",
            vec![resting([0.5, 0.0, 0.0]), crossing_piece(0.4)],
            &[0],
            false,
        ),
    ];
    for (what, parts, order, embeds) in rows {
        let (body, corners, edge) = cube_and_parts(&parts);
        let got = verdict_tied(&body, tied(order, &corners, edge));
        if embeds {
            assert!(matches!(got, Embedding::Embedded), "{what}: {got:?}");
        } else {
            assert!(matches!(got, Embedding::Crosses(_)), "{what}: {got:?}");
        }
    }
    let (body, corners, edge) = cube_and_parts(&[resting([1.5, 0.0, 0.0])]);
    let got = verdict_tied(&body, tied(&[0], &corners, edge));
    assert!(
        matches!(
            got,
            Embedding::Refused(crate::clearance::EngineRefusal::Unsupported {
                carrier: "a face whose rim a tie cuts where the cut does not read",
                ..
            })
        ),
        "a tie past the edge's end: {got:?}"
    );
}

/// **A vertex tied inside a face is read where it rests and nowhere
/// else.** The unit cube with parts cornered inside its face `z = 0` (or
/// its edge `y = z = 0`), each tied as tier 3′ keeps a confirmed record,
/// asked of the question directly. Each row's verdict:
///
/// - **Embedded**: one part turned away, tied; two tied, near each other;
///   near a rim and near a corner of the face; beside a cut of the edge
///   (PR 8729), both tied; and a part tied to the face and, by a vertex
///   record, to a part at the same point of a lesser key, so the
///   puncture is named by that class;
/// - **Crosses**: untied; the same pair tied to the face alone, no vertex
///   record joining them; one tied and a block through the face, far or
///   near; a part whose edge lies in the face or rises from it at a
///   shallow angle, which the sides reading at the point sees as one
///   material and only the question finds; and a tied puncture and cut
///   with a block through the face beside the cut;
/// - **not embedded**: a part tied to the face it does not rest on.
#[test]
fn a_vertex_tied_inside_a_face_is_read_where_it_rests_and_nowhere_else() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Read {
        Embedded,
        Crosses,
        Not,
    }
    let away = |x: f64, y: f64| -> Part {
        (
            [x, y, 0.0],
            [0.0, 0.3, -0.1],
            [0.3, 0.0, -0.1],
            [0.0, 0.0, -0.3],
        )
    };
    // Turned away into the opposite quarter, clear of `away`'s cone but
    // for the corner.
    let opposite = |x: f64, y: f64| -> Part {
        (
            [x, y, 0.0],
            [0.0, -0.3, -0.1],
            [-0.3, 0.0, -0.1],
            [-0.1, -0.1, -0.3],
        )
    };
    let edge_up = |x: f64, y: f64, a: [f64; 3]| -> Part {
        ([x, y, 0.0], a, [0.3, 0.0, -0.1], [0.0, 0.0, -0.3])
    };
    let block =
        |o: [f64; 3], s: f64, h: f64| -> Part { (o, [s, 0.0, 0.0], [0.0, s, 0.0], [0.0, 0.0, h]) };
    let on_edge = (
        [0.3, 0.0, 0.0],
        [0.1, -0.3, -0.3],
        [-0.1, -0.3, -0.3],
        [0.0, -0.2, -0.5],
    );
    struct Row {
        what: &'static str,
        parts: Vec<Part>,
        on_face: &'static [usize],
        on_edge: &'static [usize],
        tied: &'static [[usize; 2]],
        face_z: f64,
        read: Read,
    }
    let row = |what, parts, on_face, read| Row {
        what,
        parts,
        on_face,
        on_edge: &[],
        tied: &[],
        face_z: 0.0,
        read,
    };
    let rows = [
        row("one tied", vec![away(0.5, 0.5)], &[0], Read::Embedded),
        row("one untied", vec![away(0.5, 0.5)], &[], Read::Crosses),
        row(
            "two tied",
            vec![away(0.2, 0.2), away(0.6, 0.6)],
            &[1, 0],
            Read::Embedded,
        ),
        row(
            "two tied, 0.028 apart",
            vec![away(0.5, 0.5), opposite(0.48, 0.48)],
            &[0, 1],
            Read::Embedded,
        ),
        row(
            "near a rim, tied",
            vec![away(0.02, 0.5)],
            &[0],
            Read::Embedded,
        ),
        row(
            "near a corner, tied",
            vec![away(0.01, 0.01)],
            &[0],
            Read::Embedded,
        ),
        row(
            "tied, and a block through the face",
            vec![away(0.3, 0.3), block([0.7, 0.7, -0.1], 0.1, 0.2)],
            &[0],
            Read::Crosses,
        ),
        row(
            "tied, and a block through the face 0.005 away",
            vec![away(0.5, 0.5), block([0.49, 0.49, -0.05], 0.005, 0.1)],
            &[0],
            Read::Crosses,
        ),
        row(
            "tied, its edge lying in the face",
            vec![edge_up(0.5, 0.5, [0.0, 0.3, 0.0])],
            &[0],
            Read::Crosses,
        ),
        row(
            "tied, its edge rising 1e-4 into the cube",
            vec![edge_up(0.5, 0.5, [0.0, 0.3, 1e-4])],
            &[0],
            Read::Crosses,
        ),
        row(
            "two at one point, each tied to the face alone",
            vec![away(0.5, 0.5), opposite(0.5, 0.5)],
            &[0, 1],
            Read::Crosses,
        ),
        Row {
            tied: &[[0, 1]],
            ..row(
                "two at one point, the second tied to the face and to the first",
                vec![away(0.5, 0.5), opposite(0.5, 0.5)],
                &[1],
                Read::Embedded,
            )
        },
        Row {
            on_edge: &[1],
            ..row(
                "a puncture and a cut, both tied",
                vec![away(0.5, 0.5), on_edge],
                &[0],
                Read::Embedded,
            )
        },
        Row {
            on_edge: &[1],
            ..row(
                "a puncture and a cut, both tied, and a block beside the cut",
                vec![
                    away(0.5, 0.5),
                    on_edge,
                    block([0.36, 0.02, -0.05], 0.02, 0.1),
                ],
                &[0],
                Read::Crosses,
            )
        },
        Row {
            face_z: 1.0,
            ..row(
                "tied to the face it does not rest on",
                vec![away(0.5, 0.5)],
                &[0],
                Read::Not,
            )
        },
    ];
    for r in rows {
        let (body, corners, edge) = cube_and_parts(&r.parts);
        let face = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                body.face(f).is_some_and(|face| {
                    face.boundary().all(|m| {
                        body.vertex_points().any(|(v, p)| {
                            v == m.vertex() && p.z == r.face_z && p.x >= 0.0 && p.y >= 0.0
                        })
                    })
                }) && corners.iter().all(|&c| {
                    !body
                        .face(f)
                        .is_some_and(|face| face.boundary().any(|m| m.vertex() == c))
                })
            })
            .expect("the cube's face");
        assert!(
            r.tied.iter().all(|&[a, b]| corners[a] < corners[b]),
            "{}: the first of each tied pair has the lesser key",
            r.what
        );
        let ties = RecordTies {
            on_faces: r.on_face.iter().map(|&i| (corners[i], face)).collect(),
            on_edges: r.on_edge.iter().map(|&i| (corners[i], edge)).collect(),
            vertices: r
                .tied
                .iter()
                .map(|&[a, b]| [corners[a], corners[b]])
                .collect(),
            ..RecordTies::default()
        };
        let got = verdict_tied(&body, ties);
        let read = match got {
            Embedding::Embedded => Read::Embedded,
            Embedding::Crosses(_) => Read::Crosses,
            Embedding::Refused(_) => Read::Not,
        };
        assert!(
            read == r.read || (r.read == Read::Not && read != Read::Embedded),
            "{}: {got:?}",
            r.what
        );
    }
    // A puncture named by a class the face's own loop holds: the part is
    // tied to the face and, by a vertex record no confirm would pass, to
    // the cube's corner at the origin, a corner of that face of lesser
    // key. The face does not lift, and the question names the puncture.
    let (body, corners, _) = cube_and_parts(&[away(0.5, 0.5)]);
    let origin = body
        .vertex_points()
        .find(|(_, p)| p.equals_exactly(Point3::origin()))
        .map(|(v, _)| v)
        .expect("the cube's corner at the origin");
    let floor = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            body.face(f).is_some_and(|face| {
                face.boundary().all(|m| {
                    body.vertex_points()
                        .any(|(v, p)| v == m.vertex() && p.z == 0.0 && p.x >= 0.0 && p.y >= 0.0)
                })
            }) && !body
                .face(f)
                .is_some_and(|face| face.boundary().any(|m| m.vertex() == corners[0]))
        })
        .expect("the cube's face z = 0");
    let got = verdict_tied(
        &body,
        RecordTies {
            on_faces: vec![(corners[0], floor)],
            vertices: vec![[origin, corners[0]]],
            ..RecordTies::default()
        },
    );
    assert!(
        matches!(
            got,
            Embedding::Refused(crate::clearance::EngineRefusal::Unsupported {
                carrier: "a face a vertex tie punctures where the puncture does not read",
                ..
            })
        ),
        "a puncture named by a corner of its face: {got:?}"
    );
}

/// **Two line edges tied along part of one line are one shared edge over
/// the span, and nothing else.** The unit cube with parts whose edge
/// along the cube's edge `y = z = 0` shares part of it, each part turned
/// away from the cube's material (and from the others'), its ties set as
/// tier 3′ keeps confirmed records: the span, and each end of it inside
/// an edge as a vertex tied inside that edge. Asked of the question:
///
/// - **Embedded**: a part overlapping the cube's edge partly, its ties
///   listed in either order; a part from the cube's corner at the origin,
///   its corner tied to the cube's there, ending inside the edge
///   (one-sided); a part inside the edge; and three edges on one line,
///   every pair tied;
/// - **Crosses**: the tied partial part with a block through the face
///   `y = 0` elsewhere, or through the part's edge past the span;
/// - **refused, never told it crosses**: the partial part with its span
///   untied (its ends still tied);
/// - **refused, naming the span**: the three edges with one pair's span
///   untied, which the other two would otherwise join; and two cuts
///   inside the span each recorded on one edge alone, which the edges
///   then name apart, though each holds as many pieces over it.
///
/// The untied partial span is pinned refused and never told it crosses: at the
/// question a refusal, neither embedded nor crossing; at the refinish every
/// finding an undecided embedding, none a meeting. What ends its walk
/// today is the pair budget. An edge with no rest refuses (DESIGN
/// `[topology.tiers]`, PR 9737): the pin tightens to that refusal, naming
/// the edge, once the rest ask is wired in
/// (`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`),
/// and to `UnrecordedContact` once the census tells it
/// (`work/embedgate/a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it.md`).
#[test]
fn two_edges_tied_along_part_of_one_line_are_one_edge_over_the_span_only() {
    use crate::rest_facts::SpanTie;
    let point = |body: &Body<f64>, p: [f64; 3]| {
        body.vertex_points()
            .filter(|(_, q)| (*q - Point3::from_array(p)).norm() < 1e-12)
            .map(|(v, _)| v)
            .collect::<Vec<_>>()
    };
    let edge = |body: &Body<f64>, v: VertexKey, w: VertexKey| {
        body.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (s, t) = crate::query::edge_ends(body, e);
                (s, t) == (v, w) || (s, t) == (w, v)
            })
            .expect("an edge between the two")
    };
    // A part along `+x` from `(x0, 0, 0)`, `len` long, in the quarter
    // `y < 0, z < 0` (`low`) or `y > 0, z < 0`.
    let along = |x0: f64, len: f64, low: bool| -> Part {
        if low {
            (
                [x0, 0.0, 0.0],
                [len, 0.0, 0.0],
                [0.0, -0.3, -0.1],
                [0.0, -0.1, -0.3],
            )
        } else {
            (
                [x0, 0.0, 0.0],
                [len, 0.0, 0.0],
                [0.0, 0.1, -0.3],
                [0.0, 0.3, -0.1],
            )
        }
    };
    let block = |o: [f64; 3], s: [f64; 3]| -> Part {
        (o, [s[0], 0.0, 0.0], [0.0, s[1], 0.0], [0.0, 0.0, s[2]])
    };
    // The cube, its edge, each part's corner, far end and edge, and the
    // cube's corners at x = 0 and x = 1 on the edge.
    struct Scene {
        body: Body<f64>,
        cube: crate::EdgeKey,
        parts: Vec<(VertexKey, VertexKey, crate::EdgeKey)>,
        origin: VertexKey,
        x1: VertexKey,
    }
    let scene = |parts: &[Part], lines: usize| {
        let (body, corners, cube) = cube_and_parts(parts);
        let mut on_line = Vec::new();
        for (i, &(o, a, ..)) in parts.iter().enumerate().take(lines) {
            let far = [o[0] + a[0], o[1] + a[1], o[2] + a[2]];
            let f = point(&body, far)
                .into_iter()
                .find(|&v| v != corners[i])
                .expect("the part's far end");
            on_line.push((corners[i], f, edge(&body, corners[i], f)));
        }
        let (s, t) = crate::query::edge_ends(&body, cube);
        let x_of = |v| {
            body.vertex_points()
                .find(|&(w, _)| w == v)
                .map(|(_, p)| p.x)
        };
        let (origin, x1) = if x_of(s) == Some(0.0) { (s, t) } else { (t, s) };
        Scene {
            body,
            cube,
            parts: on_line,
            origin,
            x1,
        }
    };
    let embedded = |s: &Scene, ties: RecordTies<f64>| verdict_tied(&s.body, ties);
    // The partial part, (1/2, 0, 0) to (13/10, 0, 0): its corner inside the
    // cube's edge, the cube's corner at x = 1 inside its edge.
    let partial = |s: &Scene, reversed: bool| {
        let (c, _, e) = s.parts[0];
        let mut ties = RecordTies {
            on_edges: vec![(c, s.cube), (s.x1, e)],
            spans: vec![SpanTie {
                edges: [s.cube, e],
                ends: [c, s.x1],
            }],
            ..RecordTies::default()
        };
        if reversed {
            ties.on_edges.reverse();
            ties.spans = vec![SpanTie {
                edges: [e, s.cube],
                ends: [s.x1, c],
            }];
        }
        ties
    };
    let s = scene(&[along(0.5, 0.8, true)], 1);
    for reversed in [false, true] {
        let got = embedded(&s, partial(&s, reversed));
        assert!(
            matches!(got, Embedding::Embedded),
            "partial, listed reversed {reversed}: {got:?}"
        );
    }
    // The same span, the part built from its far end: its edge's carrier
    // runs the other way along the line from where it ran above.
    let back = scene(
        &[(
            [1.3, 0.0, 0.0],
            [-0.8, 0.0, 0.0],
            [0.0, -0.1, -0.3],
            [0.0, -0.3, -0.1],
        )],
        1,
    );
    let (f, c, e) = back.parts[0];
    let flipped = |s: &Scene, e: crate::EdgeKey| {
        let [p0, _] = <[VertexKey; 2]>::from(crate::query::edge_ends(&s.body, e));
        let x = s
            .body
            .vertex_points()
            .find(|&(w, _)| w == p0)
            .map(|(_, p)| p.x);
        x.is_some_and(|x| x > 1.0)
    };
    assert_ne!(
        flipped(&s, s.parts[0].2),
        flipped(&back, e),
        "the two parts' edges run opposite ways"
    );
    let got = embedded(
        &back,
        RecordTies {
            on_edges: vec![(c, back.cube), (back.x1, e)],
            spans: vec![SpanTie {
                edges: [back.cube, e],
                ends: [c, back.x1],
            }],
            ..RecordTies::default()
        },
    );
    assert!(
        matches!(got, Embedding::Embedded),
        "partial, built from its far end: {got:?}"
    );
    let _ = f;
    // Two cuts inside the span, by parts resting at x = 0.6 and 0.85:
    // tied on both edges, the pieces pair by name and the span reads;
    // each tied on one edge alone (0.6 on the cube's, 0.85 on the part's),
    // the two edges name the span's points apart and it refuses, though
    // each holds as many pieces over it.
    let cut = scene(
        &[
            along(0.5, 0.8, false),
            resting([0.6, 0.0, 0.0]),
            resting([0.85, 0.0, 0.0]),
        ],
        1,
    );
    let (c, _, e) = cut.parts[0];
    let rests = |name: [f64; 3]| {
        point(&cut.body, name)
            .into_iter()
            .find(|&v| v != c)
            .expect("a resting corner")
    };
    let (r6, r85) = (rests([0.6, 0.0, 0.0]), rests([0.85, 0.0, 0.0]));
    for (what, extra, embeds) in [
        (
            "cut on both edges at both points",
            vec![(r6, cut.cube), (r6, e), (r85, cut.cube), (r85, e)],
            true,
        ),
        (
            "cut at one point on each edge alone",
            vec![(r6, cut.cube), (r85, e)],
            false,
        ),
    ] {
        let mut on_edges = vec![(c, cut.cube), (cut.x1, e)];
        on_edges.extend(extra);
        let got = embedded(
            &cut,
            RecordTies {
                on_edges,
                spans: vec![SpanTie {
                    edges: [cut.cube, e],
                    ends: [c, cut.x1],
                }],
                ..RecordTies::default()
            },
        );
        if embeds {
            assert!(matches!(got, Embedding::Embedded), "{what}: {got:?}");
        } else {
            assert!(matches!(got, Embedding::Refused(_)), "{what}: {got:?}");
        }
    }
    let mut untied = partial(&s, false);
    untied.spans.clear();
    let got = embedded(&s, untied);
    assert!(
        matches!(got, Embedding::Refused(_)),
        "partial, the span untied is refused, never told it crosses: {got:?}"
    );
    for (what, block) in [
        (
            "a block through the face y = 0",
            block([0.2, -0.05, 0.3], [0.1, 0.1, 0.1]),
        ),
        (
            "a block through the part's edge past the span",
            block([1.1, -0.05, -0.05], [0.1, 0.1, 0.1]),
        ),
    ] {
        let s = scene(&[along(0.5, 0.8, true), block], 1);
        let got = embedded(&s, partial(&s, false));
        assert!(
            matches!(got, Embedding::Crosses(_)),
            "partial, and {what}: {got:?}"
        );
    }
    // One-sided: from the cube's corner at the origin to (1/2, 0, 0).
    let s = scene(&[along(0.0, 0.5, true)], 1);
    let (c, f, e) = s.parts[0];
    let got = embedded(
        &s,
        RecordTies {
            vertices: vec![[s.origin, c]],
            on_edges: vec![(f, s.cube)],
            spans: vec![SpanTie {
                edges: [s.cube, e],
                ends: [c, f],
            }],
            ..RecordTies::default()
        },
    );
    assert!(matches!(got, Embedding::Embedded), "one-sided: {got:?}");
    // Inside: (3/10, 0, 0) to (7/10, 0, 0).
    let s = scene(&[along(0.3, 0.4, true)], 1);
    let (c, f, e) = s.parts[0];
    let got = embedded(
        &s,
        RecordTies {
            on_edges: vec![(c, s.cube), (f, s.cube)],
            spans: vec![SpanTie {
                edges: [e, s.cube],
                ends: [f, c],
            }],
            ..RecordTies::default()
        },
    );
    assert!(matches!(got, Embedding::Embedded), "inside: {got:?}");
    // Three on one line: the cube's edge, (1/5..3/5) below it and
    // (2/5..13/10) beside it.
    let s = scene(&[along(0.2, 0.4, true), along(0.4, 0.9, false)], 2);
    let ((c1, f1, e1), (c2, f2, e2)) = (s.parts[0], s.parts[1]);
    let _ = f2;
    let three = |pairs: &[usize]| {
        let all = [
            SpanTie {
                edges: [s.cube, e1],
                ends: [c1, f1],
            },
            SpanTie {
                edges: [s.cube, e2],
                ends: [c2, s.x1],
            },
            SpanTie {
                edges: [e1, e2],
                ends: [c2, f1],
            },
        ];
        RecordTies {
            on_edges: vec![
                (c1, s.cube),
                (f1, s.cube),
                (c2, s.cube),
                (s.x1, e2),
                (c2, e1),
                (f1, e2),
            ],
            spans: pairs.iter().map(|&i| all[i]).collect(),
            ..RecordTies::default()
        }
    };
    let got = embedded(&s, three(&[0, 1, 2]));
    assert!(
        matches!(got, Embedding::Embedded),
        "three, every pair tied: {got:?}"
    );
    let got = embedded(&s, three(&[0, 1]));
    assert!(
        matches!(
            got,
            Embedding::Refused(crate::clearance::EngineRefusal::Unsupported {
                carrier: "a face whose rim a tie cuts where the cut does not read",
                ..
            })
        ),
        "three, one pair untied: {got:?}"
    );
}

/// **Two wedges on one line along part of it, joined into one solid**:
/// the wedge over 0°–60° with `z ∈ (0, 1)` and the one over 90°–150°
/// with `z ∈ (1/2, 3/2)`, their edges along the `z` axis sharing
/// `z ∈ (1/2, 1)`, and a bar through both away from the axis. United by
/// the Boolean, each record carried in.
fn wedges_along_part_of_a_line() -> AtRestBody<f64> {
    all_united(&[
        wedge((0.0, 0.0), (0.0, 60.0), (0.0, 1.0)),
        wedge((0.0, 0.0), (90.0, 150.0), (0.5, 1.5)),
        block((-0.3, 0.45), (0.55, 0.7), (0.6, 0.9)),
    ])
}

/// **A span two records tie is shared, and a span or an end no record
/// names is not.** The two wedges along part of one line: one solid,
/// with an edge–edge record of the span and a vertex–edge record at each
/// end of it inside an edge. With every record the gate finishes it,
/// `self_ties` reading one span tie. With the edge–edge record dropped,
/// the gate refuses it, never telling it crosses; with an end's vertex–edge record dropped, it
/// refuses `EdgeSpanEndUnrecorded`.
///
/// The untied span is pinned refused and never told it crosses: at the
/// question a refusal, neither embedded nor crossing; at the refinish every
/// finding an undecided embedding, none a meeting. What ends its walk
/// today is the pair budget. An edge with no rest refuses (DESIGN
/// `[topology.tiers]`, PR 9737): the pin tightens to that refusal, naming
/// the edge, once the rest ask is wired in
/// (`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`),
/// and to `UnrecordedContact` once the census tells it
/// (`work/embedgate/a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it.md`).
#[test]
fn a_recorded_span_is_shared_and_only_there() {
    let joined = wedges_along_part_of_a_line();
    let body: &Body<f64> = &joined;
    assert_eq!(body.solids().count(), 1, "the bar makes one solid");
    let read = crate::census::self_ties(body, joined.records(), false, band());
    assert!(
        read.unread.is_empty() && read.sides.is_empty() && read.ties.spans.len() == 1,
        "one span tie, nothing refuses: {read:?}"
    );
    let refusal = refinished(body, without(&joined, |_, _| true));
    assert!(
        refused_never_told_crossing(&refusal),
        "the span untied is refused, never told it crosses: {refusal:?}"
    );
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let ends: crate::ContactRecords = joined
        .records()
        .rows()
        .iter()
        .enumerate()
        .filter(|(i, r)| {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            !(matches!(r.record.kind(), crate::ContactKind::VertexEdge(..))
                && joined.records().rows().iter().position(|q| {
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    matches!(q.record.kind(), crate::ContactKind::VertexEdge(..))
                }) == Some(*i))
        })
        .map(|(_, r)| r.clone())
        .collect();
    let refusal = refinished(body, ends);
    assert!(
        format!("{refusal:?}").contains("EdgeSpanEndUnrecorded"),
        "an end untied: {refusal:?}"
    );
}

/// **The sides of a partial span are read where the gate confirms it**:
/// the unit cube and a part whose edge shares `x ∈ (1/2, 1)` of the
/// cube's edge `y = z = 0`, with an edge–edge record of the span and a
/// vertex–edge record at each end. The gate's confirm reads the two
/// edges' material wedges at the span's middle (`ee_overlap_sides`): the
/// part reaching into the cube's material refuses there; turned away, it
/// confirms clean.
#[test]
fn the_sides_of_a_partial_span_are_read_at_the_gate() {
    for (into, part) in [
        (
            true,
            (
                [0.5, 0.0, 0.0],
                [0.8, 0.0, 0.0],
                [0.0, 0.3, 0.1],
                [0.0, 0.1, 0.3],
            ),
        ),
        (
            false,
            (
                [0.5, 0.0, 0.0],
                [0.8, 0.0, 0.0],
                [0.0, -0.3, -0.1],
                [0.0, -0.1, -0.3],
            ),
        ),
    ] {
        let (body, corners, cube) = cube_and_parts(&[part]);
        let (s, t) = crate::query::edge_ends(&body, cube);
        let x_of = |v| {
            body.vertex_points()
                .find(|&(w, _)| w == v)
                .map(|(_, p)| p.x)
        };
        let x1 = if x_of(s) == Some(1.0) { s } else { t };
        let far = body
            .vertex_points()
            .find(|(_, p)| p.equals_exactly(Point3::new(1.3, 0.0, 0.0)))
            .map(|(v, _)| v)
            .expect("the part's far end");
        let line = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (p, q) = crate::query::edge_ends(&body, e);
                (p, q) == (corners[0], far) || (p, q) == (far, corners[0])
            })
            .expect("the part's edge on the line");
        let records = decided(&[
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Edge(cube), crate::Cell::Edge(line)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(corners[0]), crate::Cell::Edge(cube)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(x1), crate::Cell::Edge(line)),
        ]);
        let read = crate::census::confirm_only(&body, &records, band(), None);
        assert_eq!(
            !read.refused.is_empty(),
            into,
            "the part reaching in {into}: {:?}",
            read.refused
        );
        let ties = crate::census::self_ties(&body, &records, false, band());
        assert_eq!(ties.ties.spans.len(), 1, "one span tie: {ties:?}");
    }
}

/// **A span's ends are named by records on the other edge or by a key,
/// and nothing else** (`census::self_ties`, `span_ends`), read on grafted
/// parts with records set by hand:
///
/// - a one-sided span whose common end is a point key the part's corner
///   shares with the cube's: one span tie;
/// - a partial span whose part-side end holds its vertex–edge record on
///   another edge of the part, not on the cube's: `EdgeSpanEndUnrecorded`;
/// - a partial span whose records name a third end (the part's far end
///   on the cube's edge, which no confirm would pass): `EdgeSpan`;
/// - a partial span on a cube edge that a record also ties end to end to
///   a part's edge on the same two point keys: `EdgeSpanOnTiedEdge`.
#[test]
fn a_spans_ends_are_named_by_records_on_the_other_edge_or_by_a_key() {
    let at = |body: &Body<f64>, p: [f64; 3], not: &[VertexKey]| {
        body.vertex_points()
            .find(|(v, q)| q.equals_exactly(Point3::from_array(p)) && !not.contains(v))
            .map(|(v, _)| v)
            .expect("a vertex there")
    };
    let edge = |body: &Body<f64>, v: VertexKey, w: VertexKey| {
        body.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (s, t) = crate::query::edge_ends(body, e);
                (s, t) == (v, w) || (s, t) == (w, v)
            })
            .expect("an edge between the two")
    };
    let records = decided;
    let low = |o: [f64; 3], len: f64| -> Part {
        (o, [len, 0.0, 0.0], [0.0, -0.3, -0.1], [0.0, -0.1, -0.3])
    };
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let read = |body: &Body<f64>, r: &crate::ContactRecords| {
        crate::census::self_ties(body, r, false, band())
    };
    let kinds = |r: &crate::census::SelfTies<f64>| r.unread.iter().map(|u| u.2).collect::<Vec<_>>();
    // One-sided, the corner on the cube's point key at the origin.
    let (mut body, corners, cube) = cube_and_parts(&[low([0.0, 0.0, 0.0], 0.5)]);
    let origin = at(&body, [0.0, 0.0, 0.0], &corners);
    let (old, key) = (body.vertices[corners[0]].point, body.vertices[origin].point);
    body.vertices[corners[0]].point = key;
    body.points.remove(old);
    let far = at(&body, [0.5, 0.0, 0.0], &[]);
    let line = edge(&body, corners[0], far);
    let got = read(
        &body,
        &records(&[
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Edge(cube), crate::Cell::Edge(line)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(far), crate::Cell::Edge(cube)),
        ]),
    );
    assert!(
        got.unread.is_empty() && got.ties.spans.len() == 1,
        "one-sided on a point key: {got:?}"
    );
    // Partial, (1/2, 0, 0) to (13/10, 0, 0).
    let (body, corners, cube) = cube_and_parts(&[low([0.5, 0.0, 0.0], 0.8)]);
    let c = corners[0];
    let far = at(&body, [1.3, 0.0, 0.0], &[]);
    let line = edge(&body, c, far);
    let x1 = at(&body, [1.0, 0.0, 0.0], &[]);
    let other = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&body, e);
            e != line && (s == c || t == c)
        })
        .expect("another edge of the part at its corner");
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let span = (crate::Cell::Edge(cube), crate::Cell::Edge(line));
    let got = read(
        &body,
        &records(&[
            span,
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(c), crate::Cell::Edge(cube)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(x1), crate::Cell::Edge(other)),
        ]),
    );
    assert!(
        kinds(&got).contains(&crate::UnreadTie::EdgeSpanEndUnrecorded),
        "an end recorded on a third edge: {got:?}"
    );
    let got = read(
        &body,
        &records(&[
            span,
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(c), crate::Cell::Edge(cube)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(x1), crate::Cell::Edge(line)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(far), crate::Cell::Edge(cube)),
        ]),
    );
    assert!(
        kinds(&got).contains(&crate::UnreadTie::EdgeSpan),
        "three ends named: {got:?}"
    );
    // The same partial span, the cube's edge also tied end to end to a
    // part's edge on its two point keys.
    let (mut body, corners, cube) = cube_and_parts(&[
        low([0.5, 0.0, 0.0], 0.8),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.1, -0.3],
            [0.0, 0.3, -0.1],
        ),
    ]);
    let (c, twin) = (corners[0], corners[1]);
    let (s0, s1) = crate::query::edge_ends(&body, cube);
    let x_is_1 = |v| body.vertex_points().any(|(w, p)| w == v && p.x == 1.0);
    let (origin, x1) = if x_is_1(s1) { (s0, s1) } else { (s1, s0) };
    let twin_end = at(&body, [1.0, 0.0, 0.0], &[x1]);
    let twin_line = edge(&body, twin, twin_end);
    for (v, onto) in [(twin, origin), (twin_end, x1)] {
        let (old, key) = (body.vertices[v].point, body.vertices[onto].point);
        body.vertices[v].point = key;
        body.points.remove(old);
    }
    let far = at(&body, [1.3, 0.0, 0.0], &[]);
    let line = edge(&body, c, far);
    let got = read(
        &body,
        &records(&[
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Edge(cube), crate::Cell::Edge(twin_line)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Edge(cube), crate::Cell::Edge(line)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(c), crate::Cell::Edge(cube)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (crate::Cell::Vertex(x1), crate::Cell::Edge(line)),
        ]),
    );
    assert!(
        kinds(&got).contains(&crate::UnreadTie::EdgeSpanOnTiedEdge) && got.ties.edges.len() == 1,
        "a span on an edge tied end to end: {got:?}"
    );
}

/// **A one-sided span and a span inside an edge, built by the Boolean,
/// finish at the gate.** Two wedges on the `z` axis joined by a bar, as
/// [`wedges_along_part_of_a_line`]: over `z ∈ (0, 1)` and `(1/2, 1)`,
/// sharing their top end; and over `(0, 3/2)` and `(1/2, 1)`, the second
/// edge inside the first. Each finishes with one span tie and nothing
/// refused.
#[test]
fn one_sided_and_inside_spans_finish_at_the_gate() {
    for (what, outer, inner) in [
        ("one-sided", (0.0, 1.0), (0.5, 1.0)),
        ("inside", (0.0, 1.5), (0.5, 1.0)),
    ] {
        let joined = all_united(&[
            wedge((0.0, 0.0), (0.0, 60.0), outer),
            wedge((0.0, 0.0), (90.0, 150.0), inner),
            block((-0.3, 0.45), (0.55, 0.7), (0.6, 0.9)),
        ]);
        let body: &Body<f64> = &joined;
        assert_eq!(body.solids().count(), 1, "{what}: the bar makes one solid");
        let read = crate::census::self_ties(body, joined.records(), false, band());
        assert!(
            read.unread.is_empty() && read.sides.is_empty() && read.ties.spans.len() == 1,
            "{what}: one span tie, nothing refuses: {read:?}"
        );
    }
}

/// The cube's face `z = 0`, of `body` built by [`cube_and_parts`].
pub(crate) fn cube_floor(body: &Body<f64>, parts: &[VertexKey]) -> crate::FaceKey {
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| {
            body.face(f).is_some_and(|face| {
                face.boundary().all(|m| {
                    !parts.contains(&m.vertex())
                        && body
                            .vertex_points()
                            .any(|(v, p)| v == m.vertex() && p.z == 0.0)
                })
            })
        })
        .expect("the cube's face z = 0")
}

/// **A face a tie cuts lists its walk as its loop runs it, and the edge
/// behind each side** (`clearance::boundary_of`): the unit cube with a part
/// whose edge is tied to the cube's along `y = z = 0` from `x = 1/2` to
/// `1`, the part's carrier running the cube's way and against it. Each of
/// the two edges is cut in two, so the four faces holding one walk five
/// rows. On every face each row ends where the next starts and runs its
/// rim the way the face's use of it does, and the side it is on is the
/// face's own edge there.
///
/// Red if a cut rim's pieces are listed in the edge's order where the loop
/// runs against it, or a piece's own turn is not read.
#[test]
fn a_cut_faces_walk_lists_its_rims_pieces_as_its_loop_runs_them() {
    use crate::rest_facts::SpanTie;
    let (low, deep) = ([0.0, -0.3, -0.1], [0.0, -0.1, -0.3]);
    for (what, part) in [
        ("along", ([0.5, 0.0, 0.0], [0.8, 0.0, 0.0], low, deep)),
        ("against", ([1.3, 0.0, 0.0], [-0.8, 0.0, 0.0], deep, low)),
    ] {
        let (body, _, cube) = cube_and_parts(&[part]);
        let ends = |e| <[VertexKey; 2]>::from(crate::query::edge_ends(&body, e));
        let x_of = |v| {
            let (_, p) = body
                .vertex_points()
                .find(|&(w, _)| w == v)
                .expect("a point");
            (p.y == 0.0 && p.z == 0.0).then_some(p.x)
        };
        let on_line = |e: &crate::EdgeKey| ends(*e).iter().all(|&v| x_of(v).is_some());
        let own = body.edges().map(|(e, _)| e);
        let own = own
            .filter(|&e| e != cube)
            .find(on_line)
            .expect("the part's edge");
        let end = |e, near: f64| {
            let off = |v| (x_of(v).expect("on the line") - near).abs();
            let [a, b] = ends(e);
            if off(a) < off(b) { a } else { b }
        };
        let (from, to) = (end(own, 0.5), end(cube, 1.0));
        let ties = RecordTies {
            on_edges: vec![(from, cube), (to, own)],
            spans: vec![SpanTie {
                edges: [cube, own],
                ends: [from, to],
            }],
            ..RecordTies::default()
        };
        let ties = crate::clearance::PointTies::of_tied(&body, &ties);
        let mut cut = 0;
        for (face, _) in body.faces() {
            let (_, b, named) =
                crate::clearance::boundary_of(&body, face, &ties).expect("it lifts");
            let walk = b.walk.as_ref().expect("its walk");
            assert!(walk.rings.is_empty(), "{what}: no ring");
            let run = |(i, plus): crate::injective::Step| {
                let r = &b.edges[i];
                assert_eq!(r.uses.len(), 1, "{what}: used once");
                assert_eq!(r.uses[0].plus, plus, "{what}: run as the face uses it");
                if plus { r.ends } else { [r.ends[1], r.ends[0]] }
            };
            let next = walk.outer.iter().cycle().skip(1);
            for (&step, &next) in walk.outer.iter().zip(next) {
                assert_eq!(run(step)[1], run(next)[0], "{what}: end to start");
                let behind = named.behind_side((b.edges[step.0].key, step.1));
                assert!(
                    behind.is_some_and(|e| crate::census::bounds_face(&body, e, face)),
                    "{what}: the side's edge is the face's own: {behind:?}"
                );
            }
            cut += usize::from(walk.outer.len() == 5);
            assert!(matches!(walk.outer.len(), 4 | 5), "{what}: a square's rows");
        }
        assert_eq!(cut, 4, "{what}: two faces on each edge");
    }
}

/// **A line edge tied along part of a face's interior is one shared edge
/// with the face there, a slit of it, and nothing else.** The unit cube
/// with parts whose edge lies in its face `z = 0`, each turned away below
/// it, its ties set as tier 3′ keeps confirmed records (the slit, and each
/// end: a vertex tied inside the face, a corner of the face tied inside the
/// edge, or an end tied to a corner). Asked of the question:
///
/// - **Embedded**: wholly inside the face; ending at its corner at
///   `(1, 1, 0)`; from rim to rim, the face's diagonal, its ends tied
///   to the corners at the origin and `(1, 1, 0)`; and running on outside
///   the cube through one corner of the face or through two, where the
///   part, wholly below `z = 0`, meets the cube along the slit alone;
/// - **Crosses**: a tied slit with a block through the face elsewhere, or
///   through the part's edge past the face; and the rim-to-rim slit with a
///   block through the face on either side of it, which the question still
///   reads as the face's;
/// - **refused, never told it crosses**: the slit untied (its ends still
///   tied).
///
/// The untied slit is pinned refused and never told it crosses: at the
/// question a refusal, neither embedded nor crossing; at the refinish every
/// finding an undecided embedding, none a meeting. What ends its walk
/// today is the pair budget. An edge with no rest refuses (DESIGN
/// `[topology.tiers]`, PR 9737): the pin tightens to that refusal, naming
/// the edge, once the rest ask is wired in
/// (`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`),
/// and to `UnrecordedContact` once the census tells it
/// (`work/embedgate/a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it.md`).
#[test]
fn a_line_edge_tied_along_a_faces_interior_is_a_slit_of_it_and_nothing_else() {
    use crate::rest_facts::SlitTie;
    // A part along `dir` from `o`, `len` long, below `z = 0`.
    let along = |o: [f64; 2], dir: [f64; 2], len: f64| -> Part {
        let a = [dir[0] * len, dir[1] * len, 0.0];
        let b = [0.2 * dir[1], -0.2 * dir[0], -0.1];
        ([o[0], o[1], 0.0], a, b, [0.0, 0.0, -0.3])
    };
    let block =
        |o: [f64; 3], s: f64| -> Part { (o, [s, 0.0, 0.0], [0.0, s, 0.0], [0.0, 0.0, 0.2]) };
    let diagonal = [1.0, 1.0];
    let x = [1.0, 0.0];
    let at = |body: &Body<f64>, p: [f64; 3], not: &[VertexKey]| {
        body.vertex_points()
            .find(|(v, q)| (*q - Point3::from_array(p)).norm() < 1e-12 && !not.contains(v))
            .map(|(v, _)| v)
            .expect("a vertex there")
    };
    // (what, parts, where the part's edge ends, the ties, embedded)
    struct Row {
        what: &'static str,
        parts: Vec<Part>,
        far: [f64; 3],
        ends: &'static str,
        tied: bool,
        embeds: bool,
    }
    let row = |what, parts, far, ends, tied, embeds| Row {
        what,
        parts,
        far,
        ends,
        tied,
        embeds,
    };
    let inside = along([0.3, 0.5], x, 0.4);
    let partly = along([0.5, 0.5], diagonal, 0.8);
    let to_rim = along([0.5, 0.5], diagonal, 0.5);
    let rim_to_rim = along([0.0, 0.0], diagonal, 1.0);
    let through = along([-0.2, -0.2], diagonal, 1.4);
    let rows = [
        row(
            "wholly inside",
            vec![inside],
            [0.7, 0.5, 0.0],
            "in-in",
            true,
            true,
        ),
        row(
            "wholly inside, untied",
            vec![inside],
            [0.7, 0.5, 0.0],
            "in-in",
            false,
            false,
        ),
        row(
            "wholly inside, and a block through the face",
            vec![inside, block([0.6, 0.1, -0.1], 0.1)],
            [0.7, 0.5, 0.0],
            "in-in",
            true,
            false,
        ),
        row(
            "partly over, out through a corner",
            vec![partly],
            [1.3, 1.3, 0.0],
            "in-corner",
            true,
            true,
        ),
        row(
            "partly over, and a block through the face",
            vec![partly, block([0.6, 0.1, -0.1], 0.1)],
            [1.3, 1.3, 0.0],
            "in-corner",
            true,
            false,
        ),
        row(
            "partly over, and a block through the edge past the face",
            vec![partly, block([1.1, 1.1, -0.05], 0.1)],
            [1.3, 1.3, 0.0],
            "in-corner",
            true,
            false,
        ),
        row(
            "ending at a corner",
            vec![to_rim],
            [1.0, 1.0, 0.0],
            "in-end",
            true,
            true,
        ),
        row(
            "rim to rim",
            vec![rim_to_rim],
            [1.0, 1.0, 0.0],
            "end-end",
            true,
            true,
        ),
        row(
            "through two corners",
            vec![through],
            [1.2, 1.2, 0.0],
            "corner-corner",
            true,
            true,
        ),
        row(
            "through two corners, and a block through the face",
            vec![through, block([0.6, 0.1, -0.1], 0.1)],
            [1.2, 1.2, 0.0],
            "corner-corner",
            true,
            false,
        ),
        row(
            "through two corners, and a block through the edge past the face",
            vec![through, block([1.1, 1.1, -0.05], 0.1)],
            [1.2, 1.2, 0.0],
            "corner-corner",
            true,
            false,
        ),
        row(
            "rim to rim, and a block through the face on one side",
            vec![rim_to_rim, block([0.6, 0.1, -0.1], 0.1)],
            [1.0, 1.0, 0.0],
            "end-end",
            true,
            false,
        ),
        row(
            "rim to rim, and a block through the face on the other",
            vec![rim_to_rim, block([0.1, 0.6, -0.1], 0.1)],
            [1.0, 1.0, 0.0],
            "end-end",
            true,
            false,
        ),
    ];
    for r in rows {
        let (body, corners, _) = cube_and_parts(&r.parts);
        let c = corners[0];
        let point_of = |v| body.vertex_points().find(|&(w, _)| w == v).map(|(_, p)| p);
        let (edge, far) = body
            .edges()
            .map(|(e, _)| e)
            .find_map(|e| {
                let (s, t) = crate::query::edge_ends(&body, e);
                let other = if s == c {
                    t
                } else if t == c {
                    s
                } else {
                    return None;
                };
                let p = point_of(other)?;
                ((p - Point3::from_array(r.far)).norm() < 1e-12).then_some((e, other))
            })
            .expect("the part's edge in the face");
        let floor = cube_floor(&body, &corners);
        let cube_at = |p: [f64; 3]| at(&body, p, &[c, far]);
        let mut ties = RecordTies::default();
        let ends = match r.ends {
            "in-in" => {
                ties.on_faces = vec![(c, floor), (far, floor)];
                [c, far]
            }
            "in-corner" => {
                let corner = cube_at([1.0, 1.0, 0.0]);
                ties.on_faces = vec![(c, floor)];
                ties.on_edges = vec![(corner, edge)];
                [c, corner]
            }
            "in-end" => {
                ties.on_faces = vec![(c, floor)];
                ties.vertices = vec![[cube_at([1.0, 1.0, 0.0]), far]];
                [c, far]
            }
            "end-end" => {
                ties.vertices = vec![
                    [cube_at([0.0, 0.0, 0.0]), c],
                    [cube_at([1.0, 1.0, 0.0]), far],
                ];
                [c, far]
            }
            _ => {
                let (o, d) = (cube_at([0.0, 0.0, 0.0]), cube_at([1.0, 1.0, 0.0]));
                ties.on_edges = vec![(o, edge), (d, edge)];
                [o, d]
            }
        };
        if r.tied {
            ties.slits = vec![SlitTie {
                edge,
                face: floor,
                ends: ends.map(TiePoint::Vertex),
            }];
        }
        let got = verdict_tied(&body, ties);
        match r.embeds {
            true => assert!(matches!(got, Embedding::Embedded), "{}: {got:?}", r.what),
            false if !r.tied => {
                assert!(
                    matches!(got, Embedding::Refused(_)),
                    "{}: refused, never told it crosses: {got:?}",
                    r.what
                )
            }
            false => assert!(matches!(got, Embedding::Crosses(_)), "{}: {got:?}", r.what),
        }
    }
}

/// **The sides along a slit are read at the gate** (`census::self_ties`,
/// `slit_sides`): the unit cube and a part whose edge lies in its face
/// `z = 0`, with an edge–face record and a record at each end. The
/// part's edge from `(1/2, 1/2, 0)` to the face's corner at `(1, 1, 0)`
/// (partly over the face, ending on its rim), and the face's diagonal
/// from corner to corner (rim to rim). The part reaching into the cube's
/// material refuses at the tie reading, the slit's own reading finding
/// the edge's wedge through the face along the overlap
/// (`FaceThroughEdgeWedge`); turned away below the face, it is a slit tie
/// and nothing refuses.
#[test]
fn the_sides_along_a_slit_are_read_at_the_gate() {
    let records = decided;
    for (what, from, len) in [("partly over", 0.5, 0.5), ("rim to rim", 0.0, 1.0)] {
        for into in [true, false] {
            let z = if into { 1.0 } else { -1.0 };
            let part: Part = (
                [from, from, 0.0],
                [len, len, 0.0],
                [0.2, -0.2, 0.1 * z],
                [0.0, 0.0, 0.3 * z],
            );
            let part = if into {
                (part.0, part.1, part.3, part.2)
            } else {
                part
            };
            let (body, corners, _) = cube_and_parts(&[part]);
            let c = corners[0];
            let point_of = |v| body.vertex_points().find(|&(w, _)| w == v).map(|(_, p)| p);
            let (edge, far) = body
                .edges()
                .map(|(e, _)| e)
                .find_map(|e| {
                    let (s, t) = crate::query::edge_ends(&body, e);
                    let other = if s == c {
                        t
                    } else if t == c {
                        s
                    } else {
                        return None;
                    };
                    let p = point_of(other)?;
                    (p.x == 1.0 && p.y == 1.0 && p.z == 0.0).then_some((e, other))
                })
                .expect("the part's edge in the face");
            let floor = cube_floor(&body, &corners);
            let cube_at = |p: [f64; 3]| {
                body.vertex_points()
                    .find(|(v, q)| {
                        q.equals_exactly(Point3::from_array(p)) && !corners.contains(v) && *v != far
                    })
                    .map(|(v, _)| v)
                    .expect("a corner of the cube")
            };
            let start = if from == 0.0 {
                (
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    crate::Cell::Vertex(cube_at([0.0, 0.0, 0.0])),
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    crate::Cell::Vertex(c),
                )
            } else {
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                (crate::Cell::Vertex(c), crate::Cell::Face(floor))
            };
            let r = records(&[
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                (crate::Cell::Edge(edge), crate::Cell::Face(floor)),
                start,
                (
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    crate::Cell::Vertex(cube_at([1.0, 1.0, 0.0])),
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    crate::Cell::Vertex(far),
                ),
            ]);
            let read = crate::census::self_ties(&body, &r, false, band());
            assert_eq!(
                read.ties.slits.len(),
                1,
                "{what}, reaching in {into}: one slit tie: {read:?}"
            );
            // Reaching in, the slit's own reading finds the edge's wedge
            // through the face along the overlap, beside what its ends'
            // readings find at its ends.
            let along = read
                .sides
                .iter()
                .any(|f| matches!(f, crate::ValidationError::FaceThroughEdgeWedge { .. }));
            assert_eq!(
                (along, !read.sides.is_empty()),
                (into, into),
                "{what}, reaching in {into}: {:?}",
                read.sides
            );
        }
    }
}

/// **A ridge resting on its own solid's floor**: the block `[0, 4]³` less
/// a slot open at `x = 0`, `x ∈ (−1, 3)`, `y ∈ (1, 5/2)`, through `z`,
/// whose floor is the face `y = 1`; and a triangular ridge over `z ∈ (1,
/// 3)` whose edge at `(3/2, 1)` lies in the floor and whose top is flush
/// with the slot's ceiling. United by the Boolean, each record carried in:
/// an edge–face record of the ridge's edge in the floor, and the records
/// of its two ends inside the floor.
fn a_ridge_on_its_floor() -> AtRestBody<f64> {
    let solid = block((0.0, 4.0), (0.0, 4.0), (0.0, 4.0));
    let slot = block((-1.0, 3.0), (1.0, 2.5), (-1.0, 5.0));
    let ridge =
        crate::test_support::prism_z::<f64>(&[(1.5, 1.0), (2.1, 2.5), (0.9, 2.5)], 1.0, 3.0, tol());
    let ridge = crate::finish(crate::Built::of(ridge.body), tol()).expect("the ridge finishes");
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let cut = match crate::subtract(&solid, &slot, tol()) {
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the slot subtracts: {other:?}"),
    };
    united(&cut, &ridge)
}

/// **A line edge a record ties along a face's interior is a slit of it,
/// and only there.** The ridge on its floor: with every record the gate
/// finishes it, `self_ties` reading one slit; with the edge–face record
/// dropped, the gate refuses it, never telling it crosses; with an end's vertex–face record
/// dropped, it refuses `EdgeFaceEndUnrecorded`.
///
/// The untied slit is pinned refused and never told it crosses: at the
/// question a refusal, neither embedded nor crossing; at the refinish every
/// finding an undecided embedding, none a meeting. What ends its walk
/// today is the pair budget. An edge with no rest refuses (DESIGN
/// `[topology.tiers]`, PR 9737): the pin tightens to that refusal, naming
/// the edge, once the rest ask is wired in
/// (`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`),
/// and to `UnrecordedContact` once the census tells it
/// (`work/embedgate/a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it.md`).
#[test]
fn a_recorded_slit_is_shared_and_only_there() {
    let joined = a_ridge_on_its_floor();
    let body: &Body<f64> = &joined;
    assert_eq!(body.solids().count(), 1, "one solid");
    let read = crate::census::self_ties(body, joined.records(), false, band());
    assert!(
        read.unread.is_empty() && read.sides.is_empty() && read.ties.slits.len() == 1,
        "one slit tie, nothing refuses: {read:?}"
    );
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let dropping = |drop: &dyn Fn(crate::ContactKind) -> bool| -> crate::ContactRecords {
        let mut first = true;
        joined
            .records()
            .rows()
            .iter()
            .filter(|r| {
                let gone = first && drop(r.record.kind());
                first &= !gone;
                !gone
            })
            .cloned()
            .collect()
    };
    let refusal = refinished(
        body,
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        dropping(&|k| matches!(k, crate::ContactKind::EdgeFace(..))),
    );
    assert!(
        refused_never_told_crossing(&refusal),
        "the slit untied is refused, never told it crosses: {refusal:?}"
    );
    let refusal = refinished(
        body,
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        dropping(&|k| matches!(k, crate::ContactKind::VertexFace(..))),
    );
    assert!(
        format!("{refusal:?}").contains("EdgeFaceEndUnrecorded"),
        "an end untied: {refusal:?}"
    );
}

/// **A slit reads as its records say, and the faces around it are asked
/// everywhere else.** The unit cube with a part whose edge lies in the
/// cube's floor `z = 0`, grafted into the cube's solid and asked of the
/// question directly with its ties set by hand, as tier 3′ keeps them:
///
/// - **inside** (both ends punctures of the floor, either order) and
///   **rim to rim** (both ends tied to the floor's corners): embedded
///   alone, and crossing where a block stands through the floor beside
///   the slit on either side, across it, or past either end, or through
///   the part's own face only;
/// - a slit **cut** at its middle by another part's corner tied inside
///   its edge, or beside a **puncture** of the floor by another part's
///   corner: embedded tied, not embedded with that corner's tie missing
///   (or only as a puncture where it rests in the slit's edge), and
///   crossing with a block beside the tied puncture;
/// - a slit whose **far end is named by no tie**, or stated **twice**:
///   the floor does not lift, and the question refuses it
///   (`clearance::boundary_of`; read on, the untied end is found as a
///   crossing);
/// - an edge reaching **past the floor's rim** with both ends read as
///   punctures, and an edge whose **ends are tied with no slit**: never
///   embedded.
#[test]
fn a_slit_reads_as_its_records_say() {
    use crate::rest_facts::SlitTie;
    #[derive(Clone, Copy)]
    enum Ties {
        /// Both ends punctures of the floor, the slit from the corner.
        In,
        /// Both ends punctures, the slit stated from the far end.
        InReversed,
        /// The slit's start a puncture, its far end tied to nothing.
        FarUntied,
        /// The slit stated twice.
        Twice,
        /// [`Self::In`], and the second part's corner a puncture.
        InAndPuncture,
        /// [`Self::InAndPuncture`], and that corner tied inside the slit's
        /// edge.
        InAndCut,
        /// Both ends tied to the floor's corners `(0, 0)` and `(1, 1)`.
        RimToRim,
        /// [`Self::RimToRim`] with no slit.
        RimToRimNoSlit,
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Expect {
        Embedded,
        Crosses,
        /// Refused, the floor not lifting.
        Refused,
        NotEmbedded,
    }
    use Expect::{Crosses, Embedded, NotEmbedded, Refused};
    let along = |o: [f64; 2], dir: [f64; 2], len: f64| -> Part {
        let a = [dir[0] * len, dir[1] * len, 0.0];
        let b = [0.2 * dir[1], -0.2 * dir[0], -0.1];
        ([o[0], o[1], 0.0], a, b, [0.0, 0.0, -0.3])
    };
    let block =
        |o: [f64; 3], s: f64| -> Part { (o, [s, 0.0, 0.0], [0.0, s, 0.0], [0.0, 0.0, 0.2]) };
    let rest =
        |o: [f64; 3]| -> Part { (o, [-0.1, 0.1, -0.2], [0.1, 0.1, -0.2], [0.0, 0.05, -0.3]) };
    let inside = along([0.3, 0.5], [1.0, 0.0], 0.4);
    let partly = along([0.5, 0.5], [1.0, 1.0], 0.8);
    let rim_to_rim = along([0.0, 0.0], [1.0, 1.0], 1.0);
    let (end, corner) = ([0.7, 0.5, 0.0], [1.0, 1.0, 0.0]);
    /// What a row is, its parts, where the slit's edge ends, its ties and
    /// what the question reads.
    type Row = (&'static str, Vec<Part>, [f64; 3], Ties, Expect);
    let rows: Vec<Row> = vec![
        ("inside", vec![inside], end, Ties::In, Embedded),
        (
            "inside, stated from its far end",
            vec![inside],
            end,
            Ties::InReversed,
            Embedded,
        ),
        (
            "a block beside it, +y",
            vec![inside, block([0.45, 0.52, -0.1], 0.05)],
            end,
            Ties::In,
            Crosses,
        ),
        (
            "a block beside it, -y",
            vec![inside, block([0.45, 0.43, -0.1], 0.05)],
            end,
            Ties::In,
            Crosses,
        ),
        (
            "a block across it",
            vec![inside, block([0.45, 0.45, -0.1], 0.1)],
            end,
            Ties::In,
            Crosses,
        ),
        (
            "a block past its start",
            vec![inside, block([0.25, 0.47, -0.1], 0.03)],
            end,
            Ties::In,
            Crosses,
        ),
        (
            "a block past its far end",
            vec![inside, block([0.72, 0.47, -0.1], 0.03)],
            end,
            Ties::In,
            Crosses,
        ),
        (
            "a block through the part alone",
            vec![inside, block([0.45, 0.32, -0.25], 0.1)],
            end,
            Ties::In,
            Crosses,
        ),
        (
            "rim to rim, a block across it",
            vec![rim_to_rim, block([0.45, 0.45, -0.1], 0.1)],
            corner,
            Ties::RimToRim,
            Crosses,
        ),
        (
            "rim to rim, a block beside it",
            vec![rim_to_rim, block([0.45, 0.52, -0.1], 0.03)],
            corner,
            Ties::RimToRim,
            Crosses,
        ),
        (
            "rim to rim, a block at a corner",
            vec![rim_to_rim, block([0.9, 0.85, -0.1], 0.04)],
            corner,
            Ties::RimToRim,
            Crosses,
        ),
        (
            "past the rim, read as punctures",
            vec![partly],
            [1.3, 1.3, 0.0],
            Ties::In,
            NotEmbedded,
        ),
        (
            "its far end named by no tie",
            vec![inside],
            end,
            Ties::FarUntied,
            Refused,
        ),
        (
            "the same slit twice",
            vec![inside],
            end,
            Ties::Twice,
            Refused,
        ),
        (
            "cut, tied",
            vec![inside, rest([0.5, 0.5, 0.0])],
            end,
            Ties::InAndCut,
            Embedded,
        ),
        (
            "cut, read as a puncture",
            vec![inside, rest([0.5, 0.5, 0.0])],
            end,
            Ties::InAndPuncture,
            NotEmbedded,
        ),
        (
            "cut, untied",
            vec![inside, rest([0.5, 0.5, 0.0])],
            end,
            Ties::In,
            NotEmbedded,
        ),
        (
            "beside a puncture, tied",
            vec![inside, rest([0.5, 0.7, 0.0])],
            end,
            Ties::InAndPuncture,
            Embedded,
        ),
        (
            "beside a puncture, untied",
            vec![inside, rest([0.5, 0.7, 0.0])],
            end,
            Ties::In,
            NotEmbedded,
        ),
        (
            "beside a puncture, a block beside that",
            vec![
                inside,
                rest([0.5, 0.7, 0.0]),
                block([0.53, 0.66, -0.1], 0.02),
            ],
            end,
            Ties::InAndPuncture,
            Crosses,
        ),
        (
            "its ends tied with no slit",
            vec![rim_to_rim],
            corner,
            Ties::RimToRimNoSlit,
            NotEmbedded,
        ),
    ];
    let at = |body: &Body<f64>, p: [f64; 3], not: &[VertexKey]| {
        body.vertex_points()
            .find(|(v, q)| q.equals_exactly(Point3::from_array(p)) && !not.contains(v))
            .map(|(v, _)| v)
            .expect("a vertex there")
    };
    let mut off = Vec::new();
    for (what, parts, far_at, tied, expect) in rows {
        let (body, corners, _) = cube_and_parts(&parts);
        let c = corners[0];
        // The part's edge from its corner to its vertex at `far_at`: a
        // rim-to-rim slit's far end shares its point with a cube corner.
        let (edge, far) = body
            .edges()
            .map(|(e, _)| e)
            .find_map(|e| {
                let (s, t) = crate::query::edge_ends(&body, e);
                let other = [(s, t), (t, s)]
                    .into_iter()
                    .find_map(|(a, b)| (a == c).then_some(b))?;
                body.vertex_points()
                    .any(|(v, p)| v == other && p.equals_exactly(Point3::from_array(far_at)))
                    .then_some((e, other))
            })
            .expect("the part's edge in the floor");
        let floor = cube_floor(&body, &corners);
        let slit = |ends: [VertexKey; 2]| SlitTie {
            edge,
            face: floor,
            ends: ends.map(TiePoint::Vertex),
        };
        let mut ties = RecordTies::default();
        match tied {
            Ties::In | Ties::Twice | Ties::InAndPuncture | Ties::InAndCut => {
                ties.on_faces = vec![(c, floor), (far, floor)];
                ties.slits = vec![slit([c, far])];
            }
            Ties::InReversed => {
                ties.on_faces = vec![(far, floor), (c, floor)];
                ties.slits = vec![slit([far, c])];
            }
            Ties::FarUntied => {
                ties.on_faces = vec![(c, floor)];
                ties.slits = vec![slit([c, far])];
            }
            Ties::RimToRim | Ties::RimToRimNoSlit => {
                ties.vertices = vec![
                    [at(&body, [0.0, 0.0, 0.0], &[c, far]), c],
                    [at(&body, [1.0, 1.0, 0.0], &[c, far]), far],
                ];
                if matches!(tied, Ties::RimToRim) {
                    ties.slits = vec![slit([c, far])];
                }
            }
        }
        match tied {
            Ties::Twice => ties.slits.push(slit([c, far])),
            Ties::InAndPuncture => ties.on_faces.push((corners[1], floor)),
            Ties::InAndCut => {
                ties.on_faces.push((corners[1], floor));
                ties.on_edges = vec![(corners[1], edge)];
            }
            _ => {}
        }
        let got = verdict_tied(&body, ties);
        let read = match got {
            Embedding::Embedded => Embedded,
            Embedding::Crosses(_) => Crosses,
            Embedding::Refused(crate::clearance::EngineRefusal::Unsupported {
                carrier, ..
            }) if carrier.contains("does not read") => Refused,
            _ => NotEmbedded,
        };
        let held = match expect {
            NotEmbedded => read != Embedded,
            _ => read == expect,
        };
        if !held {
            off.push(format!("{what}: expected {expect:?}, read {got:?}"));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// The other two edges of a part below the cube's floor, its first
/// edge along the floor's diagonal; and the same turned up into the cube.
const BELOW: [[f64; 3]; 2] = [[0.2, -0.2, -0.1], [0.0, 0.0, -0.3]];
const ABOVE: [[f64; 3]; 2] = [[0.0, 0.0, 0.3], [0.2, -0.2, 0.1]];

/// What [`a_slit_and_a_span`]'s records leave out.
#[derive(Clone, Copy, PartialEq)]
enum Without {
    Nothing,
    /// The corner and the second edge's start as one point.
    TheCorner,
    /// The second edge on the floor.
    TheSecondOnTheFloor,
    /// The second edge's start on the floor: its own slit has one end named.
    TheSecondsStart,
}

/// The two parts of [`a_slit_and_a_span`]: where each one's edge runs from
/// and to along the diagonal, and the first's other two edges.
#[derive(Clone, Copy)]
struct Parts {
    first: [f64; 2],
    wedge: [[f64; 3]; 2],
    second: [f64; 2],
}

impl Parts {
    /// The first part below the floor, from 1/2 to 1.3, and the second from
    /// `start` to 3/2.
    fn from(start: f64) -> Self {
        Self {
            first: [0.5, 1.3],
            wedge: BELOW,
            second: [start, 1.5],
        }
    }
}

/// **An edge in the cube's floor and tied to another edge past it**: the
/// unit cube and a part whose edge runs along the diagonal of the cube's
/// floor from inside it, out through the corner `(1, 1, 0)` where it
/// reaches so far, a slit of the floor up to the corner; and a second part
/// below the floor, its edge on the same line, on the other side of the
/// first's wedge ([`Parts`]). With a block through the floor beside the slit
/// where `blocked`. The body, the ties read of its records but what
/// `without` names, the two edges and the floor.
fn a_slit_and_a_span(
    parts: Parts,
    blocked: bool,
    without: Without,
) -> (
    Body<f64>,
    crate::census::SelfTies<f64>,
    [crate::EdgeKey; 2],
    crate::FaceKey,
) {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let diagonal = |[from, to]: [f64; 2], [b, c]: [[f64; 3]; 2]| -> Part {
        ([from, from, 0.0], [to - from, to - from, 0.0], b, c)
    };
    let [b, c] = parts.wedge;
    let turned = parts.first[0] > parts.first[1];
    let first = diagonal(parts.first, if turned { [c, b] } else { [b, c] });
    let block: Part = (
        [0.6, 0.3, -0.1],
        [0.1, 0.0, 0.0],
        [0.0, 0.1, 0.0],
        [0.0, 0.0, 0.2],
    );
    let second = diagonal(parts.second, [[-0.05, 0.05, -0.3], [-0.2, 0.2, -0.1]]);
    let mut all = vec![first, second];
    all.extend(blocked.then_some(block));
    let (body, corners, _) = cube_and_parts(&all);
    let floor = cube_floor(&body, &corners);
    let point = |v| {
        let mut all = body.vertex_points();
        all.find(|&(w, _)| w == v)
            .map(|(_, p)| p)
            .expect("a live vertex")
    };
    let near = |v, x: f64| {
        let p = point(v);
        (p.x - x).abs() < 1e-9 && (p.y - x).abs() < 1e-9 && p.z == 0.0
    };
    // Part `k`'s edge on the diagonal, and its two ends, the inner first.
    let on_line = |k: usize, [from, to]: [f64; 2]| {
        body.edges()
            .map(|(e, _)| e)
            .find_map(|e| {
                let (s, t) = crate::query::edge_ends(&body, e);
                let own = s == corners[k] || t == corners[k];
                [[s, t], [t, s]]
                    .into_iter()
                    .find(|&[p, q]| own && near(p, from) && near(q, to))
                    .map(|ends| (e, ends))
            })
            .expect("the part's edge on the diagonal")
    };
    let [near_end, far_end] = parts.first;
    let one = [near_end.min(far_end), near_end.max(far_end)];
    let two = parts.second;
    let (first, [first_start, first_end]) = on_line(0, one);
    let (second, [second_start, second_end]) = on_line(1, two);
    let corner = body
        .vertex_points()
        .map(|(v, _)| v)
        .find(|&v| near(v, 1.0) && v != second_start)
        .expect("the cube's corner");
    let mut pairs = vec![(Edge(first), Edge(second))];
    if one == two {
        pairs.push((Vertex(first_start), Vertex(second_start)));
        pairs.push((Vertex(first_end), Vertex(second_end)));
    } else {
        pairs.push((Vertex(second_start), Edge(first)));
        pairs.push((Vertex(first_end), Edge(second)));
    }
    // Each edge on the floor up to the corner, and the corner on each that
    // runs through it.
    for (e, ends, [from, to]) in [
        (first, [first_start, first_end], one),
        (second, [second_start, second_end], two),
    ] {
        if from < 1.0 {
            pairs.push((Edge(e), Face(floor)));
            pairs.push((Vertex(ends[0]), Face(floor)));
        }
        if to < 1.0 {
            pairs.push((Vertex(ends[1]), Face(floor)));
        }
        if from < 1.0 && to > 1.0 {
            pairs.push((Vertex(corner), Edge(e)));
        }
    }
    if two[0] == 1.0 {
        pairs.push((Vertex(corner), Vertex(second_start)));
    }
    let left_out = match without {
        Without::Nothing => None,
        Without::TheCorner => Some((Vertex(corner), Vertex(second_start))),
        Without::TheSecondOnTheFloor => Some((Edge(second), Face(floor))),
        Without::TheSecondsStart => Some((Vertex(second_start), Face(floor))),
    };
    if let Some(left_out) = left_out {
        let held = pairs.len();
        pairs.retain(|&pair| pair != left_out);
        assert_eq!(pairs.len() + 1, held, "one record left out");
    }
    let ties = crate::census::self_ties(&body, &decided(&pairs), false, band());
    (body, ties, [first, second], floor)
}

/// **A slit of a face and a span on one edge are both read where they
/// share no piece of it** ([`a_slit_and_a_span`]): the second edge starting
/// past the corner, or at it, the two vertices joined by a record. One slit
/// and one span, embedded, and crossing with a block through the floor. The
/// slit's edge run the other way, the span before the slit along it: alike.
/// The first part turned up into the cube, the ties are read alike and the
/// slit's sides cross.
#[test]
fn a_slit_beside_a_span_of_its_edge_is_read() {
    let ties = |got: &crate::census::SelfTies<f64>| {
        got.unread.is_empty() && (got.ties.slits.len(), got.ties.spans.len()) == (1, 1)
    };
    let before = Parts {
        first: [1.3, 0.5],
        ..Parts::from(1.1)
    };
    for (parts, blocked) in [
        (Parts::from(1.1), false),
        (Parts::from(1.0), false),
        (Parts::from(1.0), true),
        (before, false),
    ] {
        let start = parts.second[0];
        let (body, got, ..) = a_slit_and_a_span(parts, blocked, Without::Nothing);
        assert!(
            ties(&got) && got.sides.is_empty(),
            "from {start}: one slit and one span, nothing refuses: {got:?}"
        );
        let verdict = verdict_tied(&body, got.ties);
        assert!(
            match verdict {
                Embedding::Embedded => !blocked,
                Embedding::Crosses(_) => blocked,
                Embedding::Refused(_) => false,
            },
            "from {start}, a block through the floor {blocked}: {verdict:?}"
        );
    }
    let above = Parts {
        wedge: ABOVE,
        ..Parts::from(1.1)
    };
    let (_, got, ..) = a_slit_and_a_span(above, false, Without::Nothing);
    assert!(
        ties(&got)
            && got
                .sides
                .iter()
                .any(|f| matches!(f, crate::ValidationError::FaceThroughEdgeWedge { .. })),
        "turned up into the cube, its sides cross: {got:?}"
    );
}

/// **A piece of an edge in a slit and in a span both refuses**
/// ([`a_slit_and_a_span`]):
///
/// - the second edge starting at the corner with no record joining the two
///   vertices: `EdgeFaceOnTiedEdge`, two ends at one place;
/// - starting at `(0.9, 0.9, 0)`, inside the floor, so that the two edges
///   share the slit's last piece: `EdgeFaceOnTiedEdge` with both edges
///   recorded on the floor, and with only the first,
///   `EdgeFaceUnrecordedPair`, naming the second edge and the floor. The
///   question, handed that slit, reads the solid embedded: it would infer
///   the tie. With the second edge's record held and its start's missing,
///   that record's own refusal, and `EdgeFaceOnTiedEdge`: none says a held
///   record is missing;
/// - tied end to end to the first, both wholly inside the floor: the same
///   two refusals, with and without the second edge's record on it, and no
///   other;
/// - starting 3ε past the corner, the order of the two ties in band: the
///   decision's escalation, and no slit read.
#[test]
fn a_piece_in_a_slit_and_a_span_both_refuses() {
    use crate::UnreadTie as U;
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face};
    let kinds = |got: &crate::census::SelfTies<f64>| -> Vec<_> {
        got.unread.iter().map(|&(_, cells, k)| (cells, k)).collect()
    };
    let (_, got, [first, _], floor) =
        a_slit_and_a_span(Parts::from(1.0), false, Without::TheCorner);
    assert_eq!(
        kinds(&got),
        [([Edge(first), Face(floor)], U::EdgeFaceOnTiedEdge)],
        "two ends at one place that nothing joins"
    );
    let (_, got, [first, second], floor) =
        a_slit_and_a_span(Parts::from(0.9), false, Without::Nothing);
    let mut found = kinds(&got);
    found.sort_by_key(|(cells, _)| *cells);
    let mut want = [first, second].map(|e| ([Edge(e), Face(floor)], U::EdgeFaceOnTiedEdge));
    want.sort_by_key(|(cells, _)| *cells);
    assert_eq!(found, want, "a piece in both ties, every record held");
    let (_, got, [first, second], floor) =
        a_slit_and_a_span(Parts::from(0.9), false, Without::TheSecondsStart);
    let mut found = kinds(&got);
    found.sort_by_key(|(cells, _)| *cells);
    let mut want = [
        ([Edge(first), Face(floor)], U::EdgeFaceOnTiedEdge),
        ([Edge(second), Face(floor)], U::EdgeFaceEndUnrecorded),
    ];
    want.sort_by_key(|(cells, _)| *cells);
    assert_eq!(
        found, want,
        "the second edge's record held, its start's not"
    );
    let end_to_end = Parts {
        first: [0.5, 0.8],
        second: [0.5, 0.8],
        ..Parts::from(0.5)
    };
    for without in [Without::Nothing, Without::TheSecondOnTheFloor] {
        let (_, got, [first, second], floor) = a_slit_and_a_span(end_to_end, false, without);
        assert_eq!(got.ties.edges.len(), 1, "one class: {got:?}");
        let mut found = kinds(&got);
        found.sort_by_key(|(cells, _)| *cells);
        let mut want = if without == Without::Nothing {
            [first, second]
                .map(|e| ([Edge(e), Face(floor)], U::EdgeFaceOnTiedEdge))
                .to_vec()
        } else {
            vec![([Edge(second), Face(floor)], U::EdgeFaceUnrecordedPair)]
        };
        want.sort_by_key(|(cells, _)| *cells);
        assert_eq!(found, want, "tied end to end");
        assert!(got.ties.slits.is_empty(), "no slit is read: {got:?}");
    }
    let in_band = Parts::from(3.0f64.mul_add(tol().eps(), 1.0));
    let (_, got, ..) = a_slit_and_a_span(in_band, false, Without::Nothing);
    assert!(
        got.ties.slits.is_empty()
            && got
                .sides
                .iter()
                .any(|f| matches!(f, crate::ValidationError::CensusEscalated { .. })),
        "the order of the two ties in band: {got:?}"
    );
    let (body, got, [first, second], floor) =
        a_slit_and_a_span(Parts::from(0.9), false, Without::TheSecondOnTheFloor);
    assert_eq!(
        kinds(&got),
        [([Edge(second), Face(floor)], U::EdgeFaceUnrecordedPair)],
        "a piece in both ties, the second edge's record on the floor missing"
    );
    assert!(got.ties.slits.is_empty(), "no slit is read: {got:?}");
    let corner = body
        .vertex_points()
        .find(|(_, p)| p.equals_exactly(Point3::new(1.0, 1.0, 0.0)))
        .map(|(v, _)| v)
        .expect("the cube's corner");
    let start = got.ties.on_faces.iter().map(|&(v, _)| v).find(|&v| {
        let (s, t) = crate::query::edge_ends(&body, first);
        v == s || v == t
    });
    let mut handed = got.ties;
    handed.slits.push(crate::rest_facts::SlitTie {
        edge: first,
        face: floor,
        ends: [start.expect("the slit's start in the floor"), corner].map(TiePoint::Vertex),
    });
    let verdict = verdict_tied(&body, handed);
    assert!(
        matches!(verdict, Embedding::Embedded),
        "handed the slit, the question infers the second edge's: {verdict:?}"
    );
}

/// An L, its notch the corner `(1, 1)`.
const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (0.0, 2.0),
];

/// A plate with a slot in its side `y = 2`, over `x ∈ [1, 2]` down to
/// `y = 1`.
const SLOTTED: [(f64, f64); 8] = [
    (-1.0, 0.0),
    (3.0, 0.0),
    (3.0, 2.0),
    (2.0, 2.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (-1.0, 2.0),
];

/// **A prism over `z ∈ [0, 1]` on `profile`, and a part below its floor**,
/// one solid: the part's edge lies in the plane `z = 0` from `o` along the
/// horizontal `a`. Returns the body, that edge's two ends, the edge and the
/// floor.
fn prism_and_part(
    profile: &[(f64, f64)],
    o: [f64; 3],
    a: [f64; 3],
) -> (Body<f64>, [VertexKey; 2], crate::EdgeKey, crate::FaceKey) {
    let mut body = crate::test_support::prism_z::<f64>(profile, 0.0, 1.0, tol()).body;
    let before: Vec<VertexKey> = body.vertices.keys().collect();
    // Off the edge to its right and down, so `a, b, c` is right-handed.
    let (b, c) = ([0.15 * a[1], -0.15 * a[0], -0.1], [0.0, 0.0, -0.3]);
    let start = graft_into_the_solid(&mut body, &part_body((o, a, b, c)), o);
    let end = Point3::new(o[0] + a[0], o[1] + a[1], 0.0);
    let far = body
        .vertex_points()
        .find(|(v, p)| !before.contains(v) && p.equals_exactly(end))
        .map(|(v, _)| v)
        .expect("the part's far vertex");
    let edge = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&body, e);
            (s, t) == (start, far) || (s, t) == (far, start)
        })
        .expect("the part's edge in the floor");
    let floor = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            body.face(f).is_some_and(|face| {
                face.boundary().all(|m| {
                    before.contains(&m.vertex())
                        && body
                            .vertex_points()
                            .any(|(v, p)| v == m.vertex() && p.z == 0.0)
                })
            })
        })
        .expect("the prism's floor");
    (body, [start, far], edge, floor)
}

/// **An edge that leaves a face and enters it again is no slit.** An
/// L-shaped prism over `z ∈ [0, 1]` and a part whose edge lies in its
/// floor from one arm across the notch to the other, both ends inside the
/// floor and tied there by vertex–face records, with an edge–face record
/// of the edge in the floor and none of its two crossings of the rim.
/// The ends name one overlap, but the edge lies in the floor over two
/// cells: the gate refuses the record `EdgeFace` and reads no slit
/// (`census::ties::one_overlap`); the question, handed the slit anyway,
/// does not read the solid embedded.
#[test]
fn an_edge_across_a_notch_is_no_slit() {
    let (body, [start, far], edge, floor) = prism_and_part(&L, [1.8, 0.5, 0.0], [-1.3, 1.3, 0.0]);
    let records = decided(&[
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        (crate::Cell::Edge(edge), crate::Cell::Face(floor)),
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        (crate::Cell::Vertex(start), crate::Cell::Face(floor)),
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        (crate::Cell::Vertex(far), crate::Cell::Face(floor)),
    ]);
    let read = crate::census::self_ties(&body, &records, false, band());
    assert!(
        read.ties.slits.is_empty()
            && read
                .unread
                .iter()
                .any(|u| u.2 == crate::validate::UnreadTie::EdgeFace),
        "the record refuses EdgeFace and no slit is read: {read:?}"
    );
    let handed = RecordTies {
        on_faces: vec![(start, floor), (far, floor)],
        slits: vec![crate::rest_facts::SlitTie {
            edge,
            face: floor,
            ends: [start, far].map(TiePoint::Vertex),
        }],
        ..RecordTies::default()
    };
    let got = verdict_tied(&body, handed);
    assert!(!matches!(got, Embedding::Embedded), "{got:?}");
}

/// The place of vertex `v`.
fn place(body: &Body<f64>, v: VertexKey) -> Point3<f64> {
    body.vertex_points()
        .find(|&(w, _)| w == v)
        .map(|(_, p)| p)
        .expect("a live vertex")
}

/// The edge both of whose ends satisfy `on`.
fn edge_where(body: &Body<f64>, on: impl Fn(Point3<f64>) -> bool) -> crate::EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(body, e);
            on(place(body, s)) && on(place(body, t))
        })
        .expect("an edge there")
}

/// **An end on a face's rim is no end of a slit that starts elsewhere.**
/// The L-shaped prism and a part whose edge runs between `(1.5, 1, 0)`,
/// inside the floor's edge `y = 1`, and `(0.7, 1.8, 0)` inside the floor,
/// over the notch and across the floor's edge `x = 1`. The edge lies in the
/// floor over one cell, and records name two points of it: the one resting
/// inside an edge of the floor's rim, and the one inside the floor. The edge
/// leaves the floor at the first, and the cell's bound is the crossing of
/// `x = 1`, which no record names: refused `EdgeFaceAcrossRim`, no slit
/// read, whichever way the edge runs, so at the cell's near bound and at its
/// far one.
#[test]
fn a_slits_end_is_where_its_edge_enters_the_face() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let mut ran = Vec::new();
    for outward in [false, true] {
        let (body, [from, to], edge, floor) = if outward {
            prism_and_part(&L, [0.7, 1.8, 0.0], [0.8, -0.8, 0.0])
        } else {
            prism_and_part(&L, [1.5, 1.0, 0.0], [-0.8, 0.8, 0.0])
        };
        let (rests, inside) = if outward { (to, from) } else { (from, to) };
        ran.push(crate::query::edge_ends(&body, edge).0 == rests);
        let rim = edge_where(&body, |p| p.y == 1.0 && p.z == 0.0);
        let records = decided(&[
            (Edge(edge), Face(floor)),
            (Vertex(rests), Edge(rim)),
            (Vertex(inside), Face(floor)),
        ]);
        let read = crate::census::self_ties(&body, &records, false, band());
        let kinds: Vec<_> = read.unread.iter().map(|u| u.2).collect();
        assert!(
            read.ties.slits.is_empty() && kinds == [crate::UnreadTie::EdgeFaceAcrossRim],
            "the overlap ends at a crossing no record names: {read:?}"
        );
    }
    assert_ne!(ran[0], ran[1], "the edge runs either way");
}

/// **An edge that touches a face's rim before it enters the face is a slit
/// from where it enters.** The slotted plate and a part below it whose edge
/// runs over the open slot, enters the floor at the slot's corner
/// `w = (1, 1, 0)` and ends inside the floor:
///
/// - from `(2, 1.5, 0)`, resting inside the slot's side `x = 2`;
/// - from `(2, 2, 0)`, tied to the plate's corner there.
///
/// With every contact recorded three points of the edge are named, and the
/// slit runs from `w` to the end inside the floor: embedded. With no record
/// of the edge's touch on the rim, the slit is read as before and the
/// question finds the touch: crossing. With no record of `w`:
/// `EdgeFaceEndUnrecorded`.
#[test]
fn a_slit_starts_where_its_edge_enters_not_where_it_first_touches_the_rim() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    for (o, a) in [
        ([2.0, 1.5, 0.0], [-2.0, -1.0, 0.0]),
        ([2.0, 2.0, 0.0], [-1.5, -1.5, 0.0]),
    ] {
        let (body, [start, far], edge, floor) = prism_and_part(&SLOTTED, o, a);
        let of_plate = |x: f64, y: f64| {
            let mut all = body.vertex_points();
            all.find(|&(v, p)| v != start && p.x == x && p.y == y && p.z == 0.0)
                .map(|(v, _)| v)
                .expect("a corner of the floor")
        };
        let entry = of_plate(1.0, 1.0);
        let side = edge_where(&body, |p| p.x == 2.0 && p.z == 0.0);
        let touch = if o[1] < 2.0 {
            (Vertex(start), Edge(side))
        } else {
            (Vertex(start), Vertex(of_plate(2.0, 2.0)))
        };
        let along = (Edge(edge), Face(floor));
        let (enters, inside) = ((Vertex(entry), Edge(edge)), (Vertex(far), Face(floor)));
        let read = |pairs: &[_]| crate::census::self_ties(&body, &decided(pairs), false, band());
        for touches in [true, false] {
            let all = [along, inside, enters, touch];
            let got = read(&all[..3 + usize::from(touches)]);
            assert!(
                got.unread.is_empty() && got.sides.is_empty() && got.ties.slits.len() == 1,
                "from {o:?}, one slit, nothing refuses: {got:?}"
            );
            let mut ends = got.ties.slits[0].ends;
            ends.sort();
            let mut want = [entry, far].map(TiePoint::Vertex);
            want.sort();
            assert_eq!(ends, want, "from {o:?}: the slit's ends");
            let verdict = verdict_tied(&body, got.ties);
            assert!(
                match verdict {
                    Embedding::Embedded => touches,
                    Embedding::Crosses(_) => !touches,
                    Embedding::Refused(_) => false,
                },
                "from {o:?}, the touch recorded {touches}: {verdict:?}"
            );
        }
        let got = read(&[along, inside, touch]);
        let kinds: Vec<_> = got.unread.iter().map(|u| u.2).collect();
        assert!(
            got.ties.slits.is_empty() && kinds == [crate::UnreadTie::EdgeFaceEndUnrecorded],
            "from {o:?}, no record where the edge enters: {got:?}"
        );
    }
}

/// **A slit ends inside an edge of its face's rim, where a record says
/// so.** The unit cube and a part whose edge crosses the cube's floor from
/// `(1/2, 0, 0)` to `(1/2, 1, 0)`, each end resting inside an edge of the
/// floor, with an edge–face record and a vertex–edge record at each end:
///
/// - the part below the floor: one slit, embedded, and crossing with a
///   block through the floor beside the slit;
/// - an end with no record, or recorded inside an edge that does not
///   bound the floor: refused `EdgeFaceEndUnrecorded`;
/// - the part reaching up into the cube: the slit is read, and its sides
///   cross along it.
#[test]
fn a_slit_ends_inside_an_edge_of_its_faces_rim() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let across = |b: [f64; 3], c: [f64; 3]| -> Part { ([0.5, 0.0, 0.0], [0.0, 1.0, 0.0], b, c) };
    let down = across([0.2, 0.0, -0.1], [0.0, 0.0, -0.3]);
    let up = across([0.0, 0.0, 0.3], [0.2, 0.0, 0.1]);
    let block: Part = (
        [0.2, 0.4, -0.1],
        [0.1, 0.0, 0.0],
        [0.0, 0.1, 0.0],
        [0.0, 0.0, 0.2],
    );
    /// Where the record of the part's far end puts it.
    #[derive(Clone, Copy)]
    enum Far {
        OnTheFloorsEdge,
        OnTheRoofsEdge,
        Unrecorded,
    }
    let read = |parts: &[Part], far: Far| {
        let (body, corners, _) = cube_and_parts(parts);
        let floor = cube_floor(&body, &corners);
        let point = |v| {
            let mut all = body.vertex_points();
            all.find(|&(w, _)| w == v)
                .map(|(_, p)| p)
                .expect("a live vertex")
        };
        let between = |p: [f64; 3], q: [f64; 3]| {
            let is = |v, p: [f64; 3]| point(v).equals_exactly(Point3::from_array(p));
            body.edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (s, t) = crate::query::edge_ends(&body, e);
                    (is(s, p) && is(t, q)) || (is(s, q) && is(t, p))
                })
                .expect("an edge between the two points")
        };
        let slit = between([0.5, 0.0, 0.0], [0.5, 1.0, 0.0]);
        let (s, t) = crate::query::edge_ends(&body, slit);
        let end = if s == corners[0] { t } else { s };
        let mut pairs = vec![
            (Edge(slit), Face(floor)),
            (
                Vertex(corners[0]),
                Edge(between([0.0, 0.0, 0.0], [1.0, 0.0, 0.0])),
            ),
        ];
        let z = match far {
            Far::OnTheFloorsEdge => Some(0.0),
            Far::OnTheRoofsEdge => Some(1.0),
            Far::Unrecorded => None,
        };
        pairs.extend(z.map(|z| (Vertex(end), Edge(between([0.0, 1.0, z], [1.0, 1.0, z])))));
        let ties = crate::census::self_ties(&body, &decided(&pairs), false, band());
        (body, ties)
    };
    for blocked in [false, true] {
        let parts = [down, block];
        let (body, got) = read(&parts[..1 + usize::from(blocked)], Far::OnTheFloorsEdge);
        assert!(
            got.unread.is_empty() && got.sides.is_empty() && got.ties.slits.len() == 1,
            "one slit, nothing refuses: {got:?}"
        );
        let verdict = verdict_tied(&body, got.ties);
        assert!(
            match verdict {
                Embedding::Embedded => !blocked,
                Embedding::Crosses(_) => blocked,
                Embedding::Refused(_) => false,
            },
            "a block through the floor {blocked}: {verdict:?}"
        );
    }
    for (what, far) in [
        ("no record", Far::Unrecorded),
        ("an edge of the roof", Far::OnTheRoofsEdge),
    ] {
        let (_, got) = read(&[down], far);
        assert!(
            got.ties.slits.is_empty()
                && got
                    .unread
                    .iter()
                    .any(|u| u.2 == crate::UnreadTie::EdgeFaceEndUnrecorded),
            "the far end by {what}: {got:?}"
        );
    }
    let (_, got) = read(&[up], Far::OnTheFloorsEdge);
    assert!(
        got.unread.is_empty()
            && got.ties.slits.len() == 1
            && got
                .sides
                .iter()
                .any(|f| matches!(f, crate::ValidationError::FaceThroughEdgeWedge { .. })),
        "reaching up into the cube, the slit's sides cross: {got:?}"
    );
}

/// **A slit ends where its edge crosses an edge of its face's rim, at the
/// two edges' recorded meeting.** The unit cube and a part below its floor
/// whose edge lies in the floor's plane, with an edge–face record, asked over
/// its records' ties:
///
/// - from inside the floor across the edge `y = 1`, and from outside it
///   across `y = 0` and `y = 1`, each crossing recorded: one slit ending at
///   each crossing, its sides clear, embedded; crossing with a block through
///   the floor beside it, or through the part past the crossing;
/// - with a crossing unrecorded, or a record of the edge and an edge of the
///   roof in its place: `EdgeFaceAcrossRim`;
/// - the first with a second part's edge crossing its edge inside the
///   floor, recorded first: `EdgeMeetingOnTiedEdge`, a meeting on a slit's
///   edge that is not where the slit ends, and the slit still names the
///   crossing it ends at among the meetings kept;
/// - the first reaching up into the cube: the slit is read, and its sides
///   cross.
#[test]
fn a_slit_ends_where_its_edge_crosses_its_faces_rim() {
    use crate::UnreadTie as U;
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let below = ([0.2, 0.0, -0.1], [0.0, 0.0, -0.3]);
    let above = ([0.0, 0.0, 0.3], [0.2, 0.0, 0.1]);
    let part = |from: f64, (b, c): ([f64; 3], [f64; 3])| -> Part {
        let to = 1.4;
        let x = |y: f64| 0.2f64.mul_add(y, 0.22);
        (
            [x(from), from, 0.0],
            [x(to) - x(from), to - from, 0.0],
            b,
            c,
        )
    };
    let beside: Part = (
        [0.1, 0.5, -0.1],
        [0.1, 0.0, 0.0],
        [0.0, 0.1, 0.0],
        [0.0, 0.0, 0.2],
    );
    let past: Part = (
        [0.4, 1.15, -0.05],
        [0.1, 0.0, 0.0],
        [0.0, 0.1, 0.0],
        [0.0, 0.0, 0.1],
    );
    // Its edge from `(0.2, 0.7, 0)` to `(0.7, 0.7, 0)`, below the floor.
    let across: Part = (
        [0.2, 0.7, 0.0],
        [0.5, 0.0, 0.0],
        [0.0, 0.0, -0.3],
        [0.0, 0.1, -0.1],
    );
    /// Which of the cube's edges the slit's edge is recorded meeting.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Met {
        Near,
        Far,
        Roof,
    }
    use Met::{Far, Near, Roof};
    let read = |parts: &[Part], met: &[Met]| {
        let (body, corners, _) = cube_and_parts(parts);
        let floor = cube_floor(&body, &corners);
        let point = |v| {
            let mut all = body.vertex_points();
            all.find(|&(w, _)| w == v)
                .map(|(_, p)| p)
                .expect("a live vertex")
        };
        let from = |k: usize| {
            body.edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (s, t) = crate::query::edge_ends(&body, e);
                    let far = if s == corners[k] { t } else { s };
                    (s == corners[k] || t == corners[k]) && point(far).z == 0.0
                })
                .expect("the part's edge in the floor's plane")
        };
        let of_cube = |y: f64, z: f64| {
            let on = |v| point(v).y == y && point(v).z == z && point(v).x.fract() == 0.0;
            body.edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (s, t) = crate::query::edge_ends(&body, e);
                    on(s) && on(t)
                })
                .expect("the cube's edge")
        };
        let slit = from(0);
        let mut pairs = vec![(Edge(slit), Face(floor))];
        if point(corners[0]).y > 0.0 {
            pairs.push((Vertex(corners[0]), Face(floor)));
        }
        pairs.extend(met.iter().map(|m| {
            let other = match m {
                Near => of_cube(0.0, 0.0),
                Far => of_cube(1.0, 0.0),
                Roof => of_cube(1.0, 1.0),
            };
            (Edge(slit), Edge(other))
        }));
        if parts.contains(&across) {
            pairs.insert(0, (Edge(slit), Edge(from(1))));
        }
        let ties = crate::census::self_ties(&body, &decided(&pairs), false, band());
        (body, ties)
    };
    let (inside, outside) = (part(0.4, below), part(-0.4, below));
    for (parts, met, crosses) in [
        (vec![inside], vec![Far], false),
        (vec![outside], vec![Near, Far], false),
        (vec![inside, beside], vec![Far], true),
        (vec![inside, past], vec![Far], true),
    ] {
        let (body, got) = read(&parts, &met);
        let ends = |s: &crate::rest_facts::SlitTie| {
            let meets = |end: &&TiePoint| matches!(end, TiePoint::Meeting(_));
            s.ends.iter().filter(meets).count()
        };
        assert!(
            got.unread.is_empty()
                && got.sides.is_empty()
                && got.ties.slits.iter().map(ends).collect::<Vec<_>>() == [met.len()],
            "{met:?}: one slit, ending at each crossing: {got:?}"
        );
        let verdict = verdict_tied(&body, got.ties);
        assert!(
            match verdict {
                Embedding::Embedded => !crosses,
                Embedding::Crosses(_) => crosses,
                Embedding::Refused(_) => false,
            },
            "{met:?}, a block through {crosses}: {verdict:?}"
        );
    }
    for (parts, met, kind) in [
        (vec![inside], vec![], U::EdgeFaceAcrossRim),
        (vec![inside], vec![Roof], U::EdgeFaceAcrossRim),
        (vec![outside], vec![Near], U::EdgeFaceAcrossRim),
        (vec![inside, across], vec![Far], U::EdgeMeetingOnTiedEdge),
    ] {
        let (_, got) = read(&parts, &met);
        if kind == U::EdgeMeetingOnTiedEdge {
            assert!(
                got.ties.meetings.len() == 1
                    && matches!(got.ties.slits[..], [ref s] if s.ends.contains(&TiePoint::Meeting(0))),
                "the slit names the one meeting kept: {got:?}"
            );
        }
        assert!(
            got.unread.iter().any(|u| u.2 == kind),
            "{} parts, {met:?}: refused {kind:?}: {got:?}",
            parts.len()
        );
    }
    let (_, got) = read(&[part(0.4, above)], &[Far]);
    assert!(
        got.unread.is_empty()
            && got.ties.slits.len() == 1
            && got
                .sides
                .iter()
                .any(|f| matches!(f, crate::ValidationError::FaceThroughEdgeWedge { .. })),
        "reaching up into the cube, the slit's sides cross: {got:?}"
    );
}

/// **An edge over a gap between two faces of one plane is a slit of each**,
/// from inside the cube's floor, across its edge `y = 1`, to inside the floor
/// of a second block, everything recorded. Each crossing ends one slit and
/// lies off the other:
///
/// - the second block from `y = 1.2` on, a gap between: two slits, no record
///   refuses, embedded; crossing with a block through the part in the gap;
/// - the second block from `y = 0.8` on, over the cube: each crossing ends
///   one slit inside the other. Both refuse `EdgeMeetingOnTiedEdge`, and no
///   slit is read.
#[test]
fn an_edge_over_a_gap_between_two_coplanar_faces_is_a_slit_of_each() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let part: Part = (
        [0.3, 0.4, 0.0],
        [0.22, 1.1, 0.0],
        [0.2, 0.0, -0.1],
        [0.0, 0.0, -0.3],
    );
    let second = |from: f64| -> Part {
        (
            [0.0, from, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.8 - from, 0.0],
            [0.0, 0.0, 0.5],
        )
    };
    let through: Part = (
        [0.4, 1.05, -0.05],
        [0.1, 0.0, 0.0],
        [0.0, 0.1, 0.0],
        [0.0, 0.0, 0.1],
    );
    for (from, blocked) in [(1.2, false), (1.2, true), (0.8, false)] {
        let mut parts = vec![part, second(from)];
        parts.extend(blocked.then_some(through));
        let (body, corners, _) = cube_and_parts(&parts);
        let at: std::collections::BTreeMap<_, _> = body.vertex_points().collect();
        let end = Point3::new(part.0[0] + part.1[0], part.0[1] + part.1[1], 0.0);
        let far = *(at.iter().find(|(_, p)| p.equals_exactly(end)))
            .expect("the edge's far end")
            .0;
        let edge = edge_between(&body, corners[0], far);
        let floors = [cube_floor(&body, &corners), {
            let on = |f: &crate::FaceKey| {
                let mut rim = body.face(*f).into_iter().flat_map(|f| f.boundary());
                rim.all(|m| at[&m.vertex()].z == 0.0 && at[&m.vertex()].y >= from)
            };
            let mut faces = body.faces().map(|(f, _)| f);
            faces.find(on).expect("the second block's floor")
        }];
        let across = |y: f64| {
            let on = |v| at[&v].z == 0.0 && at[&v].y == y && [0.0, 1.0].contains(&at[&v].x);
            let mut edges = body.edges().map(|(e, _)| e);
            edges
                .find(|&e| {
                    let (s, t) = crate::query::edge_ends(&body, e);
                    on(s) && on(t)
                })
                .expect("the floor's edge")
        };
        let records = decided(&[
            (Edge(edge), Face(floors[0])),
            (Edge(edge), Face(floors[1])),
            (Vertex(corners[0]), Face(floors[0])),
            (Vertex(far), Face(floors[1])),
            (Edge(edge), Edge(across(1.0))),
            (Edge(edge), Edge(across(from))),
        ]);
        let got = crate::census::self_ties(&body, &records, false, band());
        if from < 1.0 {
            let kinds: Vec<_> = got.unread.iter().map(|u| u.2).collect();
            assert!(
                got.ties.slits.is_empty() && kinds == [crate::UnreadTie::EdgeMeetingOnTiedEdge; 2],
                "from {from}, each crossing inside the other slit: {got:?}"
            );
            continue;
        }
        assert!(
            got.unread.is_empty() && got.sides.is_empty() && got.ties.slits.len() == 2,
            "from {from}, two slits: {got:?}"
        );
        let verdict = verdict_tied(&body, got.ties);
        assert!(
            match verdict {
                Embedding::Embedded => !blocked,
                Embedding::Crosses(_) => blocked,
                Embedding::Refused(_) => false,
            },
            "from {from}, blocked {blocked}: {verdict:?}"
        );
    }
}

/// **The sides are read where a slit ends at a crossing.** The L-shaped
/// prism's face `y = 1` and a part standing off it, whose edge runs along the
/// face and on across its reflex rim, the edge along `z` at `(1, 1)`, into the
/// prism's material. The slit's own sides are clear, and those at the
/// crossing cross.
#[test]
fn a_slit_leaving_its_face_across_a_reflex_rim_crosses_there() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let mut body = crate::test_support::prism_z::<f64>(&L, 0.0, 1.0, tol()).body;
    let part: Part = (
        [1.6, 1.0, 0.5],
        [-1.1, 0.0, 0.0],
        [0.0, 0.2, 0.1],
        [0.0, 0.3, -0.1],
    );
    let start = graft_into_the_solid(&mut body, &part_body(part), part.0);
    let at: std::collections::BTreeMap<_, _> = body.vertex_points().collect();
    let vertex = |x, y, z| {
        let mut all = at.iter();
        *all.find(|(_, p)| p.equals_exactly(Point3::new(x, y, z)))
            .expect("a vertex there")
            .0
    };
    let edge = edge_between(&body, start, vertex(part.0[0] + part.1[0], 1.0, 0.5));
    let rim = edge_between(&body, vertex(1.0, 1.0, 0.0), vertex(1.0, 1.0, 1.0));
    let on = |f: &crate::FaceKey| {
        let mut rim = body.face(*f).into_iter().flat_map(|f| f.boundary());
        rim.all(|m| at[&m.vertex()].y == 1.0)
    };
    let face = body.faces().map(|(f, _)| f).find(on).expect("the face");
    let records = decided(&[
        (Edge(edge), Face(face)),
        (Vertex(start), Face(face)),
        (Edge(edge), Edge(rim)),
    ]);
    let got = crate::census::self_ties(&body, &records, false, band());
    assert!(
        got.unread.is_empty()
            && got.ties.slits.len() == 1
            && matches!(
                got.sides[..],
                [crate::ValidationError::BoundaryCrossesItself { .. }]
            ),
        "one slit, crossing where it ends: {got:?}"
    );
}

/// **A slit that enters its face at a recorded crossing and leaves it at one
/// no record names is refused.** The L-shaped prism and a part whose edge
/// runs from inside one arm's rim edge, over the notch, across `x = 1` into
/// the other arm and out across `y = 2`: the start resting on the rim and
/// the crossing of `x = 1` are recorded, two names, and the crossing of
/// `y = 2` is not. `EdgeFaceAcrossRim`; with it recorded, one slit.
#[test]
fn a_slit_leaving_its_face_at_an_unnamed_crossing_is_refused() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let (body, [start, _], edge, floor) = prism_and_part(&L, [1.25, 1.0, 0.0], [-1.5, 1.5, 0.0]);
    let point = |v| {
        let mut all = body.vertex_points();
        all.find(|&(w, _)| w == v)
            .map(|(_, p)| p)
            .expect("a live vertex")
    };
    let rim = |on: &dyn Fn(Point3<f64>) -> bool| {
        body.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (s, t) = crate::query::edge_ends(&body, e);
                point(s).z == 0.0 && point(t).z == 0.0 && on(point(s)) && on(point(t))
            })
            .expect("the floor's edge")
    };
    let (rest, enter, leave) = (
        rim(&|p| p.y == 1.0),
        rim(&|p| p.x == 1.0),
        rim(&|p| p.y == 2.0),
    );
    let named = [
        (Edge(edge), Face(floor)),
        (Vertex(start), Edge(rest)),
        (Edge(edge), Edge(enter)),
    ];
    let read = |pairs: &[_]| crate::census::self_ties(&body, &decided(pairs), false, band());
    let got = read(&named);
    let kinds: Vec<_> = got.unread.iter().map(|u| u.2).collect();
    assert!(
        got.ties.slits.is_empty() && kinds.contains(&crate::UnreadTie::EdgeFaceAcrossRim),
        "leaving across y = 2, unrecorded: {got:?}"
    );
    let got = read(&[&named[..], &[(Edge(edge), Edge(leave))]].concat());
    assert!(
        got.unread.is_empty() && got.ties.slits.len() == 1,
        "every crossing recorded: {got:?}"
    );
}

/// **A slit reads alike whichever of its pair's faces is keyed first.**
/// The question asks a pair as (lesser key, greater key), and reads a
/// shared edge's class from the first face's facts
/// (`injective::class_of`). The slit of [`a_slit_reads_as_its_records_say`]
/// inside the floor, with the cube grafted after the part so that the
/// floor is keyed after the part's faces: embedded, as with the cube keyed
/// first.
#[test]
fn a_slit_reads_alike_on_a_face_keyed_after_its_edges_faces() {
    use crate::rest_facts::SlitTie;
    let (o, a, b, c) = (
        [0.3, 0.5, 0.0],
        [0.4, 0.0, 0.0],
        [0.0, -0.2, -0.1],
        [0.0, 0.0, -0.3],
    );
    let mut body = part_body((o, a, b, c));
    let part: Vec<VertexKey> = body.vertices.keys().collect();
    let cube =
        crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    graft_into_the_solid(&mut body, &cube, [0.0; 3]);
    let at = |p: [f64; 3]| {
        body.vertex_points()
            .find(|(v, q)| q.equals_exactly(Point3::from_array(p)) && part.contains(v))
            .map(|(v, _)| v)
            .expect("the part's vertex there")
    };
    let (start, far) = (at(o), at([0.7, 0.5, 0.0]));
    let edge = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&body, e);
            (s, t) == (start, far) || (s, t) == (far, start)
        })
        .expect("the part's edge in the floor");
    let floor = cube_floor(&body, &part);
    let edge_faces: Vec<_> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| crate::census::bounds_face(&body, edge, f))
        .collect();
    assert!(
        edge_faces.iter().all(|&f| f < floor),
        "the floor keyed after the edge's faces: {floor:?}, {edge_faces:?}"
    );
    let ties = RecordTies {
        on_faces: vec![(start, floor), (far, floor)],
        slits: vec![SlitTie {
            edge,
            face: floor,
            ends: [start, far].map(TiePoint::Vertex),
        }],
        ..RecordTies::default()
    };
    let got = verdict_tied(&body, ties);
    assert!(matches!(got, Embedding::Embedded), "{got:?}");
}

/// **A cusp is read only on an edge both faces hold** (`injective::cusp`).
///
/// - **A checkerboard across a span**: wedges over 0°–90°, `z ∈ (1/2,
///   3/2)`, and 180°–270°, `z ∈ (7/10, 13/10)`, joined by a block below,
///   their vertical edges tied along the shorter one's span. Their faces on
///   `y = 0` and on `x = 0` are coplanar across the line, with opposed
///   normals, and leave it on opposite sides: no wedge, and the question
///   does not refuse them as one (`SecondOrder`). The longer wedge's edge
///   is cut where the shorter one's ends, so one face holds two collinear
///   pieces of the line and the other face one. The departure arm parts
///   that straight cut (`injective::one_stored_line`, a straight corner
///   read as one side, and `parted_at_its_vertex`, its vertex read where
///   the two pieces part). The body builds, and a fresh finish of it
///   with its records, which carries no fact, is Ok. Without the records
///   it refuses the overlap unrecorded, before the question. Red with
///   both readings removed, where the cut refuses `Departure` at a piece
///   of the cut edge.
/// - **A fold across a span**, and **across a slit**: the unit cube and a
///   part whose face lies back to back on the cube's face `y = 0` (its
///   edge tied along part of the cube's edge `y = z = 0`) or on its floor
///   `z = 0` (its edge a slit of the floor). The two faces lie on each
///   other, a wedge of 0 across the tie. The question never reads the
///   solid embedded, nor refuses it as a cusp: the crossing finder answers
///   for the two faces' common area before any arm is asked, so these
///   guard the whole question, not the cusp alone.
#[test]
fn a_cusp_is_read_only_on_an_edge_both_faces_hold() {
    use crate::rest_facts::SpanTie;
    let a = wedge((0.0, 0.0), (0.0, 90.0), (0.5, 1.5));
    let b = wedge((0.0, 0.0), (180.0, 270.0), (0.7, 1.3));
    let block = crate::test_support::prism_z::<f64>(
        &[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)],
        0.5,
        1.0,
        tol(),
    );
    let block = crate::finish(crate::Built::of(block.body), tol()).expect("the block finishes");
    let two = united(&a, &b);
    let second_order = |r: &crate::clearance::EngineRefusal| {
        matches!(
            r,
            crate::clearance::EngineRefusal::Uncertified {
                arm: crate::clearance::CertificateArm::SecondOrder,
                ..
            }
        )
    };
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let got = crate::union(&two, &block, tol());
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let Ok(BooleanResult::Body(board)) = got else {
        panic!("the checkerboard builds, its cut read: {got:?}");
    };
    let records = board.body.records().clone();
    let raw = board.body.into_body();
    // Asked again from nothing carried: every pair is read.
    assert!(
        crate::finish(crate::Built::of(raw.clone()).recording(records), tol()).is_ok(),
        "the checkerboard, finished afresh with its records, is embedded"
    );
    let unrecorded = crate::finish(crate::Built::of(raw), tol());
    assert!(
        matches!(
            &unrecorded,
            Err(findings) if findings.as_slice().iter().any(|f| matches!(
                f,
                crate::ValidationError::UnrecordedContact { .. }
            ))
        ),
        "the checkerboard without its records refuses the overlap unrecorded: {unrecorded:?}"
    );
    // The fold: the part `[3/10, 7/10] × [−3/10, 0] × [0, 3/10]`.
    let part: Part = (
        [0.3, 0.0, 0.0],
        [0.4, 0.0, 0.0],
        [0.0, -0.3, 0.0],
        [0.0, 0.0, 0.3],
    );
    let (body, corners, cube) = cube_and_parts(&[part]);
    let c = corners[0];
    let far = body
        .vertex_points()
        .find(|(v, p)| p.equals_exactly(Point3::new(0.7, 0.0, 0.0)) && *v != c)
        .map(|(v, _)| v)
        .expect("the part's far end on the cube's edge");
    let edge = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&body, e);
            (s, t) == (c, far) || (s, t) == (far, c)
        })
        .expect("the part's edge on the cube's");
    let got = verdict_tied(
        &body,
        RecordTies {
            on_edges: vec![(c, cube), (far, cube)],
            spans: vec![SpanTie {
                edges: [cube, edge],
                ends: [c, far],
            }],
            ..RecordTies::default()
        },
    );
    assert!(
        !matches!(got, Embedding::Embedded)
            && !matches!(&got, Embedding::Refused(r) if second_order(r)),
        "the fold reads embedded, or as a cusp: {got:?}"
    );
    // The fold across a slit: the part `[3/10, 7/10] × [1/2, 7/10] × [−3/10,
    // 0]`, its face `z = 0` on the floor, its edge at `y = 1/2` a slit.
    let part: Part = (
        [0.3, 0.5, 0.0],
        [0.4, 0.0, 0.0],
        [0.0, 0.2, 0.0],
        [0.0, 0.0, -0.3],
    );
    let (body, corners, _) = cube_and_parts(&[part]);
    let c = corners[0];
    let far = body
        .vertex_points()
        .find(|(v, p)| p.equals_exactly(Point3::new(0.7, 0.5, 0.0)) && *v != c)
        .map(|(v, _)| v)
        .expect("the part's far end in the floor");
    let edge = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&body, e);
            (s, t) == (c, far) || (s, t) == (far, c)
        })
        .expect("the part's edge in the floor");
    let floor = cube_floor(&body, &corners);
    let got = verdict_tied(
        &body,
        RecordTies {
            on_faces: vec![(c, floor), (far, floor)],
            slits: vec![crate::rest_facts::SlitTie {
                edge,
                face: floor,
                ends: [c, far].map(TiePoint::Vertex),
            }],
            ..RecordTies::default()
        },
    );
    assert!(
        !matches!(got, Embedding::Embedded)
            && !matches!(&got, Embedding::Refused(r) if second_order(r)),
        "the fold across a slit reads embedded, or as a cusp: {got:?}"
    );
}

/// **The unit cube and a part whose edge crosses the cube's edge
/// `y = z = 0` at `(1/2, 0, 0)`**, one solid ([`cube_and_parts`]): the
/// part's edge runs along `(1/2, t, −t)` from `t = −0.3 + lift` to
/// `t = 0.3 + lift`, its material on the side `y + z < lift` of it, so
/// at `lift = 0` the two solids' closures meet at the crossing alone,
/// with a block's `extra` parts beside. Returns the body, the cube's edge
/// and the part's.
fn crossing_parts(lift: f64, extra: &[Part]) -> (Body<f64>, [crate::EdgeKey; 2]) {
    let o = [0.5, -0.3 + lift, 0.3];
    let mut parts = vec![(o, [0.0, 0.6, -0.6], [0.2, -0.2, -0.2], [-0.2, -0.2, -0.2])];
    parts.extend_from_slice(extra);
    let (body, corners, cube_edge) = cube_and_parts(&parts);
    let end = Point3::new(o[0], o[1] + 0.6, o[2] - 0.6);
    let part_edge = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&body, e);
            let at = |v| {
                body.vertex_points()
                    .find(|&(w, _)| w == v)
                    .map(|(_, p)| p)
                    .expect("a live vertex")
            };
            (s == corners[0] && at(t).equals_exactly(end))
                || (t == corners[0] && at(s).equals_exactly(end))
        })
        .expect("the part's edge along (1/2, t, −t)");
    (body, [cube_edge, part_edge])
}

/// The meeting of `edges` at `at`, each edge's parameter its carrier's
/// at `at` (`params` where given), kept as tier 3′ keeps a confirmed
/// record's whose door decision it cites.
fn met(
    body: &Body<f64>,
    edges: [crate::EdgeKey; 2],
    at: Point3<f64>,
    params: Option<[f64; 2]>,
) -> RecordTies<f64> {
    let param = |e| {
        body.edge(e)
            .and_then(|e| e.certified())
            .and_then(|c| c.carrier().as_line())
            .map(|l| l.param(at))
            .expect("a certified line edge")
    };
    RecordTies {
        meetings: vec![crate::rest_facts::MeetingTie {
            edges,
            at,
            params: params.unwrap_or_else(|| edges.map(param)),
            part: crate::rest_facts::MeetingPart::Crossing,
        }],
        ..RecordTies::default()
    }
}

/// **Two line edges a decided record ties at a point inside both are one
/// shared vertex there, and only there.** The unit cube and a part whose
/// edge crosses the cube's edge `y = z = 0` at `(1/2, 0, 0)`, the two
/// solids' closures meeting there alone, one solid
/// ([`crossing_parts`]), the meeting kept as tier 3′ keeps a decided
/// edge–edge record's, asked of the question directly:
///
/// - tied: `Embedded`, each edge's rim cut at the point on its two faces
///   under one name;
/// - untied: a meeting no tie states (`Crosses`);
/// - tied, and a block through the cube's face `y = 0` away from the
///   crossing: `Crosses`, the tie excusing its own point and nothing
///   else;
/// - tied, the part turned into the cube's material at the point: not
///   `Embedded`;
/// - tied at the right point but with the parameter tier 3′ read past
///   the cube edge's end: the cut does not read and the question refuses
///   naming it. The question cuts at the parameter the reading gave,
///   never at a foot of its own.
#[test]
fn two_edges_tied_at_a_decided_crossing_are_one_vertex_there_and_only_there() {
    let at = Point3::new(0.5, 0.0, 0.0);
    let (body, edges) = crossing_parts(0.0, &[]);
    let tied = verdict_tied(&body, met(&body, edges, at, None));
    assert!(matches!(tied, Embedding::Embedded), "tied: {tied:?}");
    let untied = verdict_tied(&body, RecordTies::default());
    assert!(
        matches!(untied, Embedding::Crosses(_)),
        "untied: {untied:?}"
    );
    let block = (
        [0.8, -0.1, 0.3],
        [0.1, 0.0, 0.0],
        [0.0, 0.3, 0.0],
        [0.0, 0.0, 0.2],
    );
    let (beside, edges_beside) = crossing_parts(0.0, &[block]);
    let elsewhere = verdict_tied(&beside, met(&beside, edges_beside, at, None));
    assert!(
        matches!(elsewhere, Embedding::Crosses(_)),
        "tied, and a block through the face y = 0: {elsewhere:?}"
    );
    let into = {
        let o = [0.5, -0.3, 0.3];
        let (b, corners, cube_edge) =
            cube_and_parts(&[(o, [0.0, 0.6, -0.6], [0.2, 0.2, 0.2], [-0.2, 0.2, 0.2])]);
        let end = Point3::new(0.5, 0.3, -0.3);
        let part_edge = b
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (s, t) = crate::query::edge_ends(&b, e);
                let p = |v| b.vertex_points().find(|&(w, _)| w == v).map(|(_, p)| p);
                (s == corners[0] && p(t).is_some_and(|q| q.equals_exactly(end)))
                    || (t == corners[0] && p(s).is_some_and(|q| q.equals_exactly(end)))
            })
            .expect("the turned part's edge");
        verdict_tied(&b, met(&b, [cube_edge, part_edge], at, None))
    };
    assert!(
        !matches!(into, Embedding::Embedded),
        "tied, the part turned into the cube: {into:?}"
    );
    let past = {
        let [_, part] = met(&body, edges, at, None).meetings[0].params;
        let line = body
            .edge(edges[0])
            .and_then(|e| e.certified())
            .and_then(|c| c.carrier().as_line())
            .expect("the cube's edge is a line");
        let beyond = line.param(Point3::new(1.5, 0.0, 0.0));
        verdict_tied(&body, met(&body, edges, at, Some([beyond, part])))
    };
    assert!(
        matches!(
            past,
            Embedding::Refused(crate::clearance::EngineRefusal::Unsupported {
                carrier: "a face whose rim a tie cuts where the cut does not read",
                ..
            })
        ),
        "a parameter past the edge's end: {past:?}"
    );
}

/// **Tier 3′ reads a decided crossing's point, and refuses one it does
/// not read** (`census::self_ties`): the crossing of [`crossing_parts`]
/// with a decided edge–edge record is a meeting tie at `(1/2, 0, 0)`,
/// each edge's parameter there, nothing refused and its sides read one
/// material; the part moved off the cube's edge, the record and its
/// decision kept, the census finds no meeting and the record refuses
/// `EdgeMeetingUnread`: the decision is stale. A record carried in from an
/// input (`Backing::Carried`) is read alike: the same tie, and refused
/// alike where it is stale.
#[test]
fn a_decided_crossing_is_read_at_its_point_and_a_stale_one_refuses() {
    let read_with = |lift: f64, carried: bool| {
        let (body, [a, b]) = crossing_parts(lift, &[]);
        let records: crate::ContactRecords = if carried {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            std::iter::once(crate::Cited::new(
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                crate::Contact::of(crate::Cell::Edge(a), crate::Cell::Edge(b))
                    .expect("two cells apart"),
                crate::Cites::one(crate::Backing::Carried {
                    input: 0,
                    record: 0,
                }),
            ))
            .collect()
        } else {
            decided(&[(crate::Cell::Edge(a), crate::Cell::Edge(b))])
        };
        (
            crate::census::self_ties(&body, &records, false, band()),
            [a, b],
        )
    };
    let read = |lift: f64| read_with(lift, false);
    let (crossing, edges) = read(0.0);
    assert!(
        crossing.unread.is_empty() && crossing.sides.is_empty(),
        "a decided crossing reads, its sides one material: {crossing:?}"
    );
    let [m] = crossing.ties.meetings.as_slice() else {
        panic!("one meeting tie: {crossing:?}");
    };
    let mut want = edges;
    want.sort();
    assert_eq!(m.edges, want, "the record's edges, in key order");
    assert!(
        (m.at - Point3::new(0.5, 0.0, 0.0)).norm() < 1e-12,
        "at the crossing: {m:?}"
    );
    for carried in [false, true] {
        let (stale, _) = read_with(-0.1, carried);
        assert_eq!(
            stale.unread.first().map(|&(_, _, kind)| kind),
            Some(crate::UnreadTie::EdgeMeetingUnread),
            "a record the edges no longer meet at (carried: {carried}): {stale:?}"
        );
    }
    let (carried, _) = read_with(0.0, true);
    assert!(
        carried.unread.is_empty() && carried.sides.is_empty() && carried.ties.meetings.len() == 1,
        "a carried crossing is the same tie: {carried:?}"
    );
}

/// **The gate reads a decided crossing as the door reads it**
/// (`census::edges_meet`, the one reading): the crossing of
/// [`crossing_parts`], asked of the confirm's door the boolean's carry
/// decides a minted meeting through (`RecordConfirm::edges_meet`) and of
/// the gate (`census::self_ties`, a decided record), in either order of
/// the record's edges: one pair, in key order, at one point with the
/// same two parameters, bit for bit.
#[test]
fn the_gate_reads_a_decided_crossing_as_the_door_reads_it() {
    use crate::props::AtRestPolicy;
    let (body, [a, b]) = crossing_parts(0.0, &[]);
    let confirm =
        crate::census::RecordConfirm::of(&body, band(), <f64 as AtRestPolicy>::region_lane());
    let door = confirm
        .edges_meet(b, a)
        .unwrap_or_else(|_| panic!("the door reads the pair"));
    let crate::census::EdgesMeeting::Point(met) = door.meeting else {
        panic!("the door reads one point");
    };
    for (x, y) in [(a, b), (b, a)] {
        let records = decided(&[(crate::Cell::Edge(x), crate::Cell::Edge(y))]);
        let read = crate::census::self_ties(&body, &records, false, band());
        let [m] = read.ties.meetings.as_slice() else {
            panic!("one meeting tie: {read:?}");
        };
        assert_eq!(m.edges, door.edges, "the reading's key order");
        assert!(
            m.at.equals_exactly(met.point)
                && m.params.map(f64::to_bits) == met.params.map(f64::to_bits),
            "the door's point and parameters: {m:?} against {:?}",
            (met.point, met.params)
        );
    }
}

/// **A decided crossing's sides are both edges' wedges, and an edge read
/// as pieces is not cut** (`census::self_ties`):
///
/// - the part of [`crossing_parts`] turned into the cube, its wedge on
///   the side `y + z > 0` of its edge: the meeting reads, and the sides
///   at it, the cube's wedge with the part's, are two materials, a
///   finding. Either wedge alone is one material;
/// - the crossing beside a second part whose edge runs along the cube's
///   edge, the two tied end to end by vertex–vertex records at both ends
///   and an edge–edge record: the cube's edge is read as one with the
///   other, so the crossing on it refuses `EdgeMeetingOnTiedEdge`.
#[test]
fn a_decided_crossings_sides_are_both_wedges_and_a_tied_edge_is_not_cut() {
    let at = |body: &Body<f64>, p: [f64; 3], not: &[VertexKey]| {
        body.vertex_points()
            .find(|&(v, q)| q.equals_exactly(Point3::from_array(p)) && !not.contains(&v))
            .map(|(v, _)| v)
            .expect("a vertex there")
    };
    let edge_of = |body: &Body<f64>, a: VertexKey, b: VertexKey| {
        body.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (s, t) = crate::query::edge_ends(body, e);
                (s, t) == (a, b) || (s, t) == (b, a)
            })
            .expect("an edge between the two")
    };
    let o = [0.5, -0.3, 0.3];
    let (turned, corners, cube) =
        cube_and_parts(&[(o, [0.0, 0.6, -0.6], [0.2, 0.2, 0.2], [-0.2, 0.2, 0.2])]);
    let end = at(&turned, [0.5, 0.3, -0.3], &[]);
    let part = edge_of(&turned, corners[0], end);
    let read = crate::census::self_ties(
        &turned,
        &decided(&[(crate::Cell::Edge(cube), crate::Cell::Edge(part))]),
        false,
        band(),
    );
    assert!(
        read.unread.is_empty() && read.ties.meetings.len() == 1 && !read.sides.is_empty(),
        "the turned part's crossing reads, and its sides do not pass: {read:?}"
    );
    let (body, [cube, crossing]) = crossing_parts(
        0.0,
        &[(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, -0.3, -0.1],
            [0.0, -0.1, -0.3],
        )],
    );
    let (c0, c1) = crate::query::edge_ends(&body, cube);
    let p0 = body
        .vertex_points()
        .find(|&(v, _)| v == c0)
        .map(|(_, p)| p.to_array())
        .expect("the cube edge's start");
    let p1 = body
        .vertex_points()
        .find(|&(v, _)| v == c1)
        .map(|(_, p)| p.to_array())
        .expect("the cube edge's end");
    let (l0, l1) = (at(&body, p0, &[c0]), at(&body, p1, &[c1]));
    let long = edge_of(&body, l0, l1);
    let records = decided(&[
        (crate::Cell::Vertex(c0), crate::Cell::Vertex(l0)),
        (crate::Cell::Vertex(c1), crate::Cell::Vertex(l1)),
        (crate::Cell::Edge(cube), crate::Cell::Edge(long)),
        (crate::Cell::Edge(cube), crate::Cell::Edge(crossing)),
    ]);
    let read = crate::census::self_ties(&body, &records, false, band());
    assert!(
        read.ties.edges.len() == 1
            && read.ties.meetings.is_empty()
            && read
                .unread
                .iter()
                .any(|&(_, _, kind)| kind == crate::UnreadTie::EdgeMeetingOnTiedEdge),
        "the cube's edge tied end to end is not cut at the crossing: {read:?}"
    );
}

/// **The unit drum (`z ∈ [0, 1]`) and `parts`, one solid**
/// ([`cube_and_parts`]'s graft, on [`crate::test_support_fixtures::seamless_drum`]).
/// Returns the body, each part's corner at its `o`, and the drum's top
/// rim circle, whose one vertex is at `(1, 0, 1)`. Asked of the question
/// directly, never finished.
fn drum_and_parts(parts: &[Part]) -> (Body<f64>, Vec<VertexKey>, crate::EdgeKey) {
    drum_and_shells(parts, false)
}

/// [`drum_and_parts`], each part's shell inside out where `cavities`: a
/// cavity of the drum's solid, which holds one outer shell then, and can be
/// finished.
fn drum_and_shells(parts: &[Part], cavities: bool) -> (Body<f64>, Vec<VertexKey>, crate::EdgeKey) {
    let mut body = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 1.0, tol());
    let point = |body: &Body<f64>, v: VertexKey| {
        body.vertex_points()
            .find(|&(w, _)| w == v)
            .map(|(_, p)| p)
            .expect("a live vertex")
    };
    let top = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| point(&body, crate::query::edge_ends(&body, e).0).z == 1.0)
        .expect("the drum's top circle");
    let corners = parts
        .iter()
        .map(|&part| {
            let mut shell = part_body(part);
            if cavities {
                shell = shell.revert().expect("the part turns inside out");
            }
            graft_into_the_solid(&mut body, &shell, part.0)
        })
        .collect();
    (body, corners, top)
}

/// The drum's wall, of a body [`drum_and_shells`] built.
fn drum_wall(body: &Body<f64>) -> crate::FaceKey {
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| {
            matches!(
                body.proven_face(f).surface(),
                Ok(geom::Surface::Cylinder { .. })
            )
        })
        .expect("the drum's wall")
}

/// **A part cornered on the drum's wall** at height `1/2`, at the angle
/// `0.7`, `off` outward of it, its three edges each `(out, around, up)`: out
/// along the wall's normal there, around it and up its ruling.
fn on_the_wall(off: f64, edges: [[f64; 3]; 3]) -> Part {
    let (s, c) = 0.7_f64.sin_cos();
    let turned = |[out, around, up]: [f64; 3]| [out * c - around * s, out * s + around * c, up];
    let [x, y, _] = turned([1.0 + off, 0.0, 0.0]);
    let [a, b, d] = edges.map(turned);
    ([x, y, 0.5], a, b, d)
}

/// The three edges of a corner standing off the wall it rests on.
const OFF_THE_WALL: [[f64; 3]; 3] = [[0.3, 0.2, 0.0], [0.3, -0.1, 0.2], [0.3, -0.1, -0.2]];
/// [`OFF_THE_WALL`]'s corner turned in, reaching into the drum from the
/// wall it rests on.
const INTO_THE_DRUM: [[f64; 3]; 3] = [[-0.3, 0.2, 0.0], [-0.3, -0.1, -0.2], [-0.3, -0.1, 0.2]];

/// The drum and `parts`, asked with the first part's corner tied inside
/// the wall, and with no tie.
fn on_the_wall_tied_and_not(parts: &[Part]) -> [Embedding; 2] {
    let (body, corners, _) = drum_and_parts(parts);
    let on_faces = vec![(corners[0], drum_wall(&body))];
    let tied = RecordTies {
        on_faces,
        ..RecordTies::default()
    };
    [tied, RecordTies::default()].map(|ties| verdict_tied(&body, ties))
}

/// **A vertex a record ties inside a cylinder face is one shared vertex
/// with the point it rests on, and only there.** The drum and a part
/// cornered on its wall, standing off it: tied, embedded; untied, a meeting
/// no tie states. With one of the corner's edges leaving into the drum the
/// part goes through the wall beside the tie, and crosses.
#[test]
fn a_vertex_resting_on_a_drums_wall_is_shared_and_only_there() {
    let [tied, untied] = on_the_wall_tied_and_not(&[on_the_wall(0.0, OFF_THE_WALL)]);
    assert!(matches!(tied, Embedding::Embedded), "tied: {tied:?}");
    assert!(
        matches!(untied, Embedding::Crosses(_)),
        "untied: {untied:?}"
    );
    let mut one_in = OFF_THE_WALL;
    one_in[0] = [-0.1, 0.2, 0.0];
    let [tied, _] = on_the_wall_tied_and_not(&[on_the_wall(0.0, one_in)]);
    assert!(
        matches!(tied, Embedding::Crosses(_)),
        "one edge into the drum, tied: {tied:?}"
    );
}

/// **A corner half of ε off a drum's wall, to either side, is tied to it as
/// one on it is**: the confirm confirms its record, the gate ties it, and
/// the question handed that tie reads it embedded.
#[test]
fn a_vertex_within_the_band_of_a_drums_wall_is_shared_with_it() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Face, Vertex};
    let half = 0.5 * tol().eps();
    for off in [half, -half] {
        let (body, corners, _) = drum_and_parts(&[on_the_wall(off, OFF_THE_WALL)]);
        let record = decided(&[(Vertex(corners[0]), Face(drum_wall(&body)))]);
        let read = crate::census::confirm_only(&body, &record, band(), None);
        assert!(
            read.refused.is_empty() && read.no_lane.is_empty(),
            "{off} off the wall, the confirm: {read:?}"
        );
        let read = crate::census::self_ties(&body, &record, false, band());
        assert!(
            read.unread.is_empty() && read.sides.is_empty() && read.ties.on_faces.len() == 1,
            "{off} off the wall, the gate: {read:?}"
        );
        let tied = verdict_tied(&body, read.ties);
        assert!(
            matches!(tied, Embedding::Embedded),
            "{off} off the wall, tied: {tied:?}"
        );
    }
}

/// **A corner tied to a drum's wall is shared only there**: a block
/// through the wall away from it ([`THROUGH_WALL`]) is found where it goes
/// through.
#[test]
fn a_block_through_a_drums_wall_crosses_there_beside_a_corner_tied_to_it() {
    let parts = [on_the_wall(0.0, OFF_THE_WALL), THROUGH_WALL];
    let [tied, _] = on_the_wall_tied_and_not(&parts);
    assert_crosses_the_wall_at_the_block(&tied);
}

/// **A corner on a wall from inside its material is refused by its sides,
/// and the question alone passes it.** A cavity of the
/// drum's solid whose corner rests on the wall, with a vertex–face record:
///
/// - inside the drum, the material between the two pinched to nothing at
///   the corner: finished, and with the record dropped, refused where the
///   two meet;
/// - outside it, so that the drum's material and the material about the
///   cavity overlap at the corner. The two surfaces meet at the corner
///   alone, so the question handed the tie reads it embedded, and the sides
///   read it crossing. The finish refuses it sooner, by the cavity's
///   winding. With tier 3's facts alone, as the shell's cavity gate asks,
///   the question reads the meeting no tie states.
#[test]
fn a_corner_on_a_wall_from_inside_its_material_is_refused_by_its_sides() {
    use crate::ValidationError as E;
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Face, Vertex};
    let cavity = |edges| {
        let (body, corners, _) = drum_and_shells(&[on_the_wall(0.0, edges)], true);
        let (v, wall) = (corners[0], drum_wall(&body));
        let tied = RecordTies {
            on_faces: vec![(v, wall)],
            ..RecordTies::default()
        };
        let asked = [tied, RecordTies::default()].map(|ties| verdict_tied(&body, ties));
        (body, decided(&[(Vertex(v), Face(wall))]), asked)
    };
    let findings = |finish: Result<AtRestBody<f64>, crate::NotFinished>| match finish {
        Ok(_) => Vec::new(),
        Err(e) => e.as_slice().to_vec(),
    };
    let (body, record, [tied, _]) = cavity(INTO_THE_DRUM);
    assert!(matches!(tied, Embedding::Embedded), "inside: {tied:?}");
    let got = findings(refinished(&body, record));
    assert!(got.is_empty(), "inside, tied: {got:?}");
    let got = findings(refinished(&body, decided(&[])));
    assert!(
        matches!(got[..], [E::BoundaryMeetsItself { .. }]),
        "inside, untied: {got:?}"
    );
    let (body, record, [tied, untied]) = cavity(OFF_THE_WALL);
    assert!(matches!(tied, Embedding::Embedded), "outside: {tied:?}");
    assert!(
        matches!(untied, Embedding::Crosses(_)),
        "outside, tier 3's facts alone: {untied:?}"
    );
    let read = crate::census::self_ties(&body, &record, false, band());
    assert!(
        read.unread.is_empty() && matches!(read.sides[..], [E::BoundaryCrossesItself { .. }]),
        "outside, the sides: {read:?}"
    );
    let got = findings(refinished(&body, record));
    assert!(
        matches!(got[..], [E::ShellWinding { .. }]),
        "outside, tied: {got:?}"
    );
}

/// **The finish reads the sides at a wall's tied corner before it asks the
/// question, and does not ask a solid they refuse.** The block
/// `[−2, 2]² × [−1, 2]` with two cavities, the drum and a part cornered on
/// its wall from outside, with a vertex–face record at the corner:
///
/// - standing off the wall, the material between the two pinched at the
///   corner: finished;
/// - with one edge cutting a short chord of the drum from the corner: refused
///   `BoundaryCrossesItself` and nothing else. The fault this catches is the
///   two swapped: the question asked before the sides would have named the
///   wall's crossing, or its own refusal.
///
/// The chord ends before the edge's middle, so that every point tier 3
/// reads a cavity's winding at is outside the drum, and the body reaches
/// the sides.
#[test]
fn a_finish_reads_the_sides_at_a_walls_corner_before_it_asks() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Face, Vertex};
    let mut chord = OFF_THE_WALL;
    chord[0] = [-0.03, 0.9, 0.0];
    for (edges, crosses) in [(OFF_THE_WALL, false), (chord, true)] {
        let part = on_the_wall(0.0, edges);
        let drum = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 1.0, tol());
        let mut body = crate::test_support_fixtures::brick::<f64>(
            (-2.0, 2.0),
            (-2.0, 2.0),
            (-1.0, 2.0),
            tol(),
        );
        let turned = |shell: Body<f64>| shell.revert().expect("a cavity turns inside out");
        graft_into_the_solid(&mut body, &turned(drum), [1.0, 0.0, 0.0]);
        let corner = graft_into_the_solid(&mut body, &turned(part_body(part)), part.0);
        let record = decided(&[(Vertex(corner), Face(drum_wall(&body)))]);
        let got = refinished(&body, record);
        assert!(
            match &got {
                Ok(_) => !crosses,
                Err(e) =>
                    crosses
                        && matches!(
                            e.as_slice(),
                            [crate::ValidationError::BoundaryCrossesItself { .. }]
                        ),
            },
            "an edge through the drum {crosses}: {got:?}"
        );
    }
}

/// **An edge along a wall's ruling is not read by its corner's tie.** A
/// part standing off the wall with an edge on the ruling through its
/// corner, tied there and nowhere else along it: the edge lies on the wall
/// past the corner, a meeting no tie states, and the question finds it.
#[test]
fn an_edge_along_a_drums_ruling_is_not_read_by_its_corners_tie() {
    let ruling = [[0.0, 0.0, 0.3], [0.3, -0.1, 0.0], [0.3, 0.1, 0.0]];
    let [tied, _] = on_the_wall_tied_and_not(&[on_the_wall(0.0, ruling)]);
    assert!(
        matches!(tied, Embedding::Crosses(_)),
        "an edge on the ruling, its corner tied: {tied:?}"
    );
}

/// Whose wall [`along_a_ruling`]'s part stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wall {
    /// The unit drum's, the part outside it.
    Rod,
    /// That solid turned about a slant axis.
    TurnedRod,
    /// A drum-shaped cavity's in a brick, the part in the cavity.
    Bore,
}

/// What [`along_a_ruling`]'s records leave out.
#[derive(Clone, Copy, PartialEq)]
enum LeftOut {
    Nothing,
    /// What names the edge's upper end.
    TheUpperEnd,
    /// That the upper end is on the top rim: it is recorded on the wall.
    TheRim,
    /// That the edge crosses the top rim: its meeting with the first edge of
    /// the part `beside` is recorded.
    TheRimForAnother,
}

/// **A part with an edge along a ruling of a unit cylinder's wall**
/// (`wall`), from height 1/2 to where `edge` goes, its other two edges `b`
/// and `c`, each `(out, around, up)`: ending inside the wall, on its top rim
/// at `up = 1/2`, or on past it. `beside` is grafted in too. The body; what
/// the confirm finds amiss in the records of the edge on the wall and its two
/// ends, but what `without` leaves out; and the gate's reading of them.
fn along_a_ruling(
    wall: Wall,
    edge: [f64; 3],
    [b, c]: [[f64; 3]; 2],
    beside: Option<Part>,
    without: LeftOut,
) -> (Body<f64>, usize, crate::census::SelfTies<f64>) {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let part = on_the_wall(0.0, [edge, b, c]);
    let mut parts = vec![part];
    parts.extend(beside);
    let (mut body, corners, top) = if wall == Wall::Bore {
        in_a_bore(&parts)
    } else {
        drum_and_parts(&parts)
    };
    let face = drum_wall(&body);
    let vertex = |[x, y, z]: [f64; 3]| {
        let at = Point3::new(x, y, z);
        let mut all = body.vertex_points();
        let (v, _) = all.find(|(_, p)| p.equals_exactly(at)).expect("a corner");
        v
    };
    let end = |(o, a, ..): Part| vertex(core::array::from_fn(|i| o[i] + a[i]));
    let (low, far) = (corners[0], end(part));
    let line = edge_between(&body, low, far);
    let up = edge[2];
    let mut pairs = vec![(Edge(line), Face(face)), (Vertex(low), Face(face))];
    match without {
        LeftOut::TheUpperEnd => {}
        LeftOut::TheRim => pairs.push((Vertex(far), Face(face))),
        LeftOut::TheRimForAnother => {
            let other = end(beside.expect("another part"));
            let other = edge_between(&body, corners[1], other);
            pairs.push((Edge(line), Edge(other)));
        }
        LeftOut::Nothing => pairs.push(if up < 0.5 {
            (Vertex(far), Face(face))
        } else if up == 0.5 {
            (Vertex(far), Edge(top))
        } else {
            (Edge(line), Edge(top))
        }),
    }
    if wall == Wall::TurnedRod {
        let turn = geom_core::RigidMotion::rotation_about_axis(
            Point3::new(0.2, 0.1, -0.3),
            geom_core::UnitVec3::squared(geom_core::Vec3::new(1.0, 2.0, 3.0)),
            1.1,
        )
        .expect("a turn");
        body = crate::transform_rigid(&body, &turn).expect("the turn maps");
        crate::finish::complete_in_place(&mut body, tol()).expect("the image completes");
    }
    let records = decided(&pairs);
    let confirm = crate::census::confirm_only(&body, &records, band(), None);
    let ties = crate::census::self_ties(&body, &records, false, band());
    (body, confirm.refused.len() + confirm.no_lane.len(), ties)
}

/// [`drum_and_parts`], of the drum as a cavity in a brick.
fn in_a_bore(parts: &[Part]) -> (Body<f64>, Vec<VertexKey>, crate::EdgeKey) {
    let mut body =
        crate::test_support_fixtures::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-2.0, 3.0), tol());
    let drum = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 1.0, tol());
    let drum = drum.revert().expect("the drum turns inside out");
    let rim = graft_into_the_solid(&mut body, &drum, [1.0, 0.0, 1.0]);
    let top = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| crate::query::edge_ends(&body, e) == (rim, rim))
        .expect("the drum's top circle");
    let mut graft = |&part: &Part| graft_into_the_solid(&mut body, &part_body(part), part.0);
    let corners = parts.iter().map(&mut graft).collect();
    (body, corners, top)
}

/// A block through the wall a tenth from the ruling at 0.7, `up` its foot.
fn block_through_the_wall(up: f64) -> Part {
    let (s, c) = 0.8_f64.sin_cos();
    (
        [0.9 * c, 0.9 * s, up],
        [0.2 * c, 0.2 * s, 0.0],
        [-0.02 * s, 0.02 * c, 0.0],
        [0.0, 0.0, 0.1],
    )
}

/// The two edges of [`along_a_ruling`]'s part that stand off a rod's wall.
const STANDING_OFF: [[f64; 3]; 2] = [[0.3, -0.1, 0.0], [0.3, 0.1, 0.0]];

/// **A line edge along a cylinder's ruling is a slit of its face**, where
/// records say so: a part standing off the drum's wall with an edge on a
/// ruling of it, ending inside the wall, on its top rim, and across it.
///
/// - Every record confirms, the gate reads one slit and no record refuses:
///   embedded, with nothing found of the sides. Where it ends on the rim the
///   slit cuts the loops' one visit in two (`injective::Boundary::visits_of`).
/// - With a block through the wall beside the ruling: crossing.
/// - With no record naming the edge's upper end: `EdgeFaceEndUnrecorded`,
///   or `EdgeFaceAcrossRim` where it crosses the rim; no slit read.
#[test]
fn an_edge_along_a_ruling_is_a_slit_of_the_wall() {
    use crate::UnreadTie::{EdgeFaceAcrossRim, EdgeFaceEndUnrecorded};
    let along = |up: f64, block, without| {
        along_a_ruling(Wall::Rod, [0.0, 0.0, up], STANDING_OFF, block, without)
    };
    for (up, unnamed) in [
        (0.3, EdgeFaceEndUnrecorded),
        (0.5, EdgeFaceEndUnrecorded),
        (0.8, EdgeFaceAcrossRim),
    ] {
        for blocked in [false, true] {
            let block = blocked.then(|| block_through_the_wall(0.6));
            let (body, amiss, got) = along(up, block, LeftOut::Nothing);
            assert_eq!(amiss, 0, "up {up}: the records confirm");
            assert!(
                got.unread.is_empty() && got.ties.slits.len() == 1,
                "up {up}, one slit, no record refuses: {got:?}"
            );
            assert!(got.sides.is_empty(), "up {up}, the sides: {got:?}");
            let verdict = verdict_tied(&body, got.ties);
            assert!(
                match verdict {
                    Embedding::Embedded => !blocked,
                    Embedding::Crosses(_) => blocked,
                    Embedding::Refused(_) => false,
                },
                "up {up}, blocked {blocked}: {verdict:?}"
            );
        }
        let (_, _, got) = along(up, None, LeftOut::TheUpperEnd);
        let kinds: Vec<_> = got.unread.iter().map(|u| u.2).collect();
        assert!(
            got.ties.slits.is_empty() && kinds == [unnamed],
            "up {up}, the upper end unnamed: {got:?}"
        );
    }
}

/// **A slit is read on a wall in any pose, and on a bore's**: the part of
/// [`an_edge_along_a_ruling_is_a_slit_of_the_wall`] on the turned rod, ending
/// inside the wall and across its rim, and in a bore, ending inside it.
/// Embedded; crossing with a block through the wall beside the ruling.
#[test]
fn a_slit_is_read_on_a_turned_rod_and_in_a_bore() {
    let [right, left] = STANDING_OFF.map(|[out, around, up]| [-out, around, up]);
    let into_the_bore = [left, right];
    for (wall, up, legs) in [
        (Wall::TurnedRod, 0.3, STANDING_OFF),
        (Wall::TurnedRod, 0.8, STANDING_OFF),
        (Wall::Bore, 0.3, into_the_bore),
    ] {
        for blocked in [false, true] {
            let block = blocked.then(|| block_through_the_wall(0.6));
            let edge = [0.0, 0.0, up];
            let (body, amiss, got) = along_a_ruling(wall, edge, legs, block, LeftOut::Nothing);
            let what = format!("{wall:?}, up {up}, blocked {blocked}");
            assert!(
                amiss == 0
                    && got.unread.is_empty()
                    && got.sides.is_empty()
                    && got.ties.slits.len() == 1,
                "{what}: {amiss} amiss, {got:?}"
            );
            let verdict = verdict_tied(&body, got.ties);
            assert!(
                match verdict {
                    Embedding::Embedded => !blocked,
                    Embedding::Crosses(_) => blocked,
                    Embedding::Refused(_) => false,
                },
                "{what}: {verdict:?}"
            );
        }
    }
}

/// **A rim crossed is named by the edge's meeting with the rim, and by no
/// other there**: the part of [`an_edge_along_a_ruling_is_a_slit_of_the_wall`]
/// across the top rim, and a second part whose edge passes through the
/// crossing. With the two parts' meeting recorded there and not the rim's,
/// no slit is read, and the edge on the wall refuses `EdgeFaceAcrossRim`.
///
/// Red if any recorded meeting at the bound names the slit's end.
#[test]
fn a_rim_crossed_with_another_parts_meeting_recorded_is_unnamed() {
    let turned = |[out, around, up]: [f64; 3]| {
        let (s, c) = 0.7_f64.sin_cos();
        [out * c - around * s, out * s + around * c, up]
    };
    let through = (
        turned([1.0, -0.2, 1.0]),
        turned([0.0, 0.4, 0.0]),
        turned([-0.3, 0.0, 0.2]),
        turned([-0.2, 0.0, 0.4]),
    );
    let edge = [0.0, 0.0, 0.8];
    let without = LeftOut::TheRimForAnother;
    let (_, _, got) = along_a_ruling(Wall::Rod, edge, STANDING_OFF, Some(through), without);
    let kinds: Vec<_> = got.unread.iter().map(|u| u.2).collect();
    assert!(
        got.ties.slits.is_empty()
            && got.ties.meetings.len() == 1
            && kinds == [crate::UnreadTie::EdgeFaceAcrossRim],
        "{got:?}"
    );
}

/// **A slit's end at the rim that no record puts there is never read as
/// ending on it.** The part of
/// [`an_edge_along_a_ruling_is_a_slit_of_the_wall`] with its upper end on the
/// wall's top rim, ε/2 or 3ε short of it, and recorded on the wall alone. The
/// confirm refuses the records of all three, and the question alone, whatever
/// ties are read, embeds none: the rim passes the end untied.
#[test]
fn a_slits_end_at_the_rim_and_recorded_on_the_wall_alone_is_not_embedded() {
    let eps = tol().eps();
    for short in [0.0, 0.5 * eps, 3.0 * eps] {
        let edge = [0.0, 0.0, 0.5 - short];
        let (body, amiss, got) =
            along_a_ruling(Wall::Rod, edge, STANDING_OFF, None, LeftOut::TheRim);
        assert!(amiss > 0, "{short:e} short of the rim: the records confirm");
        let verdict = verdict_tied(&body, got.ties);
        assert!(
            !matches!(verdict, Embedding::Embedded),
            "{short:e} short of the rim: {verdict:?}"
        );
    }
}

/// **A slit that leans off the wall by less than ε is read, and one that
/// leans past the band is not** (`clearance::slit_on_a_cylinder`): the part of
/// [`an_edge_along_a_ruling_is_a_slit_of_the_wall`], its edge's upper end ε/2
/// or 3ε off the wall, out of the drum or into it, the edge ending inside the
/// wall or crossing its rim.
///
/// - Within ε the records confirm, one slit is read, and the question alone
///   says embedded. Across the rim nothing is found of the sides either, so the
///   gate passes the body. Ending inside the wall it does not: how the lean
///   parts from the wall at the edge's ends is in band, and the sides there
///   refuse, undecided.
/// - Past ε the records do not confirm and no slit is read.
#[test]
fn a_slit_leaning_off_its_ruling_is_read_within_eps_alone() {
    let eps = tol().eps();
    let in_band = |f: &crate::ValidationError| {
        matches!(
            f,
            crate::ValidationError::BoundaryCrossesItselfUndecided {
                why: crate::TouchUnread::InBand,
                ..
            }
        )
    };
    for up in [0.3, 0.8] {
        for lean in [0.5, 3.0, 20.0]
            .into_iter()
            .flat_map(|l| [l * eps, -l * eps])
        {
            let edge = [lean, 0.0, up];
            let (body, amiss, got) =
                along_a_ruling(Wall::Rod, edge, STANDING_OFF, None, LeftOut::Nothing);
            let what = format!("up {up}, leaning {lean:e}: {amiss} amiss, {got:?}");
            if lean.abs() > eps {
                assert!(amiss > 0 && got.ties.slits.is_empty(), "{what}");
                continue;
            }
            assert!(
                amiss == 0 && got.unread.is_empty() && got.ties.slits.len() == 1,
                "{what}"
            );
            let ends_undecided = got.sides.len() == 2 && got.sides.iter().all(in_band);
            assert!(
                if up < 0.5 {
                    ends_undecided
                } else {
                    got.sides.is_empty()
                },
                "{what}"
            );
            let verdict = verdict_tied(&body, got.ties);
            assert!(
                matches!(verdict, Embedding::Embedded),
                "up {up}, leaning {lean:e}: {verdict:?}"
            );
        }
    }
}

/// **A slit that leans round the axis is refused**, though its two ends and its
/// middle are within ε of the wall, which is all that reads it to lie on it
/// (`census::line_on_quadric_carrier`): by `θ` with the ends on the wall, the
/// middle is `θ²/8` inside it, so up to about `√(8ε)` passes. The part of
/// [`an_edge_along_a_ruling_is_a_slit_of_the_wall`], its edge's upper end on
/// the wall `θ` round. One slit is read each time, and refused:
///
/// - ε/2 round, by the sides at the edge's ends, undecided;
/// - `√ε` round, by the confirm of its record too, whose edge is no ruling
///   (`geom_brep`'s `EdgeFacePose::AxisParallel`).
#[test]
fn a_slit_leaning_round_the_axis_is_refused() {
    let eps = tol().eps();
    for (round, confirms) in [(0.5 * eps, true), (eps.sqrt(), false)] {
        for round in [round, -round] {
            let edge = [-round * round / 2.0, round, 0.3];
            let (_, amiss, got) =
                along_a_ruling(Wall::Rod, edge, STANDING_OFF, None, LeftOut::Nothing);
            let what = format!("{round:e} round: {amiss} amiss, {got:?}");
            assert_eq!(amiss == 0, confirms, "{what}");
            assert!(got.unread.is_empty() && got.ties.slits.len() == 1, "{what}");
            assert!(!got.sides.is_empty(), "{what}");
        }
    }
}

/// **A slit that passes a straight rim of its wall within the band is never
/// embedded**, though each of its ends is recorded on the wall: the unit drum
/// cut in half through its axis, and the part of
/// [`an_edge_along_a_ruling_is_a_slit_of_the_wall`] on what is left, its edge
/// `low` from the straight rim at its foot and `high` at its upper end, inside
/// the wall. Clear of the rim all along, the same slit is embedded.
///
/// The verdict is the question's alone, whatever the sides say: where the slit
/// leans they are undecided at its ends, by the rim and clear of it. So the row
/// holds also where the slit is read in the wall by an end of it past the band,
/// its middle not placed: the question finds the rim too near.
///
/// The question's search for a part inside the band
/// (`clearance::part_distance`) is not what refuses here: with it off the row
/// holds.
#[test]
fn a_slit_beside_a_straight_rim_is_not_embedded() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    let eps = tol().eps();
    let off = [[0.3, -0.1, 0.0], [0.3, 0.1, 0.0]];
    for (low, high, clear) in [
        (0.1, 0.1, true),
        (0.1, 0.1 + 12.0 * eps, true),
        (0.0, 12.0 * eps, false),
        (0.5 * eps, 0.5 * eps, false),
        (0.5 * eps, 12.0 * eps, false),
        (3.0 * eps, 3.0 * eps, false),
        (3.0 * eps, 14.0 * eps, false),
        (14.0 * eps, 3.0 * eps, false),
    ] {
        let half = crate::test_support_fixtures::half_drum(0.7 + low, tol());
        let mut body = Body::clone(&crate::test_support::finished("half a drum", half, tol()));
        let part = on_the_wall(0.0, [[0.0, low - high, 0.3], off[0], off[1]]);
        let foot = graft_into_the_solid(&mut body, &part_body(part), part.0);
        let wall = drum_wall(&body);
        let (o, a) = (part.0, part.1);
        let end = Point3::new(o[0] + a[0], o[1] + a[1], o[2] + a[2]);
        let far = body
            .vertex_points()
            .find(|(_, p)| p.equals_exactly(end))
            .map(|(v, _)| v)
            .expect("the edge's upper end");
        let edge = edge_between(&body, foot, far);
        let records = decided(&[
            (Edge(edge), Face(wall)),
            (Vertex(foot), Face(wall)),
            (Vertex(far), Face(wall)),
        ]);
        let got = crate::census::self_ties(&body, &records, false, band());
        let read = got.unread.is_empty();
        let why = format!("{:?} {:?}", got.unread, got.sides);
        let slits = got.ties.slits.len();
        let verdict = read.then(|| verdict_tied(&body, got.ties));
        assert_eq!(
            matches!(verdict, Some(Embedding::Embedded)),
            clear,
            "{low:e} from the rim to {high:e}, {slits} read: {verdict:?} {why}"
        );
    }
}

/// **An edge along a wall's ruling from a vertex tied to the wall's own is
/// read as a slit, and sunk past ε it is never certified.** A part standing
/// off the unit drum's wall with its corner on the vertex of the drum's bottom
/// rim, the two vertices on two point keys that a record ties, and its edge up
/// the ruling from there to a point inside the wall, `lean` outward of it.
///
/// What the gate certifies is asked as it asks it: every record confirms and
/// reads, the sides rest, and the question embeds.
///
/// - On the ruling, holding every record: one slit, certified. Holding the
///   vertices' record alone, the edge's lying on the wall is a meeting no
///   tie states, and crosses.
/// - Sunk or raised by ε/2: the slit reads, and the question alone embeds the
///   solid. **The sides are what holds it**: at the edge's ends they refuse,
///   undecided.
/// - By 1.5 ε and past it: the edge's records do not confirm.
/// - Holding the vertices' record alone, near the band the sides at them
///   refuse, undecided; clear of it the raised edge touches the wall at the
///   vertex only and is certified, and the sunk one crosses there.
#[test]
fn an_edge_up_a_ruling_from_a_tied_vertex_is_a_slit_and_its_sunk_twin_is_refused() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Edge, Face, Vertex};
    use crate::ValidationError as E;
    let eps = tol().eps();
    let read = |lean: f64, every_record: bool| {
        let part = (
            [1.0, 0.0, 0.0],
            [lean, 0.0, 0.3],
            [0.3, -0.1, 0.1],
            [0.3, 0.1, 0.1],
        );
        let (body, corners, _) = drum_and_parts(&[part]);
        let (wall, foot) = (drum_wall(&body), corners[0]);
        let other = |at: [f64; 3]| {
            let at = Point3::from_array(at);
            let mut all = body.vertex_points();
            let (v, _) = all
                .find(|&(v, p)| v != foot && p.equals_exactly(at))
                .expect("a vertex there");
            v
        };
        let (rim, far) = (other([1.0, 0.0, 0.0]), other([1.0 + lean, 0.0, 0.3]));
        let edge = edge_between(&body, foot, far);
        let mut pairs = vec![(Vertex(rim), Vertex(foot))];
        if every_record {
            pairs.extend([(Edge(edge), Face(wall)), (Vertex(far), Face(wall))]);
        }
        let records = decided(&pairs);
        let confirm = crate::census::confirm_only(&body, &records, band(), None);
        let got = crate::census::self_ties(&body, &records, false, band());
        let amiss = confirm.refused.len() + confirm.no_lane.len() + got.unread.len();
        (body, amiss, got)
    };
    let undecided = |sides: &[E]| {
        let in_band = |f: &E| matches!(f, E::BoundaryCrossesItselfUndecided { .. });
        !sides.is_empty() && sides.iter().all(in_band)
    };
    let (body, amiss, got) = read(0.0, true);
    assert!(
        amiss == 0 && got.sides.is_empty() && got.ties.slits.len() == 1,
        "on the ruling: {amiss} amiss, {got:?}"
    );
    let verdict = verdict_tied(&body, got.ties);
    assert!(
        matches!(verdict, Embedding::Embedded),
        "on the ruling: {verdict:?}"
    );
    let (body, amiss, got) = read(0.0, false);
    assert!(
        amiss == 0 && got.sides.is_empty(),
        "no record of it: {got:?}"
    );
    let verdict = verdict_tied(&body, got.ties);
    assert!(
        matches!(verdict, Embedding::Crosses(_)),
        "on the ruling, no record of it: {verdict:?}"
    );
    for lean in [0.5 * eps, -0.5 * eps] {
        let (body, amiss, got) = read(lean, true);
        assert!(
            amiss == 0 && got.ties.slits.len() == 1 && undecided(&got.sides),
            "{lean:e} out: {amiss} amiss, {got:?}"
        );
        let verdict = verdict_tied(&body, got.ties);
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{lean:e} out, the question alone: {verdict:?}"
        );
    }
    for lean in [1.5 * eps, -1.5 * eps, -1e-2] {
        let (_, amiss, got) = read(lean, true);
        assert!(
            amiss > 0 && got.ties.slits.is_empty(),
            "{lean:e} out: {amiss} amiss, {got:?}"
        );
    }
    let (_, _, got) = read(-1.5 * eps, false);
    assert!(
        undecided(&got.sides),
        "1.5 eps in, the vertices tied: {got:?}"
    );
    let (body, amiss, got) = read(1e-2, false);
    assert!(
        amiss == 0 && got.sides.is_empty(),
        "raised, the vertices tied: {got:?}"
    );
    let verdict = verdict_tied(&body, got.ties);
    assert!(
        matches!(verdict, Embedding::Embedded),
        "raised, the vertices tied: {verdict:?}"
    );
    let (_, _, got) = read(-1e-2, false);
    assert!(
        matches!(got.sides[..], [E::BoundaryCrossesItself { .. }]),
        "sunk, the vertices tied: {got:?}"
    );
}

/// **The sides along a ruling are read at the gate, and the question is not
/// asked to find them** ([`crate::census::self_ties`]'s sides, which the gate
/// reads first): the part of [`along_a_ruling`] with
///
/// - one face off the wall and one into the drum: crossing sides;
/// - both faces into the drum's own material: crossing sides, where the
///   question alone, which asks where surfaces meet and not what they bound,
///   reads the solid embedded;
/// - one face on the wall's tangent plane, a body that is valid: the sides
///   at the edge's two ends undecided, which refuses, so the question is not
///   asked of it.
#[test]
fn the_sides_along_a_ruling_are_read_at_the_gate() {
    use crate::ValidationError as E;
    let crossing = |f: &E| matches!(f, E::FaceThroughEdgeWedge { .. });
    let undecided = |f: &E| matches!(f, E::BoundaryCrossesItselfUndecided { .. });
    type Case<'a> = (&'a str, [[f64; 3]; 2], &'a dyn Fn(&E) -> bool);
    let cases: [Case<'_>; 3] = [
        (
            "one face in",
            [[0.3, -0.1, 0.0], [-0.3, 0.1, 0.0]],
            &crossing,
        ),
        (
            "wholly in the material",
            [[-0.3, 0.1, 0.0], [-0.3, -0.1, 0.0]],
            &crossing,
        ),
        (
            "a face on the tangent plane",
            [[0.3, 0.0, 0.0], [0.0, 0.3, 0.0]],
            &undecided,
        ),
    ];
    for (what, legs, side) in cases {
        let edge = [0.0, 0.0, 0.3];
        let (body, _, got) = along_a_ruling(Wall::Rod, edge, legs, None, LeftOut::Nothing);
        assert!(
            got.sides.iter().any(side),
            "{what}: the sides refuse: {got:?}"
        );
        if what == "wholly in the material" {
            let verdict = verdict_tied(&body, got.ties);
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{what}, the question alone: {verdict:?}"
            );
        }
    }
}

/// **A vertex inside a face that is neither a plane nor a cylinder is no
/// tie**, at the gate or at the question: a part cornered inside a sphere's,
/// a cone's and a torus's face, standing off it. The gate refuses its record
/// `VertexCurvedFace`. Handed the tie anyway on the sphere's or the cone's
/// body, the question does not read the face (`clearance::boundary_of`). The
/// torus's body is a sheet whose other face has no surface, so the question
/// is not asked of it.
#[test]
fn a_vertex_inside_a_sphere_a_cone_or_a_torus_is_no_tie() {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Cell::{Face, Vertex};
    let (sin, cos) = 0.5_f64.sin_cos();
    let ring = crate::boxes::tests::torus_wall(
        Point3::origin(),
        geom_core::Vec3::unit_z(),
        geom_core::Vec3::unit_x(),
        2.0,
        0.5,
        (0.0, 1.0),
        (-1.0, 1.0),
    );
    // Each face, a point inside it and its outward normal there.
    for (kind, (mut body, face), at, out) in [
        (
            geom::SurfaceKind::Sphere,
            crate::test_support_fixtures::sphere_cap(0.5, tol()),
            [0.6, 0.0, -0.8],
            [0.6, 0.0, -0.8],
        ),
        (
            geom::SurfaceKind::Cone,
            crate::test_support_fixtures::cone_cap(core::f64::consts::FRAC_PI_4, 1.0, tol()),
            [0.5, 0.0, 0.5],
            [0.7, 0.0, -0.7],
        ),
        (
            geom::SurfaceKind::Torus,
            ring,
            [2.5 * cos, 2.5 * sin, 0.0],
            [cos, sin, 0.0],
        ),
    ] {
        let on = body
            .proven_face(face)
            .surface()
            .expect("the face's surface")
            .kind();
        assert_eq!(on, kind);
        // Three edges out, turned about the normal by thirds.
        let across = [-out[1], out[0], 0.0];
        let across = if across == [0.0; 3] {
            [0.0, 1.0, 0.0]
        } else {
            let n = across[0].hypot(across[1]);
            across.map(|x| x / n)
        };
        let up = [
            out[1] * across[2] - out[2] * across[1],
            out[2] * across[0] - out[0] * across[2],
            out[0] * across[1] - out[1] * across[0],
        ];
        let edge = |s: f64, t: f64| [0, 1, 2].map(|i| 0.2 * out[i] + s * across[i] + t * up[i]);
        let part = (at, edge(0.1, 0.0), edge(-0.05, 0.08), edge(-0.05, -0.08));
        let v = graft_into_the_solid(&mut body, &part_body(part), at);
        let record = decided(&[(Vertex(v), Face(face))]);
        let read = crate::census::self_ties(&body, &record, false, band());
        let kinds: Vec<_> = read.unread.iter().map(|u| u.2).collect();
        assert!(
            read.ties.on_faces.is_empty() && kinds == [crate::UnreadTie::VertexCurvedFace],
            "{kind:?}, the gate: {read:?}"
        );
        if kind == geom::SurfaceKind::Torus {
            continue;
        }
        let handed = RecordTies {
            on_faces: vec![(v, face)],
            ..RecordTies::default()
        };
        let got = verdict_tied(&body, handed);
        assert!(
            matches!(
                got,
                Embedding::Refused(crate::clearance::EngineRefusal::Unsupported { face: on, .. })
                    if on == face
            ),
            "{kind:?}, the question: {got:?}"
        );
    }
}

/// **The seamed drum and a part with an edge along its seam**, one solid:
/// the drum's wall lies on both sides of its seam, the ruling at angle 0,
/// and the part's edge lies along the whole of it, its other two edges `b`
/// and `c` from the foot. The two edges are tied end to end, and the vertices
/// there. `beside` is grafted in too. Asked of the question.
fn part_on_a_drums_seam([b, c]: [[f64; 3]; 2], beside: Option<Part>) -> Embedding {
    let mut body = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 1.0, tol());
    let ends = |body: &Body<f64>, among: &dyn Fn(VertexKey) -> bool| {
        [0.0, 1.0].map(|z| {
            body.vertex_points()
                .find(|&(v, p)| among(v) && p.equals_exactly(Point3::new(1.0, 0.0, z)))
                .map(|(v, _)| v)
                .expect("a vertex at the ruling's end")
        })
    };
    let of_drum: Vec<VertexKey> = body.vertices.keys().collect();
    let part = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], b, c);
    graft_into_the_solid(&mut body, &part_body(part), part.0);
    let held = [
        ends(&body, &|v| of_drum.contains(&v)),
        ends(&body, &|v| !of_drum.contains(&v)),
    ];
    if let Some(beside) = beside {
        graft_into_the_solid(&mut body, &part_body(beside), beside.0);
    }
    let [seam, edge] = held.map(|[foot, top]| edge_between(&body, foot, top));
    let runs_up = |e, foot| crate::query::edge_ends(&body, e).0 == foot;
    let turned = runs_up(seam, held[0][0]) != runs_up(edge, held[1][0]);
    let ties = RecordTies {
        vertices: [0, 1].map(|k| [held[0][k], held[1][k]]).to_vec(),
        edges: vec![vec![(seam, false), (edge, turned)]],
        ..RecordTies::default()
    };
    verdict_tied(&body, ties)
}

/// **A part tied to a cylinder wall's own seam is read by the wall's
/// carrier**, which signs the part's faces off it, at the seam's ends too:
/// the seam is one edge used twice, and both the wall's rims are full circles
/// that start and end there. These rows hold the verdicts, and pass with
/// `injective::present_two_sides` taken out. A part standing off the wall:
/// embedded. Then what must not pass:
///
/// - a part one of whose faces stands off and whose other cuts a chord of
///   the drum, so that it crosses the wall on one side of the ruling only,
///   on either side, at 0.3 or at 0.02 from it;
/// - a block through the wall beside the ruling, which shares no edge with
///   it, on either side.
#[test]
fn a_wall_on_both_sides_of_a_shared_ruling_is_read_on_each() {
    // Each edge dips, so that no face lies in the plane of a cap.
    let off = [[0.3, -0.2, -0.1], [0.3, 0.2, -0.1]];
    let got = part_on_a_drums_seam(off, None);
    assert!(matches!(got, Embedding::Embedded), "standing off: {got:?}");
    for at in [0.3_f64, 0.02, -0.02, -0.3] {
        // Along the chord to the angle `at`, twice as far.
        let chord = [2.0 * (at.cos() - 1.0), 2.0 * at.sin(), -0.1];
        let legs = if at > 0.0 {
            [off[0], chord]
        } else {
            [chord, off[1]]
        };
        let got = part_on_a_drums_seam(legs, None);
        assert!(
            matches!(got, Embedding::Crosses(_)),
            "a face through the wall at {at}: {got:?}"
        );
    }
    for (at, legs) in [
        (0.1_f64, [[0.3, -0.4, -0.1], [0.3, -0.2, -0.1]]),
        (-0.1, [[0.3, 0.2, -0.1], [0.3, 0.4, -0.1]]),
    ] {
        let through = (
            [0.9 * at.cos(), 0.9 * at.sin() - 0.025, 0.4],
            [0.2, 0.0, 0.0],
            [0.0, 0.05, 0.0],
            [0.0, 0.0, 0.1],
        );
        let got = part_on_a_drums_seam(legs, Some(through));
        assert!(
            matches!(got, Embedding::Crosses(_)),
            "a block through the wall at {at}: {got:?}"
        );
        let got = part_on_a_drums_seam(legs, None);
        assert!(
            matches!(got, Embedding::Embedded),
            "without the block at {at}: {got:?}"
        );
    }
}

/// The edge between `a` and `b`.
fn edge_between(body: &Body<f64>, a: VertexKey, b: VertexKey) -> crate::EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(body, e);
            (s, t) == (a, b) || (s, t) == (b, a)
        })
        .expect("an edge between the two")
}

/// `e`'s parameter of `at`, read on its carrier near its span's middle.
fn param_of(body: &Body<f64>, e: crate::EdgeKey, at: Point3<f64>) -> f64 {
    let curve = body
        .edge(e)
        .and_then(|e| e.certified())
        .expect("a certified edge");
    let (t0, t1) = curve.params();
    curve
        .carrier()
        .param_near(at, 0.5 * (t0 + t1))
        .expect("a line or a circle")
}

/// A wedge along `x` whose edge `(t, −1, 1)` is tangent to the drum's
/// top rim at `(0, −1, 1)`, its material on `y ≤ −1`, `z ≥ 1`: the drum
/// and it meet at that point alone.
fn tangent_wedge() -> Part {
    (
        [-0.5, -1.0, 1.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 0.5],
        [0.0, -0.5, 0.5],
    )
}

/// A wedge whose edge `(0, −1.5 + u, 0.5 + u)` crosses the drum's top rim
/// at `(0, −1, 1)` square to it, from beside the wall to above the top,
/// its material about the direction `(0, −1, 1)` off it: every point of
/// it has `y ≤ −1 − 0.4·(v + w)` where `z ≤ 1`, so the drum and it meet
/// at that point alone, leaving it at first order.
fn crossing_wedge() -> Part {
    (
        [0.0, -1.5, 0.5],
        [0.0, 1.0, 1.0],
        [-0.3, -0.2, 0.2],
        [0.3, -0.2, 0.2],
    )
}

/// A drum and `part`, a wedge whose edge crosses the drum's top rim at
/// `(0, −1, 1)` as [`crossing_wedge`]'s does, asked with that meeting tied
/// and with nothing tied.
fn crossed_drum(part: Part) -> (Embedding, Embedding) {
    let at = Point3::new(0.0, -1.0, 1.0);
    let (body, corners, top) = drum_and_parts(&[part]);
    let end = body
        .vertex_points()
        .find(|(_, p)| p.equals_exactly(Point3::new(0.0, -0.5, 1.5)))
        .map(|(v, _)| v)
        .expect("the wedge edge's far end");
    let edge = edge_between(&body, corners[0], end);
    let ties = RecordTies {
        meetings: vec![crate::rest_facts::MeetingTie {
            edges: [top, edge],
            at,
            params: [param_of(&body, top, at), param_of(&body, edge, at)],
            part: crate::rest_facts::MeetingPart::Crossing,
        }],
        ..RecordTies::default()
    };
    (
        verdict_tied(&body, ties),
        verdict_tied(&body, RecordTies::default()),
    )
}

/// **A line crossing a drum's rim circle, decided, is cut there on all
/// four faces, and the two solids are embedded.** The unit drum and
/// [`crossing_wedge`], one solid, the meeting kept by hand as tier 3′ keeps
/// a decided record's, asked of the question directly: the wedge's edge is
/// cut on its two planar faces, the circle on the drum's top (a plane) and
/// on its wall (a cylinder, on which the circle is a coordinate line), under
/// one name. The body is valid: a point `m` off the wedge's edge has
/// `y = z − 2 − 0.4·m`, so `y ≤ −1` where `z ≤ 1`, and the drum has the one
/// point `(0, −1, 1)` there. Tied: `Embedded`. Untied: `Crosses`. With a
/// block through the wall beside it:
/// [`a_block_through_a_drums_wall_crosses_there_beside_a_tied_rim`].
#[test]
fn a_line_crossing_a_drums_rim_is_cut_there_and_embedded() {
    let (got, untied) = crossed_drum(crossing_wedge());
    assert!(matches!(got, Embedding::Embedded), "tied: {got:?}");
    assert!(
        matches!(untied, Embedding::Crosses(_)),
        "untied: {untied:?}"
    );
}

/// **A meeting on an arc tied end to end to another is refused**: the
/// question reads the two arcs as one edge and cuts neither. Two drums on one
/// place, their top rims and the rims' vertices recorded, and
/// [`crossing_wedge`]'s edge recorded where it crosses the first's rim. The
/// crossing refuses `EdgeMeetingOnTiedEdge`; with the rims not recorded it
/// ties. Red if an arc's class is not asked where a line's is.
#[test]
fn a_meeting_on_a_tied_arc_is_refused() {
    let (body, corners, top) = drum_and_parts(&[crossing_wedge()]);
    let drum = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 1.0, tol());
    let solid = body.solids().next().expect("the one solid").0;
    let body = crate::test_support::grafted_unrefused(
        &body,
        solid,
        &drum,
        crate::test_support::Grafted::AsItStands,
    );
    let at = |v| {
        let mut points = body.vertex_points();
        points.find(|&(w, _)| w == v).expect("a live vertex").1
    };
    let ends = |e| <[VertexKey; 2]>::from(crate::query::edge_ends(&body, e));
    let [rim] = ends(top).map(at)[..1] else {
        unreachable!("one end");
    };
    let other = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| e != top && ends(e)[0] == ends(e)[1] && at(ends(e)[0]).distance(rim) < 1e-12)
        .expect("the second drum's top rim");
    let far = body
        .vertex_points()
        .find(|(_, p)| p.equals_exactly(Point3::new(0.0, -0.5, 1.5)))
        .expect("the wedge edge's far end")
        .0;
    let edge = edge_between(&body, corners[0], far);
    let unread = |tied: bool| {
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        let mut cells = vec![(crate::Cell::Edge(top), crate::Cell::Edge(edge))];
        if tied {
            cells.extend([
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                (crate::Cell::Edge(top), crate::Cell::Edge(other)),
                (
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    crate::Cell::Vertex(ends(top)[0]),
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    crate::Cell::Vertex(ends(other)[0]),
                ),
            ]);
        }
        let records = crate::test_support::records(&body, cells);
        let read = crate::census::self_ties(&body, &records, false, band());
        assert_eq!(
            read.ties.edges.len(),
            usize::from(tied),
            "the rims one edge"
        );
        assert_eq!(read.ties.meetings.len(), usize::from(!tied), "the crossing");
        read.unread
            .into_iter()
            .map(|(_, _, why)| why)
            .collect::<Vec<_>>()
    };
    assert_eq!(unread(false), [], "the crossing alone");
    assert_eq!(unread(true), [crate::UnreadTie::EdgeMeetingOnTiedEdge]);
}

/// **A wedge that leans into the drum past the tied crossing is never
/// embedded.** One side of [`crossing_wedge`] is turned past the plane
/// `z = y + 2`, which the drum lies under and touches at the tie alone. The
/// drum's rim leaves that plane by `x²/2`, so a lean of `κ` in 0.3 m of `x`
/// cuts `κ²/0.045` into the drum: 0.2 m, 2e-5 m and 2e-9 m here. Red if the
/// tie, or the sphere through the rim that parts [`crossing_wedge`] from the
/// drum's top, answers for the side that leans.
#[test]
fn a_wedge_leaning_into_the_drum_past_a_tied_crossing_is_never_embedded() {
    for lean in [1e-1, 1e-3, 1e-5] {
        let (o, along, _, other) = crossing_wedge();
        let (got, _) = crossed_drum((o, along, [-0.3, lean, -lean], other));
        assert!(
            !matches!(got, Embedding::Embedded),
            "a lean of {lean:e}: {got:?}"
        );
    }
}

/// A block through the drum's wall at `x ∈ [0.9, 1.2]`, `y ∈ [0.3,
/// 0.5]`, `z ∈ [0.3, 0.5]`, away from `(0, −1, 1)`.
const THROUGH_WALL: Part = (
    [0.9, 0.3, 0.3],
    [0.3, 0.0, 0.0],
    [0.0, 0.2, 0.0],
    [0.0, 0.0, 0.2],
);

/// `got` is a crossing with a witness on the drum's wall (the cylinder,
/// chart `(θ, z)`) where [`THROUGH_WALL`] goes through it: `θ` between
/// the block's corners' angles, `z` within its height. A crossing at the
/// tie would be found elsewhere, so this tells the block's apart.
fn assert_crosses_the_wall_at_the_block(got: &Embedding) {
    let Embedding::Crosses(crate::clearance::Crossing::Coincidence {
        stations: [a, b], ..
    }) = got
    else {
        panic!("a coincidence: {got:?}");
    };
    let (lo, hi) = (0.3_f64.atan2(1.2), 0.5_f64.atan2(0.9));
    let on_block = |(t, z): (f64, f64)| (lo..=hi).contains(&t) && (0.3..=0.5).contains(&z);
    assert!(
        on_block(*a) || on_block(*b),
        "a witness on the wall where the block goes through it: {got:?}"
    );
}

/// **A vertex resting inside a drum's rim circle is one shared vertex
/// with the point it rests on, and only there**: a part cornered at
/// `(0, −1, 1)`, its material on `y ≤ −1`, tied inside the top circle as
/// tier 3′ keeps a confirmed vertex–edge record. The circle is cut at
/// the corner's foot on the top (a plane) and the wall (a cylinder).
/// Tied: `Embedded`. Untied: `Crosses`. With a block through the wall
/// beside it: [`a_block_through_a_drums_wall_crosses_there_beside_a_tied_rim`].
///
/// The same part turned about the drum's axis to eight angles, none a
/// quarter turn, rests on the circle at each: the foot is the corner's
/// angle (`Curve3::param_near` on a circle), of either sign and on either
/// side of the circle's start, never the span's middle or a chord's, and
/// each reads `Embedded` tied.
#[test]
fn a_vertex_resting_on_a_drums_rim_is_shared_and_only_there() {
    let turned = resting_part;
    let tied = |parts: &[Part]| {
        let (body, corners, top) = drum_and_parts(parts);
        (
            verdict_tied(
                &body,
                RecordTies {
                    on_edges: vec![(corners[0], top)],
                    ..RecordTies::default()
                },
            ),
            verdict_tied(&body, RecordTies::default()),
        )
    };
    let (got, untied) = tied(&[turned(1.5 * core::f64::consts::PI)]);
    assert!(matches!(got, Embedding::Embedded), "tied: {got:?}");
    assert!(
        matches!(untied, Embedding::Crosses(_)),
        "untied: {untied:?}"
    );
    for k in 0..8 {
        let theta = core::f64::consts::FRAC_PI_4 * f64::from(k) + 0.1;
        let (got, _) = tied(&[turned(theta)]);
        assert!(
            matches!(got, Embedding::Embedded),
            "tied at θ = {theta}: {got:?}"
        );
    }
}

/// A part resting at `(0, −1, 1)` on the drum's top circle (as
/// [`a_vertex_resting_on_a_drums_rim_is_shared_and_only_there`]'s), turned
/// to angle `theta` about the drum's axis.
fn resting_part(theta: f64) -> Part {
    let phi = theta - 1.5 * core::f64::consts::PI;
    let r = |v: [f64; 3]| {
        [
            v[0] * phi.cos() - v[1] * phi.sin(),
            v[0] * phi.sin() + v[1] * phi.cos(),
            v[2],
        ]
    };
    (
        r([0.0, -1.0, 1.0]),
        r([-0.3, -0.3, 0.2]),
        r([0.3, -0.3, 0.2]),
        r([0.0, -0.3, 0.5]),
    )
}

/// **A tie on a drum's rim is shared only there**: with the tie at
/// `(0, −1, 1)` kept (the crossing of [`crossing_wedge`], or the corner
/// resting there), a block through the drum's wall away from it
/// ([`THROUGH_WALL`]) is found: `Crosses` on the wall where the block
/// goes through it. Without the block each is embedded
/// ([`a_line_crossing_a_drums_rim_is_cut_there_and_embedded`],
/// [`a_vertex_resting_on_a_drums_rim_is_shared_and_only_there`]).
#[test]
fn a_block_through_a_drums_wall_crosses_there_beside_a_tied_rim() {
    let at = Point3::new(0.0, -1.0, 1.0);
    let (body, corners, top) = drum_and_parts(&[crossing_wedge(), THROUGH_WALL]);
    let end = body
        .vertex_points()
        .find(|(_, p)| p.equals_exactly(Point3::new(0.0, -0.5, 1.5)))
        .map(|(v, _)| v)
        .expect("the wedge edge's far end");
    let edge = edge_between(&body, corners[0], end);
    let crossing = verdict_tied(
        &body,
        RecordTies {
            meetings: vec![crate::rest_facts::MeetingTie {
                edges: [top, edge],
                at,
                params: [param_of(&body, top, at), param_of(&body, edge, at)],
                part: crate::rest_facts::MeetingPart::Crossing,
            }],
            ..RecordTies::default()
        },
    );
    assert_crosses_the_wall_at_the_block(&crossing);
    let (body, corners, top) =
        drum_and_parts(&[resting_part(1.5 * core::f64::consts::PI), THROUGH_WALL]);
    let resting = verdict_tied(
        &body,
        RecordTies {
            on_edges: vec![(corners[0], top)],
            ..RecordTies::default()
        },
    );
    assert_crosses_the_wall_at_the_block(&resting);
}

/// A part whose edge runs along `y = −1`, `z = 1` from `x0` to `x1`, tangent
/// to the unit drum's top rim at `(0, −1, 1)`, its material between the
/// directions `b` and `c` off it.
fn tangent_part((x0, x1): (f64, f64), b: [f64; 3], c: [f64; 3]) -> Part {
    ([x0, -1.0, 1.0], [x1 - x0, 0.0, 0.0], b, c)
}

/// `part` moved `gap` off the drum, along `−y`.
fn off((o, a, b, c): Part, gap: f64) -> Part {
    ([o[0], o[1] - gap, o[2]], a, b, c)
}

/// The unit drum and `part` ([`tangent_part`]), with a decided record of the
/// top rim and the part's edge as tier 3′ reads it.
fn on_the_rim(part: Part) -> (Body<f64>, [crate::EdgeKey; 2], crate::census::SelfTies<f64>) {
    let (body, corners, top) = drum_and_parts(&[part]);
    let far = Point3::new(part.0[0] + part.1[0], part.0[1], part.0[2]);
    let end = body
        .vertex_points()
        .find(|&(v, p)| v != corners[0] && (p - far).norm() < 1e-13)
        .map(|(v, _)| v)
        .expect("the part edge's far end");
    let edge = edge_between(&body, corners[0], end);
    let records = decided(&[(crate::Cell::Edge(top), crate::Cell::Edge(edge))]);
    let read = crate::census::self_ties(&body, &records, false, band());
    (body, [top, edge], read)
}

/// `read`'s one meeting and its two ties, one each way along the tangent.
fn the_tangency(
    read: &crate::census::SelfTies<f64>,
) -> (
    crate::rest_facts::MeetingTie<f64>,
    [crate::TiedVertex<f64>; 2],
) {
    let [meeting] = read.ties.meetings.as_slice() else {
        panic!("one meeting tie: {read:?}");
    };
    let crate::rest_facts::MeetingPart::Tangent(ties) = meeting.part else {
        panic!("a tangent meeting: {read:?}");
    };
    (*meeting, ties)
}

const UP: [f64; 3] = [0.0, 0.0, 0.5];
const OUT: [f64; 3] = [0.0, -0.5, 0.5];

/// **A line tangent to a drum's rim, decided, is tied by how the two part
/// each way along it** (`tied_vertex::read_meeting`): the unit drum and a
/// wedge whose edge runs 0.3 one way from the touch and 0.7 the other. The
/// two ties leave the touch opposite ways along `x`; each names which end of
/// its piece leaves it, along the edge's parameter or against; the line
/// stands past the rim along `−y` by the rim's curvature, 1; and each is
/// read at its own arm, 0.3 and 0.7. Nothing refuses, and the sides are one
/// material. A square crossing on the same rim is tied as one.
#[test]
fn a_tangent_on_a_drums_rim_is_tied_by_its_parting_each_way() {
    let (body, [top, edge], read) = on_the_rim(tangent_part((-0.3, 0.7), UP, OUT));
    assert!(
        read.unread.is_empty() && read.sides.is_empty(),
        "the tangent ties, one material: {read:?}"
    );
    let (meeting, ties) = the_tangency(&read);
    assert!(
        (meeting.at - Point3::new(0.0, -1.0, 1.0)).norm() < 1e-9,
        "at the touch: {meeting:?}"
    );
    let mut ways: Vec<f64> = Vec::new();
    for tie in ties {
        let way = tie.ray().x;
        ways.push(way.round());
        assert!((way.abs() - 1.0).abs() < 1e-9, "along the line: {tie:?}");
        let toward_line = if tie.edges() == [top, edge] {
            -1.0
        } else {
            assert_eq!(tie.edges(), [edge, top], "the two edges: {tie:?}");
            1.0
        };
        assert!(
            (tie.parting() - geom_core::Vec3::new(0.0, toward_line, 0.0)).norm() < 1e-9,
            "the line off the rim by its curvature: {tie:?}"
        );
        let arm = tie.arm().length();
        let want = if way > 0.0 { 0.7 } else { 0.3 };
        assert!((arm - want).abs() < 1e-9, "its own arm: {tie:?}");
        for (e, from_start) in tie.edges().into_iter().zip(tie.from_start()) {
            let k = usize::from(meeting.edges[0] != e);
            let curve = body.edge(e).and_then(|e| e.certified()).expect("an edge");
            let up = curve.carrier().deriv(meeting.params[k]).dot(tie.ray()) > 0.0;
            assert_eq!(from_start, up, "along {e:?}'s parameter: {tie:?}");
        }
    }
    ways.sort_by(f64::total_cmp);
    assert_eq!(ways, [-1.0, 1.0], "one each way");

    let (body, corners, top) = drum_and_parts(&[crossing_wedge()]);
    let end = body
        .vertex_points()
        .find(|(_, p)| p.equals_exactly(Point3::new(0.0, -0.5, 1.5)))
        .map(|(v, _)| v)
        .expect("the wedge edge's far end");
    let edge = edge_between(&body, corners[0], end);
    let records = decided(&[(crate::Cell::Edge(top), crate::Cell::Edge(edge))]);
    let crossing = crate::census::self_ties(&body, &records, false, band());
    let [m] = crossing.ties.meetings.as_slice() else {
        panic!("the crossing is one meeting tie: {crossing:?}");
    };
    assert!(
        crossing.unread.is_empty()
            && matches!(m.part, crate::rest_facts::MeetingPart::Crossing)
            && (m.at - Point3::new(0.0, -1.0, 1.0)).norm() < 1e-9,
        "the crossing reads at (0, −1, 1): {crossing:?}"
    );
}

/// **A tangency that is not decided apart both ways is no parting**
/// (`tied_vertex::read_meeting`, `None`, which the gate refuses
/// `EdgeMeetingTangent`). The line's edge ends a short way `h` from the touch,
/// on one side of it or the other, and half a unit the other way: the rim is
/// `h²/2` off the line there. Where that sagitta is within the band's zero, or
/// in the band, nothing is read, however far the two part the other way. The
/// distance between the two edges' points at the touch counts against it: a
/// sagitta past the band by less than that is not read either. Red if one
/// way's arm is read for both, or if that distance is not counted.
///
/// The census's own reading of the two edges refuses most of these before
/// it, as not one meeting: over a stretch in the band beside the edge's end it
/// shows no single point. Nothing of them is ever a tie.
#[test]
fn a_tangency_undecided_one_way_is_no_parting() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let at = Point3::new(0.0, -1.0, 1.0);
    for (sagitta, gap, parts) in [
        (0.5 * zero, 0.0, false),
        (0.5 * (zero + escalate), 0.0, false),
        (escalate + 0.4 * zero, 0.8 * zero, false),
        (escalate + 0.4 * zero, 0.0, true),
        (escalate + 1.2 * zero, 0.8 * zero, true),
    ] {
        let h = (2.0 * sagitta).sqrt();
        for span in [(-0.5, h), (-h, 0.5)] {
            let (body, edges, read) = on_the_rim(off(tangent_part(span, UP, OUT), gap));
            let params = edges.map(|e| param_of(&body, e, at));
            let parting = crate::tied_vertex::read_meeting(&body, edges, params, band());
            let what = format!("{span:?}, {sagitta:e}, {gap:e} off");
            assert_eq!(parting.is_some(), parts, "{what}: {parting:?}");
            assert!(
                parts || (read.ties.meetings.is_empty() && !read.unread.is_empty()),
                "{what}: no tie: {read:?}"
            );
        }
    }
}

/// **A line tangent to a drum's rim is read as touching it there, and only
/// by its tie.** The unit drum and a wedge over the touch, asked of the
/// question directly over the ties tier 3′ read:
///
/// - as read: `Embedded`, the wedge off its touch's middle too, and standing
///   outside the wall's tangent plane, over it and under it;
/// - the tie granted with its parting unread, or with it turned over: not
///   `Embedded`. The question holds what it reads to the tie, so a wrong tie
///   is no certificate. At the gate's budget either is refused today,
///   `Uncertified` by the `Departure` arm at the touch, and is no false
///   `Crosses`. Here the two are asked within a small budget, which they run
///   out of and the tie as read does not.
#[test]
fn a_tangent_on_a_drums_rim_is_shared_by_its_parting() {
    use crate::rest_facts::MeetingPart;
    let under = [0.0, -0.5, -0.5];
    for (what, part) in [
        ("centred", tangent_wedge()),
        ("off the middle", tangent_part((-0.3, 0.7), UP, OUT)),
        ("outside", tangent_part((-0.5, 0.5), OUT, under)),
    ] {
        let (body, _, read) = on_the_rim(part);
        let got = verdict_tied(&body, read.ties);
        assert!(matches!(got, Embedding::Embedded), "{what}: {got:?}");
    }
    let (body, _, read) = on_the_rim(tangent_wedge());
    let (meeting, ties) = the_tangency(&read);
    let with = |part: MeetingPart<f64>| {
        verdict_within(
            &body,
            RecordTies {
                meetings: vec![crate::rest_facts::MeetingTie { part, ..meeting }],
                ..RecordTies::default()
            },
            crate::clearance::Budgets {
                max_cell_pairs: 600,
                ..GATE_BUDGETS
            },
        )
    };
    let read = with(meeting.part);
    assert!(matches!(read, Embedding::Embedded), "as read: {read:?}");
    let unread = with(MeetingPart::Crossing);
    assert!(
        !matches!(unread, Embedding::Embedded),
        "its parting unread: {unread:?}"
    );
    let over = with(MeetingPart::Tangent(ties.map(|t| crate::TiedVertex {
        parting: -t.parting,
        parting_dir: -t.parting_dir,
        ..t
    })));
    assert!(
        !matches!(over, Embedding::Embedded),
        "its parting turned over: {over:?}"
    );
}

/// **Each face of `of` takes a tangent meeting's two ties between the pieces
/// that leave the cut that way**: of the four faces at the meeting's two edges,
/// each ties one piece each way, which leaves the cut along the tie's
/// direction, at that way's arm, and parts from the other edge as the drum's
/// rim and the line do. `along` and `out` are where the line's `+x` and the
/// way out of the rim lie on this body; the line runs 0.3 one way and 0.7 the
/// other.
fn assert_ties_on_their_pieces(
    what: &str,
    of: &crate::Geometric<'_, f64>,
    along: geom_core::Vec3<f64>,
    out: geom_core::Vec3<f64>,
) {
    let mut tied = 0;
    for (face, boundary) in crate::clearance::gate_boundaries(of).expect("the faces lift") {
        let sides = boundary.tie_sides();
        if sides.is_empty() {
            continue;
        }
        tied += 1;
        let mut ways = Vec::new();
        for side in &sides {
            let up = side.ray.dot(along);
            let leaves = side.leaves.expect("the piece's end is at the cut");
            assert!(
                (leaves - 1.0).abs() < 1e-9 && (up.abs() - 1.0).abs() < 1e-9,
                "{what}, {face:?}: a piece leaves its tie's way: {side:?}"
            );
            let arm = if up > 0.0 { 0.7 } else { 0.3 };
            assert!(
                (side.arm - arm).abs() < 1e-9,
                "{what}, {face:?}: at its way's arm: {side:?}"
            );
            // The line stands past the rim, outward, by the rim's curvature.
            let from_here = if side.straight { -out } else { out };
            assert!(
                (side.parting - from_here).norm() < 1e-9,
                "{what}, {face:?}: parted from the other edge: {side:?}"
            );
            ways.push(up.round());
        }
        ways.sort_by(f64::total_cmp);
        assert_eq!(ways, [-1.0, 1.0], "{what}, {face:?}: one each way");
    }
    assert_eq!(tied, 4, "{what}: the two faces of each edge");
}

/// The two ways a line edge may run past its touch 0.3 one way and 0.7 the
/// other: its parameter with the rim's there, and against it.
const OFF_CENTRE: [(f64, f64); 2] = [(-0.3, 0.7), (0.7, -0.3)];

/// The drum and an off-centre wedge, the wedge's edge running as `span` says,
/// and its facts with the tangent tie kept.
fn off_centre(span: (f64, f64)) -> (Body<f64>, crate::Tier3Facts<f64>, [bool; 2]) {
    let (body, _, read) = on_the_rim(tangent_part(span, UP, OUT));
    let (_, ties) = the_tangency(&read);
    let from_start = ties[0].from_start();
    let mut facts = crate::Geometric::fixture(&body).facts().clone();
    facts.keep_record_ties(&body, read.ties, band());
    (body, facts, from_start)
}

/// **Each face takes a tangent meeting's two ties between the pieces that
/// leave the cut that way** (`clearance::boundary_of`,
/// [`assert_ties_on_their_pieces`]), the line running with the rim at the touch
/// and against it. Red if a tie names the piece on the cut's other side, or a
/// piece's other end, or takes the other way's arm.
#[test]
fn a_tangent_meetings_ties_name_the_pieces_that_leave_it_their_way() {
    let mut runs = Vec::new();
    for span in OFF_CENTRE {
        let (body, facts, from_start) = off_centre(span);
        runs.push(from_start[0] == from_start[1]);
        let of = crate::Geometric::new(&body, Arc::new(facts));
        let (x, out) = (
            geom_core::Vec3::unit_x(),
            geom_core::Vec3::new(0.0, -1.0, 0.0),
        );
        assert_ties_on_their_pieces(&format!("{span:?}"), &of, x, out);
    }
    runs.sort_unstable();
    assert_eq!(runs, [false, true], "with the rim, and against it");
}

/// **A part that goes into the drum at its touch is not passed by its
/// tangent tie.** The edge is tangent to the rim and ties, but the part's
/// material runs from it into the drum's, under the top and inside the wall:
/// tier 3′'s sides refuse, and the question, asked over the same tie, does
/// not answer `Embedded`.
#[test]
fn a_tangent_part_that_goes_into_the_drum_is_not_passed() {
    let into = [0.0, 0.5, -0.2];
    let (body, _, read) = on_the_rim(tangent_part((-0.5, 0.5), into, UP));
    the_tangency(&read);
    assert!(!read.sides.is_empty(), "the sides refuse: {read:?}");
    let got = verdict_tied(&body, read.ties);
    assert!(!matches!(got, Embedding::Embedded), "{got:?}");
}

/// The drum, a bar across its top rim, an arm from the bar round to the
/// wedge ([`tangent_wedge`]), and the wedge, united by `unite` ([`united`] at
/// that scalar). The union decides the touch at `(0, −1, 1)`, inside both
/// edges, and records it; the finish ties it by its parting, and the question
/// finds the one solid embedded beside it.
fn assert_a_drum_and_a_tangent_wedge_finish<T: geom_core::Decide + crate::AtRestPolicy>(
    unite: fn(&T::Finished, &T::Finished) -> T::Finished,
) {
    let finish =
        |body: Body<T>| crate::finish(crate::Built::of(body), tol()).expect("an operand finishes");
    let (o, a, b, c) = tangent_wedge();
    let wedge = crate::test_support_fixtures::mapped_cube::<T>(
        move |u, v, w| {
            let k = |i: usize| T::from_f64(o[i] + u * a[i] + v * b[i] + w * c[i]);
            Point3::new(k(0), k(1), k(2))
        },
        tol(),
    );
    let held = [
        block_at::<T>((0.8, 1.5), (-2.0, 0.3), (0.5, 1.2)),
        block_at::<T>((-0.15, 1.2), (-1.9, -1.3), (0.6, 1.7)),
        finish(wedge),
    ]
    .iter()
    .fold(
        finish(crate::test_support_fixtures::seamless_drum::<T>(
            1.0,
            1.0,
            tol(),
        )),
        |body, part| unite(&body, part),
    );
    let body: &Body<T> = &held;
    assert_eq!(body.solids().count(), 1, "one solid");
    let read = crate::census::self_ties(body, crate::FinishedBody::records(&held), false, band());
    assert!(
        read.unread.is_empty()
            && matches!(
                read.ties.meetings.as_slice(),
                [crate::rest_facts::MeetingTie {
                    part: crate::rest_facts::MeetingPart::Tangent(_),
                    ..
                }]
            ),
        "one tangent touch, tied: {read:?}"
    );
}

/// **A drum and a wedge that touch at a tangent point finish as one solid**
/// ([`assert_a_drum_and_a_tangent_wedge_finish`]).
#[test]
fn a_drum_and_a_wedge_tangent_to_its_rim_finish_as_one_solid() {
    assert_a_drum_and_a_tangent_wedge_finish::<f64>(united);
}

/// [`a_drum_and_a_wedge_tangent_to_its_rim_finish_as_one_solid`] at
/// `Interval`.
#[test]
fn a_drum_and_a_wedge_tangent_to_its_rim_finish_at_interval() {
    assert_a_drum_and_a_tangent_wedge_finish::<geom_core::Interval>(united);
}

/// **A tangent tie moves with its body** ([`crate::Tier3Facts::moved`]): the
/// drum and an off-centre wedge turned, and mirrored, the wedge's edge running
/// with the rim at the touch and against it. Each way's tie is on the pieces
/// that leave the cut that way on the image
/// ([`assert_ties_on_their_pieces`]), and the image, asked over the tie, is
/// `Embedded`. Red if a carry leaves a direction unturned, or a reflection
/// turns the parting over and not the two sides, or swaps the sides and not
/// which way each runs: the edge against the rim is what tells the last.
#[test]
fn a_tangent_tie_moves_with_its_body() {
    let axis = geom_core::Vec3::new(1.0, 2.0, 3.0);
    let through = Point3::new(0.2, 0.1, -0.3);
    let turn = geom_core::RigidMotion::rotation_about_axis(
        through,
        geom_core::UnitVec3::squared(axis),
        1.1,
    )
    .expect("a turn");
    let mirror = crate::Reflection::across(through, axis, tol()).expect("a mirror");
    for span in OFF_CENTRE {
        let (body, facts, _) = off_centre(span);
        let turned = crate::transform_rigid(&body, &turn).expect("the turn maps");
        let mirrored = crate::mirror::mirror_body(&body, &mirror, tol()).expect("the mirror maps");
        for (what, mut image, map, reflected) in [
            ("turned", turned, crate::Isometry::Proper(turn), false),
            (
                "mirrored",
                mirrored,
                crate::Isometry::Improper(mirror),
                true,
            ),
        ] {
            crate::finish::complete_in_place(&mut image, tol()).expect("the image completes");
            let affine = map.to_affine();
            let kept = facts
                .moved(&body, &affine, reflected)
                .expect("the facts move");
            let of = crate::Geometric::new(&image, Arc::new(kept));
            let on = |x, y| affine.transform_vec(geom_core::Vec3::new(x, y, 0.0));
            let what = format!("{what}, {span:?}");
            assert_ties_on_their_pieces(&what, &of, on(1.0, 0.0), on(0.0, -1.0));
            let (solid, _) = image.solids().next().expect("one solid");
            let faces = image.faces_of_solid(solid).expect("its faces");
            let got = embedded(&of, faces, band(), GATE_BUDGETS).verdict;
            assert!(matches!(got, Embedding::Embedded), "{what}: {got:?}");
        }
    }
}

/// A drum of radius `r` standing on the plane of the unit-high drum of radius
/// `low`'s top, beside it where `beside`, and else over it: their two rims in
/// `z = 1` are tangent at the angle
/// `phi` round the lower one, whose vertex is at the angle 0, and the upper
/// one's vertex is a quarter turn from the touch. One solid, the two rims,
/// and a decided record of them as tier 3′ reads it.
fn two_rims_of_one_plane(
    low: f64,
    r: f64,
    phi: f64,
    beside: bool,
) -> (Body<f64>, [crate::EdgeKey; 2], crate::census::SelfTies<f64>) {
    let drum = |r| crate::test_support_fixtures::seamless_drum::<f64>(r, 1.0, tol());
    let mut body = drum(low);
    let lower = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| (place(&body, crate::query::edge_ends(&body, e).0).z - 1.0).abs() < 1e-12)
        .expect("the lower drum's top rim");
    let quarter = phi + 0.5 * core::f64::consts::PI;
    let up = geom_core::UnitVec3::squared(geom_core::Vec3::unit_z());
    let turn =
        geom_core::RigidMotion::rotation_about_axis(Point3::origin(), up, quarter).expect("a turn");
    let (s, c) = phi.sin_cos();
    let off = if beside { low + r } else { low - r };
    let centre = geom_core::Vec3::new(off * c, off * s, 1.0);
    let shift = geom_core::RigidMotion::translation(centre).expect("a shift");
    let beside = crate::transform_rigid(&drum(r), &turn)
        .and_then(|b| crate::transform_rigid(&b, &shift))
        .expect("the drum moves");
    let start = beside
        .vertex_points()
        .map(|(_, p)| p)
        .find(|p| (p.z - 1.0).abs() < 1e-12)
        .expect("the upper drum's vertex in the plane");
    let v = graft_into_the_solid(&mut body, &beside, [start.x, start.y, start.z]);
    let upper = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| crate::query::edge_ends(&body, e).0 == v)
        .expect("the upper drum's rim");
    let records = decided(&[(crate::Cell::Edge(lower), crate::Cell::Edge(upper))]);
    let read = crate::census::self_ties(&body, &records, false, band());
    (body, [lower, upper], read)
}

/// **A tangent meeting that does not part both ways is refused by name**
/// (`UnreadTie::EdgeMeetingTangent`): two unit drums' rims of one plane,
/// tangent at an angle from the lower one's vertex over which they part by
/// 9.2 ε, in the band. The census reads one meeting, and one way along it is
/// not decided. Red if the refusal is of another kind.
#[test]
fn a_tangent_meeting_undecided_one_way_refuses_by_its_name() {
    // The rims' curvatures add to 2, so over an arc `h` they part by `h²`.
    let phi = (9.2 * band().zero()).sqrt();
    let (_, _, read) = two_rims_of_one_plane(1.0, 1.0, phi, true);
    assert!(
        read.ties.meetings.is_empty()
            && matches!(
                read.unread[..],
                [(_, _, crate::UnreadTie::EdgeMeetingTangent)]
            ),
        "{read:?}"
    );
}

/// **Two tangent rims of one plane tie, and the faces they bound are embedded
/// where they lie beside each other and not where one lies over the other**,
/// at radii 1 and 1, 0.3 and 3, 1 and 100, and 1 and 0.5. The drums' two faces in
/// `z = 1` touch at a point inside both rims. Beside each other they bend
/// apart there, and the cylinder one rim sweeps parts them
/// (`injective::rim_cylinder_read`), held to the meeting's two ties. Over each
/// other the rims part as decidedly, and the faces overlap: refused at the
/// touch, at once. Red if the tie is lost, or the cylinder's reading is not held
/// to it.
#[test]
fn two_tangent_rims_of_one_plane_tie_and_part_the_faces_beside_each_other() {
    for (low, r, phi, beside) in [
        (1.0, 1.0, 2.0, true),
        (0.3, 3.0, 2.0, true),
        (3.0, 0.3, 2.0, true),
        (1.0, 100.0, 0.3, true),
        (1.0, 0.5, 2.0, false),
        (0.5, 1.0, 2.0, false),
    ] {
        let (body, _, read) = two_rims_of_one_plane(low, r, phi, beside);
        let (_, ties) = the_tangency(&read);
        let of_r = if beside { 1.0 / r } else { -1.0 / r };
        let kappa = (1.0 / low + of_r).abs();
        for tie in ties {
            let parting = tie.parting().norm();
            assert!(
                (parting - kappa).abs() < 1e-9 * kappa,
                "{low}, {r}: bending apart: {tie:?}"
            );
        }
        if beside {
            assert!(
                read.unread.is_empty() && read.sides.is_empty(),
                "{low}, {r}: {read:?}"
            );
        }
        let got = verdict_tied(&body, read.ties);
        if beside {
            assert!(matches!(got, Embedding::Embedded), "{low}, {r}: {got:?}");
        } else {
            use crate::clearance::{EngineRefusal, SharedCell};
            let shared = match &got {
                Embedding::Refused(EngineRefusal::Uncertified { shared, .. }) => Some(*shared),
                Embedding::Refused(EngineRefusal::Sliver { near, .. }) => {
                    near.as_ref().map(|part| part.shared)
                }
                _ => None,
            };
            let at_the_touch = matches!(shared, Some(SharedCell::Vertex(_)));
            assert!(at_the_touch, "{low}, {r}: {got:?}");
        }
    }
}

/// **A circle cut on a cylinder face reads each piece by the rim's own
/// row over the piece's span**: the unit drum and [`crossing_wedge`],
/// the meeting of the wedge's edge and the top circle at `(0, −1, 1)` kept
/// as tier 3′ keeps a decided record's, lifted on the drum's wall. The
/// wall's boundary holds the top circle as two pieces (the bottom circle
/// and the wedge's edge are not cut there), each a coordinate line never
/// once round; the end they share is the row's chart point at the cut,
/// `(3π/2, 1)` up to whole turns, and each's other end is the whole rim's.
#[test]
fn a_cut_circles_pieces_on_a_cylinder_end_at_the_rows_value_at_the_cut() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point2};
    let at = Point3::new(0.0, -1.0, 1.0);
    let (body, corners, top) = drum_and_parts(&[crossing_wedge()]);
    let end = body
        .vertex_points()
        .find(|(_, p)| p.equals_exactly(Point3::new(0.0, -0.5, 1.5)))
        .map(|(v, _)| v)
        .expect("the wedge edge's far end");
    let edge = edge_between(&body, corners[0], end);
    let wall = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            body.face(f)
                .is_some_and(|f| matches!(f.surface(), Ok(geom::Surface::Cylinder { .. })))
        })
        .expect("the drum's wall");
    let ties = crate::clearance::PointTies::of_tied(
        &body,
        &RecordTies {
            meetings: vec![crate::rest_facts::MeetingTie {
                edges: [top, edge],
                at,
                params: [param_of(&body, top, at), param_of(&body, edge, at)],
                part: crate::rest_facts::MeetingPart::Crossing,
            }],
            ..RecordTies::default()
        },
    );
    let (_, whole, _) =
        crate::clearance::boundary_of(&body, wall, &crate::clearance::PointTies::of(&body))
            .expect("the wall lifts whole");
    let rim = whole
        .edges
        .iter()
        .find(|r| r.key == top)
        .expect("the top circle on the wall");
    let (_, cut, _) =
        crate::clearance::boundary_of(&body, wall, &ties).expect("the cut wall lifts");
    let pieces: Vec<_> = cut
        .edges
        .iter()
        .filter(|r| (slotmap::Key::data(&r.key).as_ffi() & u64::from(u32::MAX)) >= 1 << 31)
        .collect();
    assert_eq!(pieces.len(), 2, "the top circle in two pieces: {pieces:?}");
    assert!(
        cut.edges.iter().all(|r| r.key != top),
        "the whole top circle is gone: {cut:?}"
    );
    let use_of = |r: &crate::injective::Rim| -> [Point2<Interval>; 2] {
        let [u] = r.uses.as_slice() else {
            panic!("one use on the wall: {r:?}");
        };
        assert!(u.iso.is_some(), "a coordinate line: {r:?}");
        u.image.expect("its chart ends")
    };
    for piece in &pieces {
        let [u] = piece.uses.as_slice() else {
            panic!("one use on the wall: {piece:?}");
        };
        assert!(
            u.iso.is_some_and(|iso| !iso.full),
            "a piece is never once round: {piece:?}"
        );
    }
    let whole_ends = use_of(rim);
    let same = |a: Point2<Interval>, b: Point2<Interval>| {
        [a.x.lo(), a.x.hi(), a.y.lo(), a.y.hi()] == [b.x.lo(), b.x.hi(), b.y.lo(), b.y.hi()]
    };
    // The row's chart point at the cut, `(3π/2, 1)`, up to whole turns of
    // the angle: the lift may read the angle on any turn.
    let at_the_cut = |p: Point2<Interval>| {
        let turns = (p.x.lo() - 1.5 * core::f64::consts::PI) / core::f64::consts::TAU;
        (turns - turns.round()).abs() * core::f64::consts::TAU < 1e-9
            && (p.y.lo() - 1.0).abs() < 1e-9
    };
    for piece in &pieces {
        let ends = use_of(piece);
        assert!(
            ends.iter().filter(|&&e| at_the_cut(e)).count() == 1
                && ends
                    .iter()
                    .filter(|e| whole_ends.iter().any(|w| same(**e, *w)))
                    .count()
                    == 1,
            "a piece ends at the row's value at the cut and at the whole rim's end: \
             {ends:?} against {whole_ends:?}"
        );
    }
}

/// `held`'s body finished again with no record, beside `operands`.
fn without_records<T: geom_core::Decide + crate::AtRestPolicy>(
    held: &T::Finished,
    operands: &[T::Finished],
) -> Result<T::Finished, crate::NotFinished> {
    let body: &Body<T> = held;
    crate::finish::<T>(crate::Built::of(body.clone()).built_from(operands), tol())
}

/// Asserts that `held`, one solid holding a record, is refused as meeting
/// itself when finished again without it, beside its finished self as it
/// is alone, where every pair but those of its `off` faces off the tie is
/// asked.
fn assert_its_tie_is_not_carried<T: geom_core::Decide + crate::AtRestPolicy>(
    what: &str,
    held: &T::Finished,
    off: usize,
) {
    let body: &Body<T> = held;
    assert_eq!(body.solids().count(), 1, "{what}: one solid");
    let meets = |r: &Result<T::Finished, crate::NotFinished>| {
        r.as_ref().err().is_some_and(|e| {
            e.as_slice()
                .iter()
                .any(|f| matches!(f, crate::ValidationError::BoundaryMeetsItself { .. }))
        })
    };
    assert!(
        meets(&without_records::<T>(held, &[])),
        "{what}, alone: refused at the tie"
    );
    let again = || without_records::<T>(held, std::slice::from_ref(held));
    #[cfg(debug_assertions)]
    {
        use crate::test_support::{asking, pairs};
        let (beside, asked) = asking(again);
        assert!(
            meets(&beside),
            "{what}, beside its tied self: refused as it is alone"
        );
        assert_eq!(
            asked,
            pairs(body.faces().count()) - pairs(off),
            "{what}: the pairs of its {off} faces off the tie are carried, and no other"
        );
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = off;
        assert!(
            meets(&again()),
            "{what}, beside its tied self: refused as it is alone"
        );
    }
}

/// **What an operand answered beside a record tie is carried to no body
/// without it, and the rest is.** The apex of a four- and of a five-sided
/// pyramid tied inside the box's top face ([`apexes_at`]): at that many
/// sides the apex joins faces that share no edge, so tier 3 keeps each
/// side's run from it tied or not, and nothing but the tie tells the two
/// bodies apart.
///
/// - Finished again without its record it is refused, beside its tied self
///   as it is alone ([`assert_its_tie_is_not_carried`]). Red if a face
///   read under a tie is matched, or if a tied operand carries nothing.
/// - Finished again with it, it is asked whole, beside the operand with no
///   pyramid and beside its tied self. Red if a tied solid carries.
/// - A door cuts the pyramid off above its tip, so the box holds no record
///   of its own: the top, which the cut never met, is asked again, and the
///   other faces it left keep their pairs.
#[test]
fn an_answer_given_beside_a_tie_is_not_carried_to_a_body_without_it() {
    for n in [4, 5] {
        let [bare, held] = apexes_at::<f64>(n, &[0.5], united);
        assert_its_tie_is_not_carried::<f64>(
            &format!("{n} sides"),
            &held,
            // All but the top and the pyramid's sides.
            held.faces().count() - 1 - n,
        );
        #[cfg(debug_assertions)]
        if n == 4 {
            use crate::test_support::{asking, pairs};
            let every = pairs(held.faces().count());
            for (what, operand) in [("the untied operand", &bare), ("its tied self", &held)] {
                let built = crate::Built::of((*held).clone())
                    .recording(held.records().clone())
                    .built_from([operand]);
                let (r, asked) = asking(|| crate::finish(built, tol()));
                assert!(r.is_ok(), "tied, beside {what}: {r:?}");
                assert_eq!(asked, every, "tied, beside {what}: every pair asked");
            }
            let cutter = block((0.1, 0.85), (-1.2, 0.2), (0.05, 0.8));
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            let (cut, asked) = asking(|| match crate::subtract(&held, &cutter, tol()) {
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                Ok(BooleanResult::Body(r)) => r.body,
                other => panic!("the cut builds: {other:?}"),
            });
            let sizes: Vec<_> = cut
                .solids()
                .map(|(s, _)| cut.faces_of_solid(s).expect("a solid").len())
                .collect();
            // Joined body, pyramid's cut top on its bar, and the tip: its
            // record of the top is now between two solids.
            assert_eq!(sizes, [16, 6, 5], "the solids of the cut");
            let every: usize = sizes.iter().map(|&n| pairs(n)).sum();
            assert_eq!(
                every - asked,
                pairs(10) + 1,
                "the cut carries the pairs of the faces it left whole, but for the top's"
            );
        }
        let _ = bare;
    }
}

/// [`assert_its_tie_is_not_carried`] at `Interval`, the four-sided apex.
#[test]
fn an_answer_given_beside_a_tie_is_not_carried_at_interval() {
    let [_, held] = apexes_at::<geom_core::Interval>(4, &[0.5], united);
    let off = held.faces().count() - 5;
    assert_its_tie_is_not_carried::<geom_core::Interval>("4 sides, Interval", &held, off);
}

/// **A tie of two edges at a point inside both is no answer of a body
/// without it.** The unit cube and the part of [`crossing_parts`], joined
/// into one solid by a bracket clear of the crossing: one edge–edge record
/// at the point. Every corner of it joins three faces, and the question
/// names a meeting by a key no vertex holds, so no run the carry compares
/// differs between the body with the record and without. Red as
/// [`assert_its_tie_is_not_carried`] is.
#[test]
fn an_answer_given_beside_a_crossing_tie_is_not_carried_to_a_body_without_it() {
    let (o, a, b, c) = (
        [0.5, -0.3, 0.3],
        [0.0, 0.6, -0.6],
        [0.2, -0.2, -0.2],
        [-0.2, -0.2, -0.2],
    );
    let part = crate::test_support_fixtures::mapped_cube::<f64>(
        move |u, v, w| {
            let k = |i: usize| o[i] + u * a[i] + v * b[i] + w * c[i];
            Point3::new(k(0), k(1), k(2))
        },
        tol(),
    );
    let part = crate::finish(crate::Built::of(part), tol()).expect("the part finishes");
    let held = all_united(&[
        block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        block((-1.0, 0.1), (0.3, 0.6), (0.3, 0.6)),
        block((-1.1, -0.8), (-0.4, 0.7), (-0.4, 0.7)),
        block((-0.9, 0.5), (-0.33, -0.27), (-0.33, -0.27)),
        part,
    ]);
    let read = crate::census::self_ties(&held, held.records(), false, band());
    assert!(
        read.ties.meetings.len() == 1 && held.records().rows().len() == 1,
        "one record, a meeting inside both edges: {read:?}"
    );
    // The two sides of each edge read the tie.
    assert_its_tie_is_not_carried::<f64>("a crossing", &held, held.faces().count() - 4);
}

/// **Every kind of tie names its faces** (`RecordTies::faces_read`), each
/// kind alone, on a prism over a regular twelve-gon: a vertical edge has
/// the two walls at its corner, a top corner those two and the top, and
/// the corners used lie three apart, so no two cells named share a wall.
/// Red if a kind, or one of its cells, is left out.
#[test]
fn every_kind_of_tie_names_the_faces_that_read_it() {
    use crate::rest_facts::{MeetingPart, MeetingTie, SlitTie, SpanTie};
    use std::collections::BTreeSet;
    let corner = |k: u32| {
        let (s, c) = f64::to_radians(30.0 * f64::from(k)).sin_cos();
        (c, s)
    };
    let corners: Vec<_> = (0..12).map(corner).collect();
    let body = crate::test_support::prism::<f64>(&corners, 1.0, tol()).body;
    let at = |v: VertexKey| {
        body.vertex_points()
            .find(|&(w, _)| w == v)
            .map(|(_, p)| p)
            .expect("a live vertex")
    };
    let is = |p: Point3<f64>, k: u32| {
        let (x, y) = corner(k);
        (p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9
    };
    let top = |k: u32| {
        body.vertex_points()
            .find(|&(_, p)| is(p, k) && p.z > 0.5)
            .map(|(v, _)| v)
            .expect("a top corner")
    };
    let wall = |k: u32| {
        body.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (s, t) = crate::query::edge_ends(&body, e);
                is(at(s), k) && is(at(t), k)
            })
            .expect("a vertical edge")
    };
    // Read off the faces' own boundaries, not the edges' half-edges.
    let holding = |hold: &dyn Fn(&crate::live::FaceView<'_, f64>) -> bool| -> BTreeSet<_> {
        body.face_views()
            .filter(|f| hold(f))
            .map(|f| f.key())
            .collect()
    };
    let at_v = |v| holding(&|f| f.boundary().any(|m| m.vertex() == v));
    let on_e = |e| holding(&|f| f.edge_set().contains(&e));
    let (v, w, a, b) = (top(0), top(3), wall(6), wall(9));
    let floor = body
        .face_views()
        .find(|f| f.boundary().all(|m| at(m.vertex()).z < 0.5))
        .expect("the floor")
        .key();
    let none = RecordTies::<f64>::default;
    let origin = Point3::new(0.0, 0.0, 0.0);
    let union = |sets: &[BTreeSet<crate::FaceKey>]| sets.iter().flatten().copied().collect();
    let kinds: [(&str, RecordTies<f64>, BTreeSet<_>); 7] = [
        (
            "vertices",
            RecordTies {
                vertices: vec![[v, w]],
                ..none()
            },
            union(&[at_v(v), at_v(w)]),
        ),
        (
            "edges",
            RecordTies {
                edges: vec![vec![(a, false), (b, true)]],
                ..none()
            },
            union(&[on_e(a), on_e(b)]),
        ),
        (
            "on_edges",
            RecordTies {
                on_edges: vec![(v, a)],
                ..none()
            },
            union(&[at_v(v), on_e(a)]),
        ),
        (
            "on_faces",
            RecordTies {
                on_faces: vec![(v, floor)],
                ..none()
            },
            union(&[at_v(v), [floor].into()]),
        ),
        (
            "spans",
            RecordTies {
                spans: vec![SpanTie {
                    edges: [a, b],
                    ends: [v, w],
                }],
                ..none()
            },
            union(&[on_e(a), on_e(b), at_v(v), at_v(w)]),
        ),
        (
            "slits",
            RecordTies {
                slits: vec![SlitTie {
                    edge: a,
                    face: floor,
                    ends: [v, w].map(TiePoint::Vertex),
                }],
                ..none()
            },
            union(&[on_e(a), [floor].into(), at_v(v), at_v(w)]),
        ),
        (
            "meetings",
            RecordTies {
                meetings: vec![MeetingTie {
                    edges: [a, b],
                    at: origin,
                    params: [0.5, 0.5],
                    part: MeetingPart::Crossing,
                }],
                ..none()
            },
            union(&[on_e(a), on_e(b)]),
        ),
    ];
    assert!(none().faces_read(&body).is_empty(), "no tie, no face");
    let wrong: Vec<_> = kinds
        .iter()
        .map(|(kind, ties, faces)| (kind, ties.faces_read(&body), faces))
        .filter(|(_, read, faces)| read != *faces)
        .collect();
    assert!(wrong.is_empty(), "kind, read, expected: {wrong:?}");
}

/// **A tie names the faces at its vertex's point key too.** The question
/// reads two vertices on one key as one class with whatever a record ties
/// to either, so the faces at both read the tie. Red if the faces are
/// taken at the named vertex alone.
#[test]
fn a_tie_reaches_the_faces_on_its_vertexs_point_key() {
    let body = two_pinches();
    let [a, b] = at_pinch(&body, TOP);
    let [c, _] = at_pinch(&body, BOTTOM);
    let ties = RecordTies::<f64> {
        vertices: vec![[a, c]],
        ..RecordTies::default()
    };
    let read = ties.faces_read(&body);
    let at_b: Vec<_> = body
        .face_views()
        .filter(|f| f.boundary().any(|m| m.vertex() == b))
        .map(|f| f.key())
        .collect();
    assert!(
        at_b.len() >= 3 && at_b.iter().all(|f| read.contains(f)),
        "the faces at the key's other vertex: {at_b:?} in {read:?}"
    );
    assert!(
        read.len() < body.faces().count(),
        "not every face: {read:?}"
    );
}

/// **Two blocks meeting along edges of one plane, one solid**: the prism
/// over the loop `block` for `0 ≤ z ≤ 1`, and the one over `filler` for
/// `−1 ≤ z ≤ 0`, turned by `tilt` first, its shell grafted into the first's
/// solid. The points `met` of `block` are met by `filler`'s first ones, in
/// order, the corner second. A far point more than a tenth of a metre from the
/// one it answers is met short or past: the nearer the corner of the two
/// rests inside the other's edge. Returns the body and a record of each
/// meeting, of the vertices and of the edges between them, stated wherever
/// the filler's own lie.
fn a_filled_notch(
    block: &[(f64, f64)],
    met: &[(f64, f64)],
    filler: &[(f64, f64)],
    tilt: Option<&geom_core::RigidMotion<f64>>,
) -> (
    Body<f64>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    crate::ContactRecords,
) {
    let mut body = crate::test_support::prism_z::<f64>(block, 0.0, 1.0, tol()).body;
    let near = |body: &Body<f64>, at: (f64, f64)| {
        let off = |p: Point3<f64>| (p.x - at.0).hypot(p.y - at.1).hypot(p.z);
        body.vertex_points()
            .map(|(v, p)| (v, off(p)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(v, _)| v)
            .expect("a vertex")
    };
    let on_block: Vec<_> = met.iter().map(|&at| near(&body, at)).collect();
    // A prism's loop runs counter-clockwise; `filler` may be listed either way.
    let twice: f64 = (0..filler.len())
        .map(|i| (filler[i], filler[(i + 1) % filler.len()]))
        .map(|(p, q)| p.0 * q.1 - q.0 * p.1)
        .sum();
    let mut own = filler.to_vec();
    if twice < 0.0 {
        own.reverse();
    }
    let part = crate::test_support::prism_z::<f64>(&own, -1.0, 0.0, tol()).body;
    let part = match tilt {
        Some(m) => crate::transform::transform_rigid(&part, m).expect("it turns"),
        None => part,
    };
    let there: Vec<_> = part.vertex_points().collect();
    let on_part: Vec<Point3<f64>> = filler[..met.len()]
        .iter()
        .map(|&at| {
            let v = near(&part, at);
            there.iter().find(|(w, _)| *w == v).expect("live").1
        })
        .collect();
    let first = graft_into_the_solid(&mut body, &part, [on_part[1].x, on_part[1].y, on_part[1].z]);
    let on_part: Vec<VertexKey> = on_part
        .iter()
        .map(|at| {
            body.vertex_points()
                .filter(|(v, _)| !on_block.contains(v))
                .find(|(_, p)| p.equals_exactly(*at))
                .expect("grafted")
                .0
        })
        .collect();
    assert_eq!(on_part[1], first, "the corner");
    let point = |v: VertexKey| {
        let live = body.vertex_points().find(|&(w, _)| w == v);
        live.expect("live").1
    };
    let mut pairs: Vec<_> = on_block
        .iter()
        .zip(&on_part)
        .map(|(&a, &b)| {
            if (point(a) - point(b)).norm() < 0.1 {
                return (crate::Cell::Vertex(a), crate::Cell::Vertex(b));
            }
            let from_the_corner = |v: VertexKey| (point(v) - point(first)).norm();
            let (resting, on) = if from_the_corner(a) < from_the_corner(b) {
                (a, edge_between(&body, first, b))
            } else {
                (b, edge_between(&body, on_block[1], a))
            };
            (crate::Cell::Vertex(resting), crate::Cell::Edge(on))
        })
        .collect();
    for i in 0..met.len() - 1 {
        pairs.push((
            crate::Cell::Edge(edge_between(&body, on_block[i], on_block[i + 1])),
            crate::Cell::Edge(edge_between(&body, on_part[i], on_part[i + 1])),
        ));
    }
    (body, decided(&pairs))
}

/// The notched block's loop, its corner filled from `x = −1.3` on and up
/// to `(lean, 1)`: the last three points are the notch's.
fn notched(lean: f64) -> [(f64, f64); 6] {
    [
        (-1.3, -1.0),
        (1.7, -1.0),
        (1.7, 1.0),
        (lean, 1.0),
        (0.0, 0.0),
        (-1.3, 0.0),
    ]
}

/// The turn by `by` about the line through `at` along `axis`.
fn turn_about(
    axis: geom_core::UnitVec3<f64>,
    at: [f64; 3],
    by: f64,
) -> geom_core::RigidMotion<f64> {
    geom_core::RigidMotion::rotation_about_axis(Point3::from_array(at), axis, by).expect("a turn")
}

/// `body` in a general pose.
fn turned(body: &Body<f64>) -> Body<f64> {
    let z = turn_about(geom_core::UnitVec3::exact_z(), [0.1, 0.2, 0.3], 0.7);
    let x = turn_about(geom_core::UnitVec3::exact_x(), [0.3, 0.1, 0.0], 1.4);
    let once = crate::transform::transform_rigid(body, &z).expect("it moves");
    crate::transform::transform_rigid(&once, &x).expect("it moves")
}

/// **What the gate makes of `body` over `records`**: whether the ties the
/// census reads of them refuse, by a record unread or its sides; and the
/// question over the ties it kept, asked whichever they do, within `pairs`
/// cell pairs.
fn told_over(
    body: &Body<f64>,
    pairs: usize,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: &crate::ContactRecords,
) -> (bool, Embedding) {
    let read = crate::census::self_ties(body, records, false, band());
    let refused = !(read.unread.is_empty() && read.sides.is_empty());
    let budgets = crate::clearance::Budgets {
        max_cell_pairs: pairs,
        ..GATE_BUDGETS
    };
    (refused, verdict_within(body, read.ties, budgets))
}

/// **A notch's corner filled by a face in the notched face's plane is
/// embedded, the two meeting along both the corner's edges**: at a right
/// angle, leaning either way and in a general pose, the meetings recorded.
/// The filler moved over the notched face is not, whatever its records say:
/// along one edge, along the other, at the corner alone, turned through the
/// face about either edge, by 3ε, 30ε and `1e4ε`; nor laid on the face from
/// the same two edges. There the records' sides refuse too, so the gate
/// never asks; the question is asked here all the same.
///
/// Red where two faces are parted only by what holds both their edges
/// (`injective::parted_edge_by_edge`), or where that reads two tied edges
/// as one without asking where each lies: the corner over by 30ε is then
/// embedded.
#[test]
fn a_corner_filled_in_the_faces_plane_is_shared_along_both_its_edges_and_only_there() {
    let quadrant = |[a, c, b]: [(f64, f64); 3]| vec![a, c, b, (-1.3, 1.0)];
    for lean in [0.0, 0.4, -0.4, 1.0, -1.0] {
        let block = notched(lean);
        let fills = quadrant([(lean, 1.0), (0.0, 0.0), (-1.3, 0.0)]);
        let (body, records) = a_filled_notch(&block, &block[3..], &fills, None);
        for (body, pose) in [(turned(&body), "turned"), (body, "as built")] {
            let (refused, got) = told_over(&body, GATE_BUDGETS.max_cell_pairs, &records);
            assert!(
                !refused && matches!(got, Embedding::Embedded),
                "lean {lean}, {pose}: {refused} {got:?}"
            );
        }
    }
    let exact = [(0.0, 1.0), (0.0, 0.0), (-1.3, 0.0)];
    /// What a filler moved over the face is called, its loop and its tilt.
    type Moved = (String, Vec<(f64, f64)>, Option<geom_core::RigidMotion<f64>>);
    let mut over: Vec<Moved> = Vec::new();
    for by in [3.0, 30.0, 1e4] {
        let d = by * tol().eps();
        let rows = [
            ("the upright edge", [(d, 1.0), (d, 0.0), (-1.3, 0.0)]),
            (
                "the upright edge's far end",
                [(d, 1.0), (0.0, 0.0), (-1.3, 0.0)],
            ),
            ("the flat edge", [(0.0, 1.0), (0.0, -d), (-1.3, -d)]),
            ("the corner alone", [(0.0, 1.0), (d, -d), (-1.3, 0.0)]),
        ];
        for (what, met) in rows {
            over.push((format!("over {what} by {by}ε"), quadrant(met), None));
        }
        for (what, axis) in [
            ("flat", geom_core::UnitVec3::exact_x()),
            ("upright", geom_core::UnitVec3::exact_y()),
        ] {
            let through = turn_about(axis, [0.0; 3], d);
            over.push((
                format!("through the face about the {what} edge by {by}ε"),
                quadrant(exact),
                Some(through),
            ));
        }
    }
    let laid = [(-1.3, -0.5), (0.7, -0.5), (0.7, 1.0)];
    over.push((
        "laid on the face".to_owned(),
        exact.into_iter().chain(laid).collect(),
        None,
    ));
    let block = notched(0.0);
    for (what, filler, tilt) in over {
        let (body, records) = a_filled_notch(&block, &block[3..], &filler, tilt.as_ref());
        for (body, pose) in [(turned(&body), "turned"), (body, "as built")] {
            let (refused, got) = told_over(&body, 4096, &records);
            assert!(refused, "{what}, {pose}: the records' sides refuse it");
            assert!(
                !matches!(got, Embedding::Embedded),
                "{what}, {pose}: the question embeds it"
            );
        }
    }
}

/// **A filler tied along part of the notch's edge is embedded, and moved
/// over the notched face it is refused by the span's own reading**: its
/// upright edge half the notch's and half as long again, so that the shorter
/// edge's end rests inside the longer, at rest and in a general pose. Over
/// the face at that end by 1.1ε, the first offset past the band, by 3ε, 30ε
/// and `1e4ε`, the census keeps no span ([`crate::census::self_ties`]), and
/// the question over the ties it kept does not embed the body.
///
/// The question decides nothing at that end: both faces' boundaries hold the
/// resting vertex's own point there (`injective::near_one_edge`), and the two
/// faces in the plane are parted whatever the offset. Red where the census
/// keeps a span whose end lies off the other edge. The longer filler over by
/// 1.1ε is then embedded by the question, and at the other offsets another
/// pair of the body's faces refuses.
#[test]
fn a_filler_tied_along_part_of_a_notchs_edge_is_held_there_by_the_span() {
    let block = notched(0.0);
    for long in [0.5, 1.5_f64] {
        for by in [0.0, 1.1, 3.0, 30.0, 1e4] {
            let over = by * tol().eps() * long.max(1.0);
            let filler = [(over, long), (0.0, 0.0), (-1.3, 0.0), (-1.3, 1.0)];
            let (body, records) = a_filled_notch(&block, &block[3..], &filler, None);
            for (body, pose) in [(turned(&body), "turned"), (body, "as built")] {
                let what = format!("{long} m along, over by {by}ε, {pose}");
                let spans = crate::census::self_ties(&body, &records, false, band())
                    .ties
                    .spans;
                assert_eq!(
                    spans.len(),
                    usize::from(by == 0.0),
                    "{what}: the spans kept"
                );
                let (refused, got) = told_over(&body, 4096, &records);
                assert_eq!(refused, by != 0.0, "{what}: the records refuse it");
                assert_eq!(
                    matches!(got, Embedding::Embedded),
                    by == 0.0,
                    "{what}: the question, {got:?}"
                );
            }
        }
    }
}

/// **A union that fills a notch's corner in its face's plane finishes**,
/// in either order: a block with a notch in its lower face, and one laid
/// against that face beside the notch and over it, past the notch's far
/// corner, one edge of it tied whole and the other over a part of the
/// second block's. At rest and in a general pose. Red where the question
/// parts the two faces only by what holds both their edges.
#[test]
fn a_union_filling_a_notchs_corner_in_its_faces_plane_finishes() {
    let prism = |points: &[(f64, f64)], z: (f64, f64)| {
        crate::test_support::prism_z::<f64>(points, z.0, z.1, tol()).body
    };
    for lean in [0.0, 0.3] {
        let mut notched = notched(lean).to_vec();
        notched[0].0 = -3.0;
        notched.extend([(-1.3, 1.0), (-3.0, 1.0)]);
        let block = prism(&notched, (0.0, 1.0));
        let past = [(0.0, 0.0), (1.5 * lean, 1.5), (-2.4, 1.5), (-2.4, 0.0)];
        let filler = prism(&past, (-1.0, 0.0));
        for posed in [false, true] {
            let [a, b] = [&block, &filler].map(|b| {
                let b = if posed { turned(b) } else { b.clone() };
                crate::finish(crate::Built::of(b), tol()).expect("an operand finishes")
            });
            for (a, b) in [(&a, &b), (&b, &a)] {
                let whole = united(a, b);
                assert_eq!(whole.solids().count(), 1, "one solid");
            }
        }
    }
}
