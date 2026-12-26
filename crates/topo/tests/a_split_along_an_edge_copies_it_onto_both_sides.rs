//! **A split along an edge whose faces leave to opposite sides copies it
//! onto both, and a record citing it lands on each.**
//!
//! The unit cube cut along the diagonal plane `x = y`, through its two
//! vertical edges there: each edge's two faces leave to opposite sides,
//! so one side keeps it and the join mints a copy of it on the other
//! (`SplitNaming::edge_copies`). The lineage holds each edge by itself
//! and its copy, one on each side.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::{Cell, Cited, Cites, Contact, ContactRecords, SplitPart, split};

/// **A record citing both vertical edges in the plane lands on each
/// side**, on the edge one side keeps and the copy the other holds,
/// unread. Red where the lineage holds each edge by itself alone: the
/// record lands on the side that keeps the edges alone; and where the
/// copies are stated nowhere, the split refuses them
/// `FinishDesync::CellUnstated`.
#[test]
fn a_record_citing_an_edge_in_the_plane_lands_on_each_side() {
    let tol = Tol::witness();
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let mut body = topo::Body::<f64>::new();
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        Point3::new,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    let cube = finished("the unit cube", body, tol);
    let at = |x: f64, y: f64| {
        let p = Point3::new(x, y, 0.0);
        let q = Point3::new(x, y, 1.0);
        cube.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (a, b) = cube.edge_vertices(e).unwrap();
                let [a, b] =
                    [a, b].map(|v| cube.get_point(cube.get_vertex(v).unwrap().point).unwrap());
                (a.distance(p) < 1e-12 && b.distance(q) < 1e-12)
                    || (a.distance(q) < 1e-12 && b.distance(p) < 1e-12)
            })
            .unwrap_or_else(|| panic!("the vertical edge at ({x}, {y})"))
    };
    let (near, far) = (at(0.0, 0.0), at(1.0, 1.0));
    let record: ContactRecords = [Cited::new(
        Contact::new(&cube, Cell::Edge(near), Cell::Edge(far)).unwrap(),
        Cites::decided(0),
    )]
    .into_iter()
    .collect();
    let plane =
        topo::test_support::split_plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, -1.0, 0.0), tol);
    let r = split(&cube, &plane, tol).unwrap();
    let lineage = r.lineage();
    let band = geom_core::Band::linear(tol).unwrap();
    for (what, side) in [("above", &r.above), ("below", &r.below)] {
        let SplitPart::Body(body) = side else {
            panic!("{what}: a side is empty");
        };
        for edge in [near, far] {
            let held: Vec<Cell> = lineage
                .images(Cell::Edge(edge))
                .into_iter()
                .filter(|&c| matches!(c, Cell::Edge(e) if body.get_edge(e).is_some()))
                .collect();
            assert_eq!(held.len(), 1, "{what}: one image of {edge:?}, {held:?}");
        }
        let carried = record
            .carried_through(0, &lineage, body, band, Some(topo::RegionLane::certified()))
            .unwrap_or_else(|e| panic!("{what}: the carry refuses {e:?}"));
        assert_eq!(carried.len(), 1, "{what}: the record lands once");
    }
}

/// **A split along a straight pinch leaves each side holding a record of
/// it, whether or not the operand held one.** Two unit bricks meeting along
/// the line `x = y = 1`, split by `x = y` through that line. With the
/// union's records kept, the pinch's record rides the split onto each side,
/// citing the operand's (Ev, `[ev]` PR 9330), and the split decides nothing
/// of it again. With them given up, nobody decided the pinch; the cut parts
/// the material round both edges, so each side's gate reads the two against
/// each other and records the touch as its own decision. Either way each
/// side passes the census on its records. Red where a side holds the pinch
/// unrecorded, or where the split cites itself for a touch the operand's
/// record states.
#[test]
fn a_split_along_a_pinch_leaves_each_side_its_record_kept_or_given_up() {
    let tol = Tol::witness();
    let at_rest = |b| topo::finish(b, tol).unwrap();
    let brick = |x, y| {
        at_rest(topo::Built::of(topo::test_support::brick::<f64>(
            x,
            y,
            (0.0, 1.0),
            tol,
        )))
    };
    let (a, b) = (brick((0.0, 1.0), (0.0, 1.0)), brick((1.0, 2.0), (1.0, 2.0)));
    let topo::BooleanResult::Body(pinch) = topo::union(&a, &b, tol).unwrap() else {
        panic!("the union is empty");
    };
    let kept = pinch.body;
    assert!(
        !topo::FinishedBody::records(&kept).is_empty(),
        "the union records its pinch"
    );
    let bare = at_rest(topo::Built::of(topo::FinishedBody::into_body(kept.clone())));
    let plane =
        topo::test_support::split_plane(Point3::new(1.0, 1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), tol);
    for (what, operand, decides) in [
        ("records kept", &kept, false),
        ("records given up", &bare, true),
    ] {
        let r = split(operand, &plane, tol).unwrap();
        for (at, side, part) in [(0, "above", r.above), (1, "below", r.below)] {
            let SplitPart::Body(body) = part else {
                panic!("{what}, {side}: a side is empty");
            };
            assert_eq!(
                topo::validate_geometric(&*body, tol),
                Ok(()),
                "{what}, {side}: tier 3"
            );
            let census =
                topo::validate_pseudomanifold(&*body, topo::FinishedBody::records(&body), tol);
            assert_eq!(census, Ok(()), "{what}, {side}: tier 3′ on its records");
            assert_eq!(body.bar(), topo::Bar::Tier3Prime, "{what}, {side}");
            let read = &r.made[at];
            assert_eq!(read.unread, vec![], "{what}, {side}: every pair is read");
            assert_eq!(!read.rows.is_empty(), decides, "{what}, {side}: {read:?}");
        }
    }
}

/// **A plane grazing a drum's two circles states what it made of them.**
/// The seamless drum (radius 0.5, height 1) split by `y = 0.5`, tangent
/// to its wall along a ruling: a convex graze, so the plane cuts nothing
/// and the drum lands whole on one side. Each circle is split at its
/// tangency and joined whole again on that side. The split's lineage
/// states each circle divided into its pieces, with the tangency vertex
/// the cut decided between them, which a join killed and no section face
/// holds. Red where the uncut split drops its edge pieces, or where an
/// edge division names only vertices on a section face: the split then
/// refuses the vertex the join killed, `FinishDesync::CellUnstated`.
#[test]
fn a_graze_states_each_circle_divided_at_its_tangency() {
    let tol = Tol::witness();
    let drum = topo::test_support::finished(
        "the drum",
        topo::test_support::seamless_drum::<f64>(0.5, 1.0, tol),
        tol,
    );
    let circles: Vec<topo::EdgeKey> = drum.edges().map(|(e, _)| e).collect();
    assert_eq!(circles.len(), 2, "the drum's two circles");
    let plane =
        topo::test_support::split_plane(Point3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 1.0, 0.0), tol);
    let r = split(&drum, &plane, tol).unwrap();
    let held: Vec<&str> = [("above", &r.above), ("below", &r.below)]
        .into_iter()
        .filter(|(_, p)| matches!(p, SplitPart::Body(_)))
        .map(|(w, _)| w)
        .collect();
    assert_eq!(held, ["below"], "the drum lands whole below");
    let lineage = r.lineage();
    for e in circles {
        match lineage.fate(Cell::Edge(e)) {
            topo::Fate::Divided(d) => {
                assert!(
                    d.pieces.len() >= 2,
                    "circle {e:?}: its pieces {:?}",
                    d.pieces
                );
                assert!(
                    d.minted.iter().any(|c| matches!(c, Cell::Vertex(_))),
                    "circle {e:?}: the tangency vertex between its pieces, {d:?}"
                );
            }
            other => panic!("circle {e:?}: divided at its tangency, got {other:?}"),
        }
    }
}
