//! **`GeomPred::FaceLean`** (`docs/SELECT-DESIGN.md` §1, "Which way a
//! face leans"): a face is picked by which way its outward normal leans
//! against a pull direction, over the whole face and nothing past it, and
//! what ε leaves undecided refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, ang, insert, len};
use editor_core::{
    Bodies, BodyRead, BooleanValue, CancelToken, EntityKind, EvalOptions, Evaluation, Formula,
    GeomPred, Lean, LeanUnread, LoopProgram, NamePat, Node, Operand, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, SelectRefusal, SelectionRead,
    Selector, StableName, SurfaceKindSet, ValuePayload, all_edges, all_faces, evaluate,
    face_carrier_kind, face_frame, select_where,
};
use geom::{Surface, SurfaceKind};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};
use topo::query::{FaceLean, face_lean};

const WAYS: [Lean; 4] = [Lean::With, Lean::Against, Lean::Parallel, Lean::Both];

fn eval_boxed(doc: &ProfileDoc) -> Evaluation<Interval> {
    evaluate::<Interval>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

fn doc() -> ProfileDoc {
    ProfileDoc::empty_derived("a-face-leans-against-a-pull", Tol::witness())
}

fn faces() -> Selector {
    Selector::of(NamePat::of_kind(EntityKind::Face))
}

/// `loops` as a profile, extruded `by`.
fn extruded(loops: Vec<LoopProgram<Formula>>, by: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc(),
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(by),
        },
    )
}

fn polygon(points: &[(f64, f64)]) -> LoopProgram<Formula> {
    LoopProgram::polygon(points.iter().copied()).unwrap()
}

/// The outward normal of the planar face `name`.
fn faces_way(ev: &Evaluation<f64>, at: RecipeNodeId, name: &StableName) -> [f64; 3] {
    let pose = face_frame(ev, at, name).unwrap();
    let n = if pose.sense.same_sense() {
        pose.axis
    } else {
        -pose.axis
    };
    [n.x, n.y, n.z]
}

/// The one planar face whose outward normal is within 1e-3 of `dir`.
fn facing(ev: &Evaluation<f64>, at: RecipeNodeId, dir: [f64; 3]) -> StableName {
    let found: Vec<StableName> = all_faces(ev, at)
        .into_iter()
        .filter(|f| face_carrier_kind(ev, at, f) == Ok(SurfaceKind::Plane))
        .filter(|f| {
            let n = faces_way(ev, at, f);
            (0..3).map(|i| (n[i] - dir[i]).powi(2)).sum::<f64>().sqrt() < 1e-3
        })
        .collect();
    assert_eq!(found.len(), 1, "planar faces facing {dir:?}");
    found[0].clone()
}

fn ask<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    at: RecipeNodeId,
    pull: &StableName,
    lean: Lean,
) -> Result<Vec<StableName>, SelectRefusal> {
    select_where(
        ev,
        at,
        &faces(),
        &[GeomPred::FaceLean {
            pull: pull.clone(),
            lean,
        }],
        &doc().var_env::<T>(),
        Tol::witness(),
    )
}

/// The faces leaning each way, in [`WAYS`]' order, which between them are
/// every face once.
fn sorted(ev: &Evaluation<f64>, at: RecipeNodeId, pull: &StableName) -> [Vec<StableName>; 4] {
    let ways = WAYS.map(|lean| ask(ev, at, pull, lean).unwrap());
    let mut every: Vec<StableName> = ways.iter().flatten().cloned().collect();
    every.sort();
    let mut all = all_faces(ev, at);
    all.sort();
    assert_eq!(every, all, "each face leans one of the four ways");
    ways
}

/// How many faces lean each way.
fn counts(ev: &Evaluation<f64>, at: RecipeNodeId, pull: &StableName) -> [usize; 4] {
    sorted(ev, at, pull).map(|way| way.len())
}

/// **A box's undrafted walls are parallel to its pull, and its caps face
/// it or face away.**
#[test]
fn a_boxs_walls_are_parallel_and_its_caps_are_not() {
    let (doc, cube) = extruded(
        vec![polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])],
        1.0,
    );
    let ev = eval(&doc);
    let (top, bottom) = (
        facing(&ev, cube, [0.0, 0.0, 1.0]),
        facing(&ev, cube, [0.0, 0.0, -1.0]),
    );
    let [with, against, parallel, both] = sorted(&ev, cube, &top);
    assert_eq!(with, vec![top.clone()]);
    assert_eq!(against, vec![bottom.clone()]);
    assert_eq!((parallel.len(), both.len()), (4, 0));

    // The opposite pull swaps the two ways.
    let [with, against, ..] = sorted(&ev, cube, &bottom);
    assert_eq!((with, against), (vec![bottom], vec![top.clone()]));

    // Nothing but a face leans.
    for kind in [EntityKind::Edge, EntityKind::Vertex, EntityKind::Body] {
        for lean in WAYS {
            let found = select_where(
                &ev,
                cube,
                &Selector::of(NamePat::of_kind(kind)),
                &[GeomPred::FaceLean {
                    pull: top.clone(),
                    lean,
                }],
                &doc.var_env::<f64>(),
                Tol::witness(),
            );
            assert!(found.unwrap().is_empty(), "{kind:?} {lean:?}");
        }
    }
}

/// A block 1 m high whose right wall runs in by `draft` over that height.
fn drafted(draft: f64) -> (ProfileDoc, RecipeNodeId) {
    extruded(
        vec![polygon(&[
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0 - draft, 1.0),
            (0.0, 1.0),
        ])],
        0.5,
    )
}

/// **A wall leans once it has run ε sideways over its own height**, with
/// the pull where it narrows the block and against it where it widens it;
/// between ε and K·ε the query refuses, naming the wall, and refuses only
/// the questions that the undecided way would answer.
#[test]
fn a_wall_is_decided_by_how_far_it_runs_sideways() {
    let t = Tol::witness().get();
    let lean_of = |draft: f64| {
        let (doc, block) = drafted(draft);
        let ev = eval(&doc);
        let pull = facing(&ev, block, [0.0, 1.0, 0.0]);
        let wall = facing(&ev, block, [1.0, 0.0, 0.0]);
        WAYS.map(|lean| ask(&ev, block, &pull, lean).map(|found| found.contains(&wall)))
    };
    let decided = |draft: f64| lean_of(draft).map(|r| r.unwrap());
    assert_eq!(decided(2.0 * t.k * t.eps), [true, false, false, false]);
    assert_eq!(decided(-2.0 * t.k * t.eps), [false, true, false, false]);
    for draft in [0.0, 0.5 * t.eps, -0.5 * t.eps] {
        assert_eq!(decided(draft), [false, false, true, false], "{draft:e}");
    }

    let sliver = t.eps * (1.0 + t.k) / 2.0;
    let [with, against, parallel, both] = lean_of(sliver);
    for refused in [with, parallel] {
        match refused.expect_err("the wall's lean is in band") {
            SelectRefusal::InBand { read, name, .. } => {
                assert_eq!(read, SelectionRead::FaceLean);
                assert_eq!(name.kind, EntityKind::Face);
            }
            other => panic!("expected InBand, got {other:?}"),
        }
    }
    // It nowhere leans against the pull, whatever it does with it.
    assert!(!against.unwrap());
    assert!(!both.unwrap());
}

/// **A pocket's wall is read by the material's normal, out into the
/// pocket.** One that widens the pocket toward the pull leans with it,
/// one that narrows it is an undercut, and its floor faces the pull; a
/// straight one cut by a boolean, whose faces are its tool's turned over,
/// is parallel.
#[test]
fn a_pockets_walls_lean_by_the_material_normal() {
    let notch = |mouth: f64| {
        let (doc, body) = extruded(
            vec![polygon(&[
                (0.0, 0.0),
                (4.0, 0.0),
                (4.0, 3.0),
                (2.0 + mouth, 3.0),
                (2.5, 1.0),
                (1.5, 1.0),
                (2.0 - mouth, 3.0),
                (0.0, 3.0),
            ])],
            1.0,
        );
        let ev = eval(&doc);
        let bottom = facing(&ev, body, [0.0, -1.0, 0.0]);
        // The pull is up, opposite the bottom: `Against` it is with the
        // pull.
        let [down, up, parallel, both] = counts(&ev, body, &bottom);
        assert_eq!((parallel, both), (4, 0));
        (up, down)
    };
    // Two rims and a floor face up, and the bottom down.
    assert_eq!(notch(1.0), (5, 1), "the mouth is wider");
    assert_eq!(notch(0.25), (3, 3), "the mouth is narrower");

    let doc = doc();
    let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 1.0), 0.5);
    let (doc, tool) = block_on(doc, plate, (1.0, 2.0), (0.25, 0.75), 0.2, 1.0);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(plate)),
            tool: Bodies::spelled(vec![tool.into()]),
        },
    );
    let ev = eval(&doc);
    let bottom = facing(&ev, cut, [0.0, 0.0, -1.0]);
    assert_eq!(
        counts(&ev, cut, &bottom),
        [1, 2, 8, 0],
        "the bottom, the rim and the pocket's floor, and eight walls"
    );
}

/// A flat of half-width `half` closed by an arc of radius 1 over the top
/// of it.
fn keyhole(half: f64, below: f64) -> LoopProgram<Formula> {
    let pt = |x: f64, y: f64| [len(x), len(y)];
    LoopProgram::Chain(vec![
        ProgramStep::At(pt(-half, -below)),
        ProgramStep::LineTo(ProgramTarget::Point(pt(half, -below))),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Start,
        }),
    ])
}

/// **A round wall answers for its whole face and for nothing past it.**
/// Half a cylinder over its flat leans one way, though its surface runs on
/// round the other; one that overhangs its flat leans both ways, and one
/// short of the half leans one way.
#[test]
fn a_round_wall_answers_for_its_face_alone() {
    for (half, below, want) in [
        (1.0, 0.0, [1, 1, 2, 0]),
        (0.75_f64.sqrt(), 0.5, [1, 0, 2, 1]),
        (0.75_f64.sqrt(), -0.5, [1, 1, 2, 0]),
    ] {
        let (doc, rod) = extruded(vec![keyhole(half, below)], 2.0);
        let ev = eval(&doc);
        let flat = facing(&ev, rod, [0.0, -1.0, 0.0]);
        let mut got = counts(&ev, rod, &flat);
        // The arc may be cut into several faces on the one cylinder: what
        // is counted is whether any leans that way.
        let arcs = |lean| {
            ask(&ev, rod, &flat, lean)
                .unwrap()
                .iter()
                .filter(|f| face_carrier_kind(&ev, rod, f) == Ok(SurfaceKind::Cylinder))
                .count()
        };
        for (slot, lean) in got.iter_mut().zip(WAYS) {
            *slot -= arcs(lean).saturating_sub(1);
        }
        assert_eq!(got, want, "below {below}");
    }
}

/// **A face that overruns its silhouette leans the other way only once it
/// has run ε back**, which is of second order in the angle it overruns by:
/// a rim off by less than `√(2ε)` rad on a metre's round is one that
/// stops at it.
#[test]
fn an_overrun_silhouette_is_read_to_second_order() {
    let eps = Tol::witness().get().eps;
    for (overrun, both) in [((0.5 * eps).sqrt(), false), (10.0 * eps.sqrt(), true)] {
        let (doc, rod) = extruded(vec![keyhole(overrun.cos(), overrun.sin())], 2.0);
        let ev = eval(&doc);
        let flat = facing(&ev, rod, [0.0, -1.0, 0.0]);
        let found = ask(&ev, rod, &flat, Lean::Both).unwrap();
        assert_eq!(!found.is_empty(), both, "overrun by {overrun:e}");
    }
}

/// A 1 m cube filleted on the edges `of` keeps, by the two points each
/// runs between.
fn rounded(of: impl Fn([f64; 3], [f64; 3]) -> bool) -> (ProfileDoc, RecipeNodeId) {
    let (doc, cube) = extruded(
        vec![polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])],
        1.0,
    );
    let ev = eval(&doc);
    let table = ev.table_at(cube).unwrap();
    let edges = all_edges(&ev, cube)
        .into_iter()
        .filter(|edge| {
            let Some(editor_core::names::Entry::Unique(found)) = table.lookup(edge) else {
                panic!("a box's edge is one edge");
            };
            let editor_core::names::EntityKey::Edge(key) = found.key else {
                panic!("an edge names an edge");
            };
            let curve = body(&ev, cube).edge(key).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            let [a, b] = [t0, t1].map(|t| curve.carrier().eval(t));
            of([a.x, a.y, a.z], [b.x, b.y, b.z])
        })
        .collect();
    insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::output(cube, 0), edges),
        },
    )
}

/// A turn about no axis of the world's, and a step away.
fn turn() -> editor_core::Frame {
    editor_core::Frame {
        columns: [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]],
        translation: [310.3, -120.7, 77.1],
    }
}

/// **A blend tangent to a wall leans one way**: a roll along a top edge
/// leans with the pull, though its rim on the wall is parallel to it, and
/// a turned copy answers the same.
#[test]
fn a_roll_tangent_to_a_wall_leans_with_its_cap() {
    let (doc, block) = rounded(|a, b| a[1] == 0.0 && b[1] == 0.0 && a[2] == 1.0 && b[2] == 1.0);
    let (doc, copy) = fixture::in_world(doc, block, &turn());
    let ev = eval(&doc);
    let top = facing(&ev, block, [0.0, 0.0, 1.0]);
    let still = sorted(&ev, block, &top);
    assert_eq!(still.each_ref().map(Vec::len), [2, 1, 4, 0]);
    assert_eq!(counts(&ev, copy, &top), [2, 1, 4, 0], "turned");
}

/// **So do the rolls and corners of a cube rounded on every edge**: the
/// top's four rolls and four corners with the pull, the bottom's against
/// it, and the uprights parallel, turned or not and at the interval
/// scalar.
#[test]
fn a_rounded_cubes_blends_lean_with_their_cap() {
    let (doc, die) = rounded(|_, _| true);
    let ev = eval(&doc);
    let top = facing(&ev, die, [0.0, 0.0, 1.0]);
    let still = sorted(&ev, die, &top);
    assert_eq!(still.each_ref().map(Vec::len), [9, 9, 8, 0]);

    let boxed = eval_boxed(&doc);
    for (lean, want) in WAYS.into_iter().zip(&still) {
        assert_eq!(&ask(&boxed, die, &top, lean).unwrap(), want, "{lean:?}");
    }

    let (doc, copy) = fixture::in_world(doc, die, &turn());
    assert_eq!(counts(&eval(&doc), copy, &top), [9, 9, 8, 0]);
}

/// **A face nothing bounds the normal of refuses, naming it**, and a kind
/// asked for ahead of the lean leaves it out.
#[test]
fn a_spline_wall_refuses_by_kind() {
    let square = |doc, s: f64| {
        insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::rectangle(0.0, 0.0, s, s).unwrap()],
                ids: Vec::new(),
                on: None,
            }),
        )
    };
    let (doc, wide) = square(doc(), 1.0);
    let (doc, narrow) = square(doc, 0.5);
    let (doc, loft) = insert(
        doc,
        Node::Loft {
            first: wide.into(),
            then: vec![editor_core::LoftSection {
                id: None,
                profile: narrow.into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(1.0),
                }],
            }],
            v_degree: Formula::count(1),
            first_id: None,
        },
    );
    let ev = eval(&doc);
    let top = facing(&ev, loft, [0.0, 0.0, 1.0]);
    match ask(&ev, loft, &top, Lean::With) {
        Err(SelectRefusal::LeanUnread {
            error: LeanUnread::Kind(SurfaceKind::Nurbs),
            name,
        }) => assert_eq!(name.kind, EntityKind::Face),
        other => panic!("expected LeanUnread, got {other:?}"),
    }
    let planes = select_where(
        &ev,
        loft,
        &faces(),
        &[
            GeomPred::SurfaceKind(SurfaceKindSet::just(SurfaceKind::Plane)),
            GeomPred::FaceLean {
                pull: top.clone(),
                lean: Lean::With,
            },
        ],
        &doc.var_env::<f64>(),
        Tol::witness(),
    );
    assert_eq!(planes.unwrap(), vec![top]);
}

/// The one body `at` holds.
fn body(ev: &Evaluation<f64>, at: RecipeNodeId) -> &topo::Body<f64> {
    match ev.value(at).map(|v| &v.payload) {
        Some(ValuePayload::Body(body)) => body.body(),
        Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => body.body(),
        _ => panic!("{at:?} is not one body: {:?}", ev.stand(at)),
    }
}

/// `angle` as the representative within half a turn of `near`.
fn beside(angle: f64, near: f64) -> f64 {
    let turn = core::f64::consts::TAU;
    angle - turn * ((angle - near) / turn).round()
}

/// The chart point of `x` on a surface of revolution.
fn chart(surface: &Surface<f64>, x: Point3<f64>) -> (f64, f64) {
    let frame = surface.frame().unwrap();
    let (a, u) = (frame.axis(), frame.u_ref());
    let d = x - frame.origin();
    let (h, p, q) = (d.dot(a), d.dot(u), d.dot(a.cross(u)));
    let v = match surface {
        Surface::Cylinder { .. } => h,
        Surface::Cone { half_angle, .. } => h / half_angle.cos(),
        Surface::Sphere { radius, .. } => (h / radius.get()).clamp(-1.0, 1.0).asin(),
        Surface::Torus { ring, .. } => h.atan2(p.hypot(q) - ring.major_radius()),
        _ => panic!("not a surface of revolution"),
    };
    // A cone's `v < 0` nappe is charted from the other side of its axis.
    let round = if matches!(surface, Surface::Cone { .. }) && h < 0.0 {
        (-q).atan2(-p)
    } else {
        q.atan2(p)
    };
    (round, v)
}

/// **The truth, marched**: the farthest `face`, a rectangle of its chart,
/// runs sideways along the steepest line through any point of a grid while
/// its outward normal leans along `e`, from below, and whether it leans so
/// at any.
fn marched(body: &topo::Body<f64>, face: topo::FaceKey, e: Vec3<f64>) -> (f64, bool) {
    let (surface, _) = topo::readback::face_stored_surface(body, face).unwrap();
    let surface = &surface;
    let sense = topo::readback::face_pose(body, face).unwrap().sense;
    let mut rim = Vec::new();
    for (key, _) in body.edges() {
        let (a, b) = topo::readback::edge_sides(body, key).unwrap().faces();
        if a == face || b == face {
            let curve = body.edge(key).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            rim.extend(
                (0..=20).map(|k| curve.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 20.0)),
            );
        }
    }
    // The faces turn less than half a turn round either circle, so their
    // rims' own middles place them on the chart.
    let middle = rim
        .iter()
        .fold(Vec3::zero(), |s, p| s + (*p - Point3::origin()))
        / rim.len() as f64;
    let at = chart(surface, Point3::origin() + middle);
    let on: Vec<(f64, f64)> = rim
        .iter()
        .map(|&p| {
            let (u, v) = chart(surface, p);
            let round = matches!(surface, Surface::Torus { .. });
            (beside(u, at.0), if round { beside(v, at.1) } else { v })
        })
        .collect();
    let range = |of: &dyn Fn(&(f64, f64)) -> f64| {
        on.iter()
            .map(of)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| {
                (l.min(x), h.max(x))
            })
    };
    let ((u0, u1), (v0, v1)) = (range(&|p| p.0), range(&|p| p.1));
    let step = 1e-2;
    let (mut far, mut leans) = (0.0_f64, false);
    const GRID: u32 = 6;
    for i in 0..=GRID {
        for j in 0..=GRID {
            // Short of the rims, which a rounding could put it past.
            let part = |k: u32| (f64::from(k) / f64::from(GRID)).clamp(1e-9, 1.0 - 1e-9);
            let start = (u0 + (u1 - u0) * part(i), v0 + (v1 - v0) * part(j));
            let mut run = 0.0;
            for way in [step, -step] {
                let ((mut u, mut v), mut before) = (start, None::<(f64, Vec3<f64>)>);
                while u >= u0 && u <= u1 && v >= v0 && v <= v1 {
                    let on = surface.eval(u, v);
                    let n = geom_brep::implicit_outward_normal(surface, sense, on).vec();
                    let s = n.dot(e);
                    let up = e - n * s;
                    // A step that turns back has stepped over the crest,
                    // where the steepest line ends.
                    let turned = before.is_some_and(|(_, last)| up.dot(last) < 0.0);
                    if s <= 0.0 || up.norm() < 1e-6 || turned {
                        break;
                    }
                    leans = true;
                    // A step counts once it has arrived, at the lesser sine
                    // of its two ends.
                    run += before.map_or(0.0, |(was, _)| was.min(s) * step);
                    before = Some((s, up));
                    let along = up * (way / up.norm());
                    let (su, sv) = (surface.deriv_u(u, v), surface.deriv_v(u, v));
                    u += along.dot(su) / su.norm_squared();
                    v += along.dot(sv) / sv.norm_squared();
                }
            }
            far = far.max(run);
        }
    }
    (far, leans)
}

/// **The two bounds hold the truth on every round kind**, over pulls all
/// round: a third of a turn of a ring with a cylinder, a cone, a torus
/// and a sphere wall, inside and out. The bound from above is never under
/// the marched run, and the one from below claims a lean only where the
/// face has one.
#[test]
fn the_bounds_hold_the_marched_run() {
    let pt = |x: f64, y: f64| [len(x), len(y)];
    let line = |x, y| ProgramStep::LineTo(ProgramTarget::Point(pt(x, y)));
    let arc = |(cx, cy), (x, y)| {
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(cx, cy),
            winding: profile::ArcSweep::Cw,
            target: ProgramTarget::Point(pt(x, y)),
        })
    };
    let (doc, profile) = insert(
        doc(),
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::At(pt(1.0, 0.0)),
                line(3.0, 0.0),
                // A cylinder, a torus bulging, a cone, a torus hollow and
                // a sphere about the axis.
                line(3.0, 1.0),
                ProgramStep::Tangent,
                ProgramStep::TangentArcTo(ProgramTarget::Point(pt(2.5, 1.5))),
                line(2.0, 2.5),
                arc((2.0, 2.8), (1.7, 2.8)),
                line(1.0, 2.8),
                arc((0.0, 2.8), (0.96, 2.52)),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ring) = insert(
        doc,
        fixture::revolve_about(profile, (0.0, 0.0), fixture::along_y(), ang(2.0)),
    );
    let ev = eval(&doc);
    let body = body(&ev, ring);
    let tol = Tol::witness();
    let (band, eps) = (Band::linear(tol).unwrap(), tol.get().eps);
    let k_eps = tol.get().k * eps;
    let mut kinds = std::collections::BTreeSet::new();
    let mut missed = Vec::new();
    let mut pulls = vec![[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    // A fixed spiral over the sphere: a table of directions, not a search.
    pulls.extend((0..16).map(|k| {
        let y = -1.0 + (f64::from(k) + 0.5) / 8.0;
        let (s, c) = (f64::from(k) * 2.399_963).sin_cos();
        let r = (1.0 - y * y).sqrt();
        [r * c, y, r * s]
    }));
    for (face, _) in body.faces() {
        let kind = topo::readback::face_carrier_kind(body, face).unwrap();
        if kind == SurfaceKind::Plane {
            continue;
        }
        kinds.insert(format!("{kind:?}"));
        for (k, &[x, y, z]) in pulls.iter().enumerate() {
            let pull = UnitVec3::new(Vec3::new(x, y, z), "test_pull", band).unwrap();
            let FaceLean { with, against } = face_lean(body, face, pull, band).unwrap();
            for (run, e) in [(with, pull.get()), (against, -pull.get())] {
                let (truth, leans) = marched(body, face, e);
                let what = format!("{kind:?} {face:?} pull {e:?}: {run:?}, marched {truth}");
                for (held, bound) in [
                    (run.below <= run.above, "crossed"),
                    (run.above >= 0.98 * truth, "from above"),
                    (run.below <= k_eps || leans, "from below"),
                    (run.below >= 0.04 * truth, "slack"),
                    // The faces' silhouettes against the axes are their own
                    // rims, where a loose bound would leave them undecided.
                    (k > 2 || run.below > k_eps || run.above <= eps, "undecided"),
                ] {
                    if !held {
                        missed.push(format!("{bound}: {what}"));
                    }
                }
            }
        }
    }
    assert!(
        missed.is_empty(),
        "{} missed\n{}",
        missed.len(),
        missed.join("\n")
    );
    assert_eq!(kinds.len(), 4, "{kinds:?}");
}

/// **A round wall that leans both ways answers so at the interval scalar**.
#[test]
fn a_round_wall_answers_alike_at_the_interval_scalar() {
    let (doc, rod) = extruded(vec![keyhole(0.75_f64.sqrt(), 0.5)], 2.0);
    let (plain, boxed) = (eval(&doc), eval_boxed(&doc));
    let flat = facing(&plain, rod, [0.0, -1.0, 0.0]);
    for lean in WAYS {
        assert_eq!(
            ask(&plain, rod, &flat, lean).unwrap(),
            ask(&boxed, rod, &flat, lean).unwrap(),
            "{lean:?}"
        );
    }
}
