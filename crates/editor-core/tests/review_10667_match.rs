//! Review probes of PR 10667, a loft's written match in a document: what
//! an edit that keeps a step and drops one of its pieces reports, what is
//! said of a piece its profile never drew, what a split circle is called,
//! and that struts on a repeated hole's sides build and cross a split.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{
    index, insert, len, place, run, run_with_prior, scalar_of, scl, section_ids, split_world,
};
use editor_core::{
    Axis3, DocEdit, DrawnPiece, EvalOptions, Formula, LoftMatch, LoftSection, LoftStrut,
    LoftStrutEnd, LoopProgram, Maintenance, Node, PieceRole, ProfileDoc, ProfileProgram,
    RecipeNodeId, StationMove, StepId,
};
use geom_core::Tol;

type End = LoftStrutEnd<Formula>;

fn drawn(doc: ProfileDoc, loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId, StepId) {
    let (doc, id) = insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops: vec![loop_],
            ids: Vec::new(),
        }),
    );
    let step = match doc.node(id) {
        Some(Node::Profile(program)) => program.ids[0][0],
        other => panic!("a profile, got {other:?}"),
    };
    (doc, id, step)
}

fn piece(step: StepId, k: u32) -> DrawnPiece {
    DrawnPiece {
        step,
        role: PieceRole::Piece(k),
        member: Vec::new(),
    }
}

fn corners(n: u32, a: StepId, b: StepId) -> Vec<[End; 2]> {
    (0..n)
        .map(|k| {
            [a, b].map(|step| End::Vertex {
                piece: piece(step, k),
            })
        })
        .collect()
}

fn lofted(
    doc: ProfileDoc,
    [a, b]: [RecipeNodeId; 2],
    ends: Option<Vec<[End; 2]>>,
) -> (ProfileDoc, RecipeNodeId) {
    let matching = ends.map_or(LoftMatch::InOrder, |ends| {
        LoftMatch::Struts(
            ends.into_iter()
                .map(|ends| LoftStrut {
                    ends: ends.into(),
                    id: None,
                })
                .collect(),
        )
    });
    insert(
        doc,
        Node::Loft {
            first: a.into(),
            first_id: None,
            then: vec![LoftSection {
                id: None,
                profile: b.into(),
                station: vec![StationMove::Slide {
                    along: Axis3::Z,
                    by: len(1.0),
                }],
            }],
            matching,
            v_degree: Formula::count(1),
        },
    )
}

fn said(doc: &ProfileDoc, loft: RecipeNodeId) -> String {
    let ev = run(doc, &EvalOptions::default());
    ev.node_error(loft)
        .expect("the loft refuses")
        .spoken(doc, &ev)
        .to_string()
}

fn split(n: u32) -> LoopProgram<Formula> {
    LoopProgram::circle_split(0.0, 0.0, 2.0, n, 0.0).unwrap()
}

/// **An edit that keeps a step and drops the piece a strut ends on
/// reports the strut**, as it reports a name on that piece
/// (`Took::Piece`). Red where only a dropped step is looked for.
#[test]
fn a_piece_a_kept_step_drops_strands_its_strut() {
    let doc = ProfileDoc::empty_derived("review-10667-dropped-piece", Tol::witness());
    let (doc, a, p) = drawn(doc, split(6));
    let (doc, b, q) = drawn(doc, split(6));
    let (doc, loft) = lofted(doc, [a, b], Some(corners(6, p, q)));
    let applied = doc
        .apply(
            &DocEdit::SetProgram {
                node: a,
                loops: vec![split(4)],
                ids: vec![vec![Some(p)]],
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    assert!(said(&applied.doc, loft).contains("strut 5"));
    let stranded: Vec<usize> = applied
        .maintenance
        .iter()
        .filter_map(|m| match m {
            Maintenance::StrandedStrut { strut, .. } => Some(*strut),
            _ => None,
        })
        .collect();
    assert_eq!(stranded, [4, 5], "the two struts whose pieces are gone");
}

/// **A strut on a piece its profile never drew is not said to have lost
/// it.** Red where the refusal says that the profile "no longer" draws it.
#[test]
fn a_piece_never_drawn_is_not_said_to_be_gone() {
    let square = || LoopProgram::rectangle(0.0, 0.0, 4.0, 4.0).unwrap();
    let doc = ProfileDoc::empty_derived("review-10667-never-drawn", Tol::witness());
    let (doc, a, p) = drawn(doc, square());
    let (doc, b, q) = drawn(doc, square());
    let mut ends = corners(4, p, q);
    ends.push([(p, 7), (q, 0)].map(|(step, k)| End::Along {
        piece: piece(step, k),
        fraction: scl(0.5),
    }));
    let (doc, loft) = lofted(doc, [a, b], Some(ends));
    let text = said(&doc, loft);
    assert!(!text.contains("no longer"), "{text}");
}

/// **A circle its author split in two is not called a circle read as two
/// arcs**: the two arcs are what was written.
#[test]
fn a_circle_split_in_two_is_said_as_written() {
    let doc = ProfileDoc::empty_derived("review-10667-split-circle", Tol::witness());
    let (doc, a, _) = drawn(doc, LoopProgram::rectangle(0.0, 0.0, 4.0, 4.0).unwrap());
    let (doc, b, _) = drawn(doc, split(2));
    let (doc, loft) = lofted(doc, [a, b], None);
    let text = said(&doc, loft);
    assert!(!text.contains("a circle, read as two arcs"), "{text}");
}

/// **Struts end on the sides of each member of a repeated hole**, and a
/// split carries them: the body builds in the document and in the part.
#[test]
fn struts_on_a_repeated_holes_sides_build_and_cross_a_split() {
    // A step the cut leaves behind, so that the part mints another index.
    let doc = ProfileDoc::empty_derived("review-10667-repeated", Tol::witness());
    let (doc, ..) = drawn(doc, split(3));
    let (doc, k) = index(doc, "k", 2);
    let plate = || {
        vec![
            LoopProgram::rectangle(0.0, 0.0, 12.0, 6.0).unwrap(),
            LoopProgram::Each {
                index: Formula::var(k, editor_core::Dimension::Count),
                body: Box::new(LoopProgram::Circle {
                    centre: [Formula::mul(scalar_of(k), len(3.0)).unwrap(), len(0.0)],
                    radius: len(1.0),
                }),
            },
        ]
    };
    let profile = |doc| {
        insert(
            doc,
            Node::Profile(ProfileProgram {
                on: None,
                loops: plate(),
                ids: Vec::new(),
            }),
        )
    };
    let (doc, a) = profile(doc);
    let (doc, b) = profile(doc);
    let ids = |id| match doc.node(id) {
        Some(Node::Profile(program)) => program.ids.clone(),
        other => panic!("a profile, got {other:?}"),
    };
    let (p, q) = (ids(a), ids(b));
    let mut ends = corners(4, p[0][0], q[0][0]);
    for member in 0..2 {
        let on = |step, side| DrawnPiece {
            member: vec![(k, member)],
            ..piece(step, side)
        };
        for side in 0..2 {
            ends.push([p[1][0], q[1][0]].map(|step| End::Vertex {
                piece: on(step, side),
            }));
        }
        ends.push([p[1][0], q[1][0]].map(|step| End::Along {
            piece: on(step, 1),
            fraction: scl(0.25),
        }));
    }
    let (doc, loft) = lofted(doc, [a, b], Some(ends));
    let ev = run(&doc, &EvalOptions::default());
    assert!(ev.usable(loft).is_ok(), "{:?}", ev.node_error(loft));
    let doc = place(doc, loft).0;
    let out = split_world(
        &doc,
        &[a, b, loft].into_iter().collect(),
        editor_core::DocumentId::derive("review-10667-repeated-part"),
        Tol::witness(),
        None,
    )
    .expect("the split carries the loft");
    assert_ne!(out.part.var_named("k"), Some(k), "the part's own index");
    let there = out.node_map[&loft];
    let ev = run(&out.part, &EvalOptions::default());
    assert!(ev.usable(there).is_ok(), "{:?}", ev.node_error(there));
}

/// **A match written again is read afresh over a landed run**: a strut
/// moved to another side of the same profiles is not answered from what
/// the first match built. Red where the loft's key does not hold the
/// pieces its struts end on.
#[test]
fn a_match_written_again_is_read_afresh_over_a_prior() {
    let square = || LoopProgram::rectangle(0.0, 0.0, 4.0, 4.0).unwrap();
    let doc = ProfileDoc::empty_derived("review-10667-prior", Tol::witness());
    let (doc, a, p) = drawn(doc, square());
    let (doc, b, q) = drawn(doc, square());
    let cut = |side| {
        let mut ends = corners(4, p, q);
        ends.push([p, q].map(|step| End::Along {
            piece: piece(step, side),
            fraction: scl(0.25),
        }));
        ends
    };
    let (doc, loft) = lofted(doc, [a, b], Some(cut(0)));
    let first = run(&doc, &EvalOptions::default());
    let sections = section_ids(&doc, loft);
    let Some(Node::Loft { matching, .. }) = doc.node(loft) else {
        panic!("a loft")
    };
    let ids: Vec<_> = matching.struts().iter().map(|strut| strut.id).collect();
    let moved = doc
        .apply(
            &DocEdit::SetLoftSections {
                node: loft,
                first: a.into(),
                first_id: Some(sections[0]),
                then: vec![LoftSection {
                    id: Some(sections[1]),
                    profile: b.into(),
                    station: vec![StationMove::Slide {
                        along: Axis3::Z,
                        by: len(1.0),
                    }],
                }],
                matching: LoftMatch::Struts(
                    cut(2)
                        .into_iter()
                        .zip(ids)
                        .map(|(ends, id)| LoftStrut {
                            ends: ends.into(),
                            id,
                        })
                        .collect(),
                ),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let names = |ev: &editor_core::Evaluation<f64>| -> std::collections::BTreeSet<_> {
        let table = ev.table_at(loft).expect("the loft evaluates");
        table.iter().map(|(name, _)| name.clone()).collect()
    };
    let afresh = names(&run(&moved, &EvalOptions::default()));
    assert_ne!(afresh, names(&first), "the strut is on another side");
    assert_eq!(names(&run_with_prior(&moved, &first)), afresh);
}

/// A square plate with a round hole, the hole written first or last, and
/// its loops' step ids as written.
fn holed(doc: ProfileDoc, hole_first: bool) -> (ProfileDoc, RecipeNodeId, Vec<StepId>) {
    let mut loops = vec![
        LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
        LoopProgram::circle(0.0, 0.0, 1.0).unwrap(),
    ];
    if hole_first {
        loops.reverse();
    }
    let (doc, id) = insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops,
            ids: Vec::new(),
        }),
    );
    let steps = match doc.node(id) {
        Some(Node::Profile(program)) => program.ids.iter().map(|ids| ids[0]).collect(),
        other => panic!("a profile, got {other:?}"),
    };
    (doc, id, steps)
}

/// **A strut on one section's outline and another's hole refuses**, and is
/// not taken for a strut of the first's loop.
#[test]
fn a_strut_across_loops_refuses() {
    let doc = ProfileDoc::empty_derived("review-10667-loops-apart", Tol::witness());
    let (doc, a, p) = holed(doc, false);
    let (doc, b, q) = holed(doc, false);
    let mut ends = corners(4, p[0], q[0]);
    ends.extend(corners(2, p[1], q[1]));
    ends.push([p[0], q[1]].map(|step| End::Along {
        piece: piece(step, 0),
        fraction: scl(0.5),
    }));
    let (doc, loft) = lofted(doc, [a, b], Some(ends));
    assert!(said(&doc, loft).contains("strut 7 of its match is on one loop of"));
}

/// **A refusal numbers a loop as its profile writes it**, a hole written
/// before the outline counted.
#[test]
fn a_loop_is_numbered_as_it_is_written() {
    let doc = ProfileDoc::empty_derived("review-10667-hole-first", Tol::witness());
    let (doc, a, _) = holed(doc, true);
    let (doc, b) = insert_disc_with_square_hole(doc);
    let (doc, loft) = lofted(doc, [a, b], None);
    let text = said(&doc, loft);
    assert!(
        text.contains("loop 1 of ") && text.contains(" has 4 vertices and loop 0 of "),
        "{text}"
    );
}

fn insert_disc_with_square_hole(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops: vec![
                LoopProgram::circle(0.0, 0.0, 4.0).unwrap(),
                LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap(),
            ],
            ids: Vec::new(),
        }),
    )
}
