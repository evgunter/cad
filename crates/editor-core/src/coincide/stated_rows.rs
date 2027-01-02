//! What the mates state ([`Stated`]), over random documents: each statement
//! is a fact of where the copies stand, today and with every number of the
//! document moved by its own amount. A class is what its statements join, so
//! where each is true at any numbers, no class holds two poses that a number
//! alone lays on each other. Nothing is replayed, so a run is quick and
//! every statement of a document is looked at.

use super::*;
use crate::eval::bound_pose;
use crate::mate::{Mate, MateSense, Sensed};
use crate::pose::{PoseDef, PoseRole, PoseValue, RoleRead};
use crate::test_support::{ang, body_of, len};
use crate::{
    Coord, DocEdit, EvalOptions, Evaluation, Formula, LoopProgram, Operand, OperandSlot,
    Orientation, ProfileDoc, SignedAxis, StableName, TargetAxis, VarKind,
};
use geom_core::Tol;
use geom_core::linalg::{Affine3, Point3, Vec3};

/// Numbers from a seed (`splitmix64`).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }

    fn of<T: Clone>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())].clone()
    }

    fn coin(&mut self) -> bool {
        self.below(2) == 0
    }

    /// A number in `-1..1`.
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }
}

/// A flag or a pivot of a body, by the cells it is written with.
#[derive(Clone)]
enum Of {
    Flag(StableName, StableName),
    /// A face's plane cut by another's, the first turned over or not.
    Cut(StableName, StableName, bool),
    Pivot(StableName),
    PivotAt(StableName, StableName),
}

impl Of {
    fn kind(&self) -> VarKind {
        match self {
            Self::Flag(..) | Self::Cut(..) => VarKind::Flag,
            Self::Pivot(_) | Self::PivotAt(..) => VarKind::Pivot,
        }
    }
}

fn pose(def: PoseDef<Operand, Formula>) -> Operand {
    Operand::Pose(Box::new(def))
}

fn cell(body: &Operand, name: &StableName) -> Operand {
    Operand::select(crate::BodyRead::plain(body.clone()), vec![name.clone()])
}

/// `of`, read off `body`.
fn read(body: &Operand, of: &Of) -> Operand {
    let at = |name| cell(body, name);
    pose(match of {
        Of::Flag(face, edge) => PoseDef::Flag {
            face: at(face),
            edge: at(edge),
        },
        Of::Cut(face, by, over) => {
            let whole = pose(PoseDef::Plane { face: at(face) });
            let whole = if *over { flip(whole) } else { whole };
            PoseDef::Cut {
                pose: whole.into(),
                by: pose(PoseDef::Plane { face: at(by) }).into(),
            }
        }
        Of::Pivot(rim) => PoseDef::Pivot { of: at(rim) },
        Of::PivotAt(face, vertex) => PoseDef::PivotAt {
            face: at(face),
            vertex: at(vertex),
        },
    })
}

fn flip(of: Operand) -> Operand {
    pose(PoseDef::Flip {
        pose: RoleRead::plain(of),
    })
}

/// A body, and the poses mates read of it, each with the end it looks out
/// of: up its body's `z`, or down it.
#[derive(Clone)]
struct Part {
    body: RecipeNodeId,
    poses: Vec<(Of, bool)>,
}

/// A copy, or a body where it is built, and whether it stands upright.
#[derive(Clone)]
struct Standing {
    at: RecipeNodeId,
    part: Part,
    up: bool,
}

struct Scene {
    doc: ProfileDoc,
    copies: Vec<RecipeNodeId>,
}

/// `doc` with `node` in it, `None` where the door refuses it.
fn taken(doc: &ProfileDoc, node: crate::AuthoredNode) -> Option<(ProfileDoc, RecipeNodeId)> {
    let edit = DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    };
    let applied = crate::apply(doc, &edit, Tol::witness()).ok()?;
    Some((applied.doc, applied.record.minted.expect("mints a node")))
}

fn inserted(doc: &ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    taken(doc, node).expect("inserts")
}

fn evaluated(doc: &ProfileDoc) -> Evaluation<f64> {
    let (cancel, opts) = (crate::CancelToken::new(), EvalOptions::default());
    crate::test_support::evaluate(doc, None, &cancel, &opts, Tol::witness())
}

/// A box and a rod, each one high.
fn parts(mut doc: ProfileDoc) -> (ProfileDoc, Vec<Part>) {
    let near = |a: Vec3<f64>, b: [f64; 3]| (a - Vec3::new(b[0], b[1], b[2])).norm() < 1e-9;
    let mut parts = Vec::new();
    for square in [true, false] {
        let program = if square {
            LoopProgram::Rectangle {
                centre: [len(1.0), len(0.75)],
                width: len(2.0),
                height: len(1.5),
            }
        } else {
            LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: len(0.5),
            }
        };
        let (next, profile) = inserted(
            &doc,
            Node::Profile(crate::ProfileProgram {
                loops: vec![program.into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        let (next, body) = inserted(
            &next,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: crate::straight(),
            },
        );
        doc = next;
        let ev = evaluated(&doc);
        let face = |n: [f64; 3]| {
            let mut all = crate::all_faces(&ev, body).into_iter();
            let found = all.find(|name| {
                let at = crate::face_frame(&ev, body, name).expect("a frame");
                near(at.axis * at.sense.signed(1.0), n)
                    && crate::face_carrier_kind(&ev, body, name) == Ok(geom::SurfaceKind::Plane)
            });
            found.expect("a face")
        };
        let edge = |z: f64| {
            let mut all = crate::all_edges(&ev, body).into_iter();
            let found = all.find(|name| {
                let at = crate::edge_frame(&ev, body, name).expect("a frame");
                let along = if square { at.axis.x } else { at.axis.z };
                along.abs() > 0.5 && (at.origin.z - z).abs() < 1e-9 && at.origin.y.abs() < 1e-9
            });
            found.expect("an edge")
        };
        let corner = |z: f64| {
            let mut all = crate::all_vertices(&ev, body).into_iter();
            let found = all.find(|name| {
                let at = crate::vertex_position(&ev, body, name).expect("a point");
                near(at - Point3::origin(), [0.0, 0.0, z])
            });
            found.expect("a vertex")
        };
        let mut poses = Vec::new();
        for (z, up) in [(1.0, true), (0.0, false)] {
            let end = face([0.0, 0.0, if up { 1.0 } else { -1.0 }]);
            if square {
                poses.push((Of::Flag(end.clone(), edge(z)), up));
                let front = face([0.0, -1.0, 0.0]);
                poses.push((Of::Cut(end.clone(), front.clone(), false), up));
                poses.push((Of::Cut(end.clone(), front, true), !up));
                poses.push((Of::PivotAt(end, corner(z)), up));
            } else {
                poses.push((Of::Pivot(edge(z)), true));
            }
        }
        parts.push(Part { body, poses });
    }
    (doc, parts)
}

/// What a bundle writes beside its mate.
type Values = Vec<(Coord<Operand>, Formula)>;

/// The mate that `rng` draws of a copy of `part` onto `to`, with the values
/// it leaves, and whether its motion keeps up. `own` is whether the body
/// copied stands upright.
fn mate(
    rng: &mut Rng,
    doc: &ProfileDoc,
    (part, own): (&Part, bool),
    to: &Standing,
) -> Option<(Mate<Formula>, Values, bool)> {
    let (onto, far) = rng.of(&to.part.poses);
    let alike = |(of, _): &&(Of, bool)| of.kind() == onto.kind();
    let alike: Vec<_> = part.poses.iter().filter(alike).cloned().collect();
    if alike.is_empty() {
        return None;
    }
    let (on, near) = rng.of(&alike);
    let role = match (rng.coin(), onto.kind()) {
        (true, _) => None,
        (false, VarKind::Flag) => Some(PoseRole::Plane),
        (false, _) => Some(rng.of(&[PoseRole::Axis, PoseRole::Point])),
    };
    let (turned, over, opposed) = (rng.coin(), rng.coin(), rng.coin());
    let side = |body: RecipeNodeId, of: &Of, over: bool| {
        let pose = read(&body_of(doc, body), of);
        let pose = if over { flip(pose) } else { pose };
        match role {
            Some(role) => RoleRead::through(pose, role),
            None => pose.into(),
        }
    };
    let slide = |axis, by| (Coord::slide(axis), len(by));
    let by = rng.of(&[0.0, 1.0, -2.0]);
    let spin = (Coord::SPIN, ang(0.0));
    let along = (Coord::Slide(None), len(by));
    let (sensed, values) = match (role, onto.kind()) {
        (None, VarKind::Flag) => (false, vec![along]),
        (None, _) => (true, vec![spin]),
        (Some(PoseRole::Plane), _) => (
            true,
            vec![slide(TargetAxis::X, by), slide(TargetAxis::Y, 0.0), spin],
        ),
        (Some(PoseRole::Axis), _) => (true, vec![along, spin]),
        _ => {
            let turns = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
            let turns = turns.map(|axis| (Coord::spin(axis), ang(0.0)));
            let mate = Mate {
                on: side(part.body, &on, false),
                to: side(to.at, &onto, false),
                sensed: None,
            };
            return Some((mate, turns.into(), true));
        }
    };
    // A sensed mate reads no side turned over ([`crate::mate::reversed_side`]).
    let (turned, over) = if sensed {
        (false, false)
    } else {
        (turned, over)
    };
    let opposed = opposed && sensed;
    // Whether the copy's motion keeps up, where the body stands as `own`.
    let up = to.up ^ (far != (near == own)) ^ turned ^ over ^ opposed;
    let sensed = sensed.then(|| {
        let sense = if opposed {
            MateSense::Opposed
        } else {
            MateSense::Same
        };
        let z = if up {
            SignedAxis::PlusZ
        } else {
            SignedAxis::MinusZ
        };
        let mut sensed = Sensed::new(sense);
        sensed.orient = Orientation::new(SignedAxis::PlusX, z).expect("two axes");
        sensed
    });
    let mate = Mate {
        on: side(part.body, &on, turned),
        to: side(to.at, &onto, over),
        sensed,
    };
    Some((mate, values, up))
}

/// The document of `seed`: a box and a rod where they are built, a copy
/// moved by numbers, and `more` copies of either, or of a copy, some
/// standing by the identity and the others mated to what stands already.
///
/// One document in four is narrow: rods alone, with one pivot each, mated to
/// two of them, so that many mates meet on two poses, read whole and through
/// each role.
fn scene(seed: u64, more: usize) -> Scene {
    let rng = &mut Rng(seed);
    let (mut doc, mut parts) = parts(ProfileDoc::empty_derived("stated", Tol::witness()));
    let narrow = rng.below(4) == 0;
    let space = Operand::Var(doc.node_space(parts[0].body).unwrap());
    // The box alone is built in the space the copies are in.
    let mut standing = vec![Standing {
        at: parts[0].body,
        part: parts[0].clone(),
        up: true,
    }];
    if narrow {
        parts.remove(0);
        parts[0].poses.truncate(1);
    }
    let mut copies = Vec::new();
    for step in 0..more {
        let nested = !narrow && rng.below(5) == 0;
        let (part, own) = if nested {
            let of = rng.of(&standing);
            (
                Part {
                    body: of.at,
                    ..of.part
                },
                of.up,
            )
        } else {
            (rng.of(&parts), true)
        };
        let source = || crate::BodyRead::plain(body_of(&doc, part.body));
        let moved = step == 0;
        let drawn = if moved || rng.below(6) == 0 {
            None
        } else {
            // The first few serve the most mates, so that ways meet.
            let few = if narrow { 1..3 } else { 0..4 };
            let to = rng.of(&standing[few.start..standing.len().min(few.end)]);
            mate(rng, &doc, (&part, own), &to)
        };
        let (bundle, up) = match drawn {
            Some((mate, values, keeps)) => {
                let mates = vec![mate];
                (crate::Placed { mates, values }.bundle(), keeps == own)
            }
            None if moved => {
                let turns = vec![
                    (Coord::slide(TargetAxis::Z), len(4.0)),
                    (Coord::spin(TargetAxis::X), ang(0.2)),
                    (Coord::spin(TargetAxis::Z), ang(0.4)),
                ];
                (crate::Placed::unmated(turns).bundle(), own)
            }
            None => (crate::stand().bundle(), own),
        };
        // A sensed mate that reads one side turned over is refused: a flag's
        // plane, of a flag cut from a plane turned over.
        let copy = Node::place(source(), space.clone(), bundle);
        let Some((next, at)) = taken(&doc, copy) else {
            continue;
        };
        doc = next;
        copies.push(at);
        standing.push(Standing { at, part, up });
    }
    Scene { doc, copies }
}

/// `doc` with every free number moved by up to `by`, each by its own amount.
/// A number typed in a profile or a slot is a free variable of its own, so it
/// moves too; the constants of an identity bundle do not.
fn moved(doc: &ProfileDoc, seed: u64, by: f64) -> ProfileDoc {
    let rng = &mut Rng(seed);
    let free: Vec<_> = (doc.vars().iter())
        .filter_map(|(id, var)| match var.free() {
            Some(crate::FreeVar::Continuous { value, .. }) => Some((*id, *value)),
            _ => None,
        })
        .collect();
    free.into_iter().fold(doc.clone(), |doc, (id, value)| {
        let edit = DocEdit::SetVarValue {
            var: id.into(),
            value: crate::FreeValue::Continuous(value + rng.unit() * by),
        };
        crate::apply(&doc, &edit, Tol::witness())
            .expect("a number is set")
            .doc
    })
}

/// **A pose where it stands**: a point of it, and the directions it holds,
/// the one that turning it over reverses first and a flag's side after.
#[derive(Debug)]
struct At {
    kind: VarKind,
    point: Point3<f64>,
    dirs: Vec<Vec3<f64>>,
}

impl At {
    fn of(value: &PoseValue<f64>) -> Self {
        let (point, dirs) = match value {
            PoseValue::Point { position } => (*position, vec![]),
            PoseValue::Axis(line) => (line.foot(), vec![line.dir().get()]),
            PoseValue::Plane { normal, offset } => {
                (PoseValue::plane_foot(*normal, *offset), vec![normal.get()])
            }
            PoseValue::Pivot { point, dir } => (*point, vec![dir.get()]),
            PoseValue::Flag(flag) => {
                let dirs = vec![flag.normal().get(), flag.side().get()];
                (flag.line().foot(), dirs)
            }
            other => panic!("{other:?} is no pose drawn here"),
        };
        Self {
            kind: value.kind(),
            point,
            dirs,
        }
    }

    fn moved(self, by: &Affine3<f64>) -> Self {
        Self {
            point: by.transform_point(self.point),
            dirs: self.dirs.into_iter().map(|d| by.linear * d).collect(),
            ..self
        }
    }

    /// Whether it is `other`, or `other` turned over where `opposite`.
    fn is(&self, other: &Self, opposite: bool) -> bool {
        // Far over what the arithmetic loses, and far under what a number
        // moved makes.
        let near = |v: Vec3<f64>| v.norm() < 1e-7;
        let apart = self.point - other.point;
        let level = match (self.dirs.as_slice(), other.dirs.as_slice()) {
            ([], []) => !opposite,
            ([a, s @ ..], [b, t @ ..]) => {
                let b = if opposite { -*b } else { *b };
                near(*a - b) && s.iter().zip(t).all(|(s, t)| near(*s - *t))
            }
            _ => false,
        };
        // What a motion that keeps the pose leaves of the way between the
        // two points.
        let off = match (self.kind, self.dirs.as_slice()) {
            (VarKind::Plane, [n]) => *n * apart.dot(*n),
            (VarKind::Axis, [d]) => apart.cross(*d),
            (VarKind::Flag, [n, side]) => apart.cross(n.cross(*side)),
            _ => apart,
        };
        self.kind == other.kind && level && near(off)
    }
}

/// A document with its copies placed.
struct Placed<'a> {
    doc: &'a ProfileDoc,
    ev: Evaluation<f64>,
    poses: crate::SolvedPoses,
}

impl<'a> Placed<'a> {
    fn of(doc: &'a ProfileDoc) -> Self {
        let ev = evaluated(doc);
        let poses = crate::SolvedPoses::of(doc, &ev);
        Self { doc, ev, poses }
    }

    /// The pose `key` is, where it stands: `None` where a copy it is read in
    /// does not.
    fn seen(&self, key: &Key) -> Option<At> {
        let mut maps = key.at.maps.as_slice();
        let mut at = match &key.at.origin {
            Origin::Pose(read, role) => {
                let (tol, slot) = (Tol::witness(), OperandSlot::Tool);
                let whole = RoleRead {
                    read: *read,
                    role: *role,
                };
                let value = bound_pose(self.doc, &self.ev, slot, whole, tol).ok()?;
                // One read off a copy's own output is where the copy is.
                let off = pose_at(self.doc, RoleRead::plain(*read), tol)?.body;
                let off = off.and_then(|body| self.doc.operation_of(body));
                if let [Map::World(copy), rest @ ..] = maps
                    && Some(*copy) == off
                {
                    maps = rest;
                }
                At::of(&value)
            }
            Origin::Minted(name) => {
                let corner = name.kind == crate::names::EntityKind::Vertex;
                let (point, dirs) = match key.kind {
                    VarKind::Plane => {
                        let at = crate::face_frame(&self.ev, name.node, name).unwrap();
                        (at.origin, vec![at.axis * at.sense.signed(1.0)])
                    }
                    VarKind::Point if corner => {
                        let at = crate::vertex_position(&self.ev, name.node, name).unwrap();
                        (at, vec![])
                    }
                    VarKind::Point | VarKind::Axis => {
                        let at = crate::edge_frame(&self.ev, name.node, name).unwrap();
                        let axis = (key.kind == VarKind::Axis).then_some(at.axis);
                        (at.origin, axis.into_iter().collect())
                    }
                    kind => panic!("a cell is no {kind:?}"),
                };
                At {
                    kind: key.kind,
                    point,
                    dirs,
                }
            }
            other @ Origin::Piece(..) => panic!("no mate reads a profile's piece: {other:?}"),
        };
        while let [rest @ .., Map::World(copy)] = maps {
            at = at.moved(&self.poses.relative(*copy)?.to_affine());
            maps = rest;
        }
        assert!(maps.is_empty(), "every map here is a copy's: {maps:?}");
        Some(at)
    }
}

/// What the documents of some seeds held.
#[derive(Debug, Default)]
struct Met {
    statements: usize,
    /// Statements read with their two poses placed, today and moved.
    seen: usize,
    /// Copies whose mate did not solve.
    refused: usize,
    /// Classes joined with another by some statement.
    joined: usize,
    wrong: Vec<String>,
}

fn look(seed: u64, met: &mut Met) {
    let scene = scene(seed, 12);
    let stated = Stated::of(&scene.doc, Tol::witness());
    met.statements += stated.statements.len();
    let own = |i: &usize| stated.root(*i).0 != *i;
    met.joined += (0..stated.keys.len()).filter(own).count();
    let elsewhere = moved(&scene.doc, !seed, 0.05);
    for (when, doc) in [("today", &scene.doc), ("moved", &elsewhere)] {
        let placed = Placed::of(doc);
        let stands = |copy: &&RecipeNodeId| placed.poses.relative(**copy).is_none();
        met.refused += scene.copies.iter().filter(stands).count();
        for statement in &stated.statements {
            let [a, b] = statement.keys();
            let (Some(x), Some(y)) = (placed.seen(&a), placed.seen(&b)) else {
                continue;
            };
            met.seen += 1;
            if !x.is(&y, statement.opposite) {
                let turned = statement.opposite;
                met.wrong.push(format!(
                    "seed {seed}, {when}: {a:?} and {b:?}, opposite: {turned}\n  {x:?}\n  {y:?}"
                ));
            }
        }
    }
}

/// The documents made. They show each fault this was tried against, the
/// contradiction at 59 and 75. More seeds look further.
const SEEDS: core::ops::Range<u64> = 57..87;

/// **Every statement holds wherever the numbers move the copies**, and no
/// document's statements contradict each other.
///
/// Red where a pose that a mate reads through a role is taken for the whole
/// pose, on most seeds: a flag and its plane are then stated one, and a
/// pivot's axis and point, which some documents call their own opposite.
#[test]
fn every_statement_holds_at_any_numbers() {
    let mut met = Met::default();
    for seed in SEEDS {
        println!("seed {seed}");
        look(seed, &mut met);
    }
    println!(
        "eps {:e}: {} statements, {} read placed, {} refused, {} joined",
        Tol::witness().eps(),
        met.statements,
        met.seen,
        met.refused,
        met.joined,
    );
    assert!(met.wrong.is_empty(), "{}", met.wrong.join("\n"));
    // None is passed over for a pose that was not placed.
    assert_eq!(met.seen, 2 * met.statements, "{met:?}");
    assert!(met.statements > 0 && met.joined > 0, "{met:?}");
}

/// **A mate of the line of an axis taken with a direction states what a mate
/// of the axis does**: two copies, one mated to each, are stated on one line.
#[test]
fn the_line_of_an_axis_taken_with_a_direction_is_the_axis() {
    let (doc, parts) = parts(ProfileDoc::empty_derived("stated_line", Tol::witness()));
    let part = &parts[0];
    let Some((Of::Flag(face, edge), _)) = part.poses.first() else {
        panic!("the box's flag")
    };
    let (body, space) = (
        body_of(&doc, part.body),
        Operand::Var(doc.node_space(part.body).unwrap()),
    );
    let axis = || {
        pose(PoseDef::Axis {
            of: cell(&body, edge),
        })
    };
    let ahead = pose(PoseDef::Plane {
        face: cell(&body, face),
    });
    let taken = pose(PoseDef::Cut {
        pose: axis().into(),
        by: RoleRead::through(ahead, PoseRole::Normal),
    });
    let mut doc = doc;
    for to in [axis().into(), RoleRead::through(taken, PoseRole::Line)] {
        let mate = Mate {
            on: axis().into(),
            to,
            sensed: Some(Sensed::new(MateSense::Same)),
        };
        let values = vec![(Coord::Slide(None), len(1.0)), (Coord::SPIN, ang(0.3))];
        let mates = vec![mate];
        let bundle = crate::Placed { mates, values }.bundle();
        let read = crate::BodyRead::plain(body.clone());
        doc = inserted(&doc, Node::place(read, space.clone(), bundle)).0;
    }
    let stated = Stated::of(&doc, Tol::witness());
    let [first, second] = &stated.statements[..] else {
        panic!("{:?}", stated.statements)
    };
    let shared = |a: &Key| second.keys().contains(a);
    assert!(first.keys().iter().any(shared), "{first:?}\n{second:?}");
}
