//! **A vertex through a declared seat reads the seat's two faces as one
//! wall.** A bolt standing on a plate, one body of two solids whose seat
//! is a recorded face–face contact, is cut and met by blocks through the
//! seat: each face holds its piece's material on its own side, so a
//! vertex of a block crossing both is read once, each face's crossing
//! minted at it, and every operation runs on the whole body, the seat's
//! record carried (`vtxfac::Wall`).
//!
//! - **Built**: the seat cut by a post, a pin, a bead, an over, a cap or a
//!   collar keeps both pieces, and the seat's record where both still meet over
//!   it; a post, a bead, an over, a cap or a collar met with the seat is
//!   two pieces on the seat; a bead on the bolt alone unites with it and
//!   leaves the plate a piece of its own; a cap over the whole seat
//!   unites the pieces into one solid with no seat left. Each holds tier
//!   3 and 3′, its solids, faces, volume and material the op's, no shell
//!   holding both faces of a carried record, at rest and turned; and a
//!   crossing vertex's edges are In the seat on both sides.
//! - **A bridged union touches itself**: a post, a bead, a ledge, a slab,
//!   an over or a collar joining the bolt and the plate leaves them lying on each
//!   other over the rest of the seat inside one shell, `TouchesItself`
//!   naming the record.
//! - **A cut by the seat reads it as material**: the bolt and the plate
//!   fused on the seat's record, then an ordinary cut
//!   (`crates/topo/README.md`, `[topo.cut-material]`), so every
//!   block cut by the seat is the block less both pieces, the cut by
//!   each piece in turn, and a block inside their material is cut away
//!   whole.
//! - **Still read twice**: with no record, a vertex piercing both faces
//!   refuses `VertexReadTwice` in every op; so, with the record, does a
//!   vertex that only touches the seat, pairs on it, crosses it with an
//!   edge in it, or holds a face on it, wherever the seat's pieces are
//!   kept.
//! - **Refused at the carry**: a seat met with or united with a tool that
//!   carries records of its own refuses `CarryRefused`
//!   (`work/seal/a-declared-wall-is-read-only-by-a-vertex-crossing-it.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::meeting::{Pose, posed_boxes, poses};
use geom_core::{Band, Point3, Tol};
use std::collections::BTreeMap;
use topo::{
    AtRestBody, BooleanBody, BooleanError, BooleanOp, BooleanResult, ContactRecords, FaceKey,
    Operand, SectorRead, SideCode, SolidContainment, SolidKey,
};

fn t() -> Tol {
    Tol::witness()
}

/// The bolt `[-0.2, 0.2]² × [0.2, 1.2]` standing on the plate
/// `[-1, 1]² × [0, 0.2]`, one body of two solids, posed, holding its
/// seat's record: one face–face record, the bolt's foot and the plate's
/// top. `bare` is the same body holding none.
struct Seat {
    body: AtRestBody<f64>,
    bare: AtRestBody<f64>,
    records: ContactRecords,
    pose: Pose,
}

/// `body` finished again holding `records`, which its gate confirms.
fn holding(body: &AtRestBody<f64>, records: &ContactRecords) -> AtRestBody<f64> {
    topo::finish(
        topo::Built::of(body.clone().into_body()).recording(records.clone()),
        t(),
    )
    .unwrap_or_else(|e| panic!("the body holds its census's records: {e}"))
}

/// An operand: the seat, or a named block.
enum Shape<'a> {
    Seat,
    Block(&'static str, &'a AtRestBody<f64>),
}

impl Seat {
    fn at(pose: Pose) -> Self {
        let bare = posed_boxes(
            "a bolt on a plate",
            &[
                [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)],
                [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)],
            ],
            &pose,
            t(),
        );
        let records = Self::recorded(&bare);
        assert!(
            records.len() == 1 && records.face_face().count() == 1,
            "the premise, {}: the seat is one face–face record: {records:?}",
            pose.label
        );
        Self {
            body: holding(&bare, &records),
            bare,
            records,
            pose,
        }
    }

    /// The seat's two faces.
    fn faces(&self) -> [FaceKey; 2] {
        let (x, y) = self.records.face_face().next().unwrap();
        [x, y]
    }

    fn block(&self, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
        posed_boxes("a block", &[[x, y, z]], &self.pose, t())
    }

    /// The prism over the triangle `profile` in `(y, z)`, counter-
    /// clockwise, from `x = -0.1` to `0.1`.
    fn prism(&self, profile: &[(f64, f64)]) -> AtRestBody<f64> {
        let mut body = topo::Body::<f64>::new();
        common::prism_ops(
            &mut body,
            profile,
            (-0.1, 0.1),
            |x, y, z| self.pose.at([z, x, y]),
            common::FaceGeometry::Certified,
            t(),
        );
        common::describe_as_intersections(&mut body, t());
        common::finished("a prism", body, t())
    }

    /// Records each solid of `body` its own group, as the census at a
    /// `⊔`'s door does.
    fn recorded(body: &AtRestBody<f64>) -> ContactRecords {
        let groups: BTreeMap<SolidKey, u32> = body.solids().map(|(s, _)| s).zip(0..).collect();
        let recorded = topo::record_at_rest(
            body,
            &ContactRecords::default(),
            |records| {
                topo::validate_pseudomanifold(body, records, t())
                    .err()
                    .unwrap_or_default()
            },
            &|s| groups.get(&s).copied(),
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band"),
        );
        assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
        recorded.records
    }

    /// `x op y`, the seat holding its record where it is an operand and
    /// `carried`, else none.
    fn run(
        &self,
        op: BooleanOp,
        [x, y]: [&Shape<'_>; 2],
        carried: bool,
    ) -> Result<BooleanResult<f64>, BooleanError> {
        let [x, y] = [x, y].map(|s| match (s, carried) {
            (Shape::Seat, false) => &self.bare,
            _ => self.body_of(s),
        });
        topo::boolean_op_with(op, x, y, topo::SweepStrategy::Realized, t())
    }

    fn body_of<'b>(&'b self, s: &Shape<'b>) -> &'b AtRestBody<f64> {
        match *s {
            Shape::Seat => &self.body,
            Shape::Block(_, b) => b,
        }
    }

    fn label(&self, op: BooleanOp, [x, y]: [&Shape<'_>; 2]) -> String {
        let name = |s: &Shape<'_>| match *s {
            Shape::Seat => "seat",
            Shape::Block(name, _) => name,
        };
        let sign = match op {
            BooleanOp::Union => "∪",
            BooleanOp::Subtract => "−",
            BooleanOp::Intersect => "∩",
        };
        format!("{} {sign} {}, {}", name(x), name(y), self.pose.label)
    }
}

fn volume(b: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(b, t(), topo::test_support::pinned_resolution(t()))
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume
}

fn inside(b: &AtRestBody<f64>, q: Point3<f64>) -> Option<bool> {
    match topo::point_in_solid(b, q, Band::linear(t()).unwrap(), t()).ok()? {
        SolidContainment::In => Some(true),
        SolidContainment::Out => Some(false),
        SolidContainment::OnBoundary => None,
    }
}

/// The blocks the rows read, in the seat's frame.
struct Blocks {
    /// Through the seat inside the bolt's foot.
    post: AtRestBody<f64>,
    /// Through the plate's bottom and the seat, up into the bolt.
    pin: AtRestBody<f64>,
    /// Through the seat across the bolt's side.
    bead: AtRestBody<f64>,
    /// Against the bolt alone, above the seat.
    side: AtRestBody<f64>,
    /// Flush on the bolt's side, sunk into the plate.
    ledge: AtRestBody<f64>,
    /// Through the seat and out past the bolt and the plate, crossing
    /// the bolt's foot by a face alone.
    slab: AtRestBody<f64>,
    /// Over the whole of the bolt's foot, sunk into the plate.
    cap: AtRestBody<f64>,
    /// Over the bolt's foot corner `(0.2, 0.2)`, through the seat.
    over: AtRestBody<f64>,
    /// Beside that corner, an edge through it: the edge's vertex on the
    /// seat pairs with the corner and pierces the plate's top.
    corner: AtRestBody<f64>,
    /// A ridge inside the bolt, its apex edge lying in the seat.
    ridge: AtRestBody<f64>,
    /// The same ridge mirrored into the plate.
    down: AtRestBody<f64>,
    /// A block inside the bolt, its bottom face on the seat.
    above: AtRestBody<f64>,
    /// A block inside the plate, its top face on the seat.
    below: AtRestBody<f64>,
    /// A prism whose edge lies in the seat with material above and below
    /// it: its vertices cross the seat with an edge on both faces.
    blade: AtRestBody<f64>,
    /// A ring round the bolt's foot, `[-0.4, 0.4]² × [0.1, 0.4]` less
    /// `[-0.15, 0.15]²`: its inner edges cross the seat inside the foot.
    collar: AtRestBody<f64>,
    /// A post of two blocks touching at `x = 0`, its own seat recorded.
    split: AtRestBody<f64>,
}

impl Blocks {
    fn of(seat: &Seat) -> Self {
        Self {
            post: seat.block((-0.1, 0.1), (-0.1, 0.1), (0.1, 0.4)),
            pin: seat.block((-0.1, 0.1), (-0.1, 0.1), (-0.5, 0.5)),
            bead: seat.block((0.15, 0.35), (-0.1, 0.1), (0.1, 0.4)),
            side: seat.block((0.15, 0.35), (-0.1, 0.1), (0.6, 0.8)),
            ledge: seat.block((0.2, 0.5), (-0.5, 0.5), (0.1, 0.4)),
            slab: seat.block((-0.1, 2.0), (-2.0, 2.0), (0.1, 0.4)),
            cap: seat.block((-0.5, 0.5), (-0.5, 0.5), (0.1, 0.4)),
            over: seat.block((0.1, 0.5), (0.1, 0.5), (0.1, 0.4)),
            corner: seat.block((0.2, 0.5), (0.2, 0.5), (0.1, 0.4)),
            ridge: seat.prism(&[(0.1, 0.35), (-0.1, 0.35), (0.0, 0.2)]),
            down: seat.prism(&[(-0.1, 0.05), (0.1, 0.05), (0.0, 0.2)]),
            above: seat.block((-0.1, 0.1), (-0.1, 0.1), (0.2, 0.4)),
            below: seat.block((-0.1, 0.1), (-0.1, 0.1), (0.0, 0.2)),
            blade: seat.prism(&[(0.0, 0.2), (0.1, 0.4), (-0.1, 0.05)]),
            collar: {
                let outer = seat.block((-0.4, 0.4), (-0.4, 0.4), (0.1, 0.4));
                let hole = seat.block((-0.15, 0.15), (-0.15, 0.15), (0.0, 0.5));
                match topo::subtract(&outer, &hole, t()) {
                    Ok(BooleanResult::Body(r)) => r.body,
                    other => panic!("the collar builds: {:?}", other.map(|_| ())),
                }
            },
            split: {
                let split = posed_boxes(
                    "a split post",
                    &[
                        [(-0.1, 0.0), (-0.1, 0.1), (0.1, 0.4)],
                        [(0.0, 0.1), (-0.1, 0.1), (0.1, 0.4)],
                    ],
                    &seat.pose,
                    t(),
                );
                holding(&split, &Seat::recorded(&split))
            },
        }
    }
}

/// The poses each row reads: at rest, and turned in general.
fn two_poses() -> [Pose; 2] {
    let mut all = poses().into_iter();
    let rest = all.next().unwrap();
    let turned = all.find(|p| p.label == "turned").unwrap();
    [rest, turned]
}

/// **A built result is sound and is the op's**: its solids and faces,
/// tier 3 and 3′ under its records, its volume, the material at a point
/// it holds and one it does not, the seat's record carried or gone, and
/// no shell holding both faces of a carried face–face record (two
/// pieces held apart lying on each other inside one shell, which tier 3′
/// does not read).
#[allow(clippy::too_many_arguments)]
fn sound(
    what: &str,
    seat: &Seat,
    r: &BooleanBody<f64>,
    (solids, faces, want): (usize, usize, f64),
    carried: bool,
    [held, not]: [[f64; 3]; 2],
) {
    assert_eq!(r.body.solids().count(), solids, "{what}: its solids");
    assert_eq!(r.body.faces().count(), faces, "{what}: its faces");
    assert_eq!(
        topo::validate_geometric(&r.body, t()),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(
        topo::validate_pseudomanifold(&r.body, r.contacts(), t()),
        Ok(()),
        "{what}: tier 3′ under its records"
    );
    let v = volume(&r.body);
    assert!((v - want).abs() < 1e-9, "{what}: volume {v}, want {want}");
    assert_eq!(
        r.contacts().face_face().count(),
        usize::from(carried),
        "{what}: the seat's record {}: {:?}",
        if carried {
            "carried"
        } else {
            "gone with a face"
        },
        r.contacts()
    );
    let shell = |f| r.body.get_face(f).map(|d| d.shell);
    for (x, y) in r.contacts().face_face() {
        assert_ne!(
            shell(x),
            shell(y),
            "{what}: one shell holds both faces of the record {x:?}, {y:?}"
        );
    }
    assert_eq!(
        inside(&r.body, seat.pose.at(held)),
        Some(true),
        "{what}: holds {held:?}"
    );
    assert_eq!(
        inside(&r.body, seat.pose.at(not)),
        Some(false),
        "{what}: does not hold {not:?}"
    );
}

/// The op's body, or a panic naming what it gave.
fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> BooleanBody<f64> {
    match r {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("{what}: builds, got {:?}", other.map(|_| ())),
    }
}

/// **Each cut and meet of the seat by a block through it builds**, both
/// pieces kept and the seat's record carried where both still meet over
/// it, at rest and turned ([`sound`]). Red where a vertex through both
/// faces refuses `VertexReadTwice`, as it did while no reader took the
/// record, or where a result is not the op's, the shape the result gate
/// refuses included (`cap − seat`, built without it, is one solid of 11
/// faces whose one shell holds both faces of the seat).
#[test]
fn a_cut_or_meet_through_a_seat_builds_on_the_whole_body() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let b = Blocks::of(&seat);
        let s = Shape::Seat;
        let post = Shape::Block("post", &b.post);
        let pin = Shape::Block("pin", &b.pin);
        let bead = Shape::Block("bead", &b.bead);
        let cap = Shape::Block("cap", &b.cap);
        let over = Shape::Block("over", &b.over);
        let collar = Shape::Block("collar", &b.collar);
        // The op, its operands, the result's solids, faces and volume,
        // whether the seat's record is carried, and a point the result
        // holds and one it does not, in the seat's frame.
        type Row<'a> = (
            BooleanOp,
            [&'a Shape<'a>; 2],
            (usize, usize, f64),
            bool,
            [[f64; 3]; 2],
        );
        let rows: [Row<'_>; 15] = [
            (
                BooleanOp::Subtract,
                [&s, &collar],
                (2, 27, 0.891),
                true,
                [[0.0, 0.0, 0.15], [0.3, 0.0, 0.15]],
            ),
            (
                BooleanOp::Subtract,
                [&s, &post],
                (2, 22, 0.948),
                true,
                [[0.5, 0.5, 0.1], [0.0, 0.0, 0.15]],
            ),
            (
                BooleanOp::Subtract,
                [&s, &pin],
                (2, 21, 0.94),
                true,
                [[0.0, 0.0, 0.6], [0.0, 0.0, 0.05]],
            ),
            (
                BooleanOp::Subtract,
                [&s, &bead],
                (2, 21, 0.954),
                true,
                [[0.1, 0.0, 0.3], [0.25, 0.0, 0.15]],
            ),
            (
                BooleanOp::Subtract,
                [&s, &cap],
                (2, 17, 0.828),
                false,
                [[0.0, 0.0, 0.6], [0.0, 0.0, 0.3]],
            ),
            (
                BooleanOp::Subtract,
                [&s, &over],
                (2, 20, 0.942),
                true,
                [[0.0, 0.0, 0.3], [0.15, 0.15, 0.3]],
            ),
            (
                BooleanOp::Intersect,
                [&post, &s],
                (2, 12, 0.012),
                true,
                [[0.0, 0.0, 0.3], [0.0, 0.0, 0.05]],
            ),
            (
                BooleanOp::Intersect,
                [&s, &post],
                (2, 12, 0.012),
                true,
                [[0.0, 0.0, 0.15], [0.0, 0.0, 0.45]],
            ),
            (
                BooleanOp::Intersect,
                [&bead, &s],
                (2, 12, 0.006),
                true,
                [[0.25, 0.0, 0.15], [0.3, 0.0, 0.3]],
            ),
            (
                BooleanOp::Intersect,
                [&cap, &s],
                (2, 12, 0.132),
                true,
                [[0.0, 0.0, 0.3], [0.4, 0.0, 0.3]],
            ),
            (
                BooleanOp::Intersect,
                [&over, &s],
                (2, 12, 0.018),
                true,
                [[0.15, 0.15, 0.3], [0.3, 0.3, 0.3]],
            ),
            (
                BooleanOp::Intersect,
                [&s, &over],
                (2, 12, 0.018),
                true,
                [[0.3, 0.3, 0.15], [0.3, 0.3, 0.3]],
            ),
            (
                BooleanOp::Intersect,
                [&collar, &s],
                (2, 20, 0.069),
                true,
                [[0.3, 0.0, 0.15], [0.0, 0.0, 0.15]],
            ),
            (
                BooleanOp::Intersect,
                [&s, &collar],
                (2, 20, 0.069),
                true,
                [[0.17, 0.0, 0.3], [0.0, 0.0, 0.3]],
            ),
            (
                BooleanOp::Union,
                [&s, &cap],
                (1, 16, 1.128),
                false,
                [[0.4, 0.0, 0.3], [0.6, 0.0, 0.6]],
            ),
        ];
        for (op, operands, measures, carried, points) in rows {
            let what = seat.label(op, operands);
            let r = built(&what, seat.run(op, operands, true));
            sound(&what, &seat, &r, measures, carried, points);
        }
    }
}

/// **A crossing vertex's edges are In the seat on both sides**: each
/// face holds its piece's material on its own side, so the post's edges
/// through the seat, the result's only pierce, are In above and below
/// it, as each face reads one side (`vtxfac::gathered`). Red where the
/// wall's classes are dropped, are one face's alone, or take Out where
/// the faces part.
#[test]
fn a_wall_vertexs_edges_are_in_the_seat_on_both_sides() {
    let seat = Seat::at(Pose::rest());
    let b = Blocks::of(&seat);
    let s = Shape::Seat;
    let post = Shape::Block("post", &b.post);
    for (op, operands, operand) in [
        (BooleanOp::Subtract, [&s, &post], Operand::B),
        (BooleanOp::Intersect, [&s, &post], Operand::B),
        (BooleanOp::Intersect, [&post, &s], Operand::A),
    ] {
        let what = seat.label(op, operands);
        let r = built(&what, seat.run(op, operands, true));
        let classes = &r.naming.edge_classes;
        assert!(!classes.is_empty(), "{what}: the post's edges are classed");
        for c in classes {
            assert_eq!(c.operand, operand, "{what}: the post's edge {c:?}");
            assert_eq!(c.class, SideCode::In, "{what}: In the seat, {c:?}");
        }
        let mut sides: Vec<_> = classes
            .iter()
            .map(|c| (c.edge(&r.naming), c.starts))
            .collect();
        sides.sort();
        sides.dedup();
        assert_eq!(
            sides.len(),
            8,
            "{what}: both sides of each post edge through the seat: {classes:?}"
        );
        // The seat's record lands on edges the op minted along one line
        // on each of its faces: a run, not a meeting at a point, so no
        // landing cites the door's decision of one.
        let ee = r.contacts().edge_edge().count();
        let points: Vec<_> = r
            .contacts()
            .rows()
            .iter()
            .filter(|row| {
                row.cites.iter().any(|c| {
                    matches!(c, topo::Backing::Decided(k)
                        if r.coincidences[usize::try_from(k).unwrap()].site
                            == topo::DecisionSite::MintedEdgesMeet)
                })
            })
            .collect();
        assert!(
            ee > 0 && points.is_empty(),
            "{what}: the edges the seat's record lands on run along each other ({ee} \
             edge–edge records), and none cites a meeting at a point: {points:?}"
        );
    }
}

/// **A bead on one piece unites with it; a block joining both pieces
/// touches itself.** A bead against the bolt alone leaves the plate a
/// piece of its own and the seat a record between them. A post, a bead,
/// a ledge, a slab, an over or a collar joining the bolt and the plate leaves
/// the rest of the seat inside one shell, its two faces on each other, which
/// refuses `TouchesItself` naming the seat's record and faces, in either
/// operand order. Red where a bridge builds or refuses anything else.
#[test]
fn a_union_bridging_a_seat_touches_itself_and_one_on_a_piece_builds() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let b = Blocks::of(&seat);
        let s = Shape::Seat;
        let side = Shape::Block("side", &b.side);
        let what = seat.label(BooleanOp::Union, [&s, &side]);
        let r = built(&what, seat.run(BooleanOp::Union, [&s, &side], true));
        sound(
            &what,
            &seat,
            &r,
            (2, 17, 0.966),
            true,
            [[0.25, 0.0, 0.7], [0.25, 0.0, 0.5]],
        );
        for bridge in [
            Shape::Block("post", &b.post),
            Shape::Block("bead", &b.bead),
            Shape::Block("ledge", &b.ledge),
            Shape::Block("slab", &b.slab),
            Shape::Block("over", &b.over),
            Shape::Block("collar", &b.collar),
        ] {
            for (operands, operand) in [([&s, &bridge], Operand::A), ([&bridge, &s], Operand::B)] {
                let what = seat.label(BooleanOp::Union, operands);
                match seat.run(BooleanOp::Union, operands, true) {
                    Err(BooleanError::TouchesItself {
                        operand: o,
                        record,
                        faces,
                    }) => {
                        assert_eq!(o, operand, "{what}: the seat's operand");
                        assert_eq!(record, Some(0), "{what}: the seat's record");
                        assert_eq!(faces, seat.faces(), "{what}: the seat's faces");
                    }
                    other => panic!("{what}: refuses TouchesItself, got {:?}", other.map(|_| ())),
                }
            }
        }
    }
}

/// **A cut reads its tool as material**: each block cut by the seat is
/// the block less the bolt and the plate, the tool's two solids fused on
/// the seat's record before the cut
/// (`crates/topo/README.md`, `[topo.cut-material]`). The post, held
/// inside the bolt's foot and the plate, is the typed empty result; the
/// pin leaves its stub below the plate, the bead its piece outside both,
/// and the slab, the cap, the over, the collar and the corner what lies
/// above the plate and outside the bolt, the slab and the cap crossing
/// the bolt's foot by a face alone. Each at tier 3 and 3′, one solid, no
/// record of the seat left, at rest and turned. Red where the plain cut
/// runs (the vertex pass reads the seat as a wall and refuses), where the
/// fuse glues the seat under the wrong class, or where it drops the
/// record and the union is handed nothing to glue (`Escalated`).
#[test]
fn a_cut_by_its_tools_seat_reads_the_tool_as_material() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let b = Blocks::of(&seat);
        let s = Shape::Seat;
        let what = seat.label(BooleanOp::Subtract, [&Shape::Block("post", &b.post), &s]);
        match seat.run(
            BooleanOp::Subtract,
            [&Shape::Block("post", &b.post), &s],
            true,
        ) {
            Ok(BooleanResult::Empty) => {}
            other => panic!("{what}: the empty result, got {:?}", other.map(|_| ())),
        }
        // The block, its faces and volume, a point the cut keeps and one
        // the tool's material takes, in the seat's frame.
        type Row<'a> = (Shape<'a>, usize, f64, [[f64; 3]; 2]);
        let rows: [Row<'_>; 7] = [
            (
                Shape::Block("pin", &b.pin),
                6,
                0.020,
                [[0.0, 0.0, -0.25], [0.0, 0.0, 0.1]],
            ),
            (
                Shape::Block("bead", &b.bead),
                6,
                0.006,
                [[0.3, 0.0, 0.3], [0.17, 0.0, 0.3]],
            ),
            (
                Shape::Block("slab", &b.slab),
                14,
                2.276,
                [[1.5, 0.0, 0.3], [0.0, 0.0, 0.3]],
            ),
            (
                Shape::Block("cap", &b.cap),
                10,
                0.168,
                [[0.4, 0.0, 0.3], [0.0, 0.0, 0.3]],
            ),
            (
                Shape::Block("over", &b.over),
                8,
                0.030,
                [[0.4, 0.4, 0.3], [0.15, 0.15, 0.3]],
            ),
            (
                Shape::Block("collar", &b.collar),
                10,
                0.096,
                [[0.3, 0.0, 0.3], [0.17, 0.0, 0.3]],
            ),
            (
                Shape::Block("corner", &b.corner),
                6,
                0.018,
                [[0.35, 0.35, 0.3], [0.35, 0.35, 0.15]],
            ),
        ];
        for (cut, faces, volume, points) in rows {
            let what = seat.label(BooleanOp::Subtract, [&cut, &s]);
            let r = built(&what, seat.run(BooleanOp::Subtract, [&cut, &s], true));
            sound(&what, &seat, &r, (1, faces, volume), false, points);
        }
    }
}

/// **A cut by the seat is the cut by each piece in turn**: `(x − bolt) −
/// plate`, the pieces as bodies of their own, builds the same body as
/// `x − (bolt ⊔ plate)`, its solids, faces and volume, at rest and
/// turned, and is empty where it is. Red where the cut by the material
/// reads the tool's seat into the result.
#[test]
fn a_cut_by_the_seat_is_the_cut_by_each_piece_in_turn() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let b = Blocks::of(&seat);
        let s = Shape::Seat;
        let bolt = seat.block((-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2));
        let plate = seat.block((-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2));
        let measures = |r: Result<BooleanResult<f64>, BooleanError>| match r {
            Ok(BooleanResult::Body(r)) => Some((
                r.body.solids().count(),
                r.body.faces().count(),
                (volume(&r.body) * 1e9).round(),
            )),
            Ok(BooleanResult::Empty) => None,
            Err(e) => panic!("refuses {e:?}"),
        };
        for (name, x) in [
            ("post", &b.post),
            ("pin", &b.pin),
            ("bead", &b.bead),
            ("slab", &b.slab),
            ("cap", &b.cap),
            ("over", &b.over),
        ] {
            let what = seat.label(BooleanOp::Subtract, [&Shape::Block(name, x), &s]);
            let whole = measures(seat.run(BooleanOp::Subtract, [&Shape::Block(name, x), &s], true));
            let fold = match topo::subtract(x, &bolt, t()) {
                Ok(BooleanResult::Body(r)) => measures(topo::subtract(&r.body, &plate, t())),
                other => measures(other),
            };
            assert_eq!(whole, fold, "{what}: the cut by each piece in turn");
        }
    }
}

/// **A tool of three stacked solids is read as one material**: the bolt
/// on the plate on a base `[−1, 1]² × [−0.3, 0]` flush with it, one body
/// of three solids, both seats recorded. The fold unites them in two
/// steps, the plate's and the base's sides merged, and the pin cut by
/// it leaves its stub below the base, `[−0.1, 0.1]² × [−0.5, −0.3]`,
/// while a block through the stack's side keeps what lies outside it,
/// its notch walled by the merged sides. Red where a step after the
/// first is handed no verdict through the fold's lineage, or where a
/// merged face of the material reads back to no face of the tool.
#[test]
fn a_tool_of_three_stacked_solids_is_one_material() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let stack = posed_boxes(
            "a bolt on a plate on a base",
            &[
                [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)],
                [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)],
                [(-1.0, 1.0), (-1.0, 1.0), (-0.3, 0.0)],
            ],
            &seat.pose,
            t(),
        );
        let records = Seat::recorded(&stack);
        assert_eq!(
            records.face_face().count(),
            2,
            "the premise, {}: two seats: {records:?}",
            seat.pose.label
        );
        let stack = holding(&stack, &records);
        let pin = seat.block((-0.1, 0.1), (-0.1, 0.1), (-0.5, 0.5));
        let side = seat.block((0.5, 2.0), (-0.5, 0.5), (-0.5, 0.4));
        for (name, x, faces, want, [held, not]) in [
            ("pin", &pin, 6, 0.008, [[0.0, 0.0, -0.4], [0.0, 0.0, -0.1]]),
            ("side", &side, 10, 1.1, [[1.5, 0.0, 0.0], [0.7, 0.0, 0.0]]),
        ] {
            let what = format!("{name} − stack, {}", seat.pose.label);
            let r = built(
                &what,
                topo::boolean_op_with(
                    BooleanOp::Subtract,
                    x,
                    &stack,
                    topo::SweepStrategy::Realized,
                    t(),
                ),
            );
            assert_eq!(r.body.solids().count(), 1, "{what}: one solid");
            assert_eq!(r.body.faces().count(), faces, "{what}: its faces");
            assert_eq!(
                topo::validate_geometric(&r.body, t()),
                Ok(()),
                "{what}: tier 3"
            );
            assert_eq!(
                topo::validate_pseudomanifold(&r.body, r.contacts(), t()),
                Ok(()),
                "{what}: tier 3′"
            );
            let v = volume(&r.body);
            assert!((v - want).abs() < 1e-9, "{what}: volume {v}, want {want}");
            assert_eq!(
                inside(&r.body, seat.pose.at(held)),
                Some(true),
                "{what}: holds {held:?}"
            );
            assert_eq!(
                inside(&r.body, seat.pose.at(not)),
                Some(false),
                "{what}: not {not:?}"
            );
        }
    }
}

/// **A block inside the seat's material is cut away whole**: a ridge
/// inside the bolt or the plate, its apex edge lying in the seat, a block
/// with a face on the seat from above or below, and a blade whose edge
/// lies in the seat with material on both sides of it, each cut by the
/// seat, is the typed empty result: the tool is read as its material, in
/// which the seat is no face. Red where a block inside it is cut along
/// the seat, which refused `VertexReadTwice` for the blocks on the seat
/// and the blade.
#[test]
fn a_block_inside_the_seats_material_is_cut_away() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let b = Blocks::of(&seat);
        let s = Shape::Seat;
        for cut in [
            Shape::Block("ridge", &b.ridge),
            Shape::Block("down", &b.down),
            Shape::Block("above", &b.above),
            Shape::Block("below", &b.below),
            Shape::Block("blade", &b.blade),
        ] {
            let what = seat.label(BooleanOp::Subtract, [&cut, &s]);
            match seat.run(BooleanOp::Subtract, [&cut, &s], true) {
                Ok(BooleanResult::Empty) => {}
                other => panic!("{what}: the empty result, got {:?}", other.map(|_| ())),
            }
        }
    }
}

/// **Two pieces touching with no record are no wall**: the seat carried
/// in without its record, a vertex of the post piercing both faces
/// refuses `VertexReadTwice`, its two reads the two faces, in every op
/// and both operand orders. Red where a reader takes two faces as a wall
/// that no record declares.
#[test]
fn a_vertex_through_two_faces_no_record_declares_reads_twice() {
    let seat = Seat::at(Pose::rest());
    let b = Blocks::of(&seat);
    let s = Shape::Seat;
    let post = Shape::Block("post", &b.post);
    for op in [BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Intersect] {
        for (operands, operand) in [([&post, &s], Operand::A), ([&s, &post], Operand::B)] {
            let what = seat.label(op, operands);
            match seat.run(op, operands, false) {
                Err(BooleanError::VertexReadTwice {
                    operand: o,
                    reads: [SectorRead::Pierce(x), SectorRead::Pierce(y)],
                    ..
                }) => {
                    assert_eq!(o, operand, "{what}: the post's vertex");
                    let mut read = [x, y];
                    read.sort();
                    let mut faces = seat.faces();
                    faces.sort();
                    assert_eq!(read, faces, "{what}: it pierces the seat's two faces");
                }
                other => panic!(
                    "{what}: refuses VertexReadTwice, got {:?}",
                    other.map(|_| ())
                ),
            }
        }
    }
}

/// **A vertex on the seat that is no wall's crossing is still read
/// twice**, the seat's record carried in, wherever the seat's pieces
/// are kept (a cut by the seat reads it as material,
/// [`a_block_inside_the_seats_material_is_cut_away`]):
/// - a ridge whose apex edge lies in the seat touches both faces at its
///   ends, and its edge lies in the wall, which no line reader reads as
///   one; admitted, `seat − ridge` built a body whose records tier 3′
///   refuses;
/// - a blade's vertices cross the seat with an edge lying in it, On both
///   faces, so the second face's runs are not the first's mirror;
///   admitted, the mint is an Euler refusal;
/// - a block beside the bolt's foot corner, an edge through it, pierces
///   the plate's top and pairs with the corner.
///
/// Each refuses `VertexReadTwice` in every op. Red where one is read as
/// a wall's crossing.
#[test]
fn a_vertex_on_a_seat_that_is_no_crossing_of_it_reads_twice() {
    let seat = Seat::at(Pose::rest());
    let b = Blocks::of(&seat);
    let s = Shape::Seat;
    let ridge = Shape::Block("ridge", &b.ridge);
    let blade = Shape::Block("blade", &b.blade);
    let corner = Shape::Block("corner", &b.corner);
    for (x, pair) in [(&ridge, false), (&blade, false), (&corner, true)] {
        for op in [BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Intersect] {
            for (operands, cut_by_seat) in [([&s, x], false), ([x, &s], op == BooleanOp::Subtract)]
            {
                if cut_by_seat {
                    continue;
                }
                let what = seat.label(op, operands);
                match seat.run(op, operands, true) {
                    Err(BooleanError::VertexReadTwice {
                        reads: [SectorRead::Pierce(_), next],
                        ..
                    }) => assert_eq!(
                        matches!(next, SectorRead::Pair(_)),
                        pair,
                        "{what}: its second read, got {next:?}"
                    ),
                    other => panic!(
                        "{what}: refuses VertexReadTwice, got {:?}",
                        other.map(|_| ())
                    ),
                }
            }
        }
    }
}

/// **What the carry refuses, today**: a meet or union of the seat with a
/// tool carrying a seat of its own refuses `CarryRefused`
/// reading the seat's record (`Unread`: the census reads no lane for one
/// pair of its images), but for a cut: the seat cut by the split post is
/// cut by its material, the post, and the split post cut by the seat is
/// the typed empty result. The refusal is
/// `work/seal/a-declared-wall-is-read-only-by-a-vertex-crossing-it.md`'s.
/// Red where one of these builds or refuses otherwise, either way a
/// change the row should hear of.
#[test]
fn a_seat_met_with_a_seat_refuses_at_the_carry() {
    // Pinned red at every row since ATREST PR 12236 (the region door reads
    // outlines with arcs): the seat met with the split post builds, where the
    // carry refused it unread (`work/atrest/a-seat-met-with-a-split-post-builds-where-the-carry-refused-since-pr-12236.md`).
    test_utils::pinned_red::row(
        t().eps(),
        &test_utils::pinned_red::every_row(),
        "a seat met with a seat refuses at the carry",
        &["seat Intersect split post: refuses CarryRefused, got Ok(())"],
        a_seat_met_with_a_seat_refuses_at_the_carry_row,
    );
}

/// The row [`a_seat_met_with_a_seat_refuses_at_the_carry`] runs, under its pin.
fn a_seat_met_with_a_seat_refuses_at_the_carry_row() {
    let seat = Seat::at(Pose::rest());
    let b = Blocks::of(&seat);
    let unread = |what: &str, r: Result<BooleanResult<f64>, BooleanError>| match r {
        Err(BooleanError::CarryRefused {
            refusal: topo::CarryRefusal::Unread { record: 0, .. },
            ..
        }) => {}
        other => panic!("{what}: refuses CarryRefused, got {:?}", other.map(|_| ())),
    };
    let both = |op, x: &AtRestBody<f64>, y: &AtRestBody<f64>| {
        topo::boolean_op_with(op, x, y, topo::SweepStrategy::Realized, t())
    };
    // The split post as a cut's tool is its material, the post: the
    // seat cut by it is the seat cut by the post, the seat's record
    // carried.
    let what = "seat − split post";
    let r = built(what, both(BooleanOp::Subtract, &seat.body, &b.split));
    sound(
        what,
        &seat,
        &r,
        (2, 22, 0.948),
        true,
        [[0.5, 0.5, 0.1], [0.0, 0.0, 0.15]],
    );
    for op in [BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Intersect] {
        if op != BooleanOp::Subtract {
            let what = format!("seat {op:?} split post");
            unread(&what, both(op, &seat.body, &b.split));
        }
        let what = format!("split post {op:?} seat");
        let r = both(op, &b.split, &seat.body);
        if op == BooleanOp::Subtract {
            assert!(
                matches!(r, Ok(BooleanResult::Empty)),
                "{what}: the split post inside the seat's material is cut away, got {:?}",
                r.map(|_| ())
            );
        } else {
            unread(&what, r);
        }
    }
}

/// `x` cut by the `⊔` of `boxes`, holding its solids' records as a
/// `⊔`'s census records them, and `extra` unconfirmed
/// (`topo::test_support::unconfirmed`).
fn cut_by_boxes(
    seat: &Seat,
    boxes: &[[(f64, f64); 3]],
    x: [(f64, f64); 3],
    extra: impl FnOnce(&AtRestBody<f64>) -> ContactRecords,
) -> Result<BooleanResult<f64>, BooleanError> {
    let tool = posed_boxes("a tool", boxes, &seat.pose, t());
    let tool = holding(&tool, &Seat::recorded(&tool));
    let tool = topo::test_support::unconfirmed::holding(&tool, extra(&tool));
    topo::boolean_op_with(
        BooleanOp::Subtract,
        &posed_boxes("a block", &[x], &seat.pose, t()),
        &tool,
        topo::SweepStrategy::Realized,
        t(),
    )
}

/// One solid of `faces` faces and volume `want`, tier 3 and 3′, carrying
/// `records` records.
fn one_solid(
    what: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    faces: usize,
    want: f64,
    records: usize,
) {
    solids_of(what, r, (1, faces), want, records);
}

/// `solids` solids of `faces` faces in all and volume `want`, tier 3 and
/// 3′, carrying `records` records.
fn solids_of(
    what: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    (solids, faces): (usize, usize),
    want: f64,
    records: usize,
) {
    let r = built(what, r);
    assert_eq!(r.body.solids().count(), solids, "{what}: its solids");
    assert_eq!(r.body.faces().count(), faces, "{what}: its faces");
    assert_eq!(
        topo::validate_geometric(&r.body, t()),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(
        topo::validate_pseudomanifold(&r.body, r.contacts(), t()),
        Ok(()),
        "{what}: tier 3′"
    );
    let v = volume(&r.body);
    assert!((v - want).abs() < 1e-9, "{what}: volume {v}, want {want}");
    assert_eq!(
        r.contacts().len(),
        records,
        "{what}: its records {:?}",
        r.contacts()
    );
}

const BOLT: [(f64, f64); 3] = [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)];
const PLATE: [(f64, f64); 3] = [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)];

/// **A piece touching the seat's plate along an edge or at a point
/// rides as a record of the material**: the bolt on the plate, and a
/// block standing beside the plate's top edge (`x = 1`) or on its corner
/// `(1, 1)`, recorded edge–edge or vertex–vertex with the plate. The
/// fuse joins the bolt and the plate and leaves the block standing, its
/// record with the plate carried into the cut as on main. Each cut main
/// built builds the same body: off the seat, flush with the plate's side,
/// round its corner, under the whole plate, at rest and turned, and the
/// block round the corner keeps its vertex record. A pin through the seat
/// and a block over half the stack build the cut by each piece in turn,
/// where main refused `ToolSeatCrossed` or kept the seat's crack. A block
/// over the edge the plate and the beside block share leaves two
/// bars touching along it, recorded edge–edge. Red where a lower-cell record between solids
/// the fuse keeps apart refuses or is dropped.
#[test]
fn a_piece_touching_the_seats_plate_at_a_line_or_point_rides_its_record() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let l = seat.pose.label;
        let edge = [BOLT, PLATE, [(1.0, 1.4), (-0.3, 0.3), (0.2, 0.6)]];
        let vertex = [BOLT, PLATE, [(1.0, 1.4), (1.0, 1.4), (0.2, 0.6)]];
        let pin = [(-0.1, 0.1), (-0.1, 0.1), (-0.5, 0.5)];
        let off = [(0.5, 0.9), (0.5, 0.9), (-0.1, 0.1)];
        let flush = [(0.9, 1.1), (-0.5, 0.5), (0.0, 0.2)];
        let corner = [(0.8, 1.2), (0.8, 1.2), (0.1, 0.3)];
        let under = [(-2.0, 2.0), (-2.0, 2.0), (-0.1, 0.1)];
        let half = [(-0.5, 0.5), (-1.0, 1.5), (-1.0, 2.0)];
        for (tool, boxes, corner_faces, corner_volume, corner_records) in [
            ("edge", &edge, 9, 0.028, 0),
            ("vertex", &vertex, 12, 0.024, 1),
        ] {
            for (name, x, faces, want, records) in [
                ("pin", pin, 6, 0.020, 0),
                ("off", off, 6, 0.016, 0),
                ("flush", flush, 6, 0.020, 0),
                (
                    "corner",
                    corner,
                    corner_faces,
                    corner_volume,
                    corner_records,
                ),
                ("under", under, 11, 2.8, 0),
                ("half", half, 15, 6.94, 0),
            ] {
                let what = format!("{name} − {tool}, {l}");
                one_solid(
                    &what,
                    cut_by_boxes(&seat, boxes, x, |_| ContactRecords::default()),
                    faces,
                    want,
                    records,
                );
            }
        }
        // The block over the line keeps two bars of `0.2 × 0.4 × 0.1`,
        // opposite each other about it.
        let what = format!("over − edge, {l}");
        let over = [(0.8, 1.2), (-0.2, 0.2), (0.1, 0.3)];
        let r = cut_by_boxes(&seat, &edge, over, |_| ContactRecords::default());
        // Their edges on the line, and the two pairs of ends.
        solids_of(&what, r, (2, 12), 0.016, 3);
    }
}

/// **A seat whose two outlines cross builds**: the block `[−1, 0] ×
/// [−0.5, 0.5] × [0, 0.5]` beside `[0, 1] × [−0.2, 0.8] × [0.1, 0.7]`,
/// their sides at `x = 0` overlapping in part, so the union mints an edge
/// and a vertex where the outlines cross, which are no cells of the tool.
/// A row on such a vertex is stated as the meeting of the two edges that
/// cross there, and one on such a seam as the meeting of the two faces it
/// lies between. Every cut builds the cut by each piece in turn, at rest
/// and turned: a pin through the seat, blocks beside it, flush with it
/// and round its corner, one under it, a slab through it (two solids) and
/// a block through half of it. Red where a cell the union minted refuses
/// the read-back.
#[test]
fn a_seat_whose_outlines_cross_builds() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let l = seat.pose.label;
        let cross = [
            [(-1.0, 0.0), (-0.5, 0.5), (0.0, 0.5)],
            [(0.0, 1.0), (-0.2, 0.8), (0.1, 0.7)],
        ];
        for (name, x, faces, want) in [
            ("pin", [(-0.1, 0.1), (-0.1, 0.1), (-0.5, 0.5)], 8, 0.022),
            ("beside", [(0.8, 1.2), (-0.2, 0.2), (0.1, 0.3)], 6, 0.016),
            ("off", [(0.5, 0.9), (0.5, 0.9), (-0.1, 0.1)], 6, 0.032),
            ("flush", [(0.9, 1.1), (-0.5, 0.5), (0.0, 0.2)], 9, 0.033),
            ("corner", [(0.8, 1.2), (0.8, 1.2), (0.1, 0.3)], 6, 0.032),
            ("under", [(-2.0, 2.0), (-2.0, 2.0), (-0.1, 0.1)], 11, 3.1),
            ("half", [(-0.5, 0.5), (-1.0, 1.5), (-1.0, 2.0)], 16, 6.95),
        ] {
            let what = format!("{name} − cross, {l}");
            one_solid(
                &what,
                cut_by_boxes(&seat, &cross, x, |_| ContactRecords::default()),
                faces,
                want,
                0,
            );
        }
        let what = format!("slab − cross, {l}");
        let r = built(
            &what,
            cut_by_boxes(
                &seat,
                &cross,
                [(-0.5, 0.5), (-1.0, 1.5), (0.2, 0.3)],
                |_| ContactRecords::default(),
            ),
        );
        assert_eq!(r.body.solids().count(), 2, "{what}: two solids");
        assert_eq!(r.body.faces().count(), 16, "{what}: its faces");
        assert_eq!(
            topo::validate_geometric(&r.body, t()),
            Ok(()),
            "{what}: tier 3"
        );
        let v = volume(&r.body);
        assert!((v - 0.15).abs() < 1e-9, "{what}: volume {v}");
    }
}

/// **A lower-cell record inside what the fuse joins refuses**: a block
/// `[1, 1.4] × [−0.2, 0.2] × [0.2, 0.6]` resting on the side of a bolt
/// `[0.6, 1] × [−0.2, 0.2] × [0.2, 1.2]` that stands on the plate, the
/// block's bottom edge lying along the plate's top edge. The census
/// records the block and the plate edge–edge as well as the two seats,
/// so the fuse would join the three into one solid with that edge inside
/// it, a meeting no verdict states: it refuses `ToolSeatUnread` naming
/// the first such record, never deciding the edge again. (A union that
/// decides it itself builds one solid of 14 faces, and the block cut by
/// it builds.) Red where the record is dropped or the union decides it.
#[test]
fn a_lower_record_inside_what_the_fuse_joins_refuses() {
    for pose in two_poses() {
        let seat = Seat::at(pose);
        let boxes = [
            [(0.6, 1.0), (-0.2, 0.2), (0.2, 1.2)],
            PLATE,
            [(1.0, 1.4), (-0.2, 0.2), (0.2, 0.6)],
        ];
        let what = format!("block − bracket, {}", seat.pose.label);
        match cut_by_boxes(
            &seat,
            &boxes,
            [(0.7, 1.3), (-0.1, 0.1), (-0.5, 0.5)],
            |_| ContactRecords::default(),
        ) {
            Err(BooleanError::ToolSeatUnread {
                cells:
                    [
                        topo::Cell::Vertex(_) | topo::Cell::Edge(_),
                        topo::Cell::Edge(_),
                    ],
                ..
            }) => {}
            other => panic!(
                "{what}: refuses ToolSeatUnread, got {:?}",
                other.map(|_| ())
            ),
        }
    }
}

/// **A forged record of the seat refuses loudly**: the cut reads a
/// face–face record between two of its tool's solids as a `Rest` glue,
/// so a record the tool holds is taken at its word, and one that is no
/// touch fails where the union certifies the glue. No gate confirms a
/// forged record, so the tool holds it unconfirmed
/// (`topo::test_support::unconfirmed`). A record naming a face key
/// the tool does not hold refuses `InvalidInput` at the door; one of two planar faces of one solid (the seat's face
/// and another of its solid) is a solid touching itself over an area,
/// `TouchesItself`; one of two planar faces of the two solids that are
/// not the seat's refuses inside the fuse, its union's class reading
/// finding the moved face's cells off the kept record (`ClassUnheld`),
/// the input to blame: the refusal says the faces were declared one,
/// not read one. Red where a forged record builds.
#[test]
fn a_forged_record_of_the_seat_refuses_loudly() {
    let seat = Seat::at(Pose::rest());
    let pin = [(-0.1, 0.1), (-0.1, 0.1), (-0.5, 0.5)];
    // The seat's two faces, and a face of each solid that is neither.
    let faces = |tool: &AtRestBody<f64>| {
        let (a, b) = topo::FinishedBody::records(tool)
            .face_face()
            .next()
            .unwrap();
        let other = |f: FaceKey| {
            tool.faces()
                .map(|(g, _)| g)
                .find(|&g| g != f && tool.solid_of_face(g) == tool.solid_of_face(f))
                .unwrap()
        };
        (a, b, other(a), other(b))
    };
    let forged = |tool: &AtRestBody<f64>, a: FaceKey, b: FaceKey| -> ContactRecords {
        [topo::Cited::new(
            topo::Contact::new(tool, topo::Cell::Face(a), topo::Cell::Face(b)).unwrap(),
            topo::Cites::decided(9),
        )]
        .into_iter()
        .collect()
    };
    let dangling = cut_by_boxes(&seat, &[BOLT, PLATE], pin, |tool| {
        let (x, ..) = faces(tool);
        forged(tool, x, FaceKey::default())
    });
    assert!(
        matches!(
            dangling,
            Err(BooleanError::InvalidInput {
                operand: Operand::B,
                what: "a carried record's face key does not resolve"
            })
        ),
        "a dangling key: {:?}",
        dangling.map(|_| ())
    );
    let one_solid = cut_by_boxes(&seat, &[BOLT, PLATE], pin, |tool| {
        let (x, _, x2, _) = faces(tool);
        forged(tool, x2, x)
    });
    assert!(
        matches!(
            one_solid,
            Err(BooleanError::TouchesItself {
                operand: Operand::B,
                record: Some(1), // the forged record, the tool's second after its seat
                ..
            })
        ),
        "a record inside one solid: {:?}",
        one_solid.map(|_| ())
    );
    let apart = cut_by_boxes(&seat, &[BOLT, PLATE], pin, |tool| {
        let (_, _, x2, y2) = faces(tool);
        forged(tool, x2, y2)
    });
    match apart {
        Err(BooleanError::ToolFuseRefused { why }) => {
            let topo::ToolFuseRefusal::Class {
                kept,
                member,
                error: step @ BooleanError::ClassUnheld { .. },
            } = &*why
            else {
                panic!("a record of faces apart: {why:?}");
            };
            assert_ne!(
                kept, member,
                "the class names two of the fused pieces: {why:?}"
            );
            let said = step.to_string();
            assert!(
                said.contains("a record declared it one") && !said.contains("every link reads"),
                "the refusal does not say a forged link was read: {said}"
            );
        }
        other => panic!("a record of faces apart: {:?}", other.map(|_| ())),
    }
}
