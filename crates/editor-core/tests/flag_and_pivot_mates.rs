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
use editor_core::pose::{
    CutOf, PoseConstruction, PoseDef, PoseRead, PoseReadFault, PoseRole, RoleRead,
};
use editor_core::{
    BodyRead, Coord, DocEdit, EditError, EvalOptions, Formula, LoopProgram, Mate, MateFault,
    MateSense, Mating, NoChartWhy, Node, NodeErrorKind, Operand, OperandSlot, Orientation,
    PoseValue, ProfileDoc, ProfileProgram, RecipeNodeId, Recording, Sensed, StableName, TargetAxis,
    VarId, VarKind,
};
use geom_core::Tol;
use geom_core::linalg::{Affine3, Point3, Vec3};
use geom_core::test_support::RawEnds as _;

pub(crate) type Slide = (Coord<Operand>, Formula);

pub(crate) fn v(at: [f64; 3]) -> Vec3<f64> {
    Vec3::new(at[0], at[1], at[2])
}

pub(crate) fn p(at: [f64; 3]) -> Point3<f64> {
    Point3::origin() + v(at)
}

pub(crate) fn close(a: Vec3<f64>, b: Vec3<f64>) -> bool {
    (a - b).norm() < 1e-9
}

/// The prism of height `height` over `outline`, on its own `xy`.
pub(crate) fn prism(
    doc: ProfileDoc,
    outline: &[(f64, f64)],
    height: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline.to_vec()])));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

/// A cylinder of radius `r` and height `height` about its own `z`.
pub(crate) fn rod(doc: ProfileDoc, r: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [len(0.0), len(0.0)],
                    radius: len(r),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

/// An empty document.
pub(crate) fn empty(name: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(name, Tol::witness())
}

/// The names of a body's cells, by where they lie in its own
/// coordinates.
pub(crate) struct Cells {
    body: RecipeNodeId,
    pub(crate) ev: editor_core::Evaluation<f64>,
}

impl Cells {
    pub(crate) fn of(doc: &ProfileDoc, body: RecipeNodeId) -> Self {
        Self {
            body,
            ev: fixture::run(doc, &EvalOptions::default()),
        }
    }

    /// The flat face through `at` whose outward normal is `n`.
    pub(crate) fn face(&self, at: [f64; 3], n: [f64; 3]) -> StableName {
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
    pub(crate) fn edge(&self, at: [f64; 3], dir: [f64; 3]) -> StableName {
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
    pub(crate) fn vertex(&self, at: [f64; 3]) -> StableName {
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
pub(crate) fn cell(body: RecipeNodeId, name: &StableName) -> Operand {
    Operand::select(Operand::output(body, 0), vec![name.clone()])
}

pub(crate) fn pose(def: PoseDef<Operand, Formula>) -> Operand {
    Operand::Pose(Box::new(def))
}

pub(crate) fn plane(body: RecipeNodeId, face: &StableName) -> Operand {
    fixture::plane(cell(body, face))
}

pub(crate) fn flag(body: RecipeNodeId, face: &StableName, edge: &StableName) -> Operand {
    pose(PoseDef::Flag {
        face: cell(body, face),
        edge: cell(body, edge),
    })
}

pub(crate) fn cut(plane: Operand, by: Operand) -> Operand {
    pose(PoseDef::Cut {
        pose: plane.into(),
        by: by.into(),
    })
}

pub(crate) fn pivot(body: RecipeNodeId, of: &StableName) -> Operand {
    pose(PoseDef::Pivot { of: cell(body, of) })
}

pub(crate) fn pivot_at(body: RecipeNodeId, face: &StableName, vertex: &StableName) -> Operand {
    pose(PoseDef::PivotAt {
        face: cell(body, face),
        vertex: cell(body, vertex),
    })
}

/// Each of `defs` evaluated, where a split of `body` reads it: a slide
/// of the body's own `xy` runs along what its role gives.
pub(crate) fn values(
    doc: &ProfileDoc,
    body: RecipeNodeId,
    defs: &[(Operand, PoseRole)],
) -> Vec<Result<PoseValue<f64>, NodeErrorKind>> {
    let target = Operand::output(body, 0);
    let own = editor_core::test_support::frame_on(
        doc,
        &target,
        &geom_core::RigidMotion::identity(),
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
pub(crate) fn value(
    doc: &ProfileDoc,
    body: RecipeNodeId,
    def: &Operand,
    role: PoseRole,
) -> Result<PoseValue<f64>, NodeErrorKind> {
    values(doc, body, &[(def.clone(), role)]).remove(0)
}

/// A flag's line, side and normal, and a point of the line.
pub(crate) fn flag_parts(value: Result<PoseValue<f64>, NodeErrorKind>) -> [Vec3<f64>; 4] {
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
pub(crate) fn copy_of(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let read = BodyRead::plain(Operand::output(body, 0));
    fixture::insert(doc, fixture::stood(read))
}

/// Where `placement`'s copy stands.
pub(crate) fn stands(doc: &ProfileDoc, placement: RecipeNodeId) -> Affine3<f64> {
    let poses = fixture::solve(doc, &EvalOptions::default(), Tol::witness());
    if let Some(fault) = poses.fault(placement) {
        panic!("the placement refused: {fault}");
    }
    poses
        .relative(placement)
        .expect("the copy stands")
        .to_affine()
}

/// Why `placement` refused.
pub(crate) fn refused(doc: &ProfileDoc, placement: RecipeNodeId) -> MateFault {
    let poses = fixture::solve(doc, &EvalOptions::default(), Tol::witness());
    poses
        .fault(placement)
        .cloned()
        .expect("the placement refuses")
}

/// `mates` and `values` written whole onto `placement`: what the door
/// answers.
pub(crate) fn written(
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
pub(crate) const BASE: [(f64, f64); 6] = [
    (0.0, 0.0),
    (4.0, 0.0),
    (4.0, 1.0),
    (1.0, 1.0),
    (1.0, 3.0),
    (0.0, 3.0),
];

pub(crate) fn stood_base(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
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
pub(crate) fn block(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, body) = prism(doc, &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)], 0.5);
    let (doc, copy) = copy_of(doc, body);
    (doc, body, copy)
}

/// Whether the plane `(a, n)` of a copy at `at` lies on the plane `(b,
/// m)` of one at `to`, the two normals the same way or `opposed`.
pub(crate) fn on_plane(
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
pub(crate) fn turned(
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
/// centre**, each on the axis the body turns about. A cone's runs from the
/// apex into the wall: down from a tip that points up, and up from one that
/// points down. A torus's runs the way the profile was turned about.
#[test]
fn a_cone_and_a_torus_each_give_a_pivot() {
    let tube = ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [len(2.25), len(0.7)],
                radius: len(0.5),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    };
    let cone = geom::SurfaceKind::Cone;
    for (name, profile, kind, at, runs) in [
        ("pivot_narrowing", tipped_up(), cone, 2.0, -1.0),
        ("pivot_widening", tipped_down(), cone, 0.0, 1.0),
        ("pivot_torus", tube, geom::SurfaceKind::Torus, 0.7, 1.0),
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
        assert!(close(dir.get(), v([0.0, runs, 0.0])), "{name}: {dir:?}");
        let axis = pose(PoseDef::Axis {
            of: cell(body, &face),
        });
        let read = value(&doc, body, &axis, PoseRole::Direction);
        let Ok(PoseValue::Axis(line)) = read else {
            panic!("an axis, not {read:?}")
        };
        let dir = line.dir().get();
        assert!(close(dir, v([0.0, runs, 0.0])), "{name}: {dir:?}");
    }
}

/// The profile of a cone whose tip points up, at `(0.25, 2)`, the base at
/// `y = 0`, for [`turned`].
fn tipped_up() -> ProfileProgram<Formula> {
    fixture::desc(vec![vec![(0.25, 0.0), (1.25, 0.0), (0.25, 2.0)]])
}

/// The profile of a cone whose tip points down, at `(0.25, 0)`, the base at
/// `y = 2`, for [`turned`].
fn tipped_down() -> ProfileProgram<Formula> {
    fixture::desc(vec![vec![(0.25, 0.0), (1.25, 2.0), (0.25, 2.0)]])
}

/// **A block seated on a cone's tip stands clear of the cone, whichever way
/// the tip points.** The block's corner is mated to the apex, the outward
/// normal of its bottom the same way as the cone's axis. That axis runs from
/// the apex into the cone, so the bottom looks into the cone and the block
/// rises off the tip the other way: over the tip that points up, from
/// `y = 2` to `2.5`, and under the one that points down, from `y = 0` to
/// `−0.5`. On an axis that took the heading of the revolve, the block on the
/// first would stand inside the cone.
#[test]
fn a_block_on_a_cones_tip_stands_clear_of_the_cone() {
    for (name, profile, apex, off) in [
        ("tip_up", tipped_up(), 2.0, 1.0),
        ("tip_down", tipped_down(), 0.0, -1.0),
    ] {
        let (doc, cone, wall) = turned(name, profile, geom::SurfaceKind::Cone);
        let (doc, stood) = copy_of(doc, cone);
        let (doc, body, copy) = block(doc);
        let cells = Cells::of(&doc, body);
        let (corner, bottom) = ([0.0; 3], [0.0, 0.0, -1.0]);
        // The turn about `x` that takes the block's `z` to `off·y`.
        let orient = Orientation::nearest(&geom_core::linalg::Mat3::rotation_about(
            v([1.0, 0.0, 0.0]),
            -off * std::f64::consts::FRAC_PI_2,
        ));
        let mate = Mate {
            on: pivot_at(body, &cells.face(corner, bottom), &cells.vertex(corner)).into(),
            to: pivot(stood, &wall).into(),
            sensed: Some(Sensed {
                sense: MateSense::Same,
                orient,
            }),
        };
        let (doc, _) = fixture::mated(doc, copy, mate, &[]);
        let at = stands(&doc, copy);
        for (corner, y) in [([0.0; 3], apex), ([0.0, 0.0, 0.5], apex + 0.5 * off)] {
            let stood = at.transform_point(p(corner)) - Point3::origin();
            assert!(close(stood, v([0.25, y, 0.0])), "{name}: {stood:?}");
        }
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

/// **A flag lies in its face's plane, whatever its edge does**: two
/// blocks side by side whose tops differ by less than the band, joined.
/// The one top face has edges of both blocks, one of them off its plane,
/// and a flag of each is in the plane that a plane pose of the face
/// reads.
#[test]
fn a_flag_of_an_edge_off_its_faces_plane_lies_in_the_plane() {
    let eps = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let (doc, low) = prism(
        empty("flag_glued"),
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        1.0,
    );
    let (doc, high) = prism(
        doc,
        &[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)],
        1.0 + 0.9 * eps,
    );
    let (doc, low) = copy_of(doc, low);
    let (doc, high) = copy_of(doc, high);
    let members = [low, high].map(|x| BodyRead::plain(Operand::output(x, 0)));
    let members = editor_core::Bodies::spelled(members.to_vec());
    let (doc, body) = fixture::insert(doc, Node::Union { members });
    let cells = Cells::of(&doc, body);
    let top = cells.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let edges = [0.0, 2.0].map(|x| {
        let near = |e: &Point3<f64>| (e.x - x).abs() < 1e-9 && e.z > 0.5;
        editor_core::all_edges(&cells.ev, body)
            .into_iter()
            .find(|name| {
                let e = editor_core::edge_frame(&cells.ev, body, name).expect("a frame");
                near(&e.origin) && e.axis.y.abs() > 0.5
            })
            .expect("the top's edge at either end")
    });
    let mut defs = vec![(plane(body, &top), PoseRole::Normal)];
    defs.extend(edges.iter().map(|e| (flag(body, &top, e), PoseRole::Line)));
    let mut read = values(&doc, body, &defs).into_iter();
    let Some(Ok(PoseValue::Plane { normal, offset })) = read.next() else {
        panic!("the top's plane")
    };
    let off = |at: Vec3<f64>| (at.dot(normal.get()) - offset) / eps;
    let stands = edges.map(|e| {
        let e = editor_core::edge_frame(&cells.ev, body, &e).expect("a frame");
        off(e.origin - Point3::origin()).abs()
    });
    assert!(
        stands.iter().any(|by| *by > 0.8),
        "an edge stands off the plane: {stands:?} of the tolerance"
    );
    for flag in read {
        let [.., foot] = flag_parts(flag);
        assert!(
            off(foot).abs() < 1e-2,
            "a flag {} of the tolerance off",
            off(foot)
        );
    }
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
                    construction: PoseConstruction::Cut {
                        cut: CutOf::PlaneByPlane,
                    }
                },
            ]
        ),
        "{faults:?}"
    );
    let recourse = |fault: &NodeErrorKind| match fault {
        Refused { fault, .. } => fault.recourse(),
        other => panic!("{other:?}"),
    };
    assert!(recourse(&faults[3]).contains("an edge of that face"));
    assert!(recourse(&faults[4]).contains("a vertex of that face"));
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
pub(crate) struct Bolted {
    pub(crate) doc: ProfileDoc,
    pub(crate) plate: RecipeNodeId,
    pub(crate) stood: RecipeNodeId,
    pub(crate) bolt: RecipeNodeId,
    pub(crate) copy: RecipeNodeId,
}

pub(crate) const HOLE: [f64; 3] = [2.0, 1.5, 1.0];

pub(crate) fn bolted(name: &str) -> Bolted {
    let mut program = fixture::desc(vec![vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)]]);
    program.loops.push(
        LoopProgram::Circle {
            centre: [len(HOLE[0]), len(HOLE[1])],
            radius: len(0.5),
        }
        .into(),
    );
    let (doc, profile) = fixture::insert(empty(name), Node::Profile(program));
    let (doc, plate) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(HOLE[2]),
            slide: editor_core::straight(),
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
    pub(crate) fn rim(&self) -> Operand {
        let rim = Cells::of(&self.doc, self.plate).edge(HOLE, [0.0, 0.0, 1.0]);
        pivot(self.stood, &rim)
    }

    /// The bolt's rim at height `z`.
    pub(crate) fn bolt_rim(&self, z: f64) -> Operand {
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
    // A target axis, which no least turn carries beside a flag, is
    // answered by the slide the mate leaves.
    let across = slide(Coord::slide(TargetAxis::X));
    for values in [vec![up.clone()], vec![across, up], vec![]] {
        let axes = values.len();
        let refused = written(&doc, copy, vec![flush()], values).expect_err("a refused bundle");
        let EditError::MateRefused { fault, .. } = &refused else {
            panic!("{refused:?}")
        };
        assert!(
            match **fault {
                MateFault::NoChart {
                    why: NoChartWhy::NoCarriedAxis,
                    ..
                } => axes > 0,
                MateFault::Unpinned { .. } => axes == 0,
                _ => false,
            },
            "{refused:?}"
        );
        assert!(fault.to_string().contains("with no axis"), "{fault}");
    }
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

/// A length or an angle of the document's own.
pub(crate) fn named(
    doc: ProfileDoc,
    name: &str,
    dimension: editor_core::Dimension,
    at: f64,
) -> (ProfileDoc, Formula) {
    let name = editor_core::VarName::new(name).expect("a name");
    let def = editor_core::VarDecl::Free(editor_core::FreeVar::continuous(dimension, at));
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def,
        },
    );
    (doc, Formula::named(name, dimension))
}

/// **Four copies of a block, each mated to one base**: by a flag sliding
/// along its line, by a flag sliding along a read direction, by a flag cut
/// from two faces, and by a pivot. The base is stood by `stand` of the
/// variable `q`, the slides are the variable `s` and the spin is `t`.
pub(crate) struct Driven<const N: usize> {
    pub(crate) doc: ProfileDoc,
    pub(crate) copies: [RecipeNodeId; N],
}

impl Driven<4> {
    fn new(dimension: editor_core::Dimension, stand: impl Fn(Formula) -> Vec<Slide>) -> Self {
        use editor_core::Dimension::{Angle, Length};
        let (doc, q) = named(empty("flag_lanes"), "q", dimension, 0.0);
        let (doc, s) = named(doc, "s", Length, 0.8);
        let (doc, t) = named(doc, "t", Angle, 0.4);
        let (doc, base) = prism(doc, &BASE, 1.0);
        let (doc, stood) = copy_of(doc, base);
        let (doc, _) =
            fixture::write_bundle(doc, stood, editor_core::Placed::unmated(stand(q)).bundle());
        let (doc, body, flush) = block(doc);
        let (doc, read) = copy_of(doc, body);
        let (doc, made) = copy_of(doc, body);
        let (doc, pinned) = copy_of(doc, body);
        let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
        let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let wall = under.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
        let end = under.face([4.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
        let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let onto = |to| fixture::mate(flag(body, &bottom, &low), fixture::flip(to));
        let along = RoleRead::through(plane(stood, &end), PoseRole::Normal);
        let seated = fixture::opposed(
            pivot_at(body, &bottom, &over.vertex([2.0, 0.0, 0.0])),
            pivot_at(stood, &top, &under.vertex([4.0, 0.0, 1.0])),
        );
        let copies = [flush, read, made, pinned];
        let doc = [
            (onto(flag(stood, &top, &front)), Coord::SLIDE, s.clone()),
            (
                onto(flag(stood, &top, &front)),
                Coord::SlideAlong(along),
                s.clone(),
            ),
            (
                onto(cut(plane(stood, &top), plane(stood, &wall))),
                Coord::SLIDE,
                s,
            ),
            (seated, Coord::SPIN, t),
        ]
        .into_iter()
        .zip(copies)
        .fold(doc, |doc, ((mate, coord, by), copy)| {
            written(&doc, copy, vec![mate], vec![(coord, by)]).expect("the door admits it")
        });
        Self { doc, copies }
    }
}

impl<const N: usize> Driven<N> {
    pub(crate) fn var(&self, name: &str) -> VarId {
        self.doc.var_named(name).expect("declared")
    }

    /// The placements over a box, at the symbolic lane.
    pub(crate) fn held(&self, over: &EvalOptions) -> [[geom_core::Interval; 12]; N] {
        let dials = editor_core::drive::SymbolicDials::default();
        let run = || {
            lane::<N, geom_core::Sym<geom_core::Interval>>(&self.doc, self.copies, over)
                .map(|at| at.map(|c| c.value()))
        };
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, run).0
    }

    /// Each copy's motion carries the tangent of `q`, `s` and `t`: a dual
    /// run beside the difference of two values, at two values of `q`.
    pub(crate) fn carries_its_tangents(&self) {
        for (q, moved) in [(0.0, ["q", "s"]), (0.37, ["q", "t"])] {
            let nominal = [q, 0.8, 0.4];
            let doc = self.at(nominal);
            for name in moved {
                let i = ["q", "s", "t"]
                    .iter()
                    .position(|n| *n == name)
                    .expect("a name");
                let [lo, hi] = [-1e-6, 1e-6].map(|by| {
                    let mut at = nominal;
                    at[i] += by;
                    lane::<N, f64>(&self.at(at), self.copies, &EvalOptions::default())
                });
                let seeded = EvalOptions {
                    seeding: editor_core::Seeding::one(self.var(name)),
                    ..EvalOptions::default()
                };
                let dual = lane::<N, geom_core::Dual64>(&doc, self.copies, &seeded);
                for (kind, ((lo, hi), dual)) in lo.iter().zip(&hi).zip(&dual).enumerate() {
                    for (k, d) in dual.iter().enumerate() {
                        let want = (hi[k] - lo[k]) / 2e-6;
                        assert!(
                            (d.deriv - want).abs() < 1e-6,
                            "copy {kind} at {q}, entry {k} by {name}: {d:?} beside {want}"
                        );
                    }
                }
            }
        }
    }

    /// Each copy's motion over a box of `q`, `s` and `t` encloses that of
    /// each of four members, and is no wider than a few times the box.
    pub(crate) fn encloses_its_members(&self) {
        let half = 0.01;
        let nominal = [0.0, 0.8, 0.4];
        let axes = ["q", "s", "t"].map(|name| {
            let varying = editor_core::BoxAxis::Varying {
                lo: -half,
                hi: half,
            };
            (self.var(name), varying)
        });
        let boxed = EvalOptions {
            param_box: Some(std::sync::Arc::new(editor_core::ParamBox::from_axes(
                std::collections::BTreeMap::from(axes),
            ))),
            ..EvalOptions::default()
        };
        let held = self.held(&boxed);
        for by in [
            [-1.0, -1.0, 1.0],
            [-1.0, 1.0, -1.0],
            [0.3, 0.7, 0.2],
            [1.0, 1.0, 1.0],
        ] {
            let at = [0, 1, 2].map(|k| nominal[k] + half * by[k]);
            let members = lane::<N, f64>(&self.at(at), self.copies, &EvalOptions::default());
            for (kind, (held, member)) in held.iter().zip(members).enumerate() {
                for (k, (b, m)) in held.iter().zip(member).enumerate() {
                    assert!(
                        b.lo() - 1e-13 <= m && m <= b.hi() + 1e-13 && b.hi() - b.lo() < 0.1,
                        "copy {kind}, entry {k} at {by:?}: {m} in {b:?}"
                    );
                }
            }
        }
    }

    /// The width of the first copy's placement over a box of `q`, beside
    /// what its two ends reach: the greatest ratio of an entry that moves.
    pub(crate) fn boxed_over_members(&self) -> f64 {
        let half = 0.01;
        let varying = editor_core::BoxAxis::Varying {
            lo: -half,
            hi: half,
        };
        let boxed = EvalOptions {
            param_box: Some(std::sync::Arc::new(editor_core::ParamBox::from_axes(
                std::collections::BTreeMap::from([(self.var("q"), varying)]),
            ))),
            ..EvalOptions::default()
        };
        let held = self.held(&boxed);
        let [lo, hi] = [-half, half].map(|q| {
            let doc = self.at([q, 0.8, 0.4]);
            lane::<N, f64>(&doc, self.copies, &EvalOptions::default())
        });
        let over = held[0].iter().zip(lo[0].iter().zip(&hi[0]));
        let ratios = over.filter_map(|(held, (lo, hi))| {
            let reach = (hi - lo).abs();
            (reach > 1e-6).then(|| (held.hi() - held.lo()) / reach)
        });
        ratios.reduce(f64::max).expect("an entry that moves")
    }

    /// The document with each variable set.
    fn at(&self, values: [f64; 3]) -> ProfileDoc {
        ["q", "s", "t"]
            .into_iter()
            .zip(values)
            .fold(self.doc.clone(), |doc, (name, value)| {
                let var = editor_core::VarRef::Id(self.var(name));
                let value = editor_core::FreeValue::Continuous(value);
                fixture::step(doc, DocEdit::SetVarValue { var, value }).0
            })
    }
}

/// **Each kind's mate carries the tangent of a turning target and of its
/// own value**, where the target's line lies along an axis of the space
/// and where it does not: a dual run beside the difference of two values.
#[test]
fn a_flag_and_a_pivot_mate_carry_a_turning_targets_tangent() {
    let driven = Driven::new(editor_core::Dimension::Angle, |q| {
        vec![
            (Coord::slide(TargetAxis::X), len(0.3)),
            (Coord::slide(TargetAxis::Y), len(-0.7)),
            (Coord::slide(TargetAxis::Z), len(1.1)),
            (Coord::spin(TargetAxis::Z), q.clone()),
            (Coord::spin(TargetAxis::Y), q),
        ]
    });
    driven.carries_its_tangents();
}

/// **Each kind's mate encloses its members over a box** in which the
/// target moves and the value varies.
#[test]
fn a_flag_and_a_pivot_mate_enclose_each_member_of_a_box() {
    let driven = Driven::new(editor_core::Dimension::Length, |q| {
        vec![
            (Coord::slide(TargetAxis::X), q.clone()),
            (Coord::slide(TargetAxis::Y), q),
            (Coord::slide(TargetAxis::Z), len(1.1)),
            (Coord::spin(TargetAxis::Z), ang(0.37)),
            (Coord::spin(TargetAxis::Y), ang(-0.8)),
        ]
    });
    driven.encloses_its_members();
}

/// **A copy slid along an axis of the space stands there at its slide
/// alone**, with none of what a box of the target adds.
#[test]
fn a_flags_slide_along_an_axis_reads_no_box_of_its_target() {
    let driven = Driven::new(editor_core::Dimension::Length, |q| {
        vec![(Coord::slide(TargetAxis::X), q)]
    });
    let varying = editor_core::BoxAxis::Varying { lo: -0.1, hi: 0.1 };
    let boxed = EvalOptions {
        param_box: Some(std::sync::Arc::new(editor_core::ParamBox::from_axes(
            std::collections::BTreeMap::from([(driven.var("q"), varying)]),
        ))),
        ..EvalOptions::default()
    };
    let held = driven.held(&boxed);
    for (kind, at) in held.iter().enumerate().take(3) {
        assert_eq!(
            (at[9].lo(), at[9].hi()),
            (0.8, 0.8),
            "copy {kind}: {:?}",
            &at[9..]
        );
    }
}

/// Each placement's motion at scalar `T`: its three axes and its
/// translation.
fn lane<const N: usize, T: editor_core::test_support::AnyEvaluate>(
    doc: &ProfileDoc,
    placements: [RecipeNodeId; N],
    o: &EvalOptions,
) -> [[T; 12]; N] {
    let ev = editor_core::test_support::evaluate_any::<T>(
        doc,
        None,
        &editor_core::CancelToken::new(),
        o,
        Tol::witness(),
    );
    placements.map(|placement| {
        let at = ev
            .usable(placement)
            .expect("the placement evaluates")
            .motion
            .expect("a mated copy has a motion")
            .to_affine();
        let (a, b, c, t) = (at.linear.c0, at.linear.c1, at.linear.c2, at.translation);
        [a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z, t.x, t.y, t.z]
    })
}

/// **A plane turned over in a cut turns the flag over** (D10
/// `[placement.mates]`): `cut(flip(top), front)` and `flip(cut(top,
/// front))` are one flag, and a slide of each runs one way. A mate that
/// holds a sense refuses to read the plane of either, and the cutting
/// plane turned over is no flip of the flag.
#[test]
fn a_plane_turned_over_in_a_cut_turns_the_flag_over() {
    let (doc, base, stood) = stood_base(empty("cut_flips"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let near = over.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let (top, front) = (|| plane(stood, &top), || plane(stood, &front));
    let outside = fixture::flip(cut(top(), front()));
    let within = cut(fixture::flip(top()), front());
    for by in [0.0, 0.5] {
        let [a, b] = [&outside, &within].map(|to| {
            let mate = fixture::mate(cut(plane(body, &bottom), plane(body, &near)), to.clone());
            let (doc, _) = fixture::mated(doc.clone(), copy, mate, &[(Coord::SLIDE, len(by))]);
            stands(&doc, copy)
        });
        assert!(
            close(a.translation, b.translation)
                && close(a.linear.c0, b.linear.c0)
                && close(a.linear.c2, b.linear.c2),
            "slid by {by}: {a:?} beside {b:?}"
        );
    }
    let rests = |to: Operand| {
        let mate = Mate {
            on: plane(body, &bottom).into(),
            to: RoleRead::through(to, PoseRole::Plane),
            sensed: Some(Sensed {
                sense: MateSense::Same,
                orient: Orientation::IDENTITY,
            }),
        };
        let values = vec![
            (Coord::slide(TargetAxis::X), len(0.0)),
            (Coord::slide(TargetAxis::Y), len(0.0)),
            (Coord::SPIN, ang(0.0)),
        ];
        written(&doc, copy, vec![mate], values)
    };
    for to in [outside, within] {
        let refused = rests(to);
        assert!(
            matches!(&refused, Err(EditError::MateRefused { fault, .. })
                if matches!(**fault, MateFault::Reversed { .. })),
            "{refused:?}"
        );
    }
    assert!(rests(cut(top(), fixture::flip(front()))).is_ok());
}

/// **A role of a flag or a pivot is turned over with it**: a sensed mate
/// refuses a pivot's axis, and a flag's plane and line, read through a
/// flip, and admits a pivot's point, which has no sense.
#[test]
fn a_sensed_mate_refuses_a_role_of_a_flag_or_a_pivot_turned_over() {
    let (doc, base, stood) = stood_base(empty("role_flips"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let tip = over.vertex([2.0, 0.0, 0.0]);
    let on_flag = || flag(body, &bottom, &low);
    let on_pivot = || pivot_at(body, &bottom, &tip);
    let to_flag = || fixture::flip(flag(stood, &top, &front));
    let to_pivot = || fixture::flip(pivot_at(stood, &top, &corner));
    for (role, on, to) in [
        (PoseRole::Plane, on_flag(), to_flag()),
        (PoseRole::Line, on_flag(), to_flag()),
        (PoseRole::Axis, on_pivot(), to_pivot()),
    ] {
        let mate = Mate {
            on: RoleRead::through(on, role),
            to: RoleRead::through(to, role),
            sensed: Some(Sensed {
                sense: MateSense::Same,
                orient: Orientation::IDENTITY,
            }),
        };
        let editor_core::Placed { mates, values } =
            editor_core::Placed::of(&doc, vec![mate], Vec::new());
        let refused = written(&doc, copy, mates, values);
        assert!(
            matches!(&refused, Err(EditError::MateRefused { fault, .. })
                if matches!(**fault, MateFault::Reversed { .. })),
            "{role}: {refused:?}"
        );
    }
    let ball = Mate {
        on: RoleRead::through(on_pivot(), PoseRole::Point),
        to: RoleRead::through(to_pivot(), PoseRole::Point),
        sensed: None,
    };
    let (doc, _) = fixture::mated(doc, copy, ball, &[]);
    let (at, to) = (stands(&doc, copy), stands(&doc, stood));
    let (a, b) = (p([2.0, 0.0, 0.0]), p([4.0, 0.0, 1.0]));
    assert!(
        close(at.transform_point(a) - to.transform_point(b), Vec3::zero()),
        "the point is the vertex, and not the axis's foot"
    );
}

/// **A flag and a pivot are moved whole**: slid along and spun about each
/// of three edges, and carried by a copy, the line, side, normal and point
/// each beside the pose moved here.
#[test]
fn a_flag_and_a_pivot_are_moved_whole() {
    let (doc, base, stood) = stood_base(empty("flag_moves"));
    let under = Cells::of(&doc, base);
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let [upright, tread] = [
        under.edge([4.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        under.edge([4.0, 1.0, 1.0], [1.0, 0.0, 0.0]),
    ];
    let made = || [flag(base, &top, &front), pivot_at(base, &top, &corner)];
    let edges = [&upright, &tread, &front];
    let role = |k: usize| [PoseRole::Line, PoseRole::Axis][k];
    let mut asked: Vec<_> = Vec::new();
    for edge in edges {
        let axis = || fixture::axis(cell(base, edge));
        asked.push((axis(), PoseRole::Direction));
        for (k, pose_) in made().into_iter().enumerate() {
            let slid = PoseDef::Slide {
                pose: pose_.clone().into(),
                along: axis().into(),
                by: len(0.3),
            };
            let spun = PoseDef::Spin {
                pose: pose_.into(),
                about: axis().into(),
                by: ang(0.6),
            };
            asked.extend([(pose(slid), role(k)), (pose(spun), role(k))]);
        }
    }
    let holds = |read: Result<PoseValue<f64>, NodeErrorKind>,
                 turn: geom_core::linalg::Mat3<f64>,
                 moved: &dyn Fn(Point3<f64>) -> Point3<f64>| {
        let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| turn * v(e));
        match read {
            Ok(PoseValue::Pivot { point, dir }) => {
                close(point - moved(p([4.0, 0.0, 1.0])), Vec3::zero()) && close(dir.get(), z)
            }
            read => {
                let [line, side, normal, foot] = flag_parts(read);
                let on = moved(p([0.0, 0.0, 1.0])) - Point3::origin();
                close(line, x)
                    && close(side, y)
                    && close(normal, z)
                    && (on - foot).cross(line).norm() < 1e-9
            }
        }
    };
    let mut read = values(&doc, base, &asked).into_iter();
    for _ in edges {
        let Some(Ok(PoseValue::Axis(line))) = read.next() else {
            panic!("an axis")
        };
        let (foot, d) = (line.foot(), line.dir().get());
        let turn = geom_core::linalg::Mat3::rotation_about(d, 0.6);
        for _ in made() {
            let [slid, spun] = [(); 2].map(|()| read.next().expect("asked"));
            let same = geom_core::linalg::Mat3::identity();
            assert!(holds(slid, same, &|q| q + d * 0.3), "slid along {d:?}");
            assert!(
                holds(spun, turn, &|q| foot + turn * (q - foot)),
                "spun about {d:?}"
            );
        }
    }
    let to = stands(&doc, stood);
    let carried: Vec<_> = made()
        .into_iter()
        .enumerate()
        .map(|(k, made)| {
            let copy = Operand::output(stood, 0);
            let pose_ = made.into();
            (pose(PoseDef::Carried { copy, pose: pose_ }), role(k))
        })
        .collect();
    for read in values(&doc, stood, &carried) {
        assert!(
            holds(read, to.linear, &|q| to.transform_point(q)),
            "carried"
        );
    }
}

/// **A spin beside a pivot mate is told unobservable where the copy is
/// round about the hole's axis**, and not where it is a block.
#[test]
fn a_round_copys_spin_beside_a_pivot_is_unobservable() {
    let b = bolted("pivot_unobserved");
    let seated = fixture::same(b.bolt_rim(0.0), b.rim());
    let (doc, _) = fixture::mated(b.doc.clone(), b.copy, seated, &[]);
    let (doc, body, copy) = block(doc);
    let cells = Cells::of(&doc, body);
    let bottom = cells.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let tip = cells.vertex([2.0, 0.0, 0.0]);
    let (doc, _) = fixture::mated(
        doc,
        copy,
        fixture::opposed(pivot_at(body, &bottom, &tip), b.rim()),
        &[],
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    let told: Vec<_> = editor_core::mate::unobservable(&doc, &ev, Tol::witness())
        .into_iter()
        .map(|found| match found {
            editor_core::Unobservable::Value { value } => value.placement,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(told, [b.copy]);
}

/// **A mate reading each role of a flag and a pivot saves and loads as
/// itself.**
#[test]
fn each_role_is_saved_and_loaded() {
    let (doc, base, stood) = stood_base(empty("roles_saved"));
    let (doc, body, copy) = block(doc);
    let (doc, lid) = copy_of(doc, body);
    let (doc, ball) = copy_of(doc, body);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let upper = over.face([0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let tip = over.vertex([2.0, 0.0, 0.5]);
    let to_flag = |role| RoleRead::through(flag(stood, &top, &front), role);
    let to_pivot = |role| RoleRead::through(pivot_at(stood, &top, &corner), role);
    let on = || pivot_at(body, &upper, &tip);
    let sensed = Some(Sensed {
        sense: MateSense::Same,
        orient: Orientation::IDENTITY,
    });
    let mates = [
        Mate {
            on: RoleRead::through(on(), PoseRole::Axis),
            to: to_pivot(PoseRole::Axis),
            sensed,
        },
        Mate {
            on: plane(body, &upper).into(),
            to: to_flag(PoseRole::Plane),
            sensed,
        },
        Mate {
            on: RoleRead::through(on(), PoseRole::Point),
            to: to_pivot(PoseRole::Point),
            sensed: None,
        },
    ];
    let along_it = (Coord::SLIDE, len(0.2));
    let across = [TargetAxis::X, TargetAxis::Y].map(|a| (Coord::slide(a), len(0.3)));
    let slides = [vec![along_it.clone()], across.to_vec(), Vec::new()];
    let mut doc = doc;
    for ((at, mate), slides) in [copy, lid, ball].into_iter().zip(mates).zip(slides) {
        doc = fixture::mated(doc, at, mate, &slides).0;
    }
    let (next, along) = copy_of(doc, body);
    let edge = over.edge([0.0, 0.0, 0.5], [1.0, 0.0, 0.0]);
    let line = Mate {
        on: RoleRead::through(flag(body, &upper, &edge), PoseRole::Line),
        to: to_flag(PoseRole::Line),
        sensed,
    };
    let (doc, _) = fixture::mated(next, along, line, &[along_it]);
    let text = editor_core::persist::save(&doc, Tol::witness()).expect("saves");
    let loaded = editor_core::persist::load(&text, Tol::witness()).expect("loads");
    assert_eq!(
        editor_core::persist::save(&loaded, Tol::witness()).expect("saves"),
        text
    );
    let solved =
        |doc: &ProfileDoc| [copy, lid, ball, along].map(|at| format!("{:?}", stands(doc, at)));
    assert_eq!(solved(&doc), solved(&loaded));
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
            let map = poses.relative(placed);
            format!("{:?}", map.expect("the copy stands").to_affine())
        })
    };
    assert_eq!(solved(&doc), solved(&loaded));
}
