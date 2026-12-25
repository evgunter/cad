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

use crate::coincidence_door::{proof, proof_words, unproven};
use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{
    Cells, block, copy_of, cut, empty, flag, named, pivot, plane, prism, stood_base,
};
use editor_core::{
    Bodies, BodyRead, Coord, EvalOptions, Formula, LoopProgram, Mate, MateSense, Node, Operand,
    ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, StableName, TargetAxis,
};

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];
const FRONT: [f64; 3] = [0.0, -1.0, 0.0];
const ALONG: [f64; 3] = [1.0, 0.0, 0.0];

/// Each row the census decided of `doc`'s copies at rest, with what the
/// door makes of it.
fn at_rest(doc: &ProfileDoc) -> Vec<String> {
    let ev = fixture::run(doc, &EvalOptions::default());
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    let mut rows: Vec<String> = crate::coincidence_door::at_rest_rows(doc, &ev)
        .iter()
        .map(|(node, row)| {
            let word = proof_words(&proof(doc, *node, row));
            let word = word.split('/').next().expect("a word");
            format!("{:?} {word}", row.relation)
        })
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

/// A side view drawn from the origin along `+x` for 2, turned left by
/// `corner`, on for `rise`, and closed over a last corner at `(0, rise)`,
/// extruded by `deep`: its bottom, and the wall that rises from the
/// bottom's far end.
fn side_view(doc: ProfileDoc, corner: Formula, rise: f64, deep: f64) -> (ProfileDoc, RecipeNodeId) {
    let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point([len(x), len(y)]));
    let steps = vec![
        ProgramStep::At([len(0.0), len(0.0)]),
        ProgramStep::Angle(Formula::zero(editor_core::Dimension::Angle)),
        ProgramStep::Line(len(2.0)),
        ProgramStep::Turn(corner),
        ProgramStep::Line(len(rise)),
        to(0.0, rise),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    extruded(doc, vec![LoopProgram::Chain(steps)], len(deep))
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

/// `body` stood in the world by typed slides and spins.
fn stood(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let (doc, copy) = copy_of(doc, body);
    let values = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(0.3)),
        (Coord::slide(TargetAxis::Z), len(1.1)),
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
    for (on, to) in [
        (made_on.clone(), made_to.clone()),
        (made_on, to),
        (on, made_to),
    ] {
        let doc = seated(&doc, copy, on, to, 0.3);
        assert_eq!(at_rest(&doc), [SEAT, FLUSH], "a plane cut by a plane");
    }

    let rest = fixture::opposed(plane(body, &bottom), plane(stood, &top));
    let level = [
        (Coord::slide(TargetAxis::X), len(0.3)),
        (Coord::slide(TargetAxis::Y), len(0.0)),
    ];
    let (doc, _) = fixture::mated(doc, copy, rest, &level);
    let rows = at_rest(&doc);
    assert!(
        rows.contains(&SEAT.to_owned()) && rows.contains(&FLUSH_BY_VALUE.to_owned()),
        "a wall level by a number is a finding: {rows:?}"
    );
}

/// **A wall against a fence is the mate's too**: the fence's plane is
/// turned over inside the cut, so the two walls face each other.
#[test]
fn a_wall_against_a_fence_is_one_with_it() {
    let (doc, base, stood) = stood_base(empty("structural_fence"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let tread = under.face([4.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
    let fence = under.face([1.0, 1.0, 0.0], ALONG);
    let (bottom, side) = (
        over.face([0.0; 3], DOWN),
        over.face([0.0; 3], [-1.0, 0.0, 0.0]),
    );
    let on = cut(plane(body, &bottom), plane(body, &side));
    let to = cut(plane(stood, &tread), fixture::flip(plane(stood, &fence)));
    let doc = seated(&doc, copy, on, to, 0.1);
    assert_eq!(at_rest(&doc), ["SameOpposite MarginIdentity", SEAT]);
}

/// **Two walls are one only where each part builds its own at one angle**.
/// A base and a foot are drawn in side view, so each wall stands at the
/// angle its profile turns by, and the two are flush by a flag mate at the
/// corner. Two quarter turns are one angle. A quarter turn in one part and
/// 90 degrees typed in the other are one at today's value alone, and so
/// are 90 degrees typed in each; and 90 degrees typed with the angle
/// moved leaves no flush pair to report.
#[test]
fn a_wall_at_an_angle_that_is_ninety_today_is_a_finding() {
    let quarter = || Formula::turn_over(4).expect("a quarter turn");
    let typed = |deg: f64| ang(deg.to_radians());
    let seat = |base: Formula, foot: Formula| {
        let (doc, base) = side_view(empty("structural_angle"), base, 1.0, 1.0);
        let (doc, foot) = side_view(doc, foot, 0.5, 1.0);
        let (doc, stood) = stood(doc, base);
        let (doc, copy) = copy_of(doc, foot);
        let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, foot));
        // The two bottoms, corner on corner: the foot hangs under the base.
        let corner = [2.0, 0.0, 0.0];
        let on = flag(foot, &over.face(corner, FRONT), &over.edge(corner, UP));
        let to = flag(stood, &under.face(corner, FRONT), &under.edge(corner, UP));
        at_rest(&seated(&doc, copy, on, to, 0.0))
    };
    let caps = "SameOriented";
    let flush = |rows: &[String]| {
        rows.iter()
            .filter(|row| row.starts_with(caps))
            .cloned()
            .collect::<Vec<_>>()
    };
    let one = seat(quarter(), quarter());
    assert!(one.contains(&SEAT.to_owned()), "{one:?}");
    assert!(
        one.contains(&FLUSH.to_owned()),
        "two quarter turns: {one:?}"
    );
    // The caps are level by the slide's number; the walls are the row more.
    let level = flush(&one)
        .iter()
        .filter(|row| *row == FLUSH_BY_VALUE)
        .count();
    for (base, foot) in [
        (quarter(), typed(90.0)),
        (typed(90.0), quarter()),
        (typed(90.0), typed(90.0)),
    ] {
        let rows = seat(base, foot);
        assert!(rows.contains(&SEAT.to_owned()), "{rows:?}");
        let found = flush(&rows);
        assert!(!found.contains(&FLUSH.to_owned()), "{rows:?}");
        assert_eq!(found.len(), level + 1, "the walls are found: {rows:?}");
    }
    let rows = seat(quarter(), typed(85.0));
    assert_eq!(flush(&rows).len(), level, "no flush pair: {rows:?}");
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
        // The copy of the block as it was built is not in the scene.
        let rows = at_rest(&seated(&doc, copy, on, to, 0.3));
        rows
    };
    assert_eq!(seat(&near, 0.05), [SEAT], "leaning off the wall below");
    assert_eq!(seat(&far, 0.05), [SEAT, FLUSH], "another wall leans");
}

/// **What is cut into a part elsewhere, or off the edge itself, leaves the
/// seat and the flush pair the mate's**: a hole through the base, and a
/// chamfer of the very edge, whose two faces a flag is still cut from. A
/// flag on the edge the chamfer made lies off the wall, and gives no flush
/// pair.
#[test]
fn a_part_cut_later_keeps_what_its_flag_states() {
    let (doc, body, copy) = block(empty("structural_cut"));
    let (doc, raw) = prism(doc, &crate::flag_and_pivot_mates::BASE, 1.0);
    let cells = Cells::of(&doc, raw);
    let edge = cells.edge([0.0, 0.0, 1.0], ALONG);
    let (doc, drill) = prism(doc, &[(0.2, 1.6), (0.6, 1.6), (0.6, 2.0), (0.2, 2.0)], 3.0);
    let space = doc
        .operand_space(&Operand::output(raw, 0))
        .expect("a space");
    let (doc, bit) = fixture::insert(
        doc,
        Node::place(
            BodyRead::plain(Operand::output(drill, 0)),
            Operand::Var(space),
            editor_core::stand().bundle(),
        ),
    );
    let (holed, base) = fixture::insert(
        doc.clone(),
        Node::Subtract {
            from: BodyRead::plain(Operand::output(raw, 0)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::output(bit, 0))]),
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
    assert_eq!(rows[0], SEAT);
    let trim = flag(stand, &top, &under.edge([0.0, 0.1, 1.0], ALONG));
    let rows = at_rest(&seated(&doc, copy, on, trim, 0.3));
    assert_eq!(rows, [SEAT], "the walls stand a chamfer apart");
}

/// **Two blocks flagged on one edge are level with each other**, though
/// each mate writes the flag for itself, and each is flush with the base.
#[test]
fn two_blocks_on_one_flag_are_one_wall() {
    let (doc, base, stood) = stood_base(empty("structural_row"));
    let (doc, body, copy) = block(doc);
    let (doc, second) = copy_of(doc, body);
    let [on, to] = front_flags(&doc, base, stood, body);
    let doc = seated(&doc, copy, on.clone(), to.clone(), 0.0);
    let doc = seated(&doc, second, on, to, 2.0);
    let rows = at_rest(&doc);
    let count = |word: &str| rows.iter().filter(|row| *row == word).count();
    assert_eq!((count(SEAT), count(FLUSH)), (2, 3), "{rows:?}");
}

/// A headed bolt about its own `z`, turned from one profile: a shaft of
/// radius `shaft` from 0 to 2, and a head of radius 0.9 on it.
fn bolt(doc: ProfileDoc, shaft: &Formula) -> (ProfileDoc, RecipeNodeId) {
    let to = |x: Formula, y| ProgramStep::LineTo(ProgramTarget::Point([x, len(y)]));
    let zero = || Formula::zero(editor_core::Dimension::Length);
    let program = ProfileProgram {
        loops: vec![LoopProgram::Chain(vec![
            ProgramStep::At([zero(), len(0.0)]),
            to(shaft.clone(), 0.0),
            to(shaft.clone(), 2.0),
            to(len(0.9), 2.0),
            to(len(0.9), 2.4),
            to(zero(), 2.4),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])],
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

/// **A bolt pivot-mated to its hole carries no finding**: its head's seat
/// is the mate's, and so is the fit of its shaft where shaft and hole read
/// one radius. Two radii typed alike keep the fit's finding, at the radius
/// and not at the axis; a clearance hole gives the seat alone; and the
/// spin, which the mate does not state, moves none of it.
#[test]
fn a_bolt_pivot_mated_to_its_hole_carries_no_finding() {
    let doc = empty("structural_bolt");
    let (doc, r) = named(doc, "r", editor_core::Dimension::Length, 0.5);
    let seat = |shaft: &Formula, bore: &Formula, spin: f64| {
        let (doc, plate) = plate(doc.clone(), bore);
        let (doc, bolt) = bolt(doc, shaft);
        let (doc, stood) = stood(doc, plate);
        let (doc, copy) = copy_of(doc, bolt);
        let under = rim(&doc, bolt, [0.0, 2.0, 0.0], [0.0, 1.0, 0.0]);
        let mouth = rim(&doc, plate, [2.0, 1.5, 1.0], UP);
        let mut said = Vec::new();
        for sense in [MateSense::Same, MateSense::Opposed] {
            let mate: Mate<Formula> =
                fixture::sensed(pivot(bolt, &under), pivot(stood, &mouth), sense);
            let (doc, _) = fixture::mated(doc.clone(), copy, mate, &[(Coord::SPIN, ang(spin))]);
            said.push(at_rest(&doc));
        }
        said
    };
    println!("one {:?}", seat(&r, &r, 0.7));
    println!("typed {:?}", seat(&len(0.5), &len(0.5), 0.0));
    println!("clear {:?}", seat(&len(0.45), &len(0.5), 0.0));
}

/// The two copies `a` and `b` unioned.
#[test]
fn a_union_of_a_flush_seat_glues_the_mates_faces() {
    let (doc, base, stood) = stood_base(empty("structural_union"));
    let (doc, body, copy) = block(doc);
    let [on, to] = front_flags(&doc, base, stood, body);
    let doc = seated(&doc, copy, on, to, 0.3);
    let members = [stood, copy].map(|at| BodyRead::plain(Operand::output(at, 0)));
    let (doc, union) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members.to_vec()),
        },
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    let faces: Vec<String> = crate::coincidence_door::proved_rows(&doc, &ev)
        .into_iter()
        .filter(|(node, ..)| *node == union)
        .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
        .filter(|(row, _)| row.site == topo::DecisionSite::PlaneLadder)
        .map(|(row, proof)| format!("{:?} {}", row.relation, proof_words(&proof)))
        .collect();
    assert_eq!(faces, [SEAT, FLUSH]);
}
