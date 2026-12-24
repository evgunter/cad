//! **What each tool of the Combine menu offers, its press does**
//! (`crates/viewer/README.md`: controls that cannot be used are disabled,
//! and say why): over one document holding
//! a body of each kind that a person can pick, every offer a tool makes
//! lands, and every pick the door would refuse is told at the pick.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{Doc, Operand, RecipeNodeId, TargetAxis};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use pncad::topo::BooleanOp;
use viewer::combine::{
    BooleanTool, MirrorTool, PartTool, PatternOutputChoice, PatternTool, SplitTool,
};
use viewer::session::{
    BooleanSpec, DocSession, FaceSelection, PatternDirection, PatternRuleSpec, Relation, SessionOp,
};

const BOX: [f64; 3] = [0.02, 0.02, 0.01];

/// One document with a body of each kind that a pick can land on, each
/// construction in its own space.
struct Zoo {
    session: DocSession,
    /// Each body as it is picked: its node, and which of its bodies.
    bodies: Vec<(&'static str, RecipeNodeId, Option<u32>)>,
    /// The end cap of each body named, picked on it.
    faces: Vec<(&'static str, FaceSelection)>,
}

fn cap(node: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![RoleSeg::Cap(end)],
    }
}

/// A copy of `body` where it stands.
fn copy(session: &mut DocSession, body: RecipeNodeId, name: &'static str) -> RecipeNodeId {
    let op = common::place_named(session.committed_doc(), body, name);
    let made = common::placed_by(session, op);
    session.pump();
    made
}

/// Two copies of `body`, the second held on the first by its own mate.
fn held_copy(
    session: &mut DocSession,
    body: RecipeNodeId,
    name: &'static str,
) -> [RecipeNodeId; 2] {
    let copies = [(); 2].map(|()| copy(session, body, name));
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copies[1],
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(body), vec![cap(body, CapEnd::Start)]),
                Operand::select(Operand::Node(copies[0]), vec![cap(body, CapEnd::End)]),
            )),
            values: Vec::new(),
        },
    );
    copies
}

fn zoo(tol: Tol) -> Zoo {
    let mut session = common::inline_without_door(Doc::empty_derived("combine-offers", tol), tol);
    let s = &mut session;
    let make = common::session_insert;
    let row = |s: &mut DocSession, input: RecipeNodeId| {
        make(
            s,
            SessionOp::AddPattern {
                input: input.into(),
                count: 2,
                rule: PatternRuleSpec::Linear {
                    direction: PatternDirection::Axis(TargetAxis::X),
                    spacing: common::len(0.03),
                },
            },
        )
    };
    let free = common::xy_box_in(s, BOX);
    let other = common::xy_box_in(s, BOX);
    let mated = common::xy_box_in(s, BOX);
    let [_, held] = held_copy(s, mated, "mated");
    let repeated = common::xy_box_in(s, BOX);
    let family = row(s, repeated);
    s.pump();
    let shell = |s: &mut DocSession, target, wall| {
        make(
            s,
            SessionOp::AddShell {
                target,
                thickness: common::len(wall),
                open: Vec::new(),
            },
        )
    };
    let hollow = shell(s, free, 0.001);
    // A wall thicker than its body: the document holds it, and it has no
    // value.
    let thin = common::xy_box_in(s, BOX);
    let failed = shell(s, thin, 0.5);
    let cut = common::xy_box_in(s, BOX);
    let plane = common::cut_across(s, cut, 0.004);
    let split = make(
        s,
        SessionOp::AddSplit {
            target: cut.into(),
            plane,
        },
    );
    // Two bodies the product shows, through one `⊔`.
    let (one, two) = (common::xy_box_in(s, BOX), common::xy_box_in(s, BOX));
    for node in [one, two] {
        let out = s.perform(SessionOp::AddToProduct { node, body: None });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        s.pump();
    }
    let shown = common::product_assemble(s);
    let shown_one = common::copy_of(s.committed_doc(), one);
    s.pump();
    let faces = vec![
        ("its own face", free),
        ("other's face", other),
        ("the held copy's face", held),
        ("a member's face", family),
    ]
    .into_iter()
    .map(|(name, on)| {
        let of = match name {
            "the held copy's face" => mated,
            "a member's face" => repeated,
            _ => on,
        };
        (
            name,
            FaceSelection {
                name: cap(of, CapEnd::End),
                node: on,
                body: 0,
            },
        )
    })
    .collect();
    let bodies = vec![
        ("free", free, None),
        ("held", held, None),
        ("family", family, None),
        ("member", family, Some(1)),
        ("shell of free", hollow, None),
        ("failed", failed, None),
        ("half", split, Some(0)),
        ("the product's \u{2294}", shown, None),
        ("in the product", shown_one, None),
    ];
    Zoo {
        session,
        bodies,
        faces,
    }
}

/// **What a tool offers over `session`, against the door**: an offer
/// lands, and one undo takes it back; what is withheld is what the door
/// refuses the press with, in the door's own words, `door` being the op
/// where the tool holds one that the door can be asked. Answers whether it
/// was offered.
fn as_the_door_answers(
    session: &mut DocSession,
    what: &str,
    offered: Result<SessionOp, String>,
    door: Option<SessionOp>,
) -> bool {
    match offered {
        Ok(op) => {
            let every = |session: &DocSession| {
                common::times_in_the_product(session.committed_doc(), |_| true)
            };
            let before = every(session);
            let out = session.perform(op);
            assert!(
                out.refusal.is_none(),
                "{what} is offered and refused: {}",
                out.refusal.expect("refused")
            );
            let after = every(session);
            let lost = before.keys().any(|body| !after.contains_key(body));
            let made = out.made.is_some_and(|made| after.contains_key(&(made, 0)));
            assert!(
                !lost || made,
                "{what}: the product loses a body for no result"
            );
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            true
        }
        Err(why) => {
            if let Some(op) = door {
                let refusal = session.perform(op).refusal;
                let refusal = refusal.unwrap_or_else(|| panic!("{what} lands, unoffered: {why}"));
                assert_eq!(refusal.to_string(), why, "{what}");
            }
            false
        }
    }
}

/// `list`, which lists `shown` alone, reads the result alone once `shown`
/// is united with the body that it shows, picked in either order.
fn the_other_list_takes_the_result(
    session: &mut DocSession,
    list: RecipeNodeId,
    shown: RecipeNodeId,
    bodies: &[(&str, RecipeNodeId, Option<u32>)],
) {
    let one = bodies.iter().find(|(name, ..)| *name == "in the product");
    let (_, one, _) = *one.expect("the zoo holds one");
    for picks in [[shown, one], [one, shown]] {
        let mut tool = BooleanTool::default();
        tool.set_operation(BooleanOp::Union);
        for pick in picks {
            tool.pick_at(session.committed_doc(), pick, None);
        }
        let op = session.combine_offer(&tool.spec().expect("two picks")).op;
        let out = session.perform(op.expect("a list of the \u{2294} holds nothing up"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let made = out.made.expect("the union");
        let reads = session.committed_doc().upstream(list);
        assert_eq!(reads, [made], "the list reads the result");
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
    }
}

/// **Every combine the Boolean tool offers lands**, whichever two bodies
/// are picked, in one space or in two.
///
/// *Breaks if* a combine of operands in one space is offered unjudged: a
/// family cut by a member of itself is several cuts, and a body cut by a
/// `⊔` that holds it is nothing; or if a `⊔` cannot be united with a body
/// it lists, picked in either order; or if it can where a copy or a feature
/// reads the `⊔` beside the product, and would lose the body. Another list
/// of the `⊔` loses nothing: the result takes the `⊔`'s place there too.
#[test]
fn every_combine_offered_lands() {
    let Zoo {
        mut session,
        bodies,
        ..
    } = zoo(Tol::witness());
    // Whether something reads the product's `⊔` beside the slot, and what.
    let reader = test_utils::fuzz::start("combine-offers").below(4);
    let shown = common::product_assemble(&session);
    let of_it = || pncad::document::Bodies::spelled(vec![pncad::document::BodyRead::plain(shown)]);
    let reader = match reader {
        0 => None,
        1 => Some(common::world_place(shown.into())),
        2 => Some(pncad::document::Node::Assemble { members: of_it() }),
        _ => Some(pncad::document::Node::Union { members: of_it() }),
    };
    let lists_it = matches!(reader, Some(pncad::document::Node::Assemble { .. }));
    let loses_it = reader.is_some() && !lists_it;
    if let Some(reader) = reader {
        let (doc, reader) = common::inserted(session.committed_doc(), reader, Tol::witness());
        session = common::inline_without_door(doc, Tol::witness());
        session.pump();
        if lists_it {
            the_other_list_takes_the_result(&mut session, reader, shown, &bodies);
        }
    }
    let mut withheld = Vec::new();
    // An intersect takes what a union does.
    for op in [BooleanOp::Union, BooleanOp::Subtract] {
        for &(a, first, i) in &bodies {
            for &(b, then, j) in &bodies {
                let doc = session.committed_doc();
                let mut tool = BooleanTool::default();
                tool.set_operation(op);
                tool.pick_at(doc, first, i);
                tool.pick_at(doc, then, j);
                let spec = tool.spec().expect("two picks");
                let offer = session.combine_offer(&spec);
                let one_space = offer.spaces.is_none().then_some(SessionOp::AddBoolean {
                    spec,
                    relates: Vec::new(),
                });
                let offered = offer.op.map_err(|refusal| refusal.to_string());
                let what = format!("{op:?} {a} with {b}");
                let asked = one_space.is_some();
                if !as_the_door_answers(&mut session, &what, offered, one_space) && asked {
                    withheld.push(what);
                }
            }
        }
    }
    withheld.sort();
    let mut want = vec![
        "Subtract family with family",
        "Subtract family with member",
        "Subtract in the product with the product's \u{2294}",
    ];
    if loses_it {
        want.extend([
            "Subtract the product's \u{2294} with in the product",
            "Union in the product with the product's \u{2294}",
            "Union the product's \u{2294} with in the product",
        ]);
    }
    assert_eq!(
        withheld, want,
        "the combines in one space that no press can make"
    );
}

/// **A split, a mirror, a pattern and a part are withheld exactly where
/// the door refuses them**, in its words: a family where one body is
/// taken, and a plane of another space.
///
/// *Breaks if* the door is not asked, or is asked of another op than the
/// one the press performs.
#[test]
fn every_other_creation_of_the_menu_is_withheld_where_the_door_refuses_it() {
    let Zoo {
        mut session,
        bodies,
        faces,
    } = zoo(Tol::witness());
    let mut presses: Vec<(String, SessionOp)> = Vec::new();
    for &(a, body, i) in &bodies {
        let doc = session.committed_doc();
        for (f, face) in &faces {
            let (mut split, mut mirror) = (SplitTool::new(), MirrorTool::new());
            split.pick(doc, body);
            mirror.pick(doc, body);
            split.pick_plane(doc, face.clone());
            mirror.pick_plane(doc, face.clone());
            let half = i.and_then(|i| pncad::select::SplitHalf::ALL.get(i as usize));
            if let Some(half) = half.filter(|_| a == "half") {
                split.choose_half(0, *half);
                mirror.choose_half(0, *half);
            }
            let eval = session.evaluation();
            presses.push((
                format!("split {a} by {f}"),
                split.offered(eval).expect("held"),
            ));
            presses.push((
                format!("mirror {a} by {f}"),
                mirror.offered(eval).expect("held"),
            ));
        }
        for (output, _) in PatternOutputChoice::ALL {
            let mut tool = PatternTool::default();
            tool.pick_at(doc, body, i);
            let along = PatternDirection::Axis(TargetAxis::X);
            let op = tool.linear_op(output, 2, along, common::len(0.05));
            presses.push((format!("pattern {output:?} {a}"), op.expect("held")));
        }
        let mut part = PartTool::default();
        part.pick_at(doc, body, i);
        if let Ok(op) = part.instance_op(1) {
            presses.push((format!("part {a}"), op));
        }
    }
    let mut offered = std::collections::BTreeMap::new();
    for (what, op) in presses {
        let judged = match session.creation_refusal(&op) {
            None => Ok(op.clone()),
            Some(refusal) => Err(refusal.to_string()),
        };
        let lands = as_the_door_answers(&mut session, &what, judged, Some(op));
        offered.insert(what, lands);
    }
    for (what, lands) in [
        ("split free by its own face", true),
        ("split free by other's face", false),
        ("split family by a member's face", false),
        ("split shell of free by its own face", true),
        ("mirror free by its own face", true),
        ("mirror free by the held copy's face", false),
        ("mirror held by the held copy's face", true),
        ("pattern Instances free", true),
        ("pattern Fused family", false),
        ("part family", true),
        ("part free", false),
    ] {
        assert_eq!(offered.get(what), Some(&lands), "{what}: {offered:#?}");
    }
}

/// **A combine lands in the first of its operands' spaces that a press can
/// make**, whichever operands are held where they stand: over documents
/// with a copy its mate holds, one that the product reads and bodies
/// nothing holds, the space offered is the first that lands when it is
/// asked for on its own, by the operand that stands in it put first.
///
/// *Breaks if* a space is passed over untried that a combine would have
/// landed in.
fn the_space_offered_is_the_first_that_lands(name: &str) {
    let tol = Tol::witness();
    let corpus = crate::corpus::documents();
    let (mut later, mut nowhere) = (0, 0);
    let held = corpus.iter().find(|doc| doc.name == name);
    let doc = held.expect("a corpus document").doc.clone();
    let mut session = common::inline_without_door(doc, tol);
    let s = &mut session;
    let [one, two] = ["h1", "h2"].map(|label| {
        let body = common::xy_box_in(s, BOX);
        held_copy(s, body, label)[1]
    });
    let [loose, moves, shown] = [(); 3].map(|()| common::xy_box_in(s, BOX));
    let [moves, shown] = [moves, shown].map(|body| copy(s, body, "copy"));
    let out = s.perform(SessionOp::AddToProduct {
        node: shown,
        body: None,
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    s.pump();
    // The space a combine of `operands` brings the others into, if one
    // lands.
    let lands = |s: &DocSession, operands: &[RecipeNodeId]| {
        let read = operands.iter().map(|&node| node.into()).collect();
        let offer = s.combine_offer(&BooleanSpec::Union(read));
        let SessionOp::AddBoolean { relates, .. } = offer.op.ok()? else {
            panic!("a combine");
        };
        relates.first().map(Relation::into_space)
    };
    for operands in [
        [moves, one, loose],
        [shown, moves, one],
        [moves, shown, one],
        [moves, one, two],
    ] {
        let homes = operands.map(|node| s.committed_doc().node_space(node));
        let first = (0..operands.len()).find_map(|k| {
            let mut asked = operands;
            asked[..=k].rotate_right(1);
            lands(s, &asked).filter(|&space| Some(space) == homes[k])
        });
        assert_eq!(lands(s, &operands), first, "{name}: {operands:?}");
        later += usize::from(first.is_some() && first != homes[0]);
        nowhere += usize::from(first.is_none());
    }
    assert!(later > 0 && nowhere > 0, "{later} later, {nowhere} nowhere");
}

#[test]
fn the_space_offered_on_the_die_is_the_first_that_lands() {
    the_space_offered_is_the_first_that_lands("die");
}

#[test]
fn the_space_offered_on_the_composed_die_is_the_first_that_lands() {
    the_space_offered_is_the_first_that_lands("die_composed_tour");
}

#[test]
fn the_space_offered_on_the_kitchen_sink_is_the_first_that_lands() {
    the_space_offered_is_the_first_that_lands("kitchen_sink");
}
