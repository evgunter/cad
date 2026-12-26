//! **A revolve's axis is a line of its profile** (DESIGN
//! `[variables.poses]`): along a straight piece it draws, or its x or y
//! axis moved. The rows hold that a line along a piece builds at every
//! scalar the kernel evaluates at; that it follows the piece through an
//! edit and is never pointed at another when the piece goes; and what
//! each door refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::fixture::{self, ang, insert, len, len2, scl, step};
use editor_core::analysis::ParamBox;
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::eval::bound_pose;
use editor_core::pose::PoseValue;
use editor_core::test_support::evaluate;
use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DrawnOn, DrawnPiece, EditError, EvalOptions, Evaluation,
    Formula, LineMove, LoopProgram, Maintenance, Node, NodeErrorKind, Operand, OperandSlot,
    PersistError, PieceRead, PieceRole, Pose2Def, Pose2Fault, ProfileDoc, ProfileProgram,
    ProgramStep, ProgramTarget, RecipeNodeId, SketchAxis, SlotId, SlotValue, SnapshotError, StepId,
    VarDef, VarId, load, save,
};
use geom_core::sym::with_session_rules;
use geom_core::{Dual64, Interval, Point3, Sym, SymBudget, SymRules, Tol, UnitVec3};

/// The half disc's straight side runs from here…
const FROM: [f64; 2] = [0.1, 0.2];
/// …to here: length 0.5, leaning off both axes, so neither its direction
/// nor its ends lie on a coordinate line.
const TO: [f64; 2] = [0.4, 0.6];
/// So the disc's radius, exactly.
const RADIUS: f64 = 0.25;

fn full_turn() -> Formula {
    ang(core::f64::consts::TAU)
}

/// The half disc on the segment `from`..`to`: its straight side the
/// step after the pen's, its arc the last.
fn half_disc(from: [f64; 2], to: [f64; 2]) -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2(from).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2(to).into())),
        ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
            target: ProgramTarget::Start,
            b: scl(1.0),
        }),
    ]
}

/// The profile `steps` draws, on `frame` or free.
fn drawn(steps: Vec<ProgramStep<Formula>>, frame: Option<VarId>) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps)],
        ids: Vec::new(),
        on: frame.map(|frame| DrawnOn {
            frame: Operand::Var(frame),
            faces: Vec::new(),
        }),
    })
}

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("a_revolve_turns_about_a_line", Tol::witness())
}

/// The ids of `profile`'s steps, one loop.
fn steps_of(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<StepId> {
    match doc.node(profile) {
        Some(Node::Profile(p)) => p.ids[0].clone(),
        other => panic!("a profile: {other:?}"),
    }
}

/// The leg step `at` of `profile` draws.
fn leg(doc: &ProfileDoc, profile: RecipeNodeId, at: usize) -> DrawnPiece {
    DrawnPiece {
        step: steps_of(doc, profile)[at],
        role: PieceRole::Leg,
        member: Vec::new(),
    }
}

/// `piece` as a stored read of it, outside any block.
fn read(piece: &DrawnPiece) -> PieceRead {
    PieceRead::new(piece.step, piece.role)
}

fn revolve(profile: RecipeNodeId, line: Pose2Def<Formula>, angle: Formula) -> AuthoredNode {
    Node::Revolve {
        profile: profile.into(),
        axis: line.into(),
        angle,
    }
}

/// The leaning half disc turned about its own straight side: the
/// document, the profile and the revolve.
fn ball() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, half) = insert(empty(), drawn(half_disc(FROM, TO), None));
    let side = leg(&doc, half, 1);
    let (doc, turned) = insert(doc, revolve(half, Pose2Def::along(side), full_turn()));
    (doc, half, turned)
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

fn why<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Option<String> {
    ev.usable(node).is_err().then(|| {
        fixture::own_failure(ev, node).map_or_else(
            || "no failure of its own".into(),
            |e| format!("{:?}", e.kind),
        )
    })
}

/// `node` stands at each scalar the kernel evaluates at beside `f64`;
/// the session of symbols, the costly one, where `symbols` asks it.
pub(crate) fn stands_at_the_other_scalars(doc: &ProfileDoc, node: RecipeNodeId, symbols: bool) {
    let tol = Tol::witness();
    let nominal = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::new()))),
        ..EvalOptions::default()
    };
    let token = CancelToken::new();
    let dual: Evaluation<Dual64> =
        editor_core::test_support::evaluate_bound(doc, None, &token, &EvalOptions::default(), tol);
    assert_eq!(why(&dual, node), None, "Dual64");
    let interval = evaluate::<Interval>(doc, None, &token, &nominal, tol);
    assert_eq!(why(&interval, node), None, "Interval");
    if symbols {
        let budget = SymBudget {
            max_terms: DEFAULT_SYM_MAX_TERMS,
            max_degree: DEFAULT_SYM_MAX_DEGREE,
        };
        let (sym, _) = with_session_rules(budget, SymRules::shipped(), || {
            evaluate::<Sym<Interval>>(doc, None, &token, &nominal, tol)
        });
        assert_eq!(why(&sym, node), None, "Sym<Interval>");
    }
}

/// The surfaces of the body `node` stands as.
fn surfaces(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<topo::Surface<f64>> {
    let value = ev
        .usable(node)
        .unwrap_or_else(|_| panic!("{:?}", why(ev, node)));
    let editor_core::ValuePayload::Body(body) = &value.payload else {
        panic!("a body");
    };
    let body = body.body();
    body.faces()
        .map(|(f, _)| body.face_surface(f).expect("a live face").clone())
        .collect()
}

/// `node` is the ball about `centre` of radius `radius`: every face of
/// it on that one sphere.
fn is_ball(ev: &Evaluation<f64>, node: RecipeNodeId, centre: [f64; 2], radius: f64) {
    let faces = surfaces(ev, node);
    assert!(!faces.is_empty());
    for face in faces {
        let topo::Surface::Sphere {
            frame, radius: r, ..
        } = face
        else {
            panic!("a face that is no sphere: {face:?}");
        };
        let at = frame.origin();
        let off = ((at.x - centre[0]).powi(2) + (at.y - centre[1]).powi(2) + at.z.powi(2)).sqrt();
        assert!(off < 1e-12, "centred at {at:?}, not {centre:?}");
        assert!((r.get() - radius).abs() < 1e-12, "radius {}", r.get());
    }
}

/// **A half disc turned about its own straight side is a ball.**
#[test]
fn a_half_disc_turned_about_its_own_straight_side_is_a_ball() {
    let (doc, _, turned) = ball();
    is_ball(&eval(&doc), turned, [0.25, 0.4], RADIUS);
}

/// **The axis is the piece's own ray, to the last bit**: it starts at the
/// segment's start and runs along the ray the drawing holds, so the poles
/// the arc ends at are on it with nothing rounded in between. An axis an
/// ulp off either builds the same ball within ε, and is red here.
#[test]
fn the_axis_is_the_pieces_ray_bit_for_bit() {
    let (doc, half, turned) = ball();
    let ev = eval(&doc);
    let drawn = ev.usable(half).expect("the profile evaluates");
    let editor_core::ValuePayload::Profile(drawn) = &drawn.payload else {
        panic!("a profile");
    };
    let (start, ray) = drawn
        .line_along(&leg(&doc, half, 1))
        .expect("the straight side has a line");
    assert_eq!(
        (start.x, start.y),
        (FROM[0], FROM[1]),
        "where the side starts"
    );
    assert!(
        drawn.line_along(&leg(&doc, half, 2)).is_none(),
        "an arc has none"
    );

    let port = doc.output(turned, 1).expect("a revolve defines its axis");
    let bound = bound_pose(&doc, &ev, OperandSlot::Axis, port, Tol::witness());
    let Ok(PoseValue::Axis(axis)) = bound else {
        panic!("the revolve's axis: {bound:?}");
    };
    let dir = UnitVec3::get(axis.dir());
    assert_eq!([dir.x, dir.y, dir.z], [ray.get().x, ray.get().y, 0.0]);
    let PoseValue::Axis(line) =
        PoseValue::axis_through(Point3::new(start.x, start.y, 0.0), axis.dir())
    else {
        panic!("an axis");
    };
    let bits = |p: Point3<f64>| [p.x, p.y, p.z].map(f64::to_bits);
    assert_eq!(bits(axis.foot()), bits(line.foot()));
}

/// **An axis moved is the line it says**: a unit square whose left side
/// stands at x = 2, about the y axis slid to x = 1, is a washer of radii
/// 1 and 2; and about the x axis slid by one and spun a quarter turn, the
/// same one.
#[test]
fn a_moved_axis_is_slid_and_then_spun() {
    for (doc, turned) in washers() {
        let mut radii = cylinder_radii(&eval(&doc), turned);
        radii.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        assert_eq!(radii.len(), 2, "{radii:?}");
        assert!(
            (radii[0] - 1.0).abs() < 1e-12 && (radii[1] - 2.0).abs() < 1e-12,
            "{radii:?}"
        );
    }
}

/// The square of [`off_square`] about x = 1, the line written off each
/// axis: the document and the revolve.
fn washers() -> [(ProfileDoc, RecipeNodeId); 2] {
    let quarter = Formula::turn_over(4).unwrap();
    let still = Formula::zero(editor_core::Dimension::Angle);
    [(SketchAxis::Y, still), (SketchAxis::X, quarter)].map(|(axis, spin)| {
        let (doc, profile) = insert(empty(), drawn(off_square(), None));
        let line = Pose2Def::moved(axis, [len(1.0), len(0.0)], spin);
        insert(doc, revolve(profile, line, full_turn()))
    })
}

/// The radii of the cylinders `node` has for faces, least first.
fn cylinder_radii(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<f64> {
    let mut radii: Vec<f64> = surfaces(ev, node)
        .into_iter()
        .filter_map(|s| match s {
            topo::Surface::Cylinder { radius, .. } => Some(radius.get()),
            _ => None,
        })
        .collect();
    radii.sort_by(f64::total_cmp);
    radii
}

/// **Every form builds at every scalar**: the leaning side, both moved
/// axes and the piece a closing fillet trims.
#[test]
fn each_form_of_the_axis_builds_at_every_scalar() {
    let (doc, _, turned) = ball();
    stands_at_the_other_scalars(&doc, turned, true);
    for (doc, turned) in washers() {
        stands_at_the_other_scalars(&doc, turned, true);
    }
    let (doc, turned) = rounded_foot();
    stands_at_the_other_scalars(&doc, turned, false);
}

/// The program of `profile` replaced by `steps`, each keeping the old
/// step at the index given.
fn redrawn(
    profile: RecipeNodeId,
    steps: Vec<ProgramStep<Formula>>,
    kept: Vec<Option<StepId>>,
) -> DocEdit<ProfileProgram> {
    DocEdit::SetProgram {
        node: profile,
        loops: vec![LoopProgram::Chain(steps)],
        ids: vec![kept],
        fresh: Vec::new(),
    }
}

/// **The line follows its piece**: the half disc moved and grown, its
/// steps kept, is the ball where it now stands, with the line the
/// document holds unchanged.
#[test]
fn the_line_follows_the_piece_when_the_profile_is_edited() {
    let (doc, half, turned) = ball();
    let line = doc.axis_line(doc.node(turned).unwrap()).unwrap().0;
    let ids = steps_of(&doc, half);
    let held = doc.var(line).cloned();
    let (doc, _) = step(
        doc,
        redrawn(
            half,
            half_disc([1.0, 2.0], [1.6, 2.8]),
            ids.into_iter().map(Some).collect(),
        ),
    );
    assert_eq!(doc.var(line).cloned(), held, "the line is the one written");
    is_ball(&eval(&doc), turned, [1.3, 2.4], 0.5);
}

/// **A piece that goes leaves the line unresolved, never pointed at
/// another**: the same half disc drawn by a new step in the old one's
/// place is reported and refuses, though the segment stands where it
/// stood; a line written afresh repairs it.
#[test]
fn a_dropped_piece_leaves_the_line_unresolved_and_reported() {
    let (doc, half, turned) = ball();
    let side = leg(&doc, half, 1);
    let mut kept: Vec<_> = steps_of(&doc, half).into_iter().map(Some).collect();
    kept[1] = None;
    let applied = editor_core::apply(
        &doc,
        &redrawn(half, half_disc(FROM, TO), kept),
        Tol::witness(),
    )
    .expect("dropping the axis's piece is legal");
    assert!(
        applied.maintenance.iter().any(|row| matches!(
            row,
            Maintenance::StrandedAxis { node, of, piece }
                if node.id() == turned && of.id() == half && *piece == read(&side)
        )),
        "reported: {:?}",
        applied.maintenance
    );
    let doc = applied.doc;
    let ev = eval(&doc);
    assert!(
        matches!(
            fixture::own_failure(&ev, turned).map(|e| &e.kind),
            Some(NodeErrorKind::AxisPiece { piece }) if *piece == read(&side)
        ),
        "refuses naming the piece: {:?}",
        why(&ev, turned)
    );
    // The unresolved read is saved and opened as it stands.
    let text = save(&doc, Tol::witness()).expect("saves");
    assert!(load(&text, Tol::witness()).expect("opens").bit_eq(&doc));
    let (doc, _) = step(
        doc.clone(),
        about(turned, Pose2Def::along(leg(&doc, half, 1))),
    );
    is_ball(&eval(&doc), turned, [0.25, 0.4], RADIUS);
}

/// `turned`'s line written as `line`.
fn about(turned: RecipeNodeId, line: Pose2Def<Formula>) -> DocEdit<ProfileProgram> {
    DocEdit::SetParam {
        node: turned,
        slot: SlotId::Operand(OperandSlot::AxisLine),
        value: SlotValue::Read(line.into()),
        fresh: Vec::new(),
    }
}

/// The square of side one with its corner at the origin rounded by the
/// fillet that closes it, about its bottom side, the first piece: the
/// document and the revolve.
fn rounded_foot() -> (ProfileDoc, RecipeNodeId) {
    let steps = vec![
        ProgramStep::Start(len2([0.5, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 1.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 1.0]).into())),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(-1.0),
        },
        ProgramStep::Fillet(len(0.25)),
        ProgramStep::CloseTo,
    ];
    let (doc, profile) = insert(empty(), drawn(steps, None));
    let pieces = fixture::pieces(&doc, profile);
    let bottom = (0..5)
        .map(|k| pieces.edge(0, k).expect("five segments"))
        .find_map(|edge| {
            let piece = edge.drawn()?;
            (piece.step == steps_of(&doc, profile)[1]).then_some(piece)
        })
        .expect("the first leg is drawn");
    insert(doc, revolve(profile, Pose2Def::along(bottom), full_turn()))
}

/// **The first piece is read as the finished outline has it**: a fillet
/// that closes the loop moves where the first piece starts, and the
/// revolve about it turns about the piece as drawn. A square of side one
/// with its corner at the origin rounded, its bottom side the first
/// piece: turned about that side it is a cylinder of radius one with its
/// foot rounded into the axis.
#[test]
fn a_first_piece_that_the_closing_fillet_moves_is_read_as_finished() {
    let (doc, turned) = rounded_foot();
    let ev = eval(&doc);
    let faces = surfaces(&ev, turned);
    assert!(
        faces.iter().any(|s| matches!(
            s,
            topo::Surface::Cylinder { radius, .. } if (radius.get() - 1.0).abs() < 1e-12
        )),
        "{faces:?}"
    );
    assert!(
        faces
            .iter()
            .any(|s| matches!(s, topo::Surface::Spindle { .. })),
        "the corner's arc, tangent to the axis, sweeps a spindle: {faces:?}"
    );
}

/// What the edit door says of `turned` about `line`.
fn refused(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> Pose2Fault {
    match editor_core::apply(doc, &edit, Tol::witness()) {
        Err(EditError::AxisLine { fault, .. }) => fault,
        other => panic!("refused as no line of the profile: {:?}", other.map(|_| ())),
    }
}

/// `text` with `turned`'s stored piece rewritten by `at`, and the
/// refusal the load door gives it.
fn load_refusal(doc: &ProfileDoc, from: &str, to: &str) -> SnapshotError {
    let text = save(doc, Tol::witness()).expect("saves");
    let at = text.find("\"Along\"").expect("the line along a piece");
    let (head, tail) = text.split_at(at);
    assert!(tail.contains(from), "{from} in {tail}");
    let edited = format!("{head}{}", tail.replacen(from, to, 1));
    match load(&edited, Tol::witness()) {
        Err(PersistError::Snapshot(error)) => error,
        other => panic!("refused by the snapshot walk: {:?}", other.map(|_| ())),
    }
}

/// **An arc has no line along it, and a step draws only its own roles**:
/// refused at the edit door and at load.
#[test]
fn a_piece_with_no_line_refuses_at_both_doors() {
    let (doc, half, turned) = ball();
    let arc = leg(&doc, half, 2);
    assert_eq!(
        refused(&doc, about(turned, Pose2Def::along(arc.clone()))),
        Pose2Fault::Arc { piece: read(&arc) }
    );
    let undrawn = DrawnPiece {
        role: PieceRole::RunOut,
        ..leg(&doc, half, 1)
    };
    assert_eq!(
        refused(&doc, about(turned, Pose2Def::along(undrawn.clone()))),
        Pose2Fault::NoSuchPiece {
            piece: read(&undrawn)
        }
    );
    let side = leg(&doc, half, 1).step.full().to_string();
    let error = load_refusal(&doc, &side, &arc.step.full().to_string());
    assert!(
        matches!(&error, SnapshotError::AxisLine { node, fault: Pose2Fault::Arc { .. } }
            if node.id() == turned),
        "{error:?}"
    );
}

/// **A step the document never minted is no step**: refused at both
/// doors, where one it minted and dropped is a legal unresolved read.
#[test]
fn a_step_never_minted_refuses_at_both_doors() {
    let (doc, half, turned) = ball();
    let never = StepId::new(9_999, 7);
    let piece = DrawnPiece {
        step: never,
        ..leg(&doc, half, 1)
    };
    assert_eq!(
        refused(&doc, about(turned, Pose2Def::along(piece))),
        Pose2Fault::Unminted { step: never }
    );
    let side = leg(&doc, half, 1).step.full().to_string();
    let error = load_refusal(&doc, &side, &never.full().to_string());
    assert!(
        matches!(&error, SnapshotError::Pose2Shape { fault: Pose2Fault::Unminted { step }, .. }
            if *step == never),
        "{error:?}"
    );
}

/// A world datum's frame.
fn frame(doc: ProfileDoc) -> (ProfileDoc, VarId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    (doc, frame)
}

/// The square `[2, 3] × [0, 1]`.
fn off_square() -> Vec<ProgramStep<Formula>> {
    [[2.0, 0.0], [3.0, 0.0], [3.0, 1.0], [2.0, 1.0]]
        .into_iter()
        .enumerate()
        .map(|(k, p)| match k {
            0 => ProgramStep::Start(len2(p).into()),
            _ => ProgramStep::LineTo(ProgramTarget::Point(len2(p).into())),
        })
        .chain([ProgramStep::LineTo(ProgramTarget::Start)])
        .collect()
}

/// A triangle whose first leg runs up the y axis.
fn on_y() -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 1.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([-1.0, 0.5]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// **A line may be of another profile drawn on the same frame**, whose
/// coordinates are the same: the square turns about the other's side
/// into a washer of radii 2 and 3. Deleting that other profile, or
/// drawing it on another frame, is what the document then says about
/// the revolve: reported and unresolved, or refused.
#[test]
fn a_line_of_a_profile_on_the_same_frame_is_in_its_coordinates() {
    let (doc, f) = frame(empty());
    let (doc, square) = insert(doc, drawn(off_square(), Some(f)));
    let (doc, other) = insert(doc, drawn(on_y(), Some(f)));
    let side = leg(&doc, other, 1);
    let (doc, turned) = insert(
        doc,
        revolve(square, Pose2Def::along(side.clone()), full_turn()),
    );
    let radii = cylinder_radii(&eval(&doc), turned);
    assert!(
        (radii[0] - 2.0).abs() < 1e-12 && (radii[radii.len() - 1] - 3.0).abs() < 1e-12,
        "{radii:?}"
    );
    assert_eq!(
        doc.upstream(turned),
        vec![square, other],
        "the revolve depends on the profile its axis is of"
    );

    let (elsewhere, g) = frame(doc.clone());
    for moved in [square, other] {
        let on = DocEdit::SetDrawnOn {
            node: moved,
            on: Some(DrawnOn {
                frame: Operand::Var(g),
                faces: Vec::new(),
            }),
        };
        assert_eq!(
            refused(&elsewhere, on),
            Pose2Fault::OtherCoordinates { of: other },
            "a profile drawn on another frame shares no coordinates"
        );
    }

    let applied = editor_core::apply(&doc, &DocEdit::DeleteNode { id: other }, Tol::witness())
        .expect("deleting the axis's profile is legal");
    assert!(
        applied.maintenance.iter().any(|row| matches!(
            row,
            Maintenance::StrandedAxis { node, of, .. }
                if node.id() == turned && of.id() == other
        )),
        "{:?}",
        applied.maintenance
    );
    assert!(matches!(
        fixture::own_failure(&eval(&applied.doc), turned).map(|e| &e.kind),
        Some(NodeErrorKind::AxisPiece { piece }) if *piece == read(&side)
    ));
}

/// **A line of other coordinates refuses at both doors**: another free
/// profile's piece, though it stands where a piece of the turned one
/// could, and an axis a revolve of another free profile already turns
/// about.
#[test]
fn a_line_of_other_coordinates_refuses_at_both_doors() {
    let (doc, half, turned) = ball();
    let (doc, other) = insert(doc, drawn(half_disc(FROM, TO), None));
    let side = leg(&doc, other, 1);
    assert_eq!(
        refused(&doc, about(turned, Pose2Def::along(side.clone()))),
        Pose2Fault::OtherCoordinates { of: other }
    );
    let line = doc.axis_line(doc.node(turned).unwrap()).unwrap().0;
    let shared = DocEdit::InsertNode {
        node: Box::new(Node::Revolve {
            profile: other.into(),
            axis: Operand::Var(line),
            angle: full_turn(),
        }),
        fresh: Vec::new(),
    };
    assert!(
        editor_core::apply(&doc, &shared, Tol::witness()).is_err(),
        "one line is not of two profiles' coordinates"
    );
    let own = leg(&doc, half, 1).step.full().to_string();
    let error = load_refusal(&doc, &own, &side.step.full().to_string());
    assert!(
        matches!(&error, SnapshotError::AxisLine { fault: Pose2Fault::OtherCoordinates { of }, .. }
            if *of == other),
        "{error:?}"
    );
}

/// **A profile edited so that the axis's piece bends refuses at the
/// edit**: the step is kept and draws an arc, so no line runs along it.
#[test]
fn a_kept_step_that_becomes_an_arc_refuses_the_edit() {
    let (doc, half, _) = ball();
    let ids = steps_of(&doc, half);
    let bent = vec![
        ProgramStep::Start(len2(FROM).into()),
        ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
            target: ProgramTarget::Point(len2(TO).into()),
            b: scl(0.5),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let fault = refused(
        &doc,
        redrawn(half, bent, ids.into_iter().map(Some).collect()),
    );
    assert!(matches!(fault, Pose2Fault::Arc { .. }), "{fault:?}");
}

/// **The numbers of a moved axis are slots of the revolve**: listed with
/// their dimensions before its angle, written through the slot door into
/// the line's own variables, and gone from a line along a piece.
#[test]
fn a_moved_axis_numbers_are_the_revolves_slots() {
    let (doc, profile) = insert(empty(), drawn(off_square(), None));
    let line = Pose2Def::moved(
        SketchAxis::Y,
        [len(1.0), len(0.0)],
        Formula::zero(editor_core::Dimension::Angle),
    );
    let (doc, turned) = insert(doc, revolve(profile, line, full_turn()));
    assert_eq!(
        doc.slots(turned),
        [
            SlotId::AxisLine(LineMove::SlideX),
            SlotId::AxisLine(LineMove::SlideY),
            SlotId::AxisLine(LineMove::Spin),
            SlotId::RevolveAngle,
        ]
    );
    let var = doc.axis_line(doc.node(turned).unwrap()).unwrap().0;
    let (doc, _) = step(
        doc,
        DocEdit::SetParam {
            node: turned,
            slot: SlotId::AxisLine(LineMove::SlideX),
            value: SlotValue::Formula(len(0.5)),
            fresh: Vec::new(),
        },
    );
    let (now, _) = doc.axis_line(doc.node(turned).unwrap()).unwrap();
    assert_eq!(now, var, "the line is the same variable");
    let smallest = cylinder_radii(&eval(&doc), turned)[0];
    assert!((smallest - 1.5).abs() < 1e-12, "the axis moved: {smallest}");
    assert!(matches!(
        doc.var(var).map(editor_core::Var::def),
        Some(VarDef::Pose2(Pose2Def::Moved { .. }))
    ));
    let (doc, _) = step(
        doc.clone(),
        about(turned, Pose2Def::along(leg(&doc, profile, 4))),
    );
    assert_eq!(doc.slots(turned), [SlotId::RevolveAngle]);
}

/// **An edit of what the line reads builds the revolve again over a
/// prior evaluation**: a slide of a moved axis, and the piece of another
/// profile a line runs along, neither of them a number or an operand of
/// the revolve's own. Red where a reuse key leaves either out.
#[test]
fn an_edit_of_the_line_alone_builds_again_over_a_prior_run() {
    let again = |doc: &ProfileDoc, prior: &Evaluation<f64>| {
        let opts = EvalOptions::default();
        evaluate::<f64>(doc, Some(prior), &CancelToken::new(), &opts, Tol::witness())
    };
    let least = |ev: &Evaluation<f64>, node| cylinder_radii(ev, node)[0];

    let [(doc, turned), _] = washers();
    let prior = eval(&doc);
    assert!((least(&prior, turned) - 1.0).abs() < 1e-12);
    let (doc, _) = step(
        doc,
        DocEdit::SetParam {
            node: turned,
            slot: SlotId::AxisLine(LineMove::SlideX),
            value: SlotValue::Formula(len(0.5)),
            fresh: Vec::new(),
        },
    );
    assert!((least(&again(&doc, &prior), turned) - 1.5).abs() < 1e-12);

    let (doc, f) = frame(empty());
    let (doc, square) = insert(doc, drawn(off_square(), Some(f)));
    let (doc, other) = insert(doc, drawn(on_y(), Some(f)));
    let side = leg(&doc, other, 1);
    let (doc, turned) = insert(doc, revolve(square, Pose2Def::along(side), full_turn()));
    let prior = eval(&doc);
    assert!((least(&prior, turned) - 2.0).abs() < 1e-12);
    // The other profile's leg up the y axis, moved to x = 1.
    let moved = vec![
        ProgramStep::Start(len2([1.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 1.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([-1.0, 0.5]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let kept = steps_of(&doc, other).into_iter().map(Some).collect();
    let (doc, _) = step(doc, redrawn(other, moved, kept));
    assert!((least(&again(&doc, &prior), turned) - 1.0).abs() < 1e-12);
}

/// **A moved axis's number is spoken by the revolve it is a number of**,
/// as the revolve's own angle is, and never by its id.
#[test]
fn a_moved_axiss_number_is_spoken_by_its_revolve() {
    let [(doc, turned), _] = washers();
    let said = |slot| {
        let var = doc.slot(turned, slot).expect("a number of the revolve");
        doc.spoken_value(var).to_string()
    };
    let angle = said(SlotId::RevolveAngle);
    assert!(angle.starts_with("the value Revolve"), "{angle}");
    for at in [LineMove::SlideX, LineMove::SlideY, LineMove::Spin] {
        assert_eq!(said(SlotId::AxisLine(at)), angle);
    }
}

/// A square ring about a y axis slid by `w`, `w` uniform within a
/// thousandth of a half: the document, the frame all of it is drawn on,
/// the ring, and the distance its axis stands from the origin, which
/// is `w`.
fn toleranced() -> (ProfileDoc, VarId, RecipeNodeId, RecipeNodeId) {
    use editor_core::{Dimension, Distribution, FreeVar, MeasurePrimitive, UnitSym, VarName};
    let name = VarName::from_static("w");
    let (doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: name.clone(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.5,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -1e-3,
                    hi: 1e-3,
                }),
            }),
        },
    );
    let (doc, on) = frame(doc);
    let (doc, profile) = insert(doc, drawn(off_square(), Some(on)));
    let slide = Formula::named(name, Dimension::Length);
    let still = Formula::zero(Dimension::Angle);
    let line = Pose2Def::moved(SketchAxis::Y, [slide, len(0.0)], still);
    let (doc, turned) = insert(doc, revolve(profile, line, full_turn()));
    let origin = editor_core::pose::PoseDef::point_in(&Operand::Var(on), [0.0; 3].map(len));
    let (doc, measured) = insert(
        doc,
        Node::Measure {
            primitive: MeasurePrimitive::Distance {
                a: Operand::output(turned, 1),
                b: Operand::Pose(Box::new(origin)),
            },
        },
    );
    (doc, on, turned, measured)
}

/// **A slide with a distribution is analysed as any other dimension
/// is**: the Monte Carlo run draws it, and the stackup certifies the
/// range it gives and reads its sensitivity, one for one.
#[test]
fn a_toleranced_slide_is_sampled_and_stacked_up() {
    use editor_core::analysis::{AnalysisPolicy, analyzed_box};
    use editor_core::mc::{McConfig, monte_carlo};
    let (tol, stop) = (Tol::witness(), editor_core::Stop::default());
    let (doc, _, _, measured) = toleranced();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = McConfig {
        samples: 32,
        parallel: false,
        ..McConfig::default()
    };
    let drawn = monte_carlo(&doc, &analyzed, &config, &stop, tol).expect("the nominal builds");
    let row = (drawn.measures.iter())
        .find(|row| row.node == measured)
        .expect("the measure has a row");
    assert_eq!(row.measured, 32, "every sample measured");
    assert!(row.min < 0.4995 && row.max > 0.5005, "{row:?}");
    assert!(row.min >= 0.499 && row.max <= 0.501, "{row:?}");

    let dials = editor_core::drive::DriveConfig {
        max_leaves: 16,
        ..Default::default()
    };
    let verdict = editor_core::drive::drive(&doc, &analyzed, &dials, &stop, tol).expect("builds");
    let distance = doc.output(measured, 0).expect("a measured value");
    let report = editor_core::stackup::stackup(
        &doc, distance, &analyzed, &verdict, None, false, None, &stop, tol,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!((report.nominal - 0.5).abs() < 1e-12);
    let hull = &report.worst_case;
    assert!((hull.lo - 0.499).abs() < 1e-9, "{hull:?}");
    assert!((hull.hi - 0.501).abs() < 1e-9, "{hull:?}");
    let [per] = &report.per_param[..] else {
        panic!("one toleranced number: {:?}", report.per_param)
    };
    let contribution = per.contribution.as_ref().expect("a uniform law prices");
    assert!((contribution.abs() - 1e-3).abs() < 1e-9, "{contribution}");
}

/// **A clearance beside a ring whose axis is toleranced is decided over
/// the whole tolerance**: the ring's far side moves by twice the slide,
/// 0.5 from the block it faces and 0.498 at the least.
#[test]
fn a_clearance_is_decided_over_a_toleranced_slide() {
    use editor_core::analysis::{AnalysisPolicy, analyzed_box};
    use editor_core::clearance::ClearanceVerdict;
    use editor_core::{AssertionVerdict, ClearanceBounds};
    let (doc, on, turned, _) = toleranced();
    let beside = LoopProgram::polygon([(-4.0, 0.0), (-2.5, 0.0), (-2.5, 1.0), (-4.0, 1.0)])
        .expect("finite corners");
    let (doc, face) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![beside],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(on),
                faces: Vec::new(),
            }),
        }),
    );
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: face.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    for (bound, holds) in [(0.45, true), (0.55, false)] {
        let wall = fixture::fname(block, fixture::wall(&doc, block, 1));
        let (doc, claim) = insert(
            doc.clone(),
            Node::clearance(
                Operand::output(turned, 0),
                Operand::select(block, vec![wall]),
                ClearanceBounds::AtLeast(len(bound)),
            ),
        );
        let over = analyzed_box(&doc, &AnalysisPolicy::default());
        let said = editor_core::drive::assertion_at(
            &doc,
            claim,
            &ParamBox::of(&over),
            editor_core::drive::SymbolicDials::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the replay is not stopped");
        let Some(AssertionVerdict::Clearance(report)) = said else {
            panic!("a clearance's verdict: {said:?}")
        };
        assert_eq!(
            matches!(report.verdict(), ClearanceVerdict::Holds),
            holds,
            "{}",
            report.render()
        );
    }
}

/// **A revolve's content key holds which piece its line runs along**:
/// two legs of one profile, and two roles of one step, key apart.
#[test]
fn the_content_key_tells_two_pieces_apart() {
    let (doc, half) = insert(empty(), drawn(off_square(), None));
    let key = |at: usize| {
        let line = Pose2Def::along(leg(&doc, half, at));
        let (doc, turned) = insert(doc.clone(), revolve(half, line, full_turn()));
        let ev = eval(&doc);
        assert_eq!(why(&ev, turned), None);
        ev.value(turned).expect("a value").content_key
    };
    assert_ne!(key(1), key(2));
    assert_eq!(key(1), key(1));
}

/// **A refused insert speaks one id whether a number of its line is
/// written by name or by id**, where another name in it does not lower.
#[test]
fn a_refused_line_speaks_one_id_by_name_or_by_id() {
    use editor_core::{Dimension, FreeVar, VarName};
    let name = VarName::from_static;
    let (doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: name("w"),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0)),
        },
    );
    let w = doc.var_named("w").unwrap();
    let (doc, profile) = insert(doc, drawn(off_square(), None));
    let said = |slide: Formula| {
        let nope = Formula::named(name("nope"), Dimension::Length);
        let line = Pose2Def::moved(SketchAxis::Y, [slide, nope], ang(0.0));
        let edit = DocEdit::InsertNode {
            node: Box::new(revolve(profile, line, full_turn())),
            fresh: Vec::new(),
        };
        editor_core::apply(&doc, &edit, Tol::witness())
            .expect_err("nope is unheld")
            .to_string()
    };
    assert_eq!(
        said(Formula::named(name("w"), Dimension::Length)),
        said(Formula::var(w, Dimension::Length))
    );
}

/// **A revolve about a side of an outline that is not closed yet says one
/// thing**: the outline's own refusal, whichever of the two profiles is
/// the open one, with the revolve downstream of it. Both doors take the
/// line, and closing the outline builds the revolve about the same side.
#[test]
fn a_line_of_an_unfinished_outline_is_refused_once_and_waits() {
    let open = |mut steps: Vec<ProgramStep<Formula>>| {
        steps.pop();
        steps
    };
    for own in [true, false] {
        let (doc, f) = frame(empty());
        let (doc, half) = insert(doc, drawn(open(on_y()), Some(f)));
        let (doc, turned) = match own {
            true => (doc, half),
            false => insert(doc, drawn(off_square(), Some(f))),
        };
        assert!(eval(&doc).unfinished(half), "nothing reads it yet");
        let side = leg(&doc, half, 1);
        let (doc, body) = insert(
            doc,
            revolve(turned, Pose2Def::along(side.clone()), full_turn()),
        );
        let ev = eval(&doc);
        assert!(!ev.unfinished(half), "read, so its refusal is a failure");
        let own_words = fixture::own_failure(&ev, half).expect("the outline refuses");
        assert!(
            matches!(own_words.kind, NodeErrorKind::ProfileReplay { .. }),
            "{:?}",
            own_words.kind
        );
        assert!(ev.usable(body).is_err());
        assert!(
            fixture::own_failure(&ev, body).is_none(),
            "the revolve adds no refusal of its own: {:?}",
            why(&ev, body)
        );
        let text = save(&doc, Tol::witness()).expect("saves");
        load(&text, Tol::witness()).expect("the unfinished outline and its line open again");

        let mut kept: Vec<Option<StepId>> = steps_of(&doc, half).into_iter().map(Some).collect();
        kept.push(None);
        let (doc, _) = step(doc, redrawn(half, on_y(), kept));
        assert_eq!(why(&eval(&doc), body), None, "closed, it is turned");
        let (_, line) = doc.axis_line(doc.node(body).unwrap()).unwrap();
        assert_eq!(line.piece(), Some(&read(&side)));
    }
}

/// **A variable deleted under a revolve does not stop its other edits**,
/// where the axis's slide reads it as where the angle does, by itself or
/// in a formula: a re-point at another profile, a new angle and a write of
/// the line's other number leave that read as it stood.
#[test]
fn a_deleted_variable_a_revolve_reads_does_not_stop_its_other_edits() {
    use editor_core::{Dimension, FreeVar, VarDecl, VarName};
    let mut refused = Vec::new();
    for in_line in [true, false] {
        for summed in [false, true] {
            let dim = match in_line {
                true => Dimension::Length,
                false => Dimension::Angle,
            };
            let (doc, _) = step(
                empty(),
                DocEdit::DeclareVar {
                    name: VarName::from_static("w"),
                    def: VarDecl::Free(FreeVar::continuous(dim, -1.0)),
                },
            );
            let var = doc.var_named("w").expect("declared");
            let read = match summed {
                false => Formula::var(var, dim),
                true => Formula::add(Formula::var(var, dim), Formula::literal(-0.5, dim).unwrap())
                    .expect("one dimension"),
            };
            let (slide, angle) = match in_line {
                true => (read, full_turn()),
                false => (len(-1.0), read),
            };
            let (doc, half) = insert(doc, drawn(on_y(), None));
            let (doc, other) = insert(doc, drawn(off_square(), None));
            let line = Pose2Def::moved(SketchAxis::Y, [slide, len(0.0)], ang(0.0));
            let (doc, body) = insert(doc, revolve(half, line, angle));
            let (doc, _) = step(doc, DocEdit::DeleteVar { var: var.into() });
            let mut edits = vec![
                (
                    "another profile",
                    DocEdit::SetParam {
                        node: body,
                        slot: SlotId::Operand(OperandSlot::Profile),
                        value: SlotValue::Read(other.into()),
                        fresh: Vec::new(),
                    },
                ),
                (
                    "the other slide",
                    DocEdit::SetParam {
                        node: body,
                        slot: SlotId::AxisLine(LineMove::SlideY),
                        value: SlotValue::Formula(len(0.5)),
                        fresh: Vec::new(),
                    },
                ),
            ];
            if in_line {
                edits.push((
                    "the profile redrawn",
                    redrawn(
                        half,
                        on_y(),
                        steps_of(&doc, half).into_iter().map(Some).collect(),
                    ),
                ));
                edits.push((
                    "a new angle",
                    DocEdit::SetParam {
                        node: body,
                        slot: SlotId::RevolveAngle,
                        value: SlotValue::Formula(ang(1.0)),
                        fresh: Vec::new(),
                    },
                ));
            }
            for (what, edit) in edits {
                let said = editor_core::apply(&doc, &edit, Tol::witness());
                if let Err(why) = said {
                    refused.push(format!("{what} (line {in_line}, sum {summed}): {why}"));
                }
            }
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

/// **An outline out of order before the piece is no fault of the line**:
/// the doors judge that the step draws the piece, and evaluation judges
/// the outline (`crates/profile/README.md` V2). The edit is accepted with
/// nothing reported, the profile refuses at evaluation, and the edit that
/// mends the outline finds the line where it was.
#[test]
fn an_outline_out_of_order_keeps_the_line_about_its_piece() {
    let (doc, half, turned) = ball();
    let ids = steps_of(&doc, half);
    let write = |doc: &ProfileDoc, steps, ids| {
        let edit = DocEdit::SetProgram {
            node: half,
            loops: vec![LoopProgram::Chain(steps)],
            ids: vec![ids],
            fresh: Vec::new(),
        };
        editor_core::apply(doc, &edit, Tol::witness())
    };
    let mut broken = half_disc(FROM, TO);
    // `tangent` straight after `start` has no piece to continue.
    broken.insert(1, ProgramStep::Tangent);
    let kept = vec![Some(ids[0]), None, Some(ids[1]), Some(ids[2])];
    let applied = write(&doc, broken, kept).expect("the doors judge no outline");
    assert!(
        !(applied.maintenance.iter()).any(|m| matches!(m, Maintenance::StrandedAxis { .. })),
        "{:?}",
        applied.maintenance
    );
    let text = save(&applied.doc, Tol::witness()).expect("saves");
    let loaded = load(&text, Tol::witness()).expect("loads");
    assert!(why(&eval(&loaded), half).is_some(), "the outline refuses");
    let kept = ids.iter().copied().map(Some).collect();
    let mended = write(&applied.doc, half_disc(FROM, TO), kept).expect("mended");
    assert_eq!(why(&eval(&mended.doc), turned), None);
}
