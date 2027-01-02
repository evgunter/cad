//! **A step's point is read off an earlier piece of its own profile**
//! (PATHS-DESIGN §1b, VARIABLES VR3): the centre of an arc, where a piece
//! starts, or a loop's entry. The rows hold where each read resolves, in
//! the loop that reads it, off an earlier loop and inside a block, at
//! every scalar; that it follows the piece; that only a later step may
//! read, at each door; what an edit that takes the step leaves; and what
//! each refusal is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_point_argument_is_one_read::walls;
use crate::a_revolve_turns_about_a_line_of_its_profile::stands_at_the_other_scalars;
use crate::fixture::{self, insert, len, len2, scl, step};
use editor_core::{
    AuthoredNode, Dimension, DocEdit, EditError, EvalOptions, Formula, FreeVar, LoopProgram,
    Maintenance, Node, NodeErrorKind, Operand, OperandSlot, PersistError, PieceRead, PieceRole,
    PointArg, PointFault, Pose2Def, ProfileDoc, ProfileProgram, ProgramArcData,
    ProgramResolveFault, ProgramStep, ProgramTarget, RecipeNodeId, SlotId, SnapshotError, StepId,
    StepRef, VarDecl, VarId, VarName, VertexRead, WrittenLoopFault, load, save,
};
use geom_core::Tol;
use profile::{ArcSweep, Step};

type Def = Pose2Def<Formula>;
type LoopF = LoopProgram<Formula>;

const LEG: PieceRole = PieceRole::Leg;

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("a_point_reads_an_earlier_piece", Tol::witness())
}

fn profile(loops: Vec<LoopF>) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}

fn circle(centre: impl Into<Operand>, radius: f64) -> LoopF {
    LoopProgram::Circle {
        centre: centre.into(),
        radius: len(radius),
    }
}

fn start(at: impl Into<Operand>) -> ProgramStep<Formula> {
    ProgramStep::Start(at.into())
}

fn to(at: impl Into<Operand>) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(at.into()))
}

fn close() -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Start)
}

fn toward(x: f64, y: f64) -> ProgramStep<Formula> {
    ProgramStep::Toward {
        dx: scl(x),
        dy: scl(y),
    }
}

fn arc(target: ProgramTarget<Formula>, bulge: f64) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::Bulge {
        target,
        b: scl(bulge),
    })
}

/// The step at `(loop_, step)` of the program that the edit writes.
fn at(loop_: u32, step: u32) -> StepRef {
    StepRef::Written { loop_, step }
}

fn leg(step: impl Into<StepRef>) -> PieceRead<Formula> {
    PieceRead::new(step, LEG)
}

fn set(
    node: RecipeNodeId,
    loops: Vec<LoopF>,
    ids: Vec<Vec<Option<StepId>>>,
) -> DocEdit<ProfileProgram> {
    DocEdit::SetProgram {
        node,
        loops,
        ids,
        fresh: Vec::new(),
    }
}

fn insertion(node: AuthoredNode) -> DocEdit<ProfileProgram> {
    DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    }
}

fn refused(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> EditError {
    match editor_core::apply(doc, edit, Tol::witness()) {
        Err(error) => error,
        Ok(_) => panic!("the edit is refused"),
    }
}

/// Why the doors refuse a read in a profile of `loops`.
fn fault(loops: Vec<LoopF>) -> PointFault {
    fault_of(&empty(), &insertion(profile(loops)))
}

fn fault_of(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> PointFault {
    match refused(doc, edit) {
        EditError::PointRead { refusal, .. } => refusal.fault,
        other => panic!("{other:?}"),
    }
}

fn program(doc: &ProfileDoc, node: RecipeNodeId) -> &ProfileProgram {
    match doc.node(node) {
        Some(Node::Profile(p) | Node::Path(p)) => p,
        other => panic!("a program: {other:?}"),
    }
}

fn kept(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<Vec<Option<StepId>>> {
    let ids = &program(doc, node).ids;
    ids.iter()
        .map(|lp| lp.iter().copied().map(Some).collect())
        .collect()
}

/// The kernel loops `node` resolves to.
fn drawn(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<Vec<Step<f64>>> {
    program(doc, node)
        .resolve_with(&doc.var_env::<f64>(), Tol::witness().into(), None, doc)
        .expect("the program resolves")
        .loops
}

/// The centre of the circle that kernel loop `at` of `node` is.
fn centre(doc: &ProfileDoc, node: RecipeNodeId, at: usize) -> [f64; 2] {
    match drawn(doc, node)[at].as_slice() {
        [Step::Circle { centre, .. }] => [centre.x, centre.y],
        other => panic!("a circle: {other:?}"),
    }
}

fn close_to([x, y]: [f64; 2], [u, v]: [f64; 2]) {
    assert!(
        (x - u).abs() < 1e-12 && (y - v).abs() < 1e-12,
        "{x}, {y} is not {u}, {v}"
    );
}

/// The kernel loops of a profile of `loops`, or why it is refused, and
/// whether a door refuses it.
fn judged(doc: &ProfileDoc, loops: Vec<LoopF>) -> Result<Vec<Vec<Step<f64>>>, (bool, PointFault)> {
    let inserted = match editor_core::apply(doc, &insertion(profile(loops)), Tol::witness()) {
        Ok(applied) => applied.doc,
        Err(EditError::PointRead { refusal, .. }) => return Err((true, refusal.fault)),
        Err(other) => panic!("{other}"),
    };
    let node = *inserted.ids().last().expect("the profile");
    let env = inserted.var_env::<f64>();
    match program(&inserted, node).resolve_with(&env, Tol::witness().into(), None, &inserted) {
        Ok(resolved) => Ok(resolved.loops),
        Err(ProgramResolveFault::Read(refusal)) => Err((false, refusal.fault)),
        Err(other) => panic!("{other}"),
    }
}

/// Why `loops` refuse a read where no document holds them.
fn previewed(loops: &[LoopF]) -> PointFault {
    match editor_core::resolve_written_loops(loops, Tol::witness()) {
        Err(WrittenLoopFault::Read(refusal)) => refusal.fault,
        other => panic!("{other:?}"),
    }
}

fn count(doc: ProfileDoc, name: &str, value: i64) -> (ProfileDoc, VarId) {
    let name = VarName::new(name).unwrap();
    let def = VarDecl::Free(FreeVar::Count { value });
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def,
        },
    );
    let var = doc.var_named(name.as_str()).unwrap();
    (doc, var)
}

/// Why `node` refuses at evaluation.
fn why(doc: &ProfileDoc, node: RecipeNodeId) -> NodeErrorKind {
    let ev = fixture::run(doc, &EvalOptions::default());
    let error = fixture::own_failure(&ev, node).expect("the node refuses");
    error.kind.clone()
}

/// The slot, on a 6 by 2 plate: `start` at (0, 0), a leg to (6, 0), an arc
/// about (5.25, 1) to (6, 2), a leg to (0, 2) and an arc home.
fn slot() -> LoopF {
    LoopProgram::Chain(vec![
        start(len2([0.0, 0.0])),
        to(len2([6.0, 0.0])),
        arc(ProgramTarget::Point(len2([6.0, 2.0]).into()), 0.5),
        to(len2([0.0, 2.0])),
        arc(ProgramTarget::Start, 0.5),
    ])
}

/// The slot, with a circle of radius `r` about each read.
fn slot_and(reads: &[(Def, f64)]) -> AuthoredNode {
    let holes = reads.iter().map(|(def, r)| circle(def.clone(), *r));
    profile(core::iter::once(slot()).chain(holes).collect())
}

/// **A bore is concentric with the arc it reads, and follows it**: the
/// centre of an arc, where a leg starts, and the loop's entry, each read
/// by a later loop, written before the steps have ids. Red if a read
/// resolves anywhere but where the replay put the piece, or holds a copy
/// of where it was.
#[test]
fn a_read_of_an_earlier_loop_is_where_the_replay_puts_it() {
    let reads = [
        (Def::centre(leg(at(0, 2))), 0.5),
        (Def::vertex(leg(at(0, 3))), 0.4),
        (Def::entry(at(0, 0)), 0.3),
    ];
    let (doc, p) = insert(empty(), slot_and(&reads));
    let ids = program(&doc, p).ids.clone();
    let held = |loop_| {
        let seat = OperandSlot::Point {
            loop_,
            step: 0,
            arg: PointArg::Center,
        };
        let point = doc.slot(p, SlotId::Operand(seat)).expect("a point");
        doc.var(point)
            .and_then(|var| var.def().pose2())
            .expect("a definition")
            .clone()
    };
    // The door puts the minted id in the place that was written.
    assert_eq!(held(1), Pose2Def::centre(PieceRead::new(ids[0][2], LEG)));
    assert_eq!(held(2), Pose2Def::vertex(PieceRead::new(ids[0][3], LEG)));
    assert_eq!(held(3), Pose2Def::entry(ids[0][0]));
    let stand = |doc: &ProfileDoc| [1, 2, 3].map(|loop_| centre(doc, p, loop_));
    for (is, was) in stand(&doc)
        .into_iter()
        .zip([[5.25, 1.0], [6.0, 2.0], [0.0, 0.0]])
    {
        close_to(is, was);
    }
    let corner = SlotId::Profile {
        loop_: 0,
        step: 2,
        arg: PointArg::Target.y(),
    };
    let (moved, _) = step(
        doc.clone(),
        DocEdit::SetParam {
            node: p,
            slot: corner,
            value: len(4.0).into(),
            fresh: Vec::new(),
        },
    );
    for (is, was) in stand(&moved)
        .into_iter()
        .zip([[4.5, 2.0], [6.0, 4.0], [0.0, 0.0]])
    {
        close_to(is, was);
    }
    let back = load(&save(&doc, Tol::witness()).expect("saves"), Tol::witness()).expect("loads");
    assert!(back.bit_eq(&doc));
    for (is, was) in stand(&back).into_iter().zip(stand(&doc)) {
        assert_eq!(is, was);
    }
}

/// **A profile that reads its own piece stands as a body**, at every
/// scalar: the read is no edge of the graph, so the profile is not
/// upstream of itself.
#[test]
fn a_profile_that_reads_itself_evaluates_at_every_scalar() {
    let (doc, p) = insert(empty(), slot_and(&[(Def::centre(leg(at(0, 2))), 0.5)]));
    let extrude = Node::Extrude {
        profile: p.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    };
    let (doc, body) = insert(doc, extrude);
    let on_the_arc = walls(&doc, body).into_iter().filter(|(at, _)| at[0] > 5.0);
    let radii: Vec<f64> = on_the_arc
        .map(|(at, radius)| {
            close_to(at, [5.25, 1.0]);
            radius
        })
        .collect();
    assert_eq!(radii.len(), 2, "the slot's end and the bore: {radii:?}");
    stands_at_the_other_scalars(&doc, body, true);
}

/// **A step reads its own loop's prefix**: an arc about the centre of an
/// earlier arc of the loop, however that arc was written, and a leg ends
/// where an earlier piece starts.
#[test]
fn a_step_reads_an_earlier_piece_of_its_own_loop() {
    let sector = |centre: Def| {
        profile(vec![LoopProgram::Chain(vec![
            start(len2([1.0, 0.0])),
            arc(ProgramTarget::Point(len2([-1.0, 0.0]).into()), 1.0),
            to(len2([-2.0, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Center {
                c: centre.into(),
                winding: ArcSweep::Cw,
                target: ProgramTarget::Point(len2([2.0, 0.0]).into()),
            }),
            close(),
        ])])
    };
    let (doc, p) = insert(empty(), sector(Def::centre(leg(at(0, 1)))));
    let steps = &drawn(&doc, p)[0];
    let Step::ArcTo(profile::ArcData::Center { c, .. }) = &steps[3] else {
        panic!("{:?}", steps[3])
    };
    close_to([c.x, c.y], [0.0, 0.0]);
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(ev.usable(p).is_ok(), "{:?}", fixture::own_failure(&ev, p));

    // The same reader, of its own arc and of a later leg.
    for later in [3, 4] {
        let edit = insertion(sector(Def::vertex(leg(at(0, later)))));
        assert!(matches!(
            fault_of(&empty(), &edit),
            PointFault::NotBefore { .. }
        ));
    }
}

/// **Only a later step may read a piece**, at each door: the insert, a
/// program written over, a point set at its seat, and a file. An edit that
/// moves the read piece after its reader is refused, its step and its
/// reader both kept.
#[test]
fn a_read_of_what_is_not_drawn_yet_refuses_at_every_door() {
    let first = |def: Def| profile(vec![circle(def, 0.5), slot()]);
    for def in [Def::centre(leg(at(1, 2))), Def::entry(at(1, 0))] {
        let fault = fault_of(&empty(), &insertion(first(def)));
        assert!(matches!(fault, PointFault::NotBefore { .. }), "{fault:?}");
    }

    let (doc, p) = insert(empty(), slot_and(&[(Def::centre(leg(at(0, 2))), 0.5)]));
    let ids = kept(&doc, p);
    let loops: Vec<LoopF> = (program(&doc, p).loops.iter())
        .map(LoopProgram::authored)
        .collect();
    let turned = |v: &Vec<Vec<Option<StepId>>>| vec![v[1].clone(), v[0].clone()];
    let swapped = set(p, vec![loops[1].clone(), loops[0].clone()], turned(&ids));
    assert_eq!(
        fault_of(&doc, &swapped),
        PointFault::NotBefore {
            step: ids[0][2].unwrap()
        }
    );

    // The seat of the slot's first corner, written to read a later loop.
    let write = DocEdit::SetParam {
        node: p,
        slot: SlotId::Operand(OperandSlot::Point {
            loop_: 0,
            step: 1,
            arg: PointArg::Target,
        }),
        value: editor_core::SlotValue::Read(
            Def::centre(PieceRead::new(ids[1][0].unwrap(), PieceRole::Piece(0))).into(),
        ),
        fresh: Vec::new(),
    };
    assert!(matches!(
        fault_of(&doc, &write),
        PointFault::NotBefore { .. }
    ));

    // A file whose read is of the reader's own step.
    let seat = OperandSlot::Point {
        loop_: 1,
        step: 0,
        arg: PointArg::Center,
    };
    let point = doc.slot(p, SlotId::Operand(seat)).expect("the read point");
    let text = save(&doc, Tol::witness()).expect("saves");
    let doctored = crate::wire::doctored(&text, |v| {
        let def = &mut v["snapshot"]["vars"][point.0.to_string()]["def"]["Pose2"];
        let piece = &mut def["Centre"]["piece"];
        let own = PieceRead::<VarId>::new(ids[1][0].unwrap(), PieceRole::Piece(0));
        *piece = serde_json::to_value(own).expect("a read serializes");
    });
    match load(&doctored, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::PointRead { refusal, .. })) => {
            assert_eq!(
                refusal.fault,
                PointFault::NotBefore {
                    step: ids[1][0].unwrap()
                }
            );
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
}

/// **A step that an edit drops takes its reads with it**: the edit is
/// accepted and says which point it stranded, the profile refuses until
/// the point is written again, and the point is never read off another
/// step. A step kept under a verb that draws no such piece is refused.
#[test]
fn a_dropped_step_strands_its_reads_and_a_kept_one_keeps_them() {
    let (doc, p) = insert(empty(), slot_and(&[(Def::centre(leg(at(0, 2))), 0.5)]));
    let ids = kept(&doc, p);
    let read = ids[0][2].unwrap();
    let hole = program(&doc, p).loops[1].authored();
    let straight = |last| {
        LoopProgram::Chain(vec![
            start(len2([0.0, 0.0])),
            to(len2([6.0, 0.0])),
            to(len2([6.0, 2.0])),
            to(len2([0.0, 2.0])),
            last,
        ])
    };
    let seat = OperandSlot::Point {
        loop_: 1,
        step: 0,
        arg: PointArg::Center,
    };

    let same = set(p, vec![straight(close()), hole.clone()], ids.clone());
    assert_eq!(
        fault_of(&doc, &same),
        PointFault::NoCentre {
            step: read,
            role: LEG
        }
    );

    let mut without = ids.clone();
    without[0][2] = None;
    let drop = set(p, vec![straight(close()), hole], without);
    let applied = editor_core::apply(&doc, &drop, Tol::witness())
        .expect("a step is dropped under its readers");
    let said = |rows: &[Maintenance]| -> Vec<_> {
        (rows.iter())
            .filter_map(|m| match m {
                Maintenance::StrandedPoint { node, slot, step } => Some((node.id(), *slot, *step)),
                _ => None,
            })
            .collect()
    };
    assert_eq!(said(&applied.maintenance), vec![(p, seat, read)]);
    let gone = |doc: &ProfileDoc| match why(doc, p) {
        NodeErrorKind::PointRead(refusal) => {
            assert_eq!(refusal.slot, seat);
            assert_eq!(refusal.fault, PointFault::Dropped { step: read });
        }
        other => panic!("{other:?}"),
    };
    gone(&applied.doc);

    let text = save(&applied.doc, Tol::witness()).expect("an unresolved read saves");
    gone(&load(&text, Tol::witness()).expect("and loads"));

    // Written again, it stands.
    let write = DocEdit::SetParam {
        node: p,
        slot: SlotId::Operand(seat),
        value: editor_core::SlotValue::Read(len2([3.0, 1.0]).into()),
        fresh: Vec::new(),
    };
    let (mended, _) = step(applied.doc, write.clone());
    assert_eq!(centre(&mended, p, 1), [3.0, 1.0]);

    // An action that writes it again strands nothing.
    let mut action = editor_core::Recording::start(&doc, Tol::witness());
    action.apply(drop).expect("the step is dropped");
    action.apply(write).expect("the point is written");
    let whole = action.finish().expect("the action finishes");
    assert_eq!(said(&whole.maintenance), []);
}

/// **What a role, a place and a scope refuse**, each by its own fault.
#[test]
fn each_read_that_names_no_piece_refuses_as_what_it_is() {
    let of = |def: Def| fault(vec![slot(), circle(def, 0.5)]);
    assert!(matches!(
        of(Def::centre(leg(at(0, 1)))),
        PointFault::NoCentre { .. }
    ));
    assert!(matches!(
        of(Def::vertex(leg(at(0, 0)))),
        PointFault::NoSuchPiece { .. }
    ));
    let run = PieceRead::new(at(0, 1), PieceRole::RunIn);
    assert!(matches!(
        of(Def::vertex(run)),
        PointFault::NoSuchPiece { .. }
    ));
    assert!(matches!(
        of(Def::entry(at(0, 1))),
        PointFault::NoEntry { .. }
    ));
    assert_eq!(
        of(Def::entry(at(0, 9))),
        PointFault::NoSuchStep { loop_: 0, step: 9 }
    );

    let (doc, other) = insert(empty(), profile(vec![slot()]));
    let there = program(&doc, other).ids[0][2];
    let elsewhere = profile(vec![circle(Def::centre(leg(there)), 0.5)]);
    assert_eq!(
        fault_of(&doc, &insertion(elsewhere)),
        PointFault::OtherProfile { of: other }
    );
}

/// A triangle on (1, 0), (5, 0) and (3.4, 3.2), its second side an arc
/// about `read`, closed plainly.
fn triangle(read: Def) -> Vec<ProgramStep<Formula>> {
    vec![
        start(len2([1.0, 0.0])),
        to(len2([5.0, 0.0])),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: read.into(),
            winding: ArcSweep::Ccw,
            target: ProgramTarget::Point(len2([3.4, 3.2]).into()),
        }),
        close(),
    ]
}

/// The triangle with a fourth corner at (0, 4), a side down from it, and
/// a fillet of `0.25` that closes the loop on its first piece: the piece
/// starts at (0.25, 0), and not at the entry.
fn seamed(read: Def) -> LoopF {
    let mut steps = triangle(read);
    steps.truncate(3);
    steps.extend([
        to(len2([0.0, 4.0])),
        toward(0.0, -1.0),
        ProgramStep::Fillet(len(0.25)),
        ProgramStep::CloseTo,
    ]);
    LoopProgram::Chain(steps)
}

/// **What stands at a loop's own start is refused wherever the loop's own
/// copy reads it**: where a fillet that ends at `Start` moves the first
/// piece's start, and where a leg would end at the entry. The doors refuse
/// it where the document says that the copy is the reader's own, and
/// evaluation where a count comes to it; a preview refuses it too. The
/// recourse, the loop's entry, stands.
#[test]
fn a_loops_own_start_is_refused_at_every_key_of_the_copy() {
    let first = || leg(at(0, 1));
    let to_the_start = |def: Def| {
        LoopProgram::Chain(vec![
            start(len2([0.0, 0.0])),
            to(len2([4.0, 0.0])),
            to(len2([0.0, 3.0])),
            to(def),
        ])
    };
    let seam = |fault: &PointFault| matches!(fault, PointFault::SeamMovesStart { .. });
    let closes = |fault: &PointFault| matches!(fault, PointFault::ClosesByRead { .. });

    let (doc, k) = fixture::index(empty(), "k", 1);
    let (doc, n) = count(doc, "n", 0);
    let here = || Formula::var(k, Dimension::Count);
    for (key, at_a_door) in [
        (here(), true),
        (Formula::count(0), true),
        (Formula::var(n, Dimension::Count), false),
        (Formula::add(here(), Formula::count(0)).unwrap(), false),
    ] {
        let read = || Def::vertex(first().at(k, key.clone()));
        let (door, fault) = judged(&doc, vec![each(k, seamed(read()))]).unwrap_err();
        assert!(seam(&fault) && door == at_a_door, "{key:?}: {fault:?}");
        let (door, fault) = judged(&doc, vec![each(k, to_the_start(read()))]).unwrap_err();
        assert!(closes(&fault) && door == at_a_door, "{key:?}: {fault:?}");
    }

    let moved = vec![seamed(Def::vertex(first()))];
    assert!(seam(&previewed(&moved)));
    assert!(seam(&fault(moved)));
    for def in [Def::entry(at(0, 0)), Def::vertex(first())] {
        let leg = vec![to_the_start(def)];
        assert!(closes(&previewed(&leg)));
        assert!(closes(&fault(leg)));
    }

    // Before a plain closing leg nothing moves it.
    for lp in [
        LoopProgram::Chain(triangle(Def::vertex(first()))),
        seamed(Def::entry(at(0, 0))),
    ] {
        let (doc, p) = insert(empty(), profile(vec![lp]));
        let ev = fixture::run(&doc, &EvalOptions::default());
        assert!(ev.usable(p).is_ok(), "{:?}", fixture::own_failure(&ev, p));
    }
}

/// The lens of two circles of radius 2 about (-0.5, 0) and (0.5, 0), from
/// its lower tip, its upper corner rounded by `0.5` in one step. The
/// second side goes on to `target`. Two fillets fit the corner equally
/// well, and the first pass picks one.
fn lens(target: ProgramTarget<Formula>, then: Vec<ProgramStep<Formula>>) -> LoopF {
    let about = |x: f64, target| ProgramArcData::Center {
        c: len2([x, 0.0]).into(),
        winding: ArcSweep::Ccw,
        target,
    };
    let tip = len2([0.0, -3.75_f64.sqrt()]);
    let mut steps = vec![ProgramStep::ArcFilletArc {
        spec: about(-0.5, ProgramTarget::Point(tip.into())),
        radius: len(0.5),
        spec2: about(0.5, target),
    }];
    steps.extend(then);
    LoopProgram::Chain(steps)
}

/// **Each piece is read where its loop draws it**, by the role that names
/// it, its start and its centre apart: a rectangle's and a split circle's,
/// the legs and the seam fillet of a chain, a fused fillet's three, and an
/// ellipse's.
#[test]
fn every_piece_is_read_where_its_loop_draws_it() {
    let rectangle = LoopProgram::Rectangle {
        centre: len2([1.0, 1.0]).into(),
        width: len(8.0),
        height: len(6.0),
    };
    let split = LoopProgram::CircleSplit {
        centre: len2([0.5, 0.0]).into(),
        radius: len(1.0),
        n: 4,
        phase: fixture::ang(0.0),
    };
    let ellipse = LoopProgram::Ellipse {
        centre: len2([2.0, 1.0]).into(),
        along: [scl(1.0), scl(0.0)],
        a: len(3.0),
        b: len(2.0),
    };
    let piece = |loop_, step, role| PieceRead::new(at(loop_, step), role);
    let one = |loop_, k| piece(loop_, 0, PieceRole::Piece(k));
    let (run_in, round, run_out) = (PieceRole::RunIn, PieceRole::Arc, PieceRole::RunOut);
    // The round's centre is 1.5 from each side's.
    let up = 2.0_f64.sqrt();
    let rows = [
        (Def::vertex(one(0, 0)), [-3.0, -2.0]),
        (Def::vertex(one(0, 2)), [5.0, 4.0]),
        (Def::vertex(one(1, 1)), [0.5, 1.0]),
        (Def::centre(one(1, 2)), [0.5, 0.0]),
        (Def::entry(at(2, 0)), [1.0, 0.0]),
        (Def::vertex(piece(2, 1, LEG)), [0.25, 0.0]),
        (Def::centre(piece(2, 2, LEG)), [1.0, 0.0]),
        (Def::vertex(piece(2, 2, LEG)), [5.0, 0.0]),
        (Def::vertex(piece(2, 3, LEG)), [3.4, 3.2]),
        (Def::vertex(piece(2, 5, run_in)), [0.0, 4.0]),
        (Def::vertex(piece(2, 5, round)), [0.0, 0.25]),
        (Def::centre(piece(2, 5, round)), [0.25, 0.25]),
        (Def::vertex(piece(3, 0, run_in)), [0.0, -3.75_f64.sqrt()]),
        (Def::centre(piece(3, 0, run_in)), [-0.5, 0.0]),
        (Def::vertex(piece(3, 0, round)), [1.0 / 6.0, up * 4.0 / 3.0]),
        (Def::centre(piece(3, 0, round)), [0.0, up]),
        (
            Def::vertex(piece(3, 0, run_out)),
            [-1.0 / 6.0, up * 4.0 / 3.0],
        ),
        (Def::centre(piece(3, 0, run_out)), [0.5, 0.0]),
        (Def::centre(one(4, 0)), [2.0, 1.0]),
    ];
    let mut loops = vec![
        rectangle,
        split,
        seamed(Def::entry(at(2, 0))),
        lens(ProgramTarget::Start, Vec::new()),
        ellipse,
    ];
    let drawn_before = loops.len();
    loops.extend(rows.iter().map(|(def, _)| circle(def.clone(), 0.01)));
    let (doc, p) = insert(empty(), profile(loops));
    for (i, (def, stands)) in rows.iter().enumerate() {
        let [x, y] = centre(&doc, p, drawn_before + i);
        assert!(
            (x - stands[0]).abs() < 1e-12 && (y - stands[1]).abs() < 1e-12,
            "{def:?}: {x}, {y} is not {stands:?}"
        );
    }

    // A centre that the verb holds lowers to the point held there.
    let point = |loop_, arg| {
        let seat = OperandSlot::Point {
            loop_,
            step: 0,
            arg,
        };
        doc.slot(p, SlotId::Operand(seat)).expect("a point")
    };
    let read = |def: usize| point(u32::try_from(drawn_before + def).unwrap(), PointArg::Center);
    for (row, held) in [(13, PointArg::Center), (17, PointArg::Center2)] {
        assert!(doc.lower_alike(read(row), point(3, held)), "{row}");
    }
    assert!(!doc.lower_alike(read(15), point(3, PointArg::Center)));
}

/// **A role is judged, and not its step alone**: under a seam fillet the
/// run in that is the loop's first piece is refused, and the round that
/// its step draws after it stands. A fused step's second target is a
/// landing as its first is.
#[test]
fn a_rule_of_the_loops_start_is_asked_of_the_piece_and_the_seat() {
    let rounded = |role| {
        vec![LoopProgram::Chain(vec![
            start(len2([1.0, 0.0])),
            toward(1.0, 0.0),
            ProgramStep::Fillet(len(0.25)),
            ProgramStep::At(len2([5.0, 1.0]).into()),
            toward(0.0, 1.0),
            ProgramStep::Line(len(3.0)),
            ProgramStep::ArcTo(ProgramArcData::Via {
                q: Def::vertex(PieceRead::new(at(0, 2), role)).into(),
                target: ProgramTarget::Point(len2([0.0, 4.0]).into()),
            }),
            toward(0.0, -1.0),
            ProgramStep::Fillet(len(0.25)),
            ProgramStep::CloseTo,
        ])]
    };
    let moved = judged(&empty(), rounded(PieceRole::RunIn)).unwrap_err();
    assert!(matches!(moved, (true, PointFault::SeamMovesStart { .. })));
    let stands = judged(&empty(), rounded(PieceRole::Arc)).expect("the round stands");
    let Step::ArcTo(profile::ArcData::Via { q, .. }) = &stands[0][6] else {
        panic!("{:?}", stands[0])
    };
    close_to([q.x, q.y], [4.75, 0.0]);

    let about = |target: Def| ProgramArcData::Center {
        c: len2([2.0, 2.0]).into(),
        winding: ArcSweep::Ccw,
        target: ProgramTarget::Point(target.into()),
    };
    let fused = LoopProgram::Chain(vec![
        start(len2([0.0, 0.0])),
        to(len2([4.0, 0.0])),
        ProgramStep::ArcFilletArc {
            spec: about(Def::from(len2([4.0, 4.0]))),
            radius: len(0.25),
            spec2: about(Def::entry(at(0, 0))),
        },
    ]);
    assert!(matches!(
        fault(vec![fused]),
        PointFault::ClosesByRead { .. }
    ));
}

/// **A lane reads a piece of the fillet that the first pass picked**: a
/// lens's two fillets tie, which no interval decides. Red if the prefix
/// that a read replays picks again, in the reader's own loop or in the one
/// that a later loop reads.
#[test]
fn a_read_replays_the_picks_of_the_first_pass() {
    let of = |role| Def::centre(PieceRead::new(at(0, 0), role));
    let cut_in = lens(
        ProgramTarget::Point(len2([-1.5, 0.0]).into()),
        vec![to(of(PieceRole::Arc)), close()],
    );
    for loops in [
        vec![cut_in],
        vec![
            lens(ProgramTarget::Start, Vec::new()),
            circle(of(PieceRole::RunOut), 0.25),
        ],
    ] {
        let (doc, p) = insert(empty(), profile(loops));
        stands_at_the_other_scalars(&doc, p, false);
    }
}

/// A block over `k`, whose body is `body`.
fn each(k: VarId, body: LoopF) -> LoopF {
    LoopProgram::Each {
        index: Formula::var(k, Dimension::Count),
        body: Box::new(body),
    }
}

/// The point `x` at `3 k`, `y` at zero.
fn along_the_row(k: VarId) -> [Formula; 2] {
    let k = Formula::count_to_scalar(Formula::var(k, Dimension::Count)).expect("a count");
    [Formula::mul(k, len(3.0)).expect("a length"), len(0.0)]
}

/// **Inside a block a read counts which copy it reads**: `[k]` the one
/// being drawn, `[0]` the first, `[k - 1]` the one before. A piece written
/// outside the block is read with no key by every copy.
#[test]
fn a_read_in_a_block_counts_the_copy() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let here = Formula::var(k, Dimension::Count);
    let own = |key| PieceRead::new(at(1, 0), PieceRole::Piece(0)).at(k, key);
    let row = |hole: Def| {
        profile(vec![
            slot(),
            each(k, circle(along_the_row(k), 0.25)),
            each(k, circle(hole, 0.1)),
        ])
    };
    let xs = |doc: &ProfileDoc, p| [4, 5, 6].map(|at| centre(doc, p, at)[0]);
    for (key, stand) in [
        (here.clone(), [0.0, 3.0, 6.0]),
        (Formula::count(0), [0.0; 3]),
        (Formula::count(2), [6.0; 3]),
    ] {
        let (doc, p) = insert(doc.clone(), row(Def::centre(own(key))));
        assert_eq!(xs(&doc, p), stand);
    }
    let (outer, p) = insert(doc.clone(), row(Def::centre(leg(at(0, 2)))));
    assert_eq!(
        xs(&outer, p),
        [5.25; 3],
        "an earlier loop's piece, at every copy"
    );

    // One value of the index is one copy: no key, and a key where none is.
    let bare = PieceRead::new(at(1, 0), PieceRole::Piece(0));
    let edit = insertion(row(Def::centre(bare)));
    assert!(
        matches!(fault_of(&doc, &edit), PointFault::Copy { block: Some(index), .. } if index == k)
    );
    let edit = insertion(row(Def::centre(leg(at(0, 2)).at(k, Formula::count(0)))));
    assert!(matches!(
        fault_of(&doc, &edit),
        PointFault::Copy { block: None, .. }
    ));

    // A copy past the count is evaluation's to refuse, the count being a value.
    let (past, p) = insert(doc.clone(), row(Def::centre(own(Formula::count(7)))));
    match why(&past, p) {
        NodeErrorKind::PointRead(refusal) => assert!(
            matches!(refusal.fault, PointFault::NoSuchCopy { at: 7, .. }),
            "{refusal:?}"
        ),
        other => panic!("{other:?}"),
    }
}

/// **A copy reads its own earlier pieces and those of the copies before
/// it**: a written number that is a later copy refuses at the door, and a
/// count that comes to one refuses at evaluation.
#[test]
fn a_copy_reads_no_later_copy() {
    let (doc, k) = fixture::index(empty(), "k", 2);
    let key = |by| Formula::add(Formula::var(k, Dimension::Count), Formula::count(by));
    // A square a side, whose third corner stands on where copy `key`'s
    // first leg starts, moved by nothing for the copy itself.
    let square = |read: PieceRead<Formula>| {
        let x = || along_the_row(k)[0].clone();
        let right = || Formula::add(x(), len(1.0)).expect("two lengths");
        profile(vec![each(
            k,
            LoopProgram::Chain(vec![
                start([x(), len(0.0)]),
                to([right(), len(0.0)]),
                to([right(), len(1.0)]),
                ProgramStep::ArcTo(ProgramArcData::Via {
                    q: Def::vertex(read).into(),
                    target: ProgramTarget::Start,
                }),
            ]),
        )])
    };
    let of = |step, key: Formula| leg(at(0, step)).at(k, key);
    let via = |doc: &ProfileDoc, p, at: usize| match &drawn(doc, p)[at][3] {
        Step::ArcTo(profile::ArcData::Via { q, .. }) => [q.x, q.y],
        other => panic!("{other:?}"),
    };
    let here = Formula::var(k, Dimension::Count);
    let (own, p) = insert(doc.clone(), square(of(2, here)));
    assert_eq!([via(&own, p, 0), via(&own, p, 1)], [[1.0, 0.0], [4.0, 0.0]]);

    let fixed = |step, n| square(of(step, Formula::count(n)));
    let (first, p) = insert(doc.clone(), fixed(2, 0));
    assert_eq!([via(&first, p, 0), via(&first, p, 1)], [[1.0, 0.0]; 2]);
    // Copy 0 draws its own step 3 no earlier than it reads it.
    for (step, n) in [(2, 1), (3, 0)] {
        let edit = insertion(fixed(step, n));
        assert!(
            matches!(fault_of(&doc, &edit), PointFault::NotBefore { .. }),
            "{step} {n}"
        );
    }

    let refuses = |by| {
        let (doc, p) = insert(doc.clone(), square(of(2, key(by).expect("two counts"))));
        match why(&doc, p) {
            NodeErrorKind::PointRead(refusal) => refusal.fault,
            other => panic!("{other:?}"),
        }
    };
    assert!(matches!(refuses(1), PointFault::NotBefore { .. }));
    assert!(matches!(refuses(-1), PointFault::NoSuchCopy { at: -1, .. }));
}

/// **Every read, of every piece, at every form of key**: it resolves where
/// each copy's piece is drawn before the copy that reads it, and nowhere
/// else, and then it is where the piece starts. The expectation is worked
/// out from the copies' numbers alone.
#[test]
fn a_read_resolves_where_its_piece_is_drawn_first_and_nowhere_else() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let (doc, n) = count(doc, "n", 1);
    let here = || Formula::var(k, Dimension::Count);
    let by = |j| Formula::add(here(), Formula::count(j)).unwrap();
    // The form of a key, and the copy it comes to in copy `c`.
    type Key = (Option<Formula>, fn(i64) -> i64);
    let keys: [Key; 8] = [
        (None, |_| 0),
        (Some(here()), |c| c),
        (Some(Formula::count(0)), |_| 0),
        (Some(Formula::count(2)), |_| 2),
        (Some(Formula::count(3)), |_| 3),
        (Some(by(-1)), |c| c - 1),
        (Some(by(1)), |c| c + 1),
        (Some(Formula::var(n, Dimension::Count)), |_| 1),
    ];
    // A rectangle whose third side passes through the read, where it has
    // one; loops 1 and 2 are written once a copy, 20 along at each.
    let corners = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let copied = [false, true, true, false];
    let height = [0.0, 20.0, 40.0, 60.0];
    let place = |lp: usize, [x, y]: [f64; 2]| {
        let along = Formula::count_to_scalar(here()).unwrap();
        let moved = Formula::add(Formula::mul(along, len(20.0)).unwrap(), len(x)).unwrap();
        [if copied[lp] { moved } else { len(x) }, len(y + height[lp])]
    };
    let written = |lp: usize, read: Option<Def>| {
        let body = if lp == 2 {
            let centre = read.map_or_else(|| place(2, [0.0; 2]).into(), Operand::from);
            circle(centre, 1.0)
        } else {
            let [a, b, c, d] = corners.map(|corner| place(lp, corner));
            let third = match read {
                Some(q) => ProgramStep::ArcTo(ProgramArcData::Via {
                    q: q.into(),
                    target: ProgramTarget::Point(d.into()),
                }),
                None => to(d),
            };
            LoopProgram::Chain(vec![start(a), to(b), to(c), third, close()])
        };
        if copied[lp] { each(k, body) } else { body }
    };
    let (mut stood, mut refused) = (0, 0);
    for reader in 0..4_usize {
        let pieces =
            (0..4_u32).flat_map(|lp| (0..if lp == 2 { 1 } else { 5 }).map(move |s| (lp, s)));
        for (lp, piece_step) in pieces {
            for (key, comes_to) in &keys {
                // No step outside the block may read its index.
                if comes_to(0) != comes_to(1) && !copied[reader] {
                    continue;
                }
                let role = if lp == 2 { PieceRole::Piece(0) } else { LEG };
                let mut piece = PieceRead::new(at(lp, piece_step), role);
                if let Some(key) = key {
                    piece = piece.at(k, key.clone());
                }
                let read = match (lp, piece_step) {
                    (2, _) => Def::centre(piece),
                    (_, 0) => Def::Vertex {
                        of: VertexRead::Entry {
                            step: piece.step,
                            at: piece.at,
                        },
                    },
                    _ => Def::vertex(piece),
                };
                let of = lp as usize;
                let reader_step = if reader == 2 { 0 } else { 3 };
                let copies = if copied[reader] { 3 } else { 1 };
                let first = |c: i64| {
                    let v = comes_to(c);
                    (!copied[of] || (0..3).contains(&v))
                        && (of < reader
                            || of == reader
                                && (copied[of] && v < c
                                    || (!copied[of] || v == c) && piece_step < reader_step))
                };
                let expected = copied[of] == key.is_some() && (0..copies).all(first);
                let what = format!("loop {reader} reads {piece_step} of loop {lp} at {key:?}");
                let loops = (0..4).map(|lp| written(lp, (lp == reader).then(|| read.clone())));
                let loops = match judged(&doc, loops.collect()) {
                    Err((_, fault)) => {
                        assert!(!expected, "{what}: {fault:?}");
                        refused += 1;
                        continue;
                    }
                    Ok(loops) => loops,
                };
                assert!(expected, "{what} resolves");
                stood += 1;
                for c in 0..copies {
                    let drawn = [0, 1, 4, 7][reader] + usize::try_from(c).unwrap();
                    let point = match &loops[drawn][reader_step as usize] {
                        Step::ArcTo(profile::ArcData::Via { q, .. }) => q,
                        Step::Circle { centre, .. } => centre,
                        other => panic!("{other:?}"),
                    };
                    let [x, y] = match lp {
                        2 => [0.0; 2],
                        _ => corners[piece_step.saturating_sub(1) as usize],
                    };
                    let copy = if copied[of] { comes_to(c) } else { 0 };
                    let x = x + 20.0 * f64::from(i32::try_from(copy).unwrap());
                    close_to([point.x, point.y], [x, y + height[of]]);
                }
            }
        }
    }
    assert!(
        stood > 50 && refused > 50,
        "{stood} stood, {refused} refused"
    );
}

/// **A revolve's line counts its copy too** ([`Pose2Def::Along`]), and an
/// edit of the count turns it about another.
#[test]
fn a_line_along_a_copy_is_read_at_its_count() {
    let (doc, k) = fixture::index(empty(), "k", 2);
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: editor_core::VarName::new("which").unwrap(),
            def: editor_core::VarDecl::Free(editor_core::FreeVar::Count { value: 0 }),
        },
    );
    let which = doc.var_named("which").unwrap();
    let x = |by| Formula::add(along_the_row(k)[0].clone(), len(by)).expect("two lengths");
    let body = LoopProgram::Chain(vec![
        start([x(0.0), len(0.0)]),
        to([x(0.0), len(1.0)]),
        to([x(-1.0), len(0.0)]),
        close(),
    ]);
    let (doc, on) = crate::a_point_argument_is_one_read::frame(doc);
    let framed = |loops| {
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: Some(editor_core::DrawnOn {
                frame: Operand::Var(on),
                faces: Vec::new(),
            }),
        })
    };
    let plate = LoopProgram::polygon([(-2.0, -1.0), (5.0, -1.0), (5.0, 2.0), (-2.0, 2.0)])
        .expect("finite corners");
    let (doc, rows) = insert(doc, framed(vec![plate, each(k, body)]));
    let disc = circle(len2([9.0, 0.0]), 0.5);
    let (doc, turned) = insert(doc, framed(vec![disc]));
    let line = PieceRead::new(program(&doc, rows).ids[1][1], LEG)
        .at(k, Formula::var(which, Dimension::Count));
    let revolve = Node::Revolve {
        profile: turned.into(),
        axis: Def::along(line).into(),
        angle: fixture::ang(core::f64::consts::TAU),
    };
    let (doc, ring) = insert(doc, revolve);
    let axis = |doc: &ProfileDoc| {
        let ev = fixture::run(doc, &EvalOptions::default());
        let value = ev
            .usable(ring)
            .unwrap_or_else(|_| panic!("{:?}", fixture::own_failure(&ev, ring)));
        let editor_core::ValuePayload::Body(body) = &value.payload else {
            panic!("a body")
        };
        let body = body.body();
        let centre = body
            .faces()
            .find_map(|(f, _)| match body.face_surface(f).ok()? {
                topo::Surface::Torus { frame, .. } => Some(frame.origin().x),
                _ => None,
            });
        centre.expect("a ring")
    };
    assert!(axis(&doc).abs() < 1e-12);
    let (moved, _) = step(
        doc,
        DocEdit::SetVarValue {
            var: which.into(),
            value: editor_core::FreeValue::Count(1),
        },
    );
    assert!((axis(&moved) - 3.0).abs() < 1e-12);
}

/// **What a read lowers to** (VARIABLES VR8): two reads of one place lower
/// alike, and two of different places do not. The centre of an arc whose
/// verb holds its centre lowers to that point.
#[test]
fn two_reads_of_one_place_lower_alike() {
    let held = circle(len2([2.0, 1.0]), 1.0);
    let of = |step| Def::centre(leg(at(0, step)));
    let whole = || Def::centre(PieceRead::new(at(1, 0), PieceRole::Piece(0)));
    let start = || Def::vertex(leg(at(0, 2)));
    let reads = [of(2), of(2), of(4), start(), whole()];
    let mut loops = vec![slot(), held];
    loops.extend(reads.map(|def| circle(def, 0.1)));
    let (doc, p) = insert(empty(), profile(loops));
    let point = |loop_| {
        let seat = OperandSlot::Point {
            loop_,
            step: 0,
            arg: PointArg::Center,
        };
        doc.slot(p, SlotId::Operand(seat)).expect("a point")
    };
    let alike = |a, b| doc.lower_alike(point(a), point(b));
    assert!(alike(2, 3), "one arc's centre");
    assert!(!alike(2, 4), "another arc's");
    assert!(!alike(2, 5), "a start is no centre");
    assert!(alike(1, 6), "the point the circle holds");

    // In a block, the copy that reads holds it, and no other.
    let (doc, k) = fixture::index(empty(), "k", 2);
    let of = |key| Def::centre(PieceRead::new(at(0, 0), PieceRole::Piece(0)).at(k, key));
    let loops = vec![
        each(k, circle(along_the_row(k), 1.0)),
        each(k, circle(of(Formula::var(k, Dimension::Count)), 0.5)),
        each(k, circle(of(Formula::count(0)), 0.25)),
    ];
    let (doc, p) = insert(doc, profile(loops));
    let point = |loop_| {
        let seat = OperandSlot::Point {
            loop_,
            step: 0,
            arg: PointArg::Center,
        };
        doc.slot(p, SlotId::Operand(seat)).expect("a point")
    };
    assert!(doc.lower_alike(point(0), point(1)));
    assert!(!doc.lower_alike(point(0), point(2)), "the first copy's");
}

/// **A replay that refuses is the profile's own refusal**, whatever reads
/// the piece past it, and whatever reads that.
#[test]
fn a_read_past_a_step_that_refuses_leaves_the_refusal_its_own() {
    let mut chain = match slot() {
        LoopProgram::Chain(steps) => steps,
        _ => unreachable!(),
    };
    // `tangent` straight after `start` has no piece to continue.
    chain.insert(1, ProgramStep::Tangent);
    let whole = |loop_| PieceRead::new(at(loop_, 0), PieceRole::Piece(0));
    let loops = vec![
        LoopProgram::Chain(chain),
        circle(Def::centre(leg(at(0, 3))), 0.5),
        circle(Def::centre(whole(1)), 0.25),
    ];
    let (doc, p) = insert(empty(), profile(loops));
    let own = why(&doc, p);
    assert!(
        matches!(own, NodeErrorKind::ProfileReplay { loop_: 0, .. }),
        "{own:?}"
    );
}

/// **A path's step reads its own earlier piece** too. A read of its entry
/// where a leg ends is refused, as in a profile: it would close the path.
/// The recourse, the point's coordinates, stands.
#[test]
fn a_path_reads_an_earlier_piece_of_its_own() {
    let bend = |last: ProgramStep<Formula>| {
        Node::Path(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                start(len2([0.0, 0.0])),
                arc(ProgramTarget::Point(len2([4.0, 0.0]).into()), 0.5),
                last,
            ])],
            ids: Vec::new(),
            on: None,
        })
    };
    let back = |target: Operand| bend(arc(ProgramTarget::Point(target), 0.5));
    let home = Def::vertex(leg(at(0, 1))).into();
    let closes = fault_of(&empty(), &insertion(back(home)));
    assert!(matches!(closes, PointFault::ClosesByRead { .. }));
    assert!(closes.recourse().contains("in a path write the point"));
    for (node, x) in [
        (back(len2([0.0, 0.0]).into()), None),
        (bend(to(Def::centre(leg(at(0, 1))))), Some(2.0)),
    ] {
        let (doc, p) = insert(empty(), node);
        let ev = fixture::run(&doc, &EvalOptions::default());
        assert!(ev.usable(p).is_ok(), "{:?}", fixture::own_failure(&ev, p));
        match (&drawn(&doc, p)[0][2], x) {
            (Step::LineTo(profile::Target::Point(at)), Some(x)) => {
                assert!((at.x - x).abs() < 1e-12);
            }
            (Step::ArcTo(_), None) => {}
            (other, _) => panic!("{other:?}"),
        }
    }
}

/// **A read names a step that the same edit adds by its place**, when a
/// program is written over or a point set at its seat, and in loops that no
/// document holds, as a preview resolves them. A place the program does not write refuses.
#[test]
fn a_program_written_over_reads_a_step_it_adds() {
    let (doc, p) = insert(empty(), profile(vec![slot()]));
    let bored = |step| vec![slot(), circle(Def::centre(leg(at(0, step))), 0.5)];
    let mut ids = kept(&doc, p);
    // The read arc's step is new.
    ids[0][2] = None;
    ids.push(vec![None]);
    let (written, _) = step(doc.clone(), set(p, bored(2), ids.clone()));
    close_to(centre(&written, p, 1), [5.25, 1.0]);
    assert_eq!(
        fault_of(&doc, &set(p, bored(9), ids)),
        PointFault::NoSuchStep { loop_: 0, step: 9 }
    );

    let moved = |step| DocEdit::SetParam {
        node: p,
        slot: SlotId::Operand(OperandSlot::Point {
            loop_: 1,
            step: 0,
            arg: PointArg::Center,
        }),
        value: editor_core::SlotValue::Read(Def::vertex(leg(at(0, step))).into()),
        fresh: Vec::new(),
    };
    assert_eq!(
        fault_of(&written, &moved(9)),
        PointFault::NoSuchStep { loop_: 0, step: 9 }
    );
    let (moved, _) = step(written, moved(3));
    close_to(centre(&moved, p, 1), [6.0, 2.0]);

    let shown = editor_core::resolve_written_loops(&bored(2), Tol::witness()).expect("resolves");
    let [Step::Circle { centre, .. }] = shown[1].as_slice() else {
        panic!("{:?}", shown[1])
    };
    close_to([centre.x, centre.y], [5.25, 1.0]);
    assert_eq!(
        previewed(&bored(9)),
        PointFault::NoSuchStep { loop_: 0, step: 9 }
    );
    let later = vec![circle(Def::centre(leg(at(1, 2))), 0.3), slot()];
    assert!(matches!(previewed(&later), PointFault::NotBefore { .. }));
}
