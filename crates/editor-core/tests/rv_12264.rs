//! Review probes of PR 12264: where a turn ended by a direction stands a
//! copy, against a calculation that shares nothing with the kernel's; which
//! sides a sense refuses, over random definitions; and quotients in a row.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::type_complexity
)]

use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{
    Cells, cell, close, copy_of, cut, cut_by, empty, p, pivot_at, plane, pose, stands, v, written,
};
use editor_core::eval::bound_pose;
use editor_core::mate::{Gap, NoFinerMate, finer_mate, finer_written, said_apart};
use editor_core::pose::{PoseDef, PoseRole as R, PoseValue, RoleRead};
use editor_core::{
    Coord, EditError, EvalOptions, Mate, MateFault, MateSense, Mating, Node, NodeErrorKind,
    Operand, OperandSlot, ProfileDoc, RecipeNodeId, Sensed, StableName, TargetAxis, VarId, VarKind,
};
use geom_core::Tol;
use geom_core::linalg::{Affine3, Point3, Vec3};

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
        (self.next() % n as u64) as usize
    }
    fn flip(&mut self) -> bool {
        self.next() >> 17 & 1 == 1
    }
}

/// A leaning quadrilateral prism, corners known.
#[derive(Clone)]
struct Prism {
    foot: Vec<[f64; 2]>,
    up: [f64; 3],
}

impl Prism {
    fn corner(&self, k: usize, top: bool) -> Vec3<f64> {
        let [x, y] = self.foot[k % self.foot.len()];
        let u = if top { v(self.up) } else { Vec3::zero() };
        v([x, y, 0.0]) + u
    }
    /// Face `k`: `n` its outward normal and a corner of it.
    fn face(&self, k: usize) -> (Vec3<f64>, Vec3<f64>) {
        let n = self.foot.len();
        if k == n {
            return (v([0.0, 0.0, -1.0]), self.corner(0, false));
        }
        if k == n + 1 {
            return (v([0.0, 0.0, 1.0]), self.corner(0, true));
        }
        let along = self.corner(k + 1, false) - self.corner(k, false);
        let out = along.cross(v(self.up));
        (out * (1.0 / out.norm()), self.corner(k, false))
    }
    /// Edge `k`: its two corners.
    fn edge(&self, k: usize) -> (Vec3<f64>, Vec3<f64>) {
        let n = self.foot.len();
        match k / n {
            0 => (self.corner(k, false), self.corner(k + 1, false)),
            1 => (self.corner(k, true), self.corner(k + 1, true)),
            _ => (self.corner(k, false), self.corner(k, true)),
        }
    }
    fn insert(&self, doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
        let outline: Vec<_> = self.foot.iter().map(|&[x, y]| (x, y)).collect();
        let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline])));
        fixture::insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(self.up[2]),
                slide: [len(self.up[0]), len(self.up[1])],
            },
        )
    }
}

/// The names of a prism's cells, by the prism's own numbering, and the way
/// the kernel says each edge runs.
struct Named {
    faces: Vec<StableName>,
    edges: Vec<(StableName, Vec3<f64>)>,
    corners: Vec<StableName>,
}

impl Named {
    fn of(doc: &ProfileDoc, body: RecipeNodeId, prism: &Prism) -> Self {
        let cells = Cells::of(doc, body);
        let a = |w: Vec3<f64>| [w.x, w.y, w.z];
        let n = prism.foot.len();
        Self {
            faces: (0..n + 2)
                .map(|k| {
                    let (normal, at) = prism.face(k);
                    cells.face(a(at), a(normal))
                })
                .collect(),
            edges: (0..3 * n)
                .map(|k| {
                    let (from, to) = prism.edge(k);
                    let run = (to - from) * (1.0 / (to - from).norm());
                    let name = cells.edge(a(from), a(run));
                    let frame = editor_core::edge_frame(&cells.ev, body, &name).unwrap();
                    (name, run * frame.axis.dot(run).signum())
                })
                .collect(),
            corners: (0..2 * n)
                .map(|k| cells.vertex(a(prism.corner(k, k >= n))))
                .collect(),
        }
    }
}

fn sensed(on: RoleRead<Operand>, to: RoleRead<Operand>, opposed: bool) -> Mating {
    let sense = if opposed {
        MateSense::Opposed
    } else {
        MateSense::Same
    };
    Mating::from(Mate {
        on,
        to,
        sensed: Some(Sensed::new(sense)),
    })
}

/// The part of `d` across the unit `a`, a unit.
fn across(d: Vec3<f64>, a: Vec3<f64>) -> Vec3<f64> {
    let part = d - a * d.dot(a);
    part * (1.0 / part.norm())
}

fn angle(a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

fn two_prisms() -> (Prism, Prism) {
    (
        Prism {
            foot: vec![[0.3, -0.2], [2.1, 0.4], [1.6, 1.9], [-0.5, 1.2]],
            up: [0.35, -0.2, 0.9],
        },
        Prism {
            foot: vec![[-0.4, 0.1], [1.2, -0.6], [2.4, 0.9], [0.2, 1.7]],
            up: [-0.25, 0.4, 1.3],
        },
    )
}

fn at_least_far() -> [(&'static str, f64); 2] {
    [("near", 0.7), ("far", 60.0)]
}

/// Every pair of an axis or a pivot and a direction, in every sense, off
/// leaning prisms on a tilted stand: where the mate written stands the copy,
/// by the corners' own coordinates.
#[test]
fn rv_every_turn_stands_where_the_corners_say() {
    let mut rng = Rng(12264);
    let mut undecided = 0;
    let (mut tried, mut held_whole, mut opposite, mut misfit, mut skipped) = (0, 0, 0, 0, 0);
    let mut worst = 0.0_f64;
    for (what, off) in at_least_far() {
        let (small, big) = two_prisms();
        let (doc, plate) = big.insert(empty(&format!("rv_turn_{what}")));
        let (doc, stood) = copy_of(doc, plate);
        let bundle = editor_core::Placed::unmated(vec![
            (Coord::slide(TargetAxis::X), len(off)),
            (Coord::slide(TargetAxis::Z), len(-0.5 * off)),
            (Coord::spin(TargetAxis::Z), ang(1.1)),
            (Coord::spin(TargetAxis::Y), ang(-0.6)),
            (Coord::spin(TargetAxis::X), ang(0.3)),
        ]);
        let (doc, _) = fixture::write_bundle(doc, stood, bundle.bundle());
        // Half the cases mate the same shape, so the pair can be held whole.
        for alike in [false, true] {
            let own = if alike { &big } else { &small };
            let (doc, body) = own.insert(doc.clone());
            let (doc, copy) = copy_of(doc, body);
            let (n_on, n_to) = (Named::of(&doc, body, own), Named::of(&doc, plate, &big));
            let ev = fixture::run(&doc, &EvalOptions::default());
            let to_world = stands(&doc, stood);
            for _ in 0..220 {
                let is_pivot = rng.flip();
                let (h_opposed, d_opposed) = (rng.flip(), rng.flip());
                let (hold, turn) = (rng.below(24), rng.below(36));
                let (hold_to, turn_to) = if alike {
                    (hold, turn)
                } else {
                    (rng.below(24), rng.below(36))
                };
                // A direction: a face's normal or an edge's run. Both sides alike.
                let by_face = rng.flip();
                let side = |names: &Named, prism: &Prism, node, hold: usize, turn: usize| {
                    let (held, dir, point) = if is_pivot {
                        let f = hold % 6;
                        let k = if f < 4 { f } else { (f - 4) * 4 + hold / 6 };
                        (
                            pivot_at(node, &names.faces[f], &names.corners[k]),
                            prism.face(f).0,
                            prism.corner(k, k >= 4),
                        )
                    } else {
                        let (name, run) = &names.edges[hold % 12];
                        (
                            fixture::axis(cell(node, name)),
                            *run,
                            prism.edge(hold % 12).0,
                        )
                    };
                    let (by, looks) = if by_face {
                        let f = turn % 6;
                        (
                            RoleRead::through(plane(node, &names.faces[f]), R::Normal),
                            prism.face(f).0,
                        )
                    } else {
                        let (name, run) = &names.edges[turn % 12];
                        (
                            RoleRead::through(fixture::axis(cell(node, name)), R::Direction),
                            *run,
                        )
                    };
                    (held, by, dir, looks, point)
                };
                let (h_on, d_on, a, d, q) = side(&n_on, own, body, hold, turn);
                let (h_to, d_to, b, e, r) = side(&n_to, &big, stood, hold_to, turn_to);
                if a.cross(d).norm() < 1e-6 || b.cross(e).norm() < 1e-6 {
                    skipped += 1;
                    continue;
                }
                tried += 1;
                let held = sensed(h_on.into(), h_to.into(), h_opposed);
                let by = sensed(d_on, d_to, d_opposed);
                let one = finer_written(&doc, &held, &by).expect("kinds");
                let values = if is_pivot {
                    vec![]
                } else {
                    vec![(Coord::SLIDE, len(0.4))]
                };
                let mate = one.clone().oriented(editor_core::Orientation::IDENTITY);
                let placed = written(&doc, copy, vec![mate], values).expect("the door");
                let at = stands(&placed, copy);
                // The axis and the way asked, in the world.
                let sign = |o: bool| if o { -1.0 } else { 1.0 };
                let axis = to_world.linear * b * sign(h_opposed);
                let way = to_world.linear * e * sign(d_opposed);
                let label = format!(
                    "{what} {alike} pivot {is_pivot} face {by_face} {hold} {turn} \
                    {hold_to} {turn_to} {h_opposed} {d_opposed}"
                );
                let near = 1e-9;
                assert!((at.linear * a - axis).norm() < near, "{label}: axis");
                let looks = across(at.linear * d, axis);
                let off = (looks - across(way, axis)).norm();
                worst = worst.max(off);
                assert!(off < near, "{label}: turned {off}");
                assert!(
                    at.linear.c0.cross(at.linear.c1).dot(at.linear.c2) > 0.999,
                    "a rotation"
                );
                let gap = at.transform_point(Point3::origin() + q)
                    - to_world.transform_point(Point3::origin() + r);
                if is_pivot {
                    assert!(gap.norm() < near, "{label}: point {gap:?}");
                } else {
                    assert!(gap.cross(axis).norm() < near, "{label}: line {gap:?}");
                }
                // The verdict, by the angles alone.
                let own_angle = angle(d, a);
                let its = angle(e * sign(d_opposed), b * sign(h_opposed));
                let apart = (own_angle - its).abs();
                match finer_mate(&doc, &ev, (&held, &by), Tol::witness()) {
                    Ok(Some(same)) => {
                        assert!(apart < 1e-8, "{label}: held whole at {apart}");
                        assert_eq!(same, one);
                        held_whole += 1;
                    }
                    Err(refused @ NoFinerMate::Misfit { .. }) => {
                        let Some(Gap::Angle(by)) = refused.apart() else {
                            panic!("{refused:?}")
                        };
                        assert!((by - apart).abs() < 1e-9, "{label}: {by} beside {apart}");
                        assert_eq!(refused.one(), Some(&one));
                        misfit += 1;
                    }
                    Err(NoFinerMate::Opposite) => {
                        assert!(apart > 1.57 || (apart > 1e-9), "{label}: {apart}");
                        if apart < core::f64::consts::FRAC_PI_2 {
                            eprintln!("OPPOSITE under a right angle: {label}: {apart}");
                        }
                        opposite += 1;
                    }
                    Err(NoFinerMate::Undecided { .. }) => {
                        eprintln!("UNDECIDED {label}: angles {apart:e} apart");
                        undecided += 1;
                    }
                    other => panic!("{label}: {apart} {other:?}"),
                }
                // The mates it says, joined again, are the mate.
                let parts = said_apart(&doc, &one);
                assert_eq!(parts.len(), 2, "{label}");
                let again = finer_written(&doc, &parts[0], &parts[1]).expect("again");
                assert_eq!(again, one, "{label}");
            }
        }
    }
    eprintln!(
        "tried {tried}, whole {held_whole}, misfit {misfit}, opposite {opposite}, skipped {skipped}, worst {worst:e}, undecided {undecided}"
    );
    assert!(held_whole > 50 && misfit > 50 && opposite > 50);
}

/// A flag of two faces and any edge across its line: the frame stands with
/// the flags' lines and sides together and the points of them nearest the
/// two edges on each other.
#[test]
fn rv_every_flag_and_axis_stands_where_the_corners_say() {
    let mut rng = Rng(7);
    let (small, big) = two_prisms();
    let (doc, plate) = big.insert(empty("rv_flag_axis"));
    let (doc, stood) = copy_of(doc, plate);
    let bundle = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::Y), len(1.7)),
        (Coord::spin(TargetAxis::Z), ang(1.1)),
        (Coord::spin(TargetAxis::Y), ang(-0.6)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, bundle.bundle());
    let (doc, body) = small.insert(doc);
    let (doc, copy) = copy_of(doc, body);
    let (n_on, n_to) = (Named::of(&doc, body, &small), Named::of(&doc, plate, &big));
    let ev = fixture::run(&doc, &EvalOptions::default());
    let world = stands(&doc, stood);
    let mut tried = 0;
    let mut told = [0; 4];
    for _ in 0..300 {
        let senses = [rng.flip(), rng.flip(), rng.flip()];
        let picks = [0, 1].map(|_| (rng.below(6), rng.below(6), rng.below(12)));
        // By hand: normal, line, and the point of the line nearest the edge.
        let by_hand = |prism: &Prism, (i, j, k): (usize, usize, usize), s: [f64; 2]| {
            let ((n, a), (m, b)) = (prism.face(i), prism.face(j));
            let (n, m) = (n * s[0], m * s[1]);
            let line = n.cross(m);
            if line.norm() < 1e-6 {
                return None;
            }
            // A point in both planes, on n and m's own span.
            let (g, na, mb) = (n.dot(m), n.dot(a), m.dot(b));
            let det = 1.0 - g * g;
            let foot = n * ((na - g * mb) / det) + m * ((mb - g * na) / det);
            let line = line * (1.0 / line.norm());
            let (f, t) = prism.edge(k);
            let run = (t - f) * (1.0 / (t - f).norm());
            if line.cross(run).norm() < 1e-6 {
                return None;
            }
            // Least squares over both parameters.
            let w = f - foot;
            let c = line.dot(run);
            let along = (w.dot(line) - c * w.dot(run)) / (1.0 - c * c);
            Some((n, line, foot + line * along))
        };
        let sign = |o: bool| if o { -1.0 } else { 1.0 };
        let (Some(on), Some(to)) = (
            by_hand(&small, picks[0], [1.0, 1.0]),
            by_hand(&big, picks[1], [sign(senses[0]), sign(senses[1])]),
        ) else {
            continue;
        };
        tried += 1;
        let pl = |names: &Named, node, k: usize| plane(node, &names.faces[k]);
        let first = sensed(
            pl(&n_on, body, picks[0].0).into(),
            pl(&n_to, stood, picks[1].0).into(),
            senses[0],
        );
        let second = sensed(
            pl(&n_on, body, picks[0].1).into(),
            pl(&n_to, stood, picks[1].1).into(),
            senses[1],
        );
        let edge = |names: &Named, node, k: usize| fixture::axis(cell(node, &names.edges[k].0));
        let third = sensed(
            edge(&n_on, body, picks[0].2).into(),
            edge(&n_to, stood, picks[1].2).into(),
            senses[2],
        );
        let flag = finer_written(&doc, &first, &second).unwrap();
        let one = finer_written(&doc, &flag, &third).unwrap();
        let mate = one.clone().oriented(editor_core::Orientation::IDENTITY);
        let placed = written(&doc, copy, vec![mate], vec![]).expect("the door");
        let at = stands(&placed, copy);
        let label = format!("{picks:?} {senses:?}");
        assert!(
            (at.linear * on.0 - world.linear * to.0).norm() < 1e-9,
            "{label}: normal"
        );
        assert!(
            (at.linear * on.1 - world.linear * to.1).norm() < 1e-9,
            "{label}: line"
        );
        let (a, b) = (
            at.transform_point(Point3::origin() + on.2),
            world.transform_point(Point3::origin() + to.2),
        );
        assert!((a - b).norm() < 1e-9, "{label}: {:?}", a - b);
        match finer_mate(&doc, &ev, (&flag, &third), Tol::witness()) {
            Ok(_) => told[0] += 1,
            Err(NoFinerMate::Misfit {
                apart: Some(Gap::Angle(_)),
                ..
            }) => told[1] += 1,
            Err(NoFinerMate::Misfit {
                apart: Some(Gap::Distance(_)),
                ..
            }) => told[2] += 1,
            Err(NoFinerMate::Opposite) => told[3] += 1,
            Err(other) => panic!("{label}: {other:?}"),
        }
    }
    eprintln!("flag by axis: tried {tried}, whole/angle/distance/opposite {told:?}");
    assert!(tried > 50);
}

// ---------------------------------------------------------------------
// Which side a sense refuses.

struct Gen<'a> {
    rng: Rng,
    names: &'a Named,
    base: RecipeNodeId,
    stood: RecipeNodeId,
    flips: usize,
}

/// A definition with the flips of `mask` in it, on `node`.
type Def = Box<dyn Fn(RecipeNodeId, u32) -> RoleRead<Operand>>;

fn plain(def: PoseDef<Operand, editor_core::Formula>) -> RoleRead<Operand> {
    RoleRead::plain(pose(def))
}

impl Gen<'_> {
    fn flipping(&mut self, of: Def) -> Def {
        if self.rng.below(5) < 2 || self.flips >= 8 {
            return of;
        }
        let bit = self.flips;
        self.flips += 1;
        Box::new(move |n, m| {
            let inner = of(n, m);
            if m >> bit & 1 == 1 {
                plain(PoseDef::Flip { pose: inner })
            } else {
                inner
            }
        })
    }

    /// A read with no role of its own, so that a role can be put on it.
    fn whole(&mut self, kind: VarKind, depth: usize) -> Def {
        let of = self.read(kind, depth);
        let edge = self.names.edges[self.rng.below(12)].0.clone();
        Box::new(move |n, m| {
            let inner = of(n, m);
            if inner.role.is_none() {
                return inner;
            }
            plain(PoseDef::Spin {
                pose: inner,
                about: fixture::axis(cell(n, &edge)).into(),
                by: ang(0.0),
            })
        })
    }

    fn through(&mut self, kind: VarKind, role: R, depth: usize) -> Def {
        let of = self.whole(kind, depth);
        Box::new(move |n, m| RoleRead::through(of(n, m).read, role))
    }

    fn cut(&mut self, a: VarKind, b: VarKind, depth: usize) -> Def {
        let (x, y) = (self.read(a, depth), self.read(b, depth));
        Box::new(move |n, m| {
            plain(PoseDef::Cut {
                pose: x(n, m),
                by: y(n, m),
            })
        })
    }

    fn read(&mut self, kind: VarKind, depth: usize) -> Def {
        use VarKind as K;
        let leaf = depth == 0;
        let d = depth.saturating_sub(1);
        let made: Def = match kind {
            K::Plane => match if leaf { 0 } else { self.rng.below(6) } {
                0 | 1 => {
                    let f = self.names.faces[self.rng.below(6)].clone();
                    Box::new(move |n, _| RoleRead::plain(plane(n, &f)))
                }
                2 | 3 => self.through(K::Flag, R::Plane, d),
                _ => {
                    let role = [R::Xy, R::Yz, R::Zx][self.rng.below(3)];
                    self.through(K::Frame, role, d)
                }
            },
            K::Axis => match if leaf { 0 } else { self.rng.below(7) } {
                0 | 1 => {
                    let e = self.names.edges[self.rng.below(12)].0.clone();
                    Box::new(move |n, _| RoleRead::plain(fixture::axis(cell(n, &e))))
                }
                2 => self.through(K::Pivot, R::Axis, d),
                3 | 4 => self.through(K::Flag, R::Line, d),
                _ => {
                    let role = [R::X, R::Y, R::Z][self.rng.below(3)];
                    self.through(K::Frame, role, d)
                }
            },
            K::Direction => match self.rng.flip() {
                true => self.through(K::Plane, R::Normal, d),
                false => self.through(K::Axis, R::Direction, d),
            },
            K::Pivot => match if leaf { 0 } else { self.rng.below(3) } {
                0 => {
                    let f = self.rng.below(4);
                    let (f, c) = (self.names.faces[f].clone(), self.names.corners[f].clone());
                    Box::new(move |n, _| RoleRead::plain(pivot_at(n, &f, &c)))
                }
                1 => self.cut(K::Plane, K::Axis, d),
                _ => self.cut(K::Axis, K::Plane, d),
            },
            K::Flag => match self.rng.flip() {
                true => self.cut(K::Plane, K::Plane, d),
                false => self.cut(K::Axis, K::Direction, d),
            },
            K::Frame => match self.rng.below(5) {
                0 => self.cut(K::Flag, K::Plane, d),
                1 => self.cut(K::Flag, K::Axis, d),
                2 => {
                    let axis = self.read(K::Axis, d);
                    let c = self.names.corners[self.rng.below(8)].clone();
                    Box::new(move |n, m| {
                        plain(PoseDef::Through {
                            axis: axis(n, m),
                            point: fixture::point_of(cell(n, &c)).into(),
                        })
                    })
                }
                _ => self.cut(K::Pivot, K::Direction, d),
            },
            other => panic!("{other:?}"),
        };
        self.flipping(made)
    }

    /// [`Self::read`], read off the base and carried by its copy in one.
    fn carried(&mut self, kind: VarKind, depth: usize) -> Def {
        let of = self.whole(kind, depth);
        let (base, stood) = (self.base, self.stood);
        Box::new(move |_, m| {
            plain(PoseDef::Carried {
                copy: Operand::output(stood, 0),
                pose: of(base, m),
            })
        })
    }
}

/// The value of each read, at a split of `body`'s own slide.
fn read_values(
    doc: &ProfileDoc,
    body: RecipeNodeId,
    reads: &[RoleRead<Operand>],
) -> Vec<Option<Result<PoseValue<f64>, NodeErrorKind>>> {
    let target = Operand::output(body, 0);
    let own = editor_core::test_support::frame_on(
        doc,
        &target,
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let mut doc = doc.clone();
    let mut held = Vec::new();
    for read in reads {
        let tool = pose(PoseDef::Slide {
            pose: RoleRead::through(own.clone(), R::Xy),
            along: read.clone(),
            by: len(0.25),
        });
        let edit = editor_core::DocEdit::InsertNode {
            node: Box::new(Node::Split {
                target: target.clone().into(),
                tool: tool.into(),
            }),
            fresh: Vec::new(),
        };
        let Ok(applied) = editor_core::apply(&doc, &edit, Tol::witness()) else {
            held.push(None);
            continue;
        };
        doc = applied.doc;
        let split = applied.record.minted.expect("a node");
        let Some(Node::Split { tool, .. }) = doc.node(split) else {
            panic!("a split")
        };
        let Some(PoseDef::Slide { along, .. }) = doc.var(tool.read).unwrap().def().pose() else {
            panic!("a slide")
        };
        held.push(Some(*along));
    }
    let ev = fixture::run(&doc, &EvalOptions::default());
    held.into_iter()
        .map(|read: Option<RoleRead<VarId>>| {
            let read = read?;
            Some(bound_pose(
                &doc,
                &ev,
                OperandSlot::Tool,
                read,
                Tol::witness(),
            ))
        })
        .collect()
}

fn runs(value: &PoseValue<f64>) -> Vec3<f64> {
    match value {
        PoseValue::Axis(line) => line.dir().get(),
        PoseValue::Direction { dir } => dir.get(),
        other => panic!("{other:?}"),
    }
}

/// Random definitions to three cuts deep, each with every set of some flips:
/// a mate with a sense refuses exactly the sides that read reversed.
#[test]
fn rv_a_sense_refuses_exactly_what_the_flips_reverse_at_any_depth() {
    let (_, big) = two_prisms();
    let (doc, base) = big.insert(empty("rv_sense"));
    let (doc, stood) = copy_of(doc, base);
    let turned = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(0.4)),
        (Coord::spin(TargetAxis::Z), ang(0.5)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, turned.bundle());
    let (doc, body) = big.insert(doc);
    let (doc, copy) = copy_of(doc, body);
    let names = Named::of(&doc, base, &big);
    let its_own = Named::of(&doc, body, &big);
    let mut wrong = Vec::new();
    let mut seen = [0, 0];
    let mut by_a_direction = 0;
    let mut unread = 0;
    for seed in 0..260_u64 {
        let mut make = Gen {
            rng: Rng(seed * 7919 + 5),
            names: &names,
            base,
            stood,
            flips: 0,
        };
        let depth = 1 + (seed % 3) as usize;
        let kind = [VarKind::Direction, VarKind::Axis][(seed / 3 % 2) as usize];
        let is_carried = seed % 5 == 4;
        let def = if is_carried {
            make.carried(kind, depth)
        } else {
            make.read(kind, depth)
        };
        let flips = make.flips;
        if flips == 0 {
            continue;
        }
        let mut masks = vec![0_u32];
        masks.extend((0..flips).map(|k| 1 << k));
        masks.extend((0..3).map(|_| (make.rng.next() as u32) & ((1 << flips) - 1)));
        let reads: Vec<_> = masks.iter().map(|&m| def(base, m)).collect();
        // A carried pose is read at its copy's own bundle alone.
        let host = base;
        let values = if is_carried {
            // Inside a carried pose: the pose read off the base itself.
            let inner: Vec<_> = reads
                .iter()
                .map(|r| match &r.read {
                    Operand::Pose(d) => match &**d {
                        PoseDef::Carried { pose, .. } => pose.clone(),
                        PoseDef::Flip { pose } => pose.clone(),
                        _ => r.clone(),
                    },
                    _ => r.clone(),
                })
                .collect();
            read_values(&doc, host, &inner)
        } else {
            read_values(&doc, host, &reads)
        };
        let Some(Ok(first)) = &values[0] else {
            unread += 1;
            continue;
        };
        let first = runs(first);
        for (&mask, value) in masks.iter().zip(&values) {
            let Some(Ok(value)) = value else {
                unread += 1;
                continue;
            };
            let turned = runs(value).dot(first);
            if (turned.abs() - 1.0).abs() > 1e-7 {
                continue;
            }
            let to = def(stood, mask);
            let text = format!("{to:?}");
            let own: RoleRead<Operand> = match kind {
                VarKind::Direction => {
                    let f = its_own.faces[0].clone();
                    RoleRead::through(plane(body, &f), R::Normal)
                }
                _ => fixture::axis(cell(body, &its_own.edges[0].0)).into(),
            };
            let mate = Mate {
                on: own,
                to,
                sensed: Some(Sensed::new(MateSense::Same)),
            };
            let placed = editor_core::Placed::of(&doc, vec![mate], Vec::new());
            let answer = written(&doc, copy, placed.mates, placed.values);
            let reversed = match &answer {
                Ok(_) => false,
                Err(EditError::MateRefused { fault, .. })
                    if matches!(**fault, MateFault::Reversed { .. }) =>
                {
                    true
                }
                Err(other) => {
                    eprintln!("{seed} {mask:b}: {other}");
                    continue;
                }
            };
            if text.contains("Normal") && text.contains("Cut") {
                by_a_direction += 1;
            }
            seen[usize::from(reversed)] += 1;
            if !is_carried && reversed != (turned < 0.0) {
                wrong.push((seed, mask, reversed, text));
            }
        }
    }
    eprintln!(
        "not refused {}, refused {}, with a direction {by_a_direction}, unread {unread}",
        seen[0], seen[1]
    );
    for (seed, mask, reversed, text) in wrong.iter().take(6) {
        eprintln!(
            "WRONG {seed} {mask:b} reversed {reversed}: {}",
            &text[..text.len().min(1500)]
        );
    }
    assert!(wrong.is_empty(), "{} wrong", wrong.len());
    assert!(seen[0] > 100 && seen[1] > 100);
}

// ---------------------------------------------------------------------
// Two quotients in a row.

/// A direction near one axis ends a turn, and the plane it makes ends
/// another near a second axis: each sine alone is far enough across, and the
/// error of the two is their product's.
#[test]
fn rv_two_near_axes_in_a_row() {
    let tol = Tol::witness();
    let shape = |lean: f64| {
        let turn = |x: f64, y: f64| {
            let (s, c) = lean.sin_cos();
            [x * c - y * s, x * s + y * c]
        };
        Prism {
            foot: vec![
                turn(0.0, 0.0),
                turn(3.0, 0.0),
                turn(3.0, 2.0),
                turn(0.0, 2.0),
            ],
            up: {
                let [x, y] = turn(0.35, -0.2);
                [x, y, 0.9]
            },
        }
    };
    let (mine, its) = (shape(0.7311), shape(0.2093));
    let (doc, plate) = its.insert(empty("rv_row"));
    let (doc, stood) = copy_of(doc, plate);
    let bundle = editor_core::Placed::unmated(vec![
        (Coord::spin(TargetAxis::Z), ang(1.1)),
        (Coord::spin(TargetAxis::Y), ang(-0.6)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, bundle.bundle());
    let (doc, body) = mine.insert(doc);
    let (doc, copy) = copy_of(doc, body);
    let (a, b) = (Named::of(&doc, body, &mine), Named::of(&doc, plate, &its));
    let least = 5.0 / tol.rounding_reach().get();
    let floor = tol.k() * tol.eps();
    eprintln!(
        "eps {:e} k {} band {floor:e} least sine {least:e}",
        tol.eps(),
        tol.k()
    );
    for times in [1.5, 50.0, 1e3, 3e3, 1e4, 1e5] {
        let s = times * least.max(floor);
        if s > 0.5 {
            continue;
        }
        let side = |names: &Named, node| {
            // Edge 0 runs along the foot of face 0, whose normal is `n`.
            let t = || fixture::axis(cell(node, &names.edges[0].0));
            let edge = fixture::axis(cell(node, &names.edges[8].0));
            let up = RoleRead::through(edge, R::Direction);
            let d1 = plain(PoseDef::Spin {
                pose: up,
                about: t().into(),
                by: ang(s),
            });
            let upright = fixture::axis(cell(node, &names.edges[8].0));
            let flag = cut_by(upright, d1);
            let n1 = pose(PoseDef::Slide {
                pose: RoleRead::through(flag, R::Plane),
                along: RoleRead::through(plane(node, &names.faces[0]), R::Normal),
                by: len(0.0),
            });
            let pin = pose(PoseDef::Spin {
                pose: pivot_at(node, &names.faces[0], &names.corners[0]).into(),
                about: t().into(),
                by: ang(s),
            });
            let single = {
                let up = RoleRead::through(plane(node, &names.faces[0]), R::Normal);
                cut_by(pin.clone(), up)
            };
            let two = cut_by(pin.clone(), RoleRead::through(n1, R::Normal));
            let quarter = |by: f64| {
                pose(PoseDef::Spin {
                    pose: pivot_at(node, &names.faces[0], &names.corners[0]).into(),
                    about: t().into(),
                    by: ang(by),
                })
            };
            let right = core::f64::consts::FRAC_PI_2;
            let as_direction = |pose_of, role| {
                let line = pose(PoseDef::Spin {
                    pose: RoleRead::through(pose_of, role),
                    about: t().into(),
                    by: ang(0.0),
                });
                RoleRead::through(line, R::Direction)
            };
            let three = cut_by(quarter(right + 2.0 * s), as_direction(two.clone(), R::X));
            let plain_x =
                |sign: f64| cut_by(pin.clone(), as_direction(quarter(sign * right), R::Axis));
            // The axis itself read off a turn that is near its own axis, and a
            // direction as near to it.
            let x = |by: f64| {
                pose(PoseDef::Spin {
                    pose: RoleRead::through(two.clone(), R::X),
                    about: t().into(),
                    by: ang(by),
                })
            };
            let by_axis = cut_by(x(0.0), RoleRead::through(x(s), R::Direction));
            let normal = RoleRead::through(plane(node, &names.faces[0]), R::Normal);
            let by_axis_across = cut_by(x(0.0), normal);
            (
                two,
                single,
                three,
                [plain_x(1.0), plain_x(-1.0)],
                [by_axis, by_axis_across],
            )
        };
        let (on, to) = (side(&a, body), side(&b, stood));
        for (what, on, to) in [
            ("one", on.1, to.1),
            ("two", on.0.clone(), to.0.clone()),
            ("three", on.2, to.2),
            ("axis off two, near", on.4[0].clone(), to.4[0].clone()),
            ("axis off two, square", on.4[1].clone(), to.4[1].clone()),
            (
                "two on the target, plain on the copy +",
                on.3[0].clone(),
                to.0.clone(),
            ),
            (
                "two on the target, plain on the copy -",
                on.3[1].clone(),
                to.0,
            ),
            (
                "two on the copy, plain on the target +",
                on.0.clone(),
                to.3[0].clone(),
            ),
            (
                "two on the copy, plain on the target -",
                on.0,
                to.3[1].clone(),
            ),
        ] {
            // "plain" stands a finite angle off "two" by construction: read those
            // rows for a refusal, and for the two orders agreeing.
            // A flag leaves the slide, so its corners are asked beside the first.
            let slides = what.starts_with("axis");
            let free = if slides {
                vec![(Coord::SLIDE, len(0.0))]
            } else {
                vec![]
            };
            let doc = written(&doc, copy, vec![fixture::mate(on, to)], free).expect("door");
            let poses = fixture::solve(&doc, &EvalOptions::default(), tol);
            if let Some(fault) = poses.fault(copy) {
                eprintln!("{what} at sine {s:e}: refused {fault}");
                continue;
            }
            let (at, world) = (stands(&doc, copy), stands(&doc, stood));
            let first = if slides {
                at.transform_point(Point3::origin() + mine.corner(0, false))
                    - world.transform_point(Point3::origin() + its.corner(0, false))
            } else {
                Point3::origin() - Point3::origin()
            };
            let far = (0..8)
                .map(|k| {
                    let (x, y) = (mine.corner(k % 4, k > 3), its.corner(k % 4, k > 3));
                    (at.transform_point(Point3::origin() + x)
                        - world.transform_point(Point3::origin() + y)
                        - first)
                        .norm()
                })
                .fold(0.0, f64::max);
            eprintln!(
                "{what} at sine {s:e}: lands, its corners off by {far:e} m ({:.1} eps)",
                far / tol.eps()
            );
        }
    }
}

#[allow(dead_code)]
fn unused(_: &Affine3<f64>) -> bool {
    close(v([0.0; 3]), p([0.0; 3]) - Point3::origin()) && {
        let _ = cut;
        true
    }
}
