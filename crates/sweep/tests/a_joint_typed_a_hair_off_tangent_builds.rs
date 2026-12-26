//! **A joint a hair off tangent is an edge like any other** (DESIGN
//! `[edges]`, `[topology.tiers]`). A line into an arc drawn tangent to it,
//! its corners rounded to a few places, meets the arc at an angle the band
//! may leave neither a corner nor a tangency. The two walls run on to
//! opposite sides of the edge between them, so they part at any angle, and
//! the body builds, is embedded, and is cut and joined beside the edge. The
//! edge stores the row both walls share, and whether it is a corner is
//! asked by the reader that needs it, which refuses where it is undecided.
//!
//! Where the walls stand over each other instead, a thin blade, nothing
//! runs on and the angle decides as it did.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_brep::{CurveSelector, EdgeDescription};
use geom_core::{Arc2, Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::test_support::{brick, split_plane};
use topo::{AtRestBody, Body, EdgeKey};

/// One sketch: a line `l` long, an arc of radius `r` through `s` radians
/// that leaves it tangent, and two lines home, turned by `turn`.
#[derive(Clone, Copy, Debug)]
struct Sketch {
    l: f64,
    r: f64,
    s: f64,
    turn: f64,
}

/// `v` rounded to a multiple of `quantum`.
fn typed(v: f64, quantum: f64) -> f64 {
    let places = (1.0 / quantum).round();
    (v * places).round() / places
}

impl Sketch {
    /// The joint between the line and the arc, typed to `quantum`.
    fn joint(self, quantum: f64) -> Point2<f64> {
        let (sin, cos) = self.turn.sin_cos();
        Point2::new(typed(-self.l * sin, quantum), typed(self.l * cos, quantum))
    }

    /// The sketch with every corner rounded to a multiple of `quantum`: the
    /// arc keeps its radius and runs through its rounded ends, moved by
    /// `(x, 0)`. `None` where the profile refuses it.
    fn typed(self, quantum: f64, x: f64, tol: Tol) -> Option<ValidatedProfile<f64>> {
        let Self { l, r, s, turn } = self;
        let [a, p, q, z] = [
            (0.0, 0.0),
            (0.0, l),
            (r * s.cos() - r, l + r * s.sin()),
            (r * s.cos() - r - 0.3, 0.0),
        ]
        .map(|(x, y): (f64, f64)| {
            let (sin, cos) = turn.sin_cos();
            Point2::new(
                typed(x * cos - y * sin, quantum),
                typed(x * sin + y * cos, quantum),
            )
        })
        .map(|p| Point2::new(p.x + x, p.y));
        through([a, p, q, z], r, tol)
    }
}

/// The loop through four corners, an arc of radius `r` from the second to
/// the third and lines elsewhere. `None` where the profile refuses it.
fn through([a, p, q, z]: [Point2<f64>; 4], r: f64, tol: Tol) -> Option<ValidatedProfile<f64>> {
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    let chord = dx.hypot(dy);
    let off = (r * r - chord * chord / 4.0).sqrt();
    let arc = Arc2 {
        centre: Point2::new(
            f64::midpoint(p.x, q.x) - dy / chord * off,
            f64::midpoint(p.y, q.y) + dx / chord * off,
        ),
        radius: r,
        sweep: 2.0 * (chord / 2.0 / r).asin(),
    };
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (a, Segment::Line),
            (p, Segment::Arc(arc)),
            (q, Segment::Line),
            (z, Segment::Line),
        ])],
    )
    .validate(tol)
    .ok()
}

/// The quanta a sketch is typed to: from ε up by tens to 0.1 mm, which at
/// ε = 1e-9 is nine places down to four.
fn quanta(tol: Tol) -> Vec<f64> {
    (0..6)
        .map(|k| tol.eps() * 10_f64.powi(k))
        .filter(|&q| q <= 1.0001e-4)
        .collect()
}

/// Every sketch of the scan.
fn scan() -> Vec<Sketch> {
    let mut all = vec![];
    for l in [0.05, 0.2, 1.0] {
        for r in [0.02, 0.05, 0.2, 1.0, 5.0] {
            for s in [0.3, 0.7, 1.2] {
                for turn in [0.0, 0.3, 0.7, 1.1] {
                    all.push(Sketch { l, r, s, turn });
                }
            }
        }
    }
    all
}

/// The scan's few that the fast set reads: a tight arc, and a slack one
/// off a short line.
fn few() -> Vec<Sketch> {
    [(0.05, 0.05, 0.7, 0.3), (0.05, 1.0, 0.7, 0.0)]
        .map(|(l, r, s, turn)| Sketch { l, r, s, turn })
        .to_vec()
}

/// The one body that the fast set's dearer rows read: the tight arc, typed
/// to the coarsest quantum.
fn one(tol: Tol) -> (Vec<Sketch>, Vec<f64>) {
    (
        few()[..1].to_vec(),
        quanta(tol).split_off(quanta(tol).len() - 1),
    )
}

const DEPTH: f64 = 0.5;

fn extruded(profile: &ValidatedProfile<f64>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let depth = Extrusion::straight(DEPTH, ExtrudeSide::Along);
    extrude(profile, depth, tol)
        .map(|e| e.body)
        .map_err(|e| format!("extrude: {e:?}"))
}

/// Every sketch of `sketches` that the profile takes, typed to every
/// quantum of `quanta`, given to `read`; the refusals it returns, with how many were
/// read.
fn over(
    (sketches, quanta): (&[Sketch], &[f64]),
    tol: Tol,
    mut read: impl FnMut(Sketch, f64, AtRestBody<f64>) -> Result<(), String>,
) -> (usize, Vec<String>) {
    let (mut asked, mut refused) = (0, vec![]);
    for &quantum in quanta {
        for &sketch in sketches {
            let Some(profile) = sketch.typed(quantum, 0.0, tol) else {
                continue;
            };
            asked += 1;
            if let Err(why) = extruded(&profile, tol).and_then(|b| read(sketch, quantum, b)) {
                let why: String = why.chars().take(400).collect();
                refused.push(format!("{sketch:?} at {quantum:e}: {why}"));
            }
        }
    }
    (asked, refused)
}

/// No sketch refused, and some were asked.
fn none_refused((asked, refused): (usize, Vec<String>)) {
    assert!(asked > 0, "every sketch refused as a profile");
    let shown = refused[..refused.len().min(12)].join("\n");
    assert!(
        refused.is_empty(),
        "{} of {asked} refused:\n{shown}",
        refused.len()
    );
}

fn at_rest(body: &Body<f64>, tol: Tol) -> Result<(), String> {
    topo::validate_geometric(body, tol).map_err(|e| format!("tier 3: {e:?}"))
}

/// The edges of `body` whose two ends stand on the joint `at`.
fn joints(body: &Body<f64>, at: Point2<f64>) -> Vec<EdgeKey> {
    body.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b].into_iter().all(|v| {
                let p = topo::readback::vertex_point(body, v).unwrap();
                (p.x - at.x).hypot(p.y - at.y) < 1e-5
            }) && a != b
        })
        .collect()
}

/// Every piece of the joint states the row its two walls share.
fn joint_is_the_shared_row(body: &Body<f64>, at: Point2<f64>) -> Result<(), String> {
    let joints = joints(body, at);
    if joints.is_empty() {
        return Err("no edge stands on the joint".into());
    }
    for edge in joints {
        let stored = body.edge(edge).unwrap().certified().unwrap().description();
        if !matches!(
            stored,
            EdgeDescription::Intersection {
                selector: CurveSelector::Structural(_),
                ..
            }
        ) {
            return Err(format!("{edge} stores {stored:?}"));
        }
    }
    Ok(())
}

fn builds(sketches: &[Sketch]) {
    let tol = Tol::witness();
    none_refused(over((sketches, &quanta(tol)), tol, |sketch, q, body| {
        at_rest(&body, tol)?;
        joint_is_the_shared_row(&body, sketch.joint(q))
    }));
}

/// **Every sketch the profile takes extrudes**, whatever its joint's angle.
#[test]
fn a_typed_tangent_joint_extrudes() {
    builds(&few());
}

/// The same over the whole scan.
#[test]
fn every_typed_tangent_joint_extrudes() {
    builds(&scan());
}

/// `body` meets itself only where its boundary says so.
fn embeds(body: &AtRestBody<f64>, tol: Tol) -> Result<(), String> {
    let report = embedded(
        &body.geometric(),
        body.faces().map(|(f, _)| f).collect(),
        Band::linear(tol).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    match report.verdict {
        Embedding::Embedded => Ok(()),
        other => Err(format!("embedding: {other:?}")),
    }
}

/// **Its walls part at first order**, with no rate conceded beside the
/// edge: the body is read embedded.
#[test]
fn a_typed_tangent_joints_walls_are_embedded() {
    let tol = Tol::witness();
    let (sketches, quanta) = one(tol);
    none_refused(over((&sketches, &quanta), tol, |_, _, body| {
        embeds(&body, tol)
    }));
}

/// The same over the whole scan.
#[test]
fn every_typed_tangent_joints_walls_are_embedded() {
    let tol = Tol::witness();
    none_refused(over((&scan(), &quanta(tol)), tol, |_, _, body| {
        embeds(&body, tol)
    }));
}

/// `body` cut and joined beside its joint, both ways round, each result at
/// rest with the joint's rows as they were.
fn worked(
    body: &AtRestBody<f64>,
    (sketch, quantum): (Sketch, f64),
    tol: Tol,
) -> BTreeMap<&'static str, String> {
    let at = sketch.joint(quantum);
    let along = Vec3::new(-sketch.turn.sin(), sketch.turn.cos(), 0.0);
    // Each plane stands clear of square to the walls: a plane a hair off
    // square to a face's straight side is its own undecided reading at the
    // point it cuts there, whatever the body's joints.
    let turned = |v: Vec3<f64>| {
        let (sin, cos) = 0.2_f64.sin_cos();
        Vec3::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos, v.z)
    };
    let room = 0.3 * sketch.l.min(sketch.r * sketch.s);
    let mut refused = BTreeMap::new();
    let mut ask = |name, got: Result<(), String>| {
        if let Err(why) = got {
            refused.insert(name, why);
        }
    };
    let beside = |d: f64| Point3::new(at.x - along.x * d, at.y - along.y * d, 0.0);
    for (name, origin, normal) in [
        (
            "split across",
            Point3::new(0.0, 0.0, 0.2),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        ("split beside", beside(room), turned(along)),
        ("split 0.1 mm beside", beside(1e-4), turned(along)),
        (
            "split aslant",
            Point3::new(at.x, at.y, 0.2),
            turned(Vec3::new(along.x, along.y, 1.0)),
        ),
    ] {
        let cut = topo::split(body, &split_plane(origin, normal, tol), tol);
        ask(
            name,
            cut.map_err(|e| format!("{e:?}")).and_then(|cut| {
                for part in [&cut.above, &cut.below] {
                    if let topo::SplitPart::Body(half) = part {
                        at_rest(half, tol)?;
                        if !joints(half, at).is_empty() {
                            joint_is_the_shared_row(half, at)?;
                        }
                    }
                }
                Ok(())
            }),
        );
    }
    let block = brick::<f64>(
        (at.x - room, at.x + room),
        (at.y - room, at.y + room),
        (0.2, 0.3),
        tol,
    );
    let block = topo::finish(topo::Built::of(block), tol).unwrap();
    let mut joined = |name, got: Result<topo::BooleanResult<f64>, topo::BooleanError>| {
        ask(
            name,
            got.map_err(|e| format!("{e:?}")).and_then(|got| {
                let whole = got.body().ok_or("nothing is left")?;
                at_rest(&whole.body, tol)?;
                joint_is_the_shared_row(&whole.body, at)
            }),
        );
    };
    joined("subtract", topo::subtract(body, &block, tol));
    joined("intersect", topo::intersect(body, &block, tol));
    joined("intersect, turned", topo::intersect(&block, body, tol));
    // A union buries the joint only between the block's two levels.
    joined("union", topo::union(body, &block, tol));
    joined("union, turned", topo::union(&block, body, tol));
    refused
}

fn stands_worked(asked: (&[Sketch], &[f64]), tol: Tol) {
    none_refused(over(asked, tol, |sketch, q, body| {
        let refused = worked(&body, (sketch, q), tol);
        if refused.is_empty() {
            Ok(())
        } else {
            Err(format!("{refused:?}"))
        }
    }));
}

/// **A body with such a joint is split, cut and joined beside it**, and the
/// joint keeps the row it states.
#[test]
fn a_typed_tangent_joint_is_worked_beside() {
    let tol = Tol::witness();
    let (sketches, quanta) = one(tol);
    stands_worked((&sketches, &quanta), tol);
}

/// The same over the scan's unturned sketches and one turn.
#[test]
fn every_typed_tangent_joint_is_worked_beside() {
    let some: Vec<_> = scan()
        .into_iter()
        .filter(|s| s.turn == 0.0 || s.turn == 0.7)
        .collect();
    let tol = Tol::witness();
    stands_worked((&some, &quanta(tol)), tol);
}

/// `body` cut across at `z = 0.2`.
fn halves(body: &AtRestBody<f64>, tol: Tol) -> Result<[AtRestBody<f64>; 2], String> {
    let plane = split_plane(Point3::new(0.0, 0.0, 0.2), Vec3::new(0.0, 0.0, 1.0), tol);
    let cut = topo::split(body, &plane, tol).map_err(|e| format!("{e:?}"))?;
    match (cut.above, cut.below) {
        (topo::SplitPart::Body(a), topo::SplitPart::Body(b)) => Ok([a, b]),
        _ => Err("a half is missing".into()),
    }
}

/// `body` cut across and joined again in either order: each time the joint
/// is one edge, stating the row its walls share.
fn rejoins(body: &AtRestBody<f64>, at: Point2<f64>, tol: Tol) -> Result<(), String> {
    let [a, b] = halves(body, tol)?;
    for (a, b) in [(&a, &b), (&b, &a)] {
        let whole = topo::union(a, b, tol).map_err(|e| format!("{e:?}"))?;
        let whole = &whole.body().ok_or("no union")?.body;
        at_rest(whole, tol)?;
        joint_is_the_shared_row(whole, at)?;
        let n = joints(whole, at).len();
        if n != 1 {
            return Err(format!("the joint is {n} edges"));
        }
    }
    Ok(())
}

/// **Cut across and joined again, a decided joint is one edge**.
#[test]
fn a_joint_cut_across_and_joined_again_is_one_edge() {
    let tol = Tol::witness();
    let (sketches, quanta) = one(tol);
    none_refused(over((&sketches, &quanta), tol, |sketch, q, body| {
        rejoins(&body, sketch.joint(q), tol)
    }));
}

/// **So is an undecided one**: its two pieces lie on one line, which the
/// join reads off their carriers, since the walls do not say that they
/// cross.
#[test]
fn an_undecided_joint_cut_across_and_joined_again_is_one_edge() {
    let tol = Tol::witness();
    for (body, joint, at) in undecided(tol) {
        rejoins(&body, at, tol).unwrap_or_else(|e| panic!("{joint:?}: {e}"));
    }
}

/// `body` against a block it stands on and a block over its middle, each
/// operation with `body` first and with the block first. A refusal is
/// named by its operation and its order.
fn either_first(body: &AtRestBody<f64>, at: Point2<f64>, tol: Tol) -> Result<(), String> {
    let block = |z| {
        let brick = brick::<f64>((-9.0, 9.0), (-9.0, 9.0), z, tol);
        topo::finish(topo::Built::of(brick), tol).unwrap()
    };
    let (under, over) = (block((-1.0, 0.0)), block((0.25, 1.0)));
    for (name, got) in [
        ("body ∪ block", topo::union(body, &under, tol)),
        ("block ∪ body", topo::union(&under, body, tol)),
        ("body ∖ block", topo::subtract(body, &over, tol)),
        ("block ∖ body", topo::subtract(&over, body, tol)),
        ("body ∩ block", topo::intersect(body, &over, tol)),
        ("block ∩ body", topo::intersect(&over, body, tol)),
    ] {
        let got = got.map_err(|e| format!("{name}: {e:?}"))?;
        let whole = got.body().ok_or(format!("{name}: nothing is left"))?;
        at_rest(&whole.body, tol).map_err(|e| format!("{name}: {e}"))?;
        joint_is_the_shared_row(&whole.body, at).map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}

/// **No operation reads the order of its operands**: the operand whose edges
/// are written again into the other's body is read no differently.
#[test]
fn an_operation_takes_a_typed_tangent_joint_in_either_operand() {
    let tol = Tol::witness();
    let (sketches, quanta) = one(tol);
    none_refused(over((&sketches, &quanta), tol, |sketch, q, body| {
        either_first(&body, sketch.joint(q), tol)
    }));
}

/// The same over the scan's unturned sketches and one turn, typed to the
/// two finest quanta and the coarsest.
#[test]
fn every_operation_takes_a_typed_tangent_joint_in_either_operand() {
    let some: Vec<_> = scan()
        .into_iter()
        .filter(|s| s.turn == 0.0 || s.turn == 0.7)
        .collect();
    let tol = Tol::witness();
    let all = quanta(tol);
    let quanta = [all[0], all[1], all[all.len() - 1]];
    none_refused(over((&some, &quanta), tol, |sketch, q, body| {
        either_first(&body, sketch.joint(q), tol)
    }));
}

/// **A joint the profile reads tangent is no different**: a line 0.05 long
/// into an arc of radius 1, its end a quarter of ε aside. The walls' angle is
/// in the band at the arc's radius, and either operand may hold them.
#[test]
fn a_joint_a_quarter_of_the_tolerance_aside_is_taken_in_either_operand() {
    let tol = Tol::witness();
    let sketch = Sketch {
        l: 0.05,
        r: 1.0,
        s: 0.7,
        turn: 0.0,
    };
    let Sketch { l, r, s, .. } = sketch;
    let at = Point2::new(0.25 * tol.eps(), l);
    let profile = through(
        [
            Point2::new(0.0, 0.0),
            at,
            Point2::new(r * s.cos() - r, l + r * s.sin()),
            Point2::new(r * s.cos() - r - 0.3, 0.0),
        ],
        r,
        tol,
    )
    .expect("the profile validates");
    let body = extruded(&profile, tol).unwrap();
    joint_is_the_shared_row(&body, at).unwrap();
    let marks = topo::contact_marks(&body, tol).unwrap();
    assert_eq!(marks[joints(&body, at)[0]], topo::ContactMark::Unmarked);
    either_first(&body, at, tol).unwrap();
}

/// Every sketch of [`few`] at every quantum whose joint's class is not
/// decided, with that joint and where it stands; at least one is.
fn undecided(tol: Tol) -> Vec<(AtRestBody<f64>, EdgeKey, Point2<f64>)> {
    let band = Band::linear(tol).unwrap();
    let mut found = vec![];
    let (_, refused) = over((&few(), &quanta(tol)), tol, |sketch, q, body| {
        let at = sketch.joint(q);
        let joint = joints(&body, at)[0];
        let wedge = topo::edge_wedge(&body, joint, band).unwrap();
        if wedge.is_undecided() {
            found.push((body, joint, at));
        }
        Ok(())
    });
    assert!(refused.is_empty(), "{refused:?}");
    assert!(!found.is_empty(), "every joint's class is decided");
    found
}

/// **Whether the joint is a corner is asked by whoever needs it, and
/// refused there.** A fillet of it refuses, saying what would let it answer,
/// and so does a cap's loop read joint by joint, while the body is at rest.
#[test]
fn an_undecided_joint_refuses_the_reader_of_its_class_alone() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for (body, joint, _) in undecided(tol) {
        let marks = topo::contact_marks(&body, tol).unwrap();
        assert_eq!(
            marks[joint],
            topo::ContactMark::Unmarked,
            "no class is told"
        );
        assert_eq!(
            topo::query::edge_turn(&body, joint),
            Err(topo::query::TurnUnread::Undecided),
            "nor which way it turns"
        );
        let refused = sweep::blend::fillet_edges(&body, &[joint], 1e-3, tol)
            .map(|_| ())
            .expect_err("a fillet needs the class")
            .render(geom_brep::recourse::Reading::Build);
        assert!(
            refused.contains(sweep::blend::FILLET3_WEDGE_RECOURSE),
            "{refused}"
        );
        let cap = body.faces().map(|(f, _)| f).find(|&f| {
            let [a, b] = topo::edge_faces(&body, joint);
            f != a
                && f != b
                && body.face(f).unwrap().half_edges().len() == 4
                && topo::face_loop_joints(&body, f, band).is_err()
        });
        assert!(cap.is_some(), "a cap's loop turns at the joint, undecided");
    }
}

/// **The refusal's way out is one**: the same line and arc with the joint
/// turned to a corner fillets there.
#[test]
fn a_joint_turned_to_a_corner_fillets() {
    let tol = Tol::witness();
    let (l, r) = (0.05_f64, 0.05_f64);
    let joint = Point2::new(0.0, l);
    let centre = Point2::new(-r, l);
    let arc = Arc2 {
        centre,
        radius: r,
        sweep: 0.7,
    };
    let (sin, cos) = arc.sweep.sin_cos();
    let far = Point2::new(centre.x + r * cos, centre.y + r * sin);
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (Point2::new(-0.02, 0.0), Segment::Line),
            (joint, Segment::Arc(arc)),
            (far, Segment::Line),
            (Point2::new(-0.3, 0.0), Segment::Line),
        ])],
    )
    .validate(tol)
    .unwrap();
    let body = extruded(&profile, tol).unwrap();
    let edge = joints(&body, joint)[0];
    sweep::blend::fillet_edges(&body, &[edge], 1e-3, tol)
        .unwrap_or_else(|e| panic!("a corner fillets: {e}"));
}

/// The sketch turned about an axis past its reach: a whole turn, and a part
/// of one with its two caps.
fn turned((sketches, quanta): (&[Sketch], &[f64]), revolution: Revolution<f64>, tol: Tol) {
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let (mut asked, mut refused) = (0, vec![]);
    for &quantum in quanta {
        for &sketch in sketches {
            // Past the arc's whole circle, so that it turns to a ring torus.
            let Some(profile) = sketch.typed(quantum, 8.0 + 2.0 * sketch.r, tol) else {
                continue;
            };
            asked += 1;
            let got = revolve(&profile, axis, revolution, tol)
                .map_err(|e| format!("revolve: {e:?}"))
                .and_then(|r| {
                    at_rest(&r.body, tol)?;
                    embeds(&r.body, tol)
                });
            if let Err(why) = got {
                let why: String = why.chars().take(400).collect();
                refused.push(format!("{sketch:?} at {quantum:e}: {why}"));
            }
        }
    }
    none_refused((asked, refused));
}

/// **A revolved joint is a curved edge**, a circle between two walls, and
/// its body builds and is embedded.
#[test]
fn a_typed_tangent_joint_revolves_whole() {
    let tol = Tol::witness();
    let (sketches, quanta) = one(tol);
    turned((&sketches, &quanta), Revolution::Full, tol);
}

/// The same, a part of a turn.
#[test]
fn a_typed_tangent_joint_revolves_in_part() {
    let tol = Tol::witness();
    let (sketches, quanta) = one(tol);
    turned((&sketches, &quanta), Revolution::Partial(1.0), tol);
}

/// The same over the scan's two turns, whole and in part.
#[test]
fn every_typed_tangent_joint_revolves() {
    let some: Vec<_> = scan()
        .into_iter()
        .filter(|s| s.turn == 0.0 || s.turn == 0.7)
        .collect();
    let tol = Tol::witness();
    turned((&some, &quanta(tol)), Revolution::Full, tol);
    turned((&some, &quanta(tol)), Revolution::Partial(1.0), tol);
}

/// Two arcs leave the origin `theta` apart, both bending up, and a line
/// closes the blade between them.
fn blade(k1: f64, k2: f64, theta: f64) -> Profile<f64> {
    let (r1, r2) = (1.0 / k1, 1.0 / k2);
    let o = Point2::new(0.0, 0.0);
    let c1 = Point2::new(0.0, r1);
    let c2 = Point2::new(-theta.sin() * r2, theta.cos() * r2);
    let at = |c: Point2<f64>, r: f64| {
        let x: f64 = 0.3;
        Point2::new(x, c.y - (r * r - (x - c.x).powi(2)).sqrt())
    };
    let (p1, p2) = (at(c1, r1), at(c2, r2));
    let angle = |c: Point2<f64>, p: Point2<f64>| (p.y - c.y).atan2(p.x - c.x);
    let arc = |centre, radius, from, to| {
        Segment::Arc(Arc2 {
            centre,
            radius,
            sweep: angle(centre, to) - angle(centre, from),
        })
    };
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (o, arc(c1, r1, o, p1)),
            (p1, Segment::Line),
            (p2, arc(c2, r2, p2, o)),
        ])],
    )
}

/// **A blade is asked its angle as before**: its two walls stand over each
/// other, so nothing runs on, and an angle within the band refuses. The same
/// angle clear of the band builds.
#[test]
fn a_thin_blade_in_the_band_still_refuses() {
    let tol = Tol::witness();
    let got = |times: f64| {
        let profile = blade(1.0, 2.0, times * tol.eps())
            .validate(tol)
            .map_err(|e| format!("profile: {e:?}"))?;
        extruded(&profile, tol)
    };
    for times in [3.0, 5.0] {
        let why = got(times).map(|_| ()).expect_err("a blade in the band");
        assert!(
            why.contains("Sliver") || why.contains("profile"),
            "{times}: {why}"
        );
    }
    got(1e4).expect("a blade past the band");
}

#[test]
fn zz_rejoin_scan() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut t =
        std::collections::BTreeMap::<(&str, bool), (usize, usize, BTreeMap<String, usize>)>::new();
    over((&scan(), &quanta(tol)), tol, |sketch, q, body| {
        let at = sketch.joint(q);
        let joint = joints(&body, at)[0];
        let v = topo::edge_wedge(&body, joint, band).unwrap();
        let open = v.is_undecided();
        let lift = |z: f64| {
            let m = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, z)).unwrap();
            topo::finish(
                topo::Built::of(topo::transform_rigid(&body, &m).unwrap()),
                tol,
            )
            .unwrap()
        };
        let mut tally = |name, r: Result<(), String>| {
            let e = t.entry((name, open)).or_default();
            e.1 += 1;
            if let Err(why) = r {
                e.0 += 1;
                let why: String = why
                    .chars()
                    .filter(|c| !c.is_ascii_digit())
                    .take(150)
                    .collect();
                *e.2.entry(why).or_default() += 1;
            }
        };
        tally("rejoin", rejoins(&body, at, tol));
        fn on<B>(r: Result<B, topo::BooleanError>) -> Result<(), String> {
            r.map(|_| ()).map_err(|e| format!("{e:?}"))
        }
        if sketch.turn == 0.0 || sketch.turn == 0.7 {
            let (stacked, half) = (lift(DEPTH), lift(DEPTH / 2.0));
            tally("stacked", on(topo::union(&body, &stacked, tol)));
            tally(
                "half",
                on(topo::union(&body, &half, tol)).and(on(topo::subtract(&body, &half, tol))),
            );
        }
        Ok(())
    });
    let mut out = String::new();
    for ((name, open), (refused, tried, why)) in t {
        out += &format!("SCAN {name} open={open} {refused}/{tried}\n");
        for (w, n) in why {
            out += &format!("    {n} {w}\n");
        }
    }
    panic!("{out}");
}

#[test]
fn zz_shell_scan() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut t = std::collections::BTreeMap::<
        (&str, bool),
        (usize, usize, BTreeMap<String, (usize, String)>),
    >::new();
    over((&scan(), &quanta(tol)), tol, |sketch, q, body| {
        if sketch.turn != 0.0 && sketch.turn != 0.7 {
            return Ok(());
        }
        let at = sketch.joint(q);
        let joint = joints(&body, at)[0];
        let v = topo::edge_wedge(&body, joint, band).unwrap();
        let open = matches!(v, geom_brep::WedgeVerdict::InBand(_));
        let m = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, DEPTH / 2.0)).unwrap();
        let half = topo::finish(
            topo::Built::of(topo::transform_rigid(&body, &m).unwrap()),
            tol,
        )
        .unwrap();
        for (name, r) in [
            (
                "shell",
                topo::shell(&body, 0.002, tol, geom_core::WorkAllowance::default())
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}")),
            ),
            (
                "half",
                topo::union(&body, &half, tol)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}")),
            ),
        ] {
            let e = t.entry((name, open)).or_default();
            e.1 += 1;
            if let Err(why) = r {
                e.0 += 1;
                let key: String = why
                    .chars()
                    .filter(|c| !c.is_ascii_digit())
                    .take(170)
                    .collect();
                let e = e.2.entry(key).or_insert((
                    0,
                    format!(
                        "{sketch:?} at {q:e}: {}",
                        why.chars().take(900).collect::<String>()
                    ),
                ));
                e.0 += 1;
            }
        }
        Ok(())
    });
    let mut out = String::new();
    for ((name, open), (refused, tried, why)) in t {
        out += &format!("SHL {name} open={open} {refused}/{tried}\n");
        for (_, (n, w)) in why {
            out += &format!("SHL    {n} {w}\n");
        }
    }
    panic!("{out}");
}

#[test]
fn zz_cube() {
    let tol = Tol::witness();
    let cube = topo::finish(
        topo::Built::of(topo::test_support::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            tol,
        )),
        tol,
    )
    .unwrap();
    let mut out = String::new();
    for k in [1.0, 3.0, 5.0, 10.0, 15.0, 30.0, 100.0] {
        let t = k * tol.eps();
        for n in [Vec3::new(t, 0.0, 1.0), Vec3::new(t, t, 1.0)] {
            let r = topo::split(&cube, &split_plane(Point3::new(0.5, 0.5, 0.4), n, tol), tol);
            out += &format!(
                "SCAN cube {k} {}: {}\n",
                n.y != 0.0,
                format!("{:?}", r.map(|_| ()))
                    .chars()
                    .take(200)
                    .collect::<String>()
            );
        }
    }
    panic!("{out}");
}
