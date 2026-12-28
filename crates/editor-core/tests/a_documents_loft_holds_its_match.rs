//! **A document's loft holds its match** (`crates/sweep/README.md`, "A
//! loft's correspondence is written on the loft"): what a match written
//! on the author's own pieces builds, that an edit to a profile moves its
//! struts or refuses, what its walls and seams are named, and what the
//! edit door, the load door and the refactorings hold it to.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture::{
    ang, in_space, index, insert, len, place, point, run, run_with_prior, scalar_of, scl,
    section_ids, split_world as split, step,
};
use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::{
    Axis3, DocEdit, DocumentId, DrawnPiece, EditError, EvalOptions, Formula, Label, LoftFacing,
    LoftFault, LoftMatch, LoftRim, LoftSection, LoftStrut, LoftStrutEnd, LoopEntry, LoopProgram,
    Maintenance, Node, NodeErrorKind, PartEnd, PersistError, PieceRole, ProfileDoc, ProfileProgram,
    RecipeNodeId, RoleSeg, SectionId, SlotId, SnapshotError, StableName, StationMove, StepId,
    StrutFault, StrutId, StrutIdBreak, StrutIdFault, ValuePayload,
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

/// What a path's step draws.
fn leg(step: StepId) -> DrawnPiece {
    DrawnPiece {
        role: PieceRole::Leg,
        ..piece(step, 0)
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
fn struts<const N: usize>(ends: Vec<[End; N]>) -> Match {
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

/// A profile of `loops`.
fn profile(doc: ProfileDoc, loops: Vec<LoopEntry<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops,
            ids: Vec::new(),
        }),
    )
}

/// A profile of one loop, labelled.
fn drawn(doc: ProfileDoc, label: &str, loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, id) = profile(doc, vec![loop_.into()]);
    let label = Some(Label::new(label).unwrap());
    (step(doc, DocEdit::SetLabel { node: id, label }).0, id)
}

/// The step ids of a profile's loops, as written.
fn loop_steps(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<Vec<StepId>> {
    match doc.node(profile) {
        Some(Node::Profile(program)) => program.ids.clone(),
        other => panic!("a profile, got {other:?}"),
    }
}

/// The step ids of a profile's one loop.
fn steps(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<StepId> {
    loop_steps(doc, profile).remove(0)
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

/// `profile` a unit up and spun an eighth of a radian about the first
/// section's normal: a wall between two sides drawn parallel twists, so no
/// two of a cut side's walls are one plane.
fn spun(profile: RecipeNodeId) -> LoftSection<editor_core::Operand, Formula> {
    let mut section = up(profile, 1.0);
    section.station.push(StationMove::Spin {
        about: Axis3::Z,
        by: ang(0.125),
    });
    section
}

/// `SetLoftSections` keeping both sections of a loft and writing its
/// match.
fn rewritten(
    doc: &ProfileDoc,
    nodes: [RecipeNodeId; 3],
    matching: Match,
) -> Result<ProfileDoc, EditError> {
    rewritten_on(doc, nodes, up(nodes[1], 1.0), matching)
}

/// [`rewritten`], the second section standing as `section` says.
fn rewritten_on(
    doc: &ProfileDoc,
    [a, _, loft]: [RecipeNodeId; 3],
    section: LoftSection<editor_core::Operand, Formula>,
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
                ..section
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
    let end = |end: &PartEnd| match end {
        PartEnd::Strut(id) => Some(*id),
        PartEnd::Vertex | PartEnd::Facing(..) => None,
    };
    name.path
        .iter()
        .flat_map(|seg| match seg {
            RoleSeg::Between(from, to) => [end(from), end(to)],
            RoleSeg::AtStrut(id) => [Some(*id), None],
            _ => [None, None],
        })
        .flatten()
        .collect()
}

fn body(ev: &editor_core::Evaluation<f64>, loft: RecipeNodeId) -> topo::Body<f64> {
    match ev.value(loft).map(|value| &value.payload) {
        Some(ValuePayload::Body(body)) => in_space(body),
        _ => panic!("the loft builds: {:?}", ev.node_error(loft)),
    }
}

/// The struts an edit reports stranded, by their places, with their
/// sections.
fn stranded(applied: &editor_core::Applied<ProfileProgram>) -> Vec<(usize, usize)> {
    applied
        .maintenance
        .iter()
        .filter_map(|m| match m {
            Maintenance::StrandedStrut { strut, section, .. } => Some((*strut, *section)),
            _ => None,
        })
        .collect()
}

/// `profile` drawn again as `loop_`, its steps keeping the ids `keep`.
fn redrawn(
    doc: &ProfileDoc,
    profile: RecipeNodeId,
    loop_: LoopProgram<Formula>,
    keep: Vec<Option<StepId>>,
) -> editor_core::Applied<ProfileProgram> {
    doc.apply(
        &DocEdit::SetProgram {
            node: profile,
            loops: vec![loop_.into()],
            ids: vec![keep],
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the profile is drawn again")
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
            before.iter().filter(|n| spells(n).contains(id)).count(),
            // The walls on both sides of it, the two rims beside the end
            // that is within a side, its seam and the vertex there.
            6,
            "every part that {id:?} bounds or is at says it"
        );
    }

    let smaller = step(
        doc,
        DocEdit::SetProgram {
            node: b,
            loops: vec![circle(4.0).into()],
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
            loops: vec![circle(3.0).into()],
            ids: vec![vec![Some(c)]],
            fresh: Vec::new(),
        },
    )
    .0;
    assert_eq!(holds(&smaller, 3.0), before, "the edit renames nothing");
}

fn square(side: f64) -> LoopProgram<Formula> {
    LoopProgram::rectangle(0.0, 0.0, side, side).unwrap()
}

/// A box of two squares of side 2, one over the other, joined corner to
/// corner and half way along the bottom side.
fn cut_box(label: &str) -> (ProfileDoc, [RecipeNodeId; 3], [StepId; 2]) {
    let square = || square(2.0);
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
/// is what `in_order` names. The head is spun, so the cut side's two walls
/// twist and stay two faces.
#[test]
fn a_struts_names_hold_under_edits_that_do_not_touch_it() {
    let (doc, nodes, at) = cut_box("loft-match-names");
    let loft = nodes[2];
    let ids = strut_ids(&doc, loft);
    let keep: Vec<_> = ids.iter().copied().map(Some).collect();
    let doc = rewritten_on(
        &doc,
        nodes,
        spun(nodes[1]),
        keeping(cut_square(at, 0.5), &keep),
    );
    let doc = doc.unwrap();
    let before = names(&doc, loft);
    let cut: BTreeSet<_> = before
        .iter()
        .filter(|n| !spells(n).is_empty())
        .cloned()
        .collect();
    // The walls on both sides of it, their rims, the seam and its two
    // vertices.
    assert_eq!(cut.len(), 9, "{cut:#?}");
    assert!(cut.iter().all(|n| spells(n) == [ids[4]]), "{cut:#?}");

    let slid = rewritten_on(
        &doc,
        nodes,
        spun(nodes[1]),
        keeping(cut_square(at, 0.3), &keep),
    )
    .unwrap();
    assert_eq!(names(&slid, loft), before, "sliding renames nothing");

    let LoftMatch::Struts(mut listed) = keeping(cut_square(at, 0.5), &keep) else {
        unreachable!()
    };
    listed.rotate_left(2);
    let turned = rewritten_on(&doc, nodes, spun(nodes[1]), LoftMatch::Struts(listed)).unwrap();
    assert_eq!(names(&turned, loft), before, "the list's order is no name");

    let whole = rewritten_on(&doc, nodes, spun(nodes[1]), LoftMatch::InOrder).unwrap();
    let whole = names(&whole, loft);
    assert!(whole.is_superset(&(&before - &cut)));
    // The side whole again: its wall and two rims, under names that no part
    // of it had.
    assert_eq!((&whole - &before).len(), 3);

    // A strut written again without its id is another strut.
    let mut fresh = keep.clone();
    fresh[4] = None;
    let again = rewritten_on(
        &doc,
        nodes,
        spun(nodes[1]),
        keeping(cut_square(at, 0.5), &fresh),
    )
    .unwrap();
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
    // The start, then one leg a step.
    let legs = |profile| -> Vec<DrawnPiece> {
        steps(&doc, profile)[1..]
            .iter()
            .map(|&step| leg(step))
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
    // Spun, so that the cut side's walls stay two and the strut is there.
    let mut node = lofted(a, b, 1.0, struts(ends));
    if let Node::Loft { then, .. } = &mut node {
        *then = vec![spun(b)];
    }
    let (doc, loft) = insert(doc, node);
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
            point(&body, *vertex)
        })
        .filter(|p| p.z == 0.0)
        .map(|p| (p.x, p.y))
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
            "match them with `wrap`",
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
        &[
            "strut 2 ends at a vertex of ",
            "\"Neck\"",
            "if no other strut ends there",
        ],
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
    let wider = LoopProgram::rectangle(0.0, 0.0, 3.0, 2.0).unwrap();
    let applied = redrawn(&doc, a, wider, vec![None]);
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
    loops: Vec<LoopEntry<Formula>>,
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
    let programs = |of: &[Vec<P>; 2]| -> Vec<LoopEntry<Formula>> {
        of.iter()
            .map(|p| LoopProgram::polygon(p.iter().copied()).unwrap().into())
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
    // Three of the hexagon's sides run parallel to the triangle's, and the
    // strut across each such wall parts two triangles of one plane.
    assert_eq!(faces, 9 - 3 + 4 + 2, "each face has a name of its own");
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

fn split_circle(n: u32, phase: f64) -> LoopProgram<Formula> {
    LoopProgram::circle_split(0.0, 0.0, 2.0, n, phase).unwrap()
}

/// `n` struts through the vertices of two one-step loops, in order.
fn corners(n: u32, [p, q]: [StepId; 2]) -> Vec<[End; 2]> {
    (0..n).map(|k| [vertex(p, k), vertex(q, k)]).collect()
}

/// **A kept step that stops drawing the piece a strut ends on is reported
/// like a dropped one**, the loft refuses for the piece its profile does
/// not draw, and the document takes other edits, saves and loads. Red
/// where only a dropped step is looked for.
#[test]
fn a_piece_a_kept_step_drops_strands_its_strut() {
    let (doc, a) = drawn(
        empty("loft-match-dropped-piece"),
        "Foot",
        split_circle(6, 0.0),
    );
    let (doc, b) = drawn(doc, "Head", split_circle(6, 0.0));
    let at = [steps(&doc, a)[0], steps(&doc, b)[0]];
    let (doc, loft) = insert(doc, lofted(a, b, 1.0, struts(corners(6, at))));
    let keep = vec![Some(at[0])];
    let fewer = redrawn(&doc, a, split_circle(4, 0.0), keep.clone());
    assert_eq!(stranded(&fewer), [(4, 0), (5, 0)]);
    let row = fewer.maintenance.iter().map(|m| m.to_string());
    let row = row.collect::<String>();
    assert!(
        row.contains("strut 5 ends on section 1 at piece 4, which this edit took from"),
        "{row}"
    );
    let (_, text) = said(&fewer.doc, loft);
    assert!(
        text.contains("strut 5 of its match ends on section 1 at piece 4, which ")
            && text.contains("\"Foot\"")
            && text.contains(" does not draw. Recourse: write the match again"),
        "{text}"
    );
    // A step that turns into another verb keeps the pieces both draw.
    assert_eq!(
        stranded(&redrawn(
            &doc,
            a,
            LoopProgram::circle(0.0, 0.0, 2.0).unwrap(),
            keep.clone()
        )),
        [(2, 0), (3, 0), (4, 0), (5, 0)]
    );
    // Drawn again whole, no strut is lost.
    let back = redrawn(&fewer.doc, a, split_circle(6, 0.0), keep.clone());
    assert_eq!(stranded(&back), []);
    let mut net = editor_core::MaintenanceNet::new();
    net.push(&fewer);
    net.push(&back);
    let net = net.finish(&doc, &back.doc);
    assert!(
        !net.iter()
            .any(|m| matches!(m, Maintenance::StrandedStrut { .. })),
        "{net:?}"
    );
    names(&back.doc, loft);

    // The stranded match stands under an edit that does not write it.
    let ids: Vec<_> = strut_ids(&fewer.doc, loft).into_iter().map(Some).collect();
    let kept = keeping(struts(corners(6, at)), &ids);
    rewritten(&fewer.doc, [a, b, loft], kept).expect("no end is new");
    let text = editor_core::save(&fewer.doc, Tol::witness()).unwrap();
    let loaded = editor_core::load(&text, Tol::witness()).expect("the file loads");
    assert_eq!(loaded.node(loft), fewer.doc.node(loft));
}

/// **A strut written on a piece its profile does not draw refuses at the
/// edit**, and a file that holds one is told at evaluation, in words that
/// do not say the piece was ever there.
#[test]
fn a_piece_never_drawn_refuses_at_the_door() {
    let (doc, nodes, at) = cut_box("loft-match-never-drawn");
    let [a, b, loft] = nodes;
    let mut ends = corners(4, at);
    ends.push([along(at[0], 7, 0.5), along(at[1], 0, 0.5)]);
    let insert = DocEdit::InsertNode {
        node: Box::new(lofted(a, b, 1.0, struts(ends.clone()))),
        fresh: Vec::new(),
    };
    let doors = [
        doc.apply(&insert, Tol::witness()).map(|_| ()),
        rewritten(&doc, nodes, struts(ends)).map(|_| ()),
    ];
    for refused in doors {
        let refused = refused.expect_err("the profile draws no piece 7");
        let EditError::LoftShape { fault, .. } = &refused else {
            panic!("{refused:?}")
        };
        assert_eq!(
            *fault,
            LoftFault::StrutUndrawn {
                strut: 4,
                section: 0,
                piece: piece(at[0], 7)
            }
        );
        assert!(
            refused
                .to_string()
                .contains("ends at piece 7, which that section's profile does not draw"),
            "{refused}"
        );
    }
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let doctored = crate::wire::doctored(&text, |wire| {
        let end = &mut wire["snapshot"]["nodes"][&loft.0.to_string()]["Loft"]["matching"]["struts"]
            [4]["ends"][0]["along"]["piece"];
        *end = serde_json::to_value(piece(at[0], 7)).unwrap();
    });
    let loaded = editor_core::load(&doctored, Tol::witness()).unwrap();
    let (_, text) = said(&loaded, loft);
    assert!(text.contains(" does not draw. "), "{text}");
}

/// **A circle is said as its author wrote it**: one curve is a circle that
/// a loft reads as two arcs, a circle split in two is two arcs, and a loft
/// answered from an earlier run says which the document holds now.
#[test]
fn a_circle_split_in_two_is_said_as_written() {
    let whole = || LoopProgram::circle(0.0, 0.0, 2.0).unwrap();
    let (doc, a) = drawn(empty("loft-match-split-circle"), "Base", square(4.0));
    let (doc, b) = drawn(doc, "Neck", whole());
    let (doc, loft) = insert(doc, lofted(a, b, 1.0, LoftMatch::InOrder));
    let says = |doc: &ProfileDoc, ev: &editor_core::Evaluation<f64>| {
        ev.node_error(loft)
            .expect("it refuses")
            .spoken(doc, ev)
            .to_string()
    };
    const CIRCLE: &str = " (a circle, read as two arcs) has 2.";
    let first = run(&doc, &EvalOptions::default());
    assert!(says(&doc, &first).contains(CIRCLE));
    let keep = vec![Some(steps(&doc, b)[0])];
    let split = redrawn(&doc, b, split_circle(2, 0.0), keep.clone()).doc;
    let second = run_with_prior(&split, &first);
    let text = says(&split, &second);
    assert!(
        text.contains(" has 2.") && !text.contains("circle"),
        "{text}"
    );
    let back = redrawn(&split, b, whole(), keep).doc;
    assert!(says(&back, &run_with_prior(&back, &second)).contains(CIRCLE));
}

/// A square plate with one hole or more.
fn plate(holes: Vec<LoopEntry<Formula>>) -> Vec<LoopEntry<Formula>> {
    core::iter::once(square(8.0).into()).chain(holes).collect()
}

/// The refusal of the lofts through `profiles` joined in order.
fn said_in_order(profiles: Vec<Vec<LoopEntry<Formula>>>) -> String {
    let mut doc = empty("loft-match-in-order");
    let mut ids = Vec::new();
    for (k, loops) in (0u8..).zip(profiles) {
        let (next, id) = profile(doc, loops);
        let label = Label::new(char::from(b'A' + k).to_string()).ok();
        doc = step(next, DocEdit::SetLabel { node: id, label }).0;
        ids.push(id);
    }
    let then = (1u8..).zip(&ids[1..]);
    let node = Node::Loft {
        first: ids[0].into(),
        first_id: None,
        then: then.map(|(k, &id)| up(id, f64::from(k))).collect(),
        matching: LoftMatch::InOrder,
        v_degree: Formula::count(1),
    };
    let (doc, loft) = insert(doc, node);
    said(&doc, loft).1
}

/// **`in_order` names the first two sections that differ and the loop
/// they differ in**, by the number its profile gives it: a hole written
/// before the outline is loop 0.
#[test]
fn in_order_names_the_loops_as_their_profiles_write_them() {
    let hole = || LoopProgram::circle(0.0, 0.0, 1.0).unwrap();
    let mut hole_first = plate(vec![hole().into()]);
    hole_first.reverse();
    let text = said_in_order(vec![hole_first, plate(vec![square(1.0).into()])]);
    assert!(
        text.contains("but loop 0 of \"A\"") && text.contains(" and loop 1 of \"B\""),
        "{text}"
    );

    let at = |x: f64| LoopProgram::circle(x, 0.0, 0.5).unwrap();
    let cut = LoopProgram::rectangle(2.0, 0.0, 1.0, 1.0).unwrap();
    let text = said_in_order(vec![
        plate(vec![at(-2.0).into(), at(2.0).into()]),
        plate(vec![at(-2.0).into(), cut.into()]),
    ]);
    assert!(
        text.contains("but loop 2 of \"A\"") && text.contains(" and loop 2 of \"B\""),
        "{text}"
    );

    let text = said_in_order(vec![
        vec![square(2.0).into()],
        vec![square(3.0).into()],
        vec![hole().into()],
    ]);
    assert!(
        text.contains("but \"A\"") && text.contains(" and \"C\"") && !text.contains("\"B\""),
        "{text}"
    );
}

/// **A section with an ellipse is refused for its wall**, whichever
/// section it is in and whatever is opposite, before its one vertex is
/// counted.
#[test]
fn an_ellipse_is_refused_for_its_wall_and_not_its_vertices() {
    let oval = || LoopProgram::ellipse([0.0, 0.0], [1.0, 0.0], 1.0, 0.5).unwrap();
    for [first, second] in [
        [oval(), square(2.0)],
        [square(2.0), oval()],
        [oval(), oval()],
    ] {
        let text = said_in_order(vec![vec![first.into()], vec![second.into()]]);
        assert!(
            text.contains("is an ellipse arc, whose wall the kernel does not build yet")
                && text.ends_with("Recourse: draw that side with lines and circular arcs"),
            "{text}"
        );
    }
}

/// **Profiles with no label, and two of one label, are told apart** in a
/// match's refusal.
#[test]
fn unlabelled_and_twin_profiles_are_told_apart() {
    for label in [None, Some("P")] {
        let doc = empty("loft-match-twins");
        let (mut doc, a) = profile(doc, vec![square(2.0).into()]);
        let b;
        (doc, b) = profile(doc, vec![split_circle(3, 0.0).into()]);
        if let Some(label) = label {
            for node in [a, b] {
                let label = Some(Label::new(label).unwrap());
                doc = step(doc, DocEdit::SetLabel { node, label }).0;
            }
        }
        let (doc, loft) = insert(doc, lofted(a, b, 1.0, LoftMatch::InOrder));
        let (_, text) = said(&doc, loft);
        let (first, rest) = text
            .split_once("one to one, but ")
            .and_then(|(_, rest)| rest.split_once(" has 4 vertices and "))
            .unwrap_or_else(|| panic!("{text}"));
        let (second, _) = rest
            .split_once(" has 3.")
            .unwrap_or_else(|| panic!("{text}"));
        assert_ne!(first, second, "{label:?}: {text}");
        assert!(
            label.is_none_or(|l| first.contains(l) && second.contains(l)),
            "{text}"
        );
    }
}

/// **A circle split at a square's corners lofts to it with `in_order`**,
/// either way up.
#[test]
fn a_circle_split_at_the_corners_lofts_to_the_square_in_order() {
    // A rectangle starts at its lower-left corner.
    let corner = -0.75 * core::f64::consts::PI;
    let (doc, a) = drawn(empty("loft-match-split-corners"), "Base", square(2.0));
    let (doc, b) = drawn(doc, "Neck", split_circle(4, corner));
    for (first, second) in [(a, b), (b, a)] {
        let (doc, loft) = insert(doc.clone(), lofted(first, second, 1.0, LoftMatch::InOrder));
        names(&doc, loft);
    }
}

/// **Struts end on the sides of each member of a repeated hole**, and a
/// split carries them onto the index its part mints. Red where a carried
/// strut keeps the source's index.
#[test]
fn struts_on_a_repeated_holes_sides_build_and_cross_a_split() {
    // A step the cut leaves behind, so that the part mints another index.
    let (doc, _) = drawn(empty("loft-match-repeated"), "Aside", square(3.0));
    let (doc, k) = index(doc, "k", 2);
    let holes = || LoopEntry::Each {
        index: Formula::var(k, editor_core::Dimension::Count),
        body: LoopProgram::Circle {
            centre: [Formula::mul(scalar_of(k), len(2.5)).unwrap(), len(0.0)],
            radius: len(1.0),
        },
    };
    let (doc, a) = profile(doc, plate(vec![holes()]));
    let (doc, b) = profile(doc, plate(vec![holes()]));
    let (p, q) = (loop_steps(&doc, a), loop_steps(&doc, b));
    let mut ends = corners(4, [p[0][0], q[0][0]]);
    let both = [p[1][0], q[1][0]];
    for member in 0..2 {
        let on = |step, side| DrawnPiece {
            member: vec![(k, member)],
            ..piece(step, side)
        };
        for side in 0..2 {
            ends.push(both.map(|step| End::Vertex {
                piece: on(step, side),
            }));
        }
        ends.push(both.map(|step| End::Along {
            piece: on(step, 1),
            fraction: scl(0.25),
        }));
    }
    let (doc, loft) = insert(doc, lofted(a, b, 1.0, struts(ends)));
    names(&doc, loft);
    let doc = place(doc, loft).0;
    let out = split(
        &doc,
        &[a, b, loft].into_iter().collect(),
        DocumentId::derive("loft-match-repeated-part"),
        Tol::witness(),
        None,
    )
    .expect("the split carries the loft");
    assert_ne!(out.part.var_named("k"), Some(k), "the part's own index");
    names(&out.part, out.node_map[&loft]);
}

/// **A match written again is read afresh over an earlier run**: a strut
/// moved to another side of the same profiles is not answered from what
/// the first match built. Red where the loft's key does not hold the
/// pieces its struts end on.
#[test]
fn a_match_written_again_is_read_afresh_over_a_prior() {
    let (doc, nodes, at) = cut_box("loft-match-prior");
    let loft = nodes[2];
    let first = run(&doc, &EvalOptions::default());
    let keep: Vec<_> = strut_ids(&doc, loft).into_iter().map(Some).collect();
    let mut ends = corners(4, at);
    ends.push(at.map(|step| along(step, 2, 0.5)));
    let moved = rewritten(&doc, nodes, keeping(struts(ends), &keep)).unwrap();
    let afresh = names(&moved, loft);
    assert_ne!(
        afresh,
        names_in(&first, loft),
        "the strut is on another side"
    );
    assert_eq!(names_in(&run_with_prior(&moved, &first), loft), afresh);
}

/// **A strut on one section's outline and another's hole refuses**, and is
/// not taken for a strut of the first's loop.
#[test]
fn a_strut_across_loops_refuses() {
    let holed = || plate(vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap().into()]);
    let (doc, a) = profile(empty("loft-match-loops-apart"), holed());
    let (doc, b) = profile(doc, holed());
    let (p, q) = (loop_steps(&doc, a), loop_steps(&doc, b));
    let mut ends = corners(4, [p[0][0], q[0][0]]);
    ends.extend(corners(2, [p[1][0], q[1][0]]));
    ends.push([along(p[0][0], 0, 0.5), along(q[1][0], 0, 0.5)]);
    let (doc, loft) = insert(doc, lofted(a, b, 1.0, struts(ends)));
    let (_, text) = said(&doc, loft);
    assert!(
        text.contains("strut 7 of its match is on one loop of"),
        "{text}"
    );
}

const CLOCKWISE: [(f64, f64); 4] = [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)];
const COUNTER: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// **A square drawn clockwise lofts straight to the same square drawn
/// counterclockwise**, each strut written at the corner it names on both
/// and one a quarter up the left side of both. A vertex is where its piece
/// starts as drawn, whichever way the kernel walks the loop, so the body
/// is the box and no wall twists.
#[test]
fn sections_drawn_in_opposite_senses_join_where_they_say() {
    let (doc, a) = drawn(
        empty("loft-match-senses"),
        "Foot",
        LoopProgram::polygon(CLOCKWISE).unwrap(),
    );
    let (doc, b) = drawn(doc, "Head", LoopProgram::polygon(COUNTER).unwrap());
    let (p, q) = (steps(&doc, a), steps(&doc, b));
    // Leg `k` starts at corner `k` of its own list.
    let (p, q) = (&p[1..], &q[1..]);
    let start = |step| End::Vertex { piece: leg(step) };
    let part = |step, fraction| End::Along {
        piece: leg(step),
        fraction: scl(fraction),
    };
    let ends = vec![
        [start(p[0]), start(q[0])],
        [start(p[1]), start(q[3])],
        [start(p[2]), start(q[2])],
        [start(p[3]), start(q[1])],
        // A quarter up the clockwise square's first leg, and three quarters
        // down the other's last.
        [part(p[0], 0.25), part(q[3], 0.75)],
    ];
    let (doc, loft) = insert(doc, lofted(a, b, 3.0, struts(ends)));
    let (got, pad) = volume(&run(&doc, &EvalOptions::default()), loft);
    assert!(
        (got - 12.0).abs() <= pad + 1e-9,
        "the box holds 12, and not {got}"
    );
}

/// **A profile that gains a corner under a loft keeps every strut on its
/// own piece, and the loft refuses for the corner that has none**; one
/// that loses a leg reports the strut it strands.
#[test]
fn a_profile_that_gains_or_loses_a_step_never_moves_a_strut_to_another() {
    let path = |points: &[(f64, f64)]| LoopProgram::polygon(points.iter().copied()).unwrap();
    let (doc, a) = drawn(empty("loft-match-steps"), "Foot", path(&COUNTER));
    let (doc, b) = drawn(doc, "Head", path(&COUNTER));
    let (p, q) = (steps(&doc, a), steps(&doc, b));
    let start = |step| End::Vertex { piece: leg(step) };
    let ends = (1..5).map(|k| [start(p[k]), start(q[k])]).collect();
    let (doc, loft) = insert(doc, lofted(a, b, 2.0, struts(ends)));

    let mut five = COUNTER.to_vec();
    five.insert(2, (1.5, 0.0));
    let mut keep: Vec<_> = p.iter().copied().map(Some).collect();
    keep.insert(3, None);
    let more = redrawn(&doc, a, path(&five), keep);
    assert_eq!(stranded(&more), [], "no piece went away");
    let (kind, text) = said(&more.doc, loft);
    let NodeErrorKind::Skin { error, .. } = &kind else {
        panic!("{kind:?}")
    };
    assert!(
        matches!(
            **error,
            sweep::SkinError::Match(sweep::MatchError::VertexWithoutStrut { section: 0, .. })
        ),
        "{text}"
    );

    let keep = p[..4].iter().copied().map(Some).collect();
    let fewer = redrawn(&doc, a, path(&COUNTER[..3]), keep);
    assert_eq!(
        stranded(&fewer),
        [(3, 0)],
        "the strut at the dropped leg's start"
    );
    assert!(matches!(
        said(&fewer.doc, loft).0,
        NodeErrorKind::LoftStrut { strut: 3, .. }
    ));
}

/// **A fraction is a slot of the loft**: written through the slot door it
/// moves the strut and renames nothing, and one past its side refuses at
/// evaluation, naming the strut.
#[test]
fn a_fraction_written_through_the_slot_door_moves_its_strut() {
    let (doc, [_, _, loft], _) = cut_box("loft-match-slot");
    let before = names(&doc, loft);
    let set = |value: f64| DocEdit::SetParam {
        node: loft,
        slot: SlotId::StrutFraction {
            strut: 4,
            section: 1,
        },
        value: scl(value).into(),
        fresh: Vec::new(),
    };
    assert_eq!(names(&step(doc.clone(), set(0.9)).0, loft), before);
    let (_, text) = said(&step(doc, set(1.25)).0, loft);
    assert!(text.contains("strut 5 ends at a vertex of "), "{text}");
}

/// **A rectangle, a circle and a rectangle again**, at v-degree 1: a strut
/// within a side names what it starts on each slab, the body encloses the
/// volume its definition has, and the names are the same after a save and
/// a load.
#[test]
fn three_sections_are_named_once_and_load_back_named_alike() {
    let base = || LoopProgram::rectangle(0.0, 0.0, 20.0, 10.0).unwrap();
    let (doc, a) = drawn(empty("loft-match-three"), "Foot", base());
    let (doc, b) = drawn(doc, "Waist", LoopProgram::circle(0.0, 0.0, 4.0).unwrap());
    let (doc, c) = drawn(doc, "Head", base());
    let [r, o, s] = [a, b, c].map(|id| steps(&doc, id)[0]);
    let corner = |k, circle| [vertex(r, k), circle, vertex(s, k)];
    let middle = |k, circle| [along(r, k, 0.5), circle, along(s, k, 0.5)];
    let node = Node::Loft {
        first: a.into(),
        first_id: None,
        then: vec![up(b, 10.0), up(c, 20.0)],
        matching: struts(vec![
            corner(0, along(o, 1, 0.25)),
            corner(1, along(o, 1, 0.75)),
            middle(1, vertex(o, 0)),
            corner(2, along(o, 0, 0.25)),
            corner(3, along(o, 0, 0.75)),
            middle(3, vertex(o, 1)),
        ]),
        v_degree: Formula::count(1),
    };
    let (doc, loft) = insert(doc, node);
    let ev = run(&doc, &EvalOptions::default());
    let want = 2.0 * sweep::test_support::square_to_round_volume(4.0, 10.0);
    let (got, pad) = volume(&ev, loft);
    assert!(
        (got - want).abs() <= pad + 1e-9 * want,
        "{got} ± {pad} and not {want}"
    );

    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let back = editor_core::load(&text, Tol::witness()).unwrap();
    assert_eq!(names(&back, loft), names_in(&ev, loft));
}

/// A rounded rectangle about the origin, its first side the bottom one.
fn rounded(w: f64, h: f64, r: f64) -> LoopProgram<Formula> {
    use editor_core::{ProgramArcData as A, ProgramStep as S, ProgramTarget as T};
    let at = |x: f64, y: f64| T::Point([len(x), len(y)]);
    let (x, y) = (w / 2.0, h / 2.0);
    LoopProgram::Chain(vec![
        S::Start([len(r - x), len(-y)]),
        S::LineTo(at(x - r, -y)),
        S::Tangent,
        S::ArcTo(A::End {
            target: at(x, r - y),
        }),
        S::Tangent,
        S::Line(len(h - 2.0 * r)),
        S::Tangent,
        S::ArcTo(A::End {
            target: at(x - r, y),
        }),
        S::Tangent,
        S::Line(len(w - 2.0 * r)),
        S::Tangent,
        S::ArcTo(A::End {
            target: at(-x, y - r),
        }),
        S::Tangent,
        S::Line(len(h - 2.0 * r)),
        S::Tangent,
        S::ArcTo(A::End {
            target: T::StartArriving,
        }),
    ])
}

/// What the struts that `name` spells face as, each by its section.
fn faces_as(name: &StableName) -> BTreeSet<(SectionId, LoftFacing)> {
    let end = |end: &PartEnd| match end {
        PartEnd::Facing(s, at) => Some((*s, at.clone())),
        PartEnd::Vertex | PartEnd::Strut(_) => None,
    };
    name.path
        .iter()
        .flat_map(|seg| match seg {
            RoleSeg::Between(from, to) => [end(from), end(to)],
            RoleSeg::AtFacing(s, at) => [Some((*s, at.clone())), None],
            _ => [None, None],
        })
        .flatten()
        .collect()
}

/// One name for each face, edge and vertex of `loft`'s body, and its own.
fn every_part_has_a_name(doc: &ProfileDoc, loft: RecipeNodeId) -> BTreeSet<StableName> {
    let ev = run(doc, &EvalOptions::default());
    let (held, body) = (names_in(&ev, loft), body(&ev, loft));
    assert_eq!(
        held.len(),
        1 + body.faces().count() + body.edges().count() + body.vertices().count(),
        "{held:#?}"
    );
    held
}

/// **A wrapped loft names its struts by what the author drew**, a strut
/// that ends part way along an arc by the side that faces as the arc does
/// there. The two struts of one side are two names on every part they
/// start, though both end at one point of the arc. Moving and resizing the
/// sections renames nothing, and neither does a file.
#[test]
fn a_wrapped_loft_is_named_by_what_its_author_drew() {
    let (doc, a) = drawn(
        empty("loft-wrap-names"),
        "Base",
        LoopProgram::rectangle(0.0, 0.0, 20.0, 10.0).unwrap(),
    );
    let (doc, b) = drawn(doc, "Neck", LoopProgram::circle(0.0, 0.0, 4.0).unwrap());
    let (r, c) = (steps(&doc, a)[0], steps(&doc, b)[0]);
    let (doc, loft) = insert(doc, lofted(a, b, 6.0, LoftMatch::Wrap));
    let before = every_part_has_a_name(&doc, loft);
    assert!(strut_ids(&doc, loft).is_empty(), "no strut is listed");
    // The circle is drawn as an upper and a lower half, so the rectangle's
    // bottom and top meet them half way along.
    let spelled: BTreeSet<_> = before.iter().flat_map(faces_as).collect();
    let sides = spelled.iter().map(|(_, at)| match at {
        LoftFacing::Side(e) => e.step(),
        other => panic!("a side, and not {other:?}"),
    });
    assert_eq!(
        sides.collect::<Vec<_>>(),
        [Some(r), Some(r)],
        "{spelled:#?}"
    );
    for at in &spelled {
        let parts = before.iter().filter(|n| faces_as(n).contains(at));
        // The triangle over the side, between its two struts, and the cones
        // beside it; the two seams, the cones' rims, and the vertex.
        assert_eq!(parts.count(), 8, "{before:#?}");
    }

    let circle = |x: f64, y: f64, r: f64| LoopProgram::circle(x, y, r).unwrap();
    for (what, node, loop_, keep) in [
        ("smaller", b, circle(0.0, 0.0, 2.5), c),
        ("off centre", b, circle(3.0, -1.0, 4.0), c),
        ("outside", b, circle(30.0, 4.0, 4.0), c),
        (
            "a longer base",
            a,
            LoopProgram::rectangle(0.0, 0.0, 30.0, 6.0).unwrap(),
            r,
        ),
    ] {
        let edited = redrawn(&doc, node, loop_, vec![Some(keep)]);
        assert_eq!(names(&edited.doc, loft), before, "{what}");
    }
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let back = editor_core::load(&text, Tol::witness()).unwrap();
    assert_eq!(back.node(loft), doc.node(loft));
    assert_eq!(names(&back, loft), before);
}

/// **Where several pieces of a section face one way, its straight side
/// names the strut**, and not the arcs that run into the side; where
/// several sections have one, the section that was made first does, in
/// whatever order the loft lists them.
#[test]
fn one_piece_names_a_direction_that_several_face() {
    let (doc, a) = drawn(empty("loft-wrap-who"), "Base", rounded(20.0, 10.0, 2.0));
    let (doc, b) = drawn(doc, "Waist", rounded(14.0, 8.0, 1.0));
    // Turned so that no vertex faces as a side does.
    let (doc, c) = drawn(doc, "Neck", split_circle(3, 0.05));
    let (doc, loft) = insert(doc, three([a, b, c], [6.0, 12.0], LoftMatch::Wrap));
    let ids = section_ids(&doc, loft);
    let of = [a, b, c];
    for order in [[0, 1, 2], [1, 0, 2], [2, 1, 0], [2, 0, 1]] {
        let [first, second, third] = order;
        let section = |k: usize, z| LoftSection {
            id: Some(ids[k]),
            ..up(of[k], z)
        };
        let listed = doc
            .apply(
                &DocEdit::SetLoftSections {
                    node: loft,
                    first: of[first].into(),
                    first_id: Some(ids[first]),
                    then: vec![section(second, 6.0), section(third, 12.0)],
                    matching: LoftMatch::Wrap,
                    fresh: Vec::new(),
                },
                Tol::witness(),
            )
            .unwrap()
            .doc;
        let held = every_part_has_a_name(&listed, loft);
        let faced: BTreeSet<_> = (held.iter().flat_map(faces_as))
            .filter(|(s, _)| *s != ids[2])
            .collect();
        assert_eq!(faced.len(), 4, "{order:?}: one for each side: {faced:#?}");
        for (s, at) in &faced {
            assert_eq!(*s, ids[0], "{order:?}: the base was made first: {at:?}");
            assert!(matches!(at, LoftFacing::Side(_)), "{order:?}: {at:?}");
        }
    }
}

/// **An edit that turns two parallel sides out of line changes the names
/// of what pairs there and of nothing else.** Their one flat wall and its
/// two seams become two triangles and three seams. A name of the wall that
/// went is refused, and is not bound to either triangle.
#[test]
fn sides_that_stop_facing_alike_part_by_name() {
    let tall = |lean: f64| {
        LoopProgram::polygon([(-4.0, -4.0), (4.0, -4.0 - lean), (4.0, 4.0), (-4.0, 4.0)]).unwrap()
    };
    let (doc, a) = drawn(empty("loft-wrap-part"), "Foot", tall(0.0));
    let (doc, b) = drawn(doc, "Head", square(5.0));
    let (doc, loft) = insert(doc, lofted(a, b, 6.0, LoftMatch::Wrap));
    let before = every_part_has_a_name(&doc, loft);
    let keep = steps(&doc, a).into_iter().map(Some).collect::<Vec<_>>();
    let leant = redrawn(&doc, a, tall(0.5), keep).doc;
    let after = every_part_has_a_name(&leant, loft);

    let parts = |names: &BTreeSet<StableName>| {
        let count = |head: fn(&RoleSeg) -> bool| names.iter().filter(|n| head(&n.path[0])).count();
        [
            count(|s| matches!(s, RoleSeg::LoftWall(_))),
            count(|s| matches!(s, RoleSeg::LoftSeam(_))),
            names.len(),
        ]
    };
    let (gone, new) = (&before - &after, &after - &before);
    // The wall over the bottom sides goes. Both its seams stay, since the
    // corners they join still face alike, and one more joins the corners
    // between the triangles.
    assert_eq!(parts(&gone), [1, 0, 1], "{gone:#?}");
    assert_eq!(parts(&new), [2, 1, 3], "{new:#?}");

    let (ev, prior) = (
        run(&leant, &EvalOptions::default()),
        run(&doc, &EvalOptions::default()),
    );
    let ctx = |doc, eval| editor_core::RunCtx { doc, eval };
    let wall = gone.first().unwrap();
    let got = editor_core::resolve::resolve_with_prior(
        ctx(&leant, &ev),
        ctx(&doc, &prior),
        leant.output(loft, 0).unwrap(),
        wall,
    )
    .unwrap();
    assert!(
        matches!(
            &got,
            editor_core::Resolution::Failed(f)
                if matches!(f.error, editor_core::ResolveError::Vanished { .. })
        ),
        "{got:?}"
    );
}

/// **What `wrap` refuses is said of what the author drew.**
#[test]
fn a_wrap_that_cannot_be_built_refuses_in_the_authors_words() {
    let ell = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (2.0, 2.0),
        (2.0, 4.0),
        (0.0, 4.0),
    ];
    let (doc, a) = drawn(empty("loft-wrap-refuses"), "Foot", square(8.0));
    let (doc, b) = drawn(doc, "Bracket", LoopProgram::polygon(ell).unwrap());
    let (doc, loft) = insert(doc, lofted(a, b, 6.0, LoftMatch::Wrap));
    let (_, words) = said(&doc, loft);
    for part in ["wrap", "Bracket", "struts"] {
        assert!(words.contains(part), "{part}: {words}");
    }
    // Six corners and four: `in_order` would refuse them too.
    assert!(!words.contains("in_order"), "{words}");

    let square_at = |x: f64| LoopProgram::rectangle(x, 0.0, 1.5, 1.5).unwrap();
    let (doc, a) = profile(
        empty("loft-wrap-holes"),
        plate(vec![square_at(-2.0).into(), square_at(2.0).into()]),
    );
    let (doc, b) = profile(
        doc,
        plate(vec![square_at(2.0).into(), square_at(-2.0).into()]),
    );
    let (doc, loft) = insert(doc, lofted(a, b, 6.0, LoftMatch::Wrap));
    let (_, words) = said(&doc, loft);
    assert!(words.contains("meet or cross"), "{words}");
}

/// Each part's name with the mean of its vertices, a face's or an edge's.
fn stands(doc: &ProfileDoc, loft: RecipeNodeId) -> Vec<(StableName, [f64; 3])> {
    let ev = run(doc, &EvalOptions::default());
    let table = ev
        .table_at(loft)
        .unwrap_or_else(|| panic!("the loft evaluates: {:?}", ev.node_error(loft)));
    let body = body(&ev, loft);
    let points: std::collections::BTreeMap<_, _> = body.vertex_points().collect();
    let mut out = Vec::new();
    for (name, entry) in table.iter() {
        let Entry::Unique(EntityRef { key, .. }) = entry else {
            panic!("{name:?} is no one part's: {entry:?}")
        };
        let at: Vec<_> = match key {
            EntityKey::Face(f) => body
                .loop_vertices(body.get_face(*f).unwrap().outer)
                .unwrap(),
            EntityKey::Edge(e) => body.edge_vertices(*e).map(|(a, b)| vec![a, b]).unwrap(),
            EntityKey::Vertex(v) => vec![*v],
            EntityKey::Body => continue,
        };
        #[allow(clippy::cast_precision_loss)]
        let n = at.len() as f64;
        let mean = at.iter().fold([0.0; 3], |sum, v| {
            let p = points[v];
            [sum[0] + p.x / n, sum[1] + p.y / n, sum[2] + p.z / n]
        });
        out.push((name.clone(), mean));
    }
    out
}

/// A `w` × `h` rectangle about the origin turned by `by`.
fn leant(w: f64, h: f64, by: f64) -> LoopProgram<Formula> {
    let (s, c) = by.sin_cos();
    let (w, h) = (w / 2.0, h / 2.0);
    LoopProgram::polygon(
        [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, y)| (c * x - s * y, s * x + c * y)),
    )
    .unwrap()
}

fn three([a, b, c]: [RecipeNodeId; 3], zs: [f64; 2], matching: Match) -> editor_core::AuthoredNode {
    Node::Loft {
        first: a.into(),
        first_id: None,
        then: vec![up(b, zs[0]), up(c, zs[1])],
        matching,
        v_degree: Formula::count(1),
    }
}

/// **A name never moves to another wall**: a hair's turn of the middle of
/// three sections takes its sides' directions past the foot's, and every
/// name that the two bodies share is of parts that stand beside each other.
#[test]
fn a_name_stands_where_it_stood_as_a_direction_passes_another() {
    let (doc, a) = drawn(empty("loft-wrap-turns"), "Foot", leant(9.0, 6.0, 0.0));
    let (doc, b) = drawn(doc, "Waist", leant(7.0, 5.0, -0.02));
    let (doc, c) = drawn(doc, "Head", split_circle(5, 0.1));
    let keep: Vec<_> = steps(&doc, b).into_iter().map(Some).collect();
    let (doc, loft) = insert(doc, three([b, a, c], [5.0, 10.0], LoftMatch::Wrap));
    no_name_jumps(
        &doc,
        loft,
        &redrawn(&doc, b, leant(7.0, 5.0, 0.02), keep).doc,
    );
}

/// The same of two sections, a rectangle that turns past a vertex of a
/// circle: what jumps, if any does, is the circle's rim.
#[test]
fn a_rims_name_stands_where_it_stood_as_a_side_passes_a_joint() {
    let (doc, b) = drawn(empty("loft-wrap-joint"), "Foot", leant(7.0, 5.0, 0.08));
    let (doc, c) = drawn(doc, "Head", split_circle(5, 0.1));
    let keep: Vec<_> = steps(&doc, b).into_iter().map(Some).collect();
    let (doc, loft) = insert(doc, lofted(b, c, 5.0, LoftMatch::Wrap));
    no_name_jumps(
        &doc,
        loft,
        &redrawn(&doc, b, leant(7.0, 5.0, 0.12), keep).doc,
    );
}

/// Every name that `loft` has before and after an edit that moves no corner
/// and no point of a strut by 0.2 is of parts within that of each other.
fn no_name_jumps(before: &ProfileDoc, loft: RecipeNodeId, after: &ProfileDoc) {
    let was = stands(before, loft);
    let mut jumps = Vec::new();
    for (name, p) in stands(after, loft) {
        if let Some((_, q)) = was.iter().find(|(n, _)| *n == name) {
            let d = (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt();
            if d > 0.2 {
                jumps.push(format!("{d:.3} {name:?}"));
            }
        }
    }
    assert!(jumps.is_empty(), "{}", jumps.join("\n"));
}

/// **A strut at an arc's end is named by the arc as it is drawn**, and which
/// way the loop is drawn moves no name: a circle of three arcs under one of
/// two, no vertex of either facing as one of the other's.
#[test]
fn an_arcs_ends_name_the_struts_there_as_drawn() {
    let (doc, a) = drawn(empty("loft-wrap-arcs"), "Foot", split_circle(3, 0.2));
    let (doc, b) = drawn(doc, "Head", split_circle(2, 0.9));
    let (doc, loft) = insert(doc, lofted(a, b, 4.0, LoftMatch::Wrap));
    let held = every_part_has_a_name(&doc, loft);
    let faces: BTreeSet<_> = (held.iter().flat_map(faces_as)).map(|(_, at)| at).collect();
    // A vertex between two arcs is where one starts, drawn or walked.
    assert_eq!(faces.len(), 5, "{faces:#?}");
    for at in &faces {
        assert!(matches!(at, LoftFacing::ArcStart(_)), "{at:?}");
    }
    // Each name is of the strut at that arc's own start.
    for (name, at) in stands(&doc, loft) {
        if name.kind != editor_core::EntityKind::Vertex {
            continue;
        }
        let Some(RoleSeg::AtFacing(_, LoftFacing::ArcStart(e))) = name.path.last() else {
            continue;
        };
        let editor_core::ProfileEdgeRef::Piece { step, role, .. } = e else {
            panic!("a drawn piece")
        };
        let PieceRole::Piece(k) = role else {
            panic!("a circle's piece")
        };
        let from = if *step == steps(&doc, a)[0] {
            0.2 + std::f64::consts::TAU * f64::from(*k) / 3.0
        } else {
            0.9 + std::f64::consts::PI * f64::from(*k)
        };
        let off = (at[0] - 2.0 * from.cos()).hypot(at[1] - 2.0 * from.sin());
        assert!(
            off < 1e-9,
            "{name:?} stands {off} from where its arc starts"
        );
    }
}

/// **A vertex part way along a straight side names the strut that it
/// gives**, itself and not another of the run. The side's walls are one
/// plane, so one face, `Merged` of the three that the struts part, and each
/// of the three runs between its own two struts.
#[test]
fn vertices_along_a_straight_side_name_their_own_struts() {
    use editor_core::{ProgramStep as S, ProgramTarget as T};
    let to = |x: f64, y: f64| S::LineTo(T::Point([len(x), len(y)]));
    // The bottom side is cut at x = -2 and x = 1.
    let cut = LoopProgram::Chain(vec![
        S::Start([len(-4.0), len(-4.0)]),
        to(-2.0, -4.0),
        S::Tangent,
        S::Line(len(3.0)),
        S::Tangent,
        S::Line(len(3.0)),
        to(4.0, 4.0),
        to(-4.0, 4.0),
        S::LineTo(T::Start),
    ]);
    let (doc, a) = drawn(empty("loft-wrap-run"), "Foot", cut);
    let (doc, b) = drawn(doc, "Head", square(4.0));
    let (doc, loft) = insert(doc, lofted(a, b, 5.0, LoftMatch::Wrap));
    let names = every_part_has_a_name(&doc, loft);
    let drawn = steps(&doc, a);
    // The drawn step whose start a strut's end faces, `None` at a corner.
    let vertex = |end: &PartEnd| match end {
        PartEnd::Facing(_, faces @ LoftFacing::Vertex(_)) => {
            let editor_core::ProfileEdgeRef::Piece { step, .. } = faces.piece() else {
                panic!("a drawn piece")
            };
            Some(drawn.iter().position(|&s| s == step).unwrap())
        }
        _ => None,
    };
    let mut sides = names.iter().filter_map(|name| match name.path.as_slice() {
        [RoleSeg::Merged(of)] if name.kind == editor_core::EntityKind::Face => Some(of),
        _ => None,
    });
    let side = sides.next().expect("the cut side is one face");
    assert!(sides.next().is_none(), "no other side is cut");
    let runs: BTreeSet<_> = side
        .iter()
        .map(|wall| {
            let between = wall.path.iter().find_map(|seg| match seg {
                RoleSeg::Between(from, to) => Some((vertex(from), vertex(to))),
                _ => None,
            });
            between.unwrap_or_else(|| panic!("{wall:?} runs between struts"))
        })
        .collect();
    let want = [(None, Some(3)), (Some(3), Some(5)), (Some(5), None)];
    assert_eq!(side.len(), 3, "{side:?}");
    assert_eq!(runs, want.into_iter().collect());
}

/// **Listing the sections in another order renames nothing**: of two
/// sections with parallel sides, the one made first names what both face,
/// whichever is next to the circle.
#[test]
fn a_wrapped_loft_listed_in_another_order_keeps_its_facings() {
    let (doc, c) = drawn(empty("loft-wrap-order"), "Head", split_circle(3, 0.1));
    let (doc, a) = drawn(doc, "Foot", leant(9.0, 6.0, 0.0));
    let (doc, b) = drawn(doc, "Waist", leant(7.0, 5.0, 0.0));
    let (doc, loft) = insert(doc, three([c, a, b], [5.0, 10.0], LoftMatch::Wrap));
    let ids = section_ids(&doc, loft);
    let before = every_part_has_a_name(&doc, loft);
    let section = |k: usize, of, z| LoftSection {
        id: Some(ids[k]),
        ..up(of, z)
    };
    let turned = doc
        .apply(
            &DocEdit::SetLoftSections {
                node: loft,
                first: c.into(),
                first_id: Some(ids[0]),
                then: vec![section(2, b, 5.0), section(1, a, 10.0)],
                matching: LoftMatch::Wrap,
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let after = every_part_has_a_name(&turned, loft);
    let sided = |names: &BTreeSet<StableName>| -> BTreeSet<_> {
        (names.iter().flat_map(faces_as))
            .filter(|(_, at)| matches!(at, LoftFacing::Side(_)))
            .collect()
    };
    assert_eq!(sided(&before), sided(&after));
    assert_eq!(sided(&before).len(), 4);
    assert!(sided(&before).iter().all(|(s, _)| *s == ids[1]));
}

/// **Two circles under a square stand in a document**: a side of the square
/// faces one point of each circle, so its two struts are one edge between
/// the circles and part above them.
#[test]
fn two_circles_under_a_square_are_named() {
    let (doc, a) = drawn(
        empty("loft-wrap-spout"),
        "Foot",
        LoopProgram::circle(0.0, 0.0, 3.0).unwrap(),
    );
    let (doc, b) = drawn(doc, "Waist", LoopProgram::circle(0.0, 0.0, 2.0).unwrap());
    let (doc, c) = drawn(doc, "Head", leant(9.0, 6.0, 0.0));
    let (doc, loft) = insert(doc, three([a, b, c], [5.0, 10.0], LoftMatch::Wrap));
    every_part_has_a_name(&doc, loft);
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
    let (doc, b) = drawn(doc, "Neck", neck(phase));
    let (doc, loft) = insert(doc, lofted(a, b, 10.0, Match::InOrder));
    (doc, loft, b)
}

fn neck(phase: f64) -> LoopProgram<Formula> {
    LoopProgram::circle_split(0.0, 0.0, 8.0, 4, phase.to_radians()).unwrap()
}

/// `doc` with the circle started `phase` degrees round.
fn rephased(doc: &ProfileDoc, circle: RecipeNodeId, phase: f64) -> ProfileDoc {
    let id = steps(doc, circle)[0];
    let edit = DocEdit::SetProgram {
        node: circle,
        loops: vec![neck(phase).into()],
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
                        key: EntityKey::Edge(e),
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

/// `held` with each piece of an edge under the whole edge's name, and the
/// vertices that part them left out; and how many of those there are, each
/// named after an edge of `held`.
fn unparted(held: &BTreeSet<StableName>) -> (BTreeSet<StableName>, usize) {
    use editor_core::names::Qualifier;
    let mut whole = BTreeSet::new();
    let mut turns = BTreeSet::new();
    for name in held {
        let mut name = name.clone();
        match name.path.last() {
            Some(RoleSeg::Turn(_)) => {
                name.path.pop();
                name.kind = editor_core::EntityKind::Edge;
                turns.insert(name);
                continue;
            }
            Some(RoleSeg::Fragment(Qualifier::Ends(_))) => drop(name.path.pop()),
            _ => {}
        }
        whole.insert(name);
    }
    assert!(turns.is_subset(&whole), "{turns:#?}");
    (whole, turns.len())
}

/// **A strut that ends part way along a side and turns has the name it has
/// whole, and the turn after it.** An oblong under a square, with a strut
/// from the middle of the oblong's first side to the square's second
/// corner, and one from the oblong's second corner to the middle of the
/// side that leaves it: with the square turned ten degrees neither turns,
/// and at eighty both do.
#[test]
fn a_struts_seam_that_turns_keeps_its_name_before_the_turn() {
    let square = |degrees: f64| {
        let r = core::f64::consts::FRAC_1_SQRT_2;
        leant(r, r, degrees.to_radians())
    };
    let (doc, a) = drawn(empty("a-strut-that-turns"), "Base", leant(1.5, 1.0, 0.0));
    let (doc, b) = drawn(doc, "Neck", square(10.0));
    let (p, q) = (steps(&doc, a), steps(&doc, b));
    // Step 0 puts the pen down, and side `k` is drawn by the one after it.
    let corner = |steps: &[StepId], k: usize| LoftStrutEnd::Vertex {
        piece: leg(steps[k + 1]),
    };
    let half = |steps: &[StepId], k: usize| LoftStrutEnd::Along {
        piece: leg(steps[k + 1]),
        fraction: scl(0.5),
    };
    let list = struts(vec![
        [corner(&p, 0), corner(&q, 0)],
        [half(&p, 0), corner(&q, 1)],
        [corner(&p, 1), half(&q, 1)],
        [corner(&p, 2), corner(&q, 2)],
        [corner(&p, 3), corner(&q, 3)],
    ]);
    let (doc, loft) = insert(doc, lofted(a, b, 2.0, list));
    let keep = q.into_iter().map(Some).collect();
    let after = redrawn(&doc, b, square(80.0), keep).doc;
    let (still, turned) = (
        every_part_has_a_name(&doc, loft),
        every_part_has_a_name(&after, loft),
    );
    assert_eq!(unparted(&still), (still.clone(), 0));
    assert_eq!(unparted(&turned), (still, 2));
    let slanted = (turned.iter())
        .filter(|name| {
            matches!(
                name.path.as_slice(),
                [RoleSeg::LoftWall(_), RoleSeg::AtStrut(_), RoleSeg::Turn(_)]
            )
        })
        .count();
    assert_eq!(slanted, 2, "each after the strut it is on");
}

/// **A wrapped loft's turn is named after the side it is on**: three
/// circles, the middle one and the last aside from the first. The names of
/// the seams and the sides are those of the three circles in line, where
/// nothing turns.
#[test]
fn a_wrapped_lofts_turn_comes_after_the_name_its_side_has() {
    let doc = empty("a-wrap-that-turns");
    let circle = || LoopProgram::circle_split(0.0, 0.0, 1.0, 4, 0.0).unwrap();
    let (doc, a) = drawn(doc, "Foot", circle());
    let (doc, b) = drawn(doc, "Waist", circle());
    let (doc, c) = drawn(doc, "Head", circle());
    let (doc, loft) = insert(doc, three([a, b, c], [1.0, 2.0], LoftMatch::Wrap));
    let ids = section_ids(&doc, loft);
    let then = [(b, 1.0), (c, 2.0)].into_iter().zip(&ids[1..]);
    let then = then.map(|((profile, z), &id)| {
        let mut section = up(profile, z);
        section.id = Some(id);
        for along in [Axis3::X, Axis3::Y] {
            let by = len(0.25);
            section.station.push(StationMove::Slide { along, by });
        }
        section
    });
    let edit = DocEdit::SetLoftSections {
        node: loft,
        first: a.into(),
        first_id: Some(ids[0]),
        then: then.collect(),
        matching: LoftMatch::Wrap,
        fresh: Vec::new(),
    };
    let after = step(doc.clone(), edit).0;
    let (still, turned) = (
        every_part_has_a_name(&doc, loft),
        every_part_has_a_name(&after, loft),
    );
    assert_eq!(unparted(&still), (still.clone(), 0));
    assert_eq!(unparted(&turned), (still, 2));
}

/// **A piece's name fails once its seam turns no more, and the whole
/// seam's once it does**, neither standing for the other.
#[test]
fn a_piece_of_a_turned_seam_does_not_become_the_seam() {
    use editor_core::resolve::{Resolution, RunCtx};
    let (still, loft, circle) = rectangle_to_split_circle(-135.0);
    let turned = rephased(&still, circle, -30.0);
    let (a, b) = (names(&still, loft), names(&turned, loft));
    let ev = run(&still, &EvalOptions::default());
    let ctx = RunCtx {
        doc: &still,
        eval: &ev,
    };
    let gone: Vec<_> = b.difference(&a).collect();
    assert_eq!(gone.len(), 12, "four turns and eight pieces");
    for name in gone {
        let read = crate::fixture::resolve_at_mint(ctx, name);
        let Resolution::Failed(failure) = read else {
            panic!("{name:?} resolves to {read:?}")
        };
        if name.kind == editor_core::EntityKind::Edge {
            assert!(!failure.offers.is_empty(), "{name:?} offers the seam");
        }
    }
}

/// **A loft whose seams turn stands at a dual with the plain
/// evaluation's names**, as one whose seams do not turn does: a sensitivity
/// reads its document there.
#[test]
fn a_turned_loft_has_its_plain_names_at_a_dual() {
    use editor_core::NameTable;
    let of = |table: Option<&NameTable>| -> Option<BTreeSet<StableName>> {
        table.map(|table| table.iter().map(|(name, _)| name.clone()).collect())
    };
    let opts = EvalOptions::default();
    let mut off = Vec::new();
    for phase in [-135.0, -30.0] {
        let (doc, loft, _) = rectangle_to_split_circle(phase);
        let plain = of(run(&doc, &opts).table_at(loft));
        assert!(plain.is_some(), "{phase}: the plain evaluation builds");
        let dual: editor_core::Evaluation<geom_core::Dual64> =
            editor_core::test_support::evaluate_bound(
                &doc,
                None,
                &editor_core::CancelToken::new(),
                &opts,
                geom_core::Tol::witness(),
            );
        if of(dual.table_at(loft)) != plain {
            off.push((phase, dual.node_error(loft).map(|e| e.kind.clone())));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}
