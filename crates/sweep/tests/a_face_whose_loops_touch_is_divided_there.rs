//! **A planar face of a result whose loops touch is joined there, and divided
//! where it falls apart** (`topo`'s `boolean::loop_touch`).
//!
//! A lump of several parts that touch along upright lines stands on a plate, or
//! is cut out of one, or through it. The floor between the parts is one face
//! whose loops meet at the points where the lines end. With one touch between
//! two loops it is one region still, whose one loop passes the point twice, and
//! with each further one it falls into one region more.
//!
//! The parts' sections touch and do not overlap, so each volume is the sum of
//! the sections' areas times a height, and each result is held to its own
//! records by tier 3′.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{shape, tol};
use geom_core::k_stats::{Bracket, Verdict};
use geom_core::sym::with_session;
use geom_core::{
    Affine3, Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, Tol, Vec3,
};
use sweep::test_support::prism_at;
use topo::test_support::{finished, pinned_volume};
use topo::{AtRestBody, BooleanBody, BooleanOp, BooleanResult, touch_records_from};

pub(crate) type Solid = AtRestBody<f64>;
pub(crate) type At = (f64, f64);

/// The hole of the frame, whose sides the plugs touch, and the frame's outline.
pub(crate) const HOLE: [At; 4] = [(1.5, 0.0), (0.0, 1.5), (-1.5, 0.0), (0.0, -1.5)];
pub(crate) const FRAME: [At; 4] = [(2.0, 0.0), (0.0, 2.0), (-2.0, 0.0), (0.0, -2.0)];
pub(crate) const PLATE: [At; 4] = [(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)];

pub(crate) fn area(of: &[At]) -> f64 {
    let next = of.iter().cycle().skip(1);
    let twice = of.iter().zip(next).map(|(a, b)| a.0 * b.1 - b.0 * a.1);
    twice.sum::<f64>() / 2.0
}

/// The part of `of` right of the line `x = 0.1`.
pub(crate) fn right_of_the_cut(of: &[At]) -> Vec<At> {
    let side = |p: At| p.0 - CUT;
    let next = of.iter().cycle().skip(1);
    of.iter()
        .zip(next)
        .flat_map(|(&a, &b)| {
            let (da, db) = (side(a), side(b));
            let t = da / (da - db);
            let crossing = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
            let kept = (da >= 0.0).then_some(a);
            kept.into_iter()
                .chain(((da >= 0.0) != (db >= 0.0)).then_some(crossing))
        })
        .collect()
}

pub(crate) const CUT: f64 = 0.1;

/// A pose of the plane, off the axes where `turned`.
#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub(crate) turned: bool,
}

impl Pose {
    pub(crate) fn prism(self, corners: &[At], z: At) -> Solid {
        self.bulged(corners, 0.0, z)
    }

    /// A prism whose every side bulges by `bulge`.
    pub(crate) fn bulged(self, corners: &[At], bulge: f64, z: At) -> Solid {
        let (s, c, x, y) = if self.turned {
            (0.28, 0.96, 0.37, -0.21)
        } else {
            (0.0, 1.0, 0.0, 0.0)
        };
        let sides = corners.iter().map(|p| {
            let at = Point2::new(x + c * p.0 - s * p.1, y + s * p.0 + c * p.1);
            (at, bulge)
        });
        let body = prism_at(sides.collect(), z.0, z.1 - z.0, tol());
        finished("a prism", body, tol())
    }
}

/// `op`, whose body's records name every contact it holds and no other.
pub(crate) fn made(op: BooleanOp, a: &Solid, b: &Solid, what: &str) -> BooleanBody<f64> {
    let built = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
    let built = match built {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("{what}: {other:?}"),
    };
    let read = topo::validate_pseudomanifold(&built.body, built.contacts(), tol());
    let found = read.err().unwrap_or_default();
    assert_eq!(found, [], "{what}: its own records");
    built
}

/// `lump` with `part`, by what the two hold. Whether two solids that touch along a
/// line touch elsewhere is left open, so its records are not held to it.
fn with(lump: &Solid, part: &Solid, what: &str) -> Solid {
    match topo::union(lump, part, tol()) {
        Ok(BooleanResult::Body(built)) => built.body,
        other => panic!("{what}: {other:?}"),
    }
}

/// The parts of a lump, by their sections.
struct Lump {
    name: &'static str,
    /// Whether it stands in the frame.
    framed: bool,
    parts: Vec<Vec<At>>,
    /// How many regions the plate's top is in between the parts, the one round
    /// about them all with them.
    regions: usize,
}

impl Lump {
    fn build(&self, pose: Pose) -> Solid {
        let z = (1.0, 2.0);
        let frame = self.framed.then(|| {
            let hole = pose.prism(&HOLE, (0.5, 2.5));
            made(
                BooleanOp::Subtract,
                &pose.prism(&FRAME, z),
                &hole,
                "the frame",
            )
            .body
        });
        let parts = self.parts.iter().map(|part| pose.prism(part, z));
        frame
            .into_iter()
            .chain(parts)
            .reduce(|lump, part| with(&lump, &part, self.name))
            .unwrap()
    }

    /// The area of its section, and of what of it is right of the cut.
    fn areas(&self) -> [f64; 2] {
        let of = |read: &dyn Fn(&[At]) -> f64| {
            let parts: f64 = self.parts.iter().map(|part| read(part)).sum();
            parts
                + if self.framed {
                    read(&FRAME) - read(&HOLE)
                } else {
                    0.0
                }
        };
        [of(&area), of(&|p| area(&right_of_the_cut(p)))]
    }
}

/// The plug whose corners `touching` of the hole's four sides hold.
fn plug(touching: usize) -> Vec<At> {
    let corners = [(0.75, 0.75), (-0.75, 0.75), (-0.75, -0.75), (0.75, -0.75)];
    let at = |(i, (x, y)): (usize, At)| {
        if i < touching {
            (x, y)
        } else {
            (0.5 * x, 0.5 * y)
        }
    };
    corners.into_iter().enumerate().map(at).collect()
}

/// Lumps with each kind of touch.
fn lumps() -> Vec<Lump> {
    let framed = |name, parts, regions| Lump {
        name,
        framed: true,
        parts,
        regions,
    };
    let block = vec![(-0.5, -0.25), (0.0, -0.25), (0.0, 0.25), (-0.5, 0.25)];
    let wedge = vec![(0.0, 0.0), (0.5, -0.25), (0.5, 0.25)];
    vec![
        framed("no touch", vec![plug(0)], 2),
        framed("one touch", vec![plug(1)], 2),
        framed("two touches", vec![plug(2)], 3),
        framed("three touches", vec![plug(3)], 4),
        framed("four touches", vec![plug(4)], 5),
        // Two loops inside a third touch.
        framed("a corner on a side", vec![block.clone(), wedge.clone()], 2),
        Lump {
            name: "a corner on a side, no frame",
            framed: false,
            parts: vec![block, wedge],
            regions: 1,
        },
        // A ring that closes round a piece of the floor.
        Lump {
            name: "a plug across a mouth",
            framed: false,
            parts: vec![
                vec![
                    (-1.0, -1.0),
                    (1.0, -1.0),
                    (1.0, 1.0),
                    (0.6, 1.0),
                    (0.6, -0.6),
                    (-0.6, -0.6),
                    (-0.6, 1.0),
                    (-1.0, 1.0),
                ],
                vec![(0.6, 0.5), (0.0, 0.8), (-0.6, 0.5), (0.0, 0.2)],
            ],
            regions: 2,
        },
        // The plug's one outline touches itself where its prong meets its bar.
        Lump {
            name: "a plug that touches itself and the frame",
            framed: true,
            parts: vec![
                vec![(-0.5, 0.25), (0.5, 0.25), (0.5, 0.5), (-0.5, 0.5)],
                vec![(-0.5, -0.5), (0.5, -0.5), (0.5, -0.25), (-0.5, -0.25)],
                vec![(-0.5, -0.25), (-0.25, -0.25), (-0.25, 0.25), (-0.5, 0.25)],
                vec![(0.2, -0.25), (0.4, -0.25), (0.3, 0.25)],
                vec![(0.0, 0.5), (0.5, 0.5), (0.75, 0.75)],
            ],
            regions: 3,
        },
    ]
}

/// Two wedges whose edges are on one line of the hole's side: three loops that
/// meet in one point.
fn two_wedges_on_a_side() -> Lump {
    Lump {
        name: "two wedges at one point of a side",
        framed: true,
        parts: vec![
            vec![(0.75, 0.75), (0.1, 1.1), (0.0, 0.8)],
            vec![(0.75, 0.75), (0.6, 0.1), (0.9, 0.2)],
        ],
        regions: 2,
    }
}

/// Holds `body` to `volume`, and what of it is right of the cut to `right`, for
/// a cut that runs across the touches' faces.
pub(crate) fn holds(body: &Solid, pose: Pose, [volume, right]: [f64; 2], what: &str) {
    let read = |body: &Solid| pinned_volume("the solid", body, tol()).volume;
    let got = read(body);
    assert!((got - volume).abs() < 1e-9, "{what}: {got} is not {volume}");
    let left = [(-9.0, -9.0), (CUT, -9.0), (CUT, 9.0), (-9.0, 9.0)];
    let tool = pose.prism(&left, (-1.0, 4.0));
    let cut = made(BooleanOp::Subtract, body, &tool, what);
    let got = read(&cut.body);
    assert!((got - right).abs() < 1e-9, "{what}, cut: {got} not {right}");
}

/// How many faces lie at height `z`, facing up.
pub(crate) fn faces_up_at(body: &Solid, z: f64) -> usize {
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    body.faces()
        .filter(|(_, face)| {
            let ring = body.loop_vertices(face.outer).unwrap();
            let ring: Vec<_> = ring.into_iter().map(at).collect();
            let up = ring.iter().zip(ring.iter().cycle().skip(1));
            let turn: f64 = up.map(|(a, b)| a.x * b.y - b.x * a.y).sum();
            ring.iter().all(|p| (p.z - z).abs() < 1e-9) && turn > 1e-9
        })
        .count()
}

/// **On a plate, flush in it and through it, whichever operand comes first**:
/// red where the step is not taken, which refuses all but the plug that touches
/// nothing.
#[test]
fn a_lump_whose_parts_touch_stands_on_a_plate_and_is_cut_from_it() {
    for pose in [Pose { turned: false }, Pose { turned: true }] {
        for lump in lumps() {
            let name = lump.name;
            let solid = lump.build(pose);
            let [all, right] = lump.areas();
            let plate = [area(&PLATE), area(&right_of_the_cut(&PLATE))];

            let low = pose.prism(&PLATE, (0.0, 1.0));
            for (a, b) in [(&solid, &low), (&low, &solid)] {
                let on = made(BooleanOp::Union, a, b, name).body;
                holds(&on, pose, [plate[0] + all, plate[1] + right], name);
                assert_eq!(faces_up_at(&on, 1.0), lump.regions, "{name}: the floor");
            }

            let deep = pose.prism(&PLATE, (0.5, 2.0));
            let from = made(BooleanOp::Subtract, &deep, &solid, name).body;
            let want = [1.5 * plate[0] - all, 1.5 * plate[1] - right];
            holds(&from, pose, want, name);
            assert_eq!(faces_up_at(&from, 2.0), lump.regions, "{name}: the top");

            // Through the plate, each region is a solid of its own.
            let even = pose.prism(&PLATE, (1.0, 2.0));
            let from = made(BooleanOp::Subtract, &even, &solid, name).body;
            holds(&from, pose, [plate[0] - all, plate[1] - right], name);
            assert_eq!(from.solids().count(), lump.regions, "{name}: the solids");
        }
    }
}

/// **A hole that the plate has goes to the region that it is in**: one in each
/// of two regions between the frame and a plug that touches all four sides, and
/// one beside the frame. Red where the step is not taken, and where the piece
/// divided off takes no hole.
#[test]
fn a_plates_holes_go_to_the_regions_they_are_in() {
    let pose = Pose { turned: true };
    let lump = Lump {
        name: "a plug among holes",
        framed: true,
        parts: vec![plug(4)],
        regions: 5,
    };
    let drill = |plate: Solid, (x, y): At| {
        let square = [(x, y), (x + 0.1, y), (x + 0.1, y + 0.1), (x, y + 0.1)];
        let tool = pose.prism(&square, (-1.0, 4.0));
        made(BooleanOp::Subtract, &plate, &tool, lump.name).body
    };
    let holes = [(1.0, -0.05), (-0.05, 1.0), (2.4, 2.4)];
    let low = pose.prism(&PLATE, (0.0, 1.0));
    let low = holes.into_iter().fold(low, drill);
    let built = made(BooleanOp::Union, &lump.build(pose), &low, lump.name).body;
    let got = pinned_volume("the solid", &built, tol()).volume;
    let want = area(&PLATE) + lump.areas()[0] - 0.03;
    assert!((got - want).abs() < 1e-9, "{got} is not {want}");
    assert_eq!(faces_up_at(&built, 1.0), 5, "the floor");
    // Each hole, and the frame, is a ring of the region about it.
    let rings: Vec<_> = built.faces().map(|(_, face)| face.rings.len()).collect();
    assert_eq!(rings.iter().sum::<usize>(), 8, "{rings:?}");
}

/// **A plug that is set in a pocket it touches, or cut beside one**, is the lump
/// on the plate, or cut from it.
#[test]
fn a_plug_goes_into_a_pocket_whose_sides_it_touches() {
    let pose = Pose { turned: true };
    for touching in 1..=4 {
        let lump = Lump {
            name: "a plug",
            framed: true,
            parts: vec![plug(touching)],
            regions: 1 + touching,
        };
        let what = format!("a plug that touches {touching} sides");
        let (z, [all, right]) = ((1.0, 2.0), lump.areas());
        let plate = [area(&PLATE), area(&right_of_the_cut(&PLATE))];
        let frame = Lump {
            parts: Vec::new(),
            ..lump
        }
        .build(pose);
        let tool = pose.prism(&plug(touching), z);
        let low = pose.prism(&PLATE, (0.0, 1.0));
        let pocket = made(BooleanOp::Union, &low, &frame, &what).body;
        for (a, b) in [(&pocket, &tool), (&tool, &pocket)] {
            let on = made(BooleanOp::Union, a, b, &what).body;
            holds(&on, pose, [plate[0] + all, plate[1] + right], &what);
        }
        let deep = pose.prism(&PLATE, (0.5, 2.0));
        let groove = made(BooleanOp::Subtract, &deep, &frame, &what).body;
        let from = made(BooleanOp::Subtract, &groove, &tool, &what).body;
        let want = [1.5 * plate[0] - all, 1.5 * plate[1] - right];
        holds(&from, pose, want, &what);
    }
}

/// **The records' order has no say**: the plug that divides the floor in four,
/// two loops that touch inside a third, and three loops at one point, where a
/// vertex joins the others at the corner that holds it and not the first.
#[test]
fn a_faces_touches_are_taken_in_any_order() {
    let pose = Pose { turned: true };
    let three = two_wedges_on_a_side();
    let chosen = ["four touches", "a corner on a side"];
    let lumps = lumps().into_iter().filter(|l| chosen.contains(&l.name));
    for lump in lumps.chain([three]) {
        let name = lump.name;
        let solid = lump.build(pose);
        let low = pose.prism(&PLATE, (0.0, 1.0));
        let [all, right] = lump.areas();
        let plate = [area(&PLATE), area(&right_of_the_cut(&PLATE))];
        for (a, b) in [(&solid, &low), (&low, &solid)] {
            let first = made(BooleanOp::Union, a, b, name);
            holds(&first.body, pose, [plate[0] + all, plate[1] + right], name);
            assert_eq!(faces_up_at(&first.body, 1.0), lump.regions, "{name}");
            for at in 1..12 {
                touch_records_from(at);
                let built = made(BooleanOp::Union, a, b, name);
                touch_records_from(0);
                assert_eq!(shape(&built), shape(&first), "{name} from record {at}");
            }
        }
    }
}

/// **Corners of one part that meet at one point of an edge**: prongs that rise
/// from a bar to one point of another's side. In a frame they divide the floor
/// round them, from whichever record the touches are read: red where the edge's
/// touch is not asked again once the corners on its point are linked. Joined to
/// the bar by an arm, the lump's outline only touches itself, and it is left as it
/// is: red where the edge that is not divided for the second corner refuses the
/// operation.
#[test]
fn prongs_that_meet_at_one_point_of_an_edge_stand_on_a_plate() {
    let pose = Pose { turned: true };
    let bar = |x: At, y: At| vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let prong = |from: f64, to: f64| vec![(from, -1.0), (to, -1.0), (0.0, 1.0)];
    let prongs = [prong(-1.2, -0.7), prong(0.7, 1.2), prong(-0.2, 0.2)];
    for count in [1, 2, 3] {
        let framed = Lump {
            name: "prongs in a frame",
            framed: false,
            parts: vec![
                bar((-3.0, 3.0), (1.0, 2.0)),
                bar((-3.0, 3.0), (-3.0, -2.0)),
                bar((-3.0, -2.0), (-2.0, 1.0)),
                bar((2.0, 3.0), (-2.0, 1.0)),
                bar((-1.5, 1.5), (-1.5, -1.0)),
            ],
            regions: 1 + count,
        };
        let armed = Lump {
            name: "prongs on an arm",
            framed: false,
            parts: vec![
                bar((-3.0, 2.0), (1.0, 2.0)),
                bar((-3.0, 2.0), (-2.0, -1.0)),
                bar((-3.0, -2.0), (-1.0, 1.0)),
            ],
            regions: 1 + count,
        };
        for mut lump in [framed, armed] {
            let name = lump.name;
            lump.parts.extend(prongs[..count].iter().cloned());
            // Each part last, and first.
            for turn in 0..lump.parts.len() {
                lump.parts.rotate_left(1);
                let solid = lump.build(pose);
                let [all, _] = lump.areas();
                let got = pinned_volume("the solid", &solid, tol()).volume;
                assert!((got - all).abs() < 1e-9, "{name} {turn}: {got} not {all}");
                let low = pose.prism(&bar((-4.0, 4.0), (-4.0, 4.0)), (0.0, 1.0));
                for (a, b) in [(&solid, &low), (&low, &solid)] {
                    let on = made(BooleanOp::Union, a, b, name).body;
                    let got = pinned_volume("the solid", &on, tol()).volume;
                    let want = 64.0 + all;
                    assert!((got - want).abs() < 1e-9, "{name} {turn}: {got} not {want}");
                    if name == "prongs in a frame" {
                        assert_eq!(faces_up_at(&on, 1.0), lump.regions, "{name} {turn}");
                        for at in (1..12).filter(|_| turn == 0) {
                            touch_records_from(at);
                            let again = made(BooleanOp::Union, a, b, name).body;
                            touch_records_from(0);
                            let regions = faces_up_at(&again, 1.0);
                            assert_eq!(regions, lump.regions, "{name} from record {at}");
                        }
                    }
                }
            }
        }
    }
}

/// **What rests on the floor stays on the piece that it rests on**: a ridge lies
/// with its lower edge on the plate, in one of the regions that a plug in a frame
/// makes. Red where a record that names the divided face is not read again.
#[test]
fn a_ridge_that_rests_on_a_region_is_recorded_on_it() {
    let pose = Pose { turned: false };
    let low = pose.prism(&PLATE, (0.0, 1.0));
    let lump = Lump {
        name: "a plug beside ridges",
        framed: true,
        parts: vec![plug(4)],
        regions: 5,
    };
    let solid = lump.build(pose);
    // One in each corner of the hole that is not the frame's, and one outside.
    for at in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (2.5, 0.0)] {
        // Upright from the origin, laid down with its edge at the bottom.
        let ridge = prism_at(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(0.05, 0.1), 0.0),
                (Point2::new(-0.05, 0.1), 0.0),
            ],
            0.0,
            0.1,
            tol(),
        );
        let lie = Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            core::f64::consts::FRAC_PI_2,
        );
        let lie = Affine3::translation(Vec3::new(at.0, at.1 + 0.05, 1.0)) * lie;
        let laid = topo::transform_rigid(
            &finished("a ridge", ridge, tol()),
            &geom_core::test_support::rigid(&lie, tol()),
        );
        let ridge = finished("a ridge", laid.unwrap(), tol());
        let base = with(&low, &ridge, "a ridge on the plate");
        for (a, b) in [(&solid, &base), (&base, &solid)] {
            let built = made(BooleanOp::Union, a, b, "a ridge in a region");
            assert_eq!(faces_up_at(&built.body, 1.0), lump.regions, "{at:?}");
        }
    }
}

/// A plug set in a frame's square hole and both on a plate, the corners that
/// face the hole's two upright sides at `x = 1 + out` and `x = −1`, at the
/// height `along`: the verdicts, the records and how many faces, or `None` where
/// it is refused or a reading escalates.
fn boxed<T>(out: T, along: T, swapped: bool) -> Option<(Vec<Verdict>, Vec<String>, usize)>
where
    T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds,
{
    let tol = Tol::witness();
    let k = T::from_f64;
    let prism = |corners: Vec<(T, T)>, z: At| {
        let sides = corners
            .into_iter()
            .map(|(x, y)| (Point2::new(x, y), k(0.0)));
        finished(
            "a prism",
            prism_at::<T>(sides.collect(), k(z.0), k(z.1 - z.0), tol),
            tol,
        )
    };
    let square = |h: f64| vec![(k(-h), k(-h)), (k(h), k(-h)), (k(h), k(h)), (k(-h), k(h))];
    let bracket = Bracket::open();
    let run = || {
        let body = |r| match r {
            Ok(BooleanResult::Body(b)) => Some(b),
            _ => None,
        };
        let z = (1.0, 2.0);
        let hole = prism(square(1.0), (0.5, 2.5));
        let frame = body(topo::subtract(&prism(square(2.0), z), &hole, tol))?;
        let corners = vec![
            (k(1.0) + out, k(0.2) + along),
            (k(0.0), k(0.5)),
            (k(-1.0), k(0.2) + along),
            (k(0.0), k(-0.5)),
        ];
        let lump = body(topo::union(&frame.body, &prism(corners, z), tol))?;
        let plate = prism(square(3.0), (0.0, 1.0));
        body(if swapped {
            topo::union(&plate, &lump.body, tol)
        } else {
            topo::union(&lump.body, &plate, tol)
        })
    };
    let built = run();
    let log = bracket.finish();
    let built = built.filter(|_| log.escalations.is_empty())?;
    let records = built.contacts().rows();
    let records = records.iter().map(|r| format!("{:?}", r.record)).collect();
    Some((log.verdicts, records, built.body.faces().count()))
}

/// What a union decides, and how many readings it leaves open.
type Read = (Vec<Verdict>, usize);

/// Two prongs from a bar to one point of another's side, `along` it from the
/// middle, their feet with it or held (`leans`), the two bars joined by an arm or
/// `framed`; then the lump on a plate: how the last union of the lump and the one
/// with the plate read, then the records of both and how many faces.
fn combed<T>(along: T, framed: bool, leans: bool) -> ([Read; 2], Vec<String>, usize)
where
    T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds,
{
    let tol = Tol::witness();
    let k = T::from_f64;
    let prism = |corners: Vec<(T, T)>, z: At| {
        let sides = corners
            .into_iter()
            .map(|(x, y)| (Point2::new(x, y), k(0.0)));
        let body = prism_at::<T>(sides.collect(), k(z.0), k(z.1 - z.0), tol);
        finished("a prism", body, tol)
    };
    let bar = |x: At, y: At| {
        let corners = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
        corners.map(|(x, y)| (k(x), k(y))).to_vec()
    };
    let foot = |x: f64| (if leans { k(x) } else { k(x) + along }, k(-1.0));
    let prong = |from: f64, to: f64| vec![foot(from), foot(to), (along, k(1.0))];
    let unite = |a: &AtRestBody<T>, b: &AtRestBody<T>| match topo::union(a, b, tol) {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("a comb: {other:?}"),
    };
    let z = (1.0, 2.0);
    let mut parts = if framed {
        vec![
            bar((-3.0, 3.0), (-3.0, -2.0)),
            bar((-3.0, -2.0), (-2.0, 1.0)),
            bar((2.0, 3.0), (-2.0, 1.0)),
            bar((-1.5, 1.5), (-1.5, -1.0)),
        ]
    } else {
        vec![
            bar((-3.0, 2.0), (-2.0, -1.0)),
            bar((-3.0, -2.0), (-1.0, 1.0)),
        ]
    };
    parts.extend([prong(-1.2, -0.7), prong(0.7, 1.2)]);
    let lump = (parts.into_iter().map(|part| prism(part, z)))
        .reduce(|lump, part| unite(&lump, &part).body)
        .unwrap();
    let (last, plate) = (
        prism(bar((-3.0, 3.0), (1.0, 2.0)), z),
        prism(bar((-4.0, 4.0), (-4.0, 4.0)), (0.0, 1.0)),
    );
    let read = |a: &AtRestBody<T>, b: &AtRestBody<T>| {
        let bracket = Bracket::open();
        let built = unite(a, b);
        (built, bracket.finish())
    };
    let (lump, of_lump) = read(&lump, &last);
    let (on, of_plate) = read(&lump.body, &plate);
    let records = [&lump, &on].map(|built| {
        let rows = built.contacts().rows().iter();
        rows.map(|r| format!("{:?}", r.record)).collect::<Vec<_>>()
    });
    let faces = on.body.faces().count();
    let logs = [of_lump, of_plate].map(|log| (log.verdicts, log.escalations.len()));
    (logs, records.concat(), faces)
}

/// **A touch that is tried and stands leaves over a box the record that each
/// member leaves**, verdict for verdict: two corners that slide together along the
/// edge that they meet. In a frame the lump is two solids, and the union with the
/// plate leaves more open over the box than at a member, before it comes to the
/// touches
/// (`work/selftouch/a-lump-of-two-solids-that-meet-at-one-point-three-ways-stays-open-over-a-box-on-a-plate.md`).
#[test]
fn prongs_that_slide_along_the_edge_they_meet_read_alike_over_a_box() {
    let half = 1e-6 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    for (framed, leans) in [(false, false), (false, true), (true, false)] {
        let whole = over((-half, half), |along| combed(along, framed, leans));
        for along in [-half, 0.0, half] {
            let member = combed(along, framed, leans);
            let at = format!("at {along:e}, framed {framed}, leaning {leans}");
            assert_eq!(member.1, whole.1, "{at}: the records");
            assert_eq!(member.2, whole.2, "{at}: the faces");
            let alike = if framed { 1 } else { 2 };
            for (own, over) in member.0.iter().zip(&whole.0).take(alike) {
                assert_eq!((own.1, over.1), (0, 0), "{at}: what is open");
                let parts = own.0.iter().zip(&over.0).position(|(a, b)| a != b);
                let read = [own.0.len(), over.0.len()];
                assert!(
                    parts.is_none() && read[0] == read[1],
                    "{at}: {read:?} verdicts, apart at {parts:?}"
                );
            }
            let open = [member.0[1].1, whole.0[1].1];
            assert_eq!(
                open[0] < open[1],
                framed,
                "{at}: {open:?} open on the plate"
            );
        }
    }
}

/// `f` of a symbol over the range from `lo` to `hi`.
pub(crate) fn over<R>((lo, hi): At, f: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let read = || {
        let name = ParamSymbol::new(test_utils::symbol_id("loop_touch"));
        f(Sym::param_over(name, Interval::from_bounds(lo, hi), lo, hi))
    };
    with_session(budget, read).0
}

/// **Over a box the touch is the record's verdict**: a plug that slides along
/// the sides it touches is divided over the box as at each member, verdict for
/// verdict.
#[test]
fn a_plug_that_slides_along_the_sides_it_touches_is_divided_over_a_box() {
    // Some readings are off by the width's square, which has to stay under the band.
    let half = 1e-6 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    for swapped in [false, true] {
        let whole = over((-half, half), |along| {
            boxed(Real::from_f64(0.0), along, swapped)
        });
        let whole = whole.unwrap();
        for along in [-half, 0.0, half] {
            let member = boxed(0.0, along, swapped).unwrap();
            assert_eq!(member.1, whole.1, "at {along:e}: the records");
            assert_eq!(member.2, whole.2, "at {along:e}: the faces");
            let parts = member.0.iter().zip(&whole.0).position(|(a, b)| a != b);
            assert!(
                parts.is_none() && member.0.len() == whole.0.len(),
                "at {along:e}, swapped {swapped}: {} verdicts against {}, apart at {parts:?}",
                member.0.len(),
                whole.0.len()
            );
        }
    }
}
