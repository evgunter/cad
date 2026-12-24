//! **The junction verdict at the public doors.** A blend support is its
//! stored surface record: two consecutive links of a chain lie on one
//! support pair when their four supports are two records, and on two
//! otherwise (`battery::SupportPairs`). Each row here is a finished body
//! on which reading the verdict the other way, or not at all, changes
//! what `fillet_edges` and `chamfer_edges` answer:
//!
//! - a band crossing a curved record's period cut inside a mixed or open
//!   chain carries on over it as one face;
//! - a tangent junction on two support pairs has its bands read, so
//!   supports that crease there refuse in predicate 4;
//! - a closed rim on one support pair across its period cuts carves as
//!   one band.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::blend::{BlendError, UnbuiltEnd, chamfer_edges, fillet_edges};
use sweep::test_support::{
    at_rest, brick, cylinder_of_arcs_at, extruded, realized, slot_on_a_post, stadium_on_a_post,
};
use topo::boolean::BooleanOp;
use topo::{Body, EdgeKey, VertexKey};

fn t() -> Tol {
    Tol::witness()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn at(b: &Body<f64>, v: VertexKey) -> Point3<f64> {
    topo::readback::vertex_point(b, v).expect("a live vertex")
}

/// The edges whose two ends both lie at height `z` and satisfy `keep`.
fn edges_at(
    b: &Body<f64>,
    z: f64,
    keep: &dyn Fn(Point3<f64>, Point3<f64>) -> bool,
) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (u, v) = b.edge_vertices(e).expect("a live edge");
            let (p, q) = (at(b, u), at(b, v));
            near(p.z, z) && near(q.z, z) && keep(p, q)
        })
        .collect()
}

/// Both verbs' answers to blending `edges` at size `r`: the birth
/// records' band rows, each band's covered edges sorted.
#[allow(clippy::type_complexity)]
fn both(
    b: &Body<f64>,
    edges: &[EdgeKey],
    r: f64,
) -> [(&'static str, Result<Vec<Vec<EdgeKey>>, BlendError>); 2] {
    let fin = at_rest(b, t());
    let bands = |naming: sweep::blend::BlendNaming| {
        let mut rows: Vec<Vec<EdgeKey>> = naming
            .bands
            .into_iter()
            .map(|(_, mut covered)| {
                covered.sort_unstable();
                covered
            })
            .collect();
        rows.sort_unstable();
        rows
    };
    [
        (
            "fillet",
            fillet_edges(&fin, edges, r, t())
                .map(|out| bands(out.naming))
                .map_err(|e| e.error),
        ),
        (
            "chamfer",
            chamfer_edges(&fin, edges, r, t())
                .map(|out| bands(out.naming))
                .map_err(|e| e.error),
        ),
    ]
}

/// **A band crossing a period cut inside a mixed or open chain carries
/// on over it as one face.** The slot and the stadium on a round post
/// carry the post's period cut at `(1, 0, 1)` inside their top rims:
/// the open run of lines and arcs, the slot's whole top loop and the
/// stadium's whole closed rim each build under both verbs with one band
/// face over the post's two arcs, the cut's two links
/// (`band_mixed_chain_across_a_cut` holds them to their closed forms). A
/// cylinder less a wedge through its axis over its `0` cut keeps its cuts
/// at `±2π/3` inside its remaining top arc, and builds under one band
/// face too; less a slot off the axis there, it refuses its end face.
#[test]
fn a_band_crossing_a_period_cut_carries_on_as_one_face() {
    let cut = |p: Point3<f64>| near(p.x, 1.0) && near(p.y, 0.0) && near(p.z, 1.0);
    let across = |b: &Body<f64>, edges: &[EdgeKey]| -> Vec<EdgeKey> {
        let mut arcs: Vec<EdgeKey> = edges
            .iter()
            .copied()
            .filter(|&e| {
                let (u, v) = b.edge_vertices(e).expect("a live edge");
                cut(at(b, u)) || cut(at(b, v))
            })
            .collect();
        arcs.sort_unstable();
        arcs
    };
    let slot = slot_on_a_post(t());
    let whole = edges_at(&slot, 1.0, &|_, _| true);
    let run = edges_at(&slot, 1.0, &|p, q| !(near(p.x, -3.0) && near(q.x, -3.0)));
    assert!(run.len() < whole.len(), "the run leaves the far end out");
    let stadium = stadium_on_a_post(t());
    let rim = edges_at(&stadium, 1.0, &|_, _| true);
    for (label, body, edges) in [
        ("slot run", &slot, &run),
        ("slot top loop", &slot, &whole),
        ("stadium closed rim", &stadium, &rim),
    ] {
        let arcs = across(body, edges);
        assert_eq!(
            arcs.len(),
            2,
            "{label}: the post's two arcs meet at the cut"
        );
        for (verb, got) in both(body, edges, 0.1) {
            match got {
                Ok(bands) => assert_eq!(
                    bands,
                    std::slice::from_ref(&arcs),
                    "{label} {verb}: one band face over the two arcs at the cut"
                ),
                Err(e) => panic!("{label} {verb}: the band crosses the cut, got {e:?}"),
            }
        }
    }

    let post = cylinder_of_arcs_at(3, 1.0, Point2::new(0.0, 0.0), 0.0, 1.0, t());
    let on_circle = |p: Point3<f64>, q: Point3<f64>| {
        near(p.x * p.x + p.y * p.y, 1.0) && near(q.x * q.x + q.y * q.y, 1.0)
    };
    // A wedge out of the post's upper half, its walls through the axis,
    // which cut the band off.
    let slice = extruded(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.5)),
        vec![ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(2.0, -0.5),
            Point2::new(2.0, 0.5),
        ])],
        2.0,
        t(),
    );
    let sliced = realized(BooleanOp::Subtract, &post, &slice, t());
    let mut arcs = edges_at(&sliced, 1.0, &on_circle);
    arcs.sort_unstable();
    assert_eq!(arcs.len(), 3, "the wedge leaves the cuts at ±2π/3");
    for (verb, got) in both(&sliced, &arcs, 0.1) {
        assert_eq!(
            got.unwrap_or_else(|e| panic!("sliced {verb}: builds, got {e:?}")),
            std::slice::from_ref(&arcs),
            "sliced {verb}: one band face over the three arcs"
        );
    }
    // A slot across the rim, whose walls do not hold the axis.
    let notch: Body<f64> = brick((0.5, 2.0), (-0.2, 0.2), (0.5, 1.5), t());
    let notched = realized(BooleanOp::Subtract, &post, &notch, t());
    let arcs = edges_at(&notched, 1.0, &on_circle);
    for (verb, got) in both(&notched, &arcs, 0.1) {
        assert!(
            matches!(
                &got,
                Err(BlendError::UnbuiltEnd(UnbuiltEnd::ObliqueEndFace { .. }))
            ),
            "notched {verb}: the end face is off the axis, got {got:?}"
        );
    }
}

/// **A tangent junction on two support pairs has its bands read.** A box
/// whose front wall is vertical for `x < 0` and, past a sloped prism
/// united on for `x > 0`, leans out: the front top rim runs straight
/// through `(0, 0, 2)` from the vertical wall's link onto the slope's,
/// two support pairs sharing the top. The two bands share no section
/// there, so predicate 4's band reading refuses under both verbs before
/// any door reads the vertex.
#[test]
fn creasing_supports_at_a_two_pair_junction_refuse_in_predicate_four() {
    let block: Body<f64> = brick((-1.0, 1.0), (0.0, 2.0), (0.0, 2.0), t());
    let wedge = extruded(
        SketchPlane::yz(),
        vec![ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(0.0, 2.0),
            Point2::new(-1.0, 0.0),
        ])],
        1.0,
        t(),
    );
    let body = realized(BooleanOp::Union, &block, &wedge, t());
    let front = edges_at(&body, 2.0, &|p, q| near(p.y, 0.0) && near(q.y, 0.0));
    assert_eq!(front.len(), 2, "the front top rim is two links");
    for (verb, got) in both(&body, &front, 0.1) {
        assert!(
            matches!(
                &got,
                Err(BlendError::UnsupportedChain { detail, .. })
                    if *detail == "the supports crease at a junction, so its two bands share no section"
            ),
            "{verb}: the bands share no section at the junction, got {got:?}"
        );
    }
}

/// **A closed rim on one support pair across its period cuts carves
/// whole.** The three-arc cylinder's top rim is three links on the top
/// and three faces of one wall record: one support pair at every
/// junction, so it is the closed rim's one band, not a mixed rim.
#[test]
fn a_rim_on_one_support_pair_across_its_period_cuts_carves_whole() {
    let post = cylinder_of_arcs_at(3, 1.0, Point2::new(0.0, 0.0), 0.0, 1.0, t());
    let rim = edges_at(&post, 1.0, &|_, _| true);
    assert_eq!(rim.len(), 3, "three arcs");
    let fin = at_rest(&post, t());
    let f = fillet_edges(&fin, &rim, 0.1, t()).expect("the fillet carves the rim");
    let c = chamfer_edges(&fin, &rim, 0.1, t()).expect("the chamfer carves the rim");
    for (verb, naming) in [("fillet", &f.naming), ("chamfer", &c.naming)] {
        let rec = naming;
        assert_eq!(rec.bands.len(), 1, "{verb}: one band over the whole rim");
        assert!(rec.blends.is_empty(), "{verb}: no band per link");
    }
}

/// **Predicate 4 reads no bands across a period cut.** Its tangency
/// reading and its band reading decide under one name,
/// `sweep::blend::BlendDecision::ChainG1`, so the battery's samples under that name count
/// one per junction plus one per junction whose bands it reads. The
/// three-arc cylinder's top rim crosses its three period cuts on one
/// support pair: three junctions, three samples. (The band reading on
/// two pairs is held by
/// [`creasing_supports_at_a_two_pair_junction_refuse_in_predicate_four`].)
#[cfg(feature = "probe")]
#[test]
fn predicate_four_reads_no_bands_across_a_period_cut() {
    use geom_core::k_stats::{self, Probe};
    use sweep::blend::{BlendKind, BlendRequest, run_battery_for};
    use sweep::test_support::{arc_polygon, prism_at};
    let band = geom_core::Band::linear(t()).expect("the witness band");
    let verts = arc_polygon(3, 1.0, Point2::new(0.0, 0.0))
        .into_iter()
        .map(|(p, b)| (Point2::new(Probe(p.x), Probe(p.y)), Probe(b)))
        .collect();
    let post: Body<Probe> = prism_at(verts, Probe(0.0), Probe(1.0), t());
    let rim: Vec<EdgeKey> = post
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (u, v) = post.edge_vertices(e).expect("a live edge");
            [u, v].into_iter().all(|v| {
                let p = topo::readback::vertex_point(&post, v).expect("a live vertex");
                near(p.z.0, 1.0)
            })
        })
        .collect();
    assert_eq!(rim.len(), 3, "three arcs");
    for kind in [BlendKind::Fillet, BlendKind::Chamfer] {
        let req = BlendRequest {
            body: &post,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(rim.clone()),
            size: geom_core::Size::fixture(Probe(0.1)),
        };
        k_stats::start_recording();
        let verdict = run_battery_for(&req, band, kind).expect("the battery passes");
        let samples = k_stats::take_samples()
            .iter()
            .filter(|s| s.predicate == sweep::blend::BlendDecision::ChainG1.erased())
            .count();
        let junctions: usize = verdict.chains.iter().map(|c| c.junctions.len()).sum();
        assert_eq!(junctions, 3, "{kind:?}: the rim crosses three cuts");
        assert_eq!(
            samples, junctions,
            "{kind:?}: one tangency reading each, no band reading"
        );
    }
}
