//! **A profile drawn on a face holds that face's outline, or one of its
//! holes** (`editor_core::FaceLoop`; `names/README.md`, N1 "a face's own
//! loop" and N5): what is swept from it follows the body, and is named by
//! the edges of the loop, so a name moves only with the edge that it is of.
//!
//! The bodies are those of [`crate::a_faces_loop_as_a_reader_meets_it`].

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI};

use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::test_support::{evaluate, frame_on};
use editor_core::{
    Bodies, BodyRead, CancelToken, CapEnd, DocEdit, DrawnOn, EditError, EntityKind, EvalOptions,
    Evaluation, FaceLoop, FaceLoopFault, FaceLoopKind, Formula, LoopEntry, LoopProgram, Node,
    NodeErrorKind, OnFace, Operand, PathFault, ProfileDoc, ProfileEdgeRef, ProfileProgram,
    ProfileVertexRef, ProgramArcData, ProgramRefusal, ProgramResolveFault, ProgramStep,
    ProgramTarget, RecipeNodeId, Resolution, RoleSeg, RunCtx, StableName, StepId, Took,
    ValuePayload,
};
use geom_core::{Decide, Real, Tol};
use topo::AtRestPolicy;

use crate::a_faces_loop_as_a_reader_meets_it::{
    Fixture, NARROW, a_pipe, at_interval, body, cap, circle, cut, end_cap, extruded, filleted_box,
    in_the_replay, keyed_pipe, loops, over_the_box, resolves, run, set, slot, table,
};
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{against, ang, insert, len, place, revolve_about, slid, step, stood};

pub(crate) type Held = LoopEntry<Formula>;

pub(crate) const OUTLINE: Held = LoopEntry::OfFace(FaceLoop::Outline);

/// The hole of the face of `body` that `edge`, an edge of it, is on.
pub(crate) fn hole(body: RecipeNodeId, edge: &StableName) -> Held {
    hole_of(Operand::select(
        Operand::output(body, 0),
        vec![edge.clone()],
    ))
}

/// The hole that the edge `edge` selects is on.
pub(crate) fn hole_of(edge: Operand) -> Held {
    LoopEntry::OfFace(FaceLoop::Hole { edge })
}

/// A profile of `held` drawn on `face` of `body`, at its chart's zero.
pub(crate) fn draw(
    doc: &ProfileDoc,
    body: RecipeNodeId,
    face: &StableName,
    held: Vec<Held>,
) -> Result<(ProfileDoc, RecipeNodeId), EditError> {
    editor_core::draw_on_face(
        doc,
        BodyRead::plain(Operand::output(body, 0)),
        face.clone(),
        held,
        OnFace::nearest(),
        &EvalOptions::default(),
        &CancelToken::new(),
        Tol::witness(),
    )
    .map(|drawn| (drawn.doc, drawn.profile))
}

/// `profile` swept straight off its face, `by` long.
pub(crate) fn raised(
    doc: ProfileDoc,
    profile: RecipeNodeId,
    by: f64,
) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(by),
            slide: editor_core::straight(),
        },
    )
}

/// `profile` turned a quarter about the line through (3, 0) at `heading`.
fn elbow(doc: ProfileDoc, profile: RecipeNodeId, heading: f64) -> (ProfileDoc, RecipeNodeId) {
    let turned = revolve_about(profile, (3.0, 0.0), ang(heading), ang(FRAC_PI_2));
    insert(doc, turned)
}

/// The step of the entry `at` of `profile`'s list, which holds one.
pub(crate) fn step_of(doc: &ProfileDoc, profile: RecipeNodeId, at: usize) -> StepId {
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let [step] = program.ids[at].as_slice() else {
        panic!("a face's loop is one step")
    };
    *step
}

pub(crate) fn volume(ev: &Evaluation<f64>, node: RecipeNodeId) -> f64 {
    table(ev, node);
    let solid = topo::test_support::finished("swept", body(ev, node).clone(), Tol::witness());
    let at = topo::test_support::pinned_resolution(Tol::witness());
    topo::mass_properties(&solid, Tol::witness(), at)
        .unwrap()
        .enclosure
        .volume
}

pub(crate) fn near(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-9 * (1.0 + b.abs()),
        "{what}: {a} against {b}"
    );
}

/// Every name in `node`'s table.
pub(crate) fn names<T: Real + AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> BTreeSet<StableName> {
    (table(ev, node).iter())
        .map(|(name, _)| name.clone())
        .collect()
}

/// The sides that each wall `node` swept stands on, by the edges' names.
fn walls<T: Real + AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<(StepId, Vec<StableName>)> {
    (table(ev, node).iter())
        .filter(|(name, _)| name.node == node)
        .flat_map(|(name, entry)| {
            // A tie is one name on several walls.
            let many = match entry {
                Entry::Unique(_) => 1,
                Entry::Tied(all) => all.len(),
            };
            let run = match name.path.as_slice() {
                [RoleSeg::Lateral(run) | RoleSeg::Band(run)] => run,
                _ => return Vec::new(),
            };
            let edges = run.pieces().iter().map(|piece| match piece {
                ProfileEdgeRef::Edge { edge, .. } => edge.name().clone(),
                other => panic!("no edge of a face: {other:?}"),
            });
            let step = run.pieces()[0].step().unwrap();
            vec![(step, edges.collect()); many]
        })
        .collect()
}

/// The pipe's rims, its bore's edges, and a profile on its end cap that
/// holds both loops.
struct Piped {
    doc: ProfileDoc,
    pipe: RecipeNodeId,
    bore: Vec<StableName>,
    profile: RecipeNodeId,
}

fn piped() -> Piped {
    let (doc, pipe) = a_pipe();
    let cap = end_cap(&doc, pipe);
    let bore = loops(&run(&doc), pipe, &cap)[1].1.clone();
    let held = vec![OUTLINE, hole(pipe, &bore[0])];
    let (doc, profile) = draw(&doc, pipe, &cap, held).unwrap();
    Piped {
        doc,
        pipe,
        bore,
        profile,
    }
}

/// **An elbow drawn on a pipe's end follows the pipe's bore**: turned
/// about either heading of its axis, or swept straight, what is swept is
/// the pipe's own ring, at each value of the bore's radius, and none of
/// its names moves with the radius.
#[test]
fn an_elbow_on_a_pipes_end_follows_its_bore() {
    let Piped { doc, profile, .. } = piped();
    let (doc, away) = elbow(doc, profile, -FRAC_PI_2);
    let (doc, toward) = elbow(doc, profile, FRAC_PI_2);
    let (doc, straight) = raised(doc, profile, 0.5);
    let base = run(&doc);
    for r in [0.6, 0.4] {
        let doc = set(&doc, "r", r);
        let ev = run(&doc);
        let ring = PI * (1.0 - r * r);
        for bend in [away, toward] {
            // Pappus: the ring's centre is 3 from the axis.
            near(volume(&ev, bend), ring * 3.0 * FRAC_PI_2, "a bend");
        }
        near(volume(&ev, straight), ring * 0.5, "the straight run");
        for node in [away, toward, straight] {
            assert_eq!(names(&ev, node), names(&base, node), "bore {r}");
        }
    }
}

/// **The elbow that leaves the pipe joins it**: its ring meets the pipe's
/// end exactly, so the two are one solid of both volumes.
#[test]
fn a_pipe_and_the_elbow_on_its_end_are_one_solid() {
    let Piped {
        doc, pipe, profile, ..
    } = piped();
    let turned = revolve_about(profile, (3.0, 0.0), ang(-FRAC_PI_2), ang(-FRAC_PI_2));
    let (doc, bend) = insert(doc, turned);
    let bend = BodyRead::plain(Operand::output(bend, 0));
    let members = Bodies::spelled(vec![pipe.into(), bend]);
    let (doc, joined) = insert(doc, Node::Union { members });
    let ev = run(&doc);
    let ring = PI * (1.0 - 0.36);
    near(
        volume(&ev, joined),
        ring * (2.0 + 3.0 * FRAC_PI_2),
        "the pipe and its elbow",
    );
}

/// **A wall is named by the entry's step and the edge it stands on**: the
/// outline's by one step and the hole's by another, each over its own
/// edges, and the corners by both edges in the walk's order.
#[test]
fn a_wall_is_named_by_its_step_and_its_edge() {
    let f = keyed_pipe();
    let rings = loops(&run(&f.doc), f.node, &f.face);
    let held = vec![OUTLINE, hole(f.node, &rings[1].1[0])];
    let (doc, profile) = draw(&f.doc, f.node, &f.face, held).unwrap();
    let (doc, swept) = raised(doc, profile, 0.5);
    let ev = run(&doc);
    let (outline, bore) = (step_of(&doc, profile, 0), step_of(&doc, profile, 1));
    let walls = walls(&ev, swept);
    let over = |step| -> Vec<BTreeSet<StableName>> {
        (walls.iter())
            .filter(|(of, _)| *of == step)
            .map(|(_, edges)| edges.iter().cloned().collect())
            .collect()
    };
    // The outline is two arcs, each a wall; the hole is three walls of the
    // key and what is left of the rim, which the cut joined out of the
    // bore's two arcs and is named by both.
    assert_eq!(over(outline).len(), 2, "{walls:?}");
    assert_eq!(over(bore).len(), 4, "{walls:?}");
    for (step, ring) in [(outline, &rings[0].1), (bore, &rings[1].1)] {
        for edge in ring {
            let of: BTreeSet<StableName> = match edge.path.as_slice() {
                [RoleSeg::Merged(of)] => of.iter().cloned().collect(),
                _ => [edge.clone()].into(),
            };
            assert!(over(step).contains(&of), "no wall over {edge:?}: {walls:?}");
        }
    }
    let corners: Vec<(StableName, StableName)> = (table(&ev, swept).iter())
        .filter_map(|(name, _)| match name.path.as_slice() {
            [RoleSeg::LateralEdge(ProfileVertexRef::Between { step, from, to })]
                if *step == bore =>
            {
                Some((from.name().clone(), to.name().clone()))
            }
            _ => None,
        })
        .collect();
    let ring = &rings[1].1;
    let walked: BTreeSet<_> = (0..ring.len())
        .map(|i| (ring[i].clone(), ring[(i + 1) % ring.len()].clone()))
        .collect();
    assert_eq!(corners.into_iter().collect::<BTreeSet<_>>(), walked);
}

/// `profile`'s frame moved to `face` of `body`, its list as it stands.
fn moved_to(
    doc: &ProfileDoc,
    profile: RecipeNodeId,
    body: RecipeNodeId,
    face: &StableName,
) -> ProfileDoc {
    let frame = editor_core::chart_on_face(
        doc,
        Some(&run(doc)),
        BodyRead::plain(Operand::output(body, 0)),
        face.clone(),
        &OnFace::nearest(),
        Tol::witness(),
    );
    let on = Some(DrawnOn {
        frame,
        faces: Vec::new(),
    });
    step(doc.clone(), DocEdit::SetDrawnOn { node: profile, on }).0
}

/// **Filleting a box's upright edges under a raised outline renames none of
/// the walls that it leaves**: the outline is four walls, five once one
/// corner is rounded and eight once each is, and every wall that stood
/// before is the wall over the same side. The corners that were not rounded
/// keep their names too.
#[test]
fn a_fillet_upstream_renames_no_wall_it_leaves() {
    let boxed = filleted_box(NARROW);
    let all = run(&boxed.doc);
    let the_box = boxed.face.node;
    let uprights: Vec<StableName> = (table(&all, the_box).iter())
        .filter(|(name, _)| matches!(name.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .map(|(name, _)| name.clone())
        .collect();
    let (doc, one) = insert(
        boxed.doc.clone(),
        Node::fillet(the_box, len(0.2), vec![uprights[0].clone()]),
    );
    let (doc, profile) = draw(&doc, the_box, &boxed.face, vec![OUTLINE]).unwrap();
    let (doc, swept) = raised(doc, profile, 0.25);
    let square = run(&doc);
    let before = walls(&square, swept);
    assert_eq!(before.len(), 4, "{before:?}");
    near(
        volume(&square, swept),
        2.0 * 1.5 * 0.25,
        "the box's outline",
    );

    let side = |ev: &Evaluation<f64>, name: &StableName| {
        let Entry::Unique(at) = table(ev, swept).lookup(name).unwrap() else {
            panic!("one wall")
        };
        let EntityKey::Face(face) = at.key else {
            panic!("a wall is a face")
        };
        let pose = topo::readback::face_pose(body(ev, swept), face).unwrap();
        // The side of the box it is on: the outward axis, which no round
        // moves.
        [pose.axis.x, pose.axis.y].map(|x| (x * 1e6).round())
    };
    let walled: Vec<StableName> = names(&square, swept)
        .into_iter()
        .filter(|name| matches!(name.path.as_slice(), [RoleSeg::Lateral(_)]))
        .collect();
    let corners: Vec<StableName> = names(&square, swept)
        .into_iter()
        .filter(|name| matches!(name.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .collect();
    let quarter = 0.2 * 0.2 * (1.0 - PI / 4.0);
    for (body, rounded) in [(one, 1), (boxed.node, 4)] {
        let doc = moved_to(&doc, profile, body, &boxed.face);
        let ev = run(&doc);
        assert_eq!(walls(&ev, swept).len(), 4 + rounded);
        let area = 2.0 * 1.5 - f64::from(u8::try_from(rounded).unwrap()) * quarter;
        near(volume(&ev, swept), area * 0.25, "the rounded outline");
        for name in &walled {
            assert!(resolves(&doc, &ev, swept, name), "{rounded}: {name:?}");
            assert_eq!(side(&ev, name), side(&square, name), "{name:?}");
        }
        let kept = (corners.iter())
            .filter(|name| resolves(&doc, &ev, swept, name))
            .count();
        assert_eq!(kept, 4 - rounded, "the corners left square");
    }
}

/// **Keyways cut through a pipe under the elbow drawn on it key the
/// elbow**: one, then three. The profile is drawn on the world's copy of
/// the pipe, whose source each cut takes over, so nothing of the elbow is
/// written again; the hole is still the one that the rim's old arc is in,
/// though a cut joined it to its neighbour and the next divided it. The
/// outline's walls, and the first key's, keep their names throughout.
#[test]
fn keyways_cut_under_an_elbow_key_it() {
    let (doc, pipe) = a_pipe();
    let cap = end_cap(&doc, pipe);
    let bore = loops(&run(&doc), pipe, &cap)[1].1.clone();
    let (doc, copy) = insert(doc, stood(pipe));
    let held = vec![OUTLINE, hole(copy, &bore[0])];
    let (doc, profile) = draw(&doc, copy, &cap, held).unwrap();
    let (doc, bend) = elbow(doc, profile, -FRAC_PI_2);
    let (outline, inner) = (step_of(&doc, profile, 0), step_of(&doc, profile, 1));
    let over = |ev: &Evaluation<f64>, step| -> BTreeSet<Vec<StableName>> {
        (walls(ev, bend).into_iter())
            .filter(|(of, _)| *of == step)
            .map(|(_, edges)| edges)
            .collect()
    };
    let smooth = run(&doc);
    assert_eq!(over(&smooth, inner).len(), 2);

    let taken = |doc: ProfileDoc, with: RecipeNodeId| {
        let source = doc.copied_read(copy).unwrap();
        let cancel = CancelToken::new();
        let opts = EvalOptions::default();
        let with = Operand::Node(with);
        editor_core::take_over(&doc, &[source], &with, &opts, &cancel, Tol::witness())
            .unwrap()
            .doc
    };
    let (doc, one) = cut(doc, pipe, pipe, slot((0.0, 0.55), (0.3, 0.5)));
    let doc = taken(doc, one);
    let ev = run(&doc);
    let keyed = over(&ev, inner);
    // Three walls of the key, and the rim that is left, one wall over the
    // two arcs that the cut joined.
    assert_eq!(keyed.len(), 4, "{keyed:?}");
    let both: BTreeSet<_> = bore.iter().cloned().collect();
    assert!(
        (keyed.iter()).any(|edges| edges.iter().cloned().collect::<BTreeSet<_>>() == both),
        "{keyed:?}"
    );
    let key: BTreeSet<_> = (keyed.iter()).filter(|e| e.len() == 1).cloned().collect();
    assert_eq!(key.len(), 3);
    assert_eq!(over(&ev, outline), over(&smooth, outline));

    let (doc, two) = cut(doc, pipe, one, slot((0.0, -0.55), (0.3, 0.5)));
    let (doc, three) = cut(doc, pipe, two, slot((0.55, 0.0), (0.5, 0.3)));
    let doc = taken(doc, three);
    let ev = run(&doc);
    let thrice = over(&ev, inner);
    assert_eq!(thrice.len(), 12, "three keys and three arcs: {thrice:?}");
    assert!(key.is_subset(&thrice), "the first key's: {thrice:?}");
    assert_eq!(over(&ev, outline), over(&smooth, outline));
    // The bend has the pipe's own section.
    let ring = volume(&ev, three) / 2.0;
    assert!(ring < PI * (1.0 - 0.36), "the keys are cut");
    let far = names(&ev, bend)
        .into_iter()
        .find(|name| {
            use editor_core::MeridianEnd::End;
            matches!(name.path.as_slice(), [RoleSeg::RevolveCap(End, _)])
        })
        .unwrap();
    let far = loops(&ev, bend, &far);
    assert_eq!(far.iter().map(|at| at.1.len()).collect::<Vec<_>>(), [2, 12]);
}

/// **A wall whose side a cut divides is no longer one, and its old name is
/// offered the walls over the parts.**
#[test]
fn a_divided_sides_old_wall_is_offered_its_parts() {
    let doc = ProfileDoc::empty_derived("own-loop-plate", Tol::witness());
    let (doc, plate) = extruded(doc, vec![slot((0.0, 0.0), (4.0, 3.0)).into()], len(1.0));
    let top = end_cap(&doc, plate);
    let sides = loops(&run(&doc), plate, &top)[0].1.clone();
    let (doc, notched) = cut(doc, plate, plate, slot((0.0, 1.5), (0.6, 0.8)));
    let (doc, profile) = draw(&doc, plate, &top, vec![OUTLINE]).unwrap();
    let (doc, swept) = raised(doc, profile, 0.5);
    let whole = run(&doc);
    let old: Vec<StableName> = names(&whole, swept)
        .into_iter()
        .filter(|name| matches!(name.path.as_slice(), [RoleSeg::Lateral(_)]))
        .collect();
    assert_eq!(old.len(), sides.len());
    let doc = moved_to(&doc, profile, notched, &top);
    let ev = run(&doc);
    let at = doc.output(swept, 0).unwrap();
    let ctx = RunCtx {
        doc: &doc,
        eval: &ev,
    };
    let mut divided = 0;
    for name in &old {
        match editor_core::resolve(ctx, at, name).unwrap() {
            Resolution::Resolved(_) => {}
            Resolution::Failed(failure) => {
                divided += 1;
                assert_eq!(failure.offers.len(), 2, "{:?}", failure.offers);
                for offer in &failure.offers {
                    assert_ne!(offer, name);
                    assert!(resolves(&doc, &ev, swept, offer), "{offer:?}");
                }
            }
            Resolution::Indeterminate(why) => panic!("{why:?}"),
        }
    }
    assert_eq!(divided, 1, "the notch divides one side");
}

/// **One loop at every scalar**: what is swept has one set of names at
/// `f64`, at `Interval`, over the variables' box and in the replay.
fn sweeps_alike(f: &Fixture) {
    let rings = loops(&run(&f.doc), f.node, &f.face);
    let holes = rings[1..].iter().map(|ring| hole(f.node, &ring.1[0]));
    let held = core::iter::once(OUTLINE).chain(holes).collect();
    let (doc, profile) = draw(&f.doc, f.node, &f.face, held).unwrap();
    let (doc, swept) = raised(doc, profile, 0.5);
    let base = names(&run(&doc), swept);
    assert_eq!(names(&at_interval(&doc), swept), base);
    assert_eq!(over_the_box(&doc, |ev| names(ev, swept)), base);
    assert_eq!(in_the_replay(&doc, |ev| names(ev, swept)), base);
}

#[test]
fn a_filleted_boxs_outline_sweeps_alike_at_every_scalar() {
    sweeps_alike(&filleted_box(NARROW));
}

/// The box lane of this one needs more than a test thread's default stack.
#[test]
fn a_keyed_pipes_loops_sweep_alike_at_every_scalar() {
    let deep = std::thread::Builder::new().stack_size(64 << 20);
    let run = deep.spawn(|| sweeps_alike(&keyed_pipe()));
    run.unwrap().join().unwrap();
}

/// **A loop with a cusp is drawn as it stands**: a lune, whose two arcs
/// meet in one, about an outline that starts at another joint.
#[test]
fn a_lunes_outline_is_drawn_through_its_cusp() {
    let doc = ProfileDoc::empty_derived("own-loop-lune", Tol::witness());
    let end = |target| ProgramStep::ArcTo(ProgramArcData::End { target });
    let chain = vec![
        ProgramStep::Start([len(0.0), len(4.0)]),
        ProgramStep::Angle(ang(-FRAC_PI_2)),
        ProgramStep::Line(len(2.0)),
        ProgramStep::Turn(ang(FRAC_PI_2)),
        end(ProgramTarget::Point([len(0.0), len(0.0)])),
        ProgramStep::Cusp,
        end(ProgramTarget::Start),
    ];
    let (doc, lune) = extruded(doc, vec![LoopProgram::Chain(chain).into()], len(1.0));
    let (doc, profile) = draw(&doc, lune, &end_cap(&doc, lune), vec![OUTLINE]).unwrap();
    let (doc, swept) = raised(doc, profile, 1.0);
    let ev = run(&doc);
    assert_eq!(walls(&ev, swept).len(), 3);
    near(volume(&ev, swept), volume(&ev, lune), "the lune again");
    assert_eq!(names(&at_interval(&doc), swept), names(&ev, swept));
}

/// The refusal of `profile`'s loop at evaluation.
pub(crate) fn refused(
    doc: &ProfileDoc,
    profile: RecipeNodeId,
) -> (u32, FaceLoopKind, FaceLoopFault) {
    match run(doc).node_error(profile).map(|e| &e.kind) {
        Some(NodeErrorKind::FaceLoop(refusal)) => {
            (refusal.loop_, refusal.of, refusal.fault.clone())
        }
        other => panic!("a loop of the face refuses: {other:?}"),
    }
}

/// The refusal of a program at a door.
fn at_the_door(edit: Result<(ProfileDoc, RecipeNodeId), EditError>) -> ProgramRefusal {
    match edit {
        Err(EditError::ProfileProgramRefused { refusal, .. }) => *refusal,
        other => panic!("the door refuses the program: {other:?}"),
    }
}

fn door_fault(edit: Result<(ProfileDoc, RecipeNodeId), EditError>) -> (u32, FaceLoopFault) {
    match at_the_door(edit) {
        ProgramRefusal::FaceLoop(refusal) => (refusal.loop_, refusal.fault),
        other => panic!("a loop of the face refuses: {other:?}"),
    }
}

/// **The doors refuse a face's loop where there is no face for it, and a
/// hole of another body**: on a profile drawn on no frame, on a frame that
/// is no face's chart, in a path, and with its edge on a body that the
/// profile is not drawn on. Each names the loop.
#[test]
fn the_doors_refuse_a_loop_with_no_face() {
    let Piped {
        doc,
        pipe,
        bore,
        profile,
    } = piped();
    let on = |on| {
        let node = Node::Profile(ProfileProgram {
            loops: vec![circle([0.0; 2], len(2.0)).into(), OUTLINE],
            ids: Vec::new(),
            on,
        });
        let edit = DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        };
        (doc.apply(&edit, Tol::witness())).map(|done| (done.doc, done.record.minted.unwrap()))
    };
    assert_eq!(door_fault(on(None)), (1, FaceLoopFault::NotOnAFace));
    let frame = frame_on(
        &doc,
        &Operand::output(pipe, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let off = Some(DrawnOn {
        frame,
        faces: Vec::new(),
    });
    assert_eq!(door_fault(on(off)), (1, FaceLoopFault::NotOnAFace));

    let path = DocEdit::InsertNode {
        node: Box::new(Node::Path(ProfileProgram {
            loops: vec![OUTLINE],
            ids: Vec::new(),
            on: None,
        })),
        fresh: Vec::new(),
    };
    let path = (doc.apply(&path, Tol::witness())).map(|done| (done.doc, pipe));
    assert!(matches!(
        at_the_door(path),
        ProgramRefusal::NotAPath(PathFault::OfFace)
    ));

    let (doc, other) = cut(doc, pipe, pipe, slot((0.0, 0.55), (0.3, 0.5)));
    let elsewhere = vec![OUTLINE, hole(pipe, &bore[0])];
    let drawn = draw(&doc, other, &end_cap(&doc, pipe), elsewhere);
    assert_eq!(door_fault(drawn), (1, FaceLoopFault::OtherBody));
    // The frame taken from under a loop that stands refuses the same way.
    let free = DocEdit::SetDrawnOn {
        node: profile,
        on: None,
    };
    let free = (doc.apply(&free, Tol::witness())).map(|done| (done.doc, profile));
    assert_eq!(door_fault(free), (0, FaceLoopFault::NotOnAFace));
}

/// **A hole is refused where its edge picks out no one hole** (N5): an edge
/// of the outline, which names the outline as the loop to take; an edge of
/// another face; one cut so that part of it bounds another face; and one of
/// which nothing is left, or nothing is said, as any selection of it is.
#[test]
fn an_edge_that_picks_out_no_one_hole_refuses() {
    let doc = ProfileDoc::empty_derived("own-loop-holed", Tol::witness());
    let loops_of = vec![
        slot((0.0, 0.0), (4.0, 3.0)).into(),
        slot((0.0, 0.0), (2.0, 1.0)).into(),
    ];
    let (doc, plate) = extruded(doc, loops_of, len(1.0));
    let top = end_cap(&doc, plate);
    let base = run(&doc);
    let rings = loops(&base, plate, &top);
    let start = cap(&doc, plate, CapEnd::Start);
    let below = loops(&base, plate, &start)[1].1[0].clone();
    // The side of the hole at y = -0.5.
    let across = &rings[1].1[side_at(&base, plate, &rings[1].1, -0.5)];
    let drawn = |doc: &ProfileDoc, body, face: &StableName, edge: &StableName| {
        draw(doc, body, face, vec![OUTLINE, hole(body, edge)]).unwrap()
    };
    let refusal = |doc: &ProfileDoc, body, edge: &StableName| {
        let (doc, profile) = drawn(doc, body, &top, edge);
        refused(&doc, profile)
    };
    let hole_1 = |fault| (1, FaceLoopKind::Hole, fault);
    assert_eq!(
        refusal(&doc, plate, &rings[0].1[0]),
        hole_1(FaceLoopFault::OnTheOutline)
    );
    assert_eq!(
        refusal(&doc, plate, &below),
        hole_1(FaceLoopFault::NotOnTheFace)
    );

    // Cut in two through the hole, the plate's top is two faces, and the
    // side bounds both.
    let (parted, halves) = cut(doc.clone(), plate, plate, slot((0.0, 0.0), (0.4, 4.0)));
    let one = (table(&run(&parted), halves).iter())
        .map(|(name, _)| name.clone())
        .find(|name| name.kind == EntityKind::Face && name.path[0] == top.path[0])
        .unwrap();
    let (parted, profile) = drawn(&parted, halves, &one, across);
    assert_eq!(refused(&parted, profile), hole_1(FaceLoopFault::PartlyOff));

    let selection_refuses = |doc: &ProfileDoc, body, face: &StableName, edge: &StableName| {
        let (doc, profile) = drawn(doc, body, face, edge);
        let ev = run(&doc);
        let why = ev.node_error(profile).map(|e| &e.kind);
        assert!(
            matches!(why, Some(NodeErrorKind::SelectResolve { .. })),
            "{why:?}"
        );
    };
    // The strip that holds the side is cut away.
    let (gone, cleared) = cut(doc.clone(), plate, plate, slot((0.0, -0.5), (2.4, 0.4)));
    selection_refuses(&gone, cleared, &top, across);

    // A slab across the hole, flush with the top, parts it into two holes,
    // and the side that it crosses into a part in each. A union says of
    // neither part whose it was, so nothing is left of the side by its name.
    let (doc, rib) = extruded(doc, vec![slot((0.0, 0.0), (0.4, 1.6)).into()], len(0.7));
    let (doc, rib) = slid(doc, plate, rib, [0.0, 0.0, 0.3]);
    let members = Bodies::spelled(vec![plate.into(), rib.into()]);
    let (doc, both) = insert(doc, Node::Union { members });
    let ev = run(&doc);
    let read = doc.output(plate, 0).unwrap();
    let from = |name: &StableName| StableName {
        kind: name.kind,
        node: both,
        path: vec![RoleSeg::From {
            read,
            of: name.clone().into(),
        }],
    };
    let worn = from(&top);
    let (face, _) = (table(&ev, both).iter())
        .find(|(name, _)| {
            **name == worn
                || matches!(name.path.as_slice(), [RoleSeg::Merged(of)] if of.contains(&worn))
        })
        .unwrap();
    selection_refuses(&doc, both, face, &from(across));
}

/// The place in `ring` of the side that lies along x at `y`.
fn side_at(ev: &Evaluation<f64>, node: RecipeNodeId, ring: &[StableName], y: f64) -> usize {
    let at = |name: &StableName| {
        let Entry::Unique(EntityRef {
            key: EntityKey::Edge(edge),
            ..
        }) = table(ev, node).lookup(name).unwrap()
        else {
            panic!("one edge")
        };
        let whole = body(ev, node);
        let (a, b) = whole.edge_vertices(*edge).unwrap();
        [a, b].map(|v| topo::readback::vertex_point(whole, v).unwrap().y)
    };
    ring.iter()
        .position(|name| at(name).iter().all(|here| (here - y).abs() < 1e-9))
        .unwrap()
}

/// **An edge says which loop of the face a profile may take by it, and
/// whether the profile holds that loop** (`editor_core::eval::loop_at_edge`):
/// a loop is held by whichever of its edges, and as the face has it now,
/// where the edge that holds it has been cut since. An edge of another
/// face, or of another body, is none of the face's.
#[test]
fn an_edge_answers_the_loop_it_is_on_and_whether_it_is_held() {
    use editor_core::{LoopAtEdge, eval::loop_at_edge};
    let at = |doc: &ProfileDoc, profile: RecipeNodeId, body, edge: &StableName| {
        let Some(Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let edge = Operand::select(Operand::output(body, 0), vec![edge.clone()]);
        let found = loop_at_edge(doc, &run(doc), program, &edge).unwrap();
        if let LoopAtEdge::Free(FaceLoop::Hole { edge: by }) = &found {
            assert_eq!(*by, edge, "a hole is held by the edge asked");
        }
        found
    };
    let held = |loop_, of| LoopAtEdge::Held { loop_, of };
    let Piped {
        doc,
        pipe,
        bore,
        profile: both,
    } = piped();
    let cap = end_cap(&doc, pipe);
    let rims = loops(&run(&doc), pipe, &cap);
    let outer = &rims[0].1;
    assert_eq!((outer.len(), bore.len()), (2, 2), "each rim is two arcs");
    let (doc, empty) = draw(&doc, pipe, &cap, Vec::new()).unwrap();
    for edge in outer {
        assert_eq!(
            at(&doc, empty, pipe, edge),
            LoopAtEdge::Free(FaceLoop::Outline)
        );
        assert_eq!(at(&doc, both, pipe, edge), held(0, FaceLoopKind::Outline));
    }
    for edge in &bore {
        assert!(matches!(
            at(&doc, empty, pipe, edge),
            LoopAtEdge::Free(FaceLoop::Hole { .. })
        ));
        assert_eq!(at(&doc, both, pipe, edge), held(1, FaceLoopKind::Hole));
    }
    let start = self::cap(&doc, pipe, CapEnd::Start);
    for (_, rim) in loops(&run(&doc), pipe, &start) {
        assert_eq!(at(&doc, empty, pipe, &rim[0]), LoopAtEdge::NotOnTheFace);
    }

    // A keyway leaves neither arc of the bore its name, and the hole they
    // held is the one its new edges are on.
    let (doc, keyed) = cut(doc, pipe, pipe, slot((0.0, 0.55), (0.3, 0.5)));
    let taken = vec![hole(keyed, &bore[0]), OUTLINE];
    let (doc, profile) = draw(&doc, keyed, &cap, taken).unwrap();
    let now = loops(&run(&doc), keyed, &cap)[1].1.clone();
    assert!(now.len() > 2 && !now.contains(&bore[0]), "{now:?}");
    for edge in &now {
        assert_eq!(
            at(&doc, profile, keyed, edge),
            held(0, FaceLoopKind::Hole),
            "{edge:?}"
        );
        assert_eq!(at(&doc, empty, keyed, edge), LoopAtEdge::NotOnTheFace);
    }
}

/// **Outside an evaluation there is no body to read**: the program resolved
/// alone refuses, naming the loop, as a step that reads a trace does.
#[test]
fn a_faces_loop_resolves_only_in_an_evaluation() {
    let Piped { doc, profile, .. } = piped();
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let Err(ProgramResolveFault::FaceLoop(refusal)) = program.resolve(&doc.var_env::<f64>()) else {
        panic!("the loop is the body's")
    };
    assert_eq!(refusal.fault, FaceLoopFault::Unevaluated);
    assert_eq!((refusal.loop_, refusal.of), (0, FaceLoopKind::Outline));
    assert!(refusal.to_string().contains("loop 0 step 0"), "{refusal}");
}

/// **The document says and keeps the loops as it was given them**: saved
/// and opened again it is the same document, and it builds the same names
/// and the same solid.
#[test]
fn a_document_with_a_faces_loops_opens_as_it_was_saved() {
    let Piped { doc, profile, .. } = piped();
    let (doc, bend) = elbow(doc, profile, -FRAC_PI_2);
    let text = editor_core::persist::save(&doc, Tol::witness()).unwrap();
    let opened = editor_core::persist::load(&text, Tol::witness()).unwrap();
    assert_eq!(
        editor_core::persist::save(&opened, Tol::witness()).unwrap(),
        text
    );
    let (was, now) = (run(&doc), run(&opened));
    assert_eq!(names(&now, bend), names(&was, bend));
    assert_eq!(volume(&now, bend).to_bits(), volume(&was, bend).to_bits());
    let (ValuePayload::Body(a), ValuePayload::Body(b)) = (
        &was.usable(bend).unwrap().payload,
        &now.usable(bend).unwrap().payload,
    ) else {
        panic!("two bodies")
    };
    let points = |of: &topo::Body<f64>| -> Vec<[u64; 3]> {
        of.vertices()
            .map(|(v, _)| topo::readback::vertex_point(of, v).unwrap())
            .map(|p| [p.x, p.y, p.z].map(f64::to_bits))
            .collect()
    };
    assert_eq!(points(a.body()), points(b.body()));
}

/// **A kept step keeps what is named by it, and a dropped one takes it**:
/// a loop drawn beside a face's loop leaves a selection of a wall of the
/// face's standing, and the face's loop taken away reports the selection.
#[test]
fn a_selection_of_a_wall_stands_while_its_loop_does() {
    let Piped { doc, profile, .. } = piped();
    let (doc, swept) = raised(doc, profile, 0.5);
    let outline = step_of(&doc, profile, 0);
    let wall = names(&run(&doc), swept)
        .into_iter()
        .find(|name| {
            matches!(name.path.as_slice(), [RoleSeg::RimEdge(CapEnd::End, run)]
                if run.pieces()[0].step() == Some(outline))
        })
        .unwrap();
    let (doc, _) = insert(doc, Node::fillet(swept, len(0.05), vec![wall]));
    let write = |loops: Vec<Held>, ids: Vec<Vec<Option<StepId>>>| {
        let edit = DocEdit::SetProgram {
            node: profile,
            loops,
            ids,
            fresh: Vec::new(),
        };
        doc.apply(&edit, Tol::witness()).unwrap().maintenance
    };
    let took = |rows: &[editor_core::Maintenance]| -> Vec<Took> {
        rows.iter()
            .filter_map(|row| match row {
                editor_core::Maintenance::Strand { took, .. }
                | editor_core::Maintenance::StrandedSelection { took, .. } => Some(*took),
                _ => None,
            })
            .collect()
    };
    let bored = || circle([0.0; 2], len(0.3)).into();
    let kept = write(
        vec![OUTLINE, bored()],
        vec![vec![Some(outline)], vec![None]],
    );
    assert!(took(&kept).is_empty(), "{kept:?}");
    let dropped = write(vec![bored()], vec![vec![None]]);
    assert_eq!(took(&dropped), [Took::Step], "{dropped:?}");
}

/// **A kept result is not taken up where only the edges' names moved**: the
/// profile moved from one pipe to another of the same numbers, evaluated
/// over the run before it, is named as an evaluation from nothing names it.
#[test]
fn a_kept_result_is_renamed_with_the_edges_it_is_named_by() {
    let (doc, pipe) = a_pipe();
    let twin = |doc: ProfileDoc| {
        let [big, small, d] = ["R", "r", "d"].map(|name| {
            let id = doc.var_named(name).unwrap();
            Formula::var(id, editor_core::Dimension::Length)
        });
        let rings = vec![circle([0.0; 2], big).into(), circle([0.0; 2], small).into()];
        extruded(doc, rings, d)
    };
    let (doc, other) = twin(doc);
    let (doc, profile) = draw(&doc, pipe, &end_cap(&doc, pipe), vec![OUTLINE]).unwrap();
    let (doc, swept) = raised(doc, profile, 0.5);
    let was = run(&doc);
    let doc = moved_to(&doc, profile, other, &end_cap(&doc, other));
    let over = evaluate(
        &doc,
        Some(&was),
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let fresh = names(&run(&doc), swept);
    assert_ne!(fresh, names(&was, swept), "the edges have other names");
    assert_eq!(names(&over, swept), fresh);
}

/// **A side runs on its edge's own carrier**: where a slanted cut makes a
/// round rod's end an ellipse, the profile is the ellipse that the body
/// holds. On a rod whose rim is two arcs it is two arcs of it. No extrude
/// builds an ellipse arc's wall today, and it says so.
#[test]
fn an_ellipses_side_is_drawn_on_its_ellipse() {
    let doc = ProfileDoc::empty_derived("own-loop-ellipse", Tol::witness());
    let (doc, half) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![slot((0.5, 1.5), (1.0, 3.0)).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let turn = revolve_about(half, (0.0, 0.0), ang(FRAC_PI_2), ang(2.0 * PI));
    let (doc, turned) = insert(doc, turn);
    let (doc, drawn) = extruded(doc, vec![circle([0.0; 2], len(1.0)).into()], len(3.0));
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    // Each rod is cut half way up, half a radian off square.
    let ended = |doc: ProfileDoc, rod: Operand, lean: f64, up: [f64; 3]| {
        let big = slot((0.0, 0.0), (6.0, 6.0));
        let (doc, slab) = extruded(doc, vec![big.into()], len(3.0));
        let tilt = editor_core::rotate_then_translate([1.0, 0.0, 0.0], lean, up, band).unwrap();
        let (doc, slab) = against(doc, rod.clone(), slab, &tilt);
        let from = BodyRead::plain(rod);
        let tool = slab.into();
        let (doc, cut) = insert(doc, Node::Subtract { from, tool });
        let ev = run(&doc);
        let end = (editor_core::all_faces(&ev, cut).into_iter())
            .find(|face| {
                editor_core::face_carrier_kind(&ev, cut, face) == Ok(geom::SurfaceKind::Plane)
                    && loops(&ev, cut, face)[0].1.iter().all(|edge| {
                        editor_core::edge_carrier_kind(&ev, cut, edge)
                            == Ok(geom::CurveKind::Ellipse)
                    })
            })
            .unwrap();
        let sides = loops(&ev, cut, &end)[0].1.len();
        let (doc, profile) = draw(&doc, cut, &end, vec![OUTLINE]).unwrap();
        (doc, profile, sides)
    };
    let turned = Operand::output(turned, 0);
    let (doc, whole, one) = ended(doc, turned, 0.5 - FRAC_PI_2, [0.0, 1.5, 0.0]);
    let (doc, parts, two) = ended(doc, Operand::output(drawn, 0), 0.5, [0.0, 0.0, 1.5]);
    assert_eq!((one, two), (1, 2));
    let ev = run(&doc);
    for (profile, sides) in [(whole, 1), (parts, 2)] {
        if let Some(error) = ev.node_error(profile) {
            panic!("refused: {}", error.kind);
        }
        let ValuePayload::Profile(drawn) = &ev.usable(profile).unwrap().payload else {
            panic!("a profile")
        };
        let of = drawn.validated.loops().next().unwrap().segments();
        assert_eq!(of.len(), sides);
        for segment in of {
            assert!(matches!(segment.kind, profile::SegmentKind::Ellipse { .. }));
        }
        let (doc, solid) = raised(doc.clone(), profile, 0.5);
        let refusal = run(&doc).node_error(solid).unwrap().kind.to_string();
        assert!(refusal.contains("is an ellipse arc"), "{refusal}");
    }
}

/// **A part's face lends its loops where a copy of the part stands**, and
/// what is swept from one cites its edges as the copy's (N1), so that an
/// operation put in after the copy, which marks them, renames no wall.
#[test]
fn a_placed_parts_face_lends_its_loops_as_the_copys() {
    let mut store = PartStore::new();
    let (part, pipe) = a_pipe();
    let cap = end_cap(&part, pipe);
    let bore = loops(&run(&part), pipe, &cap)[1].1.clone();
    let part = store.insert(place(part, pipe).0, Tol::witness());
    let host = ProfileDoc::empty_derived("own-loop-host", Tol::witness());
    let (host, copy) = insert(host, crate::fixture::mated_instance(part));
    let opts = with_resolver(store);
    let marked = |name: StableName| StableName {
        kind: name.kind,
        node: copy,
        path: vec![RoleSeg::OfPart(name.into())],
    };
    let (cap, bore) = (marked(cap), marked(bore[0].clone()));
    let held = vec![OUTLINE, hole(copy, &bore)];
    let (body, cancel) = (
        BodyRead::plain(Operand::output(copy, 0)),
        CancelToken::new(),
    );
    let on = OnFace::nearest();
    let tol = Tol::witness();
    let drawn = editor_core::draw_on_face(&host, body, cap, held, on, &opts, &cancel, tol).unwrap();
    let (doc, swept) = raised(drawn.doc, drawn.profile, 0.5);
    let ev: Evaluation<f64> = evaluate(&doc, None, &cancel, &opts, tol);
    near(
        volume(&ev, swept),
        PI * 0.64 * 0.5,
        "the copy's cap, raised",
    );
    let sides = walls(&ev, swept);
    assert_eq!(sides.len(), 4, "{sides:?}");
    for edge in sides.iter().flat_map(|(_, edges)| edges) {
        assert_eq!(edge.node, copy);
        assert!(
            matches!(edge.path.as_slice(), [RoleSeg::OfPart(_)]),
            "{edge:?}"
        );
    }
}
