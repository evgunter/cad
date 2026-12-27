//! **A part cut by an assembly is named for the boxes that cut it where they
//! did**, as it is when the boxes are listed. Two towers of one part, and two
//! boxes that touch between them: each tower's top is named for the box over
//! it, and a fillet on it lives through an edit of the other box. Where the
//! boxes touch so near a tower's wall that whether the next one reaches over it
//! is in band, the cut is refused, assembled or listed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{against, axes_at, desc, insert, len, table};
use editor_core::test_support::evaluate;
use editor_core::{
    BodyRead, BooleanValue, CancelToken, DocEdit, EvalOptions, Evaluation, LoopEntry, LoopProgram,
    Node, Operand, ProfileDoc, RecipeNodeId, StableName, ValuePayload,
    names::{EntityKey, Entry},
};
use geom_core::Tol;

type Outline = Vec<(f64, f64)>;

/// Where the boxes touch, between the towers.
const SEAT: f64 = 2.5;

struct Towers {
    doc: ProfileDoc,
    /// The boxes over the left tower and the right.
    boxes: [RecipeNodeId; 2],
    /// The right box's outline.
    right: RecipeNodeId,
    cut: RecipeNodeId,
}

fn extrude(doc: ProfileDoc, outline: Outline, by: f64) -> (ProfileDoc, [RecipeNodeId; 2]) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![outline])));
    let node = Node::Extrude {
        profile: profile.into(),
        distance: len(by),
        slide: editor_core::straight(),
    };
    let (doc, body) = insert(doc, node);
    (doc, [profile, body])
}

/// The box over y `from` to `to`, from height `bottom` up.
fn over(from: f64, to: f64, bottom: f64) -> Outline {
    vec![(from, bottom), (to, bottom), (to, 3.0), (from, 3.0)]
}

/// The towers less the two boxes, which touch at `seat`: the right one first
/// where `swapped`, as an assembly or as a list.
fn towers(seat: f64, assembled: bool, swapped: bool) -> Towers {
    let part = vec![
        (0.0, 0.0),
        (5.0, 0.0),
        (5.0, 1.5),
        (3.0, 1.5),
        (3.0, 0.5),
        (2.0, 0.5),
        (2.0, 1.5),
        (0.0, 1.5),
    ];
    let doc = ProfileDoc::empty_derived("towers", Tol::witness());
    let (doc, [_, part]) = extrude(doc, part, 2.0);
    let (doc, [_, left]) = extrude(doc, over(-1.0, seat, 1.0), 4.0);
    let (doc, [right, other]) = extrude(doc, over(seat, 6.0, 1.0), 4.0);
    let ahead = axes_at([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, left) = against(doc, part, left, &ahead);
    let (doc, other) = against(doc, part, other, &ahead);
    let boxes = [left, other];
    let mut listed = boxes;
    if swapped {
        listed.reverse();
    }
    let members = editor_core::Bodies::spelled(
        listed
            .map(|n| BodyRead::plain(Operand::output(n, 0)))
            .into(),
    );
    let (doc, tool) = if assembled {
        let (doc, all) = insert(doc, Node::Assemble { members });
        (doc, all.into())
    } else {
        (doc, members)
    };
    let from = part.into();
    let (doc, cut) = insert(doc, Node::Subtract { from, tool });
    Towers {
        doc,
        boxes,
        right,
        cut,
    }
}

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    let options = EvalOptions::default();
    evaluate::<f64>(doc, None, &CancelToken::new(), &options, Tol::witness())
}

fn body(run: &Evaluation<f64>, node: RecipeNodeId) -> &topo::Body<f64> {
    let value = run
        .value(node)
        .unwrap_or_else(|| panic!("the node builds: {:?}", run.node_error(node)));
    match &value.payload {
        ValuePayload::Boolean(BooleanValue::Body { body, .. }) => body.body(),
        ValuePayload::Body(body) => body.body(),
        other => panic!("a body, not {other:?}"),
    }
}

/// The one name of `node`'s entity at height 1 whose vertices' y are all in
/// `y`: the tower's top for its whole span, an edge for a point of it.
fn at_the_trim(run: &Evaluation<f64>, node: RecipeNodeId, y: (f64, f64), face: bool) -> StableName {
    let body = body(run, node);
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let inside = |v| {
        let p = point(v);
        (p.y - 1.0).abs() < 1e-9 && p.x > y.0 - 1e-9 && p.x < y.1 + 1e-9
    };
    let mut found = table(run, node).iter().filter_map(|(name, entry)| {
        let Entry::Unique(held) = entry else {
            return None;
        };
        let here = match held.key {
            EntityKey::Face(f) if face => {
                let outer = body.get_face(f)?.outer;
                body.loop_vertices(outer)?.into_iter().all(inside)
            }
            EntityKey::Edge(e) if !face => {
                let (v, w) = body.edge_vertices(e)?;
                inside(v) && inside(w)
            }
            _ => false,
        };
        here.then(|| name.clone())
    });
    let name = found.next().expect("one is there");
    assert!(found.next().is_none(), "one alone is there");
    name
}

/// Which of the boxes `name` cites: a face of it by name.
fn cites(run: &Evaluation<f64>, boxes: [RecipeNodeId; 2], name: &StableName) -> [bool; 2] {
    let said = format!("{name:?}");
    boxes.map(|node| {
        let mut names = table(run, node).iter().map(|(name, _)| format!("{name:?}"));
        names.any(|of_box| said.contains(&of_box))
    })
}

/// **Each tower's top cites the box over it and not the next**, with the boxes
/// assembled in either order.
#[test]
fn a_towers_top_cites_the_box_over_it_alone() {
    each_top_cites_its_box(true);
}

/// The same with the boxes listed.
#[test]
fn a_towers_top_cites_the_box_over_it_alone_from_a_list() {
    each_top_cites_its_box(false);
}

fn each_top_cites_its_box(assembled: bool) {
    for swapped in [false, true] {
        let made = towers(SEAT, assembled, swapped);
        let run = run(&made.doc);
        for (y, over) in [((0.0, 2.0), [true, false]), ((3.0, 5.0), [false, true])] {
            let top = at_the_trim(&run, made.cut, y, true);
            let cited = cites(&run, made.boxes, &top);
            assert_eq!(cited, over, "swapped {swapped}, over {y:?}: {top:?}");
        }
    }
}

/// **A fillet on one tower lives through an edit of the box over the other**:
/// the right box's underside is raised, and the left tower's outer edge keeps
/// its name.
#[test]
fn a_fillet_on_one_tower_lives_through_an_edit_of_the_other_box() {
    let made = towers(SEAT, true, false);
    let edge = at_the_trim(&run(&made.doc), made.cut, (0.0, 0.0), false);
    let selection = Operand::select(made.cut, vec![edge]);
    let fillet = Node::Fillet {
        radius: len(0.1),
        selection,
    };
    let (doc, fillet) = insert(made.doc, fillet);
    let Some(Node::Profile(program)) = doc.node(made.right) else {
        panic!("the box's outline")
    };
    let ids = program.ids.iter();
    let ids = ids.map(|l| l.iter().map(|&i| Some(i)).collect()).collect();
    let edit = DocEdit::SetProgram {
        node: made.right,
        loops: vec![LoopEntry::Drawn(
            LoopProgram::polygon(over(SEAT, 6.0, 1.1)).unwrap(),
        )],
        ids,
        fresh: vec![],
    };
    let doc = doc.apply(&edit, Tol::witness()).unwrap().doc;
    let _ = body(&run(&doc), fillet);
}

/// **A seat within the band of a tower's wall refuses, and one clear of the band
/// or on the wall names.** The boxes touch at the left tower's wall, y = 2, and
/// at eleven ε to either side of it, each past the escalation edge at ten: short
/// of the wall, both boxes reach over the tower. At three ε to either side it is
/// undecided whether the right box does, and a name that cites it or leaves it
/// out would be a guess.
#[test]
fn a_seat_in_the_band_of_a_towers_wall_refuses_and_one_clear_of_it_names() {
    let eps = Tol::witness().eps();
    for assembled in [true, false] {
        for (off, left) in [
            (0.0, [true, false]),
            (11.0, [true, false]),
            (-11.0, [true, true]),
        ] {
            let made = towers(2.0 + off * eps, assembled, false);
            let run = run(&made.doc);
            for (y, over) in [((0.0, 2.0), left), ((3.0, 5.0), [false, true])] {
                let top = at_the_trim(&run, made.cut, y, true);
                let cited = cites(&run, made.boxes, &top);
                assert_eq!(
                    cited, over,
                    "assembled {assembled}, {off} ε, {y:?}: {top:?}"
                );
            }
        }
        for off in [3.0, -3.0] {
            let made = towers(2.0 + off * eps, assembled, false);
            let run = run(&made.doc);
            let refused = run
                .node_error(made.cut)
                .unwrap_or_else(|| panic!("assembled {assembled}, {off} ε: it builds"));
            let said = refused.kind.to_string();
            assert_eq!(test_utils::refusal::recourse_markers(&said), 1, "{said}");
            let words = said.split_whitespace().count();
            println!("WORDS {words}: {said}");
            assert!(
                words <= test_utils::refusal::BUDGET,
                "{words} words: {said}"
            );
            for never in [geom_core::NOT_YET_ENDING, "no naming rule"] {
                assert!(!said.contains(never), "{said}");
            }
        }
    }
}
