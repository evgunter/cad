//! **A loft's points through the document's other doors**: a name that two
//! versions of a loft both hold is one thing in both, and a split, an
//! inline, a list of sections re-pointed and a rewritten station each keep
//! the points as they are written.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::fixture::{self, insert, len, run, run_with_prior, section_ids};
use editor_core::names::{EntityKey, Entry};
use editor_core::{
    Axis3, DocEdit, DocumentId, EvalOptions, Formula, LoftMatch, LoftPoint, LoftPoints,
    LoftSection, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, SectionId,
    StableName, StationMove, ValuePayload,
};
use geom_core::Tol;

type Section = (RecipeNodeId, f64, Option<SectionId>);
type Where = BTreeMap<StableName, BTreeSet<String>>;

fn slide(along: Axis3, by: f64) -> StationMove<Formula> {
    StationMove::Slide { along, by: len(by) }
}

fn at(x: f64, z: f64) -> Option<LoftPoint<Formula>> {
    Some(LoftPoint {
        station: vec![slide(Axis3::X, x), slide(Axis3::Z, z)],
    })
}

fn up(&(profile, z, id): &Section) -> LoftSection<Operand, Formula> {
    LoftSection {
        id,
        profile: profile.into(),
        station: vec![slide(Axis3::Z, z)],
    }
}

fn squares<const N: usize>(halves: [f64; N]) -> (ProfileDoc, [RecipeNodeId; N]) {
    let mut doc = ProfileDoc::empty_derived("loft-point-doors", Tol::witness());
    let drawn = halves.map(|half| {
        let square = LoopProgram::polygon(fixture::square(0.0, 0.0, half)).unwrap();
        let profile = Node::Profile(ProfileProgram {
            on: None,
            loops: vec![square.into()],
            ids: Vec::new(),
        });
        let (next, id) = insert(doc.clone(), profile);
        doc = next;
        id
    });
    (doc, drawn)
}

fn lofted(
    doc: ProfileDoc,
    sections: &[Section],
    points: LoftPoints<Formula>,
    v_degree: i64,
) -> (ProfileDoc, RecipeNodeId) {
    let loft = Node::Loft {
        first: sections[0].0.into(),
        first_id: None,
        then: sections[1..].iter().map(up).collect(),
        points,
        matching: LoftMatch::InOrder,
        v_degree: Formula::count(v_degree),
    };
    insert(doc, loft)
}

fn rewritten(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    sections: &[Section],
    points: LoftPoints<Formula>,
    matching: LoftMatch<Formula>,
) -> ProfileDoc {
    let edit = DocEdit::SetLoftSections {
        node,
        first: sections[0].0.into(),
        first_id: sections[0].2,
        then: sections[1..].iter().map(up).collect(),
        points,
        matching,
        fresh: Vec::new(),
    };
    doc.apply(&edit, Tol::witness()).unwrap().doc
}

/// The vertices of what each name of `loft` is of, by where they are;
/// `None` where the loft does not build.
fn wheres(doc: &ProfileDoc, loft: RecipeNodeId) -> Option<Where> {
    let ev = run(doc, &EvalOptions::default());
    let ValuePayload::Body(body) = &ev.value(loft)?.payload else {
        panic!("a loft is a body");
    };
    let body = body.body();
    let place = |v| {
        let p = topo::readback::vertex_point(body, v).unwrap();
        let round = |x: f64| (x * 1e6).round() / 1e6 + 0.0;
        format!("{:?}", [p.x, p.y, p.z].map(round))
    };
    let of = |entry: &Entry| match entry {
        Entry::Tied(_) => panic!("a tie"),
        Entry::Unique(cell) => match cell.key {
            EntityKey::Body => BTreeSet::new(),
            EntityKey::Vertex(v) => [place(v)].into(),
            EntityKey::Edge(e) => {
                let (from, to) = body.edge_vertices(e).unwrap();
                [place(from), place(to)].into()
            }
            EntityKey::Face(f) => fixture::face_vertices(body, f)
                .into_iter()
                .map(place)
                .collect(),
        },
    };
    let table = ev.table_at(loft)?;
    Some(
        table
            .iter()
            .map(|(name, e)| (name.clone(), of(e)))
            .collect(),
    )
}

/// **A name that two versions of a loft both hold is one thing in both**,
/// whichever outlines, points and match each has: over eleven of them, at
/// v-degree 1 and 2, no kept name is of other vertices.
///
/// *Red if* a wall or a seam on to a point is named as one that stops at an
/// outline, or a point by anything that the other end moves.
#[test]
fn a_name_kept_over_an_edit_of_the_ends_is_the_same_thing() {
    let (doc, [a, b, c]) = squares([1.0, 0.6, 0.3]);
    let sections = [(a, 0.0, None), (b, 1.0, None), (c, 2.0, None)];
    for v_degree in [1, 2] {
        let none = LoftPoints::default();
        let (doc, loft) = lofted(doc.clone(), &sections, none, v_degree);
        let ids = section_ids(&doc, loft);
        let [a, b, c] = [0, 1, 2].map(|k| (sections[k].0, sections[k].1, Some(ids[k])));
        let ends = |start, end| LoftPoints {
            start: if start { at(0.0, -1.0) } else { None },
            end: if end { at(0.2, 3.0) } else { None },
        };
        let (order, wrap) = (LoftMatch::InOrder, LoftMatch::Wrap);
        let versions = [
            (vec![a, b, c], ends(false, false), order.clone()),
            (vec![a, b, c], ends(false, true), order.clone()),
            (vec![a, b, c], ends(true, false), order.clone()),
            (vec![a, b, c], ends(true, true), order.clone()),
            (vec![a, b], ends(true, true), order.clone()),
            (vec![a, b], ends(false, true), order.clone()),
            (vec![a, b], ends(false, true), wrap.clone()),
            (vec![a, c], ends(false, true), order.clone()),
            (vec![a], ends(false, true), order.clone()),
            (vec![a], ends(true, true), order),
            (vec![a], ends(false, true), wrap),
        ];
        let built: Vec<_> = (versions.into_iter())
            .filter_map(|(on, ends, matching)| {
                wheres(&rewritten(&doc, loft, &on, ends, matching), loft)
            })
            .collect();
        assert!(built.len() >= 7, "{} build", built.len());
        for one in &built {
            for other in &built {
                for (name, place) in one {
                    let there = other.get(name).unwrap_or(place);
                    assert_eq!(place, there, "v-degree {v_degree}: {name:?}");
                }
            }
        }
    }
}

/// **A split, an inline and `SetMembers` keep both points.**
///
/// *Red if* a door that carries a loft into another document, or re-points
/// its outlines, leaves its points behind.
#[test]
fn the_doors_that_carry_a_loft_keep_its_points() {
    let tol = Tol::witness();
    let (doc, [a, b, c]) = squares([1.0, 0.6, 0.3]);
    let ends = LoftPoints {
        start: at(0.0, -1.0),
        end: at(0.2, 3.0),
    };
    let (doc, loft) = lofted(doc, &[(a, 0.0, None), (b, 1.0, None)], ends, 1);
    let want = [[0.0, 0.0, -1.0], [0.2, 0.0, 3.0]].map(Some);
    let holds = |doc: &ProfileDoc, loft, what: &str| {
        let got =
            editor_core::eval::loft_end_points(doc, loft).map(|at| at.map(|p| [p.x, p.y, p.z]));
        assert_eq!(got, want, "{what}");
        assert!(wheres(doc, loft).is_some(), "{what}: it builds");
    };
    holds(&doc, loft, "as inserted");

    let edit = DocEdit::SetMembers {
        node: loft,
        members: editor_core::Bodies::spelled(vec![a.into(), c.into()]),
    };
    holds(&doc.apply(&edit, tol).unwrap().doc, loft, "SetMembers");

    let (doc, _) = fixture::place(doc, loft);
    let cut = [a, b, loft].into();
    let out = fixture::split_world(&doc, &cut, DocumentId::derive("cut"), tol, None).unwrap();
    holds(&out.part, out.node_map[&loft], "a split");

    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(fixture::assemble_world_copies(doc), tol);
    let host = ProfileDoc::empty(DocumentId::derive("host"), tol);
    let (host, instance) = insert(host, fixture::mated_instance(part));
    let resolver: Arc<dyn editor_core::PartResolver> = Arc::new(store);
    let out = editor_core::inline(&host, instance, &resolver, tol).unwrap();
    holds(&out.doc, out.node_map[&loft], "an inline");
}

/// **A point's moves are part of what a loft is built from**: the same
/// numbers along other axes is another loft, in a run that has the first to
/// reuse. A spin after a slide moves the point too.
///
/// *Red if* the content key reads a point's numbers and not its moves.
#[test]
fn a_point_moved_along_another_axis_is_worked_out_again() {
    let (doc, [a]) = squares([1.0]);
    let ends = |end| LoftPoints { start: None, end };
    let (doc, loft) = lofted(doc, &[(a, 0.0, None)], ends(at(0.5, 2.0)), 1);
    let Some(Node::Loft { points, .. }) = doc.node(loft) else {
        panic!("a loft");
    };
    let mut along = [Axis3::Y, Axis3::Z].into_iter();
    let mut turned = points.stated(&mut |slot, &var| Formula::var(var, slot.expr_dimension()));
    for step in &mut turned.end.as_mut().unwrap().station {
        if let StationMove::Slide { along: axis, .. } = step {
            *axis = along.next().unwrap();
        }
    }
    let first = [(a, 0.0, Some(section_ids(&doc, loft)[0]))];
    let moved = rewritten(&doc, loft, &first, turned, LoftMatch::InOrder);
    let prior = run(&doc, &EvalOptions::default());
    let ev = run_with_prior(&moved, &prior);
    let apex = editor_core::all_vertices(&ev, loft)
        .into_iter()
        .map(|v| editor_core::vertex_position(&ev, loft, &v).unwrap())
        .find(|p| p.z > 1.0)
        .expect("the point");
    assert_eq!([apex.x, apex.y, apex.z], [0.0, 0.5, 2.0]);
}
