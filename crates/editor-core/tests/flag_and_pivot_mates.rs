//! **A flag and a pivot, read off bodies and mated**
//! (`docs/DESIGN.md` `[variables.poses]`, `[placement.mates]`): each
//! row writes its poses and its mate through the document's doors, and
//! judges where a copy stands by the planes, edges and points of the
//! two bodies.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use crate::fixture::{self, ang, len};
use editor_core::eval::bound_pose;
use editor_core::pose::{PoseConstruction, PoseDef, PoseRead, PoseReadFault, PoseRole, RoleRead};
use editor_core::{
    BodyRead, Coord, DocEdit, EditError, EvalOptions, Formula, LoopProgram, Mate, MateFault,
    MateSense, Mating, NoChartWhy, Node, NodeErrorKind, Operand, OperandSlot, Orientation,
    PoseValue, ProfileDoc, ProfileProgram, RecipeNodeId, Recording, Sensed, StableName, TargetAxis,
    VarId, VarKind,
};
use geom_core::Tol;
use geom_core::linalg::{Affine3, Point3, Vec3};
use geom_core::test_support::RawEnds as _;

type Slide = (Coord<Operand>, Formula);

fn v(at: [f64; 3]) -> Vec3<f64> {
    Vec3::new(at[0], at[1], at[2])
}

fn p(at: [f64; 3]) -> Point3<f64> {
    Point3::origin() + v(at)
}

fn close(a: Vec3<f64>, b: Vec3<f64>) -> bool {
    (a - b).norm() < 1e-9
}

/// The prism of height `height` over `outline`, on its own `xy`.
fn prism(doc: ProfileDoc, outline: &[(f64, f64)], height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline.to_vec()])));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
        },
    )
}

/// A cylinder of radius `r` and height `height` about its own `z`.
fn rod(doc: ProfileDoc, r: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: len(r),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
        },
    )
}

/// An empty document.
fn empty(name: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(name, Tol::witness())
}

/// The names of a body's cells, by where they lie in its own
/// coordinates.
struct Cells {
    body: RecipeNodeId,
    ev: editor_core::Evaluation<f64>,
}

impl Cells {
    fn of(doc: &ProfileDoc, body: RecipeNodeId) -> Self {
        Self {
            body,
            ev: fixture::run(doc, &EvalOptions::default()),
        }
    }

    /// The flat face through `at` whose outward normal is `n`.
    fn face(&self, at: [f64; 3], n: [f64; 3]) -> StableName {
        editor_core::all_faces(&self.ev, self.body)
            .into_iter()
            .find(|name| {
                let f = editor_core::face_frame(&self.ev, self.body, name).expect("a frame");
                let normal = f.axis * f.sense.signed(1.0);
                editor_core::face_carrier_kind(&self.ev, self.body, name)
                    == Ok(geom::SurfaceKind::Plane)
                    && close(normal, v(n))
                    && (f.origin - p(at)).dot(v(n)).abs() < 1e-9
            })
            .unwrap_or_else(|| panic!("no face through {at:?} faces {n:?}"))
    }

    /// The edge through `at` along or about `dir`.
    fn edge(&self, at: [f64; 3], dir: [f64; 3]) -> StableName {
        editor_core::all_edges(&self.ev, self.body)
            .into_iter()
            .find(|name| {
                let e = editor_core::edge_frame(&self.ev, self.body, name).expect("a frame");
                e.axis.cross(v(dir)).norm() < 1e-9
                    && (e.origin - p(at)).cross(v(dir)).norm() < 1e-9
                    && (editor_core::edge_carrier_kind(&self.ev, self.body, name)
                        == Ok(geom::CurveKind::Line)
                        || close(e.origin - Point3::origin(), v(at)))
            })
            .unwrap_or_else(|| panic!("no edge at {at:?} along {dir:?}"))
    }

    /// The vertex at `at`.
    fn vertex(&self, at: [f64; 3]) -> StableName {
        editor_core::all_vertices(&self.ev, self.body)
            .into_iter()
            .find(|name| {
                let q = editor_core::vertex_position(&self.ev, self.body, name).expect("a point");
                (q - p(at)).norm() < 1e-9
            })
            .unwrap_or_else(|| panic!("no vertex at {at:?}"))
    }
}

/// A cell of `body`, named.
fn cell(body: RecipeNodeId, name: &StableName) -> Operand {
    Operand::select(Operand::output(body, 0), vec![name.clone()])
}

fn pose(def: PoseDef<Operand, Formula>) -> Operand {
    Operand::Pose(Box::new(def))
}

fn plane(body: RecipeNodeId, face: &StableName) -> Operand {
    fixture::plane(cell(body, face))
}

fn flag(body: RecipeNodeId, face: &StableName, edge: &StableName) -> Operand {
    pose(PoseDef::Flag {
        face: cell(body, face),
        edge: cell(body, edge),
    })
}

fn cut(plane: Operand, by: Operand) -> Operand {
    pose(PoseDef::Cut {
        pose: plane.into(),
        by: by.into(),
    })
}

fn pivot(body: RecipeNodeId, of: &StableName) -> Operand {
    pose(PoseDef::Pivot { of: cell(body, of) })
}

fn pivot_at(body: RecipeNodeId, face: &StableName, vertex: &StableName) -> Operand {
    pose(PoseDef::PivotAt {
        face: cell(body, face),
        vertex: cell(body, vertex),
    })
}

/// Each of `defs` evaluated, where a split of `body` reads it: a slide
/// of the body's own `xy` runs along what its role gives.
fn values(
    doc: &ProfileDoc,
    body: RecipeNodeId,
    defs: &[(Operand, PoseRole)],
) -> Vec<Result<PoseValue<f64>, NodeErrorKind>> {
    let target = Operand::output(body, 0);
    let own = editor_core::test_support::frame_on(
        doc,
        &target,
        &editor_core::Frame::IDENTITY,
        Tol::witness(),
    );
    let mut doc = doc.clone();
    let mut reads = Vec::new();
    for (def, role) in defs {
        let tool = pose(PoseDef::Slide {
            pose: RoleRead::through(own.clone(), PoseRole::Xy),
            along: RoleRead::through(def.clone(), *role),
            by: len(0.25),
        });
        let (next, split) = fixture::insert(
            doc,
            Node::Split {
                target: target.clone().into(),
                tool: tool.into(),
            },
        );
        doc = next;
        let Some(Node::Split { tool, .. }) = doc.node(split) else {
            panic!("a split")
        };
        let Some(PoseDef::Slide { along, .. }) = doc.var(tool.read).unwrap().def().pose() else {
            panic!("a slide")
        };
        reads.push(RoleRead::<VarId>::plain(along.read));
    }
    let ev = fixture::run(&doc, &EvalOptions::default());
    reads
        .into_iter()
        .map(|read| bound_pose(&doc, &ev, OperandSlot::Tool, read, Tol::witness()))
        .collect()
}

/// [`values`] of one definition.
fn value(
    doc: &ProfileDoc,
    body: RecipeNodeId,
    def: &Operand,
    role: PoseRole,
) -> Result<PoseValue<f64>, NodeErrorKind> {
    values(doc, body, &[(def.clone(), role)]).remove(0)
}

/// A flag's line, side and normal, and a point of the line.
fn flag_parts(value: Result<PoseValue<f64>, NodeErrorKind>) -> [Vec3<f64>; 4] {
    let Ok(PoseValue::Flag(flag)) = value else {
        panic!("a flag, not {value:?}")
    };
    let foot = flag.line().foot() - Point3::origin();
    assert!(
        foot.dot(flag.line().dir().get()).abs() < 1e-9,
        "the line is held by its point nearest the origin: {foot:?}"
    );
    [
        flag.line().dir().get(),
        flag.side().get(),
        flag.normal().get(),
        foot,
    ]
}

/// A loose copy of `body` in the world.
fn copy_of(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let read = BodyRead::plain(Operand::output(body, 0));
    fixture::insert(doc, fixture::stood(read))
}

/// Where `placement`'s copy stands.
fn stands(doc: &ProfileDoc, placement: RecipeNodeId) -> Affine3<f64> {
    let poses = fixture::solve(doc, &EvalOptions::default(), Tol::witness());
    if let Some(fault) = poses.fault(placement) {
        panic!("the placement refused: {fault}");
    }
    poses.relative_map(placement).expect("the copy stands")
}

/// Why `placement` refused.
fn refused(doc: &ProfileDoc, placement: RecipeNodeId) -> MateFault {
    let poses = fixture::solve(doc, &EvalOptions::default(), Tol::witness());
    poses
        .fault(placement)
        .cloned()
        .expect("the placement refuses")
}

/// `mates` and `values` written whole onto `placement`: what the door
/// answers.
fn written(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    mates: Vec<Mate<Formula>>,
    values: Vec<Slide>,
) -> Result<ProfileDoc, EditError> {
    let edit = DocEdit::SetConstraints {
        placement,
        constraints: editor_core::Placed { mates, values }.bundle(),
        fresh: Vec::new(),
    };
    editor_core::apply(doc, &edit, Tol::witness()).map(|applied| applied.doc)
}

/// The base: an L in plan, `4 × 3` with its corner notched to a tread at
/// `y = 1` and a riser at `x = 1`, one high, stood in the world turned by
/// 0.4 about `z` and moved. The body and its copy.
const BASE: [(f64, f64); 6] = [
    (0.0, 0.0),
    (4.0, 0.0),
    (4.0, 1.0),
    (1.0, 1.0),
    (1.0, 3.0),
    (0.0, 3.0),
];

fn stood_base(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, base) = prism(doc, &BASE, 1.0);
    let (doc, copy) = copy_of(doc, base);
    let values = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(0.3)),
        (Coord::slide(TargetAxis::Y), len(-0.7)),
        (Coord::slide(TargetAxis::Z), len(1.1)),
        (Coord::spin(TargetAxis::X), ang(0.2)),
        (Coord::spin(TargetAxis::Z), ang(0.4)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, copy, values.bundle());
    (doc, base, copy)
}

/// A block `2 × 1.5 × 0.5` on its own `xy`: the body a row seats.
fn block(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, body) = prism(doc, &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)], 0.5);
    let (doc, copy) = copy_of(doc, body);
    (doc, body, copy)
}

/// Whether the plane `(a, n)` of a copy at `at` lies on the plane `(b,
/// m)` of one at `to`, the two normals the same way or `opposed`.
fn on_plane(
    (at, a, n): (&Affine3<f64>, [f64; 3], [f64; 3]),
    (to, b, m): (&Affine3<f64>, [f64; 3], [f64; 3]),
    opposed: bool,
) -> bool {
    let (n, m) = (at.linear * v(n), to.linear * v(m));
    let m = if opposed { -m } else { m };
    let off = at.transform_point(p(a)) - to.transform_point(p(b));
    close(n, m) && off.dot(m).abs() < 1e-9
}

/// **A flag of a face and its edge holds the face's plane, the edge's
/// line and the side the face lies on**, over the two walls of an
/// L-shaped prism that meet at its inner corner, and its top and bottom:
/// the normal outward, the side into the face, and the line running with
/// the face on its left. A plane cut by
/// the wall across the edge is the same flag where the edge is convex,
/// and lies on the line's other side at the one that is not, where the
/// wall's material is the other way.
#[test]
fn a_flag_lies_on_its_faces_side_of_the_edge() {
    let (doc, body) = prism(empty("flag_reads"), &BASE, 1.0);
    let cells = Cells::of(&doc, body);
    let n = BASE.len();
    let at = |k: usize, z: f64| [BASE[k % n].0, BASE[k % n].1, z];
    let run = |k: usize| {
        let d = v(at(k + 1, 0.0)) - v(at(k, 0.0));
        d * (1.0 / d.norm())
    };
    let array = |d: Vec3<f64>| [d.x, d.y, d.z];
    let up = v([0.0, 0.0, 1.0]);
    let wall = |k: usize| cells.face(at(k, 0.0), array(run(k).cross(up)));
    let top = cells.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let bottom = cells.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let mut asked = Vec::new();
    // The tread, which ends at the inner corner, and the riser from it.
    for k in [2, 3] {
        let (d, left) = (run(k), up.cross(run(k)));
        let here = || wall(k);
        let above = cells.edge(at(k, 1.0), array(d));
        let below = cells.edge(at(k, 0.0), array(d));
        // The vertical edge at the wall's end, the next wall across it.
        let end = cells.edge(at(k + 1, 0.0), [0.0, 0.0, 1.0]);
        let convex = d.cross(run(k + 1)).z > 0.0;
        let next = [v(at(k + 1, 0.0)), -d, -left, up];
        let on_top = [v(at(k, 1.0)), left, up, d];
        let on_bottom = [v(at(k, 0.0)), left, -up, -d];
        let on_wall = [v(at(k, 1.0)), -up, -left, -d];
        asked.push((top.clone(), above.clone(), here(), true, on_top));
        asked.push((bottom.clone(), below, here(), true, on_bottom));
        asked.push((here(), above, top.clone(), true, on_wall));
        asked.push((here(), end, wall(k + 1), convex, next));
    }
    let defs: Vec<_> = asked
        .iter()
        .flat_map(|(face, edge, across, ..)| {
            let made = cut(plane(body, face), plane(body, across));
            [flag(body, face, edge), made].map(|def| (def, PoseRole::Line))
        })
        .collect();
    let mut read = values(&doc, body, &defs).into_iter().map(flag_parts);
    for (face, edge, _, convex, [on_line, w_side, w_normal, w_line]) in asked {
        let [line, side, normal, foot] = read.next().expect("the flag");
        assert!(close(normal, w_normal), "{face:?} looks out: {normal:?}");
        assert!(close(side, w_side), "{edge:?}'s side: {side:?}");
        assert!(close(line, w_line), "{edge:?} keeps the face on its left");
        assert!(
            (on_line - foot).cross(line).norm() < 1e-9,
            "the flag stands on the edge: {foot:?}"
        );
        let [c_line, c_side, c_normal, c_foot] = read.next().expect("the cut");
        let s = if convex { 1.0 } else { -1.0 };
        assert!(close(c_normal, normal) && close(c_foot, foot), "{edge:?}");
        assert!(
            close(c_side, side * s) && close(c_line, line * s),
            "{edge:?}, convex {convex}: {c_side:?} beside {side:?}"
        );
    }
}

/// `profile` turned whole about the line along its `y` through `(0.25, 0)`,
/// and the face of it on a `kind`.
fn turned(
    name: &str,
    profile: ProfileProgram<Formula>,
    kind: geom::SurfaceKind,
) -> (ProfileDoc, RecipeNodeId, StableName) {
    let (doc, profile) = fixture::insert(empty(name), Node::Profile(profile));
    let about = (0.25, 0.0);
    let whole = ang(std::f64::consts::TAU);
    let (doc, body) = fixture::insert(
        doc,
        fixture::revolve_about(profile, about, fixture::along_y(), whole),
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    let face = editor_core::all_faces(&ev, body)
        .into_iter()
        .find(|n| editor_core::face_carrier_kind(&ev, body, n) == Ok(kind))
        .unwrap_or_else(|| panic!("no face on a {kind:?}"));
    (doc, body, face)
}

/// **A pivot of a cone stands at its apex, and of a torus at its
/// centre**, each on the axis the body turns about.
#[test]
fn a_cone_and_a_torus_each_give_a_pivot() {
    let cone = fixture::desc(vec![vec![(0.25, 0.0), (1.25, 0.0), (0.25, 2.0)]]);
    let tube = ProfileProgram {
        loops: vec![LoopProgram::Circle {
            centre: [len(2.25), len(0.7)],
            radius: len(0.5),
        }],
        ids: Vec::new(),
        on: None,
    };
    for (name, profile, kind, at) in [
        ("pivot_cone", cone, geom::SurfaceKind::Cone, 2.0),
        ("pivot_torus", tube, geom::SurfaceKind::Torus, 0.7),
    ] {
        let (doc, body, face) = turned(name, profile, kind);
        let read = value(&doc, body, &pivot(body, &face), PoseRole::Axis);
        let Ok(PoseValue::Pivot { point, dir }) = read else {
            panic!("a pivot, not {read:?}")
        };
        assert!(
            close(point - Point3::origin(), v([0.25, at, 0.0])),
            "{name}: {point:?}"
        );
        assert!((dir.get().y.abs() - 1.0).abs() < 1e-12, "{name}: {dir:?}");
    }
}

/// **A pivot of a rim, and of a face with its vertex**: a circular edge's
/// centre and axis, and the outward normal through the vertex.
#[test]
fn a_pivot_is_an_axis_with_a_point_on_it() {
    let (doc, rod) = rod(empty("pivot_reads"), 0.5, 2.0);
    let (doc, body, _) = block(doc);
    let (round, flat) = (Cells::of(&doc, rod), Cells::of(&doc, body));
    let rim = round.edge([0.0, 0.0, 2.0], [0.0, 0.0, 1.0]);
    let read = value(&doc, rod, &pivot(rod, &rim), PoseRole::Axis);
    let Ok(PoseValue::Pivot { point, dir }) = read else {
        panic!("a pivot, not {read:?}")
    };
    assert!(close(point - Point3::origin(), v([0.0, 0.0, 2.0])));
    assert!((dir.get().z.abs() - 1.0).abs() < 1e-12, "{dir:?}");

    let bottom = flat.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let corner = flat.vertex([2.0, 1.5, 0.0]);
    let read = value(
        &doc,
        body,
        &pivot_at(body, &bottom, &corner),
        PoseRole::Axis,
    );
    let Ok(PoseValue::Pivot { point, dir }) = read else {
        panic!("a pivot, not {read:?}")
    };
    assert!(close(point - Point3::origin(), v([2.0, 1.5, 0.0])));
    assert!(close(dir.get(), v([0.0, 0.0, -1.0])), "the outward normal");
}

/// **A read its cells do not determine refuses, by name.**
#[test]
fn a_flag_or_a_pivot_its_cells_do_not_give_refuses() {
    let (doc, rod) = rod(empty("flag_refusals"), 0.5, 2.0);
    let (doc, body, copy) = block(doc);
    let (doc, other) = copy_of(doc, body);
    let (round, flat) = (Cells::of(&doc, rod), Cells::of(&doc, body));
    let cap = round.face([0.0, 0.0, 2.0], [0.0, 0.0, 1.0]);
    let rim = round.edge([0.0, 0.0, 2.0], [0.0, 0.0, 1.0]);
    let wall = editor_core::all_faces(&round.ev, rod)
        .into_iter()
        .find(|name| {
            editor_core::face_carrier_kind(&round.ev, rod, name) == Ok(geom::SurfaceKind::Cylinder)
        })
        .expect("a round wall");
    let bottom = flat.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let top = flat.face([0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let low = flat.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let corner = flat.vertex([0.0, 0.0, 0.0]);
    let (line, axis) = (PoseRole::Line, PoseRole::Axis);
    let round = values(
        &doc,
        rod,
        &[
            (flag(rod, &wall, &rim), line),
            (flag(rod, &cap, &rim), line),
        ],
    );
    let flat = values(
        &doc,
        body,
        &[
            (flag(body, &top, &low), line),
            (pivot_at(body, &top, &corner), axis),
            (pivot(body, &low), axis),
            (pivot(body, &top), axis),
            (cut(plane(body, &top), plane(body, &bottom)), line),
        ],
    );
    // The same edge's name, read out of another copy of the body.
    let elsewhere = pose(PoseDef::Flag {
        face: cell(copy, &bottom),
        edge: cell(other, &low),
    });
    let elsewhere = value(&doc, copy, &elsewhere, line);
    let faults: Vec<_> = round
        .into_iter()
        .chain([elsewhere])
        .chain(flat)
        .map(|read| read.expect_err("a refused read"))
        .collect();
    use NodeErrorKind::{PoseDegenerate, PoseRead as Refused};
    assert!(
        matches!(
            &faults[..],
            [
                Refused {
                    fault: PoseReadFault::NotPlanar { .. },
                    ..
                },
                Refused {
                    fault: PoseReadFault::NotStraight {
                        carrier: geom::CurveKind::Circle
                    },
                    ..
                },
                Refused {
                    fault: PoseReadFault::NotOfTheFace {
                        read: PoseRead::Edge
                    },
                    ..
                },
                Refused {
                    fault: PoseReadFault::NotOfTheFace {
                        read: PoseRead::Edge
                    },
                    ..
                },
                Refused {
                    fault: PoseReadFault::NotOfTheFace {
                        read: PoseRead::Vertex
                    },
                    ..
                },
                Refused {
                    fault: PoseReadFault::NoPivot { .. },
                    ..
                },
                Refused {
                    fault: PoseReadFault::NoPivot { .. },
                    ..
                },
                PoseDegenerate {
                    construction: PoseConstruction::Cut
                },
            ]
        ),
        "{faults:?}"
    );
}

/// **A flag mate rests two faces with their edges on one line, and leaves
/// one slide**: a block's bottom on the base's top, its front wall level
/// with the base's front. The slide is measured from the origins, along
/// the base's own edge as its face runs, whichever way up the target was
/// written.
#[test]
fn a_flag_mate_seats_a_block_flush_and_slides_it_along_the_edge() {
    let (doc, base, stood) = stood_base(empty("flag_seat"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let mate = fixture::mate(
        flag(body, &bottom, &low),
        fixture::flip(flag(stood, &top, &front)),
    );
    // The same seat with the copy's side turned over in the target's stead.
    let other = fixture::mate(
        fixture::flip(flag(body, &bottom, &low)),
        flag(stood, &top, &front),
    );
    let mut stood_at = Vec::new();
    for mate in [mate, other] {
        for by in [0.0, 0.9] {
            let (doc, _) = fixture::mated(
                doc.clone(),
                copy,
                mate.clone(),
                &[(Coord::Slide(None), len(by))],
            );
            let (at, to) = (stands(&doc, copy), stands(&doc, stood));
            let o = [0.0; 3];
            let (z, y) = ([0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
            assert!(on_plane((&at, o, [0.0, 0.0, -1.0]), (&to, z, z), true));
            assert!(on_plane((&at, o, y), (&to, o, y), false), "flush in front");
            let along = to.linear * v([1.0, 0.0, 0.0]);
            assert!(
                (at.translation.dot(along) - by).abs() < 1e-9,
                "slid by {by}"
            );
            stood_at.push(at);
        }
    }
    let same = |a: &Affine3<f64>, b: &Affine3<f64>| {
        close(a.translation, b.translation) && close(a.linear.c0, b.linear.c0)
    };
    assert!(same(&stood_at[0], &stood_at[2]) && same(&stood_at[1], &stood_at[3]));
}

/// **A foot on the plate, and this side level with that side**: four
/// faces, no two sharing an edge a flag could name on the base. The
/// block's bottom rests on the base's tread, and its side lies level with
/// the base's far end.
///
/// **A side against a fence** is the same mate with the fence's plane
/// turned over inside the cut: the fence's material is on its other side,
/// so its flip says which side of the line the foot lies on, and the mate
/// admits it.
#[test]
fn a_foot_on_a_plate_stands_level_with_a_side_or_against_a_fence() {
    let (doc, base, stood) = stood_base(empty("cut_seat"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let tread = under.face([4.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let side = over.face([0.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    let foot = || cut(plane(body, &bottom), plane(body, &side));
    let seat = |by: Operand| {
        let mate = fixture::mate(foot(), fixture::flip(cut(plane(stood, &tread), by)));
        let (doc, _) = fixture::mated(doc.clone(), copy, mate, &[(Coord::Slide(None), len(0.0))]);
        (stands(&doc, copy), stands(&doc, stood))
    };
    let rests = |at: &Affine3<f64>, to: &Affine3<f64>| {
        let on = (to, [4.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
        on_plane((at, [0.0; 3], [0.0, 0.0, -1.0]), on, true)
    };
    let inside = |at: &Affine3<f64>, to: &Affine3<f64>| {
        let into = to.linear.transpose() * (at.linear * v([1.0, 0.0, 0.0]));
        into.x
    };

    // Level with the base's back end, which shares no edge with the tread.
    let back = under.face([0.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    let (at, to) = seat(plane(stood, &back));
    assert!(rests(&at, &to));
    let level = (&to, [0.0; 3], [-1.0, 0.0, 0.0]);
    assert!(on_plane((&at, [0.0; 3], [-1.0, 0.0, 0.0]), level, false));
    assert!(inside(&at, &to) > 0.5, "over the plate");

    // Against the riser, whose face looks the other way.
    let fence = under.face([1.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
    let (at, to) = seat(fixture::flip(plane(stood, &fence)));
    assert!(rests(&at, &to));
    let against = (&to, [1.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
    assert!(on_plane((&at, [0.0; 3], [-1.0, 0.0, 0.0]), against, true));
    assert!(inside(&at, &to) > 0.5, "clear of the fence");

    // Unflipped, the fence keeps the side its own material is on: the
    // block stands on the fence's far side, turned end for end.
    let (at, to) = seat(plane(stood, &fence));
    assert!(rests(&at, &to));
    assert!(inside(&at, &to) < -0.5, "through the fence");
}

/// A plate `4 × 3 × 1` with a hole of radius 0.5 through its middle,
/// stood in the world moved and turned, and a bolt of that radius.
struct Bolted {
    doc: ProfileDoc,
    plate: RecipeNodeId,
    stood: RecipeNodeId,
    bolt: RecipeNodeId,
    copy: RecipeNodeId,
}

const HOLE: [f64; 3] = [2.0, 1.5, 1.0];

fn bolted(name: &str) -> Bolted {
    let mut program = fixture::desc(vec![vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)]]);
    program.loops.push(LoopProgram::Circle {
        centre: [len(HOLE[0]), len(HOLE[1])],
        radius: len(0.5),
    });
    let (doc, profile) = fixture::insert(empty(name), Node::Profile(program));
    let (doc, plate) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(HOLE[2]),
        },
    );
    let (doc, stood) = copy_of(doc, plate);
    let values = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(0.6)),
        (Coord::slide(TargetAxis::Z), len(-0.2)),
        (Coord::spin(TargetAxis::X), ang(0.3)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, values.bundle());
    let (doc, bolt) = rod(doc, 0.5, 2.0);
    let (doc, copy) = copy_of(doc, bolt);
    Bolted {
        doc,
        plate,
        stood,
        bolt,
        copy,
    }
}

impl Bolted {
    /// The plate's hole's upper rim, on its copy.
    fn rim(&self) -> Operand {
        let rim = Cells::of(&self.doc, self.plate).edge(HOLE, [0.0, 0.0, 1.0]);
        pivot(self.stood, &rim)
    }

    /// The bolt's rim at height `z`.
    fn bolt_rim(&self, z: f64) -> Operand {
        let rim = Cells::of(&self.doc, self.bolt).edge([0.0, 0.0, z], [0.0, 0.0, 1.0]);
        pivot(self.bolt, &rim)
    }
}

/// **A pivot mate puts a rim on a rim and leaves the spin**: a bolt's end
/// in a hole's mouth, centre on centre and coaxial, its sense saying which
/// way the bolt runs, and its spin turning it in place about the hole.
#[test]
fn a_pivot_mate_seats_a_rim_on_a_rim_and_leaves_the_spin() {
    let b = bolted("pivot_seat");
    let mut runs = Vec::new();
    let (foot, mouth) = (b.bolt_rim(2.0), b.rim());
    let to = stands(&b.doc, b.stood);
    let centre = to.transform_point(p(HOLE));
    for sense in [MateSense::Same, MateSense::Opposed] {
        let mut turned = Vec::new();
        for spin in [0.0, 0.7] {
            let orient = match sense {
                MateSense::Same => Orientation::IDENTITY,
                MateSense::Opposed => {
                    Orientation::nearest(&geom_core::linalg::Mat3::rotation_about(
                        v([1.0, 0.0, 0.0]),
                        std::f64::consts::PI,
                    ))
                }
            };
            let mate = Mate {
                on: foot.clone().into(),
                to: mouth.clone().into(),
                sensed: Some(Sensed { sense, orient }),
            };
            let (doc, _) = fixture::mated(b.doc.clone(), b.copy, mate, &[(Coord::SPIN, ang(spin))]);
            let at = stands(&doc, b.copy);
            assert!(
                close(
                    at.transform_point(p([0.0, 0.0, 2.0])) - centre,
                    Vec3::zero()
                ),
                "{sense:?} at {spin}: centre on centre"
            );
            let (axis, hole) = (at.linear.c2, to.linear.c2);
            assert!(axis.cross(hole).norm() < 1e-9, "coaxial");
            turned.push((axis.dot(hole), at.linear.c0));
        }
        let [(way, x0), (other, x1)] = turned[..] else {
            panic!("two spins")
        };
        assert!((way - other).abs() < 1e-9, "a spin keeps the axis");
        assert!((x0.dot(x1) - 0.7_f64.cos()).abs() < 1e-9, "turned by 0.7");
        runs.push(way);
    }
    assert!(
        (runs[0] + runs[1]).abs() < 1e-9,
        "the sense turns the bolt round: {runs:?}"
    );
}

/// **Neither kind is mated beside another**: a flag and a pivot each fix
/// five equations, so any second mate repeats one of them, as an axis and
/// a plane do on one bolt. Nor does either leave a freedom that is not its
/// own.
#[test]
fn a_flag_or_a_pivot_refuses_a_second_mate_and_a_value_it_does_not_leave() {
    let b = bolted("second_mates");
    let cells = Cells::of(&b.doc, b.bolt);
    let plate = Cells::of(&b.doc, b.plate);
    let top = plate.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let end = cells.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let rim = cells.edge([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let hole = plate.edge(HOLE, [0.0, 0.0, 1.0]);
    let rest = || fixture::opposed(plane(b.bolt, &end), plane(b.stood, &top));
    let coaxial = || {
        fixture::same(
            fixture::axis(cell(b.bolt, &rim)),
            fixture::axis(cell(b.stood, &hole)),
        )
    };
    let (foot, mouth) = (b.bolt_rim(0.0), b.rim());
    let seated = || fixture::same(foot.clone(), mouth.clone());
    let spin = || (Coord::SPIN, Formula::zero(editor_core::Dimension::Angle));
    let slide = |c: Coord<Operand>| (c, Formula::zero(editor_core::Dimension::Length));
    let over = |doc: &ProfileDoc, copy, mates, values| {
        let refused = written(doc, copy, mates, values);
        assert!(
            matches!(&refused, Err(EditError::MateRefused { fault, .. }) if matches!(**fault, MateFault::Overconstrained { .. })),
            "{refused:?}"
        );
    };
    over(&b.doc, b.copy, vec![coaxial(), rest()], vec![spin()]);
    over(&b.doc, b.copy, vec![seated(), rest()], vec![spin()]);
    over(&b.doc, b.copy, vec![seated(), coaxial()], vec![spin()]);
    let up = slide(Coord::slide(TargetAxis::Z));
    over(&b.doc, b.copy, vec![seated()], vec![spin(), up.clone()]);
    assert!(written(&b.doc, b.copy, vec![seated()], vec![spin()]).is_ok());

    let (doc, body, copy) = block(b.doc.clone());
    let block = Cells::of(&doc, body);
    let bottom = block.face([0.0; 3], [0.0, 0.0, -1.0]);
    let low = block.edge([0.0; 3], [1.0, 0.0, 0.0]);
    let front = plate.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let flush = || {
        fixture::mate(
            flag(body, &bottom, &low),
            fixture::flip(flag(b.stood, &top, &front)),
        )
    };
    let on_top = fixture::opposed(plane(body, &bottom), plane(b.stood, &top));
    over(
        &doc,
        copy,
        vec![flush(), on_top],
        vec![slide(Coord::Slide(None))],
    );
    over(&doc, copy, vec![flush()], vec![up]);
    over(
        &doc,
        copy,
        vec![flush()],
        vec![slide(Coord::Slide(None)), spin()],
    );
    assert!(written(&doc, copy, vec![flush()], vec![slide(Coord::Slide(None))]).is_ok());
}

/// **A pivot mate holds its sense and a flag mate holds none**, each
/// refused the other way.
#[test]
fn a_pivot_mate_holds_a_sense_and_a_flag_mate_none() {
    let b = bolted("senses");
    let (doc, body, copy) = block(b.doc.clone());
    let block = Cells::of(&doc, body);
    let bottom = block.face([0.0; 3], [0.0, 0.0, -1.0]);
    let low = block.edge([0.0; 3], [1.0, 0.0, 0.0]);
    let plate = Cells::of(&doc, b.plate);
    let top = plate.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = plate.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let spin = (Coord::SPIN, Formula::zero(editor_core::Dimension::Angle));
    let slide = (
        Coord::Slide(None),
        Formula::zero(editor_core::Dimension::Length),
    );
    let unsensed = fixture::mate(b.bolt_rim(0.0), b.rim());
    let sensed = fixture::same(flag(body, &bottom, &low), flag(b.stood, &top, &front));
    for (kind, refused) in [
        (
            VarKind::Pivot,
            written(&doc, b.copy, vec![unsensed], vec![spin]),
        ),
        (
            VarKind::Flag,
            written(&doc, copy, vec![sensed], vec![slide]),
        ),
    ] {
        assert!(
            matches!(&refused, Err(EditError::MateRefused { fault, .. })
                if matches!(**fault, MateFault::Unoriented { kind: k, .. } if k == kind)),
            "{kind:?}: {refused:?}"
        );
    }
    // A flip on a pivot's side is the sense said twice.
    let flipped = fixture::same(b.bolt_rim(0.0), fixture::flip(b.rim()));
    let spin = (Coord::SPIN, Formula::zero(editor_core::Dimension::Angle));
    let refused = written(&doc, b.copy, vec![flipped], vec![spin]);
    assert!(
        matches!(&refused, Err(EditError::MateRefused { fault, .. }) if matches!(**fault, MateFault::Reversed { .. })),
        "{refused:?}"
    );
}

/// **A flag's slide may read a direction that runs along its line, and no
/// other**: along the base's front edge, read off a face, the copy moves
/// by the number that way; square to it, or a little off it, the value
/// refuses where it evaluates.
#[test]
fn a_flags_slide_reads_a_direction_along_its_line() {
    let (doc, base, stood) = stood_base(empty("flag_read_slide"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let mate = fixture::mate(
        flag(body, &bottom, &low),
        fixture::flip(flag(stood, &top, &front)),
    );
    let along = |n: [f64; 3]| {
        let at = [4.0 * n[0].max(0.0), 0.0, 0.0];
        let face = under.face(at, n);
        Coord::SlideAlong(RoleRead::through(plane(stood, &face), PoseRole::Normal))
    };
    for (n, by) in [([1.0, 0.0, 0.0], 0.8), ([-1.0, 0.0, 0.0], 0.8)] {
        let doc = written(&doc, copy, vec![mate.clone()], vec![(along(n), len(by))])
            .expect("the door reads no geometry");
        let (at, to) = (stands(&doc, copy), stands(&doc, stood));
        let ran = to.linear * v(n);
        assert!((at.translation.dot(ran) - by).abs() < 1e-9, "along {n:?}");
    }
    // The base's end's normal, turned a little about its upright edge.
    let end = under.face([4.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let upright = under.edge([4.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let turned = pose(PoseDef::Spin {
        pose: plane(stood, &end).into(),
        about: fixture::axis(cell(stood, &upright)).into(),
        by: ang(0.01),
    });
    let oblique = Coord::SlideAlong(RoleRead::through(turned, PoseRole::Normal));
    for off in [along([0.0, -1.0, 0.0]), oblique] {
        let doc = written(&doc, copy, vec![mate.clone()], vec![(off, len(0.8))])
            .expect("the door reads no geometry");
        let refused = refused(&doc, copy);
        assert!(
            matches!(
                refused,
                MateFault::NoChart {
                    why: NoChartWhy::ReadSlidesDoNotSpan,
                    ..
                }
            ),
            "{refused:?}"
        );
    }
}

/// **A gesture that mates a standing copy moves it the least way**: a flag
/// turns it and carries it onto the line where it stands along it, and a
/// pivot carries centre to centre; each writes the number that places the
/// copy there.
#[test]
fn a_gesture_keeps_the_freedom_a_flag_or_a_pivot_leaves() {
    let (doc, base, stood) = stood_base(empty("flag_gesture"));
    let (doc, body, copy) = block(doc);
    let moved = editor_core::Placed::of(
        &doc,
        Vec::new(),
        vec![
            (Coord::slide(TargetAxis::X), len(1.3)),
            (Coord::slide(TargetAxis::Y), len(0.4)),
            (Coord::slide(TargetAxis::Z), len(2.7)),
            (Coord::spin(TargetAxis::Z), ang(0.2)),
        ],
    );
    let (doc, _) = fixture::write_bundle(doc, copy, moved.bundle());
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let constrained = |doc: &ProfileDoc, mate: Mating| {
        let mut run = Recording::start(doc, Tol::witness());
        run.constrain(
            copy,
            mate,
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
        )
        .expect("the gesture writes the mate");
        run.doc().clone()
    };
    let before = stands(&doc, copy);

    let flush = Mating {
        on: flag(body, &bottom, &low).into(),
        to: fixture::flip(flag(stood, &top, &front)).into(),
        sensed: None,
    };
    let doc_flag = constrained(&doc, flush);
    let (at, to) = (stands(&doc_flag, copy), stands(&doc_flag, stood));
    let (o, y) = ([0.0; 3], [0.0, -1.0, 0.0]);
    assert!(on_plane((&at, o, y), (&to, o, y), false), "flush in front");
    let along = to.linear * v([1.0, 0.0, 0.0]);
    let stood_at = |m: &Affine3<f64>| m.transform_point(p(o));
    assert!(
        (stood_at(&at) - stood_at(&before)).dot(along).abs() < 1e-9,
        "the corner keeps its place along the edge"
    );
    assert!(
        (at.translation.dot(along)).abs() > 0.1,
        "premise: the number written is not zero"
    );

    // A corner on a corner, the two faces laid level.
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let lid = over.face([0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let tip = over.vertex([0.0, 0.0, 0.5]);
    let pinned = Mating {
        on: pivot_at(body, &lid, &tip).into(),
        to: pivot_at(stood, &top, &corner).into(),
        sensed: Some(editor_core::mate::SenseWritten {
            sense: MateSense::Same,
            orient: None,
        }),
    };
    let doc_pivot = constrained(&doc, pinned);
    let (at, to) = (stands(&doc_pivot, copy), stands(&doc_pivot, stood));
    let (a, b) = (p([0.0, 0.0, 0.5]), p([4.0, 0.0, 1.0]));
    assert!(close(
        at.transform_point(a) - to.transform_point(b),
        Vec3::zero()
    ));
    assert!(close(at.linear.c2, to.linear.c2), "level");
    let turned = at.linear.c0.dot(before.linear.c0);
    assert!(turned > 0.97, "the least turn: {turned}");
}

/// **Each lane places a flag's slide as the value lane does**: a dual run
/// moves the copy one for one along the edge, and a box encloses it.
#[test]
fn a_flags_slide_keeps_its_tangent_and_its_enclosure() {
    let (doc, base, stood) = stood_base(empty("flag_lanes"));
    let (doc, body, copy) = block(doc);
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: editor_core::VarName::new("s").expect("a name"),
            def: editor_core::VarDecl::Free(editor_core::FreeVar::continuous(
                editor_core::Dimension::Length,
                0.6,
            )),
        },
    );
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let mate = fixture::mate(
        flag(body, &bottom, &low),
        fixture::flip(flag(stood, &top, &front)),
    );
    let s = Formula::named(
        editor_core::VarName::new("s").expect("a name"),
        editor_core::Dimension::Length,
    );
    let (doc, _) = fixture::mated(doc, copy, mate, &[(Coord::Slide(None), s)]);
    let along = stands(&doc, stood).linear.c0;
    let at = stands(&doc, copy).translation;
    let seeded = EvalOptions {
        seeding: doc
            .var_named("s")
            .map_or_else(editor_core::Seeding::default, editor_core::Seeding::one),
        ..EvalOptions::default()
    };
    let dual = lane::<geom_core::Dual64>(&doc, copy, &seeded);
    let boxed = lane::<geom_core::Interval>(&doc, copy, &EvalOptions::default());
    for ((d, b), (value, want)) in
        dual.into_iter()
            .zip(boxed)
            .zip([(at.x, along.x), (at.y, along.y), (at.z, along.z)])
    {
        assert!((d.value - value).abs() < 1e-12, "{d:?} beside {value}");
        assert!((d.deriv - want).abs() < 1e-12, "{d:?} moves by {want}");
        assert!(
            b.lo() <= value && value <= b.hi() && b.hi() - b.lo() < 1e-9,
            "{b:?} holds {value}"
        );
    }
}

/// `placement`'s translation at scalar `T`.
fn lane<T: editor_core::test_support::AnyEvaluate>(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    o: &EvalOptions,
) -> [T; 3] {
    let ev = editor_core::test_support::evaluate_any::<T>(
        doc,
        None,
        &editor_core::CancelToken::new(),
        o,
        Tol::witness(),
    );
    let t = ev
        .usable(placement)
        .expect("the placement evaluates")
        .motion
        .expect("a mated copy has a motion")
        .to_affine()
        .translation;
    [t.x, t.y, t.z]
}

/// **A document holding each definition saves and loads as itself.**
#[test]
fn each_definition_is_saved_and_loaded() {
    let (doc, base, stood) = stood_base(empty("flag_saved"));
    let (doc, body, copy) = block(doc);
    let (doc, rod) = rod(doc, 0.5, 2.0);
    let (doc, pin) = copy_of(doc, rod);
    let (under, over, round) = (
        Cells::of(&doc, base),
        Cells::of(&doc, body),
        Cells::of(&doc, rod),
    );
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let side = over.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let rim = round.edge([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let flush = fixture::mate(
        cut(plane(body, &bottom), plane(body, &side)),
        fixture::flip(flag(stood, &top, &front)),
    );
    let (doc, _) = fixture::mated(doc, copy, flush, &[]);
    let pinned = fixture::same(pivot(rod, &rim), pivot_at(stood, &top, &corner));
    let (doc, _) = fixture::mated(doc, pin, pinned, &[]);
    let text = editor_core::persist::save(&doc, Tol::witness()).expect("saves");
    let loaded = editor_core::persist::load(&text, Tol::witness()).expect("loads");
    assert_eq!(
        editor_core::persist::save(&loaded, Tol::witness()).expect("saves"),
        text
    );
    let solved = |doc: &ProfileDoc| {
        let poses = fixture::solve(doc, &EvalOptions::default(), Tol::witness());
        [copy, pin].map(|placed| {
            let map = poses.relative_map(placed);
            format!("{:?}", map.expect("the copy stands"))
        })
    };
    assert_eq!(solved(&doc), solved(&loaded));
}

#[path = "review_10782_r1.rs"]
mod review_10782_r1;
