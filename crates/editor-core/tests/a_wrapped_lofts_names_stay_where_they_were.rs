//! **A name of a wrapped loft never comes to mean another wall**
//! (`crates/editor-core/src/names/README.md`, N1, "A wrapped loft's
//! struts"), and every part has one, over holes, three sections and more.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::fixture::{insert, len, run};
use editor_core::{
    Axis3, DocEdit, EntityKind, EvalOptions, Formula, LoftMatch, LoftSection, LoopEntry,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, StableName, StationMove, StepId,
    ValuePayload,
};
use geom_core::Tol;
use test_utils::fuzz;

type Loops = Vec<LoopEntry<Formula>>;

fn empty(label: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(label, Tol::witness())
}

fn profile(doc: ProfileDoc, loops: Loops) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops,
            ids: Vec::new(),
        }),
    )
}

fn stacked(doc: ProfileDoc, of: &[RecipeNodeId], v_degree: i64) -> (ProfileDoc, RecipeNodeId) {
    let then = of[1..]
        .iter()
        .enumerate()
        .map(|(i, &p)| LoftSection {
            id: None,
            profile: p.into(),
            station: vec![StationMove::Slide {
                along: Axis3::Z,
                by: len(5.0 * (i as f64 + 1.0)),
            }],
        })
        .collect();
    insert(
        doc,
        Node::Loft {
            first: of[0].into(),
            first_id: None,
            then,
            points: Default::default(),
            matching: LoftMatch::Wrap,
            v_degree: Formula::count(v_degree),
        },
    )
}

fn ids(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<Vec<Option<StepId>>> {
    match doc.node(profile) {
        Some(Node::Profile(program)) => program
            .ids
            .iter()
            .map(|l| l.iter().copied().map(Some).collect())
            .collect(),
        other => panic!("a profile, got {other:?}"),
    }
}

fn redrawn(doc: &ProfileDoc, node: RecipeNodeId, loops: Loops) -> ProfileDoc {
    let edit = DocEdit::SetProgram {
        node,
        loops,
        ids: ids(doc, node),
        fresh: Vec::new(),
    };
    doc.apply(&edit, Tol::witness()).expect("redrawn").doc
}

/// A square of half diagonal `r` turned by `angle` from flat.
fn turned(r: f64, angle: f64) -> LoopProgram<Formula> {
    let at = |k: f64| {
        let (s, c) = (angle + core::f64::consts::FRAC_PI_2 * (k - 1.5)).sin_cos();
        (r * c, r * s)
    };
    LoopProgram::polygon([at(0.0), at(1.0), at(2.0), at(3.0)]).unwrap()
}

/// A square of side 8 turned by `angle`, its corners rounded by 2.
fn turned_rounded(angle: f64) -> LoopProgram<Formula> {
    use editor_core::{ProgramArcData as A, ProgramStep as S, ProgramTarget as T};
    let at = |x: f64, y: f64| {
        let (s, c) = angle.sin_cos();
        [len(c * x - s * y), len(s * x + c * y)]
    };
    let mut steps = vec![S::Start(at(-2.0, -4.0)), S::LineTo(T::Point(at(2.0, -4.0)))];
    for (k, to) in [(4.0, -2.0), (2.0, 4.0), (-4.0, 2.0)]
        .into_iter()
        .enumerate()
    {
        if k > 0 {
            steps.extend([S::Tangent, S::Line(len(4.0))]);
        }
        steps.extend([
            S::Tangent,
            S::ArcTo(A::End {
                target: T::Point(at(to.0, to.1)),
            }),
        ]);
    }
    steps.extend([
        S::Tangent,
        S::Line(len(4.0)),
        S::Tangent,
        S::ArcTo(A::End {
            target: T::StartArriving,
        }),
    ]);
    LoopProgram::Chain(steps)
}

/// The range of angles about the axis that each edge and face of `loft`
/// spans at height `z`, for one that reaches there along more than a
/// point.
fn spans(doc: &ProfileDoc, loft: RecipeNodeId, z: f64) -> BTreeMap<StableName, [f64; 2]> {
    let ev = run(doc, &EvalOptions::default());
    let table = ev
        .table_at(loft)
        .unwrap_or_else(|| panic!("{:?}", ev.node_error(loft)));
    let at = doc.output(loft, 0).unwrap();
    let mut out = BTreeMap::new();
    for (name, _) in table.iter() {
        if !matches!(name.kind, EntityKind::Face | EntityKind::Edge) {
            continue;
        }
        let edges = editor_core::boundary_corners(&ev, at, &[], name).unwrap();
        // A cap is the whole ring.
        if name.kind == EntityKind::Face && edges.len() > 4 {
            continue;
        }
        for e in edges {
            let [a, b] = [&e.ends[0].1, &e.ends[1].1];
            if (a.z - z).abs() > 1e-6 || (b.z - z).abs() > 1e-6 {
                continue;
            }
            let (a, b) = (a.y.atan2(a.x).to_degrees(), b.y.atan2(b.x).to_degrees());
            let gap = (b - a + 540.0).rem_euclid(360.0) - 180.0;
            let (from, by) = if gap < 0.0 { (b, -gap) } else { (a, gap) };
            out.insert(name.clone(), [from, from + by]);
        }
    }
    out
}

/// How much two ranges of degrees share.
fn shared([a, b]: [f64; 2], [c, d]: [f64; 2]) -> f64 {
    [-360.0, 0.0, 360.0]
        .map(|t| b.min(d + t) - a.max(c + t))
        .into_iter()
        .fold(f64::NEG_INFINITY, f64::max)
}

/// **An edit that turns one section's side past another's gives no name
/// that was there to a wall that stands elsewhere.** Two turned squares
/// under a circle: the first is turned from 11° behind the second to 11°
/// past it. The second and the circle do not move, so a name on the
/// circle that is in both bodies has to say one place on it. The corners
/// are rounded, so that no slab gives two struts one edge and a slab above
/// parts them.
#[test]
fn a_name_is_not_given_to_another_part_when_directions_pass() {
    names_stay_put("past", 0.7);
}

/// **Nor does one that brings two sides level**, so that two struts are
/// one.
#[test]
fn a_name_is_not_given_to_another_part_when_directions_meet() {
    names_stay_put("level", 0.5);
}

fn names_stay_put(what: &str, angle: f64) {
    let round = LoopProgram::circle_split(0.0, 0.0, 3.0, 3, 0.05).unwrap();
    let (doc, a) = profile(empty("wrap-pass"), vec![turned_rounded(0.3).into()]);
    let (doc, b) = profile(doc, vec![turned_rounded(0.5).into()]);
    let (doc, c) = profile(doc, vec![round.into()]);
    let (doc, loft) = stacked(doc, &[a, b, c], 1);
    let before = spans(&doc, loft, 10.0);
    let after = spans(
        &redrawn(&doc, a, vec![turned_rounded(angle).into()]),
        loft,
        10.0,
    );
    let mut moved = Vec::new();
    for (name, was) in &before {
        if let Some(is) = after.get(name)
            && shared(*was, *is) < 1e-6
        {
            moved.push(format!(
                "{what}: {:?} was {was:.1?} and is {is:.1?}: {:?}",
                name.kind, name.path
            ));
        }
    }
    assert!(moved.is_empty(), "{} moved: {moved:#?}", moved.len());
}

fn whole(doc: &ProfileDoc, loft: RecipeNodeId) -> Option<BTreeSet<StableName>> {
    let ev = run(doc, &EvalOptions::default());
    let Some(value) = ev.value(loft) else {
        let e = ev.node_error(loft).unwrap();
        println!("{}", e.spoken(doc, &ev));
        return None;
    };
    let ValuePayload::Body(body) = &value.payload else {
        panic!("a body")
    };
    let table = ev.table_at(loft).unwrap();
    let names: BTreeSet<StableName> = table.iter().map(|(n, _)| n.clone()).collect();
    let body = crate::fixture::in_space(body);
    assert_eq!(
        names.len(),
        1 + body.faces().count() + body.edges().count() + body.vertices().count()
    );
    Some(names)
}

/// **Every part has one name of its own**, over random stacks of
/// polygons, circles and rounded outlines with a hole each, and a stack
/// drawn from its middle section gives the same names in any order.
#[test]
fn every_part_of_a_random_stack_has_a_name_of_its_own() {
    use core::f64::consts::FRAC_PI_2;
    use editor_core::{ProgramStep as S, ProgramTarget as T};
    let mut rng = fuzz::start("every_part_of_a_random_stack_has_a_name_of_its_own");
    let mut built = 0;
    for _ in 0..fuzz::scaled(4) {
        let mut one = |r: f64| {
            let angle = [0.0, 0.0, FRAC_PI_2, rng.range(0.0, 1.5)][rng.below(4)];
            match rng.below(3) {
                0 => turned(r, angle),
                1 => {
                    let n = 2 + rng.below(4) as u32;
                    LoopProgram::circle_split(0.0, 0.0, r, n, angle).unwrap()
                }
                _ => {
                    let h = r / 2.0;
                    let cut = rng.range(-0.8, 0.8) * h;
                    let at = |x: f64, y: f64| T::Point([len(x), len(y)]);
                    LoopProgram::Chain(vec![
                        S::Start([len(-h), len(-h)]),
                        S::LineTo(at(cut, -h)),
                        S::Tangent,
                        S::Line(len(h - cut)),
                        S::LineTo(at(h, h)),
                        S::LineTo(at(-h, h)),
                        S::LineTo(T::Start),
                    ])
                }
            }
        };
        let mut doc = empty("wrap-stack");
        let mut of = Vec::new();
        for r in [12.0, 9.0, 11.0] {
            let loops = vec![one(r).into(), one(2.0).into()];
            let (next, id) = profile(doc, loops);
            doc = next;
            of.push(id);
        }
        let (doc, loft) = stacked(doc, &of, 1);
        built += usize::from(whole(&doc, loft).is_some());
    }
    println!("{built} built");
    assert!(built > 0, "{}", fuzz::replay());
}

/// **A square, a square and a circle evaluates from a document**: a
/// bottle's body and its shoulder, both ways up. Two struts are one edge
/// between the squares and part on the way to the circle.
#[test]
fn a_bottles_shoulder_evaluates_from_a_document() {
    for upside_down in [false, true] {
        let (doc, a) = profile(empty("wrap-bottle"), vec![turned(9.0, 0.0).into()]);
        let (doc, b) = profile(doc, vec![turned(8.0, 0.0).into()]);
        let round = LoopProgram::circle(0.0, 0.0, 2.0).unwrap();
        let (doc, c) = profile(doc, vec![round.into()]);
        let mut of = [a, b, c];
        if upside_down {
            of.reverse();
        }
        let (doc, loft) = stacked(doc, &of, 1);
        assert!(whole(&doc, loft).is_some(), "upside down: {upside_down}");
    }
}

/// **The same of an author's own struts**, at vertices alone: a square, a
/// square and a pentagon, whose first side runs down to one corner.
#[test]
fn listed_struts_that_are_one_edge_in_a_slab_evaluate_from_a_document() {
    use editor_core::{DrawnPiece, LoftStrut, LoftStrutEnd, PieceRole};
    let ring = |n: u32, r: f64| LoopProgram::circle_split(0.0, 0.0, r, n, 0.02).unwrap();
    for upside_down in [false, true] {
        let (doc, a) = profile(empty("wrap-listed"), vec![ring(4, 3.0).into()]);
        let (doc, b) = profile(doc, vec![ring(4, 3.0).into()]);
        let (doc, c) = profile(doc, vec![ring(5, 2.0).into()]);
        let mut of = [
            (a, [0, 1, 2, 2, 3]),
            (b, [0, 1, 2, 2, 3]),
            (c, [0, 1, 2, 3, 4]),
        ];
        if upside_down {
            of.reverse();
        }
        let struts = (0..5)
            .map(|k| LoftStrut {
                id: None,
                ends: of
                    .iter()
                    .map(|(p, at)| LoftStrutEnd::Vertex {
                        piece: DrawnPiece {
                            step: ids(&doc, *p)[0][0].unwrap(),
                            role: PieceRole::Piece(at[k]),
                            member: Vec::new(),
                        },
                    })
                    .collect(),
            })
            .collect();
        let (doc, loft) = insert(
            doc,
            Node::Loft {
                first: of[0].0.into(),
                first_id: None,
                then: of[1..]
                    .iter()
                    .enumerate()
                    .map(|(i, (p, _))| LoftSection {
                        id: None,
                        profile: (*p).into(),
                        station: vec![StationMove::Slide {
                            along: Axis3::Z,
                            by: len(5.0 * (i as f64 + 1.0)),
                        }],
                    })
                    .collect(),
                points: Default::default(),
                matching: LoftMatch::Struts(struts),
                v_degree: Formula::count(1),
            },
        );
        assert!(whole(&doc, loft).is_some(), "upside down: {upside_down}");
    }
}

/// **The same of a triangle**, whose corners fan over a third of a turn,
/// written in two pieces with a joint between.
#[test]
fn a_triangular_bottles_shoulder_evaluates_from_a_document() {
    let ring = |r: f64| {
        LoopProgram::polygon([0.1f64, 2.2, 4.3].map(|t| (r * t.cos(), r * t.sin()))).unwrap()
    };
    let (doc, a) = profile(empty("wrap-triangle"), vec![ring(9.0).into()]);
    let (doc, b) = profile(doc, vec![ring(8.0).into()]);
    let round = LoopProgram::circle(0.0, 0.0, 2.0).unwrap();
    let (doc, c) = profile(doc, vec![round.into()]);
    let (doc, loft) = stacked(doc, &[a, b, c], 1);
    assert!(whole(&doc, loft).is_some());
}
