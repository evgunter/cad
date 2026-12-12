//! **A figure-eight hole cut through its pinch leaves each lobe on its
//! own side.** A plate drilled through by a figure-eight, one loop through
//! the origin twice, its lobes the squares `[-1, 0]²` and `[0, 1]²`, cut
//! through the pinch: by the split along the plane `x + y = 0`, and by a
//! subtract and an intersect with a prism whose face lies on `x + y = 0`
//! or on `x = 0`, where the lobes' walls lie on the tool's face. Each side
//! keeps one lobe, merged into its face's outer loop: every one of these
//! divisions runs through the pinch vertex and identifies it, so no ring
//! is left a bystander touching the division. It pins the identified
//! case `chord_join::paths_rung`'s premise rests on. A ring crossed at
//! its vertices, the division divided there or refusing in the band, is
//! `a_ring_crossed_at_its_vertices_is_divided_or_refused`. Each Boolean's
//! result passes the census on its own records, the two edges it leaves
//! on the pinch line recorded edge–edge (Ev, PR 5967 decision 2), as
//! the census infers no record from shared bounds. That record is not
//! the parting's (`boolean::slit::part_riders`): the pin holds with the
//! parting's record withheld, so it pins the Boolean's other record of
//! the pair.
//!
//! The plate is built raw (`drill_hole`, described, finished holding the
//! records of its pinch, [`pinch`]): the public doors refuse its subtract
//! (`LineWedges` overlap at the pinch line). The split carries those
//! records to its sides, and the census passes each on its own.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{
    FaceGeometry, describe_as_intersections, drill_hole, finished, identity_map, plane_every_face,
    prism_ops, prism_z, split_plane,
};
use geom_core::{Point3, Tol, Vec3};
use topo::{
    Body, Cell, EdgeKey, SplitPart, VertexKey, intersect, split, subtract, validate_pseudomanifold,
};

fn figure_eight_plate(tol: Tol) -> topo::AtRestBody<f64> {
    let pt = identity_map::<f64>;
    let mut body = Body::<f64>::new();
    let ops = prism_ops(
        &mut body,
        &[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)],
        (0.0, 1.0),
        pt,
        FaceGeometry::Declined,
        tol,
    );
    let entry = ops.sides[0].he_plus;
    let lobes = [
        (0.0, 0.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    let rim: Vec<_> = lobes.iter().map(|&(x, y)| pt(x, y, 1.0)).collect();
    let drops: Vec<_> = lobes.iter().map(|&(x, y)| pt(x, y, 0.0)).collect();
    drill_hole(&mut body, entry, ops.bottom.face, &rim, &drops, tol);
    plane_every_face(&mut body, tol);
    describe_as_intersections(&mut body, tol);
    let records = topo::test_support::records(&body, pinch(&body));
    topo::finish(topo::Built::of(body).recording(records), tol)
        .unwrap_or_else(|e| panic!("the figure-eight plate is not a finished body: {e}"))
}

/// **The plate's touches along its pinch**: the hole's loop runs through
/// the pinch line twice, so the plate holds two vertices at each end of
/// it and two edges along it, each pair one touch.
fn pinch(body: &Body<f64>) -> [(Cell, Cell); 3] {
    let at = |z: f64| -> [VertexKey; 2] {
        let found: Vec<_> = body
            .vertex_points()
            .filter(|(_, p)| p.x == 0.0 && p.y == 0.0 && p.z == z)
            .map(|(v, _)| v)
            .collect();
        found
            .try_into()
            .unwrap_or_else(|f| panic!("two vertices at (0, 0, {z}), not {f:?}"))
    };
    let (top, bottom) = (at(1.0), at(0.0));
    let along: Vec<EdgeKey> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b].iter().any(|v| top.contains(v)) && [a, b].iter().any(|v| bottom.contains(v))
        })
        .collect();
    let [e, f] = along[..] else {
        panic!("two edges along the pinch line, not {along:?}");
    };
    [
        (Cell::Vertex(top[0]), Cell::Vertex(top[1])),
        (Cell::Vertex(bottom[0]), Cell::Vertex(bottom[1])),
        (Cell::Edge(e), Cell::Edge(f)),
    ]
}

/// `body` keeps the lobe at `kept` (a far corner of one lobe) and not
/// the one at `gone`, and no face of it has a ring.
fn holds_one_lobe(what: &str, body: &Body<f64>, kept: (f64, f64), gone: (f64, f64)) {
    let at = |c: (f64, f64)| body.vertex_points().any(|(_, p)| p.x == c.0 && p.y == c.1);
    assert!(
        at(kept) && !at(gone),
        "{what}: the lobe at {kept:?} is kept and the one at {gone:?} is not"
    );
    assert!(
        body.faces().all(|(_, f)| f.rings.is_empty()),
        "{what}: the lobe is merged into its face's outer loop, no ring is left"
    );
}

#[test]
fn a_figure_eight_hole_cut_through_its_pinch_keeps_each_lobe_on_its_side() {
    let tol = Tol::witness();
    let plate = figure_eight_plate(tol);
    let (up, down) = ((1.0, 1.0), (-1.0, -1.0));

    let plane = split_plane(Point3::new(0.0, 0.0, 0.5), Vec3::new(1.0, 1.0, 0.0), tol);
    let r = split(&plate, &plane, tol).unwrap();
    for (what, side, kept, gone) in [("above", r.above, up, down), ("below", r.below, down, up)] {
        let SplitPart::Body(body) = side else {
            panic!("split {what}: a side is empty");
        };
        holds_one_lobe(&format!("split {what}"), &body, kept, gone);
    }

    let tool = |what, profile: &[(f64, f64)]| {
        finished(what, prism_z::<f64>(profile, -1.0, 2.0, tol).body, tol)
    };
    let diagonal = tool(
        "the diagonal prism",
        &[(-4.0, 4.0), (4.0, -4.0), (4.0, 4.0)],
    );
    let upright = tool(
        "the x = 0 prism",
        &[(0.0, -4.0), (4.0, -4.0), (4.0, 4.0), (0.0, 4.0)],
    );
    for (what, r, kept, gone) in [
        (
            "subtract x + y = 0",
            subtract(&plate, &diagonal, tol),
            down,
            up,
        ),
        (
            "intersect x + y = 0",
            intersect(&plate, &diagonal, tol),
            up,
            down,
        ),
        ("subtract x = 0", subtract(&plate, &upright, tol), down, up),
        (
            "intersect x = 0",
            intersect(&plate, &upright, tol),
            up,
            down,
        ),
    ] {
        let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let r = r.body().unwrap_or_else(|| panic!("{what}: empty"));
        let body = &r.body;
        assert_eq!(
            topo::test_support::unrecorded_shared_segments(body, r.contacts().edge_edge()),
            Vec::<[topo::EdgeKey; 2]>::new(),
            "{what}: lines on one segment no record holds"
        );
        assert_eq!(
            validate_pseudomanifold(body, r.contacts(), tol),
            Ok(()),
            "{what}: the census passes on its records"
        );
        holds_one_lobe(what, body, kept, gone);
    }
}

/// **The census passes on each side of the split through the pinch, on
/// the side's records.** The plate's records ride the split by its
/// lineage: the side `x + y ≤ 0`, which keeps the plate's two pinch
/// vertices at each end and its two edges along the line, holds all three
/// records and passes. The side `x + y ≥ 0` holds the split's copies of
/// those cells; the vertex copies take their records, and the edge copies
/// do not: the split's lineage states no fate for an edge in the plane it
/// copies onto the other side, so the plate's edge–edge record has no
/// image there, and the census refuses the pair
/// (`work/cleavetail/the-split-keeps-an-in-plane-edge-it-doubles-at-a-dead-key.md`,
/// `design: true`). Pinned red at every ε on that refusal. With the plate
/// finished bare the below side's census refuses first, its pinch
/// unrecorded, which is not the pinned stop.
#[test]
fn the_census_passes_on_each_split_sides_records() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::EVERY_ROW,
        "the figure-eight plate split through its pinch",
        &[
            "split above: the census passes on the side's records",
            "UnrecordedContact { contact: EdgeEdgeOverlap",
            "witness: \"(0.0, 0.0, 0.5)\"",
        ],
        the_census_passes_on_each_split_sides_records_row,
    );
}

/// The row [`the_census_passes_on_each_split_sides_records`] runs, under
/// its pin: the below side first, so the pin holds it passing.
fn the_census_passes_on_each_split_sides_records_row() {
    let tol = Tol::witness();
    let plane = split_plane(Point3::new(0.0, 0.0, 0.5), Vec3::new(1.0, 1.0, 0.0), tol);
    let r = split(&figure_eight_plate(tol), &plane, tol).unwrap();
    for (what, side, records) in [("below", r.below, 3), ("above", r.above, 2)] {
        let SplitPart::Body(body) = side else {
            panic!("split {what}: a side is empty");
        };
        assert_eq!(
            validate_pseudomanifold(&body, topo::FinishedBody::records(&body), tol),
            Ok(()),
            "split {what}: the census passes on the side's records"
        );
        assert_eq!(
            topo::FinishedBody::records(&body).len(),
            records,
            "split {what}: the plate's records carried onto it"
        );
    }
}
