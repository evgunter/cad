//! **Reviewer probes for PR 11480** (a step's point argument is one read
//! of a `Point2`). A binary of its own, so that it builds without the
//! whole suite: the shared helper trees and the unit's own rows are
//! mounted here by path. Run with
//! `cargo test -p editor-core --test review_r2`.
//!
//! Three rows are red at the reviewed head, each a finding of the
//! review: `a_split_and_an_inline_carry_a_shared_point_as_one`,
//! `one_coordinate_moved_on_a_shared_point_as_the_path_editor_writes_it`
//! and `a_named_point_one_step_reads_moved_as_the_path_editor_writes_it`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    unused_imports,
    unreachable_pub
)]

#[path = "../tests/corpus/mod.rs"]
mod corpus;
#[path = "../tests/fixture/mod.rs"]
mod fixture;
#[path = "../tests/wire/mod.rs"]
mod wire;

/// The unit's own rows, for the planted faults.
#[path = "../tests/a_point_argument_is_one_read.rs"]
mod pr;

use editor_core::test_support::as_written;
use editor_core::{
    AuthoredNode, Dimension, DocEdit, DrawnOn, EditError, EvalOptions, Formula, FreeValue, FreeVar,
    LoopProgram, Maintenance, Node, Operand, OperandSlot, PersistError, PointArg, Pose2Def,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    SketchAxis, SlotId, SlotValue, SnapshotError, StepArg, VarDecl, VarId, VarKind, VarName, load,
    save,
};
use fixture::{insert, len, len2, step};
use geom_core::Tol;

fn empty(seed: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(seed, Tol::witness())
}

fn name(text: &str) -> VarName {
    VarName::new(text).unwrap()
}

fn circle(centre: impl Into<Operand>, radius: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: centre.into(),
        radius: len(radius),
    }
}

fn profile(loops: Vec<LoopProgram<Formula>>, frame: Option<VarId>) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: frame.map(|frame| DrawnOn {
            frame: Operand::Var(frame),
            faces: Vec::new(),
        }),
    })
}

fn extrude(of: RecipeNodeId) -> AuthoredNode {
    Node::Extrude {
        profile: of.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    }
}

fn seat(loop_: u32, step: u32, arg: PointArg) -> OperandSlot {
    OperandSlot::Point { loop_, step, arg }
}

fn at(loop_: u32, step: u32, arg: StepArg) -> SlotId {
    SlotId::Profile { loop_, step, arg }
}

fn point_at(doc: &ProfileDoc, node: RecipeNodeId, seat: OperandSlot) -> VarId {
    doc.slot(node, SlotId::Operand(seat)).expect("a point")
}

fn named(doc: ProfileDoc, var: VarId, text: &str) -> ProfileDoc {
    step(
        doc,
        DocEdit::RenameVar {
            var: var.into(),
            name: Some(name(text)),
        },
    )
    .0
}

fn set(node: RecipeNodeId, slot: SlotId, value: impl Into<SlotValue>) -> DocEdit<ProfileProgram> {
    DocEdit::SetParam {
        node,
        slot,
        value: value.into(),
        fresh: Vec::new(),
    }
}

fn try_apply(
    doc: &ProfileDoc,
    edit: &DocEdit<ProfileProgram>,
) -> Result<editor_core::Applied<ProfileProgram>, EditError> {
    editor_core::apply(doc, edit, Tol::witness())
}

fn insertion(node: AuthoredNode) -> DocEdit<ProfileProgram> {
    DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    }
}

fn declare(doc: ProfileDoc, text: &str, def: VarDecl) -> (ProfileDoc, VarId) {
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(text),
            def,
        },
    );
    let var = doc.var_named(text).unwrap();
    (doc, var)
}

fn world_frame(doc: ProfileDoc) -> (ProfileDoc, VarId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    (doc, frame)
}

fn length(value: f64) -> VarDecl {
    VarDecl::Free(FreeVar::continuous(Dimension::Length, value))
}

/// The axis and the radius of each round wall of `node`'s body, wider
/// first, or the node's own failure said.
fn walls_of(
    ev: &editor_core::Evaluation<f64>,
    node: RecipeNodeId,
) -> Result<Vec<([f64; 2], f64)>, String> {
    let value = ev
        .usable(node)
        .map_err(|_| format!("{:?}", fixture::own_failure(ev, node)))?;
    let editor_core::ValuePayload::Body(body) = &value.payload else {
        panic!("a body")
    };
    let body = body.body();
    let mut walls: Vec<([f64; 2], f64)> = body
        .faces()
        .filter_map(|(f, _)| match body.face_surface(f).ok()? {
            topo::Surface::Cylinder { frame, radius, .. } => {
                let at = frame.origin();
                Some(([at.x, at.y], radius.get()))
            }
            _ => None,
        })
        .collect();
    walls.sort_by(|a, b| b.1.total_cmp(&a.1));
    walls.dedup();
    Ok(walls)
}

fn walls(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<([f64; 2], f64)> {
    let ev = fixture::run(doc, &EvalOptions::default());
    walls_of(&ev, node).unwrap_or_else(|said| panic!("{said}"))
}

fn near(a: &[([f64; 2], f64)], b: &[([f64; 2], f64)]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|((p, r), (q, s))| {
            (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9 && (r - s).abs() < 1e-9
        })
}

// ---------------------------------------------------------------------
// Use: a pie slice whose apex and whose arc's centre are one named point,
// and a pin about the same point in another profile on the same frame.
// ---------------------------------------------------------------------

struct Pie {
    doc: ProfileDoc,
    log: Vec<DocEdit<ProfileProgram>>,
    pie: RecipeNodeId,
    pin: RecipeNodeId,
    slice: RecipeNodeId,
    peg: RecipeNodeId,
    q: VarId,
    qx: VarId,
    w: VarId,
}

fn pie() -> Pie {
    let mut log = Vec::new();
    let mut doc = empty("review-r2-pie");
    let mut push = |doc: &mut ProfileDoc, edit: DocEdit<ProfileProgram>| {
        let applied = try_apply(doc, &edit).unwrap_or_else(|e| panic!("{e:?}"));
        log.push(edit);
        *doc = applied.doc;
        applied.record.minted
    };
    push(
        &mut doc,
        DocEdit::DeclareVar {
            name: name("qx"),
            def: length(6.0),
        },
    );
    push(
        &mut doc,
        DocEdit::DeclareVar {
            name: name("w"),
            def: length(10.0),
        },
    );
    let qx = doc.var_named("qx").unwrap();
    let w = doc.var_named("w").unwrap();
    let x = || Formula::named(name("qx"), Dimension::Length);
    let y = || {
        Formula::mul(
            Formula::named(name("w"), Dimension::Length),
            Formula::scalar(0.5).unwrap(),
        )
        .unwrap()
    };
    push(
        &mut doc,
        DocEdit::DeclareVar {
            name: name("q"),
            def: VarDecl::Point2([x(), y()]),
        },
    );
    let q = doc.var_named("q").unwrap();
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let datum = push(
        &mut doc,
        insertion(Node::datum(Operand::Var(VarId::WORLD), bundle)),
    )
    .unwrap();
    let frame = doc.output(datum, 0).unwrap();
    let plus = |f: Formula, d: f64| Formula::add(f, len(d)).unwrap();
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start(Operand::Name(name("q"))),
        ProgramStep::LineTo(ProgramTarget::Point([plus(x(), 4.0), y()].into())),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: Operand::Var(q),
            winding: geom_core::ArcSweep::Ccw,
            target: ProgramTarget::Point([x(), plus(y(), 4.0)].into()),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let pie = push(&mut doc, insertion(profile(vec![chain], Some(frame)))).unwrap();
    let pin = push(
        &mut doc,
        insertion(profile(vec![circle(Operand::Var(q), 1.0)], Some(frame))),
    )
    .unwrap();
    let slice = push(&mut doc, insertion(extrude(pie))).unwrap();
    let peg = push(&mut doc, insertion(extrude(pin))).unwrap();
    Pie {
        doc,
        log,
        pie,
        pin,
        slice,
        peg,
        q,
        qx,
        w,
    }
}

/// Three steps in two profiles read one point driven by two named
/// lengths; it evaluates, follows its drivers, survives save, load and
/// replay, and an incremental evaluation after an edit agrees with a
/// fresh one.
#[test]
fn use_a_pie_and_a_pin_about_one_point() {
    let Pie {
        doc,
        log,
        pie,
        pin,
        slice,
        peg,
        q,
        qx,
        w,
    } = pie();
    eprintln!("slots(pie) = {:?}", doc.slots(pie));
    eprintln!("slots(pin) = {:?}", doc.slots(pin));
    assert_eq!(point_at(&doc, pie, seat(0, 0, PointArg::Point)), q);
    assert_eq!(point_at(&doc, pie, seat(0, 2, PointArg::Center)), q);
    assert_eq!(point_at(&doc, pin, seat(0, 0, PointArg::Center)), q);
    let prior = fixture::run(&doc, &EvalOptions::default());
    eprintln!("slice walls = {:?}", walls_of(&prior, slice));
    assert!(near(
        &walls_of(&prior, slice).unwrap(),
        &[([6.0, 5.0], 4.0)]
    ));
    assert!(near(&walls_of(&prior, peg).unwrap(), &[([6.0, 5.0], 1.0)]));

    // Counts: q thrice, each coordinate once.
    let numbers = doc.definition_reads(q);
    eprintln!("definition_reads(q) = {numbers:?}");
    let counts = doc.reader_counts();
    assert_eq!(counts.get(&q), Some(&3));
    eprintln!(
        "the_slot_reading(x) = {:?}; first_reader(x) = {:?}",
        doc.the_slot_reading(numbers[0]),
        doc.first_reader(numbers[0])
    );
    assert_eq!(doc.var_readers(q), vec![pie, pin]);

    // Driven by the names.
    let moved = step(
        doc.clone(),
        DocEdit::SetVarValue {
            var: qx.into(),
            value: FreeValue::Continuous(5.0),
        },
    )
    .0;
    let again = fixture::run_with_prior(&moved, &prior);
    let fresh = fixture::run(&moved, &EvalOptions::default());
    for ev in [&again, &fresh] {
        assert!(near(&walls_of(ev, slice).unwrap(), &[([5.0, 5.0], 4.0)]));
        assert!(near(&walls_of(ev, peg).unwrap(), &[([5.0, 5.0], 1.0)]));
    }
    let taller = step(
        moved,
        DocEdit::SetVarValue {
            var: w.into(),
            value: FreeValue::Continuous(8.0),
        },
    )
    .0;
    assert!(near(&walls(&taller, peg), &[([5.0, 4.0], 1.0)]));
    assert!(near(&walls(&taller, slice), &[([5.0, 4.0], 4.0)]));

    // Save, load, replay.
    let text = save(&doc, Tol::witness()).unwrap();
    let back = load(&text, Tol::witness()).unwrap();
    assert!(back == doc, "load(save) is the document");
    assert_eq!(save(&back, Tol::witness()).unwrap(), text);
    let replayed = ProfileDoc::replay(doc.id(), &log, Tol::witness()).unwrap();
    assert!(replayed == doc, "the log replays to the document");
    assert_eq!(point_at(&back, pin, seat(0, 0, PointArg::Center)), q);

    // A coordinate written at the pin's address moves the pie's apex and
    // its arc's centre too; the arc's ends were written off `qx`, so the
    // pie now refuses, and it says where.
    let slot = at(0, 0, PointArg::Center.x());
    let applied = try_apply(&doc, &set(pin, slot, len(5.5))).unwrap();
    eprintln!("maintenance = {:?}", applied.maintenance);
    assert!(applied.doc.var(qx).is_some(), "the name it read is kept");
    assert_eq!(applied.doc.reader_counts().get(&q), Some(&3));
    let ev = fixture::run_with_prior(&applied.doc, &prior);
    assert!(near(&walls_of(&ev, peg).unwrap(), &[([5.5, 5.0], 1.0)]));
    eprintln!("pie after its apex moved alone: {:?}", walls_of(&ev, slice));
    assert!(
        walls_of(&ev, slice).is_err(),
        "the arc is no longer about q"
    );

    // Delete one reader: the others keep the point.
    let gone = try_apply(&doc, &DocEdit::DeleteNode { id: peg })
        .unwrap()
        .doc;
    let gone = try_apply(&gone, &DocEdit::DeleteNode { id: pin }).unwrap();
    eprintln!("deleting pin: {:?}", gone.maintenance);
    assert_eq!(gone.doc.reader_counts().get(&q), Some(&2));
    assert!(near(&walls(&gone.doc, slice), &[([6.0, 5.0], 4.0)]));
}

// ---------------------------------------------------------------------
// Counting, with one node reading one point twice.
// ---------------------------------------------------------------------

struct Bore {
    doc: ProfileDoc,
    p: RecipeNodeId,
    tube: RecipeNodeId,
    c: VarId,
}

fn bore(seed: &str) -> Bore {
    let (doc, c) = declare(empty(seed), "c", VarDecl::Point2(len2([0.5, -0.25])));
    let both = vec![circle(Operand::Var(c), 2.0), circle(Operand::Var(c), 1.0)];
    let (doc, p) = insert(doc, profile(both, None));
    let (doc, tube) = insert(doc, extrude(p));
    Bore { doc, p, tube, c }
}

#[test]
fn one_node_reading_one_point_twice_counts_each_number_once() {
    let Bore { doc, p, tube, c } = bore("review-r2-twice");
    let [x, y] = doc.definition_reads(c)[..] else {
        panic!("two coordinates")
    };
    let slots = doc.slots(p);
    eprintln!("slots = {slots:?}");
    let listed = |var| {
        slots
            .iter()
            .filter(|&&slot| doc.slot(p, slot) == Some(var))
            .count()
    };
    assert_eq!((listed(x), listed(y)), (2, 2), "an address at each reader");
    let counts = doc.reader_counts();
    assert_eq!(
        [c, x, y].map(|v| counts.get(&v).copied().unwrap_or(0)),
        [2, 1, 1]
    );
    assert_eq!(doc.var_readers(x), vec![p], "the node once");
    assert_eq!(doc.the_slot_reading(x), None, "two seats read its point");
    assert_eq!(
        doc.first_reader(x),
        Some((p, at(0, 0, PointArg::Center.x())))
    );
    let free: Vec<VarId> = doc.free_vars().map(|(id, _)| id).collect();
    eprintln!("free vars = {free:?}");
    assert_eq!(free.len(), 5, "x, y, two radii and the distance");
    assert_eq!(
        doc.free_reads()[&tube].iter().filter(|&&v| v == x).count(),
        1
    );

    // One reader goes (the program drops its second loop): nothing of the
    // point goes with it.
    let one = DocEdit::SetProgram {
        node: p,
        loops: vec![circle(Operand::Var(c), 2.0)],
        ids: vec![vec![None]],
        fresh: Vec::new(),
    };
    let applied = try_apply(&doc, &one).unwrap();
    eprintln!("dropping a reader: {:?}", applied.maintenance);
    let counts = applied.doc.reader_counts();
    assert_eq!(
        [c, x, y].map(|v| counts.get(&v).copied().unwrap_or(0)),
        [1, 1, 1]
    );
    assert!(
        applied.maintenance.iter().all(|row| !matches!(row,
            Maintenance::AnonymousVarRemoved { var, .. } if [x, y].contains(&var.id()))),
        "{:?}",
        applied.maintenance
    );

    // One reader taken off the point by writing its seat whole.
    let written: Operand = len2([7.0, 7.0]).into();
    let own = set(p, SlotId::Operand(seat(1, 0, PointArg::Center)), written);
    let applied = try_apply(&doc, &own).unwrap();
    let other = point_at(&applied.doc, p, seat(1, 0, PointArg::Center));
    assert_ne!(other, c);
    assert_eq!(point_at(&applied.doc, p, seat(0, 0, PointArg::Center)), c);
    assert_eq!(applied.doc.reader_counts().get(&c), Some(&1));
    eprintln!("re-pointed: structural = {}", applied.record.structural);
}

/// A coordinate that is a named variable, written over at a reader's
/// address: the name stays, and every reader moves.
#[test]
fn writing_over_a_named_coordinate_at_an_address_keeps_the_name() {
    let (doc, w) = declare(empty("review-r2-named-coordinate"), "w", length(0.5));
    let at_w = [Formula::var(w, Dimension::Length), len(-0.25)];
    let (doc, c) = declare(doc, "c", VarDecl::Point2(at_w));
    let both = vec![circle(Operand::Var(c), 2.0), circle(Operand::Var(c), 1.0)];
    let (doc, p) = insert(doc, profile(both, None));
    let (doc, tube) = insert(doc, extrude(p));
    assert_eq!(doc.slot(p, at(1, 0, PointArg::Center.x())), Some(w));
    eprintln!("the_slot_reading(w) = {:?}", doc.the_slot_reading(w));
    let applied = try_apply(&doc, &set(p, at(1, 0, PointArg::Center.x()), len(3.0))).unwrap();
    eprintln!("maintenance = {:?}", applied.maintenance);
    assert!(applied.doc.var(w).is_some(), "w is a named variable still");
    assert_ne!(applied.doc.slot(p, at(0, 0, PointArg::Center.x())), Some(w));
    assert!(near(
        &walls(&applied.doc, tube),
        &[([3.0, -0.25], 2.0), ([3.0, -0.25], 1.0)]
    ));
    // And with an expression of the name.
    let four = Formula::mul(
        Formula::var(w, Dimension::Length),
        Formula::scalar(4.0).unwrap(),
    )
    .unwrap();
    let applied = try_apply(&doc, &set(p, at(0, 0, PointArg::Center.y()), four)).unwrap();
    assert!(near(
        &walls(&applied.doc, tube),
        &[([0.5, 2.0], 2.0), ([0.5, 2.0], 1.0)]
    ));
}

// ---------------------------------------------------------------------
// Kinds at the doors.
// ---------------------------------------------------------------------

fn triangle() -> LoopProgram<Formula> {
    LoopProgram::polygon([(0.1, 0.2), (0.4, 0.6), (-0.2, 0.9)]).expect("finite corners")
}

/// A point at a revolve's line seat is refused typed, written in place
/// and by variable; so is a named line redefined as a point.
#[test]
fn a_point_is_no_line_at_the_edit_door() {
    let (doc, c) = declare(
        empty("review-r2-no-line"),
        "c",
        VarDecl::Point2(len2([0.0, 0.0])),
    );
    let (doc, p) = insert(doc, profile(vec![triangle()], None));
    let turn = |axis: Operand| Node::Revolve {
        profile: p.into(),
        axis,
        angle: fixture::ang(core::f64::consts::TAU),
    };
    for (said, axis) in [
        ("by variable", Operand::Var(c)),
        ("in place", Operand::from(len2([0.0, 0.0]))),
    ] {
        match try_apply(&doc, &insertion(turn(axis))) {
            Err(error) => eprintln!("a point at the line seat, {said}: {error:?}"),
            Ok(applied) => {
                let id = applied.record.minted.unwrap();
                let ev = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let ev = fixture::run(&applied.doc, &EvalOptions::default());
                    format!("{:?}", fixture::own_failure(&ev, id))
                }));
                panic!("a point at the line seat was admitted, {said}: {ev:?}");
            }
        }
    }
    // A named line, then redefined as a point.
    let line = Pose2Def::moved(SketchAxis::Y, len2([-1.0, 0.0]), fixture::ang(0.0));
    let (doc, r) = insert(doc, turn(line.into()));
    let l = doc
        .slot(r, SlotId::Operand(OperandSlot::AxisLine))
        .expect("a line");
    let doc = named(doc, l, "axis");
    let redefine = DocEdit::DefineVar {
        var: l.into(),
        def: VarDecl::Point2(len2([1.0, 1.0])),
        fresh: Vec::new(),
    };
    match try_apply(&doc, &redefine) {
        Err(error) => eprintln!("a line redefined as a point: {error:?}"),
        Ok(applied) => {
            eprintln!(
                "ADMITTED: the revolve's line is now a {:?}",
                applied.doc.var(l).map(editor_core::Var::kind)
            );
            let ev = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let ev = fixture::run(&applied.doc, &EvalOptions::default());
                format!("{:?}", fixture::own_failure(&ev, r))
            }));
            panic!("a named line redefined as a point was admitted; evaluation: {ev:?}");
        }
    }
}

/// A point two steps read, redefined as a length; a length a slot reads,
/// redefined as a point.
#[test]
fn a_redefinition_keeps_the_kind_its_readers_read() {
    let Bore { doc, p, tube, c } = bore("review-r2-redefine");
    let as_length = DocEdit::DefineVar {
        var: c.into(),
        def: length(1.0),
        fresh: Vec::new(),
    };
    match try_apply(&doc, &as_length) {
        Err(error) => eprintln!("a read point redefined as a length: {error:?}"),
        Ok(applied) => {
            let ev = fixture::run(&applied.doc, &EvalOptions::default());
            panic!(
                "a read point redefined as a length was admitted: kind {:?}; {:?}; {:?}",
                applied.doc.var(c).map(editor_core::Var::kind),
                fixture::own_failure(&ev, p),
                walls_of(&ev, tube)
            );
        }
    }
    let (doc, d) = declare(doc, "d", length(1.0));
    let (doc, _) = step(
        doc,
        set(tube, SlotId::Distance, Formula::var(d, Dimension::Length)),
    );
    let as_point = DocEdit::DefineVar {
        var: d.into(),
        def: VarDecl::Point2(len2([1.0, 1.0])),
        fresh: Vec::new(),
    };
    match try_apply(&doc, &as_point) {
        Err(error) => eprintln!("a read length redefined as a point: {error:?}"),
        Ok(applied) => {
            let ev = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let ev = fixture::run(&applied.doc, &EvalOptions::default());
                format!("{:?}", fixture::own_failure(&ev, tube))
            }));
            panic!("a read length redefined as a point was admitted; evaluation: {ev:?}");
        }
    }
    // A length at a point's seat.
    let wrong = set(
        p,
        SlotId::Operand(seat(0, 0, PointArg::Center)),
        Operand::Var(d),
    );
    match try_apply(&doc, &wrong) {
        Err(EditError::SlotVarKind { found, .. }) => assert_eq!(found, VarKind::Length),
        other => panic!("{:?}", other.map(|_| ())),
    }
    // A point's coordinate that reads the point's own name cannot be
    // written: a formula reads no point.
    let own = DocEdit::DefineVar {
        var: c.into(),
        def: VarDecl::Point2([Formula::named(name("c"), Dimension::Length), len(0.0)]),
        fresh: Vec::new(),
    };
    match try_apply(&doc, &own) {
        Err(error) => eprintln!("a point reading itself: {error:?}"),
        Ok(_) => panic!("a point whose coordinate reads the point was admitted"),
    }
}

// ---------------------------------------------------------------------
// The load door.
// ---------------------------------------------------------------------

#[test]
fn the_load_door_refuses_each_malformed_point() {
    let (doc, a) = declare(empty("review-r2-load"), "tilt", {
        VarDecl::Free(FreeVar::continuous(Dimension::Angle, 1.0))
    });
    let (doc, d) = declare(doc, "d", length(1.0));
    let (doc, c) = declare(doc, "c", VarDecl::Point2(len2([0.5, -0.25])));
    let both = vec![circle(Operand::Var(c), 2.0), circle(len2([3.0, 3.0]), 1.0)];
    let (doc, p) = insert(doc, profile(both, None));
    let (doc, _) = insert(doc, extrude(p));
    let text = save(&doc, Tol::witness()).unwrap();
    let node = p.0.to_string();
    let id = |v: VarId| v.0.to_string();
    let mut loaded_any = Vec::new();
    let mut said = |what: &str, doctored: String| match load(&doctored, Tol::witness()) {
        Err(error) => eprintln!("{what}: {error:?}"),
        Ok(loaded) => {
            let ev = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let ev = fixture::run(&loaded, &EvalOptions::default());
                format!("{:?}", fixture::own_failure(&ev, p))
            }));
            eprintln!("{what}: LOADED; evaluation: {ev:?}");
            loaded_any.push(what.to_owned());
        }
    };
    let centre = |v: &mut serde_json::Value, loop_: usize, to: serde_json::Value| {
        v["snapshot"]["nodes"][&node]["Profile"]["loops"][loop_]["Circle"]["centre"] = to;
    };
    said(
        "a length at the point's seat",
        wire::doctored(&text, |v| centre(v, 0, id(d).into())),
    );
    said(
        "an id never minted at the point's seat",
        wire::doctored(&text, |v| centre(v, 0, "99999:00000000000abcde".into())),
    );
    said(
        "the previous version's pair at the point's seat",
        wire::doctored(&text, |v| {
            let pair = v["snapshot"]["vars"][id(c)]["def"]["Pose2"]["Written"]["at"].clone();
            centre(v, 0, pair);
        }),
    );
    let coordinate = |v: &mut serde_json::Value, k: usize, to: serde_json::Value| {
        v["snapshot"]["vars"][id(c)]["def"]["Pose2"]["Written"]["at"][k] = to;
    };
    said(
        "an angle for a coordinate",
        wire::doctored(&text, |v| coordinate(v, 1, id(a).into())),
    );
    said(
        "an id never minted for a coordinate",
        wire::doctored(&text, |v| coordinate(v, 0, "99999:00000000000abcde".into())),
    );
    said(
        "the point itself for its coordinate",
        wire::doctored(&text, |v| coordinate(v, 0, id(c).into())),
    );
    said(
        "a point of three coordinates",
        wire::doctored(&text, |v| {
            let at = &mut v["snapshot"]["vars"][id(c)]["def"]["Pose2"]["Written"]["at"];
            let first = at[0].clone();
            at.as_array_mut().unwrap().push(first);
        }),
    );
    // The other circle's unnamed point read by both.
    let other = point_at(&doc, p, seat(1, 0, PointArg::Center));
    said(
        "an unnamed point read twice",
        wire::doctored(&text, |v| centre(v, 0, id(other).into())),
    );
    // A coordinate two points share, unnamed.
    said(
        "an unnamed coordinate two points hold",
        wire::doctored(&text, |v| {
            let x = v["snapshot"]["vars"][id(other)]["def"]["Pose2"]["Written"]["at"][0].clone();
            coordinate(v, 0, x);
        }),
    );
    assert!(loaded_any.is_empty(), "loaded: {loaded_any:?}");
}

// ---------------------------------------------------------------------
// SetProgram, and writing a node again.
// ---------------------------------------------------------------------

#[test]
fn set_program_keeps_and_shares_as_written() {
    let Bore { doc, p, c, .. } = bore("review-r2-set-program");
    let ids = match doc.node(p) {
        Some(Node::Profile(program)) => program.ids.clone(),
        _ => panic!("a profile"),
    };
    let keep: Vec<Vec<Option<editor_core::StepId>>> = ids
        .iter()
        .map(|l| l.iter().copied().map(Some).collect())
        .collect();
    // A third reader, and the order turned round.
    let three = DocEdit::SetProgram {
        node: p,
        loops: vec![
            circle(Operand::Name(name("c")), 1.0),
            circle(Operand::Var(c), 2.0),
            circle(Operand::Var(c), 0.5),
        ],
        ids: vec![keep[1].clone(), keep[0].clone(), vec![None]],
        fresh: Vec::new(),
    };
    let applied = try_apply(&doc, &three).unwrap();
    assert_eq!(applied.doc.reader_counts().get(&c), Some(&3));
    eprintln!("three readers: {:?}", applied.maintenance);

    // The node written again as the document holds it reads the same
    // named point, at both seats.
    let written = as_written(&doc, doc.node(p).unwrap());
    let Node::Profile(program) = &written else {
        panic!("a profile")
    };
    for lp in &program.loops {
        let LoopProgram::Circle { centre, .. } = lp else {
            panic!("a circle")
        };
        assert!(
            matches!(centre, Operand::Var(v) if *v == c),
            "a named point is written by its variable: {centre:?}"
        );
    }
    let mut again = written.clone();
    if let Node::Profile(program) = &mut again {
        program.ids.clear();
    }
    // A free profile's coordinates are its own, so its copy cannot read
    // its point.
    match try_apply(&doc, &insertion(again.clone())) {
        Err(EditError::PointElsewhere { .. }) => {}
        other => panic!("{:?}", other.map(|_| ())),
    }
    // Drawn on a frame, the copy reads the same point.
    let (framed, on) = world_frame(doc.clone());
    let (framed, _) = step(
        framed,
        DocEdit::SetDrawnOn {
            node: p,
            on: Some(DrawnOn {
                frame: Operand::Var(on),
                faces: Vec::new(),
            }),
        },
    );
    if let Node::Profile(program) = &mut again {
        program.on = Some(DrawnOn {
            frame: Operand::Var(on),
            faces: Vec::new(),
        });
    }
    let (copied, copy) = insert(framed, again);
    assert_eq!(point_at(&copied, copy, seat(0, 0, PointArg::Center)), c);
    assert_eq!(copied.reader_counts().get(&c), Some(&4));
}

/// What the path editor writes when one coordinate of a step on a shared
/// point moves (`session::carry_unmoved`): the coordinate that stayed as
/// the variable it read, the other as typed.
#[test]
fn one_coordinate_moved_on_a_shared_point_as_the_path_editor_writes_it() {
    let Bore { doc, p, c, .. } = bore("review-r2-one-moved");
    let ids = match doc.node(p) {
        Some(Node::Profile(program)) => program.ids.clone(),
        _ => panic!("a profile"),
    };
    let keep: Vec<Vec<Option<editor_core::StepId>>> = ids
        .iter()
        .map(|l| l.iter().copied().map(Some).collect())
        .collect();
    let [x, _] = doc.definition_reads(c)[..] else {
        panic!("two coordinates")
    };
    let moved_y: Operand = [Formula::var(x, Dimension::Length), len(9.0)].into();
    let one_moved = DocEdit::SetProgram {
        node: p,
        loops: vec![circle(Operand::Var(c), 2.0), circle(moved_y, 1.0)],
        ids: keep,
        fresh: Vec::new(),
    };
    match try_apply(&doc, &one_moved) {
        Ok(applied) => eprintln!(
            "one coordinate moved on a shared point: admitted; centres {:?} and {:?}",
            point_at(&applied.doc, p, seat(0, 0, PointArg::Center)),
            point_at(&applied.doc, p, seat(1, 0, PointArg::Center)),
        ),
        Err(error) => panic!("one coordinate moved on a shared point: REFUSED {error:?}"),
    }
}

#[test]
fn an_unnamed_point_restated_by_its_variable_is_itself() {
    let two = vec![circle(len2([0.0, 0.0]), 2.0), circle(len2([5.0, 0.0]), 1.0)];
    let (doc, p) = insert(empty("review-r2-restated"), profile(two, None));
    let (a, b) = (
        point_at(&doc, p, seat(0, 0, PointArg::Center)),
        point_at(&doc, p, seat(1, 0, PointArg::Center)),
    );
    let ids = match doc.node(p) {
        Some(Node::Profile(program)) => program.ids.clone(),
        _ => panic!("a profile"),
    };
    let keep = |l: usize| -> Vec<Option<editor_core::StepId>> {
        ids[l].iter().copied().map(Some).collect()
    };
    let same = DocEdit::SetProgram {
        node: p,
        loops: vec![circle(Operand::Var(a), 2.0), circle(Operand::Var(b), 1.0)],
        ids: vec![keep(0), keep(1)],
        fresh: Vec::new(),
    };
    let applied = try_apply(&doc, &same).unwrap();
    assert_eq!(point_at(&applied.doc, p, seat(0, 0, PointArg::Center)), a);
    eprintln!("restated: {:?}", applied.maintenance);
    let swapped = DocEdit::SetProgram {
        node: p,
        loops: vec![circle(Operand::Var(b), 1.0), circle(Operand::Var(a), 2.0)],
        ids: vec![keep(1), keep(0)],
        fresh: Vec::new(),
    };
    let applied = try_apply(&doc, &swapped).unwrap();
    assert_eq!(point_at(&applied.doc, p, seat(0, 0, PointArg::Center)), b);
    assert_eq!(point_at(&applied.doc, p, seat(1, 0, PointArg::Center)), a);
}

// ---------------------------------------------------------------------
// A refusal names the step and the argument.
// ---------------------------------------------------------------------

#[test]
fn a_deleted_coordinate_refuses_at_its_address() {
    let (doc, w) = declare(empty("review-r2-deleted-coordinate"), "w", length(0.5));
    let at_w = [len(1.0), Formula::var(w, Dimension::Length)];
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([4.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(at_w.into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, p) = insert(doc, profile(vec![chain], None));
    let gone = try_apply(&doc, &DocEdit::DeleteVar { var: w.into() }).unwrap();
    let ev = fixture::run(&gone.doc, &EvalOptions::default());
    let error = fixture::own_failure(&ev, p).expect("the profile refuses");
    let said = format!("{error:?}");
    eprintln!("{said}");
    assert!(
        said.contains("Target") && said.contains("step: 2"),
        "at the target of step 2: {said}"
    );
}

// ---------------------------------------------------------------------
// Split and inline carry a shared point as one point.
// ---------------------------------------------------------------------

#[test]
fn a_split_and_an_inline_carry_a_shared_point_as_one() {
    use fixture::resolver::PartStore;
    use fixture::round_trip::{composed, flat, same_up_to_ids};
    use std::sync::Arc;
    let Bore { doc, p, tube, c } = bore("review-r2-split");
    let (doc, placed) = step(
        doc,
        DocEdit::place(
            editor_core::BodyRead::plain(Operand::output(tube, 0)),
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let placed = placed.expect("the placement mints");
    let cut: std::collections::BTreeSet<RecipeNodeId> = [p, tube, placed].into_iter().collect();
    let out = editor_core::split(
        &doc,
        &cut,
        editor_core::DocumentId::derive("review-r2-split-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .unwrap_or_else(|e| panic!("the split is admitted: {e}"));
    let part = &out.part;
    let there = *out.node_map.get(&p).expect("carried");
    let (a, b) = (
        point_at(part, there, seat(0, 0, PointArg::Center)),
        point_at(part, there, seat(1, 0, PointArg::Center)),
    );
    eprintln!(
        "in the part: centres {a:?} and {b:?}, named {:?}; remainder holds c: {}",
        part.var_name(a),
        out.remainder.var(c).is_some()
    );
    eprintln!(
        "  definitions: {:?} / {:?}; names {:?} / {:?}; part variables named: {:?}",
        part.definition_reads(a),
        part.definition_reads(b),
        part.var_name(a),
        part.var_name(b),
        part.var_named("c"),
    );
    if a != b {
        // What the split did to the design: move the named point in the
        // part, and see which circles follow.
        let [x, _] = part.definition_reads(a)[..] else {
            panic!("two coordinates")
        };
        let moved = step(
            part.clone(),
            DocEdit::SetVarValue {
                var: x.into(),
                value: FreeValue::Continuous(3.0),
            },
        )
        .0;
        let _ = moved;
    }
    let one_in_part = a == b;
    let mut store = PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    let store: Arc<dyn editor_core::PartResolver> = Arc::new(store);
    let back = editor_core::inline(&out.remainder, out.instance, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("the part inlines back: {e}"));
    let (nodes, steps) = composed(&doc, &out, &back);
    let round = same_up_to_ids(&doc, &flat(&back), &nodes, &steps);
    let flat = flat(&back);
    let here = *nodes.get(&p).expect("carried");
    let (fa, fb) = (
        point_at(&flat, here, seat(0, 0, PointArg::Center)),
        point_at(&flat, here, seat(1, 0, PointArg::Center)),
    );
    eprintln!(
        "after inline: centres one variable: {}; names {:?} / {:?}; same_up_to_ids: {}",
        fa == fb,
        flat.var_name(fa),
        flat.var_name(fb),
        round
            .as_ref()
            .map_or_else(|e| format!("DIFFERS: {e}"), |()| "holds".to_owned()),
    );
    // Moving the named point after the round trip.
    let [x, _] = flat.definition_reads(fa)[..] else {
        panic!("two coordinates")
    };
    let moved = step(
        flat.clone(),
        DocEdit::SetVarValue {
            var: x.into(),
            value: FreeValue::Continuous(3.0),
        },
    )
    .0;
    let tube_here = *nodes.get(&tube).expect("carried");
    eprintln!(
        "walls after split+inline, c.x = 3: {:?}",
        walls(&moved, tube_here)
    );
    assert!(one_in_part, "one point in the part");
    assert!(fa == fb, "one point after the round trip");
    round.unwrap_or_else(|e| panic!("inline(split(d)) is d up to ids:\n{e}"));
}

/// The same, the two readers in two profiles on one frame.
#[test]
fn a_split_carries_a_point_two_profiles_share_as_one() {
    let (doc, c) = declare(
        empty("review-r2-split-two"),
        "c",
        VarDecl::Point2(len2([0.5, -0.25])),
    );
    let (doc, on) = world_frame(doc);
    let datum = doc
        .ids()
        .into_iter()
        .find(|&id| matches!(doc.node(id), Some(n) if doc.output(id, 0) == Some(on) && !matches!(n, Node::Profile(_))))
        .expect("the datum");
    let (doc, p1) = insert(doc, profile(vec![circle(Operand::Var(c), 2.0)], Some(on)));
    let (doc, p2) = insert(doc, profile(vec![circle(Operand::Var(c), 1.0)], Some(on)));
    let (doc, e1) = insert(doc, extrude(p1));
    let (doc, e2) = insert(doc, extrude(p2));
    let mut cut: std::collections::BTreeSet<RecipeNodeId> =
        [datum, p1, p2, e1, e2].into_iter().collect();
    let mut doc = doc;
    for e in [e1, e2] {
        let (next, placed) = step(
            doc,
            DocEdit::place(
                editor_core::BodyRead::plain(Operand::output(e, 0)),
                Operand::Var(VarId::WORLD),
                editor_core::stand().bundle(),
            ),
        );
        cut.insert(placed.expect("the placement mints"));
        doc = next;
    }
    let out = match editor_core::split(
        &doc,
        &cut,
        editor_core::DocumentId::derive("review-r2-split-two-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    ) {
        Ok(out) => out,
        Err(error) => {
            eprintln!("NOT SETTLED: the split of two profiles refuses: {error}");
            return;
        }
    };
    let part = &out.part;
    let at_part = |p| {
        point_at(
            part,
            *out.node_map.get(&p).expect("carried"),
            seat(0, 0, PointArg::Center),
        )
    };
    eprintln!(
        "two profiles: centres {:?} and {:?}, named {:?} / {:?}",
        at_part(p1),
        at_part(p2),
        part.var_name(at_part(p1)),
        part.var_name(at_part(p2))
    );
    assert_eq!(at_part(p1), at_part(p2), "one point in the part");
}

/// The same edit on a named point one step reads, and with both
/// coordinates moved.
#[test]
fn a_named_point_one_step_reads_moved_as_the_path_editor_writes_it() {
    let (doc, p) = insert(
        empty("review-r2-one-reader"),
        profile(vec![circle(len2([0.5, -0.25]), 2.0)], None),
    );
    let c = point_at(&doc, p, seat(0, 0, PointArg::Center));
    let doc = named(doc, c, "c");
    let ids = match doc.node(p) {
        Some(Node::Profile(program)) => program.ids.clone(),
        _ => panic!("a profile"),
    };
    let keep: Vec<Vec<Option<editor_core::StepId>>> = ids
        .iter()
        .map(|l| l.iter().copied().map(Some).collect())
        .collect();
    let [x, _] = doc.definition_reads(c)[..] else {
        panic!("two coordinates")
    };
    let one: Operand = [Formula::var(x, Dimension::Length), len(9.0)].into();
    let edit = |centre: Operand| DocEdit::SetProgram {
        node: p,
        loops: vec![circle(centre, 2.0)],
        ids: keep.clone(),
        fresh: Vec::new(),
    };
    let said = match try_apply(&doc, &edit(one)) {
        Ok(_) => "admitted".to_owned(),
        Err(error) => format!("REFUSED {error:?}"),
    };
    eprintln!("one coordinate of a named point with one reader: {said}");
    let both = try_apply(&doc, &edit(len2([8.0, 9.0]).into())).unwrap();
    eprintln!(
        "both coordinates: the step reads c: {}; c is held: {}; {:?}",
        point_at(&both.doc, p, seat(0, 0, PointArg::Center)) == c,
        both.doc.var(c).is_some(),
        both.maintenance
    );
    assert!(said == "admitted", "{said}");
}
