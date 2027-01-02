//! **A step's point argument is one read of a `Point2` variable**
//! (DESIGN `[variables.poses]`, PATHS-DESIGN §1b): a written `(x, y)`
//! mints an unnamed point of two `Length`s, and naming it lets another
//! step in the same coordinates read it. The rows hold that a point two
//! steps read is one point, whichever address it is moved at; that its
//! numbers are each one number however many addresses they have; what
//! goes with a reader and what stays; and what each door refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::resolver::PartStore;
use crate::fixture::{self, insert, len, len2, step};
use editor_core::test_support::as_written;
use editor_core::{
    AuthoredNode, Dimension, DocEdit, DrawnOn, EditError, EvalOptions, Formula, FreeValue, FreeVar,
    LoopEntry, LoopProgram, Maintenance, Node, Operand, OperandSlot, PersistError, PointArg,
    Pose2Def, ProfileDoc, ProfileProgram, ProgramArcData, ProgramRefusal, ProgramStep,
    ProgramTarget, RecipeNodeId, SlotId, SlotValue, SnapshotError, StraySeat, VarDecl, VarId,
    VarKind, VarName, load, save,
};
use geom_core::Tol;

const AT: [f64; 2] = [0.5, -0.25];

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("a_point_argument_is_one_read", Tol::witness())
}

fn name(text: &str) -> VarName {
    VarName::new(text).unwrap()
}

fn circle(centre: impl Into<Operand>, radius: f64) -> LoopEntry<Formula> {
    circled(centre, radius).into()
}

fn circled(centre: impl Into<Operand>, radius: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: centre.into(),
        radius: len(radius),
    }
}

fn profile(loops: Vec<LoopEntry<Formula>>, frame: Option<VarId>) -> AuthoredNode {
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

/// The seat of the centre of the circle that is loop `loop_`.
fn centre(loop_: u32) -> OperandSlot {
    OperandSlot::Point {
        loop_,
        step: 0,
        arg: PointArg::Center,
    }
}

/// The address of that centre's x, or of its y.
fn coordinate(loop_: u32, arg: editor_core::StepArg) -> SlotId {
    SlotId::Profile {
        loop_,
        step: 0,
        arg,
    }
}

/// The point `node` reads at `seat`.
fn point_at(doc: &ProfileDoc, node: RecipeNodeId, seat: OperandSlot) -> VarId {
    doc.slot(node, SlotId::Operand(seat)).expect("a point")
}

fn named(doc: ProfileDoc, var: VarId, text: &str) -> ProfileDoc {
    let edit = DocEdit::RenameVar {
        var: var.into(),
        name: Some(name(text)),
    };
    step(doc, edit).0
}

fn set(node: RecipeNodeId, slot: SlotId, value: impl Into<SlotValue>) -> DocEdit<ProfileProgram> {
    DocEdit::SetParam {
        node,
        slot,
        value: value.into(),
        fresh: Vec::new(),
    }
}

fn refused(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> EditError {
    match editor_core::apply(doc, edit, Tol::witness()) {
        Err(error) => error,
        Ok(_) => panic!("the edit is refused"),
    }
}

fn insertion(node: AuthoredNode) -> DocEdit<ProfileProgram> {
    DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    }
}

/// A world datum's frame.
fn frame(doc: ProfileDoc) -> (ProfileDoc, VarId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    (doc, frame)
}

/// **A bore**: two circles about one named point `c`, extruded to a tube.
struct Bore {
    doc: ProfileDoc,
    profile: RecipeNodeId,
    tube: RecipeNodeId,
    c: VarId,
}

fn bore() -> Bore {
    let (doc, p) = insert(empty(), profile(vec![circle(len2(AT), 2.0)], None));
    let c = point_at(&doc, p, centre(0));
    let doc = named(doc, c, "c");
    let (doc, _) = step(
        doc,
        DocEdit::SetProgram {
            node: p,
            loops: vec![
                circle(Operand::Var(c), 2.0),
                circle(Operand::Name(name("c")), 1.0),
            ],
            ids: vec![vec![None], vec![None]],
            fresh: Vec::new(),
        },
    );
    let (doc, tube) = insert(doc, extrude(p));
    Bore {
        doc,
        profile: p,
        tube,
        c,
    }
}

/// The axis and the radius of each wall of the tube, wider first.
fn walls(doc: &ProfileDoc, tube: RecipeNodeId) -> Vec<([f64; 2], f64)> {
    let ev = fixture::run(doc, &EvalOptions::default());
    let value = ev
        .usable(tube)
        .unwrap_or_else(|_| panic!("{:?}", fixture::own_failure(&ev, tube)));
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
    walls
}

/// **Moving the point moves both circles**: by its number's own id, and
/// by writing the number at the address it has at either reader. Red if
/// a reader holds a copy, or a write at one address leaves the other's.
#[test]
fn moving_the_point_a_bore_reads_moves_both_circles() {
    let Bore {
        doc,
        profile,
        tube,
        c,
    } = bore();
    assert_eq!(walls(&doc, tube), vec![(AT, 2.0), (AT, 1.0)]);
    let x = |doc: &ProfileDoc, loop_| {
        doc.slot(profile, coordinate(loop_, PointArg::Center.x()))
            .expect("the centre's x")
    };
    assert_eq!(x(&doc, 0), x(&doc, 1), "one number at two addresses");

    let (by_id, _) = step(
        doc.clone(),
        DocEdit::SetVarValue {
            var: x(&doc, 0).into(),
            value: FreeValue::Continuous(3.0),
        },
    );
    let moved = vec![([3.0, AT[1]], 2.0), ([3.0, AT[1]], 1.0)];
    assert_eq!(walls(&by_id, tube), moved);

    for loop_ in [0, 1] {
        let slot = coordinate(loop_, PointArg::Center.x());
        let applied = editor_core::apply(&doc, &set(profile, slot, len(3.0)), Tol::witness())
            .expect("a coordinate is written at a reader's address");
        assert_eq!(walls(&applied.doc, tube), moved, "written at loop {loop_}");
        let point = |doc: &ProfileDoc, l| point_at(doc, profile, centre(l));
        assert_eq!(point(&applied.doc, 0), c, "the point is the one it was");
        assert_eq!(point(&applied.doc, 1), c, "at both");
        assert!(!applied.record.structural, "a coordinate is a number");
        // The number the write replaced goes, once.
        assert!(
            matches!(&applied.maintenance[..],
                [Maintenance::AnonymousVarRemoved { var, .. }] if var.id() == x(&doc, 0)),
            "{:?}",
            applied.maintenance
        );
    }
}

/// **An unnamed point has one reader**: a second is refused at the edit
/// door, and at the load door.
#[test]
fn an_unnamed_points_second_reader_is_refused_at_both_doors() {
    let two = vec![circle(len2(AT), 2.0), circle(len2(AT), 1.0)];
    let (doc, p) = insert(empty(), profile(two, None));
    let (a, b) = (point_at(&doc, p, centre(0)), point_at(&doc, p, centre(1)));
    assert_ne!(a, b, "a point written twice is two points");
    let share = set(p, SlotId::Operand(centre(1)), Operand::Var(a));
    match refused(&doc, &share) {
        EditError::SharedVarNeedsName { var } => assert_eq!(var.id(), a),
        other => panic!("{other:?}"),
    }
    let text = save(&doc, Tol::witness()).unwrap();
    let doctored = crate::wire::doctored(&text, |v| {
        let loops = &mut v["snapshot"]["nodes"][p.0.to_string()]["Profile"]["loops"];
        loops[1]["Drawn"]["Circle"]["centre"] = loops[0]["Drawn"]["Circle"]["centre"].clone();
        let vars = v["snapshot"]["vars"].as_object_mut().unwrap();
        let def = vars.remove(&b.0.to_string()).expect("the other point");
        for at in def["def"]["Pose2"]["Written"]["at"].as_array().unwrap() {
            vars.remove(at.as_str().unwrap());
        }
    });
    match load(&doctored, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::SharedVarNeedsName { var })) => {
            assert_eq!(var.id(), a);
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
    // Named, it is read twice, and its first number has two addresses.
    let doc = named(doc, a, "c");
    let (doc, _) = step(doc, share);
    assert_eq!(point_at(&doc, p, centre(1)), a);
}

/// **A point is read in its own coordinates alone** (`[variables.poses]`):
/// by a profile drawn on the same frame, and by no other. Refused where a
/// reader is written, where one is drawn on another frame, and at load.
#[test]
fn a_reader_in_other_coordinates_is_refused_at_both_doors() {
    let (doc, on) = frame(empty());
    let (doc, off) = frame(doc);
    let (doc, first) = insert(doc, profile(vec![circle(len2(AT), 2.0)], Some(on)));
    let c = point_at(&doc, first, centre(0));
    let doc = named(doc, c, "c");
    let elsewhere = |error: EditError, node: Option<RecipeNodeId>| match error {
        EditError::PointElsewhere {
            node: at,
            slot,
            var,
            of,
        } => {
            assert!(node.is_none_or(|node| at.id() == node));
            assert_eq!(slot, SlotId::Operand(centre(0)));
            assert_eq!((var.id(), of.id()), (c, first));
        }
        other => panic!("{other:?}"),
    };
    let reader = |on| insertion(profile(vec![circle(Operand::Var(c), 1.0)], on));
    elsewhere(refused(&doc, &reader(None)), None);
    elsewhere(refused(&doc, &reader(Some(off))), None);

    let (doc, minted) = step(doc, reader(Some(on)));
    let second = minted.expect("a profile on the same frame reads it");
    let redrawn = DocEdit::SetDrawnOn {
        node: second,
        on: Some(DrawnOn {
            frame: Operand::Var(off),
            faces: Vec::new(),
        }),
    };
    elsewhere(refused(&doc, &redrawn), Some(second));

    let text = save(&doc, Tol::witness()).unwrap();
    let doctored = crate::wire::doctored(&text, |v| {
        let held = &mut v["snapshot"]["nodes"][second.0.to_string()]["Profile"];
        held["on"]["frame"] = off.0.to_string().into();
    });
    match load(&doctored, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::PointElsewhere {
            node,
            slot,
            var,
            of,
        })) => {
            assert_eq!((node.id(), of.id()), (second, first));
            assert_eq!((slot, var.id()), (SlotId::Operand(centre(0)), c));
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
}

/// **A document of points saves, loads and replays as itself**, and
/// builds the same walls.
#[test]
fn a_shared_point_saves_loads_and_replays_as_itself() {
    let Bore { doc, tube, .. } = bore();
    let text = save(&doc, Tol::witness()).unwrap();
    let back = load(&text, Tol::witness()).unwrap();
    assert!(back == doc, "the file is the document");
    assert_eq!(save(&back, Tol::witness()).unwrap(), text);
    assert_eq!(walls(&back, tube), walls(&doc, tube));

    let again = bore();
    assert!(again.doc == doc, "the same edits are the same document");

    // An unnamed point re-inserted as it was written is the point it was.
    let (doc, p) = insert(empty(), profile(vec![circle(len2(AT), 2.0)], None));
    let mut written = as_written(&doc, doc.node(p).unwrap());
    if let Node::Profile(p) = &mut written {
        p.ids.clear();
    }
    assert!(
        matches!(&written, Node::Profile(p) if matches!(&p.loops[0],
            LoopEntry::Drawn(LoopProgram::Circle { centre, .. }) if centre.written_point().is_some())),
        "{written:?}"
    );
    assert!(insert(empty(), written).0 == doc);
}

/// **A number with two addresses is one number**: counted as many times
/// as it is read, which for a coordinate is once, by its point; and kept
/// while a reader is left, with the point.
#[test]
fn a_shared_points_numbers_are_counted_once_and_kept_with_a_reader() {
    let (doc, on) = frame(empty());
    let (doc, first) = insert(doc, profile(vec![circle(len2(AT), 2.0)], Some(on)));
    let c = point_at(&doc, first, centre(0));
    let doc = named(doc, c, "c");
    let (doc, second) = insert(doc, profile(vec![circle(Operand::Var(c), 1.0)], Some(on)));
    let numbers = doc.definition_reads(c);
    let counts = |doc: &ProfileDoc| {
        let counts = doc.reader_counts();
        [c, numbers[0], numbers[1]].map(|var| counts.get(&var).copied().unwrap_or(0))
    };
    assert_eq!(counts(&doc), [2, 1, 1]);
    assert_eq!(doc.var_readers(numbers[0]), vec![first, second]);
    assert_eq!(doc.var_readers(c), vec![first, second]);
    assert_eq!(
        doc.first_reader(numbers[0]),
        Some((first, coordinate(0, PointArg::Center.x())))
    );
    let free = doc.free_reads();
    assert!(free[&second].is_superset(&numbers.iter().copied().collect()));

    let gone = editor_core::apply(&doc, &DocEdit::DeleteNode { id: first }, Tol::witness())
        .expect("a reader is deleted");
    assert_eq!(counts(&gone.doc), [1, 1, 1], "kept for the other reader");
    assert!(
        gone.maintenance.iter().all(|row| !matches!(row,
            Maintenance::AnonymousVarRemoved { var, .. } if numbers.contains(&var.id()))),
        "{:?}",
        gone.maintenance
    );
    // Without its name it is its last reader's, and goes with it.
    let (doc, _) = step(
        gone.doc,
        DocEdit::RenameVar {
            var: c.into(),
            name: None,
        },
    );
    let gone = editor_core::apply(&doc, &DocEdit::DeleteNode { id: second }, Tol::witness())
        .expect("the last reader is deleted");
    assert_eq!(counts(&gone.doc), [0, 0, 0]);
    for var in [c, numbers[0], numbers[1]] {
        assert!(gone.doc.var(var).is_none(), "{var:?} goes with its reader");
    }
}

/// **A point is declared, redefined and deleted as any variable is**: the
/// steps reading it follow the redefinition, and a deletion leaves them
/// unresolved at the point's own seat.
#[test]
fn a_point_is_declared_redefined_and_deleted_by_name() {
    let declared = |at: [f64; 2]| VarDecl::Point2(len2(at));
    let (doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: name("c"),
            def: declared(AT),
        },
    );
    let c = doc.var_named("c").unwrap();
    assert_eq!(doc.var(c).unwrap().kind(), VarKind::Point2);
    let both = [2.0, 1.0].map(|r| circle(Operand::Name(name("c")), r));
    let (doc, p) = insert(doc, profile(both.to_vec(), None));
    let (doc, tube) = insert(doc, extrude(p));
    assert_eq!(walls(&doc, tube), vec![(AT, 2.0), (AT, 1.0)]);

    let define = |def| DocEdit::DefineVar {
        var: c.into(),
        def,
        fresh: Vec::new(),
    };
    let (moved, _) = step(doc.clone(), define(declared([1.0, 4.0])));
    assert_eq!(
        walls(&moved, tube),
        vec![([1.0, 4.0], 2.0), ([1.0, 4.0], 1.0)]
    );
    let angle = VarDecl::Point2([len(1.0), fixture::ang(1.0)]);
    assert!(matches!(
        refused(&doc, &define(angle)),
        EditError::PointCoordinate {
            along: editor_core::SketchAxis::Y,
            found: Dimension::Angle,
            ..
        }
    ));

    let gone = editor_core::apply(&doc, &DocEdit::DeleteVar { var: c.into() }, Tol::witness())
        .expect("a point is deleted under its readers");
    assert!(gone.record.structural, "its readers refuse");
    let ev = fixture::run(&gone.doc, &EvalOptions::default());
    let error = fixture::own_failure(&ev, p).expect("the profile refuses");
    assert!(
        matches!(error.kind, editor_core::NodeErrorKind::UnresolvedRead { slot, var }
            if slot == centre(0) && var == c),
        "{error:?}"
    );
}

/// **Every refusal of a coordinate is at the coordinate**: a name the
/// document does not hold, and a number of another dimension, at the
/// insert door and at the program's.
#[test]
fn a_coordinate_refuses_at_its_own_address() {
    let (doc, p) = insert(empty(), profile(vec![circle(len2(AT), 2.0)], None));
    let unheld = || [len(0.0), Formula::named(name("nowhere"), Dimension::Length)];
    let turned = || [fixture::ang(1.0), len(0.0)];
    let doors = |loops: Vec<LoopEntry<Formula>>| {
        [
            insertion(profile(loops.clone(), None)),
            DocEdit::SetProgram {
                node: p,
                loops,
                ids: vec![vec![None]],
                fresh: Vec::new(),
            },
        ]
    };
    for edit in doors(vec![circle(unheld(), 1.0)]) {
        match refused(&doc, &edit) {
            EditError::SlotUnknownVarName { slot, .. } => {
                assert_eq!(slot, coordinate(0, PointArg::Center.y()));
            }
            other => panic!("{other:?}"),
        }
    }
    for edit in doors(vec![circle(turned(), 1.0)]) {
        match refused(&doc, &edit) {
            EditError::SlotDimensionMismatch { slot, .. } => {
                assert_eq!(slot, coordinate(0, PointArg::Center.x()));
            }
            other => panic!("{other:?}"),
        }
    }
    // A line is no point, and a point no line.
    let line = Pose2Def::moved(
        editor_core::SketchAxis::X,
        len2([0.0, 0.0]),
        fixture::ang(0.0),
    );
    match refused(&doc, &insertion(profile(vec![circle(line, 1.0)], None))) {
        EditError::SlotVarKind { slot, found, .. } => {
            assert_eq!(slot, SlotId::Operand(centre(0)));
            assert_eq!(found, VarKind::Axis2);
        }
        other => panic!("{other:?}"),
    }
}

/// `(scalar(k) · 3, 0)`.
fn along_the_row(k: VarId) -> [Formula; 2] {
    [
        Formula::mul(fixture::scalar_of(k), len(3.0)).unwrap(),
        len(0.0),
    ]
}

/// **A named point that reads a block's index is shared inside the
/// braces**: by the steps of any block over that index, and by no step
/// outside them, whose loop has no one value of it (`[repetition]`).
#[test]
fn a_point_reading_an_index_is_shared_by_blocks_over_it_alone() {
    let (doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: name("n"),
            def: VarDecl::Free(FreeVar::Count { value: 3 }),
        },
    );
    let n = doc.var_named("n").unwrap();
    let (doc, k) = fixture::index_of(doc, "k", Formula::var(n, Dimension::Count), None);
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name("c"),
            def: VarDecl::Point2(along_the_row(k)),
        },
    );
    let c = doc.var_named("c").unwrap();
    let each = |radius| LoopEntry::Each {
        index: Formula::var(k, Dimension::Count),
        body: circled(Operand::Var(c), radius),
    };
    // Two blocks of one profile, and one of another on its frame.
    let plate = || LoopEntry::Drawn(LoopProgram::rectangle(0.0, 0.0, 20.0, 20.0).unwrap());
    let (doc, on) = frame(doc);
    let mut doc = insert(doc, profile(vec![each(1.0), each(0.5)], Some(on))).0;
    for radius in [1.0, 0.5] {
        let (drawn, p) = insert(doc, profile(vec![plate(), each(radius)], Some(on)));
        let (drawn, holes) = insert(drawn, extrude(p));
        let mut xs: Vec<f64> = (walls(&drawn, holes).into_iter())
            .map(|([x, _], r)| {
                assert_eq!(r, radius);
                x
            })
            .collect();
        xs.sort_by(f64::total_cmp);
        assert_eq!(xs, vec![0.0, 3.0, 6.0], "each member reads its own value");
        doc = drawn;
    }

    let outside = profile(vec![circle(Operand::Var(c), 9.0), each(1.0)], Some(on));
    match refused(&doc, &insertion(outside)) {
        EditError::ProfileProgramRefused { refusal, .. } => assert_eq!(
            *refusal,
            ProgramRefusal::StrayIndexRead {
                index: k,
                seat: StraySeat::Slot(coordinate(0, PointArg::Center.x())),
            }
        ),
        other => panic!("{other:?}"),
    }
}

/// The bore as its document's product, both its point's numbers
/// toleranced and the first a named one, `x`.
fn placed_bore() -> Bore {
    let bore = bore();
    let mut doc = bore.doc;
    for arg in [PointArg::Center.x(), PointArg::Center.y()] {
        let number = doc.slot(bore.profile, coordinate(0, arg)).unwrap();
        let edit = DocEdit::SetVarDistribution {
            var: number.into(),
            distribution: Some(SPREAD),
        };
        doc = step(doc, edit).0;
    }
    let x = doc.slot(bore.profile, coordinate(0, PointArg::Center.x()));
    let doc = named(doc, x.unwrap(), "x");
    let (doc, _) = fixture::place(doc, bore.tube);
    Bore { doc, ..bore }
}

const SPREAD: editor_core::Distribution = editor_core::Distribution::Normal { sigma: 0.001 };

/// The one profile `doc` holds, and the tube extruded from it.
fn carried(doc: &ProfileDoc) -> (RecipeNodeId, RecipeNodeId) {
    let one = |of: fn(&Node<ProfileProgram>) -> bool| {
        let held: Vec<_> = doc
            .ids()
            .into_iter()
            .filter(|&id| doc.node(id).is_some_and(of))
            .collect();
        let [one] = held[..] else {
            panic!("one node: {held:?}")
        };
        one
    };
    (
        one(|node| matches!(node, Node::Profile(_))),
        one(|node| matches!(node, Node::Extrude { .. })),
    )
}

/// The distributions of the two numbers of the carried profile's first
/// centre.
fn spreads(doc: &ProfileDoc) -> [Option<editor_core::Distribution>; 2] {
    let (profile, _) = carried(doc);
    [PointArg::Center.x(), PointArg::Center.y()].map(|arg| {
        let number = doc.slot(profile, coordinate(0, arg)).unwrap();
        doc.free(number).and_then(FreeVar::distribution).copied()
    })
}

/// The carried bore's two circles read one point `c`, whose numbers are
/// the ones they were, and moving it moves both.
fn one_point_still(doc: &ProfileDoc, door: &str) {
    let (profile, tube) = carried(doc);
    let c = doc.var_named("c").expect("the point under its name");
    let read = [0, 1].map(|l| point_at(doc, profile, centre(l)));
    assert_eq!(read, [c, c], "{door}: both circles read the one point");
    let points = doc
        .var_ids()
        .into_iter()
        .filter(|&var| doc.var(var).unwrap().kind() == VarKind::Point2);
    assert_eq!(points.count(), 1, "{door}: and there is no other");
    assert_eq!(spreads(doc), [Some(SPREAD); 2], "{door}: its numbers");
    let slot = coordinate(1, PointArg::Center.x());
    assert_eq!(doc.slot(profile, slot), doc.var_named("x"), "{door}");
    assert_eq!(walls(doc, tube), vec![(AT, 2.0), (AT, 1.0)], "{door}");
    let (moved, _) = step(doc.clone(), set(profile, slot, len(3.0)));
    let there = [3.0, AT[1]];
    assert_eq!(walls(&moved, tube), vec![(there, 2.0), (there, 1.0)]);
}

fn cut_whole(doc: &ProfileDoc) -> editor_core::SplitOutcome {
    let cut = doc
        .ids()
        .into_iter()
        .filter(|&id| id != RecipeNodeId::WORLD)
        .collect();
    let part = editor_core::DocumentId::derive("a_point_crosses_part");
    let stop = editor_core::Stop::default();
    editor_core::split(doc, &cut, part, Tol::witness(), None, &stop)
        .unwrap_or_else(|e| panic!("the split is admitted: {e}"))
}

fn inlined(host: &ProfileDoc, instance: RecipeNodeId, store: PartStore) -> ProfileDoc {
    let store: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
    editor_core::inline(host, instance, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("the part inlines: {e}"))
        .doc
}

/// **A shared point crosses a split as one point**: the part's two
/// circles read it, and moving it moves both.
#[test]
fn a_shared_point_crosses_a_split_as_one_point() {
    one_point_still(&cut_whole(&placed_bore().doc).part, "split");
}

/// **And an inline**, of a part that holds the bore.
#[test]
fn a_shared_point_crosses_an_inline_as_one_point() {
    let mut store = PartStore::default();
    let part = store.insert(placed_bore().doc, Tol::witness());
    let host = ProfileDoc::empty_derived("a_point_crosses_host", Tol::witness());
    let (host, instance) = insert(host, fixture::mated_instance(part));
    one_point_still(&inlined(&host, instance, store), "inline");
}

/// An unnamed point crosses both doors with its numbers as they are:
/// written again at its reader, each keeps its distribution.
#[test]
fn an_unnamed_points_numbers_cross_as_they_are() {
    let Bore { doc, profile, .. } = placed_bore();
    let circle = |doc: ProfileDoc| {
        let edit = DocEdit::SetProgram {
            node: profile,
            loops: vec![circle(Operand::Name(name("c")), 2.0)],
            ids: vec![vec![None]],
            fresh: Vec::new(),
        };
        step(doc, edit).0
    };
    let (doc, _) = step(
        circle(doc),
        DocEdit::RenameVar {
            var: name("c").into(),
            name: None,
        },
    );
    assert_eq!(spreads(&doc), [Some(SPREAD); 2], "the premise");
    let out = cut_whole(&doc);
    assert_eq!(spreads(&out.part), [Some(SPREAD); 2], "split");
    let mut store = PartStore::default();
    store.insert(out.part, Tol::witness());
    let back = inlined(&out.remainder, out.instance, store);
    assert_eq!(spreads(&back), [Some(SPREAD); 2], "inline");
}

/// The bore's program again, its second radius `radius`, over `c` and
/// `w`.
fn rebored(p: RecipeNodeId, c: Operand, radius: Formula) -> DocEdit<ProfileProgram> {
    let second = LoopProgram::Circle {
        centre: Operand::Name(name("d")),
        radius,
    };
    DocEdit::SetProgram {
        node: p,
        loops: vec![circle(c, 2.0), second.into()],
        ids: vec![vec![None]; 2],
        fresh: Vec::new(),
    }
}

/// **A program written again keeps the deleted variables it read, each
/// at the kind it read**: the dead point where it was a point, and the
/// dead length where it was a length, and neither in the other's place.
#[test]
fn a_program_keeps_a_deleted_read_at_its_own_kind_alone() {
    let declare = |doc, text, def| {
        let name = name(text);
        step(doc, DocEdit::DeclareVar { name, def }).0
    };
    let doc = declare(empty(), "c", VarDecl::Point2(len2(AT)));
    let doc = declare(doc, "d", VarDecl::Point2(len2(AT)));
    let w = VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0));
    let doc = declare(doc, "w", w);
    let [c, w] = ["c", "w"].map(|text| doc.var_named(text).unwrap());
    let number = |var| Formula::var(var, Dimension::Length);
    let (doc, p) = insert(doc, profile(vec![circle(len2(AT), 2.0)], None));
    let (mut doc, _) = step(doc, rebored(p, Operand::Var(c), number(w)));
    for var in [c, w] {
        doc = step(doc, DocEdit::DeleteVar { var: var.into() }).0;
    }

    let (kept, _) = step(doc.clone(), rebored(p, Operand::Var(c), number(w)));
    assert_eq!(point_at(&kept, p, centre(0)), c);
    for (edit, dead) in [
        (rebored(p, Operand::Var(w), number(w)), w),
        (rebored(p, Operand::Var(c), number(c)), c),
    ] {
        match refused(&doc, &edit) {
            EditError::SlotUnresolvedVar { var, .. } => assert_eq!(var.id(), dead),
            EditError::OperandUnresolved { read, .. } => {
                assert_eq!(*read, Operand::Var(dead));
            }
            other => panic!("{other:?}"),
        }
    }
}

/// **An edit's fresh table holds no point**: a fresh entry is a scalar a
/// formula reads, so the refusal says to declare the point first.
#[test]
fn a_point_is_no_entry_of_a_fresh_table() {
    let edit = DocEdit::InsertNode {
        node: Box::new(profile(vec![circle(len2(AT), 2.0)], None)),
        fresh: vec![VarDecl::Point2(len2(AT)).into()],
    };
    let error = refused(&empty(), &edit);
    assert!(
        matches!(
            error,
            EditError::FreshUnreadable {
                kind: VarKind::Point2,
                ..
            }
        ),
        "{error:?}"
    );
}

/// **A point is defined by lengths the document holds**: not by the
/// point itself, nor by a variable of another kind, nor by one deleted.
#[test]
fn a_points_definition_reads_lengths_that_the_document_holds() {
    let Bore { doc, c, .. } = bore();
    let free = |dim| VarDecl::Free(FreeVar::continuous(dim, 1.0));
    let declare = |doc, text, dim| {
        let (name, def) = (name(text), free(dim));
        step(doc, DocEdit::DeclareVar { name, def }).0
    };
    let doc = declare(doc, "tilt", Dimension::Angle);
    let doc = declare(doc, "gone", Dimension::Length);
    let [tilt, gone] = ["tilt", "gone"].map(|text| doc.var_named(text).unwrap());
    let (doc, _) = step(doc, DocEdit::DeleteVar { var: gone.into() });
    let over = |x| DocEdit::DefineVar {
        var: c.into(),
        def: VarDecl::Point2([Formula::var(x, Dimension::Length), len(0.0)]),
        fresh: Vec::new(),
    };
    for (x, kind) in [(c, VarKind::Point2), (tilt, VarKind::Angle)] {
        match refused(&doc, &over(x)) {
            EditError::DefinitionVarKind {
                var,
                read,
                declared,
                referenced,
            } => {
                assert_eq!((var.id(), read.id()), (c, x));
                assert_eq!((declared, referenced), (kind, VarKind::Length));
            }
            other => panic!("{other:?}"),
        }
    }
    match refused(&doc, &over(gone)) {
        EditError::DefinitionUnresolvedVar { var, read } => {
            assert_eq!((var.id(), read.id()), (c, gone));
        }
        other => panic!("{other:?}"),
    }
}

/// **Authored points compare by their bits**, as every written number
/// does, and read points by their variables.
#[test]
fn authored_points_compare_by_their_bits_and_read_ones_by_variable() {
    let (doc, p) = insert(
        empty(),
        profile(vec![circle(len2(AT), 2.0), circle(len2(AT), 1.0)], None),
    );
    let [a, b] = [0, 1].map(|loop_| Operand::Var(point_at(&doc, p, centre(loop_))));
    let program = |centre: Operand| profile(vec![circle(centre, 1.0)], None);
    let zero: Operand = len2([0.0, 1.0]).into();
    let minus: Operand = len2([-0.0, 1.0]).into();
    for (one, other) in [(&zero, &minus), (&a, &b), (&a, &zero)] {
        assert!(program(one.clone()) == program(one.clone()));
        assert!(
            program(one.clone()) != program(other.clone()),
            "{one:?} and {other:?}"
        );
    }
}

/// **A named point is written by its variable**, so a node written again
/// reads the point that it read.
#[test]
fn a_named_point_is_written_as_a_read_of_it() {
    let Bore {
        doc, profile: p, c, ..
    } = bore();
    let Node::Profile(program) = as_written(&doc, doc.node(p).unwrap()) else {
        panic!("a profile")
    };
    for held in &program.loops {
        assert!(
            matches!(held, LoopEntry::Drawn(LoopProgram::Circle { centre, .. })
                if *centre == Operand::Var(c)),
            "{held:?}"
        );
    }
}

/// **Each of a fused step's two specs has its own points**: a refusal of
/// the arrival's is at the arrival's address.
#[test]
fn a_fused_steps_arrival_refuses_at_its_own_address() {
    let nowhere = || [len(0.0), Formula::named(name("nowhere"), Dimension::Length)];
    let spec = |c: [Formula; 2]| ProgramArcData::Center {
        c: c.into(),
        winding: geom_core::ArcSweep::Ccw,
        target: ProgramTarget::Point(len2([1.0, 1.0]).into()),
    };
    let held = || len2([0.0, 0.0]);
    for (spec, spec2, arg) in [
        (spec(nowhere()), spec(held()), PointArg::Center),
        (spec(held()), spec(nowhere()), PointArg::Center2),
    ] {
        let chain = LoopProgram::Chain(vec![
            ProgramStep::Start(held().into()),
            ProgramStep::ArcFilletArc {
                spec,
                radius: len(0.1),
                spec2,
            },
        ]);
        match refused(&empty(), &insertion(profile(vec![chain.into()], None))) {
            EditError::SlotUnknownVarName { slot, .. } => {
                let (loop_, step, arg) = (0, 1, arg.y());
                assert_eq!(slot, SlotId::Profile { loop_, step, arg });
            }
            other => panic!("{other:?}"),
        }
    }
}

/// **A point that two profiles on one frame read crosses a split with
/// them as one point**, and a split that leaves one of them behind is
/// refused at the frame both are drawn on: two profiles share a point
/// only where they share a frame, so a cut between its readers always
/// severs that.
#[test]
fn a_point_two_profiles_read_crosses_a_split_with_both() {
    let (mut doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: name("c"),
            def: VarDecl::Point2(len2(AT)),
        },
    );
    let c = doc.var_named("c").unwrap();
    let (next, on) = frame(doc);
    doc = next;
    let mut made = Vec::new();
    for radius in [2.0, 1.0] {
        let pin = circle(Operand::Var(c), radius);
        let (next, p) = insert(doc, profile(vec![pin], Some(on)));
        let (next, body) = insert(next, extrude(p));
        let (next, placed) = fixture::place(next, body);
        doc = next;
        made.push([p, body, placed]);
    }
    let out = cut_whole(&doc);
    let there = [made[0][0], made[1][0]].map(|p| point_at(&out.part, out.node_map[&p], centre(0)));
    assert_eq!(there, [out.part.var_named("c").unwrap(); 2]);

    let part = editor_core::DocumentId::derive("one_pin_part");
    let stop = editor_core::Stop::default();
    let cut = made[0].into_iter().collect();
    match editor_core::split(&doc, &cut, part, Tol::witness(), None, &stop) {
        Err(editor_core::SplitError::SeveredEdge { consumer, slot, .. }) => {
            let slot = slot.expect("the frame's seat");
            assert_eq!(consumer.id(), made[0][0]);
            assert_eq!(slot, OperandSlot::Frame);
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
}

/// **A path shares its points with no other node**: its own steps may
/// read one point, and a second path's may not.
#[test]
fn a_path_shares_its_points_with_nothing_else() {
    let (doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: name("c"),
            def: VarDecl::Point2(len2(AT)),
        },
    );
    let c = doc.var_named("c").unwrap();
    let to = |at: Operand| ProgramStep::LineTo(ProgramTarget::Point(at));
    let path = || {
        Node::Path(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start(Operand::Var(c)),
                    to(len2([4.0, 0.0]).into()),
                    to(len2([4.0, 4.0]).into()),
                    to(Operand::Var(c)),
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        })
    };
    let (doc, first) = insert(doc, path());
    match refused(&doc, &insertion(path())) {
        EditError::PointElsewhere { var, of, .. } => {
            assert_eq!((var.id(), of.id()), (c, first));
        }
        other => panic!("{other:?}"),
    }
}

/// **A coordinate that reads a named length, written over at a reader's
/// address, leaves the name alone**: the point reads another number, and
/// every step that reads the point moves.
#[test]
fn a_named_length_outlives_the_coordinate_that_read_it() {
    let doc = empty();
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name("w"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, AT[0])),
        },
    );
    let w = doc.var_named("w").unwrap();
    let at_w = [Formula::var(w, Dimension::Length), len(AT[1])];
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name("c"),
            def: VarDecl::Point2(at_w),
        },
    );
    let both = [2.0, 1.0].map(|r| circle(Operand::Name(name("c")), r));
    let (doc, p) = insert(doc, profile(both.to_vec(), None));
    let (doc, tube) = insert(doc, extrude(p));
    let x = PointArg::Center.x();
    assert_eq!(doc.slot(p, coordinate(1, x)), Some(w));

    let (moved, _) = step(doc.clone(), set(p, coordinate(1, x), len(3.0)));
    assert_eq!(moved.var_named("w"), Some(w));
    assert_ne!(moved.slot(p, coordinate(0, x)), Some(w));
    let there = [3.0, AT[1]];
    assert_eq!(walls(&moved, tube), vec![(there, 2.0), (there, 1.0)]);

    // Deleted, the length is missed at each coordinate that read it.
    let (gone, _) = step(doc, DocEdit::DeleteVar { var: w.into() });
    let ev = fixture::run(&gone, &EvalOptions::default());
    let error = fixture::own_failure(&ev, p).expect("the profile refuses");
    let said = format!("{error:?}");
    assert!(
        said.contains("along: X") && said.contains("Center"),
        "{said}"
    );
}

/// **A redefinition keeps the kind that its readers read**: a point that
/// steps read is redefined as no length, and a length that a slot reads
/// as no point.
#[test]
fn a_point_and_a_length_are_not_redefined_as_each_other() {
    let Bore { doc, tube, c, .. } = bore();
    let distance = doc.slot(tube, SlotId::Distance).expect("the distance");
    let doc = named(doc, distance, "d");
    let length = VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0));
    for (var, def) in [(c, length), (distance, VarDecl::Point2(len2(AT)))] {
        let edit = DocEdit::DefineVar {
            var: var.into(),
            def,
            fresh: Vec::new(),
        };
        let error = refused(&doc, &edit);
        assert!(matches!(error, EditError::VarKindFixed { .. }), "{error:?}");
    }
}

/// **A file whose point is malformed does not load**: a seat that holds
/// another kind, an id never minted or a pair of numbers, and a point
/// whose coordinate is an angle, an id never minted, the point itself or
/// one of three.
#[test]
fn a_file_with_a_malformed_point_does_not_load() {
    let Bore {
        doc, profile: p, c, ..
    } = bore();
    let doc = step(
        doc,
        DocEdit::DeclareVar {
            name: name("tilt"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Angle, 1.0)),
        },
    )
    .0;
    let tilt = doc.var_named("tilt").unwrap();
    let x = doc.definition_reads(c)[0];
    let text = save(&doc, Tol::witness()).unwrap();
    let id = |var: VarId| serde_json::Value::from(var.0.to_string());
    let unminted = || serde_json::Value::from("99999:00000000000abcde");
    let seat = |to: serde_json::Value| {
        crate::wire::doctored(&text, |v| {
            let loops = &mut v["snapshot"]["nodes"][p.0.to_string()]["Profile"]["loops"];
            for held in [0, 1] {
                loops[held]["Drawn"]["Circle"]["centre"] = to.clone();
            }
        })
    };
    let written = |at: Vec<serde_json::Value>| {
        crate::wire::doctored(&text, |v| {
            v["snapshot"]["vars"][c.0.to_string()]["def"]["Pose2"]["Written"]["at"] = at.into();
        })
    };
    let y = doc.definition_reads(c)[1];
    assert!(load(&written(vec![id(x), id(y)]), Tol::witness()).is_ok());
    for (what, text) in [
        ("a length at the seat", seat(id(x))),
        ("an unminted seat", seat(unminted())),
        ("a pair at the seat", seat(vec![id(x), id(y)].into())),
        ("an angle", written(vec![id(x), id(tilt)])),
        ("an unminted number", written(vec![unminted(), id(y)])),
        ("itself", written(vec![id(c), id(y)])),
        ("three numbers", written(vec![id(x), id(y), id(x)])),
    ] {
        assert!(load(&text, Tol::witness()).is_err(), "{what} loads");
    }
}
