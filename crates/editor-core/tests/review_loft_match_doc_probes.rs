//! **Review probes of a document's loft and its match**
//! (`crates/sweep/README.md`, "A loft's correspondence is written on the
//! loft"): sections drawn in opposite senses, a profile that gains or
//! loses a step under a loft, a fraction written through the slot door,
//! and three sections saved and loaded.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture::{in_space, insert, len, run, scl, step};
use editor_core::{
    Axis3, DocEdit, DrawnPiece, EvalOptions, Formula, LoftMatch, LoftSection, LoftStrut,
    LoftStrutEnd, LoopProgram, Maintenance, Node, NodeErrorKind, PieceRole, ProfileDoc,
    ProfileProgram, RecipeNodeId, SlotId, StableName, StationMove, StepId, ValuePayload,
};
use geom_core::Tol;

type End = LoftStrutEnd<Formula>;

fn doc(label: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(label, Tol::witness())
}

fn drawn(doc: ProfileDoc, loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops: vec![loop_],
            ids: Vec::new(),
        }),
    )
}

fn steps(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<StepId> {
    match doc.node(profile) {
        Some(Node::Profile(program)) => program.ids[0].clone(),
        other => panic!("a profile, got {other:?}"),
    }
}

fn leg(step: StepId) -> DrawnPiece {
    DrawnPiece {
        step,
        role: PieceRole::Leg,
        member: Vec::new(),
    }
}

fn part(step: StepId, k: u32) -> DrawnPiece {
    DrawnPiece {
        step,
        role: PieceRole::Piece(k),
        member: Vec::new(),
    }
}

fn vertex(piece: DrawnPiece) -> End {
    LoftStrutEnd::Vertex { piece }
}

fn along(piece: DrawnPiece, fraction: f64) -> End {
    LoftStrutEnd::Along {
        piece,
        fraction: scl(fraction),
    }
}

fn struts(ends: Vec<Vec<End>>) -> LoftMatch<Formula> {
    LoftMatch::Struts(
        ends.into_iter()
            .map(|ends| LoftStrut { ends, id: None })
            .collect(),
    )
}

fn up(profile: RecipeNodeId, z: f64) -> LoftSection<editor_core::Operand, Formula> {
    LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![StationMove::Slide {
            along: Axis3::Z,
            by: len(z),
        }],
    }
}

fn names(ev: &editor_core::Evaluation<f64>, loft: RecipeNodeId) -> BTreeSet<StableName> {
    let table = ev
        .table_at(loft)
        .unwrap_or_else(|| panic!("the loft evaluates: {:?}", ev.node_error(loft)));
    table.iter().map(|(name, _)| name.clone()).collect()
}

fn volume(ev: &editor_core::Evaluation<f64>, loft: RecipeNodeId) -> f64 {
    let tol = Tol::witness();
    let body = match ev.value(loft).map(|value| &value.payload) {
        Some(ValuePayload::Body(body)) => in_space(body),
        _ => panic!("the loft builds: {:?}", ev.node_error(loft)),
    };
    topo::mass_properties(
        &topo::test_support::finished("a loft", body, tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("the body measures")
    .enclosure
    .volume
}

fn refusal(doc: &ProfileDoc, loft: RecipeNodeId) -> (NodeErrorKind, String) {
    let ev = run(doc, &EvalOptions::default());
    let error = ev.node_error(loft).expect("the loft refuses");
    (error.kind.clone(), error.spoken(doc, &ev).to_string())
}

const CLOCKWISE: [(f64, f64); 4] = [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)];
const COUNTER: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// **A square drawn clockwise lofts straight to the same square drawn
/// counterclockwise**, each strut written at the corner it names on both
/// and one a quarter up the left side of both: a vertex is where its
/// piece starts as drawn and a fraction is counted as drawn, on a loop
/// the kernel walks the other way and on one it does not, so the body is
/// the box and no wall twists.
#[test]
fn sections_drawn_in_opposite_senses_join_where_they_say() {
    let (d, a) = drawn(
        doc("probe-senses"),
        LoopProgram::polygon(CLOCKWISE).unwrap(),
    );
    let (d, b) = drawn(d, LoopProgram::polygon(COUNTER).unwrap());
    let (p, q) = (steps(&d, a), steps(&d, b));
    let (p, q) = (&p[1..], &q[1..]);
    // Clockwise leg k starts at CLOCKWISE[k], counter leg k at COUNTER[k].
    let matching = struts(vec![
        vec![vertex(leg(p[0])), vertex(leg(q[0]))],
        vec![vertex(leg(p[1])), vertex(leg(q[3]))],
        vec![vertex(leg(p[2])), vertex(leg(q[2]))],
        vec![vertex(leg(p[3])), vertex(leg(q[1]))],
        // (−1, −0.5): a quarter up the clockwise square's first leg, and
        // three quarters down the other's last.
        vec![along(leg(p[0]), 0.25), along(leg(q[3]), 0.75)],
    ]);
    for (first, second) in [(a, b), (b, a)] {
        let LoftMatch::Struts(list) = matching.clone() else {
            unreachable!()
        };
        let list = list
            .into_iter()
            .map(|mut strut| {
                if first == b {
                    strut.ends.reverse();
                }
                strut
            })
            .collect();
        let (d, loft) = insert(
            d.clone(),
            Node::Loft {
                first: first.into(),
                first_id: None,
                then: vec![up(second, 3.0)],
                matching: LoftMatch::Struts(list),
                v_degree: Formula::count(1),
            },
        );
        let ev = run(&d, &EvalOptions::default());
        let got = volume(&ev, loft);
        assert!((got - 12.0).abs() < 1e-9, "the box holds 12, and not {got}");
    }
}

/// A box of two unit-cornered squares drawn as paths, struts through the
/// corners and one half way along the first leg of each.
fn cut_box(label: &str) -> (ProfileDoc, [RecipeNodeId; 3]) {
    let (d, a) = drawn(doc(label), LoopProgram::polygon(COUNTER).unwrap());
    let (d, b) = drawn(d, LoopProgram::polygon(COUNTER).unwrap());
    let (p, q) = (steps(&d, a), steps(&d, b));
    let mut ends: Vec<Vec<End>> = (1..5)
        .map(|k| vec![vertex(leg(p[k])), vertex(leg(q[k]))])
        .collect();
    ends.push(vec![along(leg(p[1]), 0.5), along(leg(q[1]), 0.5)]);
    let (d, loft) = insert(
        d,
        Node::Loft {
            first: a.into(),
            first_id: None,
            then: vec![up(b, 2.0)],
            matching: struts(ends),
            v_degree: Formula::count(1),
        },
    );
    (d, [a, b, loft])
}

/// **A profile that gains a corner under a loft keeps every strut on its
/// own piece, and the loft refuses for the corner that has none**; one
/// that loses a leg reports the strut it strands.
#[test]
fn a_profile_that_gains_or_loses_a_step_never_moves_a_strut_to_another() {
    let (d, [a, _, loft]) = cut_box("probe-steps");
    let ev = run(&d, &EvalOptions::default());
    assert!((volume(&ev, loft) - 8.0).abs() < 1e-9);
    let kept = steps(&d, a);

    // A fifth corner on the right side, every old step kept.
    let five = [
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.5, 0.0),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    let ids = vec![vec![
        Some(kept[0]),
        Some(kept[1]),
        Some(kept[2]),
        None,
        Some(kept[3]),
        Some(kept[4]),
    ]];
    let applied = d
        .apply(
            &DocEdit::SetProgram {
                node: a,
                loops: vec![LoopProgram::polygon(five).unwrap()],
                ids,
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    assert!(
        !applied
            .maintenance
            .iter()
            .any(|m| matches!(m, Maintenance::StrandedStrut { .. })),
        "no piece went away: {:?}",
        applied.maintenance
    );
    let (kind, text) = refusal(&applied.doc, loft);
    eprintln!("a corner added: {text}");
    assert!(
        matches!(
            &kind,
            NodeErrorKind::Skin { error, .. }
                if matches!(**error, sweep::SkinError::Match(sweep::MatchError::VertexWithoutStrut { section: 0, .. }))
        ),
        "{kind:?}"
    );

    // The last leg's step dropped: the square is a triangle.
    let three = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)];
    let applied = d
        .apply(
            &DocEdit::SetProgram {
                node: a,
                loops: vec![LoopProgram::polygon(three).unwrap()],
                ids: vec![vec![
                    Some(kept[0]),
                    Some(kept[1]),
                    Some(kept[2]),
                    Some(kept[3]),
                ]],
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    let stranded: Vec<usize> = applied
        .maintenance
        .iter()
        .filter_map(|m| match m {
            Maintenance::StrandedStrut { strut, .. } => Some(*strut),
            _ => None,
        })
        .collect();
    eprintln!("a leg dropped: {:?}", applied.maintenance);
    assert_eq!(stranded, [3], "the strut at the dropped leg's start");
    let (kind, text) = refusal(&applied.doc, loft);
    eprintln!("a leg dropped: {text}");
    assert!(
        matches!(kind, NodeErrorKind::LoftStrut { strut: 3, .. }),
        "{kind:?}"
    );
}

/// **A fraction is a slot of the loft**: written through the slot door it
/// moves the strut and renames nothing, and one outside its side refuses
/// at evaluation, naming the strut.
#[test]
fn a_fraction_written_through_the_slot_door_moves_its_strut() {
    let (d, [_, _, loft]) = cut_box("probe-slot");
    let before = names(&run(&d, &EvalOptions::default()), loft);
    let set = |value: f64| DocEdit::SetParam {
        node: loft,
        slot: SlotId::StrutFraction {
            strut: 4,
            section: 1,
        },
        value: scl(value).into(),
        fresh: Vec::new(),
    };
    let (moved, _) = step(d.clone(), set(0.9));
    let ev = run(&moved, &EvalOptions::default());
    assert_eq!(names(&ev, loft), before, "the edit renames nothing");
    // The two walls it parts stay in the side's plane, so the box still
    // holds 8.
    let got = volume(&ev, loft);
    assert!((got - 8.0).abs() < 1e-6, "{got}");

    let (out, _) = step(d, set(1.25));
    let (kind, text) = refusal(&out, loft);
    eprintln!("a fraction past its side: {text}");
    assert!(
        matches!(
            &kind,
            NodeErrorKind::Skin { error, .. }
                if matches!(**error, sweep::SkinError::Match(sweep::MatchError::EndNotWithin { strut: 4, section: 1, .. }))
        ),
        "{kind:?}"
    );
}

/// **A rectangle, a circle and a rectangle again**, at v-degree 1: every
/// name is one entity's, a strut within a side names what it starts on
/// each slab, and the names are the same after a save and a load.
#[test]
fn three_sections_are_named_once_and_load_back_named_alike() {
    let rect = || LoopProgram::rectangle(0.0, 0.0, 20.0, 10.0).unwrap();
    let (d, a) = drawn(doc("probe-three"), rect());
    let (d, b) = drawn(d, LoopProgram::circle(0.0, 0.0, 4.0).unwrap());
    let (d, c) = drawn(d, rect());
    let (r, o, s) = (steps(&d, a)[0], steps(&d, b)[0], steps(&d, c)[0]);
    let on = |rect: &dyn Fn(StepId) -> End, circle: End| vec![rect(r), circle, rect(s)];
    let matching = struts(vec![
        on(&|x| vertex(part(x, 0)), along(part(o, 1), 0.25)),
        on(&|x| vertex(part(x, 1)), along(part(o, 1), 0.75)),
        on(&|x| along(part(x, 1), 0.5), vertex(part(o, 0))),
        on(&|x| vertex(part(x, 2)), along(part(o, 0), 0.25)),
        on(&|x| vertex(part(x, 3)), along(part(o, 0), 0.75)),
        on(&|x| along(part(x, 3), 0.5), vertex(part(o, 1))),
    ]);
    let (d, loft) = insert(
        d,
        Node::Loft {
            first: a.into(),
            first_id: None,
            then: vec![up(b, 10.0), up(c, 20.0)],
            matching,
            v_degree: Formula::count(1),
        },
    );
    let ev = run(&d, &EvalOptions::default());
    let before = names(&ev, loft);
    let want = 2.0 * sweep::test_support::square_to_round_volume(4.0, 10.0);
    let got = volume(&ev, loft);
    assert!((got - want).abs() < 1e-6 * want, "{got} and not {want}");

    let text = editor_core::save(&d, Tol::witness()).unwrap();
    let back = editor_core::load(&text, Tol::witness()).unwrap();
    assert_eq!(back.node(loft), d.node(loft));
    assert_eq!(names(&run(&back, &EvalOptions::default()), loft), before);
    assert_eq!(editor_core::save(&back, Tol::witness()).unwrap(), text);
}
