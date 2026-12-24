//! **`GeomPred::FaceLean`** (`docs/SELECT-DESIGN.md` §1, "Which way a
//! face leans"): a face is picked by which way its outward normal leans
//! against a pull direction, over the whole face and nothing past it, and
//! what ε leaves undecided refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, ang, insert, len};
use editor_core::{
    Bodies, BodyRead, BooleanValue, CancelToken, EntityKind, EvalOptions, Evaluation, Formula,
    GeomPred, Lean, LeanSet, LeanUnread, LoopProgram, NamePat, Node, Operand, ProfileDoc,
    ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, SelectRefusal,
    SelectionRead, Selector, StableName, SurfaceKindSet, ValuePayload, all_edges, all_faces,
    evaluate, face_carrier_kind, face_frame, select_where,
};
use geom::{Surface, SurfaceKind};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};
use topo::query::{FaceLean, face_lean};

const WAYS: [Lean; 4] = Lean::ALL;

/// Every face that leans back anywhere.
const LEANS_BACK: [Lean; 2] = [Lean::Against, Lean::Both];

fn eval_boxed(doc: &ProfileDoc) -> Evaluation<Interval> {
    evaluate::<Interval>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing cancels the run")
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

/// The faces that lean as `lean` says.
fn ask<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    at: RecipeNodeId,
    pull: &StableName,
    lean: Lean,
) -> Result<Vec<StableName>, SelectRefusal> {
    ask_any(ev, at, pull, &[lean])
}

/// The faces that lean as one of `leans`.
fn ask_any<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    at: RecipeNodeId,
    pull: &StableName,
    leans: &[Lean],
) -> Result<Vec<StableName>, SelectRefusal> {
    select_where(
        ev,
        at,
        &faces(),
        &[GeomPred::FaceLean {
            pull: pull.clone(),
            leans: LeanSet::of(leans.iter().copied()),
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
                    leans: LeanSet::just(lean),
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

    // So a set that holds both of what it may be, or neither, answers.
    let (doc, block) = drafted(sliver);
    let ev = eval(&doc);
    let pull = facing(&ev, block, [0.0, 1.0, 0.0]);
    let wall = facing(&ev, block, [1.0, 0.0, 0.0]);
    let holds = |leans: &[Lean]| ask_any(&ev, block, &pull, leans).map(|f| f.contains(&wall));
    assert!(holds(&[Lean::With, Lean::Parallel]).unwrap());
    assert!(!holds(&LEANS_BACK).unwrap());
    assert!(matches!(
        holds(&[Lean::With, Lean::Against]),
        Err(SelectRefusal::InBand { .. })
    ));
}

/// **A face that is certain to lean against the pull is among
/// those that lean back anywhere, whatever it does with the pull**: a round over its flat
/// that overhangs it by a strip whose run is in the band.
#[test]
fn leaning_back_is_certain_as_soon_as_against_is() {
    let t = Tol::witness().get();
    // The strip runs `1 − cos` of the angle it overruns by.
    let overrun = (t.eps * (1.0 + t.k)).sqrt();
    let (doc, rod) = extruded(vec![keyhole(overrun.cos(), overrun.sin())], 2.0);
    let ev = eval(&doc);
    let flat = facing(&ev, rod, [0.0, -1.0, 0.0]);
    let round = |leans: &[Lean]| {
        ask_any(&ev, rod, &flat, leans).map(|found| {
            found
                .iter()
                .any(|f| face_carrier_kind(&ev, rod, f) == Ok(SurfaceKind::Cylinder))
        })
    };
    for undecided in [Lean::Against, Lean::Both] {
        assert!(
            matches!(round(&[undecided]), Err(SelectRefusal::InBand { .. })),
            "{undecided:?}"
        );
    }
    assert!(round(&LEANS_BACK).unwrap());
    assert!(!round(&[Lean::With, Lean::Parallel]).unwrap());
}

/// **A pocket's wall is read by the material's normal, out into the
/// pocket.** One that widens the pocket toward the pull leans with it,
/// one that narrows it is an undercut, and its floor faces the pull. A
/// straight one that a boolean cuts has walls with no draft.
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

/// **A pull is the way its face faces, not the way its plane's axis
/// points.** A revolved ring's two ends are planes that share an axis, so
/// one of them faces against its own: pulled by either, that end comes
/// free, the other is left behind and the round walls run along the pull.
#[test]
fn a_pull_is_the_way_its_face_faces() {
    let (doc, ring) = revolved(
        vec![polygon(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)])],
        core::f64::consts::TAU,
    );
    let ev = eval(&doc);
    let ends: Vec<StableName> = all_faces(&ev, ring)
        .into_iter()
        .filter(|f| face_carrier_kind(&ev, ring, f) == Ok(SurfaceKind::Plane))
        .collect();
    let against_its_axis = ends
        .iter()
        .filter(|f| !face_frame(&ev, ring, f).unwrap().sense.same_sense())
        .count();
    assert_eq!((ends.len(), against_its_axis), (2, 1));
    for (pull, other) in [(&ends[0], &ends[1]), (&ends[1], &ends[0])] {
        assert_eq!(
            ask(&ev, ring, pull, Lean::With).unwrap(),
            std::slice::from_ref(pull)
        );
        assert_eq!(
            ask(&ev, ring, pull, Lean::Against).unwrap(),
            std::slice::from_ref(other)
        );
        assert!(ask(&ev, ring, pull, Lean::Both).unwrap().is_empty());
    }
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
    // How it leans cannot change whether it is in a set of every lean, or
    // of none.
    assert_eq!(
        ask_any(&ev, loft, &top, &WAYS).unwrap(),
        all_faces(&ev, loft)
    );
    assert!(ask_any(&ev, loft, &top, &[]).unwrap().is_empty());
    let planes = select_where(
        &ev,
        loft,
        &faces(),
        &[
            GeomPred::SurfaceKind(SurfaceKindSet::just(SurfaceKind::Plane)),
            GeomPred::FaceLean {
                pull: top.clone(),
                leans: LeanSet::just(Lean::With),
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

/// `loops` revolved `angle` about the upright axis.
fn revolved(loops: Vec<LoopProgram<Formula>>, angle: f64) -> (ProfileDoc, RecipeNodeId) {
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
        fixture::revolve_about(profile, (0.0, 0.0), fixture::along_y(), ang(angle)),
    )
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

/// The marched run's step, in metres.
const STEP: f64 = 2e-2;

/// How far short of a face's run the marched one can fall beside its
/// twentieth: a step at each end of its line, and one where it starts.
const SLACK: f64 = 3.0 * STEP;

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
    let step = STEP;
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
/// the marched run. The one from below is never over it, claims a lean
/// only where the face has one, and claims it wherever the face runs well
/// past the band.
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
    let mut pulls = vec![
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        // Along no axis and near square to the cones' rulings, where a
        // steepest line climbs the least of them.
        [-0.150_545, 0.458_333, -0.875_938],
    ];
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
            let pull =
                UnitVec3::new(Vec3::new(x, y, z), topo::PoseQueryRead::UnitNorm, band).unwrap();
            let FaceLean { with, against } = face_lean(body, face, pull, band).unwrap();
            for (run, e) in [(with, pull.get()), (against, -pull.get())] {
                let (truth, leans) = marched(body, face, e);
                let what = format!("{kind:?} {face:?} pull {e:?}: {run:?}, marched {truth}");
                for (held, bound) in [
                    (run.below <= run.above, "crossed"),
                    (run.above >= 0.98 * truth, "from above"),
                    // A torus pulled off its axis is bounded to first order
                    // alone (`some-faces-leans-are-bounded-loosely-and-refuse`).
                    (
                        kind == SurfaceKind::Torus || run.above <= 10.0 * truth + SLACK,
                        "loose",
                    ),
                    (run.below <= 1.05 * truth + SLACK, "from below"),
                    (run.below <= k_eps || leans, "leans nowhere"),
                    // Enough, wherever the face runs well past the band.
                    (run.below > k_eps || truth <= 1e3 * k_eps, "short"),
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

/// **A pull is read into the candidate's own frame.** A family read whole
/// holds each copy in a frame of its own, so one copy's face, named as the
/// pull, stands turned to the others'. Of three boxes a third of a turn
/// apart, pulled by a wall of one, that one has a wall each way and two
/// that run along the pull, and the others, askew to it, two each way.
#[test]
fn a_pull_turns_into_each_copys_own_frame() {
    let (doc, cube) = extruded(
        vec![polygon(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)])],
        1.0,
    );
    let (doc, _, ring) = fixture::ring(doc, cube, ("k", 3), editor_core::TargetAxis::Z);
    let ev = eval(&doc);
    let pull = all_faces(&ev, ring)
        .into_iter()
        .find(|f| faces_way(&ev, ring, f)[2].abs() < 0.5)
        .expect("a wall of a copy");
    assert_eq!(counts(&ev, ring, &pull), [5, 5, 8, 0]);
}

/// The planar faces of the revolved `loops`, turned `angle`, each asked
/// as the pull at both scalars: how the curved faces lean against it, by
/// kind, or that one of them refuses.
fn curved_leans_at_both_scalars(
    loops: Vec<LoopProgram<Formula>>,
    angle: f64,
) -> Vec<Vec<(SurfaceKind, Lean)>> {
    let (doc, solid) = revolved(loops, angle);
    let (plain, boxed) = (eval(&doc), eval_boxed(&doc));
    let kind = |f: &StableName| face_carrier_kind(&plain, solid, f).unwrap();
    all_faces(&plain, solid)
        .iter()
        .filter(|f| kind(f) == SurfaceKind::Plane)
        .map(|pull| {
            let mut leans = Vec::new();
            for lean in WAYS {
                let found = ask(&plain, solid, pull, lean).unwrap();
                assert_eq!(ask(&boxed, solid, pull, lean).unwrap(), found, "{lean:?}");
                leans.extend(
                    found
                        .iter()
                        .map(|f| (kind(f), lean))
                        .filter(|(kind, _)| *kind != SurfaceKind::Plane),
                );
            }
            leans
        })
        .collect()
}

/// **Cones and tori answer alike at the interval scalar, a cone that
/// comes to its apex too.** Pulled by the sector's own cut, every point of
/// the pull's silhouette on the cone is the cut's edge and the apex, where
/// a sign taken of a reading is a coin toss at one scalar and no answer at
/// the other.
#[test]
fn cones_and_tori_answer_alike_at_the_interval_scalar() {
    use Lean::{Against, Both};
    use SurfaceKind::{Cone, Torus};
    // Short of half a turn the wall leans away from either cut, and it
    // leans away from its cap whatever the turn.
    let cone = || vec![polygon(&[(0.0, 0.0), (1.0, 2.0), (0.0, 2.0)])];
    for turned in [0.5, 2.0] {
        assert_eq!(
            curved_leans_at_both_scalars(cone(), turned),
            vec![vec![(Cone, Against)]; 3]
        );
    }
    // Past it, the wall comes round to lean with the cut as well.
    let mut leans = curved_leans_at_both_scalars(cone(), 4.0);
    leans.sort_by_key(|of| of.iter().any(|(_, lean)| *lean == Both));
    let [cap, cuts @ ..] = leans.as_slice() else {
        panic!("a cap and two cuts: {leans:?}");
    };
    assert!(cap.iter().all(|of| *of == (Cone, Against)), "{cap:?}");
    assert_eq!(cuts.len(), 2);
    for cut in cuts {
        assert!(
            !cut.is_empty() && cut.iter().all(|of| *of == (Cone, Both)),
            "{cut:?}"
        );
    }
    // Two cones that meet at their rims, each with its apex on the axis.
    let double = vec![polygon(&[(0.0, 0.0), (1.0, 1.0), (0.0, 2.0)])];
    assert_eq!(
        curved_leans_at_both_scalars(double, 2.0),
        vec![vec![(Cone, Against); 2]; 2]
    );
    // A tube bent two radians leans both ways from either end.
    assert_eq!(
        curved_leans_at_both_scalars(vec![LoopProgram::circle(3.0, 0.0, 0.75).unwrap()], 2.0),
        vec![vec![(Torus, Both); 2]; 2]
    );
}

/// **A face the two bounds do not settle refuses, and says it is they
/// that do not meet**: the outer half of a tube bent a hair past half a
/// turn, pulled by its own end, runs back by far less than ε, and nothing
/// bounds that from above to second order. Neither bound alone may answer
/// for it.
#[test]
fn a_run_its_bounds_do_not_settle_refuses_as_a_straddle() {
    let past = 0.1 * Tol::witness().get().eps.sqrt();
    let pt = |x: f64, y: f64| [len(x), len(y)];
    let half = LoopProgram::Chain(vec![
        ProgramStep::At(pt(3.0, -0.75)),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(3.0, 0.0),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Point(pt(3.0, 0.75)),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, tube) = revolved(vec![half], core::f64::consts::PI + past);
    let ev = eval(&doc);
    let ends: Vec<StableName> = all_faces(&ev, tube)
        .into_iter()
        .filter(|f| face_carrier_kind(&ev, tube, f) == Ok(SurfaceKind::Plane))
        .collect();
    assert_eq!(ends.len(), 2);
    for end in &ends {
        let refusal = ask(&ev, tube, end, Lean::Both).unwrap_err();
        // What to do is about the face, since no caller has a box to split.
        let said = refusal.to_string();
        assert!(
            said.contains("put a surface kind ahead of the lean"),
            "{said}"
        );
        assert!(!said.contains("parameter box"), "{said}");
        let SelectRefusal::InBand { read, .. } = refusal else {
            panic!("a straddle: {refusal:?}");
        };
        assert_eq!(read, editor_core::SelectionRead::FaceLeanStraddle);
    }
}

/// How `body`'s faces on a `kind` run with `pull` and against it, and how
/// many there are.
fn runs(body: &topo::Body<f64>, kind: SurfaceKind, pull: [f64; 3]) -> Vec<FaceLean<f64>> {
    let band = Band::linear(Tol::witness()).unwrap();
    let [x, y, z] = pull;
    let pull = UnitVec3::new(Vec3::new(x, y, z), topo::PoseQueryRead::UnitNorm, band).unwrap();
    body.faces()
        .filter(|(face, _)| topo::readback::face_carrier_kind(body, *face) == Ok(kind))
        .map(|(face, _)| face_lean(body, face, pull, band).unwrap())
        .collect()
}

/// **A strip pulled askew is as short as it is narrow.** A wall two metres
/// long and `5000ε` tall, whose steepest line runs halfway to its length,
/// crosses it in `√2` of its height, whatever its length.
#[test]
fn a_strip_pulled_askew_is_as_short_as_it_is_narrow() {
    let eps = Tol::witness().get().eps;
    let (doc, block) = extruded(
        vec![polygon(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)])],
        5e3 * eps,
    );
    let ev = eval(&doc);
    // Askew in the walls that face along `y`, a ten-thousandth off them.
    let half = 0.5_f64.sqrt();
    let read = runs(body(&ev, block), SurfaceKind::Plane, [half, 1e-4, half]);
    let short = read
        .iter()
        .filter(|read| read.with.above <= 0.8 * eps && read.against.above <= 0.8 * eps)
        .count();
    assert_eq!(short, 2, "{read:?}");
}

/// The longest that a line `along` a polygon with holes stays in it: the
/// longest chord beside any of its corners.
fn longest_chord(loops: &[Vec<(f64, f64)>], along: (f64, f64)) -> f64 {
    let place = |(x, y): (f64, f64)| (x * along.0 + y * along.1, y * along.0 - x * along.1);
    let corners = || loops.iter().flatten().map(|p| place(*p).1);
    let mut longest = 0.0_f64;
    for v in corners().flat_map(|v| [v - 1e-9, v + 1e-9]) {
        let mut met: Vec<f64> = Vec::new();
        for ring in loops {
            for (i, p) in ring.iter().enumerate() {
                let ((ua, va), (ub, vb)) = (place(*p), place(ring[(i + 1) % ring.len()]));
                if (va > v) != (vb > v) {
                    met.push(ua + (ub - ua) * (v - va) / (vb - va));
                }
            }
        }
        met.sort_by(f64::total_cmp);
        for inside in met.chunks_exact(2) {
            longest = longest.max(inside[1] - inside[0]);
        }
    }
    longest
}

/// **A plane's bounds hold its longest steepest line**, on plates whose
/// steepest line leaves across a slanted edge, on one with a notch and on
/// one with a hole: the one from above is never under it, nor the one from
/// below over it, and that one finds most of it.
#[test]
fn a_planes_bounds_hold_its_longest_steepest_line() {
    let eps = Tol::witness().get().eps;
    // So near parallel that no point settles it, and every one is read.
    let sine = 3.0 * eps;
    let plates: [Vec<Vec<(f64, f64)>>; 4] = [
        vec![vec![(0.0, 0.0), (1.0, 0.0), (0.5, 2.0)]],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (2.0, 1.5), (1.0, 1.5)]],
        vec![vec![
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 2.0),
            (1.2, 2.0),
            (0.9, 0.5),
            (0.7, 2.0),
            (0.0, 2.0),
        ]],
        vec![
            vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            vec![(0.7, 0.3), (0.9, 0.7), (1.2, 0.4)],
        ],
    ];
    for loops in &plates {
        let (doc, plate) = extruded(loops.iter().map(|ring| polygon(ring)).collect(), 0.5);
        let ev = eval(&doc);
        for k in 0..12 {
            let (y, x) = (0.1 + f64::from(k) * core::f64::consts::TAU / 12.0).sin_cos();
            let truth = sine * longest_chord(loops, (x, y));
            let body = body(&ev, plate);
            let caps = body.faces().filter(|(face, _)| {
                topo::readback::face_pose(body, *face).unwrap().axis.z.abs() > 0.9
            });
            let band = Band::linear(Tol::witness()).unwrap();
            let pull = Vec3::new(x, y, sine);
            let pull = UnitVec3::new(pull, topo::PoseQueryRead::UnitNorm, band).unwrap();
            let mut read = 0;
            for (face, _) in caps {
                let FaceLean { with, against } = face_lean(body, face, pull, band).unwrap();
                let run = if with.above > 0.0 { with } else { against };
                assert!(
                    run.above >= truth * (1.0 - 1e-6),
                    "{loops:?} {k}: {run:?}, {truth}"
                );
                assert!(
                    run.below <= truth * (1.0 + 1e-6),
                    "{loops:?} {k}: {run:?}, {truth}"
                );
                assert!(run.below >= 0.5 * truth, "{loops:?} {k}: {run:?}, {truth}");
                read += 1;
            }
            assert_eq!(read, 2, "{loops:?}");
        }
    }
}

/// **A strip a hundred times as long as it is wide is read to its ends**,
/// square ones and round ones, and a spike as long as that to where it
/// narrows: drafted so little that sixteen of its widths would run within
/// the band, and all of it runs past.
#[test]
fn a_long_strip_is_read_to_its_ends() {
    let t = Tol::witness().get();
    let (wide, long) = (1e-3, 0.1);
    let half = wide / 2.0;
    let sine = 3.0 * t.k * t.eps / long;
    let pt = |x: f64, y: f64| [len(x), len(y)];
    let round = |x: f64, y: f64| {
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(x, 0.0),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Point(pt(if x < half { 0.0 } else { long }, y)),
        })
    };
    let slot = LoopProgram::Chain(vec![
        ProgramStep::At(pt(0.0, half)),
        round(half / 2.0, -half),
        ProgramStep::LineTo(ProgramTarget::Point(pt(long, -half))),
        round(long - half / 2.0, half),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let square = polygon(&[(0.0, 0.0), (long, 0.0), (long, wide), (0.0, wide)]);
    let spike = polygon(&[(0.0, 0.0), (long, 0.0), (0.0, wide)]);
    for (strip, part) in [(square, 0.9), (slot, 0.9), (spike, 0.4)] {
        let (doc, strip) = extruded(vec![strip], 0.5);
        let ev = eval(&doc);
        let read = runs(body(&ev, strip), SurfaceKind::Plane, [1.0, 0.0, sine]);
        let run = sine * long;
        // A cap leans one way, and the walls beside it along the pull none.
        for way in [
            |read: &FaceLean<f64>| read.with,
            |read: &FaceLean<f64>| read.against,
        ] {
            let caps = read
                .iter()
                .map(way)
                .filter(|way| way.below > part * run && way.above < 1.1 * run);
            assert_eq!(caps.count(), 1, "{read:?}");
        }
    }
}

/// **A dome runs its radius from its rim to its crest, and a whole ball
/// runs it each way.**
#[test]
fn a_ball_runs_its_radius() {
    let pt = |x: f64, y: f64| [len(x), len(y)];
    let quarter = LoopProgram::Chain(vec![
        ProgramStep::At(pt(0.0, 0.0)),
        ProgramStep::LineTo(ProgramTarget::Point(pt(1.0, 0.0))),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Point(pt(0.0, 1.0)),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, dome) = revolved(vec![quarter], core::f64::consts::TAU);
    let ev = eval(&doc);
    for read in runs(body(&ev, dome), SurfaceKind::Sphere, [0.0, 1.0, 0.0]) {
        assert!((0.1..=1.0 + 1e-12).contains(&read.with.below), "{read:?}");
        assert!(
            (1.0 - 1e-12..=1.0 + 1e-12).contains(&read.with.above),
            "{read:?}"
        );
        assert!(read.against.above <= Tol::witness().get().eps, "{read:?}");
    }

    let half = LoopProgram::Chain(vec![
        ProgramStep::At(pt(0.0, -1.0)),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Point(pt(0.0, 1.0)),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, ball) = revolved(vec![half], core::f64::consts::TAU);
    let ev = eval(&doc);
    for pull in [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.6, 0.0, 0.8],
        [0.0, 0.6, -0.8],
    ] {
        let read = runs(body(&ev, ball), SurfaceKind::Sphere, pull);
        // One face or several, some part of the ball leans each way.
        let k_eps = Tol::witness().get().k * Tol::witness().get().eps;
        assert!(read.iter().any(|read| read.with.below > k_eps), "{read:?}");
        assert!(
            read.iter().any(|read| read.against.below > k_eps),
            "{read:?}"
        );
        for run in read.iter().flat_map(|read| [read.with, read.against]) {
            assert!(run.below <= 1.0 + 1e-12, "{read:?}");
        }
    }
}

/// **A steepest line that leaves a wall by its side runs no farther than
/// that.** Round walls two metres tall and `2√ε` rad round, one edge of
/// them the silhouette against a pull askew to their axis: a steepest line
/// goes round out of the wall long before it is up it, and moves `2ε`
/// sideways a metre of radius.
#[test]
fn a_narrow_round_wall_is_left_by_its_side() {
    let eps = Tol::witness().get().eps;
    let (doc, sliver) = revolved(
        vec![polygon(&[(1.0, 0.0), (2.0, 0.0), (2.0, 2.0), (1.0, 2.0)])],
        2.0 * eps.sqrt(),
    );
    let ev = eval(&doc);
    let read = runs(body(&ev, sliver), SurfaceKind::Cylinder, [0.0, 0.8, 0.6]);
    assert_eq!(read.len(), 2);
    for run in read.iter().flat_map(|read| [read.with, read.against]) {
        assert!(run.below <= 4.01 * eps, "{read:?}");
    }
}

/// **A cone pulled nearly along one of its rulings leans both ways**, the
/// part beside that ruling being a sliver from the apex to the rim: on a
/// whole cone, and on a sector whose edge the ruling is.
#[test]
fn a_cone_pulled_along_a_ruling_leans_in_a_sliver() {
    let k_eps = Tol::witness().get().k * Tol::witness().get().eps;
    let cone = || vec![polygon(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)])];
    for (angle, pull) in [
        (core::f64::consts::TAU, [0.727_998_629, -0.685_578_585, 0.0]),
        (2.0, [0.0, -0.706_219_459, 0.707_992_991]),
    ] {
        let (doc, solid) = revolved(cone(), angle);
        let ev = eval(&doc);
        let read = runs(body(&ev, solid), SurfaceKind::Cone, pull);
        assert_eq!(read.len(), 1);
        assert!(read[0].with.below > k_eps, "{angle}: {read:?}");
        assert!(read[0].against.below > k_eps, "{angle}: {read:?}");
    }
}

/// **A tube overrun by a hair past its silhouette leans one way**: a rim
/// rounded to the square root of ε short of square runs back by half of
/// ε, however long the tube's own steepest lines are.
#[test]
fn a_tubes_overrun_is_read_to_second_order_along_its_axis() {
    let eps = Tol::witness().get().eps;
    let pt = |x: f64, y: f64| [len(x), len(y)];
    // The outer side of a tube, begun past its own equator.
    let top = pt(2.0 + 1.0_f64.cos(), 1.0_f64.sin());
    for (past, leans_back) in [(0.5 * eps.sqrt(), false), (10.0 * eps.sqrt(), true)] {
        let from = pt(2.0 + past.cos(), -past.sin());
        let bull = LoopProgram::Chain(vec![
            ProgramStep::At(pt(1.0, -past.sin())),
            ProgramStep::LineTo(ProgramTarget::Point(from)),
            ProgramStep::ArcTo(ProgramArcData::Center {
                c: pt(2.0, 0.0),
                winding: profile::ArcSweep::Ccw,
                target: ProgramTarget::Point(top.clone()),
            }),
            ProgramStep::LineTo(ProgramTarget::Point(pt(1.0, 1.0_f64.sin()))),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        let (doc, ring) = revolved(vec![bull], 2.0);
        let ev = eval(&doc);
        for read in runs(body(&ev, ring), SurfaceKind::Torus, [0.0, 1.0, 0.0]) {
            assert!(read.with.below > Tol::witness().get().k * eps);
            if leans_back {
                assert!(
                    read.against.below > Tol::witness().get().k * eps,
                    "{read:?}"
                );
            } else {
                assert!(read.against.above <= eps, "{read:?}");
            }
        }
    }
}

/// **A wide face does not lend its width to a short line.** A ring whose
/// walls are `5000ε` tall and metres round, pulled a ten-thousandth of a
/// radian off its axis, moves half of ε sideways up any of them, so none
/// leans.
#[test]
fn a_low_wall_metres_round_is_as_short_as_it_is_tall() {
    let eps = Tol::witness().get().eps;
    let tall = 5e3 * eps;
    let (doc, ring) = revolved(
        vec![polygon(&[(1.0, 0.0), (2.0, 0.0), (2.0, tall), (1.0, tall)])],
        core::f64::consts::TAU,
    );
    let ev = eval(&doc);
    let lean = 1e-4_f64;
    let read = runs(
        body(&ev, ring),
        SurfaceKind::Cylinder,
        [lean.sin(), lean.cos(), 0.0],
    );
    assert!(read.len() >= 2, "both walls are round");
    for run in read.iter().flat_map(|read| [read.with, read.against]) {
        assert!(run.above <= 0.51 * eps, "{read:?}");
        assert!(run.below <= run.above, "{read:?}");
    }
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

#[test]
fn probe_rim() {
    let mut x = 88172645463325252_u64;
    let mut r = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as f64 / (1u64 << 53) as f64 };
    let mut worst = 1.0_f64;
    let mut moved = std::collections::BTreeMap::<(String, &str), usize>::new();
    for case in 0..1200 {
        let n = 3 + case % 6;
        let pts: Vec<(f64, f64)> = (0..n).map(|k| {
            let a = core::f64::consts::TAU * (k as f64 + 0.7 * r()) / n as f64;
            let q = 0.15 + r();
            (3.0 * q * a.cos(), q * a.sin())
        }).collect();
        let tilt = (0.3 + r(), r() - 0.5, 1.0);
        let (doc, block) = if case % 4 == 3 {
            let pts: Vec<(f64, f64)> = pts.iter().map(|(x, y)| (x + 4.5, *y)).collect();
            revolved(vec![polygon(&pts)], 0.5 + 2.0 * r())
        } else { extruded(vec![polygon(&pts)], 1.0) };
        let ev = eval(&doc);
        let l = (tilt.0 * tilt.0 + tilt.1 * tilt.1 + 1.0_f64).sqrt();
        let pull = UnitVec3::new(Vec3::new(tilt.0 / l, tilt.1 / l, 1.0 / l), topo::PoseQueryRead::UnitNorm, Band::linear(Tol::witness()).unwrap()).unwrap();
        // The band is of the face's own size, as ε is to a small enough face.
        let k = 0.02 + 0.6 * r();
        let wide = Band::new(k / 10.0, k).unwrap();
        let read = |rim: usize| {
            topo::lean_rim_probe(rim);
            let b = body(&ev, block);
            b.faces().map(|(face, _)| face_lean(b, face, pull, wide).ok().map(|q| [(q.with.below, q.with.above), (q.against.below, q.against.above)])).collect::<Vec<_>>()
        };
        let base = read(16);
        for rim in [17, 20, 24, 32, 48, 64, 128] {
            for (f, (a, b)) in base.iter().zip(read(rim)).enumerate() {
                let (Some(a), Some(b)) = (a, b) else { continue };
                for i in 0..2 {
                    let kind = format!("{:?}", topo::readback::face_carrier_kind(body(&ev, block), body(&ev, block).faces().nth(f).unwrap().0).unwrap());
                    let said = |x: (f64, f64)| if x.0 > k { "leans" } else if x.1 < k / 10.0 { "zero" } else { "IN BAND" };
                    *moved.entry((format!("{kind} {} to {}", said(a[i]), said(b[i])), if b[i].0 == a[i].0 { "same" } else if b[i].0 < a[i].0 { "down" } else { "up" })).or_default() += 1;
                    if said(a[i]) != "IN BAND" && said(b[i]) == "IN BAND" && worst > 0.0 {
                        println!("case {case} n {n} face {f} {kind} way {i} band {k:.4}: RIM 16 {:?}; RIM {rim} {:?}", a[i], b[i]);
                    }
                }
            }
        }
    }
    worst -= 1.0;
    let _ = worst;
    println!("moved {moved:?}");
}
thread_local! { static PROBE_K: std::cell::Cell<f64> = const { std::cell::Cell::new(100.0) }; }
