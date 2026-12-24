//! **A document's loft holds its match** (`crates/sweep/README.md`, "A
//! loft's correspondence is written on the loft"): what a match written
//! on the author's own pieces builds, that an edit to a profile moves its
//! struts or refuses, what its walls and seams are named, and what the
//! edit door, the load door and the refactorings hold it to.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture::{
    in_space, insert, len, place, point, run, scl, section_ids, split_world as split, step,
};
use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::{
    Axis3, DocEdit, DocumentId, DrawnPiece, EditError, EvalOptions, Formula, Label, LoftFault,
    LoftMatch, LoftRim, LoftSection, LoftStrut, LoftStrutEnd, LoopProgram, Maintenance, Node,
    NodeErrorKind, PersistError, PieceRole, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg,
    SnapshotError, StableName, StationMove, StepId, StrutFault, StrutId, StrutIdBreak,
    StrutIdFault, ValuePayload,
};
use geom_core::Tol;

type End = LoftStrutEnd<Formula>;
type Match = LoftMatch<Formula>;

fn piece(step: StepId, k: u32) -> DrawnPiece {
    DrawnPiece {
        step,
        role: PieceRole::Piece(k),
        member: Vec::new(),
    }
}

/// Where piece `k` of a one-step loop starts.
fn vertex(step: StepId, k: u32) -> End {
    LoftStrutEnd::Vertex {
        piece: piece(step, k),
    }
}

fn along(step: StepId, k: u32, fraction: f64) -> End {
    LoftStrutEnd::Along {
        piece: piece(step, k),
        fraction: scl(fraction),
    }
}

/// Struts new to their loft.
fn struts(ends: Vec<[End; 2]>) -> Match {
    LoftMatch::Struts(
        ends.into_iter()
            .map(|ends| LoftStrut {
                ends: ends.into(),
                id: None,
            })
            .collect(),
    )
}

/// `matching` with its struts' ids `keep`.
fn keeping(matching: Match, keep: &[Option<StrutId>]) -> Match {
    let LoftMatch::Struts(mut struts) = matching else {
        panic!("a list of struts")
    };
    for (strut, &id) in struts.iter_mut().zip(keep) {
        strut.id = id;
    }
    LoftMatch::Struts(struts)
}

fn empty(label: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(label, Tol::witness())
}

/// A profile of one loop, labelled, and the id of its one step where it
/// is one.
fn drawn(doc: ProfileDoc, label: &str, loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, id) = insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops: vec![loop_],
            ids: Vec::new(),
        }),
    );
    let label = Some(Label::new(label).unwrap());
    (step(doc, DocEdit::SetLabel { node: id, label }).0, id)
}

/// The step ids of a profile's one loop.
fn steps(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<StepId> {
    match doc.node(profile) {
        Some(Node::Profile(program)) => program.ids[0].clone(),
        other => panic!("a profile, got {other:?}"),
    }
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

fn lofted(a: RecipeNodeId, b: RecipeNodeId, h: f64, matching: Match) -> editor_core::AuthoredNode {
    Node::Loft {
        first: a.into(),
        first_id: None,
        then: vec![up(b, h)],
        matching,
        v_degree: Formula::count(1),
    }
}

/// `SetLoftSections` keeping both sections of a loft and writing its
/// match.
fn rewritten(
    doc: &ProfileDoc,
    [a, b, loft]: [RecipeNodeId; 3],
    matching: Match,
) -> Result<ProfileDoc, EditError> {
    let ids = section_ids(doc, loft);
    doc.apply(
        &DocEdit::SetLoftSections {
            node: loft,
            first: a.into(),
            first_id: Some(ids[0]),
            then: vec![LoftSection {
                id: Some(ids[1]),
                ..up(b, 1.0)
            }],
            matching,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .map(|applied| applied.doc)
}

fn strut_ids(doc: &ProfileDoc, loft: RecipeNodeId) -> Vec<StrutId> {
    doc.node(loft)
        .and_then(Node::loft_strut_ids)
        .expect("a loft")
        .into_iter()
        .map(|id| id.expect("a minted id"))
        .collect()
}

fn names(doc: &ProfileDoc, loft: RecipeNodeId) -> BTreeSet<StableName> {
    names_in(&run(doc, &EvalOptions::default()), loft)
}

fn names_in(ev: &editor_core::Evaluation<f64>, loft: RecipeNodeId) -> BTreeSet<StableName> {
    let table = ev
        .table_at(loft)
        .unwrap_or_else(|| panic!("the loft evaluates: {:?}", ev.node_error(loft)));
    table.iter().map(|(name, _)| name.clone()).collect()
}

/// The refusal of `loft`, as its document says it.
fn said(doc: &ProfileDoc, loft: RecipeNodeId) -> (NodeErrorKind, String) {
    let ev = run(doc, &EvalOptions::default());
    let error = ev.node_error(loft).expect("the loft refuses");
    (error.kind.clone(), error.spoken(doc, &ev).to_string())
}

/// The struts whose ids `name` spells.
fn spells(name: &StableName) -> Vec<StrutId> {
    name.path
        .iter()
        .filter_map(|seg| match seg {
            RoleSeg::PastStrut(id) | RoleSeg::AtStrut(id) => Some(*id),
            _ => None,
        })
        .collect()
}

fn body(ev: &editor_core::Evaluation<f64>, loft: RecipeNodeId) -> topo::Body<f64> {
    match ev.value(loft).map(|value| &value.payload) {
        Some(ValuePayload::Body(body)) => in_space(body),
        _ => panic!("the loft builds: {:?}", ev.node_error(loft)),
    }
}

/// The volume of `loft`'s body, with its quadrature pad.
fn volume(ev: &editor_core::Evaluation<f64>, loft: RecipeNodeId) -> (f64, f64) {
    let tol = Tol::witness();
    let m = topo::mass_properties(
        &topo::test_support::finished("a loft", body(ev, loft), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("the body measures")
    .enclosure;
    (m.volume, m.volume_pad)
}

/// **A rectangle lofts to a circle from a document, and follows its
/// profiles**: the match is written on the pieces the author drew, so
/// making the circle smaller moves the struts with it, and both bodies
/// enclose the volume their definition has. No name of the loft changes.
#[test]
fn a_rectangle_lofts_to_a_circle_and_follows_it() {
    let circle = |r: f64| LoopProgram::circle(0.0, 0.0, r).unwrap();
    let (doc, a) = drawn(
        empty("loft-match-circle"),
        "Base",
        LoopProgram::rectangle(0.0, 0.0, 20.0, 10.0).unwrap(),
    );
    let (doc, b) = drawn(doc, "Neck", circle(5.0));
    let (r, c) = (steps(&doc, a)[0], steps(&doc, b)[0]);
    let matching = struts(vec![
        [vertex(r, 0), along(c, 1, 0.25)],
        [vertex(r, 1), along(c, 1, 0.75)],
        [along(r, 1, 0.5), vertex(c, 0)],
        [vertex(r, 2), along(c, 0, 0.25)],
        [vertex(r, 3), along(c, 0, 0.75)],
        [along(r, 3, 0.5), vertex(c, 1)],
    ]);
    let (doc, loft) = insert(doc, lofted(a, b, 10.0, matching));
    // The body's volume against its definition, and the loft's names.
    let holds = |doc: &ProfileDoc, radius: f64| {
        let ev = run(doc, &EvalOptions::default());
        let want = sweep::test_support::square_to_round_volume(radius, 10.0);
        let (volume, pad) = volume(&ev, loft);
        assert!(
            (volume - want).abs() <= pad + 1e-9 * want,
            "radius {radius}: volume {volume} ± {pad} against {want}"
        );
        names_in(&ev, loft)
    };
    let before = holds(&doc, 5.0);
    let struts_ = strut_ids(&doc, loft);
    for id in &struts_ {
        assert_eq!(
            before.iter().filter(|n| spells(n) == [*id]).count(),
            // A wall, its two rims less the one a vertex starts, its seam
            // and the vertex within a side.
            4,
            "every part at or past {id:?} that no vertex names says it"
        );
    }

    let smaller = step(
        doc,
        DocEdit::SetProgram {
            node: b,
            loops: vec![circle(4.0)],
            ids: vec![vec![Some(c)]],
            fresh: Vec::new(),
        },
    )
    .0;
    assert_eq!(holds(&smaller, 4.0), before, "the edit renames nothing");
}

/// **Struts that share a point build the convex hull from a document**,
/// and the walls follow the circle: a flat triangle over each side of the
/// rectangle, its tip on the circle where the circle faces as the side
/// does, and a piece of a cone from each corner to the quarter turn
/// between two tips. A circle is drawn as two arcs, so two of the tips
/// are its vertices and two are half way along an arc, and a wall's name
/// says which kind of point it comes to. No name changes with the radius.
#[test]
fn struts_that_share_a_point_build_the_convex_hull() {
    let circle = |r: f64| LoopProgram::circle(0.0, 0.0, r).unwrap();
    let (doc, a) = drawn(
        empty("loft-match-hull"),
        "Base",
        LoopProgram::rectangle(0.0, 0.0, 20.0, 10.0).unwrap(),
    );
    let (doc, b) = drawn(doc, "Neck", circle(4.0));
    let (r, c) = (steps(&doc, a)[0], steps(&doc, b)[0]);
    // South, east, north and west: the ways the rectangle's sides face.
    let tips = [
        along(c, 1, 0.5),
        vertex(c, 0),
        along(c, 0, 0.5),
        vertex(c, 1),
    ];
    let ends = (0..4u32)
        .flat_map(|k| {
            let (before, after) = (&tips[(k as usize + 3) % 4], &tips[k as usize]);
            [
                [vertex(r, k), before.clone()],
                [vertex(r, k), after.clone()],
            ]
        })
        .collect();
    let (doc, loft) = insert(doc, lofted(a, b, 6.0, struts(ends)));
    // The hull's section at height t is the Minkowski sum of the base
    // scaled by 1 - t and the circle scaled by t: area A(1-t)^2 +
    // P r t(1-t) + pi r^2 t^2.
    let holds = |doc: &ProfileDoc, radius: f64| {
        let ev = run(doc, &EvalOptions::default());
        let want = 6.0
            * (200.0 / 3.0 + 60.0 * radius / 6.0 + std::f64::consts::PI * radius * radius / 3.0);
        let (volume, pad) = volume(&ev, loft);
        assert!(
            (volume - want).abs() <= pad + 1e-9 * want,
            "radius {radius}: volume {volume} ± {pad} against {want}"
        );
        names_in(&ev, loft)
    };
    let before = holds(&doc, 4.0);
    let walls: Vec<[&LoftRim; 2]> = before
        .iter()
        .filter(|n| n.kind == editor_core::EntityKind::Face)
        .filter_map(|n| match &n.path[0] {
            RoleSeg::LoftWall(at) => Some([&at[0].1, &at[1].1]),
            _ => None,
        })
        .collect();
    let count = |is: fn(&[&LoftRim; 2]) -> bool| walls.iter().filter(|w| is(w)).count();
    use LoftRim::{Corner, Side, Within};
    assert_eq!(
        [
            walls.len(),
            count(|w| matches!(w, [Corner(_), Side(_)])),
            count(|w| matches!(w, [Side(_), Corner(_)])),
            count(|w| matches!(w, [Side(_), Within(_)])),
        ],
        [8, 4, 2, 2],
        "four cones, and four triangles to two vertices and two points: {walls:#?}"
    );

    let smaller = step(
        doc,
        DocEdit::SetProgram {
            node: b,
            loops: vec![circle(3.0)],
            ids: vec![vec![Some(c)]],
            fresh: Vec::new(),
        },
    )
    .0;
    assert_eq!(holds(&smaller, 3.0), before, "the edit renames nothing");
}

/// A box of two squares of side 2, one over the other, joined corner to
/// corner and half way along the bottom side.
fn cut_box(label: &str) -> (ProfileDoc, [RecipeNodeId; 3], [StepId; 2]) {
    let square = || LoopProgram::rectangle(0.0, 0.0, 2.0, 2.0).unwrap();
    // A profile the loft does not read, so that a document holding the
    // loft alone mints other ids than this one.
    let (doc, _) = drawn(empty(label), "Aside", square());
    let (doc, a) = drawn(doc, "Foot", square());
    let (doc, b) = drawn(doc, "Head", square());
    let at = [steps(&doc, a)[0], steps(&doc, b)[0]];
    let (doc, loft) = insert(doc, lofted(a, b, 1.0, cut_square(at, 0.5)));
    (doc, [a, b, loft], at)
}

/// Struts through the corners, then one a `fraction` along side 0.
fn cut_square([p, q]: [StepId; 2], fraction: f64) -> Match {
    let mut ends: Vec<_> = (0..4).map(|k| [vertex(p, k), vertex(q, k)]).collect();
    ends.push([along(p, 0, fraction), along(q, 0, fraction)]);
    struts(ends)
}

/// **A strut's names hold under edits that do not touch it.** Sliding it
/// and listing the struts in another order rename nothing; dropping it
/// takes away exactly the names that spell it; and what the corners name
/// is what `in_order` names.
#[test]
fn a_struts_names_hold_under_edits_that_do_not_touch_it() {
    let (doc, nodes, at) = cut_box("loft-match-names");
    let loft = nodes[2];
    let ids = strut_ids(&doc, loft);
    let keep: Vec<_> = ids.iter().copied().map(Some).collect();
    let before = names(&doc, loft);
    let cut: BTreeSet<_> = before
        .iter()
        .filter(|n| !spells(n).is_empty())
        .cloned()
        .collect();
    // The wall past it, that wall's rims, the seam and its two vertices.
    assert_eq!(cut.len(), 6, "{cut:#?}");
    assert!(cut.iter().all(|n| spells(n) == [ids[4]]), "{cut:#?}");

    let slid = rewritten(&doc, nodes, keeping(cut_square(at, 0.3), &keep)).unwrap();
    assert_eq!(names(&slid, loft), before, "sliding renames nothing");

    let LoftMatch::Struts(mut listed) = keeping(cut_square(at, 0.5), &keep) else {
        unreachable!()
    };
    listed.rotate_left(2);
    let turned = rewritten(&doc, nodes, LoftMatch::Struts(listed)).unwrap();
    assert_eq!(names(&turned, loft), before, "the list's order is no name");

    let whole = rewritten(&doc, nodes, LoftMatch::InOrder).unwrap();
    assert_eq!(names(&whole, loft), &before - &cut);

    // A strut written again without its id is another strut.
    let mut fresh = keep.clone();
    fresh[4] = None;
    let again = rewritten(&doc, nodes, keeping(cut_square(at, 0.5), &fresh)).unwrap();
    assert_ne!(strut_ids(&again, loft)[4], ids[4]);
    assert!(names(&again, loft).is_disjoint(&cut));
}

/// **A strut's end is found on the piece as its author drew it**, on a
/// loop drawn clockwise too: a quarter of the way along a side is a
/// quarter from where the drawing enters it, whichever way the kernel
/// walks the loop.
#[test]
fn a_fraction_is_counted_the_way_the_side_was_drawn() {
    // Clockwise from the lower-left corner: up the left side first.
    let back =
        || LoopProgram::polygon([(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)]).unwrap();
    let (doc, a) = drawn(empty("loft-match-clockwise"), "Foot", back());
    let (doc, b) = drawn(doc, "Head", back());
    let legs = |profile| -> Vec<DrawnPiece> {
        // The start, then one leg a step.
        steps(&doc, profile)[1..]
            .iter()
            .map(|&step| DrawnPiece {
                step,
                role: PieceRole::Leg,
                member: Vec::new(),
            })
            .collect()
    };
    let (p, q) = (legs(a), legs(b));
    let mut ends: Vec<[End; 2]> = (0..4)
        .map(|k| {
            [
                LoftStrutEnd::Vertex {
                    piece: p[k].clone(),
                },
                LoftStrutEnd::Vertex {
                    piece: q[k].clone(),
                },
            ]
        })
        .collect();
    let quarter = |piece: &DrawnPiece| LoftStrutEnd::Along {
        piece: piece.clone(),
        fraction: scl(0.25),
    };
    ends.push([quarter(&p[0]), quarter(&q[0])]);
    let (doc, loft) = insert(doc, lofted(a, b, 1.0, struts(ends)));
    let cut = strut_ids(&doc, loft)[4];
    let ev = run(&doc, &EvalOptions::default());
    let body = body(&ev, loft);
    let mut at: Vec<_> = ev
        .table_at(loft)
        .unwrap()
        .iter()
        .filter(|(name, _)| name.kind == editor_core::EntityKind::Vertex && spells(name) == [cut])
        .map(|(_, entry)| {
            let Entry::Unique(EntityRef {
                key: EntityKey::Vertex(vertex),
                ..
            }) = entry
            else {
                panic!("one vertex, got {entry:?}")
            };
            let p = point(&body, *vertex);
            (p.x, p.y)
        })
        .collect();
    at.dedup();
    assert_eq!(
        at,
        [(-1.0, -0.5)],
        "a quarter up from the lower-left corner"
    );
}

/// **A match that does not decide the walls refuses in the author's
/// words**: the profiles, the circle as a circle, the corner by what drew
/// it, and the match that would build.
#[test]
fn a_match_that_does_not_decide_refuses_in_the_authors_words() {
    let (doc, a) = drawn(
        empty("loft-match-refusals"),
        "Base",
        LoopProgram::rectangle(0.0, 0.0, 20.0, 10.0).unwrap(),
    );
    let (doc, b) = drawn(doc, "Neck", LoopProgram::circle(0.0, 0.0, 5.0).unwrap());
    let (r, c) = (steps(&doc, a)[0], steps(&doc, b)[0]);
    let says = |matching: Match, parts: &[&str]| {
        let (doc, loft) = insert(doc.clone(), lofted(a, b, 10.0, matching));
        let (_, text) = said(&doc, loft);
        for part in parts {
            assert!(text.contains(part), "`{part}` is not in: {text}");
        }
    };
    says(
        LoftMatch::InOrder,
        &[
            "\"Base\" ",
            " has 4 vertices and \"Neck\" ",
            " (a circle, read as two arcs) has 2.",
            "match them with `struts`",
        ],
    );
    let corners = || -> Vec<[End; 2]> {
        (0..4)
            .map(|k| {
                [
                    vertex(r, k),
                    along(c, u32::from(k < 2), 0.25 + 0.5 * f64::from(k % 2)),
                ]
            })
            .collect()
    };
    says(
        struts(corners()),
        &[
            "the start of ",
            "\"Neck\"",
            "has no strut",
            "part way along a side of each section",
        ],
    );
    let mut within = corners();
    within[1][1] = along(c, 1, 1.5);
    says(
        struts(within),
        &["strut 2 ends at a vertex of ", "\"Neck\""],
    );
}

/// **An edit that takes a strut's piece away is reported, and the loft
/// refuses until its match is written again**: the end is never pointed
/// at another side.
#[test]
fn a_dropped_side_strands_its_strut() {
    let (doc, nodes, at) = cut_box("loft-match-stranded");
    let [a, _, loft] = nodes;
    // The foot is drawn again from nothing: no step is kept.
    let applied = doc
        .apply(
            &DocEdit::SetProgram {
                node: a,
                loops: vec![LoopProgram::rectangle(0.0, 0.0, 3.0, 2.0).unwrap()],
                ids: vec![vec![None]],
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    let stranded: Vec<_> = applied
        .maintenance
        .iter()
        .filter_map(|m| match m {
            Maintenance::StrandedStrut {
                node,
                strut,
                section,
                of,
                ..
            } => Some((node.id(), *strut, *section, of.id())),
            _ => None,
        })
        .collect();
    assert_eq!(
        stranded,
        (0..5).map(|k| (loft, k, 0, a)).collect::<Vec<_>>()
    );
    let (kind, text) = said(&applied.doc, loft);
    assert!(
        matches!(
            kind,
            NodeErrorKind::LoftStrut {
                strut: 0,
                fault: StrutFault::NotDrawn { section: 0, .. },
            }
        ),
        "{kind:?}"
    );
    assert!(text.contains("write the match again"), "{text}");

    // And the match written on the new side builds.
    let new = steps(&applied.doc, a)[0];
    let doc = rewritten(&applied.doc, nodes, cut_square([new, at[1]], 0.5)).unwrap();
    names(&doc, loft);

    // A split cannot carry the stranded loft.
    let doc = place(applied.doc, loft).0;
    let refused = split(
        &doc,
        &nodes.into_iter().collect(),
        DocumentId::derive("loft-match-stranded-part"),
        Tol::witness(),
        None,
    );
    assert!(
        matches!(
            refused,
            Err(editor_core::SplitError::LoftOnDroppedStep { strut: 0, step, .. }) if step == at[0]
        ),
        "{refused:?}"
    );
}

/// **What the edit door holds a match to**: one end a section, each on a
/// piece of its own section's profile, and ids only of this loft's own
/// struts.
#[test]
fn the_edit_door_refuses_a_match_its_sections_cannot_hold() {
    let (doc, nodes, at) = cut_box("loft-match-door");
    let [_, _, loft] = nodes;
    let ids = strut_ids(&doc, loft);
    let refused = |matching| rewritten(&doc, nodes, matching).expect_err("the door refuses");
    let shape = |error: EditError| match error {
        EditError::LoftShape { fault, .. } => fault,
        other => panic!("LoftShape, got {other:?}"),
    };

    let LoftMatch::Struts(mut short) = cut_square(at, 0.5) else {
        unreachable!()
    };
    short[1].ends.pop();
    assert_eq!(
        shape(refused(LoftMatch::Struts(short))),
        LoftFault::StrutEnds {
            strut: 1,
            ends: 1,
            sections: 2
        }
    );
    // The sections' pieces swapped.
    assert_eq!(
        shape(refused(cut_square([at[1], at[0]], 0.5))),
        LoftFault::StrutPiece {
            strut: 0,
            section: 0
        }
    );

    let fault = |error: EditError| match error {
        EditError::StrutIdsRefused { fault, .. } => fault,
        other => panic!("StrutIdsRefused, got {other:?}"),
    };
    let twice = keeping(cut_square(at, 0.5), &[Some(ids[1]), Some(ids[1])]);
    assert_eq!(
        fault(refused(twice)),
        StrutIdFault::Repeated { strut: ids[1] }
    );
    let foreign = StrutId(loft.0);
    let theirs = keeping(cut_square(at, 0.5), &[Some(foreign)]);
    assert_eq!(
        fault(refused(theirs)),
        StrutIdFault::NotThisLofts { strut: foreign }
    );
    let preminted = doc.apply(
        &DocEdit::InsertNode {
            node: Box::new(lofted(
                nodes[0],
                nodes[1],
                1.0,
                keeping(cut_square(at, 0.5), &[Some(ids[0])]),
            )),
            fresh: Vec::new(),
        },
        Tol::witness(),
    );
    assert_eq!(
        fault(preminted.map(|_| ()).expect_err("the door refuses")),
        StrutIdFault::Preminted
    );
}

/// **A file holds the match, and no match is assumed for one that does
/// not**: what is saved loads back equal, a loft without one does not
/// load, and ids no door minted are refused.
#[test]
fn a_file_holds_the_match() {
    let (doc, [_, _, loft], _) = cut_box("loft-match-file");
    let ids = strut_ids(&doc, loft);
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let back = editor_core::load(&text, Tol::witness()).unwrap();
    assert_eq!(back.node(loft), doc.node(loft));

    let doctor = |change: &dyn Fn(&mut serde_json::Value)| {
        crate::wire::doctored(&text, |wire| {
            change(&mut wire["snapshot"]["nodes"][&loft.0.to_string()]["Loft"]);
        })
    };
    let without = doctor(&|l| {
        l.as_object_mut().unwrap().remove("matching");
    });
    let refused = editor_core::load(&without, Tol::witness()).expect_err("no match is assumed");
    assert!(refused.to_string().contains("matching"), "{refused}");

    type Change<'a> = &'a dyn Fn(&mut serde_json::Value);
    let rows: [(Change<'_>, StrutIdBreak); 3] = [
        (
            &|l| {
                l["matching"]["struts"][1]
                    .as_object_mut()
                    .unwrap()
                    .remove("id");
            },
            StrutIdBreak::Unminted { strut: 1 },
        ),
        (
            &|l| l["matching"]["struts"][1]["id"] = loft.0.to_string().into(),
            StrutIdBreak::NotMinted {
                strut: StrutId(loft.0),
            },
        ),
        (
            &|l| l["matching"]["struts"][1]["id"] = l["matching"]["struts"][0]["id"].clone(),
            StrutIdBreak::Repeated { strut: ids[0] },
        ),
    ];
    for (change, want) in rows {
        match editor_core::load(&doctor(change), Tol::witness()) {
            Err(PersistError::Snapshot(SnapshotError::StrutIds { fault, .. })) => {
                assert_eq!(fault, want);
            }
            other => panic!("{want:?}, got {other:?}"),
        }
    }
}

/// **A split carries a loft's match onto the pieces and the struts its
/// part mints**, so the part's loft is named as the document's was.
#[test]
fn a_split_carries_the_match() {
    let (doc, nodes, _) = cut_box("loft-match-split");
    let [_, _, loft] = nodes;
    let (ids, before) = (strut_ids(&doc, loft), names(&doc, loft));
    let doc = place(doc, loft).0;
    let out = split(
        &doc,
        &nodes.into_iter().collect(),
        DocumentId::derive("loft-match-split-part"),
        Tol::witness(),
        None,
    )
    .expect("the split carries the loft");
    let there = out.node_map[&loft];
    let minted = strut_ids(&out.part, there);
    assert!(ids.iter().zip(&minted).all(|(a, b)| a != b));
    assert_eq!(
        out.strut_map,
        ids.into_iter()
            .zip(minted)
            .collect::<editor_core::StrutMap>()
    );
    let carried: BTreeSet<StableName> = before
        .iter()
        .map(|name| {
            editor_core::refactor::remap_name(
                name,
                &out.node_map,
                &out.step_map,
                &out.section_map,
                &out.strut_map,
                &Default::default(),
            )
            .expect("the split's maps cover the loft's names")
        })
        .collect();
    assert_eq!(names(&out.part, there), carried);
}

/// The profile of `outer` and `holes`, and each loop's step ids.
fn drawn_loops(
    doc: ProfileDoc,
    label: &str,
    loops: Vec<LoopProgram<Formula>>,
) -> (ProfileDoc, RecipeNodeId, Vec<Vec<StepId>>) {
    let (doc, id) = insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops,
            ids: Vec::new(),
        }),
    );
    let label = Some(Label::new(label).unwrap());
    let doc = step(doc, DocEdit::SetLabel { node: id, label }).0;
    let ids = match doc.node(id) {
        Some(Node::Profile(program)) => program.ids.clone(),
        other => panic!("a profile, got {other:?}"),
    };
    (doc, id, ids)
}

/// **A bar whose square hole ends as a triangle, over a hexagon that ends
/// as a triangle**, from a document: the corners of either loop hold
/// their struts and names through a save, a load, and a move of the
/// sections' points, and the volume is the slices'.
#[test]
fn corner_walls_of_an_outline_and_a_hole_hold_through_an_edit_and_a_file() {
    type P = (f64, f64);
    let regular = |n: usize, r: f64, from: f64| -> Vec<P> {
        (0..n)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let (s, c) = (std::f64::consts::TAU * (from + k as f64 / n as f64)).sin_cos();
                (r * c, r * s)
            })
            .collect()
    };
    let reversed = |mut p: Vec<P>| {
        p.reverse();
        p
    };
    let outlines = |r: f64| {
        [
            [regular(6, r, 0.0), reversed(regular(4, 1.5, 0.0))],
            [
                regular(3, 0.8 * r, 1.0 / 12.0),
                reversed(regular(3, 0.8, 0.05)),
            ],
        ]
    };
    let programs = |of: &[Vec<P>; 2]| -> Vec<LoopProgram<Formula>> {
        of.iter()
            .map(|p| LoopProgram::polygon(p.iter().copied()).unwrap())
            .collect()
    };
    // Every strut by its vertices: two sides of the hexagon to a corner.
    let outer: [(usize, usize); 9] = [
        (0, 0),
        (1, 0),
        (2, 0),
        (2, 1),
        (3, 1),
        (4, 1),
        (4, 2),
        (5, 2),
        (6, 2),
    ];
    let inner: [(usize, usize); 4] = [(0, 0), (1, 1), (2, 2), (3, 2)];
    let first = outlines(6.0);
    let (doc, a, sa) = drawn_loops(empty("loft-match-holes"), "Hex", programs(&first[0]));
    let (doc, b, sb) = drawn_loops(doc, "Tri", programs(&first[1]));
    let at = |ids: &[StepId], k: usize| -> End {
        // A polygon's first step moves the pen and draws no piece.
        LoftStrutEnd::Vertex {
            piece: DrawnPiece {
                step: ids[k + 1],
                role: PieceRole::Leg,
                member: Vec::new(),
            },
        }
    };
    let ends = [(&outer[..], 0, [6, 3]), (&inner[..], 1, [4, 3])]
        .into_iter()
        .flat_map(|(at_both, l, [n, m])| {
            let (sa, sb) = (&sa, &sb);
            at_both
                .iter()
                .map(move |&(i, j)| [at(&sa[l], i % n), at(&sb[l], j % m)])
        })
        .collect();
    let (doc, loft) = insert(doc, lofted(a, b, 5.0, struts(ends)));
    let holds = |doc: &ProfileDoc, r: f64| {
        let ev = run(doc, &EvalOptions::default());
        let of = outlines(r);
        let slice = |t: f64| -> f64 {
            [&outer[..], &inner[..]]
                .iter()
                .enumerate()
                .map(|(l, at)| {
                    let p: Vec<P> = at
                        .iter()
                        .map(|&(i, j)| {
                            let (p, q) = (&of[0][l], &of[1][l]);
                            let (p, q) = (p[i % p.len()], q[j % q.len()]);
                            (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)
                        })
                        .collect();
                    (0..p.len())
                        .map(|k| {
                            let q = p[(k + 1) % p.len()];
                            (p[k].0 * q.1 - q.0 * p[k].1) / 2.0
                        })
                        .sum::<f64>()
                })
                .sum()
        };
        let want = 5.0 / 6.0 * (slice(0.0) + 4.0 * slice(0.5) + slice(1.0));
        let (v, pad) = volume(&ev, loft);
        assert!(
            (v - want).abs() <= pad + 1e-9 * want,
            "r {r}: {v} ± {pad}, {want}"
        );
        names_in(&ev, loft)
    };
    let before = holds(&doc, 6.0);
    let faces = before
        .iter()
        .filter(|n| n.kind == editor_core::EntityKind::Face)
        .count();
    assert_eq!(faces, 9 + 4 + 2, "each wall and cap has a name of its own");
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let back = editor_core::load(&text, Tol::witness()).unwrap();
    assert_eq!(names(&back, loft), before, "a file renames nothing");
    let mut wider = doc;
    for (node, of, ids) in [(a, 0, &sa), (b, 1, &sb)] {
        wider = step(
            wider,
            DocEdit::SetProgram {
                node,
                loops: programs(&outlines(8.0)[of]),
                ids: ids
                    .iter()
                    .map(|l| l.iter().copied().map(Some).collect())
                    .collect(),
                fresh: Vec::new(),
            },
        )
        .0;
    }
    assert_eq!(holds(&wider, 8.0), before, "the edit renames nothing");
}

/// **What the match cannot decide says so in the author's words** where
/// struts share points: one written twice, and struts that all share the
/// one circle's two points with a lens of two.
#[test]
fn struts_that_share_too_much_refuse_in_the_authors_words() {
    let circle = |r: f64| LoopProgram::circle(0.0, 0.0, r).unwrap();
    let (doc, a) = drawn(empty("loft-match-shared"), "Base", circle(4.0));
    let (doc, b) = drawn(doc, "Neck", circle(3.0));
    let (p, q) = (steps(&doc, a)[0], steps(&doc, b)[0]);
    for (at, want) in [
        (vec![(0, 0), (1, 1), (1, 1)], "one strut"),
        (vec![(0, 0), (0, 1), (1, 1), (1, 0)], "more than one order"),
    ] {
        let ends = at
            .iter()
            .map(|&(i, j)| [vertex(p, i), vertex(q, j)])
            .collect();
        let (doc, loft) = insert(doc.clone(), lofted(a, b, 5.0, struts(ends)));
        let (_, text) = said(&doc, loft);
        assert!(text.contains(want), "{text}");
    }
}

/// **A section with an ellipse is refused for its wall**, whichever
/// section it is in, before its vertices are counted against the other's:
/// no loft of an ellipse builds yet
/// (`work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md`).
#[test]
fn an_ellipse_is_refused_for_its_wall_and_not_its_vertices() {
    for oval_first in [false, true] {
        let oval = LoopProgram::ellipse([0.0, 0.0], [1.0, 0.0], 1.0, 0.5).unwrap();
        let five = LoopProgram::circle_split(0.0, 0.0, 1.0, 5, 0.0).unwrap();
        let (doc, a) = drawn(
            empty("oval"),
            "a",
            if oval_first {
                oval.clone()
            } else {
                five.clone()
            },
        );
        let (doc, b) = drawn(doc, "b", if oval_first { five } else { oval });
        let (doc, loft) = insert(doc, lofted(a, b, 1.0, Match::InOrder));
        let (_, text) = said(&doc, loft);
        assert!(
            text.contains("is an ellipse arc, whose wall the kernel does not build yet"),
            "{text}"
        );
    }
}

/// A 40 × 30 rectangle under a split circle of four arcs and radius 8,
/// ten apart and matched in order, the circle started `phase` degrees
/// round: the loft, and the circle's profile.
fn rectangle_to_split_circle(phase: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, a) = drawn(
        empty("a-seam-that-turns"),
        "Base",
        LoopProgram::rectangle(0.0, 0.0, 40.0, 30.0).unwrap(),
    );
    let (doc, b) = drawn(doc, "Neck", split_circle(phase));
    let (doc, loft) = insert(doc, lofted(a, b, 10.0, Match::InOrder));
    (doc, loft, b)
}

fn split_circle(phase: f64) -> LoopProgram<Formula> {
    LoopProgram::circle_split(0.0, 0.0, 8.0, 4, phase.to_radians()).unwrap()
}

/// `doc` with the circle started `phase` degrees round.
fn rephased(doc: &ProfileDoc, circle: RecipeNodeId, phase: f64) -> ProfileDoc {
    let id = steps(doc, circle)[0];
    let edit = DocEdit::SetProgram {
        node: circle,
        loops: vec![split_circle(phase)],
        ids: vec![vec![Some(id)]],
        fresh: Vec::new(),
    };
    step(doc.clone(), edit).0
}

/// **A seam that turns is two edges with names of their own**, and what
/// had named the seam is offered both. Its pieces are named by their ends
/// and the vertex between them by the way the seam turns, so a turn that
/// slides along the seam as the circle is turned renames nothing, and the
/// piece at the base stays the piece at the base.
#[test]
fn a_turned_seams_pieces_have_names_that_hold() {
    use editor_core::EdgeTurnTo;
    use editor_core::resolve::{Resolution, RunCtx};
    let (still, loft, circle) = rectangle_to_split_circle(-135.0);
    let whole: Vec<StableName> = names(&still, loft)
        .into_iter()
        .filter(|n| matches!(n.path.as_slice(), [RoleSeg::LoftSeam(_)]))
        .collect();
    assert_eq!(whole.len(), 4, "one name a seam");

    // Each seam's pieces, the one that starts at the base first.
    let pieces = |phase: f64| -> Vec<[StableName; 2]> {
        let doc = rephased(&still, circle, phase);
        let ev = run(&doc, &EvalOptions::default());
        let body = body(&ev, loft);
        let rows = names_in(&ev, loft);
        let turned = |to| {
            let turns = |n: &&StableName| n.path.last() == Some(&RoleSeg::Turn(to));
            rows.iter().filter(turns).count()
        };
        assert_eq!(
            [turned(EdgeTurnTo::Concave), turned(EdgeTurnTo::Convex)],
            [4, 0]
        );
        whole
            .iter()
            .map(|seam| {
                assert!(!rows.contains(seam), "{phase}: the seam is no one edge");
                let refused = crate::fixture::resolve_at_mint(
                    RunCtx {
                        doc: &doc,
                        eval: &ev,
                    },
                    seam,
                );
                let Resolution::Failed(failure) = refused else {
                    panic!("{phase}: {refused:?}")
                };
                let of: Vec<&StableName> = rows
                    .iter()
                    .filter(|n| n.kind == editor_core::EntityKind::Edge)
                    .filter(|n| n.path[..1] == seam.path[..] && n.path.len() == 2)
                    .collect();
                assert_eq!(of.len(), 2, "{phase}: {of:?}");
                for piece in &of {
                    assert!(
                        failure.offers.contains(piece),
                        "{phase}: {piece:?} is offered"
                    );
                }
                let table = ev.table_at(loft).expect("a table");
                let lowest = |name: &StableName| {
                    let Some(Entry::Unique(EntityRef {
                        entity: EntityKey::Edge(e),
                        ..
                    })) = table.lookup(name)
                    else {
                        panic!("{name:?} names one edge")
                    };
                    let (params, curve) = {
                        let c = body.edge(*e).unwrap().certified().unwrap();
                        (c.params(), c.carrier().clone())
                    };
                    curve.eval(params.0).z.min(curve.eval(params.1).z)
                };
                let mut of = [of[0].clone(), of[1].clone()];
                of.sort_by(|a, b| lowest(a).total_cmp(&lowest(b)));
                of
            })
            .collect()
    };
    let at_30 = pieces(-30.0);
    for phase in [-25.0, -15.0] {
        assert_eq!(
            pieces(phase),
            at_30,
            "{phase}: no piece takes another's name"
        );
    }
}

/// **A match whose walls fold refuses in the author's words**: the two
/// profiles, the two pieces that run apart, and a match that builds.
#[test]
fn a_folding_match_names_what_its_author_drew() {
    for phase in [0.0, 45.0] {
        let (doc, loft, _) = rectangle_to_split_circle(phase);
        let (_, text) = said(&doc, loft);
        for part in [
            "Base",
            "Neck",
            "runs opposite to",
            "Recourse: match them with `struts`",
        ] {
            assert!(text.contains(part), "{phase}: {part:?} in {text}");
        }
        for not in ["sample", "kernel", "section 1"] {
            assert!(!text.contains(not), "{phase}: {not:?} in {text}");
        }
    }
}
