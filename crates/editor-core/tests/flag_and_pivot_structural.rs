//! **What a flag mate and a pivot mate state of the cells each part builds
//! about them** (`docs/DESIGN.md` `[coincidence.structural]`): the seat,
//! the walls through a flag's edge, the wall about a pivot's axis and the
//! face across it. Each row is a document written through its doors, and
//! what is judged is what the at-rest census decided of its copies and
//! what the coincidence door makes of each.
//!
//! The base is stood in the world by typed slides and spins, so no row
//! proves by where the parts happen to stand.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use crate::coincidence_door::{proof, proof_words, proofs, unproven};
use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{
    BASE, Cells, block, copy_of, cut, empty, flag, named, pivot, pivot_at, plane, prism, stood_base,
};
use editor_core::{
    Bodies, BodyRead, Coord, EvalOptions, Formula, LoopProgram, MateSense, Node, Operand,
    ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, StableName, TargetAxis,
};

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];
const FRONT: [f64; 3] = [0.0, -1.0, 0.0];
const ALONG: [f64; 3] = [1.0, 0.0, 0.0];

/// A row in words: how its cells stand, and the rung that proves it or
/// `unproven`.
fn said(row: &editor_core::NamedCoincidence, proof: &editor_core::Proof) -> String {
    let word = proof_words(proof);
    let word = word.split('/').next().expect("a word");
    format!("{:?} {word}", row.relation)
}

/// Each row the census decided of `doc`'s copies at rest, with what the
/// door makes of it.
fn at_rest(doc: &ProfileDoc) -> Vec<String> {
    let ev = fixture::run(doc, &EvalOptions::default());
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    let mut rows: Vec<String> = crate::coincidence_door::at_rest_rows(doc, &ev)
        .iter()
        .map(|(node, row)| said(row, &proof(doc, *node, row)))
        .collect();
    rows.sort();
    // The check says the same of each, as a person reads it.
    let left = rows.iter().filter(|row| row.ends_with("unproven")).count();
    assert_eq!(unproven(doc, &ev).len(), left, "{rows:?}");
    rows
}

const SEAT: &str = "SameOpposite SameConstruction";
const FLUSH: &str = "SameOriented MarginIdentity";
const FLUSH_BY_VALUE: &str = "SameOriented unproven";

/// A side view drawn along `+x` to `(2, 0)` from `long` before it, turned
/// left by `corner`, on for a half, and closed over a last corner above the
/// first, extruded by 1: its bottom, and the wall that rises from the
/// bottom's far end.
fn side_view(doc: ProfileDoc, corner: Formula, long: f64) -> (ProfileDoc, RecipeNodeId) {
    let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point([len(x), len(y)]));
    let steps = vec![
        ProgramStep::At([len(2.0 - long), len(0.0)]),
        ProgramStep::Angle(Formula::zero(editor_core::Dimension::Angle)),
        ProgramStep::Line(len(long)),
        ProgramStep::Turn(corner),
        ProgramStep::Line(len(0.5)),
        to(2.0 - long, 0.5),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    extruded(doc, vec![LoopProgram::Chain(steps)], len(1.0))
}

fn extruded(
    doc: ProfileDoc,
    loops: Vec<LoopProgram<Formula>>,
    deep: Formula,
) -> (ProfileDoc, RecipeNodeId) {
    let program = ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = fixture::insert(doc, Node::Profile(program));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: deep,
            slide: editor_core::straight(),
        },
    )
}

/// `body` turned in the world by typed spins about its own origin, which
/// is where a slide along a line of it is measured from.
fn stood(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let (doc, copy) = copy_of(doc, body);
    let values = editor_core::Placed::unmated(vec![
        (Coord::spin(TargetAxis::X), ang(0.2)),
        (Coord::spin(TargetAxis::Z), ang(0.4)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, copy, values.bundle());
    (doc, copy)
}

/// `copy` mated by two flags, turned over onto the target's, and slid by
/// `by`.
fn seated(doc: &ProfileDoc, copy: RecipeNodeId, on: Operand, to: Operand, by: f64) -> ProfileDoc {
    let mate = fixture::mate(on, fixture::flip(to));
    fixture::mated(doc.clone(), copy, mate, &[(Coord::Slide(None), len(by))]).0
}

/// The block's flag at its bottom's front edge, and the base's at its
/// top's.
fn front_flags(
    doc: &ProfileDoc,
    base: RecipeNodeId,
    stood: RecipeNodeId,
    body: RecipeNodeId,
) -> [Operand; 2] {
    let (under, over) = (Cells::of(doc, base), Cells::of(doc, body));
    let top = under.face([0.0, 0.0, 1.0], UP);
    let front = under.edge([0.0, 0.0, 1.0], ALONG);
    let bottom = over.face([0.0; 3], DOWN);
    let low = over.edge([0.0; 3], ALONG);
    [flag(body, &bottom, &low), flag(stood, &top, &front)]
}

/// **A block seated flush by a flag mate carries no finding**, whichever
/// side the mate turns over and wherever the block is slid, and neither
/// does the same seat of a plane cut by a plane on either side. The same
/// block on a plane mate, slid level by a number, is seated and keeps the
/// finding of its two walls.
#[test]
fn a_flush_seat_by_a_flag_mate_carries_no_finding() {
    let (doc, base, stood) = stood_base(empty("structural_seat"));
    let (doc, body, copy) = block(doc);
    let [on, to] = front_flags(&doc, base, stood, body);
    for by in [0.0, 0.3] {
        let doc = seated(&doc, copy, on.clone(), to.clone(), by);
        assert_eq!(at_rest(&doc), [SEAT, FLUSH], "slid by {by}");
    }
    let turned = fixture::mate(fixture::flip(on.clone()), to.clone());
    let (other, _) = fixture::mated(doc.clone(), copy, turned, &[(Coord::Slide(None), len(0.3))]);
    assert_eq!(
        at_rest(&other),
        [SEAT, FLUSH],
        "the block's side turned over"
    );

    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let (top, front) = (under.face([0.0, 0.0, 1.0], UP), under.face([0.0; 3], FRONT));
    let (bottom, near) = (over.face([0.0; 3], DOWN), over.face([0.0; 3], FRONT));
    let made = [
        cut(plane(body, &bottom), plane(body, &near)),
        cut(plane(stood, &top), plane(stood, &front)),
    ];
    let [made_on, made_to] = made;
    let over = cut(fixture::flip(plane(stood, &top)), plane(stood, &front));
    let mate = fixture::mate(made_on.clone(), over);
    let (over, _) = fixture::mated(doc.clone(), copy, mate, &[(Coord::Slide(None), len(0.3))]);
    assert_eq!(at_rest(&over), [SEAT, FLUSH], "turned over in the cut");
    for (on, to) in [
        (made_on.clone(), made_to.clone()),
        (made_on, to),
        (on, made_to),
    ] {
        let doc = seated(&doc, copy, on, to, 0.3);
        assert_eq!(at_rest(&doc), [SEAT, FLUSH], "a plane cut by a plane");
    }

    // Beside the two, a base that is slid and not turned, so that a number
    // can say where the block's front is level with its.
    let (doc, level) = copy_of(doc, base);
    let slid = |x: f64, z: f64| {
        let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
        let by = [x, -5.0, z];
        let slides = axes.into_iter().zip(by).filter(|(_, by)| *by != 0.0);
        slides
            .map(|(axis, by)| (Coord::slide(axis), len(by)))
            .collect()
    };
    let (doc, _) = fixture::write_bundle(
        doc,
        level,
        editor_core::Placed::unmated(slid(0.3, 9.0)).bundle(),
    );
    let rest = fixture::opposed(plane(body, &bottom), plane(level, &top));
    let (doc, _) = fixture::mated(doc, copy, rest, &slid(0.5, 0.0));
    let rows = at_rest(&doc);
    assert_eq!(rows, [SEAT, FLUSH_BY_VALUE], "a wall level by a number");
}

/// **A wall against a fence is the mate's too**: the fence's plane is
/// turned over inside the cut, so the two walls face each other. The base
/// is an L in plan whose inner corner is a quarter turn.
#[test]
fn a_wall_against_a_fence_is_one_with_it() {
    let quarter = || Formula::turn_over(4).expect("a quarter turn");
    let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point([len(x), len(y)]));
    let steps = vec![
        ProgramStep::At([len(0.0), len(0.0)]),
        to(4.0, 0.0),
        to(4.0, 1.0),
        ProgramStep::Angle(Formula::turn_over(2).expect("a half turn")),
        ProgramStep::Line(len(3.0)),
        ProgramStep::Turn(Formula::neg(quarter()).expect("an angle")),
        ProgramStep::Line(len(2.0)),
        to(0.0, 3.0),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let doc = empty("structural_fence");
    let (doc, base) = extruded(doc, vec![LoopProgram::Chain(steps)], len(1.0));
    let (doc, stood) = stood(doc, base);
    let (doc, body) = square_box(doc, [2.0, 1.5, 0.5]);
    let (doc, copy) = copy_of(doc, body);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let tread = under.face([4.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
    let fence = under.face([1.0, 1.0, 0.0], ALONG);
    let bottom = over.face([0.0; 3], DOWN);
    let side = over.face([0.0; 3], [-1.0, 0.0, 0.0]);
    let on = cut(plane(body, &bottom), plane(body, &side));
    let to = cut(plane(stood, &tread), fixture::flip(plane(stood, &fence)));
    let doc = seated(&doc, copy, on, to, 0.5);
    assert_eq!(at_rest(&doc), ["SameOpposite MarginIdentity", SEAT]);
}

/// **Two walls are one only where each part builds its own at one angle**.
/// A base and a foot are drawn in side view, so each wall stands at the
/// angle its profile turns by, and the two are flush by a flag mate at the
/// corner, the foot hanging under the base. Two quarter turns are one
/// angle, and so is one variable's lean written from either side of the
/// seat. A quarter turn in one part and 90 degrees typed in the other are
/// one at today's value alone, and so are 90 degrees typed in each, and two
/// leans typed to agree. One variable that is 90 degrees today and turns
/// both corners alike leans the two walls apart at any other value. With the typed angle moved there is no flush pair
/// to report.
#[test]
fn a_wall_at_an_angle_that_is_ninety_today_is_a_finding() {
    let seat = |doc: ProfileDoc, base: Formula, foot: Formula| {
        let (doc, base) = side_view(doc, base, 2.0);
        let (doc, foot) = side_view(doc, foot, 1.0);
        let (doc, stood) = stood(doc, base);
        let (doc, copy) = copy_of(doc, foot);
        let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, foot));
        let corner = [2.0, 0.0, 0.0];
        let on = flag(foot, &over.face(corner, FRONT), &over.edge(corner, UP));
        let to = flag(stood, &under.face(corner, FRONT), &under.edge(corner, UP));
        at_rest(&seated(&doc, copy, on, to, 0.5))
    };
    let scene = || empty("structural_angle");
    let quarter = || Formula::turn_over(4).expect("a quarter turn");
    let typed = |deg: f64| ang(deg.to_radians());
    assert_eq!(seat(scene(), quarter(), quarter()), [SEAT, FLUSH]);
    for (base, foot) in [
        (quarter(), typed(90.0)),
        (typed(90.0), quarter()),
        (typed(90.0), typed(90.0)),
    ] {
        assert_eq!(seat(scene(), base, foot), [SEAT, FLUSH_BY_VALUE]);
    }
    assert_eq!(seat(scene(), quarter(), typed(85.0)), [SEAT]);

    let half = Formula::turn_over(2).expect("a half turn");
    let (doc, lean) = named(scene(), "lean", editor_core::Dimension::Angle, 1.3);
    let rest = Formula::sub(half, lean.clone()).expect("an angle");
    assert_eq!(seat(doc.clone(), lean.clone(), rest), [SEAT, FLUSH]);
    let apart = ang(std::f64::consts::PI - 1.3);
    assert_eq!(seat(doc, lean, apart), [SEAT, FLUSH_BY_VALUE]);
    let right = std::f64::consts::FRAC_PI_2;
    let (doc, right) = named(scene(), "right", editor_core::Dimension::Angle, right);
    assert_eq!(seat(doc, right.clone(), right), [SEAT, FLUSH_BY_VALUE]);
}

/// The block's or the base's front wall drafted by `angle` from its flat
/// face `level` that faces `n`.
fn drafted(
    doc: ProfileDoc,
    body: RecipeNodeId,
    walls: Vec<StableName>,
    (level, n): ([f64; 3], [f64; 3]),
    angle: Formula,
) -> (ProfileDoc, RecipeNodeId) {
    let neutral = Cells::of(&doc, body).face(level, n);
    let at = plane(body, &neutral);
    let pull =
        editor_core::pose::RoleRead::through(at.clone(), editor_core::pose::PoseRole::Normal);
    fixture::insert(
        doc,
        Node::draft(Operand::output(body, 0), walls, at, pull, angle),
    )
}

/// **A drafted wall through a mated flag's edge gives no flush pair**, and
/// at no draft but by today's value, a finding. The seat holds in each,
/// and a draft of another wall leaves the flush pair the mate's.
#[test]
fn a_drafted_wall_is_no_part_of_the_seat() {
    let (doc, base, stood) = stood_base(empty("structural_draft"));
    let (doc, raw, _) = block(doc);
    let faces = Cells::of(&doc, raw);
    let near = faces.face([0.0; 3], FRONT);
    let far = faces.face([0.0, 1.5, 0.0], [0.0, 1.0, 0.0]);
    let seat = |wall: &StableName, angle: f64| {
        let ground = ([0.0; 3], DOWN);
        let (doc, body) = drafted(doc.clone(), raw, vec![wall.clone()], ground, ang(angle));
        let (doc, copy) = copy_of(doc, body);
        let [on, to] = front_flags(&doc, base, stood, body);
        at_rest(&seated(&doc, copy, on, to, 0.3))
    };
    assert_eq!(seat(&near, 0.05), [SEAT], "leaning off the wall below");
    assert_eq!(seat(&far, 0.05), [SEAT, FLUSH], "another wall leans");
}

/// **What is cut into a part later leaves its seat, and its flush pair
/// where the walls still touch**: a hole through the base leaves both. A
/// chamfer of the very edge takes the walls a chamfer apart, so no pair is
/// flush there; the base's flag is then its top cut by its front, which
/// states the seat, and so does a flag on the edge the chamfer made.
#[test]
fn a_part_cut_later_keeps_what_its_flag_states() {
    let (doc, body, copy) = block(empty("structural_cut"));
    let (doc, raw) = prism(doc, &BASE, 1.0);
    let cells = Cells::of(&doc, raw);
    let edge = cells.edge([0.0, 0.0, 1.0], ALONG);
    let (doc, drill) = prism(doc, &[(0.2, 1.6), (0.6, 1.6), (0.6, 2.0), (0.2, 2.0)], 3.0);
    let (doc, bit) = beside(doc, raw, drill, -1.0);
    let (holed, base) = fixture::insert(
        doc.clone(),
        Node::Subtract {
            from: BodyRead::plain(Operand::output(raw, 0)),
            tool: Bodies::spelled(vec![BodyRead::plain(bit)]),
        },
    );
    let (holed, stand) = stood(holed, base);
    let [on, to] = front_flags(&holed, base, stand, body);
    let rows = at_rest(&seated(&holed, copy, on, to, 0.3));
    assert_eq!(rows, [SEAT, FLUSH], "a hole through the base");

    let chamfer = Node::chamfer(Operand::output(raw, 0), len(0.1), vec![edge]);
    let (doc, base) = fixture::insert(doc, chamfer);
    let (doc, stand) = stood(doc, base);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let bottom = over.face([0.0; 3], DOWN);
    let on = flag(body, &bottom, &over.edge([0.0; 3], ALONG));
    let top = under.face([0.0, 0.0, 1.0], UP);
    let front = under.face([0.0; 3], FRONT);
    let across = cut(plane(stand, &top), plane(stand, &front));
    let rows = at_rest(&seated(&doc, copy, on.clone(), across, 0.3));
    assert_eq!(rows, [SEAT], "a chamfer off the edge");
    let trim = flag(stand, &top, &under.edge([0.0, 0.1, 1.0], ALONG));
    let rows = at_rest(&seated(&doc, copy, on, trim, 0.3));
    assert_eq!(rows, [SEAT], "on the chamfer's edge");
}

/// A box from the origin, drawn as a rectangle, so its corners are square
/// whatever its numbers.
fn square_box(doc: ProfileDoc, [x, y, z]: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let program = LoopProgram::Rectangle {
        centre: [len(x / 2.0), len(y / 2.0)],
        width: len(x),
        height: len(y),
    };
    extruded(doc, vec![program], len(z))
}

/// **A part split later, or rounded at another corner, keeps what its flag
/// states**, and the wall that the split made is one like any other: a
/// block on half the base, flush in front and then at the section, whose
/// plane is a side of the base slid. The flag there is the top cut by the
/// section; read on the section's edge instead it states the seat, and the
/// walls stay a finding.
#[test]
fn a_part_split_or_rounded_later_keeps_what_its_flag_states() {
    let (doc, body, copy) = block(empty("structural_split"));
    let (doc, raw) = square_box(doc, [4.0, 3.0, 1.0]);
    let tool = fixture::plane_on(&doc, raw, [1.5, 0.0, 0.0], ALONG);
    let split = Node::Split {
        target: Operand::output(raw, 0).into(),
        tool,
    };
    let (halved, split) = fixture::insert(doc.clone(), split);
    let half = Operand::output(split, editor_core::SplitHalf::Above.port());
    let space = halved.operand_space(&half).expect("a space");
    let still = Node::place(
        BodyRead::plain(half),
        Operand::Var(space),
        editor_core::stand().bundle(),
    );
    let (halved, base) = fixture::insert(halved, still);
    let (halved, stand) = stood(halved, base);
    let [on, to] = front_flags(&halved, base, stand, body);
    let rows = at_rest(&seated(&halved, copy, on, to, 1.7));
    assert_eq!(rows, [SEAT, FLUSH], "a half's front");

    let (under, over) = (Cells::of(&halved, base), Cells::of(&halved, body));
    let on = flag(
        body,
        &over.face([0.0; 3], DOWN),
        &over.edge([0.0; 3], [0.0, 1.0, 0.0]),
    );
    let at = [1.5, 0.0, 1.0];
    let to = flag(stand, &under.face(at, UP), &under.edge(at, [0.0, 1.0, 0.0]));
    let across = cut(
        plane(stand, &under.face(at, UP)),
        plane(stand, &under.face(at, [-1.0, 0.0, 0.0])),
    );
    let section = |to| at_rest(&seated(&halved, copy, on.clone(), to, -1.0));
    assert_eq!(section(across), [SEAT, FLUSH], "the section");
    // Read off the section's edge, the forms outgrow the door's budget.
    assert_eq!(section(to), [SEAT, FLUSH_BY_VALUE], "on the section's edge");

    let corner = Cells::of(&doc, raw).edge([4.0, 0.0, 0.0], UP);
    let round = Node::fillet(Operand::output(raw, 0), len(0.25), vec![corner]);
    let (doc, base) = fixture::insert(doc, round);
    let (doc, stand) = stood(doc, base);
    let [on, to] = front_flags(&doc, base, stand, body);
    let doc = seated(&doc, copy, on, to, 0.3);
    // The census could not look at the seat
    // (`work/atrest/one-rounded-corner-leaves-a-parts-flat-seat-undecided.md`).
    let rows = at_rest(&doc);
    assert_eq!(rows, [FLUSH], "a rounded corner");
}

/// **Two blocks flagged on one edge are level with each other wherever one
/// construction makes them so**, though each mate writes the flag for
/// itself, and each is flush with the base. Two copies of one rectangle's
/// block are level at the front, the back and the top. A block whose front
/// is drawn between typed corners has a back that runs along that edge at
/// today's values alone, so two copies of it are not level there by the
/// mate, though each back is drawn level; and two blocks each typed a half high are not level at the top. The two
/// blocks' ends meet by the slides' numbers in each.
#[test]
fn two_blocks_on_one_flag_are_one_wall() {
    let row = |doc: ProfileDoc, bodies: [RecipeNodeId; 2]| {
        let (doc, base) = square_box(doc, [6.0, 3.0, 1.0]);
        let (doc, stood) = copy_of(doc, base);
        bodies
            .into_iter()
            .zip([0.5, 2.5])
            .fold(doc, |doc, (body, by)| {
                let (doc, copy) = copy_of(doc, body);
                let [on, to] = front_flags(&doc, base, stood, body);
                seated(&doc, copy, on, to, by)
            })
    };
    let said = |doc: &ProfileDoc| {
        let rows = at_rest(doc);
        let count = |word: &str| rows.iter().filter(|row| *row == word).count();
        assert_eq!((count(SEAT), count("SameOpposite unproven")), (2, 1));
        [count(FLUSH), count(FLUSH_BY_VALUE)]
    };
    let size = [2.0, 1.5, 0.5];
    let (doc, body) = square_box(empty("structural_row"), size);
    assert_eq!(
        said(&row(doc.clone(), [body; 2])),
        [5, 0],
        "one block twice"
    );
    let (doc, other) = square_box(doc, size);
    let rows = said(&row(doc, [body, other]));
    assert_eq!(rows, [3, 2], "two blocks alike in size alone");

    // One back for both, and a front for the second that is at the first's
    // today: each back is read from its own block's front.
    let length = editor_core::Dimension::Length;
    let (doc, back) = named(empty("structural_two_fronts"), "back", length, 1.5);
    let (doc, front) = named(doc, "front", length, 0.0);
    let deep = |doc, front: Formula| {
        let two = Formula::ratio(2, 1).expect("two");
        let middle = Formula::add(back.clone(), front.clone()).expect("a length");
        let program = LoopProgram::Rectangle {
            centre: [len(1.0), Formula::div(middle, two).expect("a length")],
            width: len(2.0),
            height: Formula::sub(back.clone(), front).expect("a length"),
        };
        extruded(doc, vec![program], len(0.5))
    };
    let (doc, body) = deep(doc, Formula::zero(length));
    let (doc, other) = deep(doc, front);
    let rows = said(&row(doc, [body, other]));
    assert_eq!(rows, [3, 2], "backs a front apart");

    let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point([len(x), len(y)]));
    let steps = vec![
        ProgramStep::At([len(2.0), len(1.5)]),
        ProgramStep::Angle(Formula::turn_over(2).expect("a half turn")),
        ProgramStep::Line(len(2.0)),
        to(0.0, 0.0),
        to(2.0, 0.0),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let doc = empty("structural_typed_row");
    let (doc, body) = extruded(doc, vec![LoopProgram::Chain(steps)], len(0.5));
    assert_eq!(said(&row(doc, [body; 2])), [4, 1], "a front typed level");
}

/// A headed bolt about its own `y`, turned from one profile: a shaft of
/// radius `shaft` from 0 to `grip.0`, and on it a head of radius 0.9 whose
/// underside is drawn from `grip.0` to `grip.1`.
fn bolt(doc: ProfileDoc, shaft: &Formula, grip: [Formula; 2]) -> (ProfileDoc, RecipeNodeId) {
    let to = |x: &Formula, y: &Formula| {
        ProgramStep::LineTo(ProgramTarget::Point([x.clone(), y.clone()]))
    };
    let (zero, head) = (Formula::zero(editor_core::Dimension::Length), len(0.9));
    let [inner, outer] = grip;
    let steps = vec![
        ProgramStep::At([zero.clone(), len(-2.0)]),
        to(shaft, &len(-2.0)),
        to(shaft, &inner),
        to(&head, &outer),
        to(&head, &len(0.4)),
        to(&zero, &len(0.4)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let program = ProfileProgram {
        loops: vec![LoopProgram::Chain(steps)],
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = fixture::insert(doc, Node::Profile(program));
    let whole = Formula::turn_over(1).expect("a turn");
    let turn = fixture::revolve_about(profile, (0.0, 0.0), fixture::along_y(), whole);
    fixture::insert(doc, turn)
}

/// A plate `4 × 3 × 1` with a hole of radius `bore` through its middle.
fn plate(doc: ProfileDoc, bore: &Formula) -> (ProfileDoc, RecipeNodeId) {
    let outline = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
    let mut loops = fixture::desc(vec![outline]).loops;
    loops.push(LoopProgram::Circle {
        centre: [len(2.0), len(1.5)],
        radius: bore.clone(),
    });
    extruded(doc, loops, len(1.0))
}

/// The rim of `body` of radius `r` centred at `at` about `axis`.
fn rim(doc: &ProfileDoc, body: RecipeNodeId, at: [f64; 3], axis: [f64; 3]) -> StableName {
    Cells::of(doc, body).edge(at, axis)
}

/// `copy` mated onto `stood` by `poses`, two pivots, opposed, and spun by
/// `spin`: what their union reads, each row once.
fn bolted_up(
    doc: ProfileDoc,
    [copy, stood]: [RecipeNodeId; 2],
    [on, to]: [Operand; 2],
    spin: f64,
) -> Vec<String> {
    let mate = fixture::sensed(on, to, MateSense::Opposed);
    let (doc, _) = fixture::mated(doc, copy, mate, &[(Coord::SPIN, ang(spin))]);
    let mut rows = glued(&doc, stood, copy);
    rows.sort();
    rows.dedup();
    rows
}

/// `body` stood in the space `beside` is in, `up` along its `z`.
fn beside(
    doc: ProfileDoc,
    beside: RecipeNodeId,
    body: RecipeNodeId,
    up: f64,
) -> (ProfileDoc, Operand) {
    let space = (doc.operand_space(&Operand::output(beside, 0))).expect("a space");
    let values = editor_core::Placed::unmated(vec![(Coord::slide(TargetAxis::Z), len(up))]);
    let read = BodyRead::plain(Operand::output(body, 0));
    let copy = Node::place(read, Operand::Var(space), values.bundle());
    let (doc, copy) = fixture::insert(doc, copy);
    (doc, Operand::output(copy, 0))
}

/// **A shaft is on the axis its head is mated by only where the part builds
/// it there**: a pin made of two discs, each centre typed, is mated by its
/// head's outer rim. The head is seated by the mate; the shaft stands in
/// the hole at today's numbers, and its fit is a finding though shaft and
/// hole read one radius.
#[test]
fn a_shaft_off_the_mated_axis_but_for_its_numbers_is_a_finding() {
    let length = editor_core::Dimension::Length;
    let (doc, r) = named(empty("structural_stepped"), "r", length, 0.5);
    let (doc, plate) = plate(doc, &r);
    let shaft = LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: r,
    };
    let (doc, shaft) = extruded(doc, vec![shaft], len(2.0));
    let (doc, head) = crate::flag_and_pivot_mates::rod(doc, 0.9, 0.4);
    let (doc, head) = beside(doc, shaft, head, 1.8);
    let members = vec![
        BodyRead::plain(Operand::output(shaft, 0)),
        BodyRead::plain(head),
    ];
    let members = Bodies::spelled(members);
    let (doc, pin) = fixture::insert(doc, Node::Union { members });
    let (doc, stood) = copy_of(doc, plate);
    let (doc, copy) = copy_of(doc, pin);
    // The head's own rim, and not the seam where the shaft leaves it.
    let cells = Cells::of(&doc, pin);
    let outer = editor_core::all_edges(&cells.ev, pin)
        .into_iter()
        .find(|name| {
            let at = editor_core::edge_frame(&cells.ev, pin, name).expect("a frame");
            let own = matches!(name.path[..], [editor_core::RoleSeg::From { .. }]);
            own && (at.origin.z - 1.8).abs() < 1e-9 && at.axis.z.abs() > 0.5
        })
        .expect("the head's lower rim");
    let mouth = rim(&doc, plate, [2.0, 1.5, 1.0], UP);
    let rows = bolted_up(
        doc,
        [copy, stood],
        [pivot(pin, &outer), pivot(stood, &mouth)],
        0.2,
    );
    assert_eq!(
        rows,
        ["SameOpposite MarginIdentity", "SameOpposite unproven"]
    );
}

/// **A bolt pivot-mated to its hole is seated and fitted by the mate**:
/// its head's underside on the plate, and its shaft in the hole where the
/// two read one radius. A radius typed twice leaves the fit a finding, and
/// so does an underside flat by two typed heights the seat.
///
/// Read off a union, since the census at rest has no lane for a curved
/// seat (`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`).
#[test]
fn a_bolt_pivot_mated_to_its_hole_is_seated_and_fitted_by_it() {
    let length = editor_core::Dimension::Length;
    let (doc, r) = named(empty("structural_bolt"), "r", length, 0.5);
    let (doc, grip) = named(doc, "grip", length, 0.0);
    let fitted = |bore: &Formula, under: [Formula; 2], spin: f64| {
        let (doc, plate) = plate(doc.clone(), bore);
        let (doc, bolt) = bolt(doc, &r, under);
        let (doc, stood) = copy_of(doc, plate);
        let (doc, copy) = copy_of(doc, bolt);
        let under = rim(&doc, bolt, [0.0; 3], [0.0, 1.0, 0.0]);
        let mouth = rim(&doc, plate, [2.0, 1.5, 1.0], UP);
        bolted_up(
            doc,
            [copy, stood],
            [pivot(bolt, &under), pivot(stood, &mouth)],
            spin,
        )
    };
    let flat = || [grip.clone(), grip.clone()];
    let (seat, fit) = ("SameOpposite MarginIdentity", "SameOpposite CarrierVerdict");
    let left = "SameOpposite unproven";
    assert_eq!(fitted(&r, flat(), 0.7), [fit, seat]);
    assert_eq!(fitted(&len(0.5), flat(), 0.2), [seat, left], "two radii");
    let typed = [grip.clone(), len(0.0)];
    assert_eq!(fitted(&r, typed, 0.2), [fit, left], "two heights");
}

/// **A pivot mate states the plane across its axis and nothing of the
/// spin**: a pin's end is flush in a hole's mouth, and a box is seated by
/// its corner, with its walls level with the plate's at the spin's number
/// alone.
#[test]
fn a_pivot_mate_states_its_seat_and_nothing_of_the_spin() {
    let (doc, plate) = plate(empty("structural_pin"), &len(0.5));
    let (doc, pin) = crate::flag_and_pivot_mates::rod(doc, 0.5, 0.4);
    let (doc, stood) = stood(doc, plate);
    let (doc, copy) = copy_of(doc, pin);
    let mate = fixture::same(
        pivot(pin, &rim(&doc, pin, [0.0; 3], UP)),
        pivot(stood, &rim(&doc, plate, [2.0, 1.5, 1.0], UP)),
    );
    let (doc, _) = fixture::mated(doc, copy, mate, &[(Coord::SPIN, ang(0.2))]);
    assert_eq!(at_rest(&doc), [FLUSH], "a pin's end in a hole's mouth");

    let seat = "SameOpposite MarginIdentity";
    let (doc, base) = square_box(empty("structural_corner"), [4.0, 3.0, 1.0]);
    let (doc, body) = square_box(doc, [2.0, 1.5, 0.5]);
    let (doc, stood) = copy_of(doc, base);
    let (doc, copy) = copy_of(doc, body);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], UP);
    let bottom = over.face([0.0; 3], DOWN);
    let mate = fixture::sensed(
        pivot_at(body, &bottom, &over.vertex([0.0; 3])),
        pivot_at(stood, &top, &under.vertex([0.0, 0.0, 1.0])),
        MateSense::Opposed,
    );
    let level = |spin: f64| {
        let (doc, _) = fixture::mated(doc.clone(), copy, mate.clone(), &[(Coord::SPIN, ang(spin))]);
        at_rest(&doc)
    };
    assert_eq!(level(0.0), [seat, FLUSH_BY_VALUE, FLUSH_BY_VALUE]);
    assert_eq!(level(0.3), [seat]);
}

/// **Two parts of other documents seated flush by a flag mate carry no
/// finding**: the seat by the mate, and the walls by what each part's own
/// document builds, resolved.
#[test]
fn two_parts_seated_flush_by_a_flag_carry_no_finding() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let mut store = PartStore::new();
    let mut part = |name: &str, size| {
        let (doc, body) = square_box(empty(name), size);
        let cells = Cells::of(&doc, body);
        let (doc_ref, _) = store.insert_part((doc, body), geom_core::Tol::witness());
        (doc_ref, cells)
    };
    let (base, under) = part("structural_part_base", [4.0, 3.0, 1.0]);
    let (foot, over) = part("structural_part_foot", [2.0, 1.5, 0.5]);
    let opts = with_resolver(store);
    let doc = empty("structural_parts");
    let (doc, stood) = fixture::insert(doc, fixture::mated_instance(base));
    let (doc, copy) = fixture::insert(doc, fixture::mated_instance(foot));
    let on = flag(
        copy,
        &over.face([0.0; 3], DOWN),
        &over.edge([0.0; 3], ALONG),
    );
    let at = [0.0, 0.0, 1.0];
    let to = flag(stood, &under.face(at, UP), &under.edge(at, ALONG));
    let doc = seated(&doc, copy, on, to, 0.5);
    let ev = fixture::run(&doc, &opts);
    let rows: Vec<_> = crate::coincidence_door::at_rest_rows(&doc, &ev)
        .into_iter()
        .map(|(_, row)| row.relation)
        .collect();
    use topo::Relation::{SameOpposite, SameOriented};
    assert_eq!(rows, [SameOpposite, SameOriented], "seated and flush");
    assert_eq!(unproven(&doc, &ev), Vec::new());
}

/// The two copies `a` and `b` unioned: each pair of faces the union read
/// on one carrier, with what the door makes of it.
fn glued(doc: &ProfileDoc, a: RecipeNodeId, b: RecipeNodeId) -> Vec<String> {
    use topo::DecisionSite::{CarrierLadder, PlaneLadder};
    let members = [a, b].map(|at| BodyRead::plain(Operand::output(at, 0)));
    let members = Bodies::spelled(members.to_vec());
    let (doc, union) = fixture::insert(doc.clone(), Node::Union { members });
    let ev = fixture::run(&doc, &EvalOptions::default());
    let failed = crate::corpus::failures(&ev);
    assert_eq!(failed, Vec::<String>::new());
    let rows: Vec<_> = (ev.value(union).expect("the union").coincidences.iter())
        .filter(|row| matches!(row.site, PlaneLadder | CarrierLadder))
        .cloned()
        .collect();
    let proofs = proofs(&doc, union, &rows);
    rows.iter().zip(&proofs).map(|(r, p)| said(r, p)).collect()
}

/// **A union of a flush seat glues the mate's faces**, with no finding on
/// either pair.
#[test]
fn a_union_of_a_flush_seat_glues_the_mates_faces() {
    let (doc, base, stood) = stood_base(empty("structural_union"));
    let (doc, body, copy) = block(doc);
    let [on, to] = front_flags(&doc, base, stood, body);
    let doc = seated(&doc, copy, on, to, 0.3);
    assert_eq!(glued(&doc, stood, copy), [SEAT, FLUSH]);
}
