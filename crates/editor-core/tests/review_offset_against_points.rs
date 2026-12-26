//! **An offset against points of the entity found without the kernel**:
//! bodies cut from primitives, each face's own points drawn from the
//! primitive's equation and kept where the cut keeps them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, ang, insert, len, len2, scl};
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use editor_core::{
    BooleanValue, CancelToken, Cmp, EntityKind, EvalOptions, Evaluation, Formula, Frame, GeomPred,
    LoopProgram, NamePat, Node, OffsetIs, Operand, ProfileDoc, ProfileProgram, ProgramArcData,
    ProgramStep, ProgramTarget, RecipeNodeId, SelectRefusal, SelectionRead, Selector, StableName,
    ValuePayload, evaluate, names::EntityKey, names::Entry, select_where,
};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3, test_support::StandIn};
use std::collections::BTreeMap;
use topo::query::{OffsetOf, Offsets, offsets};

type V = Vec3<f64>;

/// A primitive in its own coordinates.
#[derive(Clone, Copy, Debug)]
enum Prim {
    /// `x`, `y` centred, `z` from 0.
    Block(f64, f64, f64),
    /// About `z`, from 0.
    Rod(f64, f64),
    Ball(f64),
    /// About `z`.
    Ring(f64, f64),
    /// About `y`, its base at 0 and its apex at the height.
    Cone(f64, f64),
}
use Prim::{Ball, Block, Cone, Ring, Rod};

impl Prim {
    fn pieces(self) -> usize {
        match self {
            Block(..) => 6,
            Rod(..) => 3,
            Ball(_) | Ring(..) => 1,
            Cone(..) => 2,
        }
    }
    /// The least positive outside piece `i`, zero on it.
    fn past(self, i: usize, p: V) -> f64 {
        match (self, i) {
            (Block(w, _, _), 0) => p.x - w / 2.0,
            (Block(w, _, _), 1) => -p.x - w / 2.0,
            (Block(_, h, _), 2) => p.y - h / 2.0,
            (Block(_, h, _), 3) => -p.y - h / 2.0,
            (Block(_, _, d) | Rod(_, d), 4) | (Rod(_, d), 1) => p.z - d,
            (Block(..), _) | (Rod(..), 2) => -p.z,
            (Rod(r, _), _) => p.x.hypot(p.y) - r,
            (Ball(r), _) => p.norm() - r,
            (Ring(a, r), _) => (p.x.hypot(p.y) - a).hypot(p.z) - r,
            (Cone(..), 0) => -p.y,
            (Cone(r, h), _) => (p.x.hypot(p.z) - r * (1.0 - p.y / h).abs()) * h / r.hypot(h),
        }
    }
    fn holds(self, p: V) -> f64 {
        let apex = match self {
            Cone(_, h) => p.y - h,
            _ => f64::NEG_INFINITY,
        };
        (0..self.pieces())
            .map(|i| self.past(i, p))
            .fold(apex, f64::max)
    }
    fn at(self, i: usize, a: f64, b: f64) -> V {
        let (s, c) = (a * TAU).sin_cos();
        let mid = |x: f64, w: f64| (x - 0.5) * w;
        match (self, i) {
            (Block(w, h, d), 0) => V::new(w / 2.0, mid(a, h), b * d),
            (Block(w, h, d), 1) => V::new(-w / 2.0, mid(a, h), b * d),
            (Block(w, h, d), 2) => V::new(mid(a, w), h / 2.0, b * d),
            (Block(w, h, d), 3) => V::new(mid(a, w), -h / 2.0, b * d),
            (Block(w, h, d), 4) => V::new(mid(a, w), mid(b, h), d),
            (Block(w, h, _), _) => V::new(mid(a, w), mid(b, h), 0.0),
            (Rod(r, d), 1) => V::new(r * b * c, r * b * s, d),
            (Rod(r, _), 2) => V::new(r * b * c, r * b * s, 0.0),
            (Rod(r, d), _) => V::new(r * c, r * s, b * d),
            (Ball(r), _) => {
                let (sv, cv) = (b * PI - FRAC_PI_2).sin_cos();
                V::new(r * cv * c, r * cv * s, r * sv)
            }
            (Ring(m, r), _) => {
                let (sv, cv) = (b * TAU).sin_cos();
                V::new((m + r * cv) * c, (m + r * cv) * s, r * sv)
            }
            (Cone(r, _), 0) => V::new(r * b * c, 0.0, r * b * s),
            (Cone(r, h), _) => V::new(r * (1.0 - b) * c, b * h, r * (1.0 - b) * s),
        }
    }
    /// The outward normal of a planar piece.
    fn flat(self, i: usize) -> Option<V> {
        let (x, y, z) = (V::unit_x(), V::unit_y(), V::unit_z());
        match (self, i) {
            (Block(..), _) => Some([x, -x, y, -y, z, -z][i]),
            (Rod(..), 1) => Some(z),
            (Rod(..), 2) => Some(-z),
            (Cone(..), 0) => Some(-y),
            _ => None,
        }
    }
}

/// A map `x ↦ L·x + t`, by the images of the axes.
#[derive(Clone, Copy, Debug)]
struct Map([V; 3], V);

impl Map {
    const fn id() -> Self {
        Self(
            [
                V::new(1.0, 0.0, 0.0),
                V::new(0.0, 1.0, 0.0),
                V::new(0.0, 0.0, 1.0),
            ],
            V::new(0.0, 0.0, 0.0),
        )
    }
    fn of(axis: [f64; 3], angle: f64, by: [f64; 3]) -> Self {
        let n = V::new(axis[0], axis[1], axis[2]).normalize();
        let (s, c) = angle.sin_cos();
        let turn = |v: V| v * c + n.cross(v) * s + n * (n.dot(v) * (1.0 - c));
        Self(
            [turn(V::unit_x()), turn(V::unit_y()), turn(V::unit_z())],
            V::new(by[0], by[1], by[2]),
        )
    }
    fn mirror(on: V, n: V) -> Self {
        let flip = |v: V| v - n * (2.0 * n.dot(v));
        Self(
            [flip(V::unit_x()), flip(V::unit_y()), flip(V::unit_z())],
            n * (2.0 * on.dot(n)),
        )
    }
    fn dir(&self, v: V) -> V {
        self.0[0] * v.x + self.0[1] * v.y + self.0[2] * v.z
    }
    fn on(&self, v: V) -> V {
        self.dir(v) + self.1
    }
    fn back(&self, v: V) -> V {
        let d = v - self.1;
        V::new(d.dot(self.0[0]), d.dot(self.0[1]), d.dot(self.0[2]))
    }
    /// `self` after `first`.
    fn after(&self, first: &Self) -> Self {
        Self(first.0.map(|v| self.dir(v)), self.on(first.1))
    }
    fn frame(&self) -> Frame {
        Frame {
            columns: self.0.map(|v| [v.x, v.y, v.z]),
            translation: [self.1.x, self.1.y, self.1.z],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Cut,
    Join,
    Common,
}

struct Scene {
    what: &'static str,
    how: How,
    prims: Vec<(Prim, Map)>,
}

fn scenes() -> Vec<Scene> {
    let at = Map::of;
    let z = [0.0, 0.0, 1.0];
    let scene = |what, how, prims| Scene { what, how, prims };
    vec![
        scene(
            "block, dimple, bore",
            How::Cut,
            vec![
                (Block(4.0, 3.0, 2.0), Map::id()),
                (Ball(0.8), at(z, 0.0, [0.9, 0.3, 2.2])),
                (Rod(0.4, 5.0), at(z, 0.3, [-1.1, -0.4, -1.0])),
            ],
        ),
        scene(
            "ball, bore, corner off",
            How::Cut,
            vec![
                (Ball(1.0), Map::id()),
                (Rod(0.25, 4.0), at(z, 0.0, [0.0, 0.0, -2.0])),
                (
                    Block(3.0, 3.0, 2.0),
                    at([1.0, 0.4, 0.2], 1.1, [0.2, -0.6, -0.2]),
                ),
            ],
        ),
        scene(
            "ball, tilted block off",
            How::Cut,
            vec![
                (Ball(1.0), Map::id()),
                (
                    Block(3.0, 3.0, 2.0),
                    at([0.3, 1.0, 0.2], 0.9, [0.45, 0.3, 0.2]),
                ),
            ],
        ),
        scene(
            "rod, slanted off, slot",
            How::Cut,
            vec![
                (Rod(1.0, 3.0), Map::id()),
                (
                    Block(6.0, 6.0, 3.0),
                    at([1.0, 0.0, 0.0], 0.45, [0.0, 0.0, 2.1]),
                ),
                (Block(0.5, 5.0, 1.0), at(z, 0.4, [0.3, 0.0, -0.4])),
            ],
        ),
        scene(
            "cone, slanted off",
            How::Cut,
            vec![
                (Cone(1.0, 2.0), Map::id()),
                (
                    Block(6.0, 6.0, 3.0),
                    at([1.0, 0.0, 0.0], -FRAC_PI_2 + 0.3, [0.1, 1.3, 0.0]),
                ),
            ],
        ),
        scene(
            "cone, its foot slanted off",
            How::Cut,
            vec![
                (Cone(1.0, 2.0), Map::id()),
                (
                    Block(6.0, 6.0, 3.0),
                    at([1.0, 0.0, 0.0], FRAC_PI_2 + 0.25, [0.0, 0.6, 0.0]),
                ),
            ],
        ),
        scene(
            "ring, below a plane",
            How::Cut,
            vec![
                (Ring(2.0, 0.5), Map::id()),
                (Block(8.0, 8.0, 2.0), at(z, 0.0, [0.0, 0.0, 0.2])),
            ],
        ),
        scene(
            "ring, a corner off",
            How::Cut,
            vec![
                (Ring(2.0, 0.5), Map::id()),
                (Block(3.0, 3.0, 4.0), at(z, 0.35, [1.6, 1.4, -2.0])),
            ],
        ),
        scene(
            "rod, cross drilled",
            How::Cut,
            vec![
                (Rod(1.0, 4.0), Map::id()),
                (
                    Rod(0.4, 6.0),
                    at([1.0, 0.0, 0.0], FRAC_PI_2, [0.0, 3.0, 2.0]),
                ),
            ],
        ),
        scene(
            "ball and block",
            How::Join,
            vec![
                (Block(2.0, 2.0, 1.0), Map::id()),
                (Ball(0.7), at(z, 0.0, [0.2, 0.1, 1.2])),
            ],
        ),
        scene(
            "ball in block",
            How::Common,
            vec![
                (Block(2.0, 1.0, 1.0), Map::id()),
                (Ball(0.7), at(z, 0.0, [0.2, 0.1, 0.6])),
            ],
        ),
    ]
}

fn profile(doc: ProfileDoc, loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![loop_],
            ids: Vec::new(),
            on: None,
        }),
    )
}

fn prim(doc: ProfileDoc, p: Prim) -> (ProfileDoc, RecipeNodeId) {
    let pull = |doc, loop_, by| {
        let (doc, p) = profile(doc, loop_);
        insert(
            doc,
            Node::Extrude {
                profile: p.into(),
                distance: len(by),
                slide: editor_core::straight(),
            },
        )
    };
    let turn = |doc, loop_| {
        let (doc, p) = profile(doc, loop_);
        insert(
            doc,
            fixture::revolve_about(p, (0.0, 0.0), fixture::along_y(), ang(TAU)),
        )
    };
    match p {
        Block(w, h, d) => pull(doc, LoopProgram::rectangle(0.0, 0.0, w, h).unwrap(), d),
        Rod(r, d) => pull(doc, LoopProgram::circle(0.0, 0.0, r).unwrap(), d),
        Ball(r) => turn(
            doc,
            LoopProgram::Chain(vec![
                ProgramStep::At(len2([0.0, -r])),
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([0.0, r])),
                    b: scl(1.0),
                }),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]),
        ),
        Cone(r, h) => turn(
            doc,
            LoopProgram::polygon([(0.0, 0.0), (r, 0.0), (0.0, h)]).unwrap(),
        ),
        Ring(a, r) => insert(
            doc,
            Node::Tube {
                major_radius: len(a),
                window: editor_core::TubeWindow::Full,
                minor_radius: len(r),
            },
        ),
    }
}

/// How the scene's body is moved once built, and the map that is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Move {
    Stay,
    Placed,
    Mirrored,
    MirroredPlaced,
    Far,
}

fn world(doc: ProfileDoc, of: RecipeNodeId, at: &Map) -> (ProfileDoc, RecipeNodeId) {
    editor_core::test_support::in_world(doc, Operand::output(of, 0), &at.frame(), Tol::witness())
}

fn build(scene: &Scene, how: Move) -> (ProfileDoc, RecipeNodeId, Map) {
    let mut doc = ProfileDoc::empty_derived("review-offset", Tol::witness());
    let mut placed = Vec::new();
    for (p, at) in &scene.prims {
        let (d, made) = prim(doc, *p);
        let (d, put) = world(d, made, at);
        doc = d;
        placed.push(put);
    }
    let bodies = |of: &[RecipeNodeId]| {
        editor_core::Bodies::spelled(of.iter().copied().map(Into::into).collect())
    };
    let (doc, node) = insert(
        doc,
        match scene.how {
            How::Cut => Node::Subtract {
                from: placed[0].into(),
                tool: bodies(&placed[1..]),
            },
            How::Join => Node::Union {
                members: bodies(&placed),
            },
            How::Common => Node::Intersect {
                members: bodies(&placed),
            },
        },
    );
    let spun = Map::of([0.3, -0.7, 0.5], 1.234, [3.0, -5.0, 2.0]);
    // Across one of the body's own planar faces, the first by piece.
    let image = |doc: ProfileDoc, node: RecipeNodeId| {
        let ev = fixture::run(&doc, &EvalOptions::default());
        let body = fixture::in_space(framed(&ev, node).expect("built to be mirrored"));
        let (name, on, n) = ev
            .table_at(node)
            .unwrap()
            .iter()
            .filter_map(|(name, entry)| {
                let Entry::Unique(at) = entry else {
                    return None;
                };
                let EntityKey::Face(f) = at.key else {
                    return None;
                };
                let (k, i) = piece_of(scene, &Map::id(), body.face_surface(f).unwrap(), 1.0)?;
                let (p, to) = &scene.prims[k];
                Some((name.clone(), to.on(p.at(i, 0.2, 0.3)), to.dir(p.flat(i)?)))
            })
            .next()
            .expect("a planar face");
        let plane = editor_core::pose::RoleRead::plain(Operand::Pose(Box::new(
            editor_core::pose::PoseDef::Plane {
                face: Operand::select(Operand::output(node, 0), vec![name]),
            },
        )));
        let (doc, made) = insert(
            doc,
            Node::Mirror {
                body: Operand::output(node, 0).into(),
                plane,
            },
        );
        (doc, made, Map::mirror(on, n))
    };
    match how {
        Move::Stay => (doc, node, Map::id()),
        Move::Placed => {
            let (doc, node) = world(doc, node, &spun);
            (doc, node, spun)
        }
        Move::Mirrored => image(doc, node),
        Move::MirroredPlaced => {
            let (doc, node, flip) = image(doc, node);
            let (doc, node) = world(doc, node, &spun);
            (doc, node, spun.after(&flip))
        }
        Move::Far => {
            let far = Map::of([0.3, -0.7, 0.5], 1.234, [300.0, -500.0, 200.0]);
            let (doc, node) = world(doc, node, &far);
            (doc, node, far)
        }
    }
}

const GRID: usize = 260;

/// The points of each piece that the scene keeps, moved by `map`.
fn kept(scene: &Scene, map: &Map) -> BTreeMap<(usize, usize), Vec<V>> {
    let mut all = BTreeMap::new();
    for (k, (p, at)) in scene.prims.iter().enumerate() {
        for i in 0..p.pieces() {
            let mut points = Vec::new();
            for a in 0..GRID {
                for b in 0..=GRID {
                    let x = at.on(p.at(i, a as f64 / GRID as f64, b as f64 / GRID as f64));
                    let stays = scene.prims.iter().enumerate().all(|(j, (q, to))| {
                        let out = q.holds(to.back(x));
                        j == k
                            || match scene.how {
                                How::Cut if j == 0 => out < 0.0,
                                How::Cut | How::Join => out > 0.0,
                                How::Common => out < 0.0,
                            }
                    });
                    if stays {
                        points.push(map.on(x));
                    }
                }
            }
            all.insert((k, i), points);
        }
    }
    all
}

fn framed(ev: &Evaluation<f64>, node: RecipeNodeId) -> Option<&editor_core::Framed<f64>> {
    match ev.value(node).map(|v| &v.payload) {
        Some(ValuePayload::Body(body)) => Some(body),
        Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => Some(body),
        _ => None,
    }
}

/// Which piece a face of `body` (in the world) lies on.
fn piece_of(scene: &Scene, map: &Map, s: &geom::Surface<f64>, far: f64) -> Option<(usize, usize)> {
    let probe: Vec<V> = [(0.3, 0.4), (1.7, -0.7), (4.1, 0.2), (5.2, 1.3)]
        .map(|(u, v)| map.back(s.eval(u, v) - Point3::origin()))
        .to_vec();
    let mut found = Vec::new();
    for (k, (p, at)) in scene.prims.iter().enumerate() {
        for i in 0..p.pieces() {
            if probe
                .iter()
                .all(|x| p.past(i, at.back(*x)).abs() < 1e-9 * far)
            {
                found.push((k, i));
            }
        }
    }
    assert!(found.len() <= 1, "{found:?}");
    found.pop()
}

fn ways() -> Vec<V> {
    let mut all = vec![V::unit_x(), V::unit_y(), V::unit_z()];
    for i in 0..40_u32 {
        let t = f64::from(i);
        let z = 1.0 - (2.0 * t + 1.0) / 40.0;
        let r = (1.0 - z * z).sqrt();
        let (s, c) = (t * 2.399_963).sin_cos();
        all.push(V::new(r * c, r * s, z));
    }
    all
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

const MOVES: [Move; 5] = [
    Move::Stay,
    Move::Placed,
    Move::Mirrored,
    Move::MirroredPlaced,
    Move::Far,
];

/// Whether every edge of `f` is a line or a conic, and its surface is no
/// spline.
fn plain(body: &topo::Body<f64>, f: topo::FaceKey) -> bool {
    !matches!(
        body.face_surface(f).unwrap(),
        geom::Surface::Nurbs(_) | geom::Surface::Approx(_)
    ) && edges_of(body, f).iter().all(|&e| {
        let curve = body.edge(e).unwrap().certified().unwrap();
        curve.carrier().as_line().is_some() || curve.carrier().conic().is_some()
    })
}

fn edges_of(body: &topo::Body<f64>, f: topo::FaceKey) -> Vec<topo::EdgeKey> {
    body.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = topo::readback::edge_sides(body, e).unwrap().faces();
            a == f || b == f
        })
        .collect()
}

fn along(body: &topo::Body<f64>, e: topo::EdgeKey, n: u32) -> Vec<V> {
    let curve = body.edge(e).unwrap().certified().unwrap();
    let (t0, t1) = curve.params();
    (0..=n)
        .map(|i| {
            curve
                .carrier()
                .eval(t0 + (t1 - t0) * f64::from(i) / f64::from(n))
                - Point3::origin()
        })
        .collect()
}

/// **Both ends of every face, edge and body hold its own points and claim
/// none that it has not**, in every pose.
#[test]
fn review_bounds_hold_the_points() {
    let mut wrong = Vec::new();
    for scene in scenes() {
        for how in MOVES {
            let (doc, node, map) = build(&scene, how);
            let ev = fixture::run(&doc, &EvalOptions::default());
            let Some(value) = framed(&ev, node) else {
                let why = ev.node_error(node).map(|e| e.to_string());
                println!("NOT BUILT {} {how:?}: {why:?}", scene.what);
                continue;
            };
            let body = fixture::in_space(value);
            let far = if how == Move::Far { 1e2 } else { 1.0 };
            let points = kept(&scene, &map);
            let mut faces: BTreeMap<(usize, usize), Vec<topo::FaceKey>> = BTreeMap::new();
            let mut skipped = 0;
            for (f, _) in body.faces() {
                match piece_of(&scene, &map, body.face_surface(f).unwrap(), far) {
                    Some(piece) => faces.entry(piece).or_default().push(f),
                    None => skipped += 1,
                }
            }
            let (mut n_loose, mut worst) = (0, 0.0_f64);
            let mut check = |what: String, of: &[OffsetOf], pts: &[V], slack: f64, exact: bool| {
                for way in ways() {
                    let on =
                        map.on(V::new(0.4, -0.3, 0.2)) + way.cross(V::new(0.3, 0.2, 0.9)) * 3.0;
                    let unit = UnitVec3::new(way, StandIn::Reading, band()).unwrap();
                    let read = |of: OffsetOf| -> Offsets<f64> {
                        offsets(&body, of, (Point3::origin() + on, unit), band())
                            .unwrap_or_else(|why| panic!("{} {how:?} {what}: {why}", scene.what))
                    };
                    let reads: Vec<_> = of.iter().map(|&of| read(of)).collect();
                    let least = |g: &dyn Fn(&Offsets<f64>) -> f64| {
                        reads.iter().map(g).fold(f64::INFINITY, f64::min)
                    };
                    let most = |g: &dyn Fn(&Offsets<f64>) -> f64| {
                        reads.iter().map(g).fold(f64::NEG_INFINITY, f64::max)
                    };
                    let (a, b) = pts
                        .iter()
                        .map(|p| (*p - on).dot(way))
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| {
                            (a.min(x), b.max(x))
                        });
                    let (lo, li) = (least(&|r| r.min.below), least(&|r| r.min.above));
                    let (hi, ho) = (most(&|r| r.max.below), most(&|r| r.max.above));
                    let round = 1e-11 * far.max(1.0);
                    if a < lo - round || b > ho + round || li < a - slack || hi > b + slack {
                        wrong.push(format!(
                            "{} {how:?} {what} along {way:?}: points [{a}, {b}], read min [{lo}, {li}] max [{hi}, {ho}]",
                            scene.what
                        ));
                    }
                    let gap = (li - lo).max(ho - hi);
                    if gap > 1e-9 * far {
                        n_loose += 1;
                        worst = worst.max(gap);
                        if exact {
                            wrong.push(format!(
                                "LOOSE {} {how:?} {what} along {way:?}: min [{lo}, {li}] max [{hi}, {ho}]",
                                scene.what
                            ));
                        }
                    }
                }
            };
            let mut whole = Vec::new();
            for (piece, keys) in &faces {
                let mut pts = points[piece].clone();
                let edges: Vec<_> = keys.iter().flat_map(|&f| edges_of(&body, f)).collect();
                for e in edges {
                    pts.extend(along(&body, e, 1500));
                }
                let of: Vec<_> = keys.iter().map(|&f| OffsetOf::Face(f)).collect();
                let exact = keys.iter().all(|&f| plain(&body, f));
                let kind = topo::query::face_surface_kind(&body, keys[0]);
                check(
                    format!("face {piece:?} {kind:?} ×{}", keys.len()),
                    &of,
                    &pts,
                    4e-4,
                    exact,
                );
                whole.extend(pts);
            }
            let mut lost = Vec::new();
            for (piece, pts) in &points {
                if !faces.contains_key(piece) && pts.len() > 50 {
                    lost.push(format!(
                        "{} {how:?}: piece {piece:?} has no face",
                        scene.what
                    ));
                }
            }
            for (e, _) in body.edges() {
                let c = body.edge(e).unwrap().certified().unwrap().carrier().clone();
                let exact = c.as_line().is_some() || c.conic().is_some();
                let kind = topo::readback::edge_carrier_kind(&body, e);
                check(
                    format!("edge {kind:?}"),
                    &[OffsetOf::Edge(e)],
                    &along(&body, e, 6000),
                    2e-6,
                    exact,
                );
            }
            check("body".into(), &[OffsetOf::Body], &whole, 4e-4, false);
            wrong.extend(lost);
            println!(
                "{} {how:?}: {} faces, {skipped} unplaced, {n_loose} loose reads, worst {worst:.3e}",
                scene.what,
                body.faces().count()
            );
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(25)].join("\n")
    );
}

fn boxed(doc: &ProfileDoc) -> Evaluation<Interval> {
    evaluate::<Interval>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing cancels the run")
}

fn ask<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    doc: &ProfileDoc,
    at: RecipeNodeId,
    kind: EntityKind,
    from: &StableName,
    is: OffsetIs<f64>,
) -> Result<Vec<StableName>, SelectRefusal> {
    let is = match is {
        OffsetIs::At(v) => OffsetIs::At(len(v)),
        OffsetIs::Min(c, v) => OffsetIs::Min(c, len(v)),
        OffsetIs::Max(c, v) => OffsetIs::Max(c, len(v)),
    };
    select_where(
        ev,
        at,
        &Selector::of(NamePat::of_kind(kind)),
        &[GeomPred::Offset {
            from: from.clone(),
            is,
        }],
        &doc.var_env::<T>(),
        Tol::witness(),
    )
}

/// **The atom answers as the points do**, from each planar face of each
/// body along its own outward normal, at both scalars.
#[test]
fn review_the_atom_answers_as_the_points_do() {
    let mut wrong = Vec::new();
    for scene in scenes() {
        for how in MOVES {
            let (doc, node, map) = build(&scene, how);
            let ev = fixture::run(&doc, &EvalOptions::default());
            let Some(value) = framed(&ev, node) else {
                continue;
            };
            let body = fixture::in_space(value);
            let far = if how == Move::Far { 1e2 } else { 1.0 };
            let points = kept(&scene, &map);
            let table = ev.table_at(node).unwrap();
            let mut named = Vec::new();
            for (name, entry) in table.iter() {
                let Entry::Unique(at) = entry else { continue };
                // The keys of a value's body are its image's.
                let EntityKey::Face(f) = at.key else { continue };
                let Some(piece) = piece_of(&scene, &map, body.face_surface(f).unwrap(), far) else {
                    continue;
                };
                named.push((name.clone(), f, piece));
            }
            // Every face of the body counts, tied or uniquely named: `kept`
            // gives a piece's points, whichever of its faces they lie on.
            let on_piece: Vec<_> = body
                .faces()
                .map(|(f, _)| piece_of(&scene, &map, body.face_surface(f).unwrap(), far))
                .collect();
            let alone =
                |p: &(usize, usize)| on_piece.iter().filter(|q| **q == Some(*p)).count() == 1;
            let wide = (how == Move::Stay || how == Move::MirroredPlaced).then(|| boxed(&doc));
            let wide = wide.filter(|wide| {
                let stands = wide.stand(node).is_ok();
                if !stands {
                    let why = wide.node_error(node).map(|e| e.to_string());
                    println!("NOT BUILT boxed {} {how:?}: {why:?}", scene.what);
                }
                stands
            });
            let (mut asked, mut refused, mut asked_wide, mut refused_wide) = (0, 0, 0, 0);
            let (mut told, mut unclear, mut judged) = (0, 0, 0);
            for (from, _, (k, i)) in &named {
                let (p, at) = &scene.prims[*k];
                let Some(n) = p.flat(*i) else { continue };
                let sign = if scene.how == How::Cut && *k > 0 {
                    -1.0
                } else {
                    1.0
                };
                let n = map.dir(at.dir(n)) * sign;
                let on = map.on(at.on(p.at(*i, 0.31, 0.47)));
                let ends: Vec<_> = named
                    .iter()
                    .filter(|n| alone(&n.2))
                    .map(|(name, f, piece)| {
                        let mut pts = points[piece].clone();
                        for e in edges_of(&body, *f) {
                            pts.extend(along(&body, e, 800));
                        }
                        let (a, b) = pts
                            .iter()
                            .map(|p| (*p - on).dot(n))
                            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| {
                                (a.min(x), b.max(x))
                            });
                        (name, a, b)
                    })
                    .collect();
                for v in [
                    -3.1, -2.03, -1.51, -1.13, -0.77, -0.51, -0.23, -0.07, 0.0, 0.11, 0.41, 0.93,
                ] {
                    use Cmp::{Greater, Less};
                    for is in [
                        OffsetIs::At(v),
                        OffsetIs::Min(Less, v),
                        OffsetIs::Min(Greater, v),
                        OffsetIs::Max(Less, v),
                        OffsetIs::Max(Greater, v),
                    ] {
                        let near = |x: f64| (x - v).abs() < 1e-3;
                        let clear = ends.iter().all(|(_, a, b)| !near(*a) && !near(*b))
                            && ends.len() == body.faces().count();
                        told += usize::from(clear);
                        let mut judge = |got: Result<Vec<StableName>, SelectRefusal>, lane| {
                            match got {
                                Err(why) => {
                                    unclear += usize::from(!clear);
                                    if clear {
                                        match lane {
                                            "f64" => refused += 1,
                                            _ => refused_wide += 1,
                                        }
                                        println!(
                                            "REFUSED {lane} {} {how:?} {is:?}: {why}",
                                            scene.what
                                        );
                                    }
                                }
                                Ok(found) => {
                                    for (name, a, b) in &ends {
                                        if (near(*a) || near(*b))
                                            && !(v == 0.0 && near(*a) && near(*b))
                                        {
                                            continue;
                                        }
                                        let want = match is {
                                            OffsetIs::At(_) => near(*a) && near(*b),
                                            _ if near(*a) => continue,
                                            OffsetIs::Min(Less, _) => *a < v,
                                            OffsetIs::Min(..) => *a > v,
                                            OffsetIs::Max(Less, _) => *b < v,
                                            OffsetIs::Max(..) => *b > v,
                                        };
                                        judged += 1;
                                        if found.contains(name) != want {
                                            wrong.push(format!(
                                            "{lane} {} {how:?} {is:?}: {name:?} at [{a}, {b}] answered {}",
                                            scene.what, !want
                                        ));
                                        }
                                    }
                                }
                            }
                        };
                        asked += 1;
                        judge(ask(&ev, &doc, node, EntityKind::Face, from, is), "f64");
                        if let Some(wide) = &wide {
                            asked_wide += 1;
                            judge(
                                ask(wide, &doc, node, EntityKind::Face, from, is),
                                "Interval",
                            );
                        }
                    }
                }
            }
            println!(
                "{} {how:?}: asked {asked}, refused though clear {refused}; boxed {asked_wide}, {refused_wide}; clear {told}, refused unclear {unclear}, answers judged {judged}, faces {} of {} judged",
                scene.what,
                named.iter().filter(|n| alone(&n.2)).count(),
                on_piece.len(),
            );
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(25)].join("\n")
    );
}

/// **Near the band, on both sides of it**: a wall from 0 to −1 and a cap,
/// asked at `d` past each end.
#[test]
fn review_each_side_of_the_band() {
    let doc = ProfileDoc::empty_derived("review-band", Tol::witness());
    let (doc, cube) = prim(doc, Block(1.0, 1.0, 1.0));
    let floor = fixture::fname(cube, editor_core::RoleSeg::Cap(editor_core::CapEnd::Start));
    let tol = Tol::witness().get();
    let (plain, wide) = (fixture::run(&doc, &EvalOptions::default()), boxed(&doc));
    use Cmp::{Approx, Greater, Less};
    for side in [1.0, -1.0] {
        for (m, zone) in [
            (0.0, 0),
            (0.5, 0),
            (0.9, 0),
            (1.1, 1),
            (0.5 * tol.k, 1),
            (0.9 * tol.k, 1),
            (1.1 * tol.k, 2),
            (3.0 * tol.k, 2),
        ] {
            let d = side * m * tol.eps;
            // The end stands at 0 (or −1) and the length `d` past it.
            let holds = |cmp| match zone {
                0 => Some(cmp == Approx),
                1 => None,
                _ => Some(cmp == if side > 0.0 { Less } else { Greater }),
            };
            for cmp in [Approx, Greater, Less] {
                for (is, floor_, top, walls) in [
                    // The walls' max is 0 and min −1; the floor's 0, the top's −1.
                    (
                        OffsetIs::Max(cmp, d),
                        holds(cmp),
                        Some(cmp == Less),
                        holds(cmp),
                    ),
                    (
                        OffsetIs::Min(cmp, d),
                        holds(cmp),
                        Some(cmp == Less),
                        Some(cmp == Less),
                    ),
                    (
                        OffsetIs::Min(cmp, -1.0 + d),
                        Some(cmp == Greater),
                        holds(cmp),
                        holds(cmp),
                    ),
                    (
                        OffsetIs::Max(cmp, -1.0 + d),
                        Some(cmp == Greater),
                        holds(cmp),
                        Some(cmp == Greater),
                    ),
                    (OffsetIs::At(d), holds(Approx), Some(false), Some(false)),
                    (
                        OffsetIs::At(-1.0 + d),
                        Some(false),
                        holds(Approx),
                        Some(false),
                    ),
                ] {
                    let want = match (floor_, top, walls) {
                        (Some(a), Some(b), Some(c)) => {
                            Some(usize::from(a) + usize::from(b) + 4 * usize::from(c))
                        }
                        _ => None,
                    };
                    for (lane, got) in [
                        ("f64", ask(&plain, &doc, cube, EntityKind::Face, &floor, is)),
                        (
                            "boxed",
                            ask(&wide, &doc, cube, EntityKind::Face, &floor, is),
                        ),
                    ] {
                        match (got, want) {
                            (Ok(found), Some(want)) => {
                                assert_eq!(found.len(), want, "{lane} {is:?} at {m}ε, side {side}")
                            }
                            (
                                Err(SelectRefusal::InBand {
                                    read: SelectionRead::Offset,
                                    ..
                                }),
                                None,
                            ) => {}
                            (got, want) => {
                                panic!("{lane} {is:?} at {m}ε, side {side}: {got:?}, not {want:?}")
                            }
                        }
                    }
                }
            }
        }
    }
}

/// **How loose an ordinary part is** where nothing reads its edge exactly:
/// told, not judged.
#[test]
fn review_tell_the_loose_reads() {
    for (what, prims, way) in [
        (
            "cross-drilled rod, up the rod",
            vec![
                (Rod(1.0, 4.0), Map::id()),
                (
                    Rod(0.4, 6.0),
                    Map::of([1.0, 0.0, 0.0], FRAC_PI_2, [0.0, 3.0, 2.0]),
                ),
            ],
            V::unit_z(),
        ),
        (
            "the same, along the drill",
            vec![
                (Rod(1.0, 4.0), Map::id()),
                (
                    Rod(0.4, 6.0),
                    Map::of([1.0, 0.0, 0.0], FRAC_PI_2, [0.0, 3.0, 2.0]),
                ),
            ],
            V::unit_y(),
        ),
        (
            "half a ring by its axis, along the axis",
            vec![
                (Ring(2.0, 0.5), Map::id()),
                (
                    Block(8.0, 8.0, 4.0),
                    Map::of([0.0, 0.0, 1.0], 0.0, [0.0, 4.0, -2.0]),
                ),
            ],
            V::unit_z(),
        ),
        (
            "a ring chopped off its axis, along the axis",
            vec![
                (Ring(2.0, 0.5), Map::id()),
                (
                    Block(8.0, 8.0, 4.0),
                    Map::of([0.0, 0.0, 1.0], 0.0, [0.0, 4.9, -2.0]),
                ),
            ],
            V::unit_z(),
        ),
        (
            "a cone cut square to its base, up it",
            vec![
                (Cone(1.0, 2.0), Map::id()),
                (
                    Block(8.0, 8.0, 4.0),
                    Map::of([0.0, 1.0, 0.0], 0.0, [4.4, 0.0, -2.0]),
                ),
            ],
            V::unit_y(),
        ),
    ] {
        let scene = Scene {
            what,
            how: How::Cut,
            prims,
        };
        let (doc, node, _) = build(&scene, Move::Stay);
        let ev = fixture::run(&doc, &EvalOptions::default());
        let Some(value) = framed(&ev, node) else {
            println!("NOT BUILT {what}: {:?}", ev.stand(node));
            continue;
        };
        let body = fixture::in_space(value);
        let unit = UnitVec3::new(way, StandIn::Reading, band()).unwrap();
        println!("{what}");
        let tell = |label: String, of| {
            let r = offsets(&body, of, (Point3::origin(), unit), band()).unwrap();
            println!(
                "  {label}: min [{:.9}, {:.9}] gap {:.2e}; max [{:.9}, {:.9}] gap {:.2e}",
                r.min.below,
                r.min.above,
                r.min.above - r.min.below,
                r.max.below,
                r.max.above,
                r.max.above - r.max.below
            );
        };
        for (f, _) in body.faces() {
            tell(
                format!("face {:?}", topo::query::face_surface_kind(&body, f)),
                OffsetOf::Face(f),
            );
        }
        for (e, _) in body.edges() {
            let pts = along(&body, e, 20000);
            let ends = pts
                .iter()
                .map(|p| p.dot(way))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| {
                    (a.min(x), b.max(x))
                });
            tell(
                format!(
                    "edge {:?} true {ends:.9?}",
                    topo::readback::edge_carrier_kind(&body, e)
                ),
                OffsetOf::Edge(e),
            );
        }
    }
}
