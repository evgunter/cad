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
    AuthoredNode, Dimension, DocEdit, EditError, EvalOptions, Formula, LoopProgram, Maintenance,
    Node, NodeErrorKind, Operand, OperandSlot, PersistError, PieceRead, PieceRole, PointArg,
    PointFault, Pose2Def, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, SlotId, SnapshotError, StepId, StepRef, VarId, load, save,
};
use geom_core::{Point2, Tol};
use profile::{ArcSweep, Step};

pub(crate) type Def = Pose2Def<Formula>;
pub(crate) type LoopF = LoopProgram<Formula>;

const LEG: PieceRole = PieceRole::Leg;

pub(crate) fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("a_point_reads_an_earlier_piece", Tol::witness())
}

pub(crate) fn profile(loops: Vec<LoopF>) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}

pub(crate) fn circle(centre: impl Into<Operand>, radius: f64) -> LoopF {
    LoopProgram::Circle {
        centre: centre.into(),
        radius: len(radius),
    }
}

pub(crate) fn start(at: impl Into<Operand>) -> ProgramStep<Formula> {
    ProgramStep::Start(at.into())
}

pub(crate) fn to(at: impl Into<Operand>) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(at.into()))
}

pub(crate) fn close() -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Start)
}

pub(crate) fn arc(target: ProgramTarget<Formula>, bulge: f64) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::Bulge {
        target,
        b: scl(bulge),
    })
}

/// The step at `(loop_, step)` of the program that the edit writes.
pub(crate) fn at(loop_: u32, step: u32) -> StepRef {
    StepRef::Written { loop_, step }
}

pub(crate) fn leg(step: impl Into<StepRef>) -> PieceRead<Formula> {
    PieceRead::new(step, LEG)
}

pub(crate) fn set(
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

pub(crate) fn insertion(node: AuthoredNode) -> DocEdit<ProfileProgram> {
    DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    }
}

pub(crate) fn refused(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> EditError {
    match editor_core::apply(doc, edit, Tol::witness()) {
        Err(error) => error,
        Ok(_) => panic!("the edit is refused"),
    }
}

/// Why the doors refuse a read in a profile of `loops`.
pub(crate) fn fault(loops: Vec<LoopF>) -> PointFault {
    fault_of(&empty(), &insertion(profile(loops)))
}

pub(crate) fn fault_of(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> PointFault {
    match refused(doc, edit) {
        EditError::PointRead { refusal, .. } => refusal.fault,
        other => panic!("{other:?}"),
    }
}

pub(crate) fn program(doc: &ProfileDoc, node: RecipeNodeId) -> &ProfileProgram {
    match doc.node(node) {
        Some(Node::Profile(p) | Node::Path(p)) => p,
        other => panic!("a program: {other:?}"),
    }
}

pub(crate) fn kept(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<Vec<Option<StepId>>> {
    let ids = &program(doc, node).ids;
    ids.iter()
        .map(|lp| lp.iter().copied().map(Some).collect())
        .collect()
}

/// The kernel loops `node` resolves to.
pub(crate) fn drawn(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<Vec<Step<f64>>> {
    program(doc, node)
        .resolve_with(&doc.var_env::<f64>(), Tol::witness().into(), None, doc)
        .expect("the program resolves")
        .loops
}

/// The centre of the circle that kernel loop `at` of `node` is.
pub(crate) fn centre(doc: &ProfileDoc, node: RecipeNodeId, at: usize) -> [f64; 2] {
    match drawn(doc, node)[at].as_slice() {
        [Step::Circle { centre, .. }] => [centre.x, centre.y],
        other => panic!("a circle: {other:?}"),
    }
}

pub(crate) fn close_to([x, y]: [f64; 2], [u, v]: [f64; 2]) {
    assert!(
        (x - u).abs() < 1e-12 && (y - v).abs() < 1e-12,
        "{x}, {y} is not {u}, {v}"
    );
}

/// Why `node` refuses at evaluation.
pub(crate) fn why(doc: &ProfileDoc, node: RecipeNodeId) -> NodeErrorKind {
    let ev = fixture::run(doc, &EvalOptions::default());
    let error = fixture::own_failure(&ev, node).expect("the node refuses");
    error.kind.clone()
}

/// The slot, on a 6 by 2 plate: `start` at (0, 0), a leg to (6, 0), an arc
/// about (5.25, 1) to (6, 2), a leg to (0, 2) and an arc home.
pub(crate) fn slot() -> LoopF {
    LoopProgram::Chain(vec![
        start(len2([0.0, 0.0])),
        to(len2([6.0, 0.0])),
        arc(ProgramTarget::Point(len2([6.0, 2.0]).into()), 0.5),
        to(len2([0.0, 2.0])),
        arc(ProgramTarget::Start, 0.5),
    ])
}

/// The slot, with a circle of radius `r` about each read.
pub(crate) fn slot_and(reads: &[(Def, f64)]) -> AuthoredNode {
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
    let applied = editor_core::apply(
        &doc,
        &set(p, vec![straight(close()), hole], without.clone()),
        Tol::witness(),
    )
    .expect("a step is dropped under its readers");
    let said: Vec<_> = (applied.maintenance.iter())
        .filter_map(|m| match m {
            Maintenance::StrandedPoint { node, slot, step } => Some((node.id(), *slot, *step)),
            _ => None,
        })
        .collect();
    assert_eq!(said, vec![(p, seat, read)]);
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
    let (mended, _) = step(applied.doc, write);
    assert_eq!(centre(&mended, p, 1), [3.0, 1.0]);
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

/// **A loop's first piece starts where the loop's own later steps read it**
/// before a plain closing leg, but not where a fillet that ends at `Start`
/// retrims that piece. There the recourse is the loop's entry, which
/// resolves.
#[test]
fn a_seam_fillet_alone_refuses_the_first_pieces_start() {
    // An arc about the read point, in the loop that reads it.
    let triangle = |read: Def, closing: Vec<ProgramStep<Formula>>| {
        let mut steps = vec![
            start(len2([1.0, 0.0])),
            to(len2([5.0, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Center {
                c: read.into(),
                winding: ArcSweep::Ccw,
                target: ProgramTarget::Point(len2([3.4, 3.2]).into()),
            }),
        ];
        steps.extend(closing);
        profile(vec![LoopProgram::Chain(steps)])
    };
    let first = || Def::vertex(leg(at(0, 1)));
    let plain = || vec![close()];
    let seam = || {
        vec![
            to(len2([0.0, 4.0])),
            ProgramStep::Toward {
                dx: scl(0.0),
                dy: scl(-1.0),
            },
            ProgramStep::Fillet(len(0.25)),
            ProgramStep::CloseTo,
        ]
    };
    let (doc, p) = insert(empty(), triangle(first(), plain()));
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(ev.usable(p).is_ok(), "{:?}", fixture::own_failure(&ev, p));

    let moved = fault_of(&empty(), &insertion(triangle(first(), seam())));
    assert!(
        matches!(moved, PointFault::SeamMovesStart { .. }),
        "{moved:?}"
    );
    assert!(moved.recourse().contains("entry"));
    let (doc, p) = insert(empty(), triangle(Def::entry(at(0, 0)), seam()));
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(ev.usable(p).is_ok(), "{:?}", fixture::own_failure(&ev, p));
}

/// **A leg that ends at its own loop's entry by a read refuses**: a loop
/// closes at `Start`, and a read of the entry is one more point.
#[test]
fn a_leg_does_not_close_its_loop_by_a_read() {
    let to_the_entry = |def: Def| {
        fault(vec![LoopProgram::Chain(vec![
            start(len2([0.0, 0.0])),
            to(len2([4.0, 0.0])),
            to(len2([0.0, 3.0])),
            to(def),
        ])])
    };
    for def in [Def::entry(at(0, 0)), Def::vertex(leg(at(0, 1)))] {
        assert!(matches!(to_the_entry(def), PointFault::ClosesByRead { .. }));
    }
}

/// **An ellipse's arc has a centre, as a circle's has**, and so has a
/// whole one.
#[test]
fn a_centre_is_read_off_an_ellipse() {
    let ellipse = LoopProgram::Ellipse {
        centre: len2([2.0, 1.0]).into(),
        along: [scl(1.0), scl(0.0)],
        a: len(3.0),
        b: len(2.0),
    };
    let read = Def::centre(PieceRead::new(at(0, 0), PieceRole::Piece(0)));
    let (doc, p) = insert(empty(), profile(vec![ellipse, circle(read, 0.5)]));
    close_to(centre(&doc, p, 1), [2.0, 1.0]);
}

/// A block over `k`, whose body is `body`.
pub(crate) fn each(k: VarId, body: LoopF) -> LoopF {
    LoopProgram::Each {
        index: Formula::var(k, Dimension::Count),
        body: Box::new(body),
    }
}

/// The point `x` at `3 k`, `y` at zero.
pub(crate) fn along_the_row(k: VarId) -> [Formula; 2] {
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
}

/// **A replay that refuses is the profile's own refusal**, whatever reads
/// the piece past it.
#[test]
fn a_read_past_a_step_that_refuses_leaves_the_refusal_its_own() {
    let mut chain = match slot() {
        LoopProgram::Chain(steps) => steps,
        _ => unreachable!(),
    };
    // `tangent` straight after `start` has no piece to continue.
    chain.insert(1, ProgramStep::Tangent);
    let read = circle(Def::centre(leg(at(0, 3))), 0.5);
    let (doc, p) = insert(empty(), profile(vec![LoopProgram::Chain(chain), read]));
    let own = why(&doc, p);
    assert!(
        matches!(own, NodeErrorKind::ProfileReplay { loop_: 0, .. }),
        "{own:?}"
    );
}

/// **A path's step reads its own earlier piece** too.
#[test]
fn a_path_reads_an_earlier_piece_of_its_own() {
    let bend = LoopProgram::Chain(vec![
        start(len2([0.0, 0.0])),
        arc(ProgramTarget::Point(len2([4.0, 0.0]).into()), 0.5),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: Def::centre(leg(at(0, 1))).into(),
            winding: ArcSweep::Ccw,
            target: ProgramTarget::Point(Def::vertex(leg(at(0, 1))).into()),
        }),
    ]);
    let path = Node::Path(ProfileProgram {
        loops: vec![bend],
        ids: Vec::new(),
        on: None,
    });
    // The target is the chain's own entry, which closes no path.
    assert!(matches!(
        fault_of(&empty(), &insertion(path)),
        PointFault::ClosesByRead { .. }
    ));
    let bend = LoopProgram::Chain(vec![
        start(len2([0.0, 0.0])),
        arc(ProgramTarget::Point(len2([4.0, 0.0]).into()), 0.5),
        to(Def::centre(leg(at(0, 1)))),
    ]);
    let path = Node::Path(ProfileProgram {
        loops: vec![bend],
        ids: Vec::new(),
        on: None,
    });
    let (doc, p) = insert(empty(), path);
    let steps = &drawn(&doc, p)[0];
    let Step::LineTo(profile::Target::Point(Point2 { x, .. })) = steps[2] else {
        panic!("{:?}", steps[2])
    };
    assert!((x - 2.0).abs() < 1e-12);
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(ev.usable(p).is_ok(), "{:?}", fixture::own_failure(&ev, p));
}
