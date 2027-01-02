//! **A document's sweep along a screw** (`crates/sweep/README.md`
//! `[sweep.screw]`): the axis, the climb whose sign is the hand, the
//! turns, and how the section stands to the axis. The rows hold that each
//! stance builds what it says; that every number of the node is in its
//! key, so an edit over a prior run builds what a fresh run does; that
//! no name holds the hand, and a turn only beside a side along the axis;
//! and what each refusal says.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

use editor_core::{
    AuthoredNode, CancelToken, CapEnd, DocEdit, EditError, EvalOptions, Evaluation, Formula,
    LineMove, LoopProgram, MeridianEnd, Node, NodeErrorKind, Operand, OperandSlot, PieceRole,
    Pose2Def, ProfileDoc, ProfileEdgeRef, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId,
    RoleSeg, ScrewExtent, ScrewStance, SketchAxis, SlotId, SlotValue, StableName, StepArg,
    SweepMotion, ValuePayload, load, save, test_support::evaluate,
};
use geom_core::{Dual64, Interval, Tol};
use sweep::ScrewSweepError;

use crate::fixture::{self, ang, insert, len, len2, scl, step};

/// The pitch of an M6 x 1 thread, its major radius and its depth.
const P: f64 = 1.0e-3;
const R: f64 = 3.0e-3;
const DEPTH: f64 = 0.541_265_877e-3;

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("a_document_sweeps_along_a_screw", Tol::witness())
}

fn program(points: &[(f64, f64)], closed: bool) -> ProfileProgram<Formula> {
    let mut steps = vec![ProgramStep::Start(len2([points[0].0, points[0].1]))];
    for &(x, y) in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]))));
    }
    if closed {
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    }
    ProfileProgram {
        loops: vec![LoopProgram::Chain(steps).into()],
        ids: Vec::new(),
        on: None,
    }
}

/// The section's own y axis, slid along x by `x`.
fn upright(x: f64) -> Pose2Def<Formula> {
    let still = Formula::zero(editor_core::Dimension::Angle);
    Pose2Def::moved(SketchAxis::Y, [len(x), len(0.0)], still)
}

fn screw(
    section: RecipeNodeId,
    stance: ScrewStance<Operand, Formula>,
    climb: f64,
    turns: f64,
) -> AuthoredNode {
    Node::Sweep {
        section: section.into(),
        motion: SweepMotion::Screw {
            stance,
            climb: len(climb),
            extent: ScrewExtent::Turns(scl(turns)),
        },
    }
}

/// A document, its section and its screw.
struct Swept {
    doc: ProfileDoc,
    section: RecipeNodeId,
    screw: RecipeNodeId,
}

/// Square wire of a millimetre, its middle five from the axis, two climbed
/// a turn: a face of it is turned to the axis all the way up.
fn spring(climb: f64, turns: f64) -> Swept {
    let (a, b, h) = (4.5e-3, 5.5e-3, 0.5e-3);
    let square = program(&[(a, -h), (b, -h), (b, h), (a, h)], true);
    let (doc, section) = insert(empty(), Node::Profile(square));
    let axis = upright(0.0).into();
    let (doc, screw) = insert(
        doc,
        screw(section, ScrewStance::Beside { axis }, climb, turns),
    );
    Swept {
        doc,
        section,
        screw,
    }
}

/// The corners of one climb of an M6 x 1 thread.
fn m6() -> [(f64, f64); 5] {
    let low = R - DEPTH;
    [
        (R, 0.0),
        (R, 0.125 * P),
        (low, 0.4375 * P),
        (low, 0.6875 * P),
        (R, P),
    ]
}

/// An M6 x 1 rod, a millimetre a turn.
fn rod(turns: f64) -> Swept {
    let (doc, section) = insert(empty(), Node::Path(program(&m6(), false)));
    let axis = upright(0.0).into();
    let (doc, screw) = insert(doc, screw(section, ScrewStance::Around { axis }, P, turns));
    Swept {
        doc,
        section,
        screw,
    }
}

/// What one climb of [`rod`] holds.
fn rod_climb() -> f64 {
    let low = R - DEPTH;
    let flank = PI * 0.3125 * (R * R + R * low + low * low) / 3.0;
    P * (PI * (0.125 * R * R + 0.25 * low * low) + 2.0 * flank)
}

/// A square bar of eight millimetres, twisted about an axis across it at
/// `at`, eighty climbed a turn.
fn bar(at: [f64; 2], turns: f64) -> Swept {
    let a = 4.0e-3;
    let square = program(&[(-a, -a), (a, -a), (a, a), (-a, a)], true);
    let (doc, section) = insert(empty(), Node::Profile(square));
    let stance = ScrewStance::Across { at: len2(at) };
    let (doc, screw) = insert(doc, screw(section, stance, 0.08, turns));
    Swept {
        doc,
        section,
        screw,
    }
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

fn body(ev: &Evaluation<f64>, node: RecipeNodeId) -> topo::Body<f64> {
    if let Some(e) = fixture::own_failure(ev, node) {
        panic!("the screw builds: {e}");
    }
    crate::corpus::body_of(ev, node)
}

/// `node`'s volume is `want`. A wall is a fit within ε of its screw, so
/// the body's volume is within its area times that.
fn holds(what: &str, ev: &Evaluation<f64>, node: RecipeNodeId, want: f64) {
    let tol = Tol::witness();
    let body = topo::test_support::finished(what, body(ev, node), tol);
    let m = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    let slack = m.volume_pad + tol.eps() * m.surface_area + 1e-9 * want;
    assert!(
        (m.volume - want).abs() <= slack,
        "{what}: {} for {want}, {slack} allowed",
        m.volume
    );
}

/// The refusal of the screw at `node`.
fn refused(doc: &ProfileDoc, node: RecipeNodeId) -> (ScrewSweepError, String) {
    refused_in(doc, &eval(doc), node)
}

/// [`refused`] in a run already made.
fn refused_in(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
) -> (ScrewSweepError, String) {
    let e = fixture::own_failure(ev, node).expect("the screw refuses");
    let NodeErrorKind::ScrewSweep(refusal) = &e.kind else {
        panic!("a screw's own refusal: {e}");
    };
    (refusal.source.clone(), e.spoken(doc, ev).to_string())
}

fn set(doc: &ProfileDoc, node: RecipeNodeId, slot: SlotId, value: Formula) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node,
        slot,
        value: SlotValue::Formula(value),
        fresh: Vec::new(),
    };
    step(doc.clone(), edit).0
}

/// The names of `node`'s table.
fn names(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeSet<StableName> {
    fixture::table(ev, node)
        .iter()
        .map(|(n, _)| n.clone())
        .collect()
}

/// The leg that step `at` of the section draws.
fn piece(s: &Swept, at: usize) -> ProfileEdgeRef {
    let Some(Node::Profile(p) | Node::Path(p)) = s.doc.node(s.section) else {
        panic!("a section");
    };
    ProfileEdgeRef::Piece {
        step: p.ids[0][at],
        role: PieceRole::Leg,
        member: Vec::new(),
    }
}

/// Where the vertices of the entity `name` names stand, as each one's
/// distance from the y axis and its height along it, to the micrometre.
fn stands(ev: &Evaluation<f64>, node: RecipeNodeId, name: &StableName) -> BTreeSet<(i64, i64)> {
    let body = body(ev, node);
    let table = fixture::table(ev, node);
    let at = |v| {
        let p = topo::readback::vertex_point(&body, v).expect("a live vertex");
        let to = |x: f64| (x * 1e6).round() as i64;
        (to(p.x.hypot(p.z)), to(p.y))
    };
    match fixture::key_of(table, "a screw's name", name) {
        editor_core::names::EntityKey::Vertex(v) => BTreeSet::from([at(v)]),
        editor_core::names::EntityKey::Face(f) => fixture::face_vertices(&body, f)
            .into_iter()
            .map(at)
            .collect(),
        editor_core::names::EntityKey::Body => panic!("a body has no place"),
        editor_core::names::EntityKey::Edge(e) => {
            let edge = body.get_edge(e).expect("a live edge");
            [edge.he_plus, edge.he_minus]
                .into_iter()
                .map(|he| at(body.get_half_edge(he).expect("a live half-edge").start))
                .collect()
        }
    }
}

/// **The spring whose wire keeps a face to its axis**: every corner of the
/// square stays at its own distance from the axis from one end to the
/// other, and the volume is Pappus's.
#[test]
fn a_square_wire_spring_keeps_a_face_to_its_axis() {
    let (climb, turns) = (2.0 * P, 1.25);
    let s = spring(climb, turns);
    let ev = eval(&s.doc);
    holds("spring", &ev, s.screw, P * P * TAU * 5.0e-3 * turns);
    // Step 2 draws the outer side and step 4 the inner.
    for (at, radius) in [(2, 5_500), (4, 4_500)] {
        let wall = fixture::fname(s.screw, RoleSeg::Lateral(piece(&s, at).into()));
        let held = stands(&ev, s.screw, &wall);
        assert!(
            held.iter().all(|&(r, _)| r == radius),
            "step {at}'s wall is at {radius} all the way: {held:?}"
        );
        let heights: BTreeSet<i64> = held.iter().map(|&(_, y)| y).collect();
        // Each corner is on a side along the axis, so its edge is cut a
        // part of a turn up and every half turn on.
        let first = (2.0e3 * sweep::ScrewSeam::FIRST_CUT).round() as i64;
        let want = BTreeSet::from([0, first, first + 1_000, 2_500]);
        assert_eq!(heights, want, "from end to end");
    }
}

/// **A threaded rod**, from one climb of its outline, by Pappus; and the
/// left-handed one, which is as large.
#[test]
fn an_outline_closes_about_its_axis_into_a_threaded_rod() {
    let climb = rod_climb();
    let right = rod(1.5);
    holds("right", &eval(&right.doc), right.screw, 1.5 * climb);

    // A left-handed thread climbs down its outline: the end is one climb
    // from the start against the axis.
    let down = m6().map(|(r, y)| (r, -y));
    let (doc, section) = insert(empty(), Node::Path(program(&down, false)));
    let axis = upright(0.0).into();
    let around = ScrewStance::Around { axis };
    let (doc, left) = insert(doc, screw(section, around, -P, 1.5));
    holds("left", &eval(&doc), left, 1.5 * climb);
}

/// **A disc about the thread's own axis cuts it square**: a rod of a turn
/// and a half, less all past nine tenths of a turn, is that much of it.
#[test]
fn a_disc_square_to_its_axis_cuts_a_rod() {
    let whole = rod(1.5);
    let (h, far, wide) = (0.9 * P, 2.0 * P, 4.0e-3);
    let half = program(&[(0.0, h), (wide, h), (wide, far), (0.0, far)], true);
    let (doc, profile) = insert(whole.doc, Node::Profile(half));
    let (doc, disc) = insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: upright(0.0).into(),
            angle: ang(TAU),
        },
    );
    let (doc, thread) = fixture::place(doc, whole.screw);
    let (doc, disc) = fixture::place(doc, disc);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: thread.into(),
            tool: disc.into(),
        },
    );
    holds("cut", &eval(&doc), cut, 0.9 * rod_climb());
}

/// **A family of screws or of revolves is read whole**, by its node or by
/// its body's port: each defines an axis and a space beside its body, and
/// a read of one of those finds no names there.
#[test]
fn a_family_of_screws_is_read_whole() {
    let families = [("screw", true), ("revolve", false)];
    for (what, screws) in families {
        let s = spring(2.0 * P, 0.25);
        let (doc, k) = crate::g_index_families::index(s.doc, "k", Formula::count(2));
        let k = Formula::var(k, editor_core::Dimension::Count);
        let k = Formula::count_to_scalar(k).unwrap();
        let grown = |base: Formula, by: Formula| {
            Formula::add(base, Formula::mul(k.clone(), by).unwrap()).unwrap()
        };
        let axis = || upright(0.0).into();
        let node = if screws {
            Node::Sweep {
                section: s.section.into(),
                motion: SweepMotion::Screw {
                    stance: ScrewStance::Beside { axis: axis() },
                    climb: grown(len(2.0 * P), len(P)),
                    extent: ScrewExtent::Turns(scl(0.25)),
                },
            }
        } else {
            Node::Revolve {
                profile: s.section.into(),
                axis: axis(),
                angle: grown(ang(PI / 2.0), ang(0.1)),
            }
        };
        let (doc, family) = insert(doc, node);
        let doc = fixture::yielded(doc, family);
        let ev = eval(&doc);

        let outputs = doc.outputs(family);
        assert_eq!(outputs.len(), 3, "{what}: a body, an axis and a space");
        assert_eq!(ev.named_outputs(family), [outputs[0]], "{what}");
        let faces = editor_core::all_faces(&ev, family);
        assert_eq!(faces.len(), 2 * 6, "{what}: two bodies of six faces");
        assert_eq!(editor_core::all_faces(&ev, outputs[0]), faces, "{what}");
        for beside in &outputs[1..] {
            assert!(editor_core::all_faces(&ev, *beside).is_empty(), "{what}");
            let refused = ev.family_bodies(*beside).expect("a family's variable");
            let Err(NodeErrorKind::WrongOperand {
                expected, found, ..
            }) = refused
            else {
                panic!("{what}: {:?}", refused.map(|_| ()));
            };
            assert_eq!((expected, found), ("body", "family"), "{what}");
        }

        // A name of it is resolved, and one that is gone is offered others
        // and repaired.
        let resolved = |doc: &ProfileDoc, name| {
            let ev = eval(doc);
            let ctx = editor_core::RunCtx { doc, eval: &ev };
            editor_core::resolve(ctx, outputs[0], name).expect("a read of bodies")
        };
        let held = &faces[0];
        let mut lost = held.clone();
        lost.path.push(RoleSeg::SubArc(7));
        let found = resolved(&doc, held);
        assert!(
            matches!(found, editor_core::Resolution::Resolved(_)),
            "{what}: {found:?}"
        );
        let found = resolved(&doc, &lost);
        assert!(
            matches!(found, editor_core::Resolution::Failed(_)),
            "{what}: {found:?}"
        );
        let offers = editor_core::resolve::rebind_suggestions(&ev, &lost);
        assert!(offers.is_empty(), "{what}: none is made of it: {offers:?}");
        // An end of the first member, by the name a read of that member
        // calls it.
        let end = |name: &StableName| match name.path.as_slice() {
            [RoleSeg::Member { of, .. }]
                if matches!(
                    of.path[..],
                    [RoleSeg::Cap(CapEnd::Start, _) | RoleSeg::RevolveCap(MeridianEnd::Start, _)]
                ) =>
            {
                Some(StableName::clone(of))
            }
            _ => None,
        };
        let cap = faces.iter().find_map(end).expect("a member's end");
        let mut lost = cap.clone();
        lost.path.push(RoleSeg::SubArc(7));
        let face = |name: &StableName| {
            let member = editor_core::BodyRead::member(outputs[0], &[0]);
            Operand::select(member, vec![name.clone()])
        };
        let primitive = editor_core::MeasurePrimitive::Distance {
            a: face(&cap),
            b: face(&lost),
        };
        let (doc, measure) = insert(doc.clone(), Node::Measure { primitive });
        let ev = eval(&doc);
        assert!(ev.value(measure).is_none(), "{what}: a name that is gone");
        let repair = DocEdit::Rebind {
            body: Some(outputs[0]),
            from: lost,
            to: cap,
        };
        let repaired = doc.apply(&repair, Tol::witness()).expect("a repair").doc;
        let read = eval(&repaired).usable(measure).map(|v| v.payload.clone());
        assert!(
            matches!(read, Ok(ValuePayload::Measure { value, .. }) if value.abs() < 1e-12),
            "{what}: a face is at itself: {:?}",
            read.map(|p| p.kind_name())
        );
    }
}

/// **A square that turns as it goes along a straight line**: the same
/// square at every height, as large as the straight bar.
#[test]
fn a_bar_twists_about_an_axis_across_its_section() {
    let s = bar([1.0e-3, 0.5e-3], 0.25);
    holds("bar", &eval(&s.doc), s.screw, 64.0e-6 * 0.02);
}

/// The line that `node`'s second output is, as a point on it and its
/// direction.
fn axis_output(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
) -> (geom_core::Point3<f64>, geom_core::Vec3<f64>) {
    let var = doc.output(node, 1).expect("a second output");
    let read = editor_core::eval::bound_pose(doc, ev, OperandSlot::Axis, var, Tol::witness());
    let Ok(editor_core::pose::PoseValue::Axis(line)) = read else {
        panic!("an axis, not {read:?}");
    };
    (line.foot(), line.dir().get())
}

/// **A screw defines its axis beside its body**, in every stance and of
/// either hand: each corner of the section stands as far from that line at
/// one end of the body as at the other, and has risen along it by the
/// climb times the turns.
#[test]
fn a_screws_second_output_is_the_line_it_turns_about() {
    let leaning = |s: &Swept| {
        let mut doc = s.doc.clone();
        for (at, value) in [
            (LineMove::SlideX, len(0.2e-3)),
            (LineMove::SlideY, len(0.1e-3)),
            (LineMove::Spin, ang(0.1)),
        ] {
            doc = set(&doc, s.screw, SlotId::AxisLine(at), value);
        }
        (doc, s.screw)
    };
    let plain = |s: Swept| (s.doc, s.screw);
    let down = m6().map(|(r, y)| (r / P, -y / P));
    let (drawn, (_, about_a_leg)) = about_a_drawn_leg();
    for (what, (doc, at), rise) in [
        ("spring", leaning(&spring(2.0 * P, 0.25)), 0.5 * P),
        ("left spring", leaning(&spring(-2.0 * P, 0.25)), 0.5 * P),
        ("rod", plain(rod(1.25)), 1.25 * P),
        ("left rod", around(&down, -1.0), 0.25 * P),
        ("bar", plain(bar([1.0e-3, 0.5e-3], 0.1)), 0.008),
        ("about a leg", (drawn, about_a_leg), 0.5 * P),
    ] {
        let ports = doc.signature(at).expect("live");
        assert_eq!(
            ports.iter().map(|p| p.0).collect::<Vec<_>>(),
            ["body", "axis", "space"]
        );
        let ev = eval(&doc);
        let (foot, dir) = axis_output(&doc, &ev, at);
        let (body, table) = (body(&ev, at), fixture::table(&ev, at));
        let mut corners: BTreeMap<_, BTreeMap<CapEnd, geom_core::Vec3<f64>>> = BTreeMap::new();
        for (name, _) in table.iter() {
            let [RoleSeg::CapVertex(end, corner)] = name.path.as_slice() else {
                continue;
            };
            let editor_core::names::EntityKey::Vertex(v) =
                fixture::key_of(table, "a screw's corner", name)
            else {
                panic!("a vertex");
            };
            let p = topo::readback::vertex_point(&body, v).expect("a live vertex");
            corners
                .entry(corner.clone())
                .or_default()
                .insert(*end, p - foot);
        }
        assert!(corners.len() >= 2, "{what}: its corners");
        for (corner, ends) in corners {
            let (low, high) = (ends[&CapEnd::Start], ends[&CapEnd::End]);
            let slack = 1e-6 * rise;
            let climbed = (high - low).dot(dir);
            assert!(
                (climbed - rise).abs() <= slack,
                "{what}: {corner:?} rose {climbed}"
            );
            let (r0, r1) = (low.cross(dir).norm(), high.cross(dir).norm());
            assert!(
                (r0 - r1).abs() <= slack,
                "{what}: {corner:?} from {r0} to {r1}"
            );
        }
    }
}

/// **A section drawn on a frame turns about an axis in that frame**: with
/// the frame turned and moved, each corner of each end is as far from the
/// screw's axis output as it was drawn from the axis.
#[test]
fn a_screw_of_a_section_on_a_frame_turns_about_an_axis_in_it() {
    use editor_core::{Coord, DrawnOn, MeasurePrimitive, Placed, TargetAxis, VarId};
    let drawn = [
        (4.5e-3, -5e-4),
        (5.5e-3, -5e-4),
        (5.5e-3, 5e-4),
        (4.5e-3, 5e-4),
    ];
    let moves = vec![
        (Coord::slide(TargetAxis::X), len(0.31)),
        (Coord::slide(TargetAxis::Y), len(-0.17)),
        (Coord::spin(TargetAxis::X), ang(0.7)),
        (Coord::spin(TargetAxis::Z), ang(-0.4)),
    ];
    let world = empty();
    let placed = Placed::of(&world, Vec::new(), moves).bundle();
    let (doc, datum) = insert(world, Node::datum(Operand::Var(VarId::WORLD), placed));
    let mut wire = program(&drawn, true);
    wire.on = Some(DrawnOn {
        frame: Operand::output(datum, 0),
        faces: Vec::new(),
    });
    let (doc, section) = insert(doc, Node::Profile(wire));
    let at = [1.0e-3, 2.0e-3];
    let beside = ScrewStance::Beside {
        axis: upright(0.3e-3).into(),
    };
    let across = ScrewStance::Across { at: len2(at) };
    let from_line = drawn.map(|(x, _)| x - 0.3e-3);
    let from_point = drawn.map(|(x, y)| f64::hypot(x - at[0], y - at[1]));
    for (what, stance, climb, far) in [
        ("beside", beside, 2.0 * P, from_line),
        ("across", across, 0.08, from_point),
    ] {
        let (doc, at) = insert(doc.clone(), screw(section, stance, climb, 0.3));
        let corners = names(&eval(&doc), at);
        let corners = corners
            .iter()
            .filter(|n| matches!(n.path.as_slice(), [RoleSeg::CapVertex(..)]));
        let (mut doc, mut measures) = (doc, Vec::new());
        for corner in corners {
            let primitive = MeasurePrimitive::Distance {
                a: Operand::output(at, 1),
                b: Operand::select(Operand::output(at, 0), vec![corner.clone()]),
            };
            let (next, measure) = insert(doc, Node::Measure { primitive });
            doc = next;
            measures.push(measure);
        }
        let ev = eval(&doc);
        let mut got: Vec<f64> = measures
            .into_iter()
            .map(|m| match ev.usable(m).map(|v| &v.payload) {
                Ok(ValuePayload::Measure { value, .. }) => *value,
                other => panic!("{what}: {:?}", other.map(|p| p.kind_name())),
            })
            .collect();
        let mut want: Vec<f64> = far.into_iter().flat_map(|d| [d, d]).collect();
        got.sort_by(f64::total_cmp);
        want.sort_by(f64::total_cmp);
        assert_eq!(got.len(), want.len(), "{what}");
        for (got, want) in got.iter().zip(&want) {
            assert!((got - want).abs() < 1e-9, "{what}: {got} for {want}");
        }
    }
}

/// **A screw's walls are about its axis output, and nothing else of it
/// is**: not its caps, its edges or its corners, nor a wall of the same
/// name that is inside a part, nor one that an extrude or a path sweeps.
/// `a_screws_second_output_is_the_line_it_turns_about` holds the walls'
/// corners to that line.
#[test]
fn only_a_screws_walls_are_read_about_its_axis() {
    use editor_core::coincide::{Construction, Map, Origin, axis_of};
    let circle = LoopProgram::Circle {
        centre: len2([5.0e-3, 0.0]),
        radius: len(0.5e-3),
    };
    let round = ProfileProgram {
        loops: vec![circle.into()],
        ids: Vec::new(),
        on: None,
    };
    let (doc, disc) = insert(empty(), Node::Profile(round));
    let beside = || ScrewStance::Beside {
        axis: upright(0.0).into(),
    };
    let (doc, wire) = insert(doc, screw(disc, beside(), 2.0 * P, 0.25));
    let (doc, straight) = insert(
        doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(P),
            slide: editor_core::straight(),
        },
    );
    let (doc, way) = insert(doc, Node::Path(program(&[(0.0, 0.0), (0.02, 0.0)], false)));
    let (doc, along) = insert(
        doc,
        Node::Sweep {
            section: disc.into(),
            motion: SweepMotion::Path {
                path: way.into(),
                heading: ang(0.0),
            },
        },
    );
    let rod = rod(1.25);
    let bar = bar([1.0e-3, 0.5e-3], 0.1);
    for (what, doc, at, walls) in [
        ("rod", &rod.doc, rod.screw, 4),
        ("bar", &bar.doc, bar.screw, 4),
        ("round wire", &doc, wire, 2),
        ("extrude", &doc, straight, 0),
        ("path", &doc, along, 0),
    ] {
        let held = names(&eval(doc), at);
        assert!(!held.is_empty(), "{what}");
        let about = |name: &StableName| {
            let cell = Construction {
                origin: Origin::Minted(name.clone()),
                maps: Vec::new(),
            };
            match axis_of(doc, &cell).origin {
                Origin::Pose(axis, None) => {
                    assert_eq!(Some(axis), doc.output(at, 1), "{what}: {name:?}");
                    true
                }
                _ => false,
            }
        };
        let read: Vec<_> = held.iter().filter(|name| about(name)).collect();
        assert_eq!(read.len(), walls, "{what}: {read:?}");
        for name in read {
            let wall = matches!(name.path.as_slice(), [RoleSeg::Lateral(_)]);
            assert!(wall && name.kind == editor_core::EntityKind::Face);
        }
    }

    let mut store = fixture::resolver::PartStore::new();
    let (part, _) = store.insert_part((rod.doc.clone(), rod.screw), Tol::witness());
    let world = Operand::Var(editor_core::VarId::WORLD);
    let instance = Node::instantiate_part(part, world, editor_core::stand().bundle());
    let (host, instance) = insert(rod.doc.clone(), instance);
    let wall = fixture::fname(rod.screw, RoleSeg::Lateral(piece(&rod, 1).into()));
    let read = |maps: Vec<Map>| {
        let origin = Origin::Minted(wall.clone());
        axis_of(&host, &Construction { origin, maps }).origin
    };
    assert!(matches!(read(Vec::new()), Origin::Pose(..)));
    let inside = read(vec![Map::World(instance)]);
    assert_eq!(inside, Origin::Minted(wall.clone()), "the part's own wall");
}

/// **A file from when a screw had no axis output says that it is older**,
/// and to make it again.
#[test]
fn a_file_of_a_screw_without_its_axis_is_told_to_be_made_again() {
    let s = spring(2.0 * P, 0.25);
    let text = save(&s.doc, Tol::witness()).expect("it saves");
    let [axis, space] = [1, 2].map(|port| s.doc.output(s.screw, port).expect("a port").to_string());
    let old = crate::wire::doctored(&text, |wire| {
        let vars = wire["snapshot"]["vars"].as_object_mut().expect("rows");
        let of = |id: &str| {
            let row = |(key, _): &(&String, _)| id.contains(key.as_str());
            vars.iter().find(row).expect("a row").0.clone()
        };
        let (axis, space) = (of(&axis), of(&space));
        vars.remove(&axis);
        vars[&space]["def"]["Output"]["port"] = 1.into();
    });
    let refused = load(&old, Tol::witness()).expect_err("it is older");
    let said = refused.to_string();
    assert!(said.contains("had other ports"), "{said}");
    assert!(said.contains("regenerate the file"), "{said}");
}

/// **A mate reads a screw's axis by name**: a disc drawn seven
/// millimetres from the rod and mated onto the rod's axis cuts it as one
/// drawn about it does, and the rod's wall and the disc's are about one
/// axis by that mate. A sweep along a path defines no axis, and a mate that
/// reads its second output for one is refused.
#[test]
fn a_disc_is_mated_onto_a_rods_axis() {
    use editor_core::{Coord, NamedCell, NamedCoincidence, Proof};
    let whole = rod(1.5);
    let (h, far, near, wide) = (0.9 * P, 2.0 * P, 7.0e-3, 11.0e-3);
    let half = program(&[(near, h), (wide, h), (wide, far), (near, far)], true);
    let (doc, profile) = insert(whole.doc.clone(), Node::Profile(half));
    let (doc, disc) = insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: upright(near).into(),
            angle: ang(TAU),
        },
    );
    let onto = |doc: &ProfileDoc, body: RecipeNodeId| {
        let space = doc
            .operand_space(&Operand::output(body, 0))
            .expect("a space");
        let placed = editor_core::Placed {
            mates: vec![fixture::same(
                Operand::output(disc, 1),
                Operand::output(body, 1),
            )],
            values: vec![
                (Coord::SLIDE, Formula::zero(editor_core::Dimension::Length)),
                (Coord::SPIN, Formula::zero(editor_core::Dimension::Angle)),
            ],
        };
        Node::place(
            editor_core::BodyRead::plain(Operand::output(disc, 0)),
            Operand::Var(space),
            placed.bundle(),
        )
    };
    let copy_of = onto(&doc, whole.screw);
    let (doc, copy) = insert(doc, copy_of);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: Operand::output(whole.screw, 0).into(),
            tool: Operand::output(copy, 0).into(),
        },
    );
    holds("cut", &eval(&doc), cut, 0.9 * rod_climb());

    let Some(Node::Profile(drawn)) = doc.node(profile) else {
        panic!("a profile");
    };
    let outer = ProfileEdgeRef::Piece {
        step: drawn.ids[0][2],
        role: PieceRole::Leg,
        member: Vec::new(),
    };
    let row = |wall: usize| NamedCoincidence {
        cells: vec![
            NamedCell::Entity {
                input: fixture::out(&doc, whole.screw),
                name: fixture::fname(whole.screw, RoleSeg::Lateral(piece(&whole, wall).into())),
            },
            NamedCell::Entity {
                input: fixture::out(&doc, copy),
                name: fixture::fname(disc, RoleSeg::Band(outer.clone().into())),
            },
        ],
        origin: editor_core::RowOrigin::Node,
        relation: topo::Relation::Coaxial,
        site: topo::DecisionSite::CarrierLadder,
        margin: geom_core::MarginDiag::value(0.0),
        discharge: topo::Discharge::Numeric,
    };
    for proof in crate::coincidence_door::proofs(&doc, cut, &[1, 2, 3, 4].map(row)) {
        assert!(matches!(proof, Proof::Structural(_)), "{proof:?}");
    }

    let wire = program(&[(-1.0e-3, 0.0), (1.0e-3, 0.0), (0.0, 1.0e-3)], true);
    let (doc, wire) = insert(doc, Node::Profile(wire));
    let (doc, path) = insert(doc, Node::Path(program(&[(0.0, 0.0), (0.02, 0.0)], false)));
    let (doc, swept) = insert(
        doc,
        Node::Sweep {
            section: wire.into(),
            motion: SweepMotion::Path {
                path: path.into(),
                heading: ang(0.0),
            },
        },
    );
    let edit = DocEdit::InsertNode {
        node: Box::new(onto(&doc, swept)),
        fresh: Vec::new(),
    };
    let refused = doc
        .apply(&edit, Tol::witness())
        .expect_err("it has no axis");
    assert!(refused.to_string().contains("axis"), "{refused}");
}

/// **A screw written by its length is that long whatever it climbs**; the
/// form that was written is the one kept, and is in the key. A length that
/// is not positive refuses in its own words. The wires turn little, since
/// each number needs a body of its own, and stand well out from the axis:
/// a section drawn in the axis's plane is thin across a steep screw.
#[test]
fn a_screw_is_written_by_its_length_along_the_axis() {
    let (a, b, h) = (14.0e-3, 16.0e-3, 1.0e-3);
    let wire = program(&[(a, -h), (b, 0.0), (a, h)], true);
    let (doc, wire) = insert(empty(), Node::Profile(wire));
    // One number, read as turns and read as metres.
    let node = |extent| Node::Sweep {
        section: wire.into(),
        motion: SweepMotion::Screw {
            stance: ScrewStance::Beside {
                axis: upright(0.0).into(),
            },
            climb: len(0.5),
            extent,
        },
    };
    let (doc, turned) = insert(doc, node(ScrewExtent::Turns(scl(0.004))));
    let (doc, at) = insert(doc, node(ScrewExtent::Length(len(0.004))));
    let ev = eval(&doc);
    let key = |node| ev.value(node).expect("a value").content_key;
    assert_ne!(key(at), key(turned), "the form is in the key");
    let stands = |what: &str, ev: &Evaluation<f64>, node, want: f64| {
        let body = body(ev, node);
        let up = |v| topo::readback::vertex_point(&body, v).expect("live").y;
        let top = body.vertices().map(|(v, _)| up(v)).fold(0.0, f64::max);
        assert!((top - want).abs() < 1e-12, "{what}: {top} for {want}");
    };
    stands("turns", &ev, turned, 0.5 * 0.004);
    stands("length", &ev, at, 0.004);
    assert_eq!(doc.slot(at, SlotId::Turns), None);
    let text = save(&doc, Tol::witness()).expect("it saves");
    let back = load(&text, Tol::witness()).expect("it loads");
    assert_eq!(back.node(at), doc.node(at));

    // Over the run before, so an edit that no key holds is red.
    let again = |doc: &ProfileDoc, prior| {
        let (token, opts) = (CancelToken::new(), EvalOptions::default());
        evaluate::<f64>(doc, Some(prior), &token, &opts, Tol::witness())
    };
    let left = set(&doc, at, SlotId::Climb, len(-0.3));
    let ev = again(&left, &ev);
    stands("another climb", &ev, at, 0.004);

    for length in [0.0, -P] {
        let doc = set(&left, at, SlotId::ScrewLength, len(length));
        let (e, said) = refused_in(&doc, &again(&doc, &ev), at);
        assert!(matches!(e, ScrewSweepError::NoLength), "{length}: {e:?}");
        assert!(said.contains("length along its axis"), "{said}");
    }
}

/// A screw's slots in order, each with the number it is edited to.
type Numbers = Vec<(SlotId, Formula)>;

/// Screws whose slots are all listed.
fn edits() -> Vec<(&'static str, Swept, Numbers)> {
    let line = |x: f64, y: f64, spin: f64| {
        vec![
            (SlotId::AxisLine(LineMove::SlideX), len(x)),
            (SlotId::AxisLine(LineMove::SlideY), len(y)),
            (SlotId::AxisLine(LineMove::Spin), ang(spin)),
        ]
    };
    let mut beside = line(0.2e-3, 0.1e-3, 0.1);
    beside.extend([(SlotId::Climb, len(2.5 * P)), (SlotId::Turns, scl(0.3))]);
    let across = vec![
        (SlotId::AcrossX, len(0.5e-3)),
        (SlotId::AcrossY, len(-0.25e-3)),
        (SlotId::Climb, len(0.09)),
        (SlotId::Turns, scl(0.125)),
    ];
    vec![
        ("spring", spring(2.0 * P, 0.25), beside),
        ("bar", bar([1.0e-3, 0.5e-3], 0.1), across),
    ]
}

/// `after` evaluated over `prior` is what a fresh run of it is, and what
/// `node` holds is not what it held.
fn rebuilt(what: &str, prior: &Evaluation<f64>, after: &ProfileDoc, node: RecipeNodeId) {
    let opts = EvalOptions::default();
    let token = CancelToken::new();
    let again = evaluate::<f64>(after, Some(prior), &token, &opts, Tol::witness());
    let fresh = eval(after);
    let digest = |ev: &Evaluation<f64>| {
        body(ev, node);
        fixture::value_channel::placed_body_digest(ev, node)
    };
    assert_eq!(digest(&again), digest(&fresh), "{what}: as a fresh build");
    assert_ne!(digest(prior), digest(&fresh), "{what}: another body");
    let key = |ev: &Evaluation<f64>| ev.value(node).expect("a value").content_key;
    assert_eq!(key(&again), key(&fresh), "{what}");
    assert_ne!(key(prior), key(&fresh), "{what}: another key");
}

/// **Every number of a screw is a slot, and an edit of it over a prior
/// run builds what a fresh run does.** Red where a key leaves one out.
#[test]
fn an_edit_of_any_number_builds_what_a_fresh_run_does() {
    for (what, s, numbers) in edits() {
        let slots: Vec<SlotId> = numbers.iter().map(|&(slot, _)| slot).collect();
        assert_eq!(s.doc.slots(s.screw), slots, "{what}: every number, listed");
        let prior = eval(&s.doc);
        for (slot, value) in numbers {
            let after = set(&s.doc, s.screw, slot, value);
            rebuilt(&format!("{what}: {slot:?}"), &prior, &after, s.screw);
        }
    }
}

/// **The hand is the climb's sign, and one edit turns it over.**
#[test]
fn the_climbs_sign_is_the_hand() {
    let s = spring(2.0 * P, 0.25);
    let prior = eval(&s.doc);
    let left = set(&s.doc, s.screw, SlotId::Climb, len(-2.0 * P));
    rebuilt("the hand", &prior, &left, s.screw);
    // A quarter turn about +y carries +x to -z right-handed, +z left.
    let end = |ev: &Evaluation<f64>| {
        let corner = piece(&s, 2).start();
        let name = fixture::vname(s.screw, RoleSeg::CapVertex(CapEnd::End, corner));
        let v = fixture::vertex_of(fixture::table(ev, s.screw), "the corner", &name);
        topo::readback::vertex_point(&body(ev, s.screw), v).expect("live")
    };
    let (right, left) = (end(&prior), end(&eval(&left)));
    assert!(
        (right.y - left.y).abs() < 1e-12,
        "both ends are up the axis"
    );
    assert!(right.z * left.z < 0.0, "{right:?} and {left:?}");
    assert!((right.z + left.z).abs() < 1e-9, "{right:?} and {left:?}");
}

/// **A number of the outline is an edit of the rod**: its first crest
/// lengthened, over a prior run.
#[test]
fn an_edit_of_the_outline_builds_the_rod_again() {
    let s = rod(0.25);
    let prior = eval(&s.doc);
    let height = SlotId::Profile {
        loop_: 0,
        step: 1,
        arg: StepArg::TargetY,
    };
    let after = set(&s.doc, s.section, height, len(0.15 * P));
    rebuilt("the crest", &prior, &after, s.screw);
}

/// A quarter turn of [`spring`]'s wire about a leg of another drawing on
/// its frame, with that drawing and the screw.
fn about_a_drawn_leg() -> (ProfileDoc, (RecipeNodeId, RecipeNodeId)) {
    let drawn_on = |frame, points: &[(f64, f64)]| ProfileProgram {
        on: Some(editor_core::DrawnOn {
            frame: Operand::Var(frame),
            faces: Vec::new(),
        }),
        ..program(points, true)
    };
    let doc = empty();
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let world = Operand::Var(editor_core::VarId::WORLD);
    let (doc, datum) = insert(doc, Node::datum(world, bundle));
    let frame = fixture::out(&doc, datum);
    let (a, b, h) = (4.5e-3, 5.5e-3, 0.5e-3);
    let square = drawn_on(frame, &[(a, -h), (b, -h), (b, h), (a, h)]);
    let (doc, section) = insert(doc, Node::Profile(square));
    let up = drawn_on(frame, &[(0.0, 0.0), (0.0, 1.0e-3), (-1.0e-3, 0.0)]);
    let (doc, line) = insert(doc, Node::Profile(up));
    let leg = |doc: &ProfileDoc, of, at: usize| {
        let Some(Node::Profile(p) | Node::Path(p)) = doc.node(of) else {
            panic!("a drawing");
        };
        Pose2Def::along(editor_core::DrawnPiece {
            step: p.ids[0][at],
            role: PieceRole::Leg,
            member: Vec::new(),
        })
    };
    let axis = leg(&doc, line, 1).into();
    let beside = ScrewStance::Beside { axis };
    let (doc, at) = insert(doc, screw(section, beside, 2.0 * P, 0.25));
    (doc, (line, at))
}

/// **A screw turns about a line drawn beside its section**: a side of
/// another profile on the wire's frame. An edit of that profile alone,
/// which is no number and no operand of the screw's own, builds the screw
/// again; and an outline's own leg is no axis, since the outline would lie
/// on it.
#[test]
fn an_axis_along_a_drawn_leg_follows_it() {
    let (doc, (line, at)) = about_a_drawn_leg();
    let prior = eval(&doc);
    holds("about the leg", &prior, at, P * P * TAU * 5.0e-3 * 0.25);
    let mut moved = doc.clone();
    for (step, arg) in [(0, StepArg::PointX), (1, StepArg::TargetX)] {
        let slot = SlotId::Profile {
            loop_: 0,
            step,
            arg,
        };
        moved = set(&moved, line, slot, len(1.0e-3));
    }
    rebuilt("the line moved", &prior, &moved, at);
    holds("moved", &eval(&moved), at, P * P * TAU * 4.0e-3 * 0.25);
}

/// The line along the leg `at` of the section, as an axis.
fn along(s: &Swept, at: usize) -> Operand {
    let drawn = piece(s, at).drawn().expect("a drawn leg");
    Pose2Def::along(drawn).into()
}

/// **A line that can be no axis of a screw is refused by the edit, and
/// each way it gives through builds**: a piece of the section itself,
/// which would lie on its own axis, and a piece of a drawing in other
/// coordinates. A profile is told of another on its frame
/// ([`an_axis_along_a_drawn_leg_follows_it`] builds that); an outline,
/// which shares its coordinates with none, is not.
#[test]
fn a_line_that_is_no_axis_of_a_screw_is_told_the_way_through() {
    use editor_core::LineFault;
    let (wire, outline) = (spring(2.0 * P, 0.25), rod(0.25));
    let line = |s: &Swept, axis: Operand| {
        let (stance, climb) = match s.doc.node(s.section) {
            Some(Node::Path(_)) => (ScrewStance::Around { axis }, P),
            _ => (ScrewStance::Beside { axis }, 2.0 * P),
        };
        s.doc.apply(
            &DocEdit::InsertNode {
                node: Box::new(screw(s.section, stance, climb, 0.25)),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
    };
    let spun = |x: f64| -> Operand {
        Pose2Def::moved(SketchAxis::X, [len(x), len(0.0)], ang(PI / 2.0)).into()
    };
    for (what, s, way) in [
        (
            "a wire",
            &wire,
            "or about a straight piece of another profile",
        ),
        (
            "an outline",
            &outline,
            "the outline's own x or y axis, moved clear of it",
        ),
    ] {
        let said = |e: &EditError| {
            let said = e.to_string();
            assert!(said.contains(way), "{what}: {said}");
            assert_eq!(said.contains("profile"), what == "a wire", "{what}: {said}");
        };
        // Its own leg, a straight one and one that a program changed.
        let own = line(s, along(s, 1)).expect_err("the section lies on it");
        said(&own);
        assert!(
            matches!(
                &own,
                EditError::AxisLine {
                    fault: LineFault::OwnPiece { .. },
                    ..
                }
            ),
            "{what}: {own:?}"
        );
        // Each axis of its own, slid clear of it, is taken and builds.
        for axis in [upright(-1.0e-3).into(), spun(-1.0e-3)] {
            let applied = line(s, axis).expect("an axis of its own");
            let at = applied.record.minted.expect("an insert mints");
            holds_a_body(what, &applied.doc, at);
        }
    }

    // A leg of another drawing.
    let (doc, other) = insert(
        outline.doc.clone(),
        Node::Profile(program(&[(0.0, 0.0), (P, 0.0), (0.0, P)], true)),
    );
    let drawn = Swept {
        doc,
        section: other,
        screw: outline.screw,
    };
    let axis = along(&drawn, 1);
    let there = Swept {
        section: outline.section,
        ..drawn
    };
    let e = line(&there, axis).expect_err("in other coordinates");
    assert!(
        matches!(&e, EditError::AxisLine { fault: LineFault::OtherCoordinates { of }, .. } if *of == other),
        "{e:?}"
    );
    let said = e.to_string();
    assert!(
        said.contains("the outline's own x or y axis") && !said.contains("same frame"),
        "{said}"
    );
}

/// `node` of `doc` builds a finished body.
fn holds_a_body(what: &str, doc: &ProfileDoc, node: RecipeNodeId) {
    let _finished = topo::test_support::finished(what, body(&eval(doc), node), Tol::witness());
}

/// **How the section stands is in the key**: the one square beside an axis
/// and across it at numbers that are alike key apart. What a screw reads
/// tells its stances apart, and not the word its key has for them: an axis
/// beside the section is a pose the key spells and a point across it two
/// numbers, and an axis round the section reads a path, whose key is no
/// profile's. The word is there for a stance that reads what another does.
#[test]
fn the_stance_is_in_the_key() {
    let s = spring(2.0 * P, 0.25);
    let across = ScrewStance::Across {
        at: len2([0.0, 0.0]),
    };
    let axis = upright(0.0);
    let axis = ScrewStance::Beside { axis: axis.into() };
    let key = |stance| {
        let (doc, at) = insert(s.doc.clone(), screw(s.section, stance, 0.1, 0.1));
        let ev = eval(&doc);
        body(&ev, at);
        ev.value(at).expect("a value").content_key
    };
    assert_ne!(key(across), key(axis));
}

/// **A name keeps through every number of the screw**: an edit of the climb,
/// of its sign, of the way the axis points or of the turns, from three to
/// twenty, keeps every name. Only an edge beside a side that runs along the
/// axis is named in half turns, and more turns add the ones above. Each face's
/// name on the part of the section it named: a wall's corners at the
/// distances from the axis that its side is drawn at, and a cap at its end.
#[test]
fn the_names_survive_the_climb_the_hand_the_axis_and_the_turns() {
    let s = spring(2.0 * P, 3.0);
    let was = eval(&s.doc);
    let held = names(&was, s.screw);
    // Four walls and two caps, and each corner's rims and its edge, which is
    // in half turns: each corner of the wire is on a side along the axis.
    let of = |kind| held.iter().filter(|n| n.kind == kind).count();
    use editor_core::EntityKind as K;
    assert_eq!((of(K::Face), of(K::Edge), of(K::Vertex)), (6, 32, 28));
    let wall = |at| fixture::fname(s.screw, RoleSeg::Lateral(piece(&s, at).into()));
    let cap = |end| {
        fixture::fname(
            s.screw,
            editor_core::test_support::cap_role(&s.doc, s.screw, end, geom_core::Tol::witness()),
        )
    };
    let (a, b) = (4_500, 5_500);
    let spin = SlotId::AxisLine(LineMove::Spin);
    let half_turn =
        Formula::literal_with_unit(PI, editor_core::Dimension::Angle, quantity::PI.def()).unwrap();
    for (slot, value, top) in [
        (None, len(0.0), 6_000),
        (Some(SlotId::Climb), len(3.0 * P), 9_000),
        (Some(SlotId::Climb), len(-2.0 * P), 6_000),
        // The axis turned round, so the wire climbs down the sketch.
        (Some(spin), half_turn, -6_000),
        // And by half a turn in radians, which is a rounding off it.
        (Some(spin), ang(PI), -6_000),
        (Some(SlotId::Turns), scl(20.0), 40_000),
    ] {
        let doc = slot.map_or_else(|| s.doc.clone(), |slot| set(&s.doc, s.screw, slot, value));
        let ev = eval(&doc);
        let now = names(&ev, s.screw);
        if slot == Some(SlotId::Turns) {
            assert!(held.is_subset(&now), "{slot:?}");
            // 34 more half turns of each of four corners.
            let more: Vec<_> = now.difference(&held).collect();
            assert_eq!(more.len(), 2 * 4 * 34);
            for name in more {
                assert!(
                    matches!(
                        name.path[..],
                        [
                            RoleSeg::LateralEdge(_),
                            RoleSeg::SubArc(6..) | RoleSeg::SubArcJoint(6..)
                        ]
                    ),
                    "{name:?}"
                );
            }
        } else {
            assert_eq!(now, held, "{slot:?}");
        }
        // Steps 1 to 4 draw the bottom, the outer side, the top and the
        // inner side of the wire.
        for (at, radii) in [(1, vec![a, b]), (2, vec![b]), (3, vec![a, b]), (4, vec![a])] {
            let found: BTreeSet<i64> = stands(&ev, s.screw, &wall(at))
                .into_iter()
                .map(|(r, _)| r)
                .collect();
            assert_eq!(found, BTreeSet::from_iter(radii), "{slot:?}: wall {at}");
        }
        for (end, height) in [(CapEnd::Start, 0), (CapEnd::End, top)] {
            let found: BTreeSet<i64> = stands(&ev, s.screw, &cap(end))
                .into_iter()
                .map(|(_, y)| y)
                .collect();
            assert_eq!(found, BTreeSet::from([height]), "{slot:?}: {end:?}");
        }
    }
}

/// **A rod's walls are named by its outline's legs, one a leg however many
/// turns**, and a wall is said by the step that draws it.
#[test]
fn a_rods_walls_are_its_outlines_legs() {
    let s = rod(1.25);
    let ev = eval(&s.doc);
    let held = names(&ev, s.screw);
    let mut walls: Vec<&StableName> = held
        .iter()
        .filter(|n| matches!(n.path[0], RoleSeg::Lateral(_)))
        .collect();
    let mut want: Vec<StableName> = (1..=4)
        .map(|at| fixture::fname(s.screw, RoleSeg::Lateral(piece(&s, at).into())))
        .collect();
    walls.sort();
    want.sort();
    assert_eq!(walls, want.iter().collect::<Vec<_>>());
    let wall = fixture::fname(s.screw, RoleSeg::Lateral(piece(&s, 2).into()));
    let by = editor_core::Speaker::of(&s.doc).within(&ev).at(s.screw);
    let said = editor_core::sentence!(by.name(&wall)).to_string();
    assert!(said.contains("the side wall over step 2"), "{said}");
}

/// **A thread's crest and root have diameters**, the major and the minor one
/// of a thread that is flat there, and a flank has none.
///
/// *Red where* a crest is a fit: a free-form face has no diameter.
#[test]
fn a_threads_crest_reads_its_major_diameter() {
    let s = rod(1.7);
    let of = |k| {
        let wall = fixture::fname(s.screw, RoleSeg::Lateral(piece(&s, k).into()));
        let (doc, measure) = fixture::measure_node(
            &s.doc,
            editor_core::MeasurePrimitive::Diameter { of: 0 },
            vec![Operand::select(Operand::output(s.screw, 0), vec![wall])],
        );
        (eval(&doc), measure)
    };
    for (k, want) in [(1, 2.0 * R), (3, 2.0 * (R - DEPTH))] {
        let (ev, measure) = of(k);
        assert_eq!(
            fixture::own_failure(&ev, measure).map(|e| e.to_string()),
            None
        );
        let value = ev.usable(measure).expect("a measured diameter");
        let ValuePayload::Measure { value: read, .. } = value.payload else {
            panic!("a measure's value")
        };
        assert!((read - want).abs() < 1e-15, "{k}: {read} for {want}");
    }
    let (ev, measure) = of(2);
    let said = fixture::own_failure(&ev, measure)
        .expect("a flank has no diameter")
        .to_string();
    assert!(said.contains("has no diameter"), "{said}");
}

/// **What a person meets where a box takes a crest for a fit**: a rod whose
/// axis turns by a variable, evaluated with the variable at its value and then
/// over a box of it. Over the box no side is known to run along the axis, so the
/// crest has no diameter and its edge no piece, and each is refused and says so;
/// at the value both are read, as at `f64`.
///
/// *Red where* a number or a name that holds over one form of the crest answers
/// over the other.
#[test]
fn a_crest_that_a_box_makes_a_fit_refuses_its_diameter_and_its_pieces() {
    use editor_core::{BoxAxis, Dimension, MeasurePrimitive, ParamBox, VarName};
    let s = rod(1.7);
    let spin = VarName::from_static("spin");
    let declared = DocEdit::DeclareVar {
        name: spin.clone(),
        def: editor_core::VarDecl::Free(editor_core::FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 0.0,
            display_unit: editor_core::UnitSym::canonical_for(Dimension::Angle),
            distribution: None,
        }),
    };
    let doc = step(s.doc.clone(), declared).0;
    let var = doc.var_named("spin").expect("it is declared");
    let by = Formula::named(spin, Dimension::Angle);
    let doc = set(&doc, s.screw, SlotId::AxisLine(LineMove::Spin), by);
    let crest = fixture::fname(s.screw, RoleSeg::Lateral(piece(&s, 1).into()));
    let (doc, diameter) = fixture::measure_node(
        &doc,
        MeasurePrimitive::Diameter { of: 0 },
        vec![Operand::select(Operand::output(s.screw, 0), vec![crest])],
    );
    let joint = StableName {
        kind: editor_core::EntityKind::Vertex,
        node: s.screw,
        path: vec![
            RoleSeg::LateralEdge(piece(&s, 1).start()),
            RoleSeg::SubArcJoint(1),
        ],
    };
    let primitive = MeasurePrimitive::Distance {
        a: Operand::output(s.screw, 1),
        b: Operand::select(Operand::output(s.screw, 0), vec![joint]),
    };
    let (doc, far) = insert(doc, Node::Measure { primitive });

    let over = |half: f64| {
        let axes = if half > 0.0 {
            let axis = BoxAxis::Varying {
                lo: -half,
                hi: half,
            };
            BTreeMap::from([(var, axis)])
        } else {
            BTreeMap::new()
        };
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
            ..EvalOptions::default()
        };
        evaluate::<Interval>(&doc, None, &CancelToken::new(), &opts, Tol::witness())
    };
    let said = |ev: &Evaluation<Interval>, node| {
        fixture::own_failure(ev, node).map(|e| e.spoken(&doc, ev).to_string())
    };
    let at = eval(&doc);
    for node in [diameter, far] {
        assert!(at.usable(node).is_ok(), "{:?}", at.node_error(node));
    }
    let point = over(0.0);
    for node in [diameter, far] {
        assert!(point.usable(node).is_ok(), "{:?}", said(&point, node));
    }
    let wide = over(1.0e-12);
    assert!(wide.usable(s.screw).is_ok(), "{:?}", said(&wide, s.screw));
    let none = said(&wide, diameter).expect("a fit has no diameter");
    assert!(none.contains("has no diameter"), "{none}");
    let gone = said(&wide, far).expect("a whole edge has no joint");
    assert!(gone.contains("no longer resolves"), "{gone}");
}

/// **An edge beside a rod's crest or root is named by its half turn**: the
/// first cut of the corner's edge is `ScrewSeam::FIRST_CUT` up and each other
/// half a turn on, and the vertex between two pieces is named as well. A rod too short
/// to be cut names the one piece so too.
#[test]
fn a_rods_edges_are_named_by_their_half_turns() {
    let first = (1.0e3 * sweep::ScrewSeam::FIRST_CUT).round() as i64;
    for (turns, ups) in [
        (0.25, vec![0, 250]),
        (1.7, vec![0, first, first + 500, 1700]),
    ] {
        let s = rod(turns);
        let ev = eval(&s.doc);
        for k in 1..=4 {
            let edge = || RoleSeg::LateralEdge(piece(&s, k).start());
            let far = (1.0e6 * m6()[k - 1].0).round() as i64;
            for (q, ends) in ups.windows(2).enumerate() {
                let q = u32::try_from(q).unwrap();
                let name = StableName {
                    kind: editor_core::EntityKind::Edge,
                    node: s.screw,
                    path: vec![edge(), RoleSeg::SubArc(q)],
                };
                let want = BTreeSet::from([(far, ends[0]), (far, ends[1])]);
                assert_eq!(stands(&ev, s.screw, &name), want, "{turns}: {k}, {q}");
                if q > 0 {
                    let name = StableName {
                        kind: editor_core::EntityKind::Vertex,
                        node: s.screw,
                        path: vec![edge(), RoleSeg::SubArcJoint(q)],
                    };
                    let want = BTreeSet::from([(far, ends[0])]);
                    assert_eq!(stands(&ev, s.screw, &name), want, "{turns}: {k}, {q}");
                }
            }
        }
    }
}

/// **The whole of an edge beside a crest, as it was named before the edge was
/// cut, is refused with its pieces offered**, all of them, for a selection that
/// was saved by that name.
#[test]
fn a_cut_edges_whole_is_refused_with_its_pieces() {
    let s = rod(1.7);
    let ev = eval(&s.doc);
    let edge = RoleSeg::LateralEdge(piece(&s, 1).start());
    let name = |path| StableName {
        kind: editor_core::EntityKind::Edge,
        node: s.screw,
        path,
    };
    let ctx = editor_core::RunCtx {
        doc: &s.doc,
        eval: &ev,
    };
    let read = s.doc.output(s.screw, 0).expect("the screw's body");
    let found = editor_core::resolve(ctx, read, &name(vec![edge.clone()])).unwrap();
    let editor_core::Resolution::Failed(refused) = found else {
        panic!("{found:?}")
    };
    assert!(
        matches!(refused.error, editor_core::ResolveError::Vanished { .. }),
        "{refused:?}"
    );
    let offered: BTreeSet<StableName> = refused.offers.into_iter().collect();
    let pieces = (0..3).map(|q| name(vec![edge.clone(), RoleSeg::SubArc(q)]));
    assert_eq!(offered, pieces.collect());
}

/// **A bolt in a document**: a thread of twenty turns, and the head and the
/// shank as one turned part beside it, joined. Its volume is met at the
/// resolution that the suites ask for.
///
/// *Red where* the shank runs along the crest, or joins only as the second
/// part.
#[test]
fn a_document_joins_a_bolt_of_twenty_turns() {
    if Tol::witness().eps() >= 1.0e-7 {
        test_utils::vacuity::stood_down(
            "a bolt of twenty turns",
            "no nominal shank joins a thread at 1e-7 or looser, so there is no bolt to read",
        );
        return;
    }
    let turns = if Tol::witness().eps() < 1.0e-10 {
        4.0
    } else {
        20.0
    };
    let whole = rod(turns);
    let (len, neck, top, wide) = (turns * P, 2.0e-3, 4.0e-3, 5.0e-3);
    let (foot, end) = (len + neck, len + top);
    let half = program(
        &[
            (0.0, len),
            (R, len),
            (R, foot),
            (wide, foot),
            (wide, end),
            (0.0, end),
        ],
        true,
    );
    let (doc, profile) = insert(whole.doc, Node::Profile(half));
    let (doc, plain) = insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: upright(0.0).into(),
            angle: ang(TAU),
        },
    );
    let (doc, thread) = fixture::place(doc, whole.screw);
    let (doc, plain) = fixture::place(doc, plain);
    let (doc, bolt) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![plain.into(), thread.into()]),
        },
    );
    let want = turns * rod_climb() + PI * (R * R * neck + wide * wide * (top - neck));
    holds("bolt", &eval(&doc), bolt, want);
}

/// **A rod's corners are its outline's**: the corner that step `k + 1`
/// leaves from is on each cap where the outline's corner `k`, wound round
/// the axis, passes it: at the corner's distance, and turned back from the
/// outline by the corner's height, a whole turn for each climb.
#[test]
fn a_rods_corners_are_its_outlines_wound_onto_its_caps() {
    let turns = 0.25;
    let s = rod(turns);
    let ev = eval(&s.doc);
    let body = body(&ev, s.screw);
    for (end, up) in [(CapEnd::Start, 0.0), (CapEnd::End, turns)] {
        for (k, (r, y)) in m6()[..4].iter().enumerate() {
            let seg = RoleSeg::CapVertex(end, piece(&s, k + 1).start());
            let name = fixture::vname(s.screw, seg);
            let v = fixture::vertex_of(fixture::table(&ev, s.screw), "a corner", &name);
            let p = topo::readback::vertex_point(&body, v).expect("live");
            // A right-handed turn about +y carries +x to -z.
            let turn = TAU * (up - y / P);
            let want = [r * turn.cos(), up * P, -r * turn.sin()];
            let off = [p.x - want[0], p.y - want[1], p.z - want[2]];
            assert!(
                off.iter().all(|d| d.abs() < 1e-9),
                "{end:?}, corner {k}: {p:?} for {want:?}"
            );
        }
    }
}

/// **A round wire is two walls, one a half of the circle that a document
/// draws**, and the names survive the turns. The first half starts at the
/// circle's far side from the axis, and the second at its near side.
#[test]
fn a_round_wires_halves_are_walls_of_their_own() {
    let circle = LoopProgram::Circle {
        centre: len2([5.0e-3, 0.0]),
        radius: len(0.5e-3),
    };
    let wire = ProfileProgram {
        loops: vec![circle.into()],
        ids: Vec::new(),
        on: None,
    };
    let (doc, section) = insert(empty(), Node::Profile(wire));
    let axis = upright(0.0).into();
    let beside = ScrewStance::Beside { axis };
    let (doc, at) = insert(doc, screw(section, beside, 2.0 * P, 0.25));
    let ev = eval(&doc);
    let held = names(&ev, at);
    let Some(Node::Profile(p)) = doc.node(section) else {
        panic!("a profile");
    };
    let half = |k| ProfileEdgeRef::Piece {
        step: p.ids[0][0],
        role: PieceRole::Piece(k),
        member: Vec::new(),
    };
    let mut walls: Vec<_> = held
        .iter()
        .filter(|n| n.kind == editor_core::EntityKind::Face)
        .filter(|n| !matches!(n.path[0], RoleSeg::Cap(..)))
        .cloned()
        .collect();
    walls.sort();
    let mut want = [0, 1].map(|k| fixture::fname(at, RoleSeg::Lateral(half(k).into())));
    want.sort();
    assert_eq!(walls, want);
    for (end, height) in [(CapEnd::Start, 0), (CapEnd::End, 500)] {
        for (k, far) in [(0, 5_500), (1, 4_500)] {
            let corner = fixture::vname(at, RoleSeg::CapVertex(end, half(k).start()));
            let found = stands(&ev, at, &corner);
            assert_eq!(found, BTreeSet::from([(far, height)]), "{end:?}, half {k}");
        }
    }
    let longer = set(&doc, at, SlotId::Turns, scl(0.5));
    assert_eq!(names(&eval(&longer), at), held);
}

/// **A screw is saved and loaded as it was written.**
#[test]
fn a_screw_is_saved_and_loaded_as_it_was_written() {
    for s in [
        spring(-2.0 * P, 0.25),
        rod(0.25),
        bar([1.0e-3, 0.5e-3], 0.1),
    ] {
        let tol = Tol::witness();
        let text = save(&s.doc, tol).expect("it saves");
        let back = load(&text, tol).expect("it loads");
        assert_eq!(back.node(s.screw), s.doc.node(s.screw));
        assert_eq!(save(&back, tol).expect("it saves again"), text);
        let key = |doc| {
            let ev = eval(doc);
            body(&ev, s.screw);
            ev.value(s.screw).expect("a value").content_key
        };
        assert_eq!(key(&back), key(&s.doc));
    }
}

/// **What is no screw is refused in the document's words**, each segment by
/// the step that draws it.
#[test]
fn a_refusal_says_what_was_wrong_in_the_documents_words() {
    let s = spring(2.0 * P, 0.25);
    let ask = |slot, value| refused(&set(&s.doc, s.screw, slot, value), s.screw);
    let zero = Formula::zero(editor_core::Dimension::Length);
    let (e, said) = ask(SlotId::Climb, zero);
    assert!(matches!(e, ScrewSweepError::NoClimb), "{e:?}");
    assert!(said.contains("the screw's climb is zero"), "{said}");
    // The hand is written one way, by the climb's sign.
    for turns in [0.0, -3.0] {
        let (e, said) = ask(SlotId::Turns, scl(turns));
        assert!(matches!(e, ScrewSweepError::NoRise), "{turns}: {e:?}");
        assert!(
            said.contains("not a positive number") && said.contains("the climb's sign is the hand"),
            "{turns}: {said}"
        );
    }
    let (e, said) = ask(SlotId::AxisLine(LineMove::SlideX), len(5.0e-3));
    assert!(matches!(e, ScrewSweepError::MeetsAxis), "{e:?}");
    assert!(
        said.contains("touches or crosses the screw's axis"),
        "{said}"
    );

    // As tall as it climbs: the bottom of one turn is the top of the last.
    let doc = set(&s.doc, s.screw, SlotId::Turns, scl(2.0));
    let doc = set(&doc, s.screw, SlotId::Climb, len(P));
    let (e, said) = refused(&doc, s.screw);
    let ScrewSweepError::TurnsMeet { segments, .. } = &e else {
        panic!("{e:?}");
    };
    for at in segments {
        assert!(!said.contains(&at.to_string()), "no kernel index: {said}");
    }
    assert!(said.contains("loop 0 step "), "{said}");

    // An outline that stops short of its climb.
    let r = rod(0.25);
    let doc = set(&r.doc, r.screw, SlotId::Climb, len(1.1 * P));
    let (e, _) = refused(&doc, r.screw);
    assert!(matches!(e, ScrewSweepError::OutlineOpen), "{e:?}");
}

/// **A segment a refusal names is the step that draws it**, whichever way
/// the profile runs, where the kernel counts one way round: a wire with a
/// ridge up its top, which alone reaches the bottom of the next turn. So
/// the refusal names the bottom and a side of the ridge.
#[test]
fn a_refused_segment_is_said_by_its_step_whichever_way_the_profile_runs() {
    let mm = |x: f64| x * 1.0e-3;
    let ccw = [(4.5, -0.5), (5.5, -0.5), (5.5, 0.2), (5.0, 0.5), (4.5, 0.2)];
    let ccw = ccw.map(|(x, y)| (mm(x), mm(y)));
    let mut cw = ccw;
    cw.reverse();
    // Step k draws from corner k - 1 on.
    for (points, bottom, ridge) in [(ccw, 1, [3, 4]), (cw, 4, [1, 2])] {
        let (doc, section) = insert(empty(), Node::Profile(program(&points, true)));
        let axis = upright(0.0).into();
        let beside = ScrewStance::Beside { axis };
        let (doc, at) = insert(doc, screw(section, beside, mm(0.9), 2.0));
        let (_, said) = refused(&doc, at);
        let named: BTreeSet<usize> = (0..6)
            .filter(|k| said.contains(&format!("loop 0 step {k}")))
            .collect();
        assert!(
            ridge
                .iter()
                .any(|&side| named == BTreeSet::from([bottom, side])),
            "{said}"
        );
    }
}

/// **The coincidence walk says of a screw only what holds at every
/// value**: a vertex of a cap is on that cap whatever the numbers; that it
/// is on a wall, and that two screws written alike are one, it does not
/// know, and says so.
#[test]
fn the_coincidence_walk_proves_a_screws_caps_and_nothing_of_its_walls() {
    use editor_core::{NamedCell, NamedCoincidence, Proof};
    use topo::{DecisionSite, Relation};
    let s = spring(2.0 * P, 0.25);
    let axis = upright(0.0).into();
    let stance = ScrewStance::Beside { axis };
    let again = screw(s.section, stance, 2.0 * P, 0.25);
    let (doc, twin) = insert(s.doc.clone(), again);
    let cell = |node, name: StableName| NamedCell::Entity {
        input: fixture::out(&doc, node),
        name,
    };
    let corner = |end, at: usize| {
        let seg = RoleSeg::CapVertex(end, piece(&s, at).start());
        cell(s.screw, fixture::vname(s.screw, seg))
    };
    let wall = |node, at| {
        let seg = RoleSeg::Lateral(piece(&s, at).into());
        cell(node, fixture::fname(node, seg))
    };
    let cap = |end| {
        cell(
            s.screw,
            fixture::fname(
                s.screw,
                editor_core::test_support::cap_role(
                    &s.doc,
                    s.screw,
                    end,
                    geom_core::Tol::witness(),
                ),
            ),
        )
    };
    let on = (Relation::OnCarrier, DecisionSite::VertexFusion);
    let same = (Relation::SameOriented, DecisionSite::PlaneLadder);
    let (low, high) = (CapEnd::Start, CapEnd::End);
    let asked = [
        ("its own cap", on, [corner(low, 2), cap(low)], true),
        ("its own far cap", on, [corner(high, 2), cap(high)], true),
        ("the other cap", on, [corner(low, 2), cap(high)], false),
        (
            "a wall it is on",
            on,
            [corner(low, 2), wall(s.screw, 2)],
            false,
        ),
        (
            "the wall's end",
            on,
            [corner(high, 2), wall(s.screw, 2)],
            false,
        ),
        (
            "a wall it is off",
            on,
            [corner(low, 2), wall(s.screw, 4)],
            false,
        ),
        ("two screws", same, [wall(s.screw, 2), wall(twin, 2)], false),
    ];
    let rows: Vec<NamedCoincidence> = asked
        .iter()
        .map(|(_, (relation, site), cells, _)| NamedCoincidence {
            cells: cells.to_vec(),
            origin: editor_core::RowOrigin::Node,
            relation: *relation,
            site: *site,
            margin: geom_core::MarginDiag::value(0.0),
            discharge: topo::Discharge::Numeric,
        })
        .collect();
    let proofs = crate::coincidence_door::proofs(&doc, s.screw, &rows);
    assert_eq!(proofs.len(), asked.len());
    for ((what, .., proved), proof) in asked.iter().zip(&proofs) {
        let structural = matches!(proof, Proof::Structural(_));
        assert_eq!(structural, *proved, "{what}: {proof:?}");
    }
}

/// The proof of a tangency row between `screwed`'s wall of step 1 of the
/// rod `s` and the wall of a boss drawn along that wall's trace, `screwed`
/// being the body in `doc` that holds the rod's names.
fn traced_on_a_rod(
    s: &Swept,
    doc: ProfileDoc,
    screwed: RecipeNodeId,
    parts: &EvalOptions,
) -> editor_core::Proof {
    use editor_core::pose::{PoseDef, RoleRead};
    use editor_core::{NamedCell, NamedCoincidence};
    let pose = |def| Operand::Pose(Box::new(def));
    let pick = |name: StableName| Operand::select(Operand::output(screwed, 0), vec![name]);
    // Read through an instance, the screw's names carry the instance's mark
    // (PERF PR 11250).
    let seen = |name: StableName| {
        if screwed == s.screw {
            name
        } else {
            fixture::marked(screwed, name)
        }
    };
    let wall = seen(fixture::fname(
        s.screw,
        RoleSeg::Lateral(piece(s, 1).into()),
    ));
    let corner = RoleSeg::CapVertex(CapEnd::Start, piece(s, 1).start());
    let corner = seen(fixture::vname(s.screw, corner));
    let axis = pose(PoseDef::Axis {
        of: pick(wall.clone()),
    });
    let point = pose(PoseDef::Point { of: pick(corner) });
    let drawing = ProfileProgram {
        loops: vec![LoopProgram::Chain(crate::intent_s6_c_trace::boss_steps()).into()],
        ids: Vec::new(),
        on: Some(editor_core::DrawnOn {
            frame: pose(PoseDef::Through {
                axis: RoleRead::plain(axis),
                point: RoleRead::plain(point),
            }),
            faces: vec![pick(wall.clone())],
        }),
    };
    let (doc, foot) = insert(doc, Node::Profile(drawing));
    let (doc, boss) = insert(
        doc,
        Node::Extrude {
            profile: foot.into(),
            distance: len(P),
            slide: editor_core::straight(),
        },
    );
    let Some(Node::Profile(held)) = doc.node(foot) else {
        panic!("a drawing");
    };
    // The leg after the one that turns along the trace.
    let along = ProfileEdgeRef::Piece {
        step: held.ids[0][4],
        role: PieceRole::Leg,
        member: Vec::new(),
    };
    let cell = |node, name| NamedCell::Entity {
        input: fixture::out(&doc, node),
        name,
    };
    let row = NamedCoincidence {
        cells: vec![
            cell(boss, fixture::fname(boss, RoleSeg::Lateral(along.into()))),
            cell(screwed, wall),
        ],
        origin: editor_core::RowOrigin::Node,
        relation: topo::Relation::SurfaceTangent,
        site: topo::DecisionSite::TangentWitness,
        margin: geom_core::MarginDiag::value(0.0),
        discharge: topo::Discharge::Numeric,
    };
    let [proof] = crate::coincidence_door::proofs_with(&doc, parts, boss, &[row])
        .try_into()
        .expect("one row asked");
    proof
}

/// **A tangency by a trace is an extrude's, and no screw's**, in this
/// document and in a part. A boss drawn on a frame through a rod's wall
/// leaves the wall's trace along its tangent. Where the traced wall is an
/// extrude's, the extrude slides it along itself, and the walk proves the
/// row (`intent_s6_d_tangency` holds both); a screw carries its wall along
/// no line, so the same row is unproven.
#[test]
fn a_tangency_to_a_rods_wall_is_unproven() {
    use editor_core::{Proof, VarId};
    let s = rod(0.25);
    let here = traced_on_a_rod(&s, s.doc.clone(), s.screw, &EvalOptions::default());
    assert!(matches!(here, Proof::Unproven { .. }), "{here:?}");

    let mut store = fixture::resolver::PartStore::new();
    let (part, _) = store.insert_part((s.doc.clone(), s.screw), Tol::witness());
    let host = ProfileDoc::empty_derived("a host of a rod", Tol::witness());
    let instance = Node::instantiate_part(
        part,
        Operand::Var(VarId::WORLD),
        editor_core::stand().bundle(),
    );
    let (host, instance) = insert(host, instance);
    let parts = fixture::resolver::with_resolver(store);
    let there = traced_on_a_rod(&s, host, instance, &parts);
    assert!(matches!(there, Proof::Unproven { .. }), "{there:?}");
}

/// A screw around an outline of `points`, in millimetres.
fn around(points: &[(f64, f64)], climb: f64) -> (ProfileDoc, RecipeNodeId) {
    let metres: Vec<(f64, f64)> = points.iter().map(|&(x, y)| (x * P, y * P)).collect();
    let (doc, section) = insert(empty(), Node::Path(program(&metres, false)));
    let axis = upright(0.0).into();
    let stance = ScrewStance::Around { axis };
    insert(doc, screw(section, stance, climb * P, 0.25))
}

/// **An outline whose turns meet, or that crosses itself, is told the way
/// through that an outline has**: it rises by its climb, so a longer climb
/// is given with its end moved, and one that crosses itself meets no turn.
/// Each way said builds.
#[test]
fn an_outline_that_meets_itself_is_told_the_way_through() {
    let builds = |points: &[(f64, f64)], climb: f64| {
        let (doc, at) = around(points, climb);
        body(&eval(&doc), at);
    };
    let refusal = |points: &[(f64, f64)], climb: f64| {
        let (doc, at) = around(points, climb);
        refused(&doc, at)
    };
    // A lip that hangs down over the turn below it.
    let lip = |low: f64, end: f64| {
        [
            (3.0, 0.0),
            (3.5, 0.0),
            (3.5, low),
            (3.6, low),
            (3.6, 0.5),
            (3.0, end),
        ]
    };
    let (e, said) = refusal(&lip(-1.2, 1.0), 1.0);
    assert!(
        matches!(
            e,
            ScrewSweepError::TurnsMeet {
                outline: true,
                turns: 1..,
                ..
            }
        ),
        "{e:?}"
    );
    assert!(
        said.contains("the outline's step ")
            && said.contains(" climb")
            && said.contains(
                "Recourse: draw an outline that overhangs its climb by less, or give a longer \
                 climb and end the outline as much further along the axis"
            ),
        "{said}"
    );
    // A longer climb alone leaves the outline open.
    let (e, _) = refusal(&lip(-1.2, 1.0), 3.0);
    assert!(matches!(e, ScrewSweepError::OutlineOpen), "{e:?}");
    builds(&lip(-0.2, 1.0), 1.0);
    builds(&lip(-1.2, 3.0), 3.0);

    // It crosses itself, and no turn has a part in it.
    let (e, said) = refusal(&[(3.0, 0.0), (4.0, 0.9), (4.0, 0.1), (3.0, 1.0)], 1.0);
    assert!(
        matches!(
            e,
            ScrewSweepError::TurnsMeet {
                outline: true,
                turns: 0,
                ..
            }
        ),
        "{e:?}"
    );
    assert!(
        said.contains("the outline would meet itself")
            && said.contains("the outline's step 1 and step 3. ")
            && said.contains("Recourse: draw the outline so that it keeps clear of itself")
            && !said.contains("climb")
            && !said.contains("turn"),
        "{said}"
    );
    builds(&[(3.0, 0.0), (4.0, 0.1), (4.0, 0.9), (3.0, 1.0)], 1.0);

    // An outline that stops short of its climb is ended there.
    let short = [(3.0, 0.0), (3.5, 0.5), (3.0, 1.0)];
    let (e, said) = refusal(&short, 1.5);
    assert!(matches!(e, ScrewSweepError::OutlineOpen), "{e:?}");
    assert!(
        said.contains("end the outline one climb from its start"),
        "{said}"
    );
    builds(&[(3.0, 0.0), (3.5, 0.5), (3.0, 1.5)], 1.5);

    // One that reaches the axis is moved clear of it.
    let (e, said) = refusal(&[(0.5, 0.0), (0.0, 0.5), (0.5, 1.0)], 1.0);
    assert!(matches!(e, ScrewSweepError::MeetsAxis), "{e:?}");
    assert!(said.contains("move it clear of the axis"), "{said}");
    builds(&[(1.5, 0.0), (1.0, 0.5), (1.5, 1.0)], 1.0);
}

/// **A segment too short for its wall to stand apart from itself is told to
/// be drawn longer**: a line of an outline, an arc of one past half of its
/// circle, and a side of a section. Each is long enough for its profile,
/// whose bar is ten tolerances, and short of the walls', which is twelve.
/// Each way said builds.
#[test]
fn a_segment_too_short_for_its_wall_is_told_to_be_longer() {
    use editor_core::ProgramArcData;
    let short = 11.0 * Tol::witness().eps();
    let long = 0.2 * P;
    // The first segment runs `first` along x from (3, 0), and the next
    // leaves it square, so that the profile reads the corner.
    let swept = |bulge: Option<f64>, first: f64, rest: &[(f64, f64)], closed: bool| {
        let near = ProgramTarget::Point(len2([R + first, 0.0]));
        let mut steps = vec![
            ProgramStep::Start(len2([R, 0.0])),
            match bulge {
                None => ProgramStep::LineTo(near),
                Some(b) => ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: near,
                    b: scl(b),
                }),
            },
        ];
        steps
            .extend(rest.iter().map(|&(x, y)| {
                ProgramStep::LineTo(ProgramTarget::Point(len2([R + x * P, y * P])))
            }));
        if closed {
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        }
        let program = ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        };
        let axis = upright(0.0).into();
        let (section, stance) = if closed {
            (Node::Profile(program), ScrewStance::Beside { axis })
        } else {
            (Node::Path(program), ScrewStance::Around { axis })
        };
        let (doc, section) = insert(empty(), section);
        insert(doc, screw(section, stance, P, 0.25))
    };
    let told = |bulge: Option<f64>, rest: &[(f64, f64)], closed: bool, way: &str| {
        let (doc, at) = swept(bulge, short, rest, closed);
        let (e, said) = refused(&doc, at);
        assert!(
            matches!(
                &e,
                ScrewSweepError::TurnsUndecided { outline, turns: 0, segments: [a, b], .. }
                    if *outline != closed && a == b && a.segment == 0
            ),
            "{e:?}"
        );
        assert!(said.contains(way), "{said}");
        let (doc, at) = swept(bulge, long, rest, closed);
        body(&eval(&doc), at);
    };
    let longer =
        "Recourse: draw it longer, or on a larger circle where it is more than half of one";
    told(None, &[(0.2, 0.7), (0.0, 1.0)], false, longer);
    // Its circle's radius is its chord, near enough, and its ends' tangents
    // stand 150 degrees from it: square to the leg after and the leg before.
    let round = [(0.5, -0.52), (0.5, 0.35), (-0.35, 0.5), (0.0, 1.0)];
    told(Some(-3.732), &round, false, longer);
    let side = "Recourse: widen the section there";
    told(None, &[(0.2, 0.7), (0.0, 0.7)], true, side);
}

/// **A refused screw is spoken by one id**, whether its axis' slide is a
/// variable read by name or by id: the id is drawn from the node with
/// each name the document holds lowered, its axis' numbers too.
#[test]
fn a_refused_screw_speaks_one_id_by_name_or_by_id() {
    use editor_core::{Dimension, FreeVar, VarDecl, VarName};
    let s = spring(2.0 * P, 0.25);
    let name = VarName::from_static("off");
    let declared = s.doc.apply(
        &DocEdit::DeclareVar {
            name: name.clone(),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.0)),
        },
        Tol::witness(),
    );
    let declared = declared.expect("it declares");
    let var = declared.record.minted_var.expect("a declare mints");
    let said = |slide: Formula| {
        let still = Formula::zero(Dimension::Angle);
        let axis = Pose2Def::moved(SketchAxis::Y, [slide, len(0.0)], still).into();
        let mut node = screw(s.section, ScrewStance::Beside { axis }, 2.0 * P, 0.25);
        let Node::Sweep {
            motion: SweepMotion::Screw { climb, .. },
            ..
        } = &mut node
        else {
            panic!("a screw");
        };
        *climb = Formula::named(VarName::from_static("nope"), Dimension::Length);
        let edit = DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        };
        let refused = declared.doc.apply(&edit, Tol::witness());
        refused.expect_err("nope is unheld").to_string()
    };
    assert_eq!(
        said(Formula::named(name, Dimension::Length)),
        said(Formula::var(var, Dimension::Length))
    );
}

/// **The section is of the kind its stance reads**: a path beside an axis
/// and a profile around one refuse at the insert.
#[test]
fn a_section_of_the_wrong_kind_refuses_at_the_insert() {
    let (s, r) = (spring(P, 0.25), rod(0.25));
    let axis = || upright(0.0).into();
    let refusal = |of: &Swept, stance| {
        let edit = DocEdit::InsertNode {
            node: Box::new(screw(of.section, stance, P, 1.0)),
            fresh: Vec::new(),
        };
        of.doc.apply(&edit, Tol::witness()).expect_err("refused")
    };
    for (e, seat) in [
        (
            refusal(&s, ScrewStance::Around { axis: axis() }),
            OperandSlot::Outline,
        ),
        (
            refusal(&r, ScrewStance::Beside { axis: axis() }),
            OperandSlot::Profile,
        ),
    ] {
        assert!(
            matches!(&e, EditError::SlotVarKind { slot, .. } if *slot == SlotId::Operand(seat)),
            "{seat:?}: {e:?}"
        );
    }
}

/// **At a scalar that carries a derivative a screw refuses and says so**,
/// since its walls are certified fits; over a box it builds.
#[test]
fn a_derivative_of_a_screw_is_refused_as_not_yet() {
    let s = spring(2.0 * P, 0.25);
    let (tol, token) = (Tol::witness(), CancelToken::new());
    let opts = EvalOptions::default();
    let dual: Evaluation<Dual64> =
        editor_core::test_support::evaluate_bound(&s.doc, None, &token, &opts, tol);
    let e = fixture::own_failure(&dual, s.screw).expect("the dual refuses");
    let NodeErrorKind::ScrewSweep(refusal) = &e.kind else {
        panic!("{e}");
    };
    assert!(matches!(refusal.source, ScrewSweepError::NotCertifying));
    assert!(e.to_string().contains("derivative"), "{e}");

    let nominal = EvalOptions {
        param_box: Some(std::sync::Arc::new(
            editor_core::analysis::ParamBox::from_axes(BTreeMap::new()),
        )),
        ..EvalOptions::default()
    };
    let over = evaluate::<Interval>(&s.doc, None, &token, &nominal, tol);
    let value = over.usable(s.screw).map_err(|_| "no value");
    assert!(matches!(
        value.expect("it builds").payload,
        ValuePayload::Body(_)
    ));
}
