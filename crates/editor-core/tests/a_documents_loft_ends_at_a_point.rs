//! **A document's loft ends at a point** (`crates/sweep/README.md`, "How a
//! loft ends"): the point stands at a station of its own, its vertex is
//! named by its end of the loft, as a cap is, and an edit from an outline to
//! a point and back takes the cap's names away and brings them back.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture::{self, in_space, insert, len, run, section_ids, step};
use editor_core::{
    Axis3, CapEnd, DocEdit, EditError, EntityKind, EvalOptions, Formula, LoftFault, LoftMatch,
    LoftPoint, LoftPoints, LoftSection, LoopProgram, MeasurePrimitive, NameRef, Node,
    NodeErrorKind, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, ResolveError, RoleSeg,
    SlotId, StableName, StationMove, ValuePayload,
};
use geom_core::Tol;

fn slide(along: Axis3, by: f64) -> StationMove<Formula> {
    StationMove::Slide { along, by: len(by) }
}

fn at(x: f64, y: f64, z: f64) -> LoftPoint<Formula> {
    LoftPoint {
        station: vec![slide(Axis3::X, x), slide(Axis3::Y, y), slide(Axis3::Z, z)],
    }
}

fn to(end: LoftPoint<Formula>) -> LoftPoints<Formula> {
    LoftPoints {
        start: None,
        end: Some(end),
    }
}

fn up(profile: RecipeNodeId, z: f64) -> LoftSection<Operand, Formula> {
    LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![slide(Axis3::Z, z)],
    }
}

fn square(half: f64) -> LoopProgram<Formula> {
    LoopProgram::polygon(fixture::square(0.0, 0.0, half)).unwrap()
}

fn drawn(doc: ProfileDoc, loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops: vec![loop_.into()],
            ids: Vec::new(),
        }),
    )
}

fn loft(
    first: RecipeNodeId,
    then: Vec<LoftSection<Operand, Formula>>,
    points: LoftPoints<Formula>,
    v_degree: i64,
) -> editor_core::AuthoredNode {
    Node::Loft {
        first: first.into(),
        first_id: None,
        then,
        points,
        matching: LoftMatch::InOrder,
        v_degree: Formula::count(v_degree),
    }
}

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("loft-point", Tol::witness())
}

fn names(doc: &ProfileDoc, loft: RecipeNodeId) -> BTreeSet<StableName> {
    let ev = run(doc, &EvalOptions::default());
    let table = ev
        .table_at(loft)
        .unwrap_or_else(|| panic!("the loft evaluates: {:?}", ev.node_error(loft)));
    table.iter().map(|(name, _)| name.clone()).collect()
}

/// The volume of `loft`'s body, with its quadrature pad.
fn volume(doc: &ProfileDoc, loft: RecipeNodeId) -> (f64, f64) {
    let tol = Tol::witness();
    let ev = run(doc, &EvalOptions::default());
    let body = match ev.value(loft).map(|value| &value.payload) {
        Some(ValuePayload::Body(body)) => in_space(body),
        _ => panic!("the loft builds: {:?}", ev.node_error(loft)),
    };
    let body = topo::test_support::finished("a loft", body, tol);
    let at = topo::test_support::pinned_resolution(tol);
    let m = topo::mass_properties(&body, tol, at).unwrap().enclosure;
    (m.volume, m.volume_pad)
}

fn holds(doc: &ProfileDoc, loft: RecipeNodeId, want: f64, what: &str) {
    let (got, pad) = volume(doc, loft);
    assert!(
        (got - want).abs() <= pad + 1e-9 * want,
        "{what}: volume {got} ± {pad}, a third of base times height is {want}"
    );
}

fn alone(loft: RecipeNodeId, kind: EntityKind, seg: RoleSeg) -> StableName {
    StableName {
        kind,
        node: loft,
        path: vec![seg],
    }
}

/// The names of `all` that say `seg` anywhere in their own path.
fn saying<'a>(all: &'a BTreeSet<StableName>, seg: &RoleSeg) -> Vec<&'a StableName> {
    all.iter().filter(|name| name.path.contains(seg)).collect()
}

/// `loft`'s sections as they are, with their ids, and `points`.
fn ending(
    doc: &ProfileDoc,
    loft: RecipeNodeId,
    (first, then): (RecipeNodeId, Vec<LoftSection<Operand, Formula>>),
    points: LoftPoints<Formula>,
) -> Result<ProfileDoc, EditError> {
    let ids = section_ids(doc, loft);
    doc.apply(
        &DocEdit::SetLoftSections {
            node: loft,
            first: first.into(),
            first_id: Some(ids[0]),
            then: (then.into_iter().zip(&ids[1..]))
                .map(|(section, &id)| LoftSection {
                    id: Some(id),
                    ..section
                })
                .collect(),
            points,
            matching: LoftMatch::InOrder,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .map(|applied| applied.doc)
}

/// **A square and a circle loft to a point, over them and off them**, a
/// third of base times height, before the outline or after it; a value typed
/// at the point's slot moves it.
#[test]
fn an_outline_lofts_to_a_point() {
    let circle = LoopProgram::circle(0.0, 0.0, 1.0).unwrap();
    for (what, outline, area) in [
        ("a square", square(1.0), 4.0),
        ("a circle", circle, core::f64::consts::PI),
    ] {
        let (doc, a) = drawn(empty(), outline);
        for (x, y) in [(0.0, 0.0), (2.5, 0.5)] {
            let (built, node) = insert(doc.clone(), loft(a, vec![], to(at(x, y, 3.0)), 1));
            holds(&built, node, area, what);
            let down = LoftPoints {
                start: Some(at(x, y, -3.0)),
                end: None,
            };
            let (built, node) = insert(doc.clone(), loft(a, vec![], down, 1));
            holds(&built, node, area, what);
            let slot = SlotId::PointSlide {
                end: CapEnd::Start,
                step: 2,
            };
            assert_eq!(
                built.node(node).unwrap().slot_label(slot),
                "start point height"
            );
            let (moved, _) = step(
                built,
                DocEdit::SetParam {
                    node,
                    slot,
                    value: len(-1.5).into(),
                    fresh: Vec::new(),
                },
            );
            holds(&moved, node, area / 2.0, what);
        }
    }
}

/// **The point's vertex is named by its end**, and so is what of a wall or a
/// seam goes on to it: a loft to a point both ways names its two walls on
/// each side apart, though one section draws them, at v-degree 1 and at 2.
#[test]
fn a_point_is_named_by_its_end_of_the_loft() {
    let (doc, a) = drawn(empty(), square(1.0));
    let both = LoftPoints {
        start: Some(at(0.0, 0.0, -1.0)),
        end: Some(at(0.0, 0.0, 2.0)),
    };
    let (ruled, node) = insert(doc.clone(), loft(a, vec![], both.clone(), 1));
    let all = names(&ruled, node);
    for end in [CapEnd::Start, CapEnd::End] {
        let point = RoleSeg::LoftPoint(end);
        assert!(all.contains(&alone(node, EntityKind::Vertex, point.clone())));
        assert!(!all.contains(&alone(node, EntityKind::Face, RoleSeg::Cap(end))));
        let of = |kind| {
            let on = saying(&all, &point);
            on.into_iter().filter(|name| name.kind == kind).count()
        };
        let counts = [EntityKind::Face, EntityKind::Edge, EntityKind::Vertex].map(of);
        assert_eq!(counts, [4, 4, 1], "{end:?}");
    }
    // The body, 2 points, 8 walls, 8 seams, and the ring's 4 and 4.
    assert_eq!(all.len(), 27, "{all:#?}");

    let (curved, node) = insert(doc, loft(a, vec![], both, 2));
    let all = names(&curved, node);
    let wall = |name: &&StableName| {
        let ends = [CapEnd::Start, CapEnd::End].map(RoleSeg::LoftPoint);
        matches!(name.path.as_slice(), [RoleSeg::LoftWall(_), s, e] if [s, e] == [&ends[0], &ends[1]])
    };
    assert_eq!(all.iter().filter(wall).count(), 4, "{all:#?}");
}

/// **From an outline to a point and back.** The point takes the cap, its
/// rims and its vertices away, and nothing takes their place: a
/// measurement up to the cap refuses as a reference that is lost. The other
/// cap keeps its name. Back at the outline every name is what it was.
#[test]
fn an_outline_turned_to_a_point_and_back() {
    let (doc, a) = drawn(empty(), square(1.0));
    let (doc, b) = drawn(doc, square(0.8));
    let sections = || (a, vec![up(b, 2.0)]);
    let (doc, node) = insert(doc, loft(a, vec![up(b, 2.0)], LoftPoints::default(), 1));
    let before = names(&doc, node);
    let rim = before
        .iter()
        .find(|name| matches!(name.path.as_slice(), [RoleSeg::RimEdge(CapEnd::End, _)]))
        .expect("a rim of the end cap");
    let cap = |end| alone(node, EntityKind::Face, RoleSeg::Cap(end));
    let held = |end| Operand::select(Operand::output(node, 0), vec![cap(end)]);
    let (doc, height) = insert(
        doc,
        Node::measure(&MeasurePrimitive::Distance {
            a: held(CapEnd::Start),
            b: held(CapEnd::End),
        }),
    );
    let said = |doc: &ProfileDoc| {
        let ev = run(doc, &EvalOptions::default());
        ev.node_error(height).map(|error| {
            let text = error.spoken(doc, &ev).to_string();
            (error.kind.clone(), text)
        })
    };
    assert!(said(&doc).is_none(), "{:?}", said(&doc));

    let pointed = ending(&doc, node, sections(), to(at(0.0, 0.0, 3.0))).unwrap();
    let after = names(&pointed, node);
    assert!(before.contains(&cap(CapEnd::End)) && !after.contains(&cap(CapEnd::End)));
    assert!(after.contains(&cap(CapEnd::Start)));
    assert!(!after.contains(rim));
    let end = RoleSeg::LoftPoint(CapEnd::End);
    assert!(after.contains(&alone(node, EntityKind::Vertex, end.clone())));
    // The slab between the two outlines keeps its walls and seams.
    let slab: Vec<_> = (before.iter())
        .filter(|name| {
            matches!(
                name.path.as_slice(),
                [RoleSeg::LoftWall(_) | RoleSeg::LoftSeam(_)]
            )
        })
        .collect();
    assert_eq!(slab.len(), 8);
    assert!(slab.iter().all(|&name| after.contains(name)));

    let (kind, text) = said(&pointed).expect("the cap is gone");
    assert!(
        matches!(&kind, NodeErrorKind::SelectResolve { error, .. }
            if matches!(&**error, ResolveError::Vanished { name, .. } if *name == cap(CapEnd::End))),
        "{kind:?}"
    );
    assert!(text.contains("reference 1 no longer resolves"), "{text}");

    let back = ending(&pointed, node, sections(), LoftPoints::default()).unwrap();
    assert_eq!(names(&back, node), before);
    assert!(said(&back).is_none(), "{:?}", said(&back));
}

/// **A point is said as the author reads it.**
#[test]
fn a_walls_name_says_the_point_it_goes_on_to() {
    let (doc, a) = drawn(empty(), square(1.0));
    let (doc, node) = insert(doc, loft(a, vec![], to(at(0.0, 0.0, 2.0)), 1));
    let all = names(&doc, node);
    let end = RoleSeg::LoftPoint(CapEnd::End);
    let said = |name: &StableName| editor_core::leaf_role(name).to_string();
    for name in saying(&all, &end) {
        let text = said(name);
        let want = match name.kind {
            EntityKind::Vertex => "the loft's end point of ",
            _ => ", to the loft's end point",
        };
        assert!(text.contains(want), "{text}");
    }
    // A name of a name holds it as any other.
    let held = NameRef::new(alone(node, EntityKind::Vertex, end));
    assert_eq!(held.name().path.len(), 1);
}

/// **Both doors hold a loft with a point to its shape**: one section and no
/// point refuses, and so does a point with no station. A file holds the
/// points, and one written before there were any loads with none.
#[test]
fn the_doors_hold_a_point_to_its_shape() {
    let (doc, a) = drawn(empty(), square(1.0));
    let fault = |node| match fixture::insert_refused(&doc, node) {
        EditError::LoftShape { fault, .. } => fault,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        fault(loft(a, vec![], LoftPoints::default(), 1)),
        LoftFault::TooFewSections { have: 1 }
    );
    let nowhere = LoftPoint { station: vec![] };
    assert_eq!(
        fault(loft(a, vec![], to(nowhere), 1)),
        LoftFault::PointStation { end: CapEnd::End }
    );

    let tol = Tol::witness();
    let (built, node) = insert(doc.clone(), loft(a, vec![], to(at(0.0, 0.0, 2.0)), 1));
    let text = editor_core::save(&built, tol).unwrap();
    let back = editor_core::load(&text, tol).unwrap();
    assert_eq!(back.node(node), built.node(node));
    assert_eq!(names(&back, node), names(&built, node));

    let (doc, b) = drawn(doc, square(0.5));
    let (capped, node) = insert(doc, loft(a, vec![up(b, 1.0)], LoftPoints::default(), 1));
    let text = editor_core::save(&capped, tol).unwrap();
    assert!(
        !text.contains("points"),
        "a loft with no point says nothing"
    );
    let back = editor_core::load(&text, tol).unwrap();
    assert_eq!(back.node(node), capped.node(node));
}

/// **What a value makes of a point is the evaluation's to refuse**, in words
/// that say where it can go: in its outline's plane, on the wrong side of
/// it, and under a degree past its sections and points.
#[test]
fn a_point_that_does_not_loft_says_what_to_do() {
    let (doc, a) = drawn(empty(), square(1.0));
    for (z, degree, wants) in [
        (0.0, 1, "in front of"),
        (-2.0, 1, "make it the loft's start point"),
    ] {
        let (doc, node) = insert(doc.clone(), loft(a, vec![], to(at(1.0, 0.0, z)), degree));
        let ev = run(&doc, &EvalOptions::default());
        let error = ev.node_error(node).expect("it refuses");
        let text = error.spoken(&doc, &ev).to_string();
        assert!(matches!(error.kind, NodeErrorKind::Loft(_)), "{text}");
        assert!(text.contains(wants), "{text}");
    }
    let (doc, node) = insert(doc, loft(a, vec![], to(at(0.0, 0.0, 1.0)), 2));
    let ev = run(&doc, &EvalOptions::default());
    let kind = &ev.node_error(node).expect("it refuses").kind;
    assert!(
        matches!(kind, NodeErrorKind::CountOutOfRange { admits, .. } if *admits == (1..=1)),
        "{kind:?}"
    );
}
