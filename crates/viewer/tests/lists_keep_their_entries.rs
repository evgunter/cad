//! **A gesture that changes one entry of a list of bodies leaves every
//! other as it was written**, and an operation takes the place of every
//! entry whose bodies it reads: a `⊔`'s operands and the product, through
//! the session's ops, each row checked on the document, the picture and
//! the product's volume, and undone.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common::{self, drawn, len, near, session_insert};
use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell,
    TargetAxis, VarId,
};
use pncad::geom_core::Tol;
use viewer::session::{BooleanSpec, DocSession, EachMember, PatternRuleSpec, Refusal, SessionOp};

/// The box repeated, metres.
const A: [f64; 3] = [0.04, 0.02, 0.01];
/// A box as wide as half of member 0 and twice as tall, standing in it.
const B: [f64; 3] = [0.02, 0.01, 0.02];
/// A box beside the family.
const D: [f64; 3] = [0.01, 0.01, 0.01];
/// The family's step.
const STEP: f64 = 0.08;

type Entry = Spell<BodyRead<Formula>>;

fn volume(size: [f64; 3]) -> f64 {
    size.iter().product()
}

/// What `B` stands out of member 0 by.
fn proud() -> f64 {
    B[0] * B[1] * (B[2] - A[2])
}

/// A world with a family of three boxes, a box in its own space that
/// meets member 0, and a box beside them; nothing in the product.
struct Stage {
    doc: Doc<ProfileProgram>,
    family: RecipeNodeId,
    b: RecipeNodeId,
    beside: RecipeNodeId,
}

fn stage() -> Stage {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("lists", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let b = common::xy_box_in(&mut session, B);
    let d = common::xy_box_in(&mut session, D);
    let doc = session.committed_doc().clone();
    let (doc, a) = common::world_copy(&doc, a, tol);
    let (doc, beside) = common::world_copy(&doc, d, tol);
    let doc = drawn::pinned(doc, beside, &drawn::translated([0.0, 0.1, 0.0]));
    let mut session = common::inline_without_door(doc, tol);
    let family = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    Stage {
        doc: session.committed_doc().clone(),
        family,
        b,
        beside,
    }
}

fn row(input: Operand, axis: TargetAxis, count: i64, spacing: f64) -> SessionOp {
    SessionOp::AddPattern {
        input,
        count,
        rule: PatternRuleSpec::Linear {
            direction: viewer::PatternDirection::Axis(axis),
            spacing: len(spacing),
        },
    }
}

fn one(read: impl Into<Operand>) -> Entry {
    Spell::One(BodyRead::plain(read))
}

fn all(read: impl Into<Operand>) -> Entry {
    Spell::All(BodyRead::plain(read))
}

fn member(family: RecipeNodeId, at: i64) -> BodyRead<Formula> {
    viewer::combine::member_read(family, &[at])
}

/// `doc` with a `⊔` of `members`.
fn listing(
    doc: &Doc<ProfileProgram>,
    members: Bodies<BodyRead<Formula>>,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    common::inserted(doc, Node::Assemble { members }, Tol::witness())
}

/// A session on `doc` with `product` in the slot.
fn making(doc: &Doc<ProfileProgram>, product: Operand) -> DocSession {
    let tol = Tol::witness();
    let edit = DocEdit::SetProduct {
        product: Some(product),
    };
    let doc = pncad::document::apply(doc, &edit, tol).expect("the slot");
    let mut session = common::inline_without_door(doc.doc, tol);
    session.pump();
    product_volume(&session, "the premise");
    session
}

/// What the product lists, each entry its operation, the bodies of it
/// shown, and whether it is one piece of a copy.
type Listed = Vec<(RecipeNodeId, viewer::world::Covers, bool)>;

fn listed(doc: &Doc<ProfileProgram>) -> Listed {
    viewer::lists::product(doc)
        .iter()
        .map(|entry| {
            let read = viewer::lists::shows(doc, RecipeNodeId::WORLD, &entry.reads)
                .expect("an entry shows a body");
            (read.node, read.covers, read.piece.is_some())
        })
        .collect()
}

fn whole(node: RecipeNodeId) -> (RecipeNodeId, viewer::world::Covers, bool) {
    (node, viewer::world::Covers::all(), false)
}

fn only(node: RecipeNodeId, body: u32) -> (RecipeNodeId, viewer::world::Covers, bool) {
    (node, viewer::world::Covers::Only([body].into()), false)
}

fn product_volume(session: &DocSession, what: &str) -> f64 {
    let tol = Tol::witness();
    let (doc, ev) = session.landed_pair().expect("landed");
    let body = pncad::document::product(doc, ev, tol)
        .unwrap_or_else(|fault| panic!("{what}: the product gathers: {fault:?}"));
    let body = topo::Built::of(pncad::topo::Body::clone(&body));
    let body = pncad::topo::finish(body, tol).expect("the product passes tier 3");
    pncad::topo::test_support::pinned_volume("mass properties", &body, tol).volume
}

/// What a press leaves drawn in the world outside the product that was not
/// outside it before.
enum Out {
    Nothing,
    /// What it made, which no list has a place for.
    Made,
    Node(RecipeNodeId),
}

/// The nodes drawn in the world and outside the product.
fn outside(session: &DocSession) -> BTreeSet<RecipeNodeId> {
    let doc = session.committed_doc();
    let picture = viewer::world::Picture::of(doc, &session.run_standing());
    let drawn = picture.drawn.iter();
    drawn
        .filter(|drawn| {
            let several = viewer::world::members_of(doc, drawn.node).map(|all| all.len());
            let several = several.unwrap_or(doc.outputs(drawn.node).len());
            (0u32..)
                .take(several)
                .any(|body| drawn.covers.covers(body) && picture.is_outside(drawn.node, body))
        })
        .map(|drawn| drawn.node)
        .filter(|&node| doc.node_space(node) == Some(VarId::WORLD))
        .collect()
}

/// `op` performed: the product then holds `volume`, and what is newly
/// drawn outside it is `out`; undone at the end, after `then` has read
/// the document and what was made, by one undo to the document it was
/// performed on.
fn pressed(
    session: &mut DocSession,
    op: SessionOp,
    what: &str,
    volume: f64,
    out: Out,
    then: impl FnOnce(&Doc<ProfileProgram>, Option<RecipeNodeId>),
) {
    let before = session.committed_doc().clone();
    let stood = outside(session);
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{what}: {:?}", outcome.refusal);
    session.pump();
    let made = outcome.made;
    let want = match out {
        Out::Nothing => None,
        Out::Made => Some(made.expect("it makes a body")),
        Out::Node(node) => Some(node),
    };
    let newly = &outside(session) - &stood;
    assert_eq!(newly, want.into_iter().collect(), "{what}: outside");
    then(session.committed_doc(), made);
    let got = product_volume(session, what);
    assert!(
        near(got, volume),
        "{what}: the product holds {got}, not {volume}"
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{what}: {:?}", undone.refusal);
    session.pump();
    assert!(
        session.committed_doc().bit_eq(&before),
        "{what}: one undo restores the document"
    );
}

/// `spec` as its control performs it.
fn combine(session: &DocSession, spec: BooleanSpec) -> SessionOp {
    let offer = session.combine_offer(&spec);
    offer
        .op
        .unwrap_or_else(|held| panic!("the combine is offered: {held:?}"))
}

/// Every way the product shows the whole family: the slot's own read, a
/// `⊔` over it, spliced beside another body, and its members written out.
/// Each with whether the other body is beside.
fn shown_whole(stage: &Stage) -> Vec<(&'static str, DocSession, bool)> {
    let family = stage.family;
    let beside = || one(stage.beside);
    let of = |members| {
        let (doc, list) = listing(&stage.doc, members);
        making(&doc, list.into())
    };
    let written_out = (0..3).map(|at| Spell::One(member(family, at)));
    vec![
        ("the slot", making(&stage.doc, family.into()), false),
        (
            "a ⊔ over it",
            of(Bodies::Family(BodyRead::plain(family))),
            false,
        ),
        (
            "a splice",
            of(Bodies::Spelled(vec![beside(), all(family)])),
            true,
        ),
        (
            "its members",
            of(Bodies::Spelled(written_out.chain([beside()]).collect())),
            true,
        ),
    ]
}

/// **An operation that reads a whole family takes its place in each list
/// that shows it**, however the list does. Red if the family stays in the
/// product with the result drawn over it.
#[test]
fn an_operation_on_a_whole_family_takes_its_place_in_every_list() {
    let stage = stage();
    let (family, b, beside) = (stage.family, stage.b, stage.beside);
    for (form, mut session, with) in shown_whole(&stage) {
        let more = if with { volume(D) } else { 0.0 };
        let holds = |doc: &Doc<ProfileProgram>, made: &[(RecipeNodeId, _, bool)], what: &str| {
            let mut got = listed(doc);
            if with {
                let at = got.iter().position(|entry| *entry == whole(beside));
                got.remove(at.unwrap_or_else(|| panic!("{what}: the other body stays")));
            }
            assert_eq!(got, made, "{what}");
        };
        let what = format!("{form}: united");
        let op = combine(&session, BooleanSpec::Union(vec![family.into(), b.into()]));
        let united = 3.0 * volume(A) + proud() + more;
        pressed(
            &mut session,
            op,
            &what,
            united,
            Out::Nothing,
            |doc, made| {
                holds(doc, &[whole(made.expect("a union"))], &what);
            },
        );
        let what = format!("{form}: united a member at a time");
        let members = (0..3).map(|at| member(family, at)).chain([b.into()]);
        let op = combine(&session, BooleanSpec::Union(members.collect()));
        pressed(
            &mut session,
            op,
            &what,
            united,
            Out::Nothing,
            |doc, made| {
                holds(doc, &[whole(made.expect("a union"))], &what);
            },
        );
    }
}

/// **Each member cut, or split, takes the family's place too**: the
/// results are families, spliced in. A mirror's image stands beside the
/// member it is of, so the family stays. Red if the uncut family stays in
/// the product under its cut members.
#[test]
fn each_member_cut_takes_the_familys_place() {
    let stage = stage();
    let (family, beside) = (stage.family, stage.beside);
    for (form, mut session, with) in shown_whole(&stage) {
        let more = if with { volume(D) } else { 0.0 };
        let cut = combine_each(&mut session, family, stage.b);
        let kept = 3.0 * volume(A) - B[0] * B[1] * A[2] + more;
        pressed(&mut session, cut, form, kept, Out::Nothing, |doc, made| {
            let mut got = listed(doc);
            got.retain(|entry| *entry != whole(beside));
            assert_eq!(got, [whole(made.expect("a cut"))], "{form}: cut");
        });
        let plane = common::cut_across(&session, beside, A[2] / 2.0);
        let each = |plane| {
            SessionOp::EachMember(EachMember::Split {
                target: family.into(),
                plane,
            })
        };
        let all_of_it = 3.0 * volume(A) + more;
        pressed(
            &mut session,
            each(plane.clone()),
            form,
            all_of_it,
            Out::Nothing,
            |doc, made| {
                let made = made.expect("a split");
                let mut got = listed(doc);
                got.retain(|entry| *entry != whole(beside));
                assert_eq!(got, [only(made, 0), only(made, 1)], "{form}: split");
            },
        );
        let mirror = SessionOp::EachMember(EachMember::Mirror {
            body: family.into(),
            plane,
        });
        let before = listed(session.committed_doc());
        pressed(
            &mut session,
            mirror,
            form,
            all_of_it,
            Out::Made,
            |doc, _| {
                assert_eq!(listed(doc), before, "{form}: mirrored");
            },
        );
    }
}

/// The subtract of `tool` from each member of `family`, as the refusal of
/// the plain one offers it.
fn combine_each(session: &mut DocSession, family: RecipeNodeId, tool: RecipeNodeId) -> SessionOp {
    let spec = BooleanSpec::Subtract {
        from: family.into(),
        tool: vec![tool.into()],
    };
    let refused = session.perform(SessionOp::AddBoolean {
        spec,
        relates: Vec::new(),
    });
    match refused.refusal {
        Some(Refusal::WrongNodeKind {
            each: Some(each), ..
        }) => SessionOp::EachMember(each.creation),
        other => panic!("the subtract offers each member: {other:?}"),
    }
}

/// **An operation that reads one member never drops the others**: where
/// the list shows the family whole it stands as it was, and where it
/// writes the members out, that member's entry is the result's. Red if the
/// slot reading the family is left the blend of one member.
#[test]
fn an_operation_on_one_member_keeps_the_others() {
    let stage = stage();
    let (family, beside) = (stage.family, stage.beside);
    for (form, mut session, with) in shown_whole(&stage) {
        let more = if with { volume(D) } else { 0.0 };
        let written_out = form == "its members";
        let before = listed(session.committed_doc());
        for (what, op, left) in on_member_one(&session, family) {
            let what = format!("{form}: {what}");
            let left = if written_out { left } else { volume(A) };
            let want = 2.0 * volume(A) + left + more;
            let out = if written_out { Out::Nothing } else { Out::Made };
            pressed(&mut session, op, &what, want, out, |doc, made| {
                if written_out {
                    let made = whole(made.expect("a feature"));
                    let want = [only(family, 0), made, only(family, 2), whole(beside)];
                    assert_eq!(listed(doc), want, "{what}");
                } else {
                    assert_eq!(listed(doc), before, "{what}");
                }
            });
        }
    }
}

/// A chamfer of one edge of member 1, and a shell of it opened at one
/// face, each with the volume it leaves.
fn on_member_one(
    session: &DocSession,
    family: RecipeNodeId,
) -> Vec<(&'static str, SessionOp, f64)> {
    let ev = session.evaluation().expect("landed");
    let of_one = |name: &pncad::prelude::StableName| {
        let read = session
            .committed_doc()
            .output(family, 0)
            .expect("the family");
        pncad::select::member_entity(ev, read, name).is_some_and(|(at, _)| at == [1])
    };
    let faces = pncad::select::all_faces(ev, family);
    let cap = faces
        .into_iter()
        .find(|name| of_one(name) && format!("{name:?}").contains("Cap(End)"))
        .expect("member 1's end cap");
    let edges = pncad::select::all_edges(ev, family);
    let upright = edges
        .into_iter()
        .find(|name| of_one(name) && format!("{name:?}").contains("LateralEdge"))
        .expect("member 1's upright edge");
    let (setback, wall) = (0.002, 0.002);
    let hollow = (A[0] - 2.0 * wall) * (A[1] - 2.0 * wall) * (A[2] - wall);
    vec![
        (
            "chamfered",
            SessionOp::AddChamfer {
                target: family,
                distance: len(setback),
                selection: vec![upright],
            },
            volume(A) - setback * setback / 2.0 * A[2],
        ),
        (
            "shelled",
            SessionOp::AddShell {
                target: family,
                thickness: len(wall),
                open: vec![cap],
            },
            volume(A) - hollow,
        ),
    ]
}

/// **A feature on a body takes the place of a source of it, and of a
/// piece of it**, in the slot and in a list, whichever feature it is; and
/// a combine of several bodies of one list is one entry of it. Red if an
/// entry that is not the body's own variable is passed over.
#[test]
fn a_feature_takes_the_place_of_a_source_of_its_body() {
    let stage = stage();
    let beside = stage.beside;
    let source = || Operand::source(BodyRead::plain(beside));
    let (listing, list) = listing(
        &stage.doc,
        Bodies::Spelled(vec![all(stage.family), one(source())]),
    );
    for (mut session, family, at) in [
        (making(&stage.doc, source()), 0.0, 0),
        (making(&listing, list.into()), 3.0 * volume(A), 1),
    ] {
        let place = |doc: &Doc<ProfileProgram>, made: Option<RecipeNodeId>, what: &str| {
            assert_eq!(listed(doc)[at], whole(made.expect("a result")), "{what}");
        };
        let op = row(beside.into(), TargetAxis::Y, 2, 0.02);
        let twice = family + 2.0 * volume(D);
        pressed(
            &mut session,
            op,
            "repeated",
            twice,
            Out::Nothing,
            |doc, made| {
                place(doc, made, "repeated");
            },
        );
        let plane = common::cut_across(&session, beside, D[2] / 2.0);
        let op = SessionOp::AddSplit {
            target: beside.into(),
            plane: plane.clone(),
        };
        let as_before = family + volume(D);
        pressed(
            &mut session,
            op,
            "split",
            as_before,
            Out::Nothing,
            |doc, made| {
                let made = made.expect("a split");
                assert_eq!(listed(doc)[at..], [only(made, 0), only(made, 1)], "split");
            },
        );
        // The start half's plane: the image is the other half's again.
        let op = SessionOp::AddMirror {
            body: beside.into(),
            plane: common::cut_across(&session, beside, 0.0),
        };
        pressed(
            &mut session,
            op,
            "mirrored",
            twice,
            Out::Nothing,
            |doc, made| {
                let part = doc.readers(made.expect("an image"), false);
                let mut part = part.into_iter();
                let part = part.find(|&at| matches!(doc.node(at), Some(Node::Union { .. })));
                place(doc, part, "mirrored");
            },
        );
    }
}

/// A list with an entry of every kind: a member read, a family spliced
/// in, a piece of a copy, a source, and a body; the document, the `⊔` and
/// its volume. The body is last, and is answered.
fn mixed(stage: &Stage) -> (Doc<ProfileProgram>, RecipeNodeId, f64) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(stage.doc.clone(), tol);
    let [x, y, z, w] = [0.2, 0.3, 0.4, 0.5].map(|up| {
        let made = common::xy_box_in(&mut session, D);
        let (doc, copy) = common::world_copy(session.committed_doc(), made, tol);
        let doc = drawn::pinned(doc, copy, &drawn::translated([0.0, up, 0.0]));
        session = common::inline_without_door(doc, tol);
        copy
    });
    let other = session_insert(&mut session, row(w.into(), TargetAxis::X, 2, 0.02));
    let doc = session.committed_doc().clone();
    let (doc, pair) = listing(&doc, Bodies::Spelled(vec![one(x), one(y)]));
    let (doc, copy) = common::inserted(&doc, common::world_place(pair.into()), tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated([0.2, 0.0, 0.0]));
    let piece = Operand::pick(Operand::Node(copy), vec![doc.output(x, 0).expect("x")]);
    let (doc, list) = listing(
        &doc,
        Bodies::Spelled(vec![
            Spell::One(member(stage.family, 1)),
            all(other),
            one(piece),
            one(Operand::source(BodyRead::plain(z))),
            one(stage.beside),
        ]),
    );
    (doc, list, volume(A) + 5.0 * volume(D))
}

/// **A gesture that adds or removes one body leaves every other entry as
/// it was**: a member read, a spliced family, a piece, a source. The
/// product's own `⊔` keeps its other entries variable for variable; where
/// something else reads the `⊔` too, the product gets one of its own that
/// shows the same. Red if any of them is written back as the variable it
/// reads.
#[test]
fn adding_and_removing_a_body_leaves_every_other_entry() {
    let stage = stage();
    let (doc, list, held) = mixed(&stage);
    let (read_twice, _) = common::inserted(&doc, common::world_place(list.into()), Tol::witness());
    for (what, doc, own) in [("its own", doc, true), ("read twice", read_twice, false)] {
        let mut session = making(&doc, list.into());
        let before = listed(session.committed_doc());
        let stored = |doc: &Doc<ProfileProgram>| -> Vec<_> {
            let entries = viewer::lists::product(doc).into_iter();
            entries.map(|entry| entry.reads).collect()
        };
        let stood = stored(session.committed_doc());
        let add = SessionOp::AddToProduct {
            node: stage.b,
            body: None,
        };
        // `B` meets member 0, which the product does not list.
        let more = held + volume(B);
        pressed(&mut session, add, what, more, Out::Nothing, |doc, _| {
            let got = listed(doc);
            assert_eq!(got[..before.len()], before, "{what}: added");
            assert_eq!(got.len(), before.len() + 1, "{what}: added");
            if own {
                assert_eq!(stored(doc)[..stood.len()], stood, "{what}: as they were");
            }
        });
        let take = SessionOp::TakeFromProduct {
            node: stage.beside,
            body: None,
        };
        let less = held - volume(D);
        // The other reader of the `⊔` goes on drawing it there.
        let out = if own {
            Out::Node(stage.beside)
        } else {
            Out::Nothing
        };
        pressed(&mut session, take, what, less, out, |doc, _| {
            assert_eq!(listed(doc), before[..before.len() - 1], "{what}: removed");
            if own {
                assert_eq!(
                    stored(doc),
                    stood[..stood.len() - 1],
                    "{what}: as they were"
                );
            }
        });
    }
}

/// **What is left of the product alone stays the entry it was**: a member
/// in a `⊔` of its own, since the slot reads no member, and a piece in the
/// slot, which then takes another body beside it. A press on one listed
/// member takes that one, and one on a member that is not listed takes
/// none. Red if the last member left is read as its family, or if the
/// piece cannot be read again.
#[test]
fn the_last_entry_left_stays_as_it_was() {
    let stage = stage();
    let family = stage.family;
    let take = |node, body| SessionOp::TakeFromProduct { node, body };
    let (doc, list) = listing(
        &stage.doc,
        Bodies::Spelled(vec![
            Spell::One(member(family, 1)),
            Spell::One(member(family, 2)),
        ]),
    );
    let mut session = making(&doc, list.into());
    let op = take(family, Some(2));
    pressed(
        &mut session,
        op,
        "one member",
        volume(A),
        Out::Nothing,
        |doc, _| {
            assert_eq!(listed(doc), [only(family, 1)]);
        },
    );
    let refused = session.perform(take(family, Some(0)));
    assert!(
        matches!(refused.refusal, Some(Refusal::NotInTheProduct { .. })),
        "{:?}",
        refused.refusal
    );

    let (doc, _, _) = mixed(&stage);
    let list = viewer::lists::product(making(&doc, last_list(&doc).into()).committed_doc());
    let (piece, shows) = (list[2].written.kept.clone(), "a piece");
    let (doc, pair) = listing(
        &doc,
        Bodies::Spelled(vec![piece_afresh(&doc, &piece), one(stage.beside)]),
    );
    let mut session = making(&doc, pair.into());
    let alone = session.perform(take(stage.beside, None));
    assert!(alone.refusal.is_none(), "{shows}: {:?}", alone.refusal);
    session.pump();
    assert!(
        matches!(listed(session.committed_doc())[..], [(_, _, true)]),
        "{shows} is left, and the slot reads it"
    );
    let near_got = product_volume(&session, shows);
    assert!(near(near_got, volume(D)), "{shows} alone: {near_got}");
    let add = SessionOp::AddToProduct {
        node: stage.beside,
        body: None,
    };
    let both = 2.0 * volume(D);
    pressed(&mut session, add, shows, both, Out::Nothing, |doc, _| {
        assert!(
            matches!(listed(doc)[..], [(_, _, true), (_, _, false)]),
            "{shows} and the body"
        );
    });
}

/// **A piece of a copy is that piece, and a feature on the copy takes its
/// place**: the product reading one of two is seen to read that copy, and
/// is made of the one it names. Red if the read is of no body's node, or
/// of the copy whole.
#[test]
fn a_piece_in_the_product_is_the_piece_it_names() {
    let stage = stage();
    let (doc, list, _) = mixed(&stage);
    let piece = viewer::lists::entries(&doc, list)[2].clone();
    let shows = viewer::lists::shows(&doc, list, &piece.reads).expect("a body");
    let copy = shows.node;
    let pair = pncad::document::Doc::operation_of(
        &doc,
        doc.through_sources(doc.copied_read(copy).expect("a copy"))
            .read,
    );
    let listed_there = viewer::lists::entries(&doc, pair.expect("the pair"));
    let named = shows.piece.expect("one piece").of;
    assert_eq!(
        named,
        [listed_there[0].var()],
        "the first and not the other"
    );
    let mut session = making(&doc, piece.written.afresh.read().read.clone());
    assert!(viewer::world::is_seen(session.committed_doc(), copy));
    assert!(near(product_volume(&session, "a piece"), volume(D)));
    let op = row(copy.into(), TargetAxis::Z, 2, 0.05);
    let twice = 4.0 * volume(D);
    pressed(
        &mut session,
        op,
        "the copy",
        twice,
        Out::Nothing,
        |doc, made| {
            assert_eq!(listed(doc), [whole(made.expect("a row"))]);
        },
    );
}

/// **A delete hands one entry back and leaves the rest**: a chamfer of a
/// listed body, deleted, leaves the list as the chamfer found it. Red if
/// either gesture writes another entry.
#[test]
fn deleting_a_feature_puts_its_entry_back_alone() {
    let stage = stage();
    let (doc, list, held) = mixed(&stage);
    let mut session = making(&doc, list.into());
    let reads = |session: &DocSession| -> Vec<_> {
        let entries = viewer::lists::product(session.committed_doc()).into_iter();
        entries.map(|entry| entry.reads).collect()
    };
    let before = reads(&session);
    let shell = SessionOp::AddShell {
        target: stage.beside,
        thickness: len(0.001),
        open: Vec::new(),
    };
    let shell = session_insert(&mut session, shell);
    session.pump();
    let hollowed = reads(&session);
    let last = before.len() - 1;
    assert_eq!(hollowed[..last], before[..last], "the others stand");
    assert_eq!(listed(session.committed_doc())[last], whole(shell));
    let delete = SessionOp::DeleteNode { node: shell };
    let out = Out::Nothing;
    pressed(&mut session, delete, "deleted", held, out, |doc, _| {
        let entries = viewer::lists::product(doc).into_iter();
        let after: Vec<_> = entries.map(|entry| entry.reads).collect();
        assert_eq!(after, before, "the body is back, and the others stand");
    });
}

/// **A body taken out of a group the product holds leaves the group's
/// other entries**: a member read and a spliced family, in a `⊔` of their
/// own space whose copy the product reads. Red if the member is written
/// back as its family.
#[test]
fn a_member_taken_out_of_a_group_leaves_its_other_entries() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    let up = session_insert(&mut session, row(a.into(), TargetAxis::Y, 2, 0.05));
    let hollow = SessionOp::AddShell {
        target: a,
        thickness: len(0.002),
        open: Vec::new(),
    };
    let hollow = session_insert(&mut session, hollow);
    let entries = vec![Spell::One(member(across, 1)), all(up), one(hollow)];
    let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries));
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let edit = DocEdit::SetProduct {
        product: Some(copy.into()),
    };
    let doc = pncad::document::apply(&doc, &edit, tol)
        .expect("the slot")
        .doc;
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let before = viewer::lists::entries(session.committed_doc(), list);
    let op = SessionOp::TakeFromProduct {
        node: hollow,
        body: None,
    };
    let left = 3.0 * volume(A);
    pressed(&mut session, op, "a group", left, Out::Nothing, |doc, _| {
        assert_eq!(viewer::lists::entries(doc, list), before[..2]);
    });
}

/// **Members listed one by one come back into the world one by one**, by
/// the button that answers a product reading bodies outside it, where
/// their family cannot be moved there. Red if a copy of the family stands
/// in for each, and member 0 comes in with them.
#[test]
fn members_brought_into_the_world_come_alone() {
    let tol = Tol::witness();
    let stage = stage();
    let family = stage.family;
    let (doc, list) = listing(
        &stage.doc,
        Bodies::Spelled([1, 2].map(|at| Spell::One(member(family, at))).to_vec()),
    );
    let mut session = making(&doc, list.into());
    // A shell of member 0 reads the family where it stands.
    let shell = Node::shell(member(family, 0), len(0.002), Vec::new());
    let (doc, _) = common::inserted(session.committed_doc(), shell, tol);
    let (doc, space) = common::inserted(&doc, Node::Space, tol);
    let away = DocEdit::SetParam {
        node: family,
        slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Space),
        value: pncad::document::SlotValue::Read(space.into()),
        fresh: Vec::new(),
    };
    let doc = pncad::document::apply(&doc, &away, tol).expect("the family leaves");
    session = common::inline_without_door(doc.doc, tol);
    session.pump();
    let before = session.committed_doc().clone();
    let outcome = session.perform(SessionOp::ProductIntoWorld);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(listed(session.committed_doc()).len(), 2);
    let got = product_volume(&session, "brought in");
    assert!(near(got, 2.0 * volume(A)), "two members alone: {got}");
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&before), "one undo");
}

/// The last `⊔` of `doc`.
fn last_list(doc: &Doc<ProfileProgram>) -> RecipeNodeId {
    let lists = doc.ids().into_iter();
    let mut lists = lists.filter(|&id| matches!(doc.node(id), Some(Node::Assemble { .. })));
    lists.next_back().expect("a list")
}

/// The pick `entry` reads, as a second pick of the same piece.
fn piece_afresh(doc: &Doc<ProfileProgram>, entry: &Entry) -> Entry {
    let Operand::Var(var) = entry.read().read else {
        panic!("a kept entry reads its variable")
    };
    let pick = doc.pick(var).expect("a pick");
    one(Operand::pick(Operand::Var(pick.placement), pick.of.clone()))
}
