//! **A gesture that changes one entry of a list of bodies leaves every
//! other as it was written**, and an operation takes the place of every
//! entry whose bodies it reads: a `⊔`'s operands and the product, through
//! the session's ops, each row checked on the document, the picture and
//! the product's volume, and undone.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::gated_to![
    "crates/viewer/src/lists.rs",
    "crates/viewer/src/session.rs",
    "crates/viewer/src/session/",
    "crates/viewer/src/world.rs",
    "crates/viewer/tests/common/",
];

use std::collections::{BTreeMap, BTreeSet};

use crate::common::{self, drawn, len, near, session_insert};
use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell,
    TargetAxis, VarId,
};
use pncad::geom_core::Tol;
use viewer::session::refuse::Listed;
use viewer::session::{BooleanSpec, DocSession, EachMember, PatternRuleSpec, Refusal, SessionOp};

/// The box repeated, metres.
const A: [f64; 3] = [0.04, 0.02, 0.01];
/// A box as wide as half of member 0 and twice as tall, standing in it.
const B: [f64; 3] = [0.02, 0.01, 0.02];
/// A box beside the family.
const D: [f64; 3] = [0.01, 0.01, 0.01];
/// The family's step.
const STEP: f64 = 0.08;

type Entry = Spell<Formula>;

fn volume(size: [f64; 3]) -> f64 {
    size.iter().product()
}

/// What `B` stands out of member 0 by.
fn proud() -> f64 {
    B[0] * B[1] * (B[2] - A[2])
}

/// Where the family's first member stands.
const AT: [f64; 3] = [0.5, 0.0, 0.0];

/// A world with a family of three boxes off the origin, a box that meets
/// member 0, and a box beside them; nothing in the product.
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
    let doc = drawn::pinned(doc, a, &drawn::translated(AT));
    let (doc, b) = common::world_copy(&doc, b, tol);
    let doc = drawn::pinned(doc, b, &drawn::translated(AT));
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
    Spell::all(BodyRead::plain(read))
}

fn member(family: RecipeNodeId, at: i64) -> BodyRead<Formula> {
    viewer::combine::member_read(family, &[at])
}

/// `doc` with a `⊔` of `members`.
fn listing(
    doc: &Doc<ProfileProgram>,
    members: Bodies<Formula>,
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
type Rows = Vec<(RecipeNodeId, viewer::world::Covers, bool)>;

fn listed(doc: &Doc<ProfileProgram>) -> Rows {
    viewer::lists::of_the_product(doc)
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
            let members = viewer::world::members_of(doc, drawn.node).map_or(1, |all| all.len());
            let several = members * doc.outputs(drawn.node).len();
            (0u32..)
                .take(several)
                .any(|body| drawn.covers.covers(body) && picture.is_outside(drawn.node, body))
        })
        .map(|drawn| drawn.node)
        .filter(|&node| doc.node_space(node) == Some(VarId::WORLD))
        .collect()
}

/// How many times the product shows each body, through its lists and the
/// copies of them: a body in two placed lists is there twice.
fn times_shown(doc: &Doc<ProfileProgram>) -> BTreeMap<(RecipeNodeId, u32), usize> {
    let is_list = |at| matches!(doc.node(at), Some(Node::Assemble { .. }));
    common::times_in_the_product(doc, |at| {
        let copied = doc.copied_read(at);
        let copied = copied.and_then(|read| doc.operation_of(doc.through_sources(read).read));
        is_list(at) || copied.is_some_and(is_list)
    })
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
    let most = times_shown(&before).into_values().max();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{what}: {:?}", outcome.refusal);
    session.pump();
    let made = outcome.made;
    let want = match out {
        Out::Nothing => None,
        Out::Made => Some(made.expect("it makes a body")),
        Out::Node(node) => Some(node),
    };
    let now = times_shown(session.committed_doc()).into_values().max();
    assert!(
        now <= most.max(Some(1)),
        "{what}: a body is in the product {now:?} times"
    );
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
                // Read a member at a time, the family stays, less them all.
                let made = whole(made.expect("a union"));
                let none = viewer::world::Covers::AllBut([0, 1, 2].into());
                let want = if form == "its members" {
                    vec![made]
                } else {
                    vec![(family, none, false), made]
                };
                holds(doc, &want, &what);
            },
        );
    }
}

/// **Each member cut takes the family's place too**: the results are a
/// family, spliced in, and a split's are two, its upper halves and its
/// lower. A mirror's image stands beside the member it is of, so the family
/// stays. Red if the uncut family stays in the product under its cut
/// members or their halves.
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
            let made = made.expect("a cut");
            let want = if form == "its members" {
                (0..3).map(|at| only(made, at)).collect()
            } else {
                vec![whole(made)]
            };
            assert_eq!(got, want, "{form}: cut");
        });
        let plane = common::cut_across(&session, beside, A[2] / 2.0);
        let each = |plane| {
            SessionOp::EachMember(EachMember::Split {
                target: family.into(),
                plane,
            })
        };
        let all_of_it = 3.0 * volume(A) + more;
        let before = listed(session.committed_doc());
        let split = each(plane.clone());
        pressed(
            &mut session,
            split,
            form,
            all_of_it,
            Out::Nothing,
            |doc, made| {
                let mut got = listed(doc);
                got.retain(|entry| *entry != whole(beside));
                let made = made.expect("a split");
                let half = |at, port| viewer::world::half_body(at, port);
                let of = |bodies: Vec<u32>| {
                    let covers = viewer::world::Covers::Only(bodies.into_iter().collect());
                    (made, covers, false)
                };
                let want = if form == "its members" {
                    (0..3)
                        .flat_map(|at| [0, 1].map(|port| of(vec![half(at, port)])))
                        .collect()
                } else {
                    [0, 1]
                        .map(|port| of((0..3).map(|at| half(at, port)).collect()))
                        .to_vec()
                };
                assert_eq!(got, want, "{form}: split");
            },
        );
        let mirror = SessionOp::EachMember(EachMember::Mirror {
            body: family.into(),
            plane,
        });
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

/// **The halves of each member split stay what their list held**, whatever
/// comes after: a row whole, less a member, and written out, and a grid of
/// two keys. A larger count adds the new member's halves where the list
/// would have added the member; the document saved and opened again shows
/// the same; an undo takes the split back exactly; and with the split
/// deleted its halves go from the list and nothing else does, since a half
/// continues no body (`crates/editor-core/REFERENCES.md`, DM6), as with a
/// split of one body. By volume, which a split does not change.
///
/// Red if a half is lost, doubled, or brought in for a member that the list
/// left out, by the split or by anything after it.
#[test]
fn the_halves_of_each_member_follow_their_list() {
    let tol = Tol::witness();
    let stage = stage();
    let (row, one_box) = (stage.family, volume(A));
    let less = |node: RecipeNodeId, key: Vec<Formula>| {
        Spell::less(BodyRead::plain(Operand::from(node)), vec![key])
    };
    let mut gridded = common::inline_without_door(stage.doc.clone(), tol);
    gridded.pump();
    let grid = session_insert(&mut gridded, self::row(row.into(), TargetAxis::Y, 2, 0.2));
    let gridded = gridded.committed_doc().clone();
    let first = vec![Formula::count(0)];
    // The document, the family split, the list, and how many boxes it holds
    // before and after the row has one more.
    let cases = [
        ("the row", &stage.doc, row, vec![all(row)], 3.0, 4.0),
        (
            "less one",
            &stage.doc,
            row,
            vec![less(row, first)],
            2.0,
            3.0,
        ),
        (
            "written out",
            &stage.doc,
            row,
            vec![Spell::One(member(row, 1)), Spell::One(member(row, 2))],
            2.0,
            2.0,
        ),
        ("a grid", &gridded, grid, vec![all(grid)], 6.0, 8.0),
        (
            "a grid less one",
            &gridded,
            grid,
            vec![less(grid, vec![Formula::count(1), Formula::count(1)])],
            5.0,
            7.0,
        ),
    ];
    for (what, doc, family, entries, now, later) in cases {
        let entries = entries.into_iter().chain([one(stage.beside)]).collect();
        let (doc, list) = listing(doc, Bodies::Spelled(entries));
        let mut session = making(&doc, list.into());
        let holds = |session: &DocSession, boxes: f64, when: &str| {
            let got = product_volume(session, what);
            let want = boxes * one_box + volume(D);
            assert!(near(got, want), "{what}, {when}: {got}, not {want}");
        };
        holds(&session, now, "the premise");
        let before = session.committed_doc().clone();
        let plane = common::cut_across(&session, stage.beside, A[2] / 2.0);
        let split = SessionOp::EachMember(EachMember::Split {
            target: family.into(),
            plane,
        });
        let split = session_insert(&mut session, split);
        session.pump();
        holds(&session, now, "split");
        let mut halves = listed(session.committed_doc());
        assert_eq!(halves.pop(), Some(whole(stage.beside)), "{what}");
        assert!(halves.iter().all(|(node, ..)| *node == split), "{what}");
        let bodies = |rows: &Rows| -> usize {
            let within = |covers: &viewer::world::Covers| covers.within(64).len();
            rows.iter().map(|(_, covers, _)| within(covers)).sum()
        };
        assert!(near(bodies(&halves) as f64, 2.0 * now), "{what}: two each");

        let dir = common::tempdir("halves");
        let path = dir.join("halves.pncad");
        let saved = session.perform(SessionOp::Save(path.clone()));
        assert!(saved.refusal.is_none(), "{what}: {:?}", saved.refusal);
        let mut opened = common::inline_without_door(Doc::empty_derived("elsewhere", tol), tol);
        opened.perform(SessionOp::Open(path));
        opened.pump();
        assert!(opened.committed_doc().bit_eq(session.committed_doc()));
        let mut shown = listed(opened.committed_doc());
        shown.pop();
        assert_eq!(shown, halves, "{what}: opened");
        holds(&opened, now, "opened");
        std::fs::remove_dir_all(&dir).expect("the folder goes");

        let outcome = session.perform(SessionOp::DeleteNode { node: split });
        assert!(outcome.refusal.is_none(), "{what}: {:?}", outcome.refusal);
        session.pump();
        holds(&session, 0.0, "the split deleted");
        for _ in 0..2 {
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
        }
        session.pump();
        assert!(session.committed_doc().bit_eq(&before), "{what}: undone");
        assert!(session.perform(SessionOp::Redo).refusal.is_none());
        session.pump();

        let doc = session.committed_doc();
        // A grid's row reads the variable that the grid does.
        let count = match doc.var_named("copies") {
            Some(copies) => copies,
            None => common::family_index(doc, row),
        };
        let value = viewer::props::SlotValue::Count(4);
        let typed = session.perform(SessionOp::SetVariable { var: count, value });
        assert!(typed.refusal.is_none(), "{what}: {:?}", typed.refusal);
        session.pump();
        holds(&session, later, "one member more");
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

/// The entry that shows `family` without its member `body`.
fn less(family: RecipeNodeId, body: u32) -> (RecipeNodeId, viewer::world::Covers, bool) {
    (family, viewer::world::Covers::AllBut([body].into()), false)
}

/// What the product lists once an operation has made `made` of member
/// `at` of the family, by the way it showed the family (`form`,
/// [`shown_whole`]).
fn with_one_made(
    stage: &Stage,
    form: &str,
    at: u32,
    made: RecipeNodeId,
) -> Vec<(RecipeNodeId, viewer::world::Covers, bool)> {
    let rest = less(stage.family, at);
    match form {
        "a splice" => vec![whole(stage.beside), rest, whole(made)],
        "its members" => (0..3)
            .map(|body| match body == at {
                true => whole(made),
                false => only(stage.family, body),
            })
            .chain([whole(stage.beside)])
            .collect(),
        _ => vec![rest, whole(made)],
    }
}

/// **An operation that reads one member takes that member's place, and
/// the others stay**: where the list shows the family whole it goes on
/// showing the family, less that member, and where it writes the members
/// out, that member's entry is the result's. Red if the member stays in the
/// product under the result, or another goes with it.
#[test]
fn an_operation_on_one_member_keeps_the_others() {
    let stage = stage();
    let family = stage.family;
    for (form, mut session, with) in shown_whole(&stage) {
        let more = if with { volume(D) } else { 0.0 };
        for (what, op, left) in on_member_one(&session, family) {
            let what = format!("{form}: {what}");
            let want = 2.0 * volume(A) + left + more;
            pressed(&mut session, op, &what, want, Out::Nothing, |doc, made| {
                let want = with_one_made(&stage, form, 1, made.expect("a feature"));
                assert_eq!(listed(doc), want, "{what}");
            });
        }
    }
}

/// [`on_member`] 1.
fn on_member_one(
    session: &DocSession,
    family: RecipeNodeId,
) -> Vec<(&'static str, SessionOp, f64)> {
    on_member(session, family, 1)
}

/// A chamfer of one edge of member `at`, and a shell of it opened at one
/// face, each with the volume it leaves.
fn on_member(
    session: &DocSession,
    family: RecipeNodeId,
    at: u32,
) -> Vec<(&'static str, SessionOp, f64)> {
    let ev = session.evaluation().expect("landed");
    let of_it = |name: &pncad::prelude::StableName| {
        let read = session
            .committed_doc()
            .output(family, 0)
            .expect("the family");
        pncad::select::member_entity(ev, read, name).is_some_and(|(key, _)| key == [at])
    };
    let faces = pncad::select::all_faces(ev, family);
    let cap = faces
        .into_iter()
        .find(|name| of_it(name) && format!("{name:?}").contains("Cap(End)"))
        .expect("the member's end cap");
    let edges = pncad::select::all_edges(ev, family);
    let upright = edges
        .into_iter()
        .find(|name| of_it(name) && format!("{name:?}").contains("LateralEdge"))
        .expect("the member's upright edge");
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
            let entries = viewer::lists::of_the_product(doc).into_iter();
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
    let list = viewer::lists::of_the_product(making(&doc, last_list(&doc).into()).committed_doc());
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
    let read = &viewer::lists::of_the_product(session.committed_doc())[0].reads;
    let seen = viewer::lists::shows(session.committed_doc(), RecipeNodeId::WORLD, read);
    assert_eq!(seen.expect("a body").node, copy, "the product shows it");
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
        let entries = viewer::lists::of_the_product(session.committed_doc()).into_iter();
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
        let entries = viewer::lists::of_the_product(doc).into_iter();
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

/// Whether the product shows body `body` of what `var` reads, or any of it.
fn in_product(doc: &Doc<ProfileProgram>, var: VarId, body: Option<u32>) -> bool {
    viewer::group::in_product(doc, var).is_some_and(|listed| listed.shows(doc, body))
}

/// Presses `op`, which lands.
fn lands(session: &mut DocSession, op: SessionOp, what: &str) {
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{what}: {:?}", out.refusal);
    session.pump();
}

/// What the button that adds `body` of `node` says, which is live.
fn add_label(session: &mut DocSession, node: RecipeNodeId, body: Option<u32>) -> String {
    let act = session.tried_out(|session| session.product_act(node, body));
    let act = act.answer.expect("the button");
    assert_eq!(act.held, None, "{body:?}: the button is live");
    act.label
}

/// The members of `family` that the product shows.
fn members_in(session: &DocSession, family: RecipeNodeId, count: u32) -> Vec<u32> {
    let doc = session.committed_doc();
    let var = doc.output(family, 0).expect("a family");
    (0..count)
        .filter(|&at| in_product(doc, var, Some(at)))
        .collect()
}

/// **An add of one member adds that one, where the product lists none of its
/// family**: never in it, each taken out by hand, or written out and the last
/// one taken. The button names the member, and the graph's the pattern, each
/// way. Red if the pattern comes whole.
#[test]
fn an_add_of_one_member_brings_that_one_alone() {
    let stage = stage();
    let family = stage.family;
    let take = |body| SessionOp::TakeFromProduct { node: family, body };
    let add = |body| SessionOp::AddToProduct { node: family, body };
    let empty = {
        let mut session = common::inline_without_door(stage.doc.clone(), Tol::witness());
        session.pump();
        session
    };
    let emptied = {
        let mut session = making(&stage.doc, family.into());
        for body in 0..3 {
            lands(&mut session, take(Some(body)), "taken");
        }
        assert_eq!(session.committed_doc().product(), None, "none is left");
        session
    };
    let written = {
        let entries = vec![Spell::One(member(family, 1)), one(stage.beside)];
        let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries));
        let mut session = making(&doc, list.into());
        lands(&mut session, take(Some(1)), "taken");
        session
    };
    let beside = making(&stage.doc, stage.beside.into());
    let cases = [
        ("never in", empty, 0.0),
        ("each taken out", emptied, 0.0),
        ("written out, and taken", written, volume(D)),
        ("beside another", beside, volume(D)),
    ];
    for (what, mut session, more) in cases {
        let member = add_label(&mut session, family, Some(1));
        let pattern = add_label(&mut session, family, None);
        assert!(member.contains("[1]"), "{what}: {member}");
        assert!(!pattern.contains("[1]") && member != pattern, "{pattern}");
        lands(&mut session, add(Some(1)), what);
        assert_eq!(members_in(&session, family, 3), [1], "{what}");
        assert!(near(product_volume(&session, what), volume(A) + more));
        // One more, beside the first; and out again, each way named.
        lands(&mut session, add(Some(2)), what);
        assert_eq!(members_in(&session, family, 3), [1, 2], "{what}");
        let doc = session.committed_doc();
        let var = doc.output(family, 0).expect("a family");
        let [one, all] = [Some(2), None].map(|body| viewer::group::take_out_label(doc, var, body));
        assert!(one.contains("[2]"), "{one}");
        assert!(
            !all.contains("[2]") && all != "Take out of the product",
            "{all}"
        );
        lands(&mut session, take(Some(2)), what);
        lands(&mut session, take(Some(1)), what);
        assert_eq!(members_in(&session, family, 3), [0; 0], "{what}");
        lands(&mut session, add(None), what);
        assert_eq!(members_in(&session, family, 3), [0, 1, 2], "{what}: whole");
    }
}

/// **An add of a member that a feature still reads says so**: it comes in
/// beside what the feature made of it. Red if its button reads as any other
/// member's.
#[test]
fn an_add_of_a_used_member_says_what_it_stands_beside() {
    let stage = stage();
    let family = stage.family;
    let mut session = making(&stage.doc, family.into());
    let press = combine(
        &session,
        BooleanSpec::Union(vec![member(family, 1), stage.b.into()]),
    );
    lands(&mut session, press, "united");
    lands(
        &mut session,
        SessionOp::TakeFromProduct {
            node: family,
            body: Some(0),
        },
        "taken",
    );
    let [used, free] = [1, 0].map(|at| add_label(&mut session, family, Some(at)));
    assert!(used.contains("beside") && used.contains("Union"), "{used}");
    assert!(!free.contains("beside"), "{free}");
}

/// **A key that names no member any more goes with an add**: member 2 out
/// and the count brought down to two, the product fails, and the add of
/// another member mends it. Red if the key stays.
#[test]
fn an_add_drops_a_key_past_the_count() {
    let stage = stage();
    let family = stage.family;
    let less = Spell::less(
        BodyRead::plain(family),
        [0, 2].map(|at| vec![Formula::count(at)]).to_vec(),
    );
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(vec![one(stage.beside), less]));
    let doc = pncad::document::apply(
        &doc,
        &DocEdit::SetProduct {
            product: Some(list.into()),
        },
        Tol::witness(),
    );
    let doc = recounted(&doc.expect("the slot").doc, family, 2);
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    let add = SessionOp::AddToProduct {
        node: family,
        body: Some(0),
    };
    lands(&mut session, add, "an add past the count");
    let shown = product_volume(&session, "mended");
    assert!(near(shown, 2.0 * volume(A) + volume(D)), "{shown}");
}

/// A family of three and a box beside it, in a space of their own, that a
/// `⊔` lists; `copies` world copies of that, the first the product's; and a
/// box standing in each member. The document, the family, the `⊔`, the box
/// beside, the tools and the first copy.
fn grouped(copies: usize) -> (Doc<ProfileProgram>, [RecipeNodeId; 4], [RecipeNodeId; 3]) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("grouped", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let d = common::xy_box_in(&mut session, D);
    let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    session.pump();
    let mut doc = session.committed_doc().clone();
    let space = doc.node_space(across).expect("a space");
    let mut stand = |at: [f64; 3]| {
        let bundle = pncad::document::stand().bundle();
        let node = Node::place(BodyRead::plain(d), Operand::Var(space), bundle);
        let (next, copy) = common::inserted(&doc, node, tol);
        doc = drawn::pinned(next, copy, &drawn::translated(at));
        copy
    };
    let beside = stand([0.0, 0.2, 0.0]);
    let tools = [0.0, 1.0, 2.0].map(|at| stand([STEP * at, 0.0, 0.0]));
    let entries = vec![all(across), one(beside)];
    let (mut doc, list) = listing(&doc, Bodies::Spelled(entries));
    let mut first = None;
    for _ in 0..copies {
        let (next, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
        doc = next;
        first.get_or_insert(copy);
    }
    let copy = first.expect("a copy");
    (doc, [across, list, beside, copy], tools)
}

/// **A family used up in a group comes back**, beside another body of the
/// group: by unions that are deleted, back into the group's list; and by
/// hand, as what a person adds. Red if the button is greyed.
#[test]
fn a_family_used_up_in_a_group_comes_back() {
    let (doc, [across, list, _, copy], tools) = grouped(1);
    for by_hand in [false, true] {
        let mut session = making(&doc, copy.into());
        let whole = 3.0 * volume(A) + volume(D);
        assert!(near(product_volume(&session, "the premise"), whole));
        if by_hand {
            for at in 0..3 {
                let body = Some(at);
                let take = SessionOp::TakeFromProduct { node: across, body };
                lands(&mut session, take, "by hand");
            }
        } else {
            let made = [0usize, 1, 2].map(|at| {
                let picks = vec![member(across, at as i64), tools[at].into()];
                let press = combine(&session, BooleanSpec::Union(picks));
                let made = session_insert(&mut session, press);
                session.pump();
                made
            });
            for node in made {
                lands(&mut session, SessionOp::DeleteNode { node }, "deleted");
            }
        }
        assert!(near(product_volume(&session, "used up"), volume(D)));
        let entries = viewer::lists::entries(session.committed_doc(), list);
        assert_eq!(entries.len(), if by_hand { 1 } else { 2 }, "{by_hand}");
        let used_up = session.committed_doc().clone();
        let held = viewer::lists::of_the_product(&used_up).len();
        for (body, count) in [(Some(1), 1.0), (None, 3.0)] {
            let mut session = common::inline_without_door(used_up.clone(), Tol::witness());
            session.pump();
            let label = add_label(&mut session, across, body);
            assert_eq!(label.contains("[1]"), body.is_some(), "{label}");
            let add = SessionOp::AddToProduct { node: across, body };
            lands(&mut session, add, "added back");
            let shown = product_volume(&session, "added back");
            let want = count * volume(A) + volume(D);
            assert!(near(shown, want), "{by_hand} {body:?}: {shown}");
            let want: Vec<u32> = body.map_or(vec![0, 1, 2], |at| vec![at]);
            assert_eq!(members_in(&session, across, 3), want, "{by_hand}");
            // Back in the group's list, or beside the group.
            let doc = session.committed_doc();
            let product = viewer::lists::of_the_product(doc).len();
            assert_eq!(product, held + usize::from(by_hand), "{body:?}");
            let entries = viewer::lists::entries(doc, list).len();
            assert_eq!(entries, if by_hand { 1 } else { 2 }, "{body:?}");
        }
    }
}

/// **A family in a space of its own, in no group, comes in**, whole or one
/// member of it: moved there where nothing in its space reads it, and else
/// as a group of one, since no one placement copies a family. Red if the
/// press would place it.
#[test]
fn a_family_in_no_group_comes_in() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("apart", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    session.pump();
    let apart = session.committed_doc().clone();
    let space = apart.node_space(across).expect("a space");
    let bundle = pncad::document::stand().bundle();
    let tool = Node::place(BodyRead::plain(a), Operand::Var(space), bundle);
    let (read_there, tool) = common::inserted(&apart, tool, tol);
    let read_there = drawn::pinned(read_there, tool, &drawn::translated([0.0; 3]));
    let mut session = common::inline_without_door(read_there, tol);
    session.pump();
    let press = combine(
        &session,
        BooleanSpec::Union(vec![member(across, 0), tool.into()]),
    );
    session_insert(&mut session, press);
    let read_there = session.committed_doc().clone();
    for (doc, body, want) in [
        (&apart, None, vec![0u32, 1, 2]),
        (&apart, Some(1), vec![1]),
        (&read_there, None, vec![1, 2]),
        (&read_there, Some(1), vec![1]),
    ] {
        let mut session = common::inline_without_door(doc.clone(), tol);
        session.pump();
        assert_eq!(members_in(&session, across, 3), [0u32; 0], "the premise");
        let label = add_label(&mut session, across, body);
        assert_eq!(label.contains("[1]"), body.is_some(), "{label}");
        let add = SessionOp::AddToProduct { node: across, body };
        lands(&mut session, add, "added");
        assert_eq!(members_in(&session, across, 3), want, "{label}");
        let shown = product_volume(&session, "added");
        assert!(near(shown, want.len() as f64 * volume(A)), "{shown}");
    }
}

/// What the button that adds `body` of `node` says, and why it is held.
fn add_held(session: &mut DocSession, node: RecipeNodeId, body: Option<u32>) -> Option<String> {
    let act = session.tried_out(|session| session.product_act(node, body));
    act.answer.expect("the button").held
}

/// **A copy of one member is that member's, and none of the pattern**: a
/// small box that the product has is united with member 1 of a pattern in
/// its own space, which puts a copy of member 1 in the world. Each other
/// member then comes in, and the pattern comes in without member 1. The
/// button of member 1 says what uses it, and once its copy is in the product
/// the member is not added again. Red if a press lands and adds nothing, or
/// brings member 1 with the pattern.
#[test]
fn a_member_with_a_copy_in_the_world_stands_for_itself_alone() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("placed", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let d = common::xy_box_in(&mut session, D);
    let xs = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    session.pump();
    let add = |node, body| SessionOp::AddToProduct { node, body };
    lands(&mut session, add(d, None), "the small box");
    let small = viewer::world::product_reads(session.committed_doc())[0];
    let union = combine(
        &session,
        BooleanSpec::Union(vec![Operand::Var(small).into(), member(xs, 1)]),
    );
    let union = session_insert(&mut session, union);
    session.pump();
    let before = product_volume(&session, "united");
    let used = session.committed_doc().clone();
    for (body, count) in [(Some(0), 1.0), (Some(2), 1.0), (Some(1), 1.0), (None, 2.0)] {
        let mut session = common::inline_without_door(used.clone(), tol);
        session.pump();
        let label = add_label(&mut session, xs, body);
        assert_eq!(label.contains("which uses it"), body == Some(1), "{label}");
        lands(&mut session, add(xs, body), "added");
        let shown = product_volume(&session, "added") - before;
        assert!(near(shown, count * volume(A)), "{body:?}: {shown}");
        if body != Some(1) {
            let want = body.map_or(vec![0, 2], |at| vec![at]);
            assert_eq!(members_in(&session, xs, 3), want);
        }
        if body == Some(0) {
            lands(&mut session, add(xs, None), "the rest");
            let shown = product_volume(&session, "the rest") - before;
            assert!(near(shown, 2.0 * volume(A)), "the rest: {shown}");
        }
        assert!(add_held(&mut session, xs, body).is_some(), "{body:?}: once");
        let stood = session.committed_doc().clone();
        assert!(session.perform(add(xs, body)).refusal.is_some());
        assert!(session.committed_doc().bit_eq(&stood), "{body:?}: once");
    }
    // The union gone, its copy of member 1 is no part of the product, and
    // the pattern comes in whole; or, with that copy added, without member 1.
    for copy_first in [false, true] {
        let mut session = common::inline_without_door(used.clone(), tol);
        session.pump();
        let delete = SessionOp::DeleteNode { node: union };
        lands(&mut session, delete, "deleted");
        if copy_first {
            lands(&mut session, add(xs, Some(1)), "the copy");
        }
        lands(&mut session, add(xs, None), "whole");
        let shown = product_volume(&session, "whole");
        assert!(near(shown, 3.0 * volume(A)), "{copy_first}: {shown}");
        let want = if copy_first {
            vec![0, 2]
        } else {
            vec![0, 1, 2]
        };
        assert_eq!(members_in(&session, xs, 3), want);
    }
}

/// A pattern of three whose own space reads it: member 0 is united there with
/// a body of its size. The product is empty.
fn used_in_its_space() -> (Doc<ProfileProgram>, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("apart", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let xs = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    session.pump();
    let space = session.committed_doc().node_space(xs).expect("a space");
    let bundle = pncad::document::stand().bundle();
    let tool = Node::place(BodyRead::plain(a), Operand::Var(space), bundle);
    let (doc, tool) = common::inserted(session.committed_doc(), tool, tol);
    let doc = drawn::pinned(doc, tool, &drawn::translated([0.0; 3]));
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let union = combine(
        &session,
        BooleanSpec::Union(vec![member(xs, 0), tool.into()]),
    );
    session_insert(&mut session, union);
    (session.committed_doc().clone(), xs)
}

/// **What one press left does not come in by another**: of a pattern that
/// its own space reads, one member is added and taken out, and another one
/// added. Red if the first comes back too, or the union that uses it.
#[test]
fn a_member_added_after_another_was_taken_out_comes_alone() {
    let tol = Tol::witness();
    let (start, xs) = used_in_its_space();
    for (first, then) in [(0, Some(1)), (1, Some(2)), (2, Some(2)), (1, None)] {
        let mut session = common::inline_without_door(start.clone(), tol);
        session.pump();
        let body = Some(first);
        let node = xs;
        lands(
            &mut session,
            SessionOp::AddToProduct { node, body },
            "first",
        );
        assert_eq!(members_in(&session, xs, 3), [first]);
        lands(
            &mut session,
            SessionOp::TakeFromProduct { node, body },
            "out",
        );
        lands(
            &mut session,
            SessionOp::AddToProduct { node, body: then },
            "then",
        );
        let want = then.map_or(vec![1, 2], |at| vec![at]);
        assert_eq!(members_in(&session, xs, 3), want, "{first}, {then:?}");
        let shown = product_volume(&session, "then");
        assert!(near(shown, want.len() as f64 * volume(A)), "{shown}");
    }
}

/// **An add of what is in the product is held as that, and moves nothing**,
/// also where a feature uses a member that is in it, or the world still has
/// the copy that an earlier press made of one member. Of the pattern, of which
/// member 0 is in a union alone, it says that. Red if it brings the union in
/// place of member 0, or says that mated bodies stand apart.
#[test]
fn an_add_of_a_member_that_is_in_is_held() {
    let (start, xs) = used_in_its_space();
    let add = |body| SessionOp::AddToProduct { node: xs, body };
    let take = |body| SessionOp::TakeFromProduct { node: xs, body };
    let (one, two) = (Some(1), Some(2));
    for (presses, held) in [
        (vec![add(None), add(Some(0))], vec![Some(0), one, two]),
        (vec![add(Some(0))], vec![Some(0)]),
        (
            vec![add(one), take(one), add(two), add(one)],
            vec![one, two, None],
        ),
    ] {
        let mut session = common::inline_without_door(start.clone(), Tol::witness());
        session.pump();
        for press in presses {
            lands(&mut session, press, "a press");
        }
        let stood = session.committed_doc().clone();
        for body in held {
            let why = add_held(&mut session, xs, body).expect("it is in");
            let there = why.ends_with("in the product already");
            let used = why.starts_with("member 0 of ") && why.contains("used by Union");
            assert!(if body.is_some() { there } else { used }, "{body:?}: {why}");
            assert!(session.perform(add(body)).refusal.is_some());
            assert!(session.committed_doc().bit_eq(&stood), "{body:?}");
        }
    }
}

/// **A pattern of a pattern has the first one's members**, each where it
/// stands, and so has a copy of each member: what the product has of either
/// is not added again. Of a grid with one body in the product, the members
/// that it does not show come in. Red if a member is in the product twice.
#[test]
fn a_grid_has_the_members_of_its_row() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("grid", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let xs = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    session.pump();
    let each = placed_each(session.committed_doc(), xs);
    let each = (each.clone(), *each.ids().last().expect("the copies"));
    let grid = session_insert(&mut session, row(xs.into(), TargetAxis::Y, 2, STEP));
    let grid = (session.committed_doc().clone(), grid);
    let add = |node, body| SessionOp::AddToProduct { node, body };
    // The body of the grid that comes in, the members that it shows, and how
    // many bodies there are once the row is added.
    for (what, (doc, of), first, has, then) in [
        ("grid", &grid, None, vec![0, 1, 2], 6.0),
        ("its body [2, 0]", &grid, Some(4), vec![2], 3.0),
        ("its body [2, 1]", &grid, Some(5), vec![], 4.0),
        ("copies", &each, None, vec![0, 1, 2], 3.0),
    ] {
        let mut session = common::inline_without_door(doc.clone(), tol);
        session.pump();
        lands(&mut session, add(*of, first), what);
        for at in 0..3 {
            let why = add_held(&mut session, xs, Some(at));
            assert_eq!(why.is_some(), has.contains(&at), "{what}: {at}: {why:?}");
        }
        let why = add_held(&mut session, xs, None);
        assert_eq!(why.is_some(), has.len() == 3, "{what}: {why:?}");
        if why.is_none() {
            lands(&mut session, add(xs, None), what);
        }
        let shown = product_volume(&session, what);
        assert!(near(shown, then * volume(A)), "{what}: {shown}");
    }
    // One member asked for, of copies that the product does not have.
    let mut session = common::inline_without_door(each.0, tol);
    session.pump();
    lands(&mut session, add(xs, Some(1)), "one copy");
    let shown = product_volume(&session, "one copy");
    assert!(near(shown, volume(A)), "one copy: {shown}");
}

/// **An add of a pattern beside a union that reads all of it says so**, of
/// one member and of the whole. Red if the button leaves the union out.
#[test]
fn an_add_of_a_used_pattern_says_what_it_stands_beside() {
    let stage = stage();
    let xs = stage.family;
    let mut session = making(&stage.doc, xs.into());
    let union = combine(
        &session,
        BooleanSpec::Union(vec![BodyRead::plain(xs), stage.b.into()]),
    );
    session_insert(&mut session, union);
    session.pump();
    for body in [None, Some(1)] {
        let label = add_label(&mut session, xs, body);
        assert!(
            label.ends_with("to the product beside Union, which uses it"),
            "{label}"
        );
    }
}

/// **An add of the pattern follows its count, whatever of it was in**: the
/// members listed one by one go into one entry, where the first of them
/// stood, in the product's own list and in a group's, whether or not the
/// product has the group. Red if the others are written out one by one, so
/// that a larger count adds nothing.
#[test]
fn an_add_of_the_pattern_follows_its_count() {
    let tol = Tol::witness();
    let at_four = |session: &DocSession, family| {
        let doc = recounted(session.committed_doc(), family, 4);
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        product_volume(&session, "at a count of 4")
    };
    let alone = |family, at| Spell::One(member(family, at));

    let stage = stage();
    let family = stage.family;
    let entries = vec![alone(family, 1), one(stage.beside), alone(family, 0)];
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries));
    let mut session = making(&doc, list.into());
    let add = |node| SessionOp::AddToProduct { node, body: None };
    let label = add_label(&mut session, family, None);
    assert!(label.contains("the rest of"), "{label}");
    lands(&mut session, add(family), "the rest");
    let want = vec![whole(family), whole(stage.beside)];
    assert_eq!(listed(session.committed_doc()), want);
    let got = at_four(&session, family);
    assert!(near(got, 4.0 * volume(A) + volume(D)), "the world: {got}");

    let (doc, [across, list, beside, copy], _) = grouped(1);
    let edit = DocEdit::SetMembers {
        node: list,
        members: Bodies::Spelled(vec![one(beside), alone(across, 1)]),
    };
    let doc = pncad::document::apply(&doc, &edit, tol)
        .expect("the list")
        .doc;
    for held in [true, false] {
        let mut session = if held {
            making(&doc, copy.into())
        } else {
            common::inline_without_door(doc.clone(), tol)
        };
        session.pump();
        let label = add_label(&mut session, across, None);
        // Member 1 stands in the world already, by the group's copy.
        let added = label.rsplit(" and add ").next().expect("the act");
        assert!(!added.contains("[1]"), "{held}: {label}");
        lands(&mut session, add(across), "the pattern");
        let now = viewer::lists::entries(session.committed_doc(), list);
        assert_eq!(now.len(), 2, "{held}");
        assert_eq!(members_in(&session, across, 3), [0, 1, 2], "{held}");
        let got = at_four(&session, across);
        assert!(near(got, 4.0 * volume(A) + volume(D)), "{held}: {got}");
    }
}

/// **A list that reads a member past the count is mended by the presses at
/// hand**: member 2 alone is listed, and the count falls to 2, which fails
/// the product. The pattern can be taken out, and an add of a member that is
/// there takes the dead entry with it. Red if the product stays failed.
#[test]
fn a_member_past_the_count_can_be_taken_out() {
    let tol = Tol::witness();
    let stage = stage();
    let node = stage.family;
    let entries = vec![Spell::One(member(node, 2)), one(stage.beside)];
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries));
    let session = making(&doc, list.into());
    let doc = recounted(session.committed_doc(), node, 2);
    let var = doc.output(node, 0).expect("a family");
    assert!(in_product(&doc, var, None), "the control offers to take it");
    let take = SessionOp::TakeFromProduct { node, body: None };
    let add = |body| SessionOp::AddToProduct { node, body };
    for (press, count) in [(take, 0.0), (add(Some(0)), 1.0), (add(None), 2.0)] {
        let mut session = common::inline_without_door(doc.clone(), tol);
        session.pump();
        let (at, ev) = session.landed_pair().expect("landed");
        assert!(pncad::document::product(at, ev, tol).is_err(), "it fails");
        lands(&mut session, press, "mended");
        let shown = product_volume(&session, "mended");
        assert!(near(shown, count * volume(A) + volume(D)), "{shown}");
    }
}

/// **A pattern that features have used up has nothing to add**: in a group,
/// whose list keeps its entry, and where no list has it. The button is held,
/// and the press changes nothing. It says that the product has it only where
/// the product shows what those features made, and else names them. Red if the
/// door is asked instead.
#[test]
fn a_pattern_used_up_by_features_is_not_added() {
    let refused = |session: &mut DocSession, node, in_it: bool| {
        assert!(add_held(session, node, None).is_some(), "held");
        let stood = session.committed_doc().clone();
        let add = SessionOp::AddToProduct { node, body: None };
        let refused = session.perform(add).refusal;
        match refused {
            Some(Refusal::InTheProduct { .. }) => assert!(in_it),
            Some(Refusal::UsedUp(used)) => assert!(!in_it && used.by.len() == 3, "{used:?}"),
            other => panic!("{other:?}"),
        }
        assert!(session.committed_doc().bit_eq(&stood));
    };
    let (doc, [across, _, _, copy], tools) = grouped(1);
    let mut session = making(&doc, copy.into());
    for (at, tool) in (0i64..).zip(tools) {
        let picks = vec![member(across, at), tool.into()];
        let press = combine(&session, BooleanSpec::Union(picks));
        session_insert(&mut session, press);
        session.pump();
    }
    refused(&mut session, across, true);

    let stage = stage();
    let family = stage.family;
    let mut session = making(&stage.doc, family.into());
    for at in 0..3 {
        let (_, chamfer, _) = on_member(&session, family, at).remove(0);
        session_insert(&mut session, chamfer);
        session.pump();
    }
    let edit = DocEdit::SetProduct { product: None };
    let doc = pncad::document::apply(session.committed_doc(), &edit, Tol::witness());
    let doc = doc.expect("no product").doc;
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    refused(&mut session, family, false);
}

/// **A pick of the pattern keeps its last member in the group**: the pick
/// names the pattern's piece of the group's copy, and goes on naming what is
/// left of it, until nothing would be. Red if the last one goes, and the pick
/// names a piece that the copy has no more.
#[test]
fn a_pick_of_the_pattern_keeps_its_last_member() {
    let (doc, [across, _, _, copy], _) = grouped(1);
    let var = |node| doc.output(node, 0).expect("a body");
    let pick = Operand::pick(Operand::Var(var(copy)), vec![var(across)]);
    let (doc, _) = listing(&doc, Bodies::Spelled(vec![one(pick)]));
    let mut session = making(&doc, copy.into());
    let take = |body| SessionOp::TakeFromProduct {
        node: across,
        body: Some(body),
    };
    for at in [0, 1] {
        lands(&mut session, take(at), "others stay");
    }
    let held = session.perform(take(2)).refusal;
    assert!(matches!(held, Some(Refusal::PieceRead { .. })), "{held:?}");
}

/// **Of two groups that list a pattern, the one that shows a member says
/// that the product has it**, and gives it up. Red if the first in the
/// document answers, whose list leaves each member out.
#[test]
fn the_group_that_shows_a_member_answers_for_it() {
    let tol = Tol::witness();
    let (doc, [across, list, beside, copy], _) = grouped(1);
    let keys = (0..3).map(|at| vec![Formula::count(at)]).collect();
    let used_up = Spell::less(BodyRead::plain(across), keys);
    let edit = DocEdit::SetMembers {
        node: list,
        members: Bodies::Spelled(vec![used_up, one(beside)]),
    };
    let doc = pncad::document::apply(&doc, &edit, tol)
        .expect("the list")
        .doc;
    let (doc, second) = listing(&doc, Bodies::Spelled(vec![all(across)]));
    let (doc, other) = common::inserted(&doc, common::world_place(second.into()), tol);
    let (doc, both) = listing(&doc, Bodies::Spelled(vec![one(copy), one(other)]));
    let mut session = making(&doc, both.into());
    assert_eq!(members_in(&session, across, 3), [0, 1, 2]);
    let take = SessionOp::TakeFromProduct {
        node: across,
        body: Some(1),
    };
    lands(&mut session, take, "taken");
    assert_eq!(members_in(&session, across, 3), [0, 2]);
}

/// **A name held on a piece of a group holds that member alone**: a shell of
/// the group's copy, open at a face of member 2, keeps member 2 in, and
/// member 1 goes. In a group the world holds twice, the button says that it
/// goes from both. Red if a name on one member stops another, or if the
/// named one goes.
#[test]
fn a_name_on_one_member_of_a_group_holds_no_other() {
    let tol = Tol::witness();
    let (doc, [across, _, _, copy], _) = grouped(2);
    let session = making(&doc, copy.into());
    let ev = session.evaluation().expect("landed");
    let open = pncad::select::all_faces(ev, copy)
        .into_iter()
        .find(|name| {
            viewer::group::body_picked(&doc, copy, Some(0), Some(name)) == (across, Some(2))
        })
        .expect("a face of member 2");
    let shell = Node::shell(BodyRead::plain(copy), len(0.001), vec![open]);
    let doc = common::inserted(session.committed_doc(), shell, tol).0;
    let mut session = making(&doc, copy.into());
    let take = |body| SessionOp::TakeFromProduct {
        node: across,
        body: Some(body),
    };
    let var = doc.output(across, 0).expect("a family");
    let label = viewer::group::take_out_label(session.committed_doc(), var, Some(1));
    assert!(label.contains("[1]") && label.contains(", in "), "{label}");
    let held = session.perform(take(2)).refusal;
    assert!(matches!(held, Some(Refusal::PieceRead { .. })), "{held:?}");
    lands(&mut session, take(1), "no name is on it");
    assert_eq!(members_in(&session, across, 3), [0, 2]);
}

/// **A half of one member of a group is picked and taken as that half**: a
/// family split member by member, both halves listed. Red if a pick answers
/// the member for its half, or if the other half goes along.
#[test]
fn a_half_of_a_member_in_a_group_is_taken_alone() {
    let tol = Tol::witness();
    let (doc, [across, _, beside, _], _) = grouped(1);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let plane = common::cut_across(&session, beside, A[2] / 2.0);
    let split = SessionOp::EachMember(EachMember::Split {
        target: across.into(),
        plane,
    });
    let halves = session_insert(&mut session, split);
    session.pump();
    let entries = [0, 1].map(|port| all(Operand::output(halves, port)));
    let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries.to_vec()));
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let mut session = making(&doc, copy.into());
    let ev = session.evaluation().expect("landed");
    let picked: BTreeSet<_> = pncad::select::all_faces(ev, copy)
        .into_iter()
        .map(|name| viewer::group::body_picked(&doc, copy, Some(0), Some(&name)))
        .collect();
    let every: BTreeSet<_> = (0..6).map(|body| (halves, Some(body))).collect();
    assert_eq!(picked, every, "each half of each member");
    let shown = |session: &DocSession| -> Vec<u32> {
        let doc = session.committed_doc();
        let held = |body: &u32| {
            let port = u32::from(body % 2 == 1);
            let var = doc.output(halves, u8::try_from(port).expect("small"));
            in_product(doc, var.expect("a half"), Some(*body))
        };
        (0..6).filter(held).collect()
    };
    let body = Some(3);
    let whole = product_volume(&session, "whole");
    let take = SessionOp::TakeFromProduct { node: halves, body };
    lands(&mut session, take, "a half");
    assert_eq!(shown(&session), [0, 1, 2, 4, 5]);
    let less = product_volume(&session, "less a half");
    assert!(near(whole - less, volume(A) / 2.0), "{whole} to {less}");
    let add = SessionOp::AddToProduct { node: halves, body };
    lands(&mut session, add, "the half again");
    assert_eq!(shown(&session), [0, 1, 2, 3, 4, 5]);
}

/// **What was taken out of a placed group one by one comes back one by one**,
/// the last one taken included: the halves of a pattern's members, and its
/// members each cut, as the pattern itself does. Each press brings that one
/// and no other, and the other halves stay in the group. Red if the press is
/// refused as several bodies once the group lists none of them.
#[test]
fn halves_and_cut_copies_taken_out_of_a_group_come_back() {
    let tol = Tol::witness();
    // A pattern, its members each split, and each cut by a box that takes a
    // corner of member 0.
    let made = |how: &str| {
        let (mut doc, [across, list, beside, copy], tools) = grouped(1);
        // No other group lists the pattern.
        for id in [copy, list] {
            let edit = DocEdit::DeleteNode { id };
            doc = pncad::document::apply(&doc, &edit, tol).expect("gone").doc;
        }
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        let each = match how {
            "the pattern" => return (session, across, beside),
            "halves" => EachMember::Split {
                target: across.into(),
                plane: common::cut_across(&session, beside, A[2] / 2.0),
            },
            _ => EachMember::Subtract {
                from: across.into(),
                tool: vec![BodyRead::plain(Operand::from(tools[0]))],
                relates: Vec::new(),
            },
        };
        let made = session_insert(&mut session, SessionOp::EachMember(each));
        session.pump();
        (session, made, beside)
    };
    for how in ["the pattern", "halves", "cut copies"] {
        let (session, node, beside) = made(how);
        let half = how == "halves";
        // The first of a member's two halves.
        let body = |member: u32| if half { 2 * member } else { member };
        let mut entries: Vec<Entry> = if half {
            [0, 1].map(|port| all(Operand::output(node, port))).to_vec()
        } else {
            vec![all(node)]
        };
        entries.push(one(beside));
        let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries));
        let (doc, copy) = placed(&doc, list, [0.0, 0.0, 0.3]);
        let mut session = making(&doc, copy.into());
        let mut volumes = vec![product_volume(&session, how)];
        for member in 0..3 {
            let body = Some(body(member));
            lands(&mut session, SessionOp::TakeFromProduct { node, body }, how);
            volumes.push(product_volume(&session, how));
        }
        let left = viewer::lists::entries(session.committed_doc(), list);
        assert_eq!(left.len(), if half { 2 } else { 1 }, "{how}: none is left");
        for (back, member) in [(1, 2), (2, 1), (3, 0)] {
            let body = Some(body(member));
            lands(&mut session, SessionOp::AddToProduct { node, body }, how);
            let shown = product_volume(&session, how);
            let want = volumes[3 - back];
            assert!(near(shown, want), "{how}, {back} back: {shown}, not {want}");
        }
        let after = viewer::lists::entries(session.committed_doc(), list);
        assert_eq!(after, left, "{how}: the others stay in the group");
    }
}

/// **An entry that reads another member in each of its reader's own is no
/// one member's to leave**: a list in the family's binder reads the family at
/// its own index, so it names all three. Red if it goes with one of them.
#[test]
fn a_read_that_names_several_members_stays() {
    let tol = Tol::witness();
    let stage = stage();
    let var = stage.doc.output(stage.family, 0).expect("the family");
    let binder = stage.doc.yielding(var).expect("a binder yields it");
    let own = stage.doc.binder_indices(binder).into_iter();
    let own = own.map(|index| Formula::var(index, pncad::prelude::Dimension::Count));
    let read = BodyRead::indexed(Operand::Var(var), own.collect::<Vec<_>>());
    let members = Bodies::Spelled(vec![Spell::One(read), one(stage.beside)]);
    let (doc, list) = common::inserted(&stage.doc, Node::Assemble { members }, tol);
    let entries = viewer::lists::entries(&doc, list);
    let shown = viewer::lists::shows(&doc, list, &entries[0].reads).expect("a family");
    assert_eq!(
        shown.covers.within(3),
        BTreeSet::from([0, 1, 2]),
        "the premise"
    );
    let left =
        viewer::lists::without_member(&doc, (list, entries), (1, false), &|held| held == var);
    assert_eq!(left, None);
}

/// **Presses at random on one member move that one and no other**: takes and
/// adds of members, unions of them and deletes, from each way a list shows
/// the family. The button names the member, undo gives the document back, and
/// what is saved opens as it was. Red if any press moves another member.
#[test]
fn a_press_on_one_member_moves_that_one_alone() {
    let tol = Tol::witness();
    let stage = stage();
    let family = stage.family;
    let mut pressed = 0;
    for seed in 0..12u64 {
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut below = |n: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 20) % n
        };
        let lists = [
            vec![all(family)],
            vec![one(stage.beside), all(family)],
            vec![Spell::One(member(family, 2)), one(stage.beside)],
            vec![one(stage.beside)],
        ];
        let entries = lists[usize::try_from(seed % 4).expect("small")].clone();
        let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries));
        let mut session = making(&doc, list.into());
        let mut made: Vec<RecipeNodeId> = Vec::new();
        for step in 0..6 {
            let at = u32::try_from(below(3)).expect("small");
            let body = Some(at);
            let was = members_in(&session, family, 3);
            let before = session.committed_doc().clone();
            let what = format!("seed {seed}, step {step}, member {at}, of {was:?}");
            match below(6) {
                0..=3 => {
                    let var = before.output(family, 0).expect("a family");
                    let (op, label) = if was.contains(&at) {
                        let label = viewer::group::take_out_label(&before, var, body);
                        (SessionOp::TakeFromProduct { node: family, body }, label)
                    } else {
                        let label = add_label(&mut session, family, body);
                        (SessionOp::AddToProduct { node: family, body }, label)
                    };
                    assert!(label.contains(&format!("[{at}]")), "{what}: {label}");
                    lands(&mut session, op, &what);
                    let mut want = was.clone();
                    want.retain(|&other| other != at);
                    if want.len() == was.len() {
                        want.push(at);
                        want.sort_unstable();
                    }
                    assert_eq!(members_in(&session, family, 3), want, "{what}");
                    pressed += 1;
                }
                4 => {
                    let picks = vec![member(family, i64::from(at)), stage.b.into()];
                    let offer = session.combine_offer(&BooleanSpec::Union(picks)).op;
                    let Ok(op) = offer else { continue };
                    made.push(session_insert(&mut session, op));
                    session.pump();
                }
                _ => {
                    let Some(node) = made.pop() else { continue };
                    lands(&mut session, SessionOp::DeleteNode { node }, &what);
                }
            }
            let text = pncad::document::save(session.committed_doc(), tol).expect("saves");
            let opened = pncad::document::load(&text, tol).expect("opens");
            assert!(opened.bit_eq(session.committed_doc()), "{what}: the file");
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            assert!(session.committed_doc().bit_eq(&before), "{what}: undo");
            assert!(session.perform(SessionOp::Redo).refusal.is_none());
            assert!(session.committed_doc().bit_eq(&opened), "{what}: redo");
            session.pump();
        }
    }
    assert!(pressed > 30, "{pressed} presses");
}

/// **A member clicked is taken out alone, and added back alone**, however
/// the product shows its family, and the document reads what it read. Red
/// if the family goes with the member, if the member is "in the product
/// already", or if it comes back as an entry beside a family that still
/// leaves it out.
#[test]
fn a_member_clicked_leaves_the_product_and_comes_back_alone() {
    let stage = stage();
    let family = stage.family;
    let take = |body| SessionOp::TakeFromProduct { node: family, body };
    let add = |body| SessionOp::AddToProduct { node: family, body };
    let did = |session: &mut DocSession, op: SessionOp, what: &str| {
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{what}: {:?}", out.refusal);
        session.pump();
    };
    for (form, mut session, with) in shown_whole(&stage) {
        let slot = session.committed_doc().product();
        let stood = listed(session.committed_doc());
        let more = if with { volume(D) } else { 0.0 };
        let var = session.committed_doc().output(family, 0).expect("a family");
        let holds = |session: &DocSession, body| in_product(session.committed_doc(), var, body);
        let label = viewer::group::take_out_label(session.committed_doc(), var, Some(1));
        assert!(
            label.starts_with("Take ") && label.contains("[1]"),
            "{label}"
        );
        did(&mut session, take(Some(1)), form);
        let two = 2.0 * volume(A) + more;
        assert!(near(product_volume(&session, form), two), "{form}: taken");
        assert!(
            !holds(&session, Some(1)) && holds(&session, Some(0)),
            "{form}"
        );
        assert!(holds(&session, None), "{form}: some of it is there");
        let again = session.perform(take(Some(1)));
        assert!(
            matches!(again.refusal, Some(Refusal::NotInTheProduct { .. })),
            "{form}: {:?}",
            again.refusal
        );
        did(&mut session, add(Some(1)), form);
        let three = 3.0 * volume(A) + more;
        assert!(near(product_volume(&session, form), three), "{form}: back");
        if form == "its members" {
            assert_eq!(listed(session.committed_doc()).len(), stood.len());
        } else if form == "a ⊔ over it" {
            // One family alone is the slot's own.
            assert_eq!(listed(session.committed_doc()), stood, "{form}");
        } else {
            assert_eq!(listed(session.committed_doc()), stood, "{form}");
            assert_eq!(session.committed_doc().product(), slot, "{form}");
        }
        let again = session.perform(add(Some(1)));
        assert!(
            matches!(again.refusal, Some(Refusal::InTheProduct { .. })),
            "{form}: {:?}",
            again.refusal
        );
        // Each taken out by hand, one after another, the family is out:
        // its entry goes, whatever else the list shows.
        for body in 0..3 {
            did(&mut session, take(Some(body)), form);
        }
        let left = listed(session.committed_doc());
        assert_eq!(left.len(), usize::from(with), "{form}: {left:?}");
        if with {
            assert!(near(product_volume(&session, form), more), "{form}");
        } else {
            assert_eq!(session.committed_doc().product(), None, "{form}");
        }
    }
}

/// **A family used up by a combine and by hand reads alike in either
/// order**: its entry stays, less every member, so one that a larger count
/// adds is in the product. Red if the entry goes with the last member taken
/// out by hand.
#[test]
fn a_family_used_up_by_hand_and_by_a_combine_takes_a_new_member() {
    let stage = stage();
    let family = stage.family;
    let volumes = [true, false].map(|combined_first| {
        let mut session = making(&stage.doc, family.into());
        let unite = |session: &mut DocSession| {
            let spec = BooleanSpec::Union(vec![member(family, 0), stage.b.into()]);
            let press = combine(session, spec);
            session_insert(session, press);
            session.pump();
        };
        if combined_first {
            unite(&mut session);
        }
        for body in [1, 2] {
            let op = SessionOp::TakeFromProduct {
                node: family,
                body: Some(body),
            };
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{body}: {:?}", out.refusal);
            session.pump();
        }
        if !combined_first {
            unite(&mut session);
        }
        let used_up = product_volume(&session, "used up");
        let doc = recounted(session.committed_doc(), family, 4);
        let mut session = common::inline_without_door(doc, Tol::witness());
        session.pump();
        (used_up, product_volume(&session, "counted up"))
    });
    let [(first, counted), (last, recount)] = volumes;
    assert!(near(first, last) && near(counted, recount), "{volumes:?}");
    assert!(near(counted, first + volume(A)), "{volumes:?}");
}

/// **The way back from a combine that was deleted**: its member stands
/// outside the product, an add brings that one back, and the slot reads
/// the family as before. An add of the family brings back every member
/// that no feature has. The button is live, and names what it brings. Red
/// if either is "in the product already", or the button says so.
#[test]
fn a_member_a_deleted_combine_left_out_is_added_back() {
    let stage = stage();
    let family = stage.family;
    for body in [Some(0), None] {
        let mut session = making(&stage.doc, family.into());
        let slot = session.committed_doc().product();
        let spec = BooleanSpec::Union(vec![member(family, 0), stage.b.into()]);
        let press = combine(&session, spec);
        let made = session_insert(&mut session, press);
        session.pump();
        let whole_family = session.perform(SessionOp::AddToProduct {
            node: family,
            body: None,
        });
        assert!(
            matches!(whole_family.refusal, Some(Refusal::InTheProduct { .. })),
            "the union has member 0: {:?}",
            whole_family.refusal
        );
        let does = |session: &mut DocSession, op| {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{body:?}: {:?}", out.refusal);
            session.pump();
        };
        does(&mut session, SessionOp::DeleteNode { node: made });
        let act = session.tried_out(|session| session.product_act(family, body));
        let act = act.answer.expect("the button");
        assert_eq!(act.held, None, "{body:?}: the button is live");
        let names = if body.is_some() { "[0]" } else { "the rest of" };
        assert!(act.label.contains(names), "{body:?}: {}", act.label);
        does(&mut session, SessionOp::AddToProduct { node: family, body });
        assert_eq!(session.committed_doc().product(), slot, "{body:?}");
        assert_eq!(listed(session.committed_doc()), [whole(family)]);
        assert!(near(
            product_volume(&session, "added back"),
            3.0 * volume(A)
        ));
    }
}

/// **A family used up by combines that were deleted comes back**: each box
/// united with a body of its own and the unions deleted, in either order,
/// the product lists the family less them all and shows nothing. An add of
/// the family brings every box back, and an add of one brings that one; so
/// does the button, which offers the add. Red if the family is "in the
/// product already" for being named there.
#[test]
fn a_family_used_up_by_deleted_combines_is_added_back() {
    let tol = Tol::witness();
    let stage = stage();
    let family = stage.family;
    let mut doc = stage.doc.clone();
    let tools = [0, 1, 2].map(|at| {
        let mut session = common::inline_without_door(doc.clone(), tol);
        let raw = common::xy_box_in(&mut session, B);
        let (placed, copy) = common::world_copy(session.committed_doc(), raw, tol);
        let along = AT[0] + STEP * f64::from(at);
        doc = drawn::pinned(placed, copy, &drawn::translated([along, 0.0, 0.0]));
        copy
    });
    for order in [[0, 1, 2], [2, 0, 1]] {
        let mut session = making(&doc, family.into());
        let slot = session.committed_doc().product();
        let made = [0usize, 1, 2].map(|at| {
            let picks = vec![member(family, at as i64), tools[at].into()];
            let press = combine(&session, BooleanSpec::Union(picks));
            let made = session_insert(&mut session, press);
            session.pump();
            made
        });
        for at in order {
            let out = session.perform(SessionOp::DeleteNode { node: made[at] });
            assert!(out.refusal.is_none(), "{at}: {:?}", out.refusal);
            session.pump();
        }
        let used_up = session.committed_doc().clone();
        for (body, count) in [(None, 3.0), (Some(1), 1.0)] {
            let mut session = common::inline_without_door(used_up.clone(), tol);
            session.pump();
            let act = session.tried_out(|session| session.product_act(family, body));
            let act = act.answer.expect("the button");
            assert_eq!(act.held, None, "{body:?}: the button is live");
            let one = act.label.contains("[1]");
            assert_eq!(one, body.is_some(), "it names what comes: {}", act.label);
            assert!(!act.label.contains("rest"), "none is in: {}", act.label);
            let add = SessionOp::AddToProduct { node: family, body };
            let out = session.perform(add);
            assert!(out.refusal.is_none(), "{body:?}: {:?}", out.refusal);
            session.pump();
            let shown = product_volume(&session, "added back");
            assert!(near(shown, count * volume(A)), "{body:?}: {shown}");
            if body.is_none() {
                assert_eq!(session.committed_doc().product(), slot, "as it was");
            }
        }
    }
}

/// **A member of a family that a group lists is taken out of it alone**,
/// clicked on the group's copy. Red if every entry of its family goes.
#[test]
fn a_member_of_a_groups_family_is_taken_out_alone() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    let up = session_insert(&mut session, row(a.into(), TargetAxis::Y, 2, 0.05));
    let entries = vec![all(across), Spell::One(member(up, 1))];
    let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries));
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let session = making(&doc, copy.into());
    let ev = session.evaluation().expect("landed");
    let picked: BTreeSet<_> = pncad::select::all_faces(ev, copy)
        .into_iter()
        .map(|name| viewer::group::body_picked(&doc, copy, Some(0), Some(&name)))
        .collect();
    let want = [(across, 0), (across, 1), (across, 2), (up, 1)];
    assert_eq!(picked, want.map(|(node, at)| (node, Some(at))).into());

    let mut session = making(&doc, copy.into());
    let before = viewer::lists::entries(session.committed_doc(), list);
    let op = |node, at| SessionOp::TakeFromProduct {
        node,
        body: Some(at),
    };
    let held = |doc: &_, node, at| {
        let read = Doc::output(doc, node, 0).expect("a family");
        in_product(doc, read, Some(at))
    };
    let left = 3.0 * volume(A);
    let out = Out::Nothing;
    pressed(&mut session, op(across, 1), "one", left, out, |doc, _| {
        let after = viewer::lists::entries(doc, list);
        assert_eq!(after[1], before[1], "the other family's member stays");
        assert!(!held(doc, across, 1) && held(doc, across, 2));
    });
    let out = Out::Nothing;
    pressed(&mut session, op(up, 1), "listed", left, out, |doc, _| {
        assert_eq!(viewer::lists::entries(doc, list), before[..1]);
    });

    // Taken out, saved, opened and counted up, it is still out, and one
    // press puts it back.
    assert!(session.perform(op(across, 1)).refusal.is_none());
    let text = pncad::document::save(session.committed_doc(), tol).expect("saves");
    let doc = pncad::document::load(&text, tol).expect("opens");
    let mut session = common::inline_without_door(recounted(&doc, across, 4), tol);
    session.pump();
    let of_it = |count: f64| count * volume(A);
    assert!(near(product_volume(&session, "counted up"), of_it(4.0)));
    let add = |body| SessionOp::AddToProduct { node: across, body };
    for body in [Some(1), None] {
        let what = "back in the group";
        pressed(
            &mut session,
            add(body),
            what,
            of_it(5.0),
            Out::Nothing,
            |doc, _| {
                assert_eq!(viewer::lists::entries(doc, list), before, "{body:?}");
                assert!(held(doc, across, 1));
            },
        );
    }

    // Of a group of the one family, a member it has already is not added
    // again. (Two patterns of one body are to a group its two versions, of
    // which a click keeps one.)
    let doc = session.committed_doc().clone();
    let edit = DocEdit::SetMembers {
        node: list,
        members: Bodies::Spelled(vec![all(across)]),
    };
    let doc = pncad::document::apply(&doc, &edit, tol)
        .expect("the list")
        .doc;
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let stood = session.committed_doc().clone();
    let _ = session.perform(add(Some(1)));
    assert!(session.committed_doc().bit_eq(&stood), "it is in already");

    // Each taken out, the list keeps its last entry, and is no group by it:
    // the one asked for comes back alone, and the button names that one.
    for at in 0..4 {
        assert!(session.perform(op(across, at)).refusal.is_none(), "{at}");
        session.pump();
    }
    assert_eq!(session.committed_doc().product(), None);
    let act = session.tried_out(|session| session.product_act(across, Some(0)));
    let label = act.answer.expect("the add").label;
    for (at, named) in [(0, true), (1, false), (2, false), (3, false)] {
        let said = label.contains(&format!("[{at}]"));
        assert_eq!(said, named, "the button names what comes: {label}");
    }
    assert!(session.perform(add(Some(0))).refusal.is_none());
    session.pump();
    let doc = session.committed_doc();
    let shown = [0, 1, 2, 3].map(|at| held(doc, across, at));
    assert_eq!(shown, [true, false, false, false]);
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

/// **A family used up one member at a time still follows its count**
/// (DESIGN `[repetition]`): each member chamfered in turn, its entry stays,
/// less them all, so a member that a larger count adds is in the product;
/// and each chamfer deleted, in either order, the family is back. Red if
/// the entry goes with its last member, or the members come back written
/// out one by one.
#[test]
fn a_family_used_up_one_member_at_a_time_still_follows_its_count() {
    let stage = stage();
    let family = stage.family;
    let tol = Tol::witness();
    let at_four = |session: &DocSession| {
        let doc = recounted(session.committed_doc(), family, 4);
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        product_volume(&session, "at a count of 4")
    };
    for order in [[0usize, 1, 2], [2, 1, 0], [1, 2, 0]] {
        let mut session = making(&stage.doc, family.into());
        let mut made = Vec::new();
        let mut left = 0.0;
        for at in 0..3 {
            let (_, chamfer, volume) = on_member(&session, family, at).remove(0);
            made.push(session_insert(&mut session, chamfer));
            left += volume;
            session.pump();
        }
        assert!(near(product_volume(&session, "chamfered"), left));
        let got = at_four(&session);
        assert!(near(got, left + volume(A)), "the fourth is in: {got}");
        for at in order {
            let node = made[at];
            let deleted = session.perform(SessionOp::DeleteNode { node });
            assert!(
                deleted.refusal.is_none(),
                "{order:?}: {:?}",
                deleted.refusal
            );
            session.pump();
        }
        assert_eq!(
            listed(session.committed_doc()),
            [whole(family)],
            "{order:?}"
        );
        let got = at_four(&session);
        assert!(near(got, 4.0 * volume(A)), "{order:?}: {got}");
    }
    // A pattern of one is used up by its first feature.
    let one = recounted(&stage.doc, family, 1);
    let mut session = making(&one, family.into());
    let (_, chamfer, left) = on_member(&session, family, 0).remove(0);
    session_insert(&mut session, chamfer);
    session.pump();
    let got = at_four(&session);
    assert!(near(got, left + 3.0 * volume(A)), "a pattern of one: {got}");
}

/// **A group holds every member that its entries show**, each once, though
/// two entries show some of one family each: added to the product, or found
/// there. The member asked for comes in, though the group left it out. Red
/// if the group reads its list by variables, so that one entry of a family
/// stands for all of it.
#[test]
fn a_group_holds_every_member_that_its_entries_show() {
    let tol = Tol::witness();
    let but = |family, keys: &[i64]| -> Entry {
        let keys = keys.iter().map(|&at| vec![Formula::count(at)]).collect();
        Spell::less(BodyRead::plain(family), keys)
    };
    let own = |family, at| Spell::One(member(family, at));
    type Entries<'a> = &'a dyn Fn(RecipeNodeId) -> Vec<Entry>;
    let lists: [(&str, Entries<'_>, [f64; 2]); 5] = [
        ("less 0, 0", &|f| vec![but(f, &[0]), own(f, 0)], [3.0, 3.0]),
        ("0, less 0", &|f| vec![own(f, 0), but(f, &[0])], [3.0, 3.0]),
        ("less 0", &|f| vec![but(f, &[0])], [3.0, 2.0]),
        (
            "less 0 and 2, less 1",
            &|f| vec![but(f, &[0, 2]), but(f, &[1])],
            [3.0, 3.0],
        ),
        (
            "written out",
            &|f| (0..3).map(|at| own(f, at)).collect(),
            [3.0, 3.0],
        ),
    ];
    for (what, entries, want) in lists {
        for (body, want) in [0, 1].into_iter().zip(want) {
            let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
            let a = common::xy_box_in(&mut session, A);
            let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
            let listed = Bodies::Spelled(entries(across));
            let (doc, list) = listing(session.committed_doc(), listed);
            let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
            let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
            let mut session = common::inline_without_door(doc, tol);
            session.pump();
            let add = SessionOp::AddToProduct {
                node: across,
                body: Some(body),
            };
            let added = session.perform(add);
            assert!(added.refusal.is_none(), "{what}: {:?}", added.refusal);
            session.pump();
            let got = product_volume(&session, what);
            let want = want * volume(A);
            assert!(near(got, want), "{what}, add of {body}: {got}, not {want}");
        }
    }
}

/// **Two entries that show one member twice hold it once in a group**: the
/// second leaves out what the first shows. Red if the second goes whole,
/// or stays whole.
#[test]
fn a_member_that_two_entries_of_a_group_show_is_held_once() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    let but = |at| Spell::less(BodyRead::plain(across), vec![vec![Formula::count(at)]]);
    let entries = vec![but(0), but(1), Spell::One(member(across, 2))];
    let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries));
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let add = SessionOp::AddToProduct {
        node: across,
        body: Some(0),
    };
    let added = session.perform(add);
    assert!(added.refusal.is_none(), "{:?}", added.refusal);
    session.pump();
    let doc = session.committed_doc();
    let shown = viewer::lists::entries(doc, list);
    let shown: Vec<_> = shown
        .iter()
        .map(|entry| viewer::lists::shows(doc, list, &entry.reads).expect("a body"))
        .map(|read| read.covers)
        .collect();
    let all_but = |but: &[u32]| viewer::world::Covers::AllBut(but.iter().copied().collect());
    assert_eq!(shown, [all_but(&[0]), all_but(&[1, 2])]);
    let got = product_volume(&session, "each once");
    assert!(near(got, 3.0 * volume(A)), "{got}");
}

/// The entry of a list that reads the upper half of one member of a split
/// of each, or of all of them but one.
enum Upper {
    One(i64),
    All,
    AllBut(i64),
}

/// A group that lists the upper halves `entries` of three split boxes, the
/// upper half of member `cut` then split again, and one of the halves left
/// added to the product: what the group's list shows of the first split,
/// and how many bodies of the second.
fn a_half_cut_again(entries: &[Upper], cut: i64, press: u32) -> (Vec<BTreeSet<u32>>, usize) {
    use viewer::world::{Covers, half_body};
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
    let a = common::xy_box_in(&mut session, A);
    let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
    session.pump();
    let split = SessionOp::EachMember(EachMember::Split {
        target: across.into(),
        plane: common::cut_across(&session, a, A[2] / 2.0),
    });
    let split = session_insert(&mut session, split);
    session.pump();
    let upper = Operand::output(split, 0);
    let one = |at| BodyRead::indexed(upper.clone(), vec![Formula::count(at)]);
    let all = || BodyRead::plain(upper.clone());
    let entries = entries.iter().map(|entry| match *entry {
        Upper::One(at) => Spell::One(one(at)),
        Upper::All => Spell::all(all()),
        Upper::AllBut(at) => Spell::less(all(), vec![vec![Formula::count(at)]]),
    });
    let entries = Bodies::Spelled(entries.collect());
    let (doc, list) = listing(session.committed_doc(), entries);
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
    let tool = common::cut_across(&session, a, 0.75 * A[2]);
    let viewer::session::ToolPlane::Read(tool) = tool else {
        panic!("a plane read")
    };
    let target = one(cut);
    let (doc, again) = common::inserted(&doc, Node::Split { target, tool }, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let add = SessionOp::AddToProduct {
        node: split,
        body: Some(half_body(press, 0)),
    };
    let added = session.perform(add);
    assert!(added.refusal.is_none(), "{:?}", added.refusal);
    session.pump();
    let got = product_volume(&session, "each half once");
    assert!(near(got, 1.5 * volume(A)), "{got}");
    let doc = session.committed_doc();
    let shown = viewer::lists::entries(doc, list);
    let shown = shown
        .iter()
        .map(|entry| viewer::lists::shows(doc, list, &entry.reads).expect("a body"));
    let (first, second): (Vec<_>, Vec<_>) = shown.partition(|read| read.node == split);
    assert!(second.iter().all(|read| read.node == again), "{second:?}");
    let first = first.into_iter().map(|read| match read.covers {
        Covers::Only(bodies) => bodies,
        covers => panic!("halves are named each: {covers:?}"),
    });
    (first.collect(), second.len())
}

/// **A half that a group lists on its own stays listed, and once**, when a
/// later member's half is cut again: member 2's place is the index of
/// member 1's upper half, so a reader that mixes the two takes one for the
/// other.
///
/// Red if the half listed on its own is dropped, or if the half cut is not
/// left out of what its family shows, which has the press refuse.
#[test]
fn a_half_listed_on_its_own_stays_when_a_later_one_is_cut() {
    use viewer::world::half_body;
    let got = a_half_cut_again(&[Upper::One(1), Upper::AllBut(1)], 2, 0);
    let one = |member| BTreeSet::from([half_body(member, 0)]);
    assert_eq!(got, (vec![one(1), one(0)], 2));
}

/// **A half cut again leaves its group's list for its pieces**, where the
/// list has the halves of every member: member 1's place is the index of a
/// lower half, which no entry shows.
///
/// Red if the cut half stays in the list and its pieces stay out.
#[test]
fn a_half_cut_again_goes_from_a_list_of_every_members() {
    use viewer::world::half_body;
    let got = a_half_cut_again(&[Upper::All], 1, 0);
    let left = [0, 2].map(|member| half_body(member, 0));
    assert_eq!(got, (vec![left.into()], 2));
}

/// **A feature that reads a family less a member reads the others**: the
/// one it leaves out is drawn, outside the product, and the family added to
/// the product joins as that one alone. Red if the picture or the door
/// takes the feature to read the whole family.
#[test]
fn a_feature_of_all_but_a_member_leaves_that_member() {
    let tol = Tol::witness();
    let stage = stage();
    let family = stage.family;
    let but = Spell::less(BodyRead::plain(family), vec![vec![Formula::count(0)]]);
    let members = Bodies::Spelled(vec![but, one(stage.beside)]);
    let (doc, union) = common::inserted(&stage.doc, Node::Union { members }, tol);
    let mut session = making(&doc, union.into());
    let doc = session.committed_doc();
    let picture = viewer::world::Picture::of(doc, &session.run_standing());
    let drawn = |body| picture.drawn.iter().any(|drawn| drawn.draws(family, body));
    assert_eq!([0, 1, 2].map(drawn), [true, false, false]);
    assert!(picture.is_outside(family, 0));
    let add = SessionOp::AddToProduct {
        node: family,
        body: None,
    };
    let want = 3.0 * volume(A) + volume(D);
    pressed(&mut session, add, "added", want, Out::Nothing, |doc, _| {
        let rest = viewer::world::Covers::AllBut([1, 2].into());
        assert_eq!(listed(doc), [whole(union), (family, rest, false)]);
    });
}

/// **A family less a member goes on leaving it out when it comes into the
/// world**, by the button that answers a product reading bodies outside
/// it: moved there itself, or read as the copy that stands there. Red if
/// either comes in whole.
#[test]
fn a_family_less_a_member_comes_into_the_world_less_it() {
    let tol = Tol::witness();
    let stage = stage();
    let family = stage.family;
    let but = Spell::less(BodyRead::plain(family), vec![vec![Formula::count(0)]]);
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(vec![but, one(stage.beside)]));
    let session = making(&doc, list.into());
    let (doc, space) = common::inserted(session.committed_doc(), Node::Space, tol);
    let away = DocEdit::SetParam {
        node: family,
        slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Space),
        value: pncad::document::SlotValue::Read(space.into()),
        fresh: Vec::new(),
    };
    let away = pncad::document::apply(&doc, &away, tol).expect("the family leaves");
    let copied = placed_each(&away.doc, family);
    for (what, doc) in [("moved", away.doc), ("its copy", copied)] {
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        let outcome = session.perform(SessionOp::ProductIntoWorld);
        assert!(outcome.refusal.is_none(), "{what}: {:?}", outcome.refusal);
        session.pump();
        let got = product_volume(&session, what);
        assert!(near(got, 2.0 * volume(A) + volume(D)), "{what}: {got}");
    }
}

/// `doc` with each member of `family` placed in the world, a family of
/// copies.
fn placed_each(doc: &Doc<ProfileProgram>, family: RecipeNodeId) -> Doc<ProfileProgram> {
    let tol = Tol::witness();
    let read = doc.output(family, 0).expect("the family");
    let binder = doc.yielding(read).expect("a binder yields it");
    let own = doc.binder_indices(binder).into_iter();
    let own = own.map(|index| Formula::var(index, pncad::prelude::Dimension::Count));
    let place = Node::place(
        BodyRead::indexed(Operand::Var(read), own.collect::<Vec<_>>()),
        Operand::Var(pncad::document::VarId::WORLD),
        pncad::document::stand().bundle(),
    );
    let (doc, copies) = common::inserted(doc, place, tol);
    let yields = DocEdit::yielding_more(&doc, binder, &doc.outputs(copies));
    let doc = pncad::document::apply(&doc, &yields, tol);
    doc.expect("the binder yields the copies").doc
}

/// **One member of a family split leaves the others in the slot**, its
/// halves beside them, two entries. A `⊔` of the halves is written only
/// where a copy of the member could be pointed at it. Red if it is written
/// with nothing to read it, or if the product comes to list it.
#[test]
fn one_member_split_leaves_the_others_in_the_slot() {
    let stage = stage();
    let family = stage.family;
    let target = Operand::source(member(family, 1));
    let copy = common::world_place(target.clone());
    let (copied, copy) = common::inserted(&stage.doc, copy, Tol::witness());
    // The member as a named variable, which the copy reads too.
    let source = copied.copied_read(copy).expect("the copy's source");
    let name = DocEdit::RenameVar {
        var: source.into(),
        name: Some(pncad::document::VarName::from_static("second")),
    };
    let copied = pncad::document::apply(&copied, &name, Tol::witness());
    let copied = copied.expect("the source is named").doc;
    let copied = drawn::pinned(copied, copy, &drawn::translated([0.0, 0.4, 0.0]));
    for (what, doc, target, more) in [
        ("alone", &stage.doc, target, 2),
        ("copied", &copied, Operand::Var(source), 3),
    ] {
        let mut session = making(doc, family.into());
        let plane = common::cut_across(&session, stage.beside, A[2] / 2.0);
        let split = SessionOp::AddSplit { target, plane };
        let before = session.committed_doc().ids().len();
        let want = 3.0 * volume(A);
        pressed(
            &mut session,
            split,
            what,
            want,
            Out::Nothing,
            |doc, made| {
                let made = made.expect("a split");
                let halves = [less(family, 1), only(made, 0), only(made, 1)];
                assert_eq!(listed(doc), halves, "{what}");
                assert_eq!(doc.ids().len(), before + more, "{what}");
            },
        );
    }
}

/// The boolean tool on `op` with a click on the drawn member 0 of `family`,
/// the member row's choice of it where the click seats every member, then a
/// click on `other`, as it commits.
fn clicked(
    session: &DocSession,
    op: pncad::prelude::BooleanOp,
    family: RecipeNodeId,
    other: RecipeNodeId,
) -> BooleanSpec {
    let doc = session.committed_doc();
    let mut tool = viewer::combine::BooleanTool::new();
    tool.set_operation(op);
    tool.pick_at(doc, family, Some(0));
    tool.pick(doc, other);
    if op != pncad::prelude::BooleanOp::Subtract {
        tool.choose_member(0, vec![0]);
    }
    tool.spec().expect("both seats are held")
}

/// **A click on one member of a family the product shows combines that
/// member** (DESIGN `[repetition]`, *Reading a family*), by each operation
/// and however the product shows the family: the tool's seat reads the
/// member, the product then lists the family less it beside the result, and
/// the picture draws each once. The family stands away from the origin. Red
/// if the seat reads the family whole, or the member stays in the product.
#[test]
fn a_member_clicked_in_the_product_is_combined_alone() {
    use pncad::prelude::BooleanOp;
    let stage = stage();
    let (family, b) = (stage.family, stage.b);
    let shared = B[0] * B[1] * A[2];
    for (form, mut session, with) in shown_whole(&stage) {
        let more = if with { volume(D) } else { 0.0 };
        for (op, left) in [
            (BooleanOp::Union, volume(A) + proud()),
            (BooleanOp::Intersect, shared),
            (BooleanOp::Subtract, volume(A) - shared),
        ] {
            let what = format!("{form}: {op:?}");
            let spec = clicked(&session, op, family, b);
            let read = &spec.operands()[0];
            assert_eq!(
                *read,
                member(family, 0),
                "{what}: the seat reads one member"
            );
            let press = combine(&session, spec);
            let want = 2.0 * volume(A) + left + more;
            pressed(
                &mut session,
                press,
                &what,
                want,
                Out::Nothing,
                |doc, made| {
                    let want = with_one_made(&stage, form, 0, made.expect("a combine"));
                    assert_eq!(listed(doc), want, "{what}");
                },
            );
        }
    }
}

/// `doc` with the count of `family`'s index `count`.
fn recounted(doc: &Doc<ProfileProgram>, family: RecipeNodeId, count: i64) -> Doc<ProfileProgram> {
    let read = doc.output(family, 0).expect("the family");
    let index = doc.yielding(read).expect("a binder yields it");
    let count = Formula::count(count);
    let def = pncad::document::VarDecl::Index { count, after: None };
    let edit = DocEdit::DefineVar {
        var: index.into(),
        def,
        fresh: Vec::new(),
    };
    let applied = pncad::document::apply(doc, &edit, Tol::witness());
    applied.expect("the count is written").doc
}

/// **After a member is combined the product still follows the count, a
/// file holds it, a reference to another member still resolves, and a
/// delete gives the document back**: a chamfer of member 1, saved and
/// opened, its count raised and lowered, and deleted. A distance measured
/// to member 2 through a copy of the product's list stands throughout. Red
/// if the list was written as the members there were on the day.
#[test]
fn the_product_less_a_member_follows_the_count_and_a_delete_restores_it() {
    let tol = Tol::witness();
    let stage = stage();
    let family = stage.family;
    for (form, session, with) in shown_whole(&stage) {
        if form == "its members" {
            continue;
        }
        let more = if with { volume(D) } else { 0.0 };
        let mut session = session;
        let before: Vec<_> = viewer::lists::of_the_product(session.committed_doc())
            .into_iter()
            .map(|entry| entry.reads)
            .collect();
        let slot = session.committed_doc().product();
        let (_, chamfer, left) = on_member_one(&session, family).remove(0);
        let made = session_insert(&mut session, chamfer);
        let text = pncad::document::save(session.committed_doc(), tol).expect("saves");
        let doc = pncad::document::load(&text, tol).expect("opens");
        assert!(
            doc.bit_eq(session.committed_doc()),
            "{form}: opened as saved"
        );
        for count in [3, 5, 2] {
            let mut session = common::inline_without_door(recounted(&doc, family, count), tol);
            session.pump();
            let others = f64::from(i32::try_from(count).expect("small") - 1);
            let want = others * volume(A) + left + more;
            let what = format!("{form}: at a count of {count}");
            let got = product_volume(&session, &what);
            assert!(near(got, want), "{what}: {got}, not {want}");
            assert!(outside(&session).is_subset(&[stage.beside, stage.b].into()));
        }
        let short = recounted(&doc, family, 1);
        let mut session = common::inline_without_door(short, tol);
        session.pump();
        let (short, ev) = session.landed_pair().expect("landed");
        assert!(
            pncad::document::product(short, ev, tol).is_err(),
            "{form}: member 1 is gone, and the product says so"
        );

        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        let deleted = session.perform(SessionOp::DeleteNode { node: made });
        assert!(deleted.refusal.is_none(), "{form}: {:?}", deleted.refusal);
        session.pump();
        let doc = session.committed_doc();
        let after = viewer::lists::of_the_product(doc).into_iter();
        let after: Vec<_> = after.map(|entry| entry.reads).collect();
        assert_eq!(after, before, "{form}: the member rejoins its family");
        assert_eq!(doc.product(), slot, "{form}: the slot reads what it read");
        let want = 3.0 * volume(A) + more;
        assert!(near(product_volume(&session, form), want), "{form}");
    }
}

/// **A combine deleted hands no body back** (DM6: a union continues
/// nothing), so its member stands outside the product as a whole body
/// does, the others stay in it, and one undo brings the combine back. Red
/// if the family is lost with the result, or the member is drawn nowhere.
#[test]
fn a_combine_of_a_member_deleted_leaves_the_others_in_the_product() {
    let stage = stage();
    let family = stage.family;
    let mut session = making(&stage.doc, family.into());
    let spec = BooleanSpec::Union(vec![member(family, 0), stage.b.into()]);
    let press = combine(&session, spec);
    let made = session_insert(&mut session, press);
    session.pump();
    let united = session.committed_doc().clone();
    let deleted = session.perform(SessionOp::DeleteNode { node: made });
    assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
    session.pump();
    assert_eq!(listed(session.committed_doc()), [less(family, 0)]);
    assert!(near(product_volume(&session, "deleted"), 2.0 * volume(A)));
    assert!(outside(&session).is_superset(&[family, stage.b].into()));
    let short = session.committed_doc().clone();
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&united), "one undo");
    // Taken out and added again, the family is whole: no feature reads one
    // of its members now.
    let mut session = common::inline_without_door(short, Tol::witness());
    session.pump();
    let (node, body) = (family, None);
    for op in [
        SessionOp::TakeFromProduct { node, body },
        SessionOp::AddToProduct { node, body },
    ] {
        let done = session.perform(op);
        assert!(done.refusal.is_none(), "{:?}", done.refusal);
        session.pump();
    }
    assert_eq!(listed(session.committed_doc()), [whole(family)]);
}

/// **A face of another member picked through a copy of the list still
/// resolves**, and one of the member combined no longer does. Red if the
/// others' names move with the member taken out.
#[test]
fn a_face_of_another_member_through_a_copy_still_resolves() {
    let tol = Tol::witness();
    let stage = stage();
    let family = stage.family;
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(vec![all(family)]));
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated([0.0, -0.1, 0.0]));
    let mut session = making(&doc, list.into());
    let faces = |session: &DocSession| -> BTreeSet<_> {
        let ev = session.evaluation().expect("landed");
        pncad::select::all_faces(ev, copy).into_iter().collect()
    };
    let stood = faces(&session);
    let (_, chamfer, _) = on_member_one(&session, family).remove(0);
    session_insert(&mut session, chamfer);
    session.pump();
    let kept = &faces(&session) & &stood;
    assert_eq!(stood.len(), 18, "six faces of each member");
    assert_eq!(kept.len(), 12, "the faces of members 0 and 2 stand");
}

/// **Combining and then adding is adding and then combining**: a member of
/// a family no list shows is combined, and the family and the result are
/// added after. Red if the family joins whole, with the member in the
/// product twice.
#[test]
fn a_family_added_after_a_member_is_combined_joins_less_it() {
    let tol = Tol::witness();
    let stage = stage();
    let (family, b) = (stage.family, stage.b);
    let mut session = common::inline_without_door(stage.doc.clone(), tol);
    session.pump();
    let press = combine(
        &session,
        BooleanSpec::Union(vec![member(family, 0), b.into()]),
    );
    let made = session_insert(&mut session, press);
    session.pump();
    for (node, body) in [(family, None), (made, None)] {
        let added = session.perform(SessionOp::AddToProduct { node, body });
        assert!(added.refusal.is_none(), "{:?}", added.refusal);
        session.pump();
    }
    let want = with_one_made(&stage, "a family", 0, made);
    assert_eq!(listed(session.committed_doc()), want);
    let got = product_volume(&session, "added after");
    assert!(near(got, 3.0 * volume(A) + proud()), "{got}");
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

/// Four boxes in one space, `a` and `b` meeting and `c` and `d` apart,
/// placed as copies there.
fn four() -> (Doc<ProfileProgram>, [RecipeNodeId; 4]) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("four", tol), tol);
    let home = common::xy_box_in(&mut session, D);
    let space = session.committed_doc().node_space(home).expect("a space");
    let made = [
        (A, [0.0; 3]),
        (B, [0.0; 3]),
        (D, [0.0, 0.1, 0.0]),
        (D, [0.0, 0.2, 0.0]),
    ]
    .map(|(size, at)| {
        let made = common::xy_box_in(&mut session, size);
        let doc = session.committed_doc();
        let place = Node::place(
            BodyRead::plain(Operand::Node(made)),
            Operand::Var(space),
            pncad::document::stand().bundle(),
        );
        let (doc, copy) = common::inserted(doc, place, tol);
        let doc = drawn::pinned(doc, copy, &drawn::translated(at));
        session = common::inline_without_door(doc, tol);
        copy
    });
    (session.committed_doc().clone(), made)
}

/// `list` placed into the world at `at`.
fn placed(
    doc: &Doc<ProfileProgram>,
    list: RecipeNodeId,
    at: [f64; 3],
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let place = common::world_place(list.into());
    let (doc, copy) = common::inserted(doc, place, Tol::witness());
    (drawn::pinned(doc, copy, &drawn::translated(at)), copy)
}

/// Each way to combine two bodies, and what is left of them.
fn combines(a: RecipeNodeId, b: RecipeNodeId) -> Vec<(&'static str, BooleanSpec, f64)> {
    let cut = |from: RecipeNodeId, tool: RecipeNodeId| BooleanSpec::Subtract {
        from: from.into(),
        tool: vec![tool.into()],
    };
    let shared = B[0] * B[1] * A[2];
    let joined = volume(A) + volume(B) - shared;
    vec![
        (
            "a ∪ b",
            BooleanSpec::Union(vec![a.into(), b.into()]),
            joined,
        ),
        (
            "b ∪ a",
            BooleanSpec::Union(vec![b.into(), a.into()]),
            joined,
        ),
        ("a − b", cut(a, b), volume(A) - shared),
        ("b − a", cut(b, a), volume(B) - shared),
        (
            "a ∩ b",
            BooleanSpec::Intersect(vec![a.into(), b.into()]),
            shared,
        ),
    ]
}

/// **A combine of bodies in two lists is in the product once**: in the
/// place of one of them, the body cut or, of a union or an intersection, the
/// one made first, whichever was picked first; and the other's entry goes.
/// Red if both lists hold the result, or if it goes to a list that the
/// product does not show.
#[test]
fn a_combine_of_two_lists_bodies_is_in_the_product_once() {
    let (doc, [a, b, c, d]) = four();
    let (doc, first) = listing(&doc, Bodies::Spelled(vec![one(a), one(c)]));
    let (doc, second) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let (doc, one_copy) = placed(&doc, first, [0.0; 3]);
    let (both, other) = placed(&doc, second, [0.3, 0.0, 0.0]);
    let (both, top) = listing(&both, Bodies::Spelled(vec![one(one_copy), one(other)]));
    for (what, spec, left) in combines(a, b) {
        let mut session = making(&both, top.into());
        let op = combine(&session, spec.clone());
        let want = left + 2.0 * volume(D);
        let in_first = what != "b − a";
        pressed(&mut session, op, what, want, Out::Nothing, |doc, made| {
            let reads = |list| -> Vec<_> {
                let entries = viewer::lists::entries(doc, list).into_iter();
                entries
                    .filter_map(|entry| doc.operation_of(entry.var()))
                    .collect()
            };
            let made = made.expect("a result");
            let want = if in_first {
                [vec![made, c], vec![d]]
            } else {
                [vec![c], vec![made, d]]
            };
            assert_eq!([reads(first), reads(second)], want, "{what}");
        });
        // The product shows the first list alone.
        if what == "a ∪ b" || what == "b ∪ a" {
            let mut session = making(&doc, one_copy.into());
            let op = combine(&session, spec);
            pressed(
                &mut session,
                op,
                what,
                left + volume(D),
                Out::Nothing,
                |_, _| {},
            );
        }
    }
    // One body that two lists show changes in both.
    let (doc, shared) = listing(&doc, Bodies::Spelled(vec![one(a), one(d)]));
    let (doc, other) = placed(&doc, shared, [0.3, 0.0, 0.0]);
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(one_copy), one(other)]));
    let mut session = making(&doc, top.into());
    let (what, spec, left) = combines(a, b).swap_remove(0);
    let op = combine(&session, spec);
    let want = 2.0 * left + 2.0 * volume(D);
    pressed(&mut session, op, what, want, Out::Nothing, |_, _| {});
}

/// **A list united with a body it lists is one body**, picked in either
/// order and however deep the body is; a body is not cut by a list that
/// holds it. Red if one order or one depth is refused, or if the cut that
/// leaves nothing is offered.
#[test]
fn a_list_and_a_body_it_lists_are_united_at_every_depth() {
    let (doc, bodies) = four();
    let mut doc = doc;
    let [a, b, c, _] = bodies.map(|body| {
        let (next, copy) = placed(&doc, body, [0.0; 3]);
        doc = next;
        copy
    });
    let joined = volume(A) + proud() + volume(D);
    let (inner_doc, inner) = listing(&doc, Bodies::Spelled(vec![one(a), one(b)]));
    let (outer_doc, outer) = listing(&inner_doc, Bodies::Spelled(vec![one(inner), one(c)]));
    for (what, doc, list, volume) in [
        ("inner", inner_doc, inner, joined - volume(D)),
        ("outer", outer_doc, outer, joined),
    ] {
        let mut session = making(&doc, list.into());
        for spec in [vec![list.into(), a.into()], vec![a.into(), list.into()]] {
            let op = combine(&session, BooleanSpec::Union(spec));
            pressed(&mut session, op, what, volume, Out::Nothing, |doc, made| {
                assert_eq!(listed(doc), [whole(made.expect("a union"))], "{what}");
            });
        }
        let cut = BooleanSpec::Subtract {
            from: a.into(),
            tool: vec![list.into()],
        };
        let held = session.combine_offer(&cut).op;
        assert!(
            matches!(
                held.as_ref().map_err(|held| &**held),
                Err(Refusal::ListedInOperand {
                    why: Listed::Cuts,
                    ..
                })
            ),
            "{what}: {held:?}"
        );
    }
}

/// **An operation on each member brings in no member that was not
/// listed**: a member's result stands in its own entry, and what is saved
/// opens again as it was. Red if the family of results is spliced in.
#[test]
fn each_member_over_a_part_of_a_family_keeps_to_that_part() {
    let stage = stage();
    let (family, beside) = (stage.family, stage.beside);
    let entries = vec![
        Spell::One(member(family, 1)),
        Spell::One(member(family, 2)),
        one(beside),
    ];
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries));
    let mut session = making(&doc, list.into());
    let stood = 2.0 * volume(A) + volume(D);
    let cut = combine_each(&mut session, family, stage.b);
    pressed(
        &mut session,
        cut.clone(),
        "cut",
        stood,
        // Member 0, which the product never listed.
        Out::Made,
        |doc, made| {
            let made = made.expect("a cut");
            assert_eq!(listed(doc), [only(made, 1), only(made, 2), whole(beside)]);
        },
    );
    let before = session.committed_doc().clone();
    assert!(session.perform(cut).refusal.is_none());
    session.pump();
    let dir = common::tempdir("lists-each-member");
    let path = dir.join("part.pncad");
    assert!(
        session
            .perform(SessionOp::Save(path.clone()))
            .refusal
            .is_none()
    );
    let tol = Tol::witness();
    let mut opened = common::inline_without_door(Doc::empty_derived("elsewhere", tol), tol);
    assert!(opened.perform(SessionOp::Open(path)).refusal.is_none());
    opened.pump();
    assert!(opened.committed_doc().bit_eq(session.committed_doc()));
    assert!(near(product_volume(&opened, "reopened"), stood));
    std::fs::remove_dir_all(&dir).expect("the directory goes");
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&before), "one undo");
}

/// **A click on a member that a list writes out reads that member**, at a
/// seat for one body: the cut takes that entry alone. So it does where a
/// list shows the family whole. Red if the seat reads the family for either.
#[test]
fn a_click_on_a_member_written_out_reads_that_member() {
    let stage = stage();
    let family = stage.family;
    let spec = |session: &DocSession| {
        let doc = session.committed_doc();
        let mut tool = viewer::combine::BooleanTool::default();
        tool.set_operation(pncad::topo::BooleanOp::Subtract);
        tool.pick_at(doc, family, Some(0));
        tool.pick_at(doc, stage.b, None);
        tool.spec().expect("two picks")
    };
    let written_out = [0, 1].map(|at| Spell::One(member(family, at)));
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(written_out.to_vec()));
    let mut session = making(&doc, list.into());
    let cut = spec(&session);
    assert_eq!(cut.operands()[0], member(family, 0), "the member clicked");
    let op = combine(&session, cut);
    let left = 2.0 * volume(A) - B[0] * B[1] * A[2];
    pressed(&mut session, op, "cut", left, Out::Nothing, |doc, made| {
        assert_eq!(listed(doc), [whole(made.expect("a cut")), only(family, 1)]);
    });
    let session = making(&stage.doc, family.into());
    assert_eq!(spec(&session).operands()[0], member(family, 0), "and here");
}

/// **What a list leaves out stays out**: a member is combined, then every
/// member of the family is cut, or split, and one half of one member is
/// combined after. The product goes on showing each body once. Red if the
/// family of results is spliced in whole, or the half stays in the list.
#[test]
fn a_member_left_out_stays_out_of_what_is_made_of_each() {
    let stage = stage();
    let family = stage.family;
    let mut session = making(&stage.doc, family.into());
    let spec = BooleanSpec::Union(vec![member(family, 0), stage.b.into()]);
    let united = combine(&session, spec);
    let united = session_insert(&mut session, united);
    session.pump();
    let joined = volume(A) + proud();
    let cut = combine_each(&mut session, family, stage.b);
    let want = joined + 2.0 * volume(A);
    // The cut of member 0, which the product shows only as united.
    pressed(&mut session, cut, "cut", want, Out::Made, |doc, made| {
        let made = made.expect("a cut");
        assert_eq!(listed(doc), [less(made, 0), whole(united)]);
    });
}

/// **One half of one member of a split family, in a list that leaves
/// another member out**: combined, it goes from the list with its own half
/// alone, and the member left out stays out. Red if the other halves go
/// with it, or the list still shows the half taken.
#[test]
fn a_half_of_a_member_goes_from_a_list_that_leaves_one_out() {
    let stage = stage();
    let (family, beside) = (stage.family, stage.beside);
    let mut session = common::inline_without_door(stage.doc.clone(), Tol::witness());
    session.pump();
    let plane = common::cut_across(&session, beside, A[2] / 2.0);
    let split = SessionOp::EachMember(EachMember::Split {
        target: family.into(),
        plane,
    });
    let split = session_insert(&mut session, split);
    let but_first = |port| {
        let half = BodyRead::plain(Operand::output(split, port));
        Spell::less(half, vec![vec![Formula::count(0)]])
    };
    let entries = vec![but_first(0), but_first(1)];
    let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries));
    let mut session = making(&doc, list.into());
    let stood = 2.0 * volume(A);
    assert!(near(product_volume(&session, "the halves"), stood));
    let half = BodyRead::indexed(Operand::output(split, 0), vec![Formula::count(1)]);
    let spec = BooleanSpec::Union(vec![half, beside.into()]);
    let press = combine(&session, spec);
    let want = stood + volume(D);
    pressed(
        &mut session,
        press,
        "a half",
        want,
        Out::Nothing,
        |doc, made| {
            let shown: Vec<_> = viewer::lists::of_the_product(doc)
                .iter()
                .map(|entry| viewer::lists::shows(doc, RecipeNodeId::WORLD, &entry.reads))
                .map(|read| read.expect("a body"))
                .map(|read| (read.node, read.covers))
                .collect();
            let half = |port, members: &[u32]| {
                let bodies = members.iter().map(|&at| viewer::world::half_body(at, port));
                (split, viewer::world::Covers::Only(bodies.collect()))
            };
            let made = (made.expect("a union"), viewer::world::Covers::all());
            assert_eq!(shown, [half(0, &[2]), made, half(1, &[1, 2])]);
        },
    );
}

/// **A member goes from a list that a feature reads only where the result
/// takes its place there**: `x` is made of the list, so a member that went
/// with nothing in its place would go from `x` too. The list united with
/// its own member cannot list the result, so that is refused, and lands
/// where nothing else reads the list. Red if `x` loses the member.
#[test]
fn a_member_stays_in_a_list_that_a_feature_reads() {
    let stage = stage();
    let family = stage.family;
    let (unread, list) = listing(&stage.doc, Bodies::Spelled(vec![all(family)]));
    let members = Bodies::Spelled(vec![one(list), one(stage.beside)]);
    let (doc, x) = common::inserted(&unread, Node::Union { members }, Tol::witness());
    let mut session = making(&doc, x.into());
    let of_it = || member(family, 0);
    let stood = 3.0 * volume(A) + volume(D);
    for spec in [
        BooleanSpec::Union(vec![of_it(), stage.b.into()]),
        BooleanSpec::Union(vec![stage.b.into(), of_it()]),
    ] {
        let press = combine(&session, spec);
        let want = stood + proud();
        pressed(
            &mut session,
            press,
            "united",
            want,
            Out::Nothing,
            |doc, made| {
                let entries = viewer::lists::entries(doc, list);
                let shown = entries
                    .iter()
                    .map(|entry| viewer::lists::shows(doc, list, &entry.reads).expect("a body"))
                    .map(|read| (read.node, read.covers, false));
                let made = whole(made.expect("a union"));
                assert_eq!(shown.collect::<Vec<_>>(), [less(family, 0), made]);
            },
        );
    }
    let joined = || BooleanSpec::Union(vec![list.into(), of_it()]);
    let reader = |why: &Listed| matches!(why, Listed::ReadBy { reader, .. } if reader.id() == x);
    held(&session, joined(), "read by x", reader);
    let mut alone = making(&unread, list.into());
    let press = combine(&alone, joined());
    let (all_of_it, out) = (3.0 * volume(A), Out::Nothing);
    pressed(&mut alone, press, "alone", all_of_it, out, |doc, made| {
        assert_eq!(listed(doc), [whole(made.expect("a union"))]);
    });
}

/// **A cut of a body that the product does not show, by one that it does,
/// stands in the tool's place**, and in the body's in another list that
/// shows it. Red if the tool leaves the product with the result nowhere
/// in it.
#[test]
fn a_cut_by_a_body_of_the_product_stays_in_the_product() {
    let (doc, [a, b, c, d]) = four();
    let (doc, shown) = listing(&doc, Bodies::Spelled(vec![one(a), one(c)]));
    let (alone, copy) = placed(&doc, shown, [0.0; 3]);
    let (beside, unshown) = listing(&alone, Bodies::Spelled(vec![one(b), one(d)]));
    let shared = B[0] * B[1] * A[2];
    for (what, doc) in [("in no list", alone), ("in another list", beside)] {
        let mut session = making(&doc, copy.into());
        let cut = BooleanSpec::Subtract {
            from: b.into(),
            tool: vec![a.into()],
        };
        let op = combine(&session, cut);
        let left = volume(B) - shared + volume(D);
        pressed(&mut session, op, what, left, Out::Nothing, |doc, made| {
            let reads = |list| -> Vec<_> {
                let entries = viewer::lists::entries(doc, list).into_iter();
                entries
                    .filter_map(|entry| doc.operation_of(entry.var()))
                    .collect()
            };
            assert_eq!(reads(shown), [made.expect("a cut"), c], "{what}");
            let rest = if what == "in no list" {
                vec![]
            } else {
                vec![made.expect("a cut"), d]
            };
            assert_eq!(reads(unshown), rest, "{what}: the result there too");
        });
    }
}

/// `op` is refused for `why`, and writes nothing.
fn held(session: &DocSession, spec: BooleanSpec, what: &str, why: impl Fn(&Listed) -> bool) {
    let held = session.combine_offer(&spec).op;
    let held = held.as_ref().map_err(|held| &**held);
    assert!(
        matches!(held, Err(Refusal::ListedInOperand { why: of, .. }) if why(of)),
        "{what}: {held:?}"
    );
}

fn cut(from: impl Into<BodyRead<Formula>>, tool: impl Into<BodyRead<Formula>>) -> BooleanSpec {
    BooleanSpec::Subtract {
        from: from.into(),
        tool: vec![tool.into()],
    }
}

fn joined(of: &[RecipeNodeId]) -> BooleanSpec {
    BooleanSpec::Union(of.iter().map(|&body| body.into()).collect())
}

/// **A list that something else reads gives no body up to a combine of the
/// list itself**: a placed copy of it, or a feature on it, would lose the
/// body with nothing said. Red if the press lands and the product is less.
#[test]
fn a_list_read_elsewhere_is_not_emptied_by_a_combine_of_it() {
    let (doc, [_, b, c, d]) = four();
    let (doc, list) = listing(&doc, Bodies::Spelled(vec![one(b), one(c)]));
    let (group, copy) = placed(&doc, list, [0.0; 3]);
    let feature = Node::Union {
        members: Bodies::Spelled(vec![one(list), one(d)]),
    };
    let (feature_doc, feature) = common::inserted(&doc, feature, Tol::witness());
    let (feature_doc, shown) = placed(&feature_doc, feature, [0.0; 3]);
    for (what, doc, product, reader) in [
        ("a group", group, copy, copy),
        ("a feature", feature_doc, shown, feature),
    ] {
        let session = making(&doc, product.into());
        for spec in [joined(&[list, b]), joined(&[b, list]), cut(list, b)] {
            held(
                &session,
                spec,
                what,
                |why| matches!(why, Listed::ReadBy { reader: by, .. } if by.id() == reader),
            );
        }
    }
}

/// **Another list of the `⊔` that is an operand loses nothing**: the result
/// takes the `⊔`'s place there too, so a union of the `⊔` with a body that
/// it lists leaves that list the volume it had, and a cut takes the body
/// cut away and no more. Red if the list keeps the `⊔`, which gave the body
/// up.
#[test]
fn another_list_of_a_list_takes_the_result() {
    let tol = Tol::witness();
    let stage = stage();
    let (b, family) = (stage.b, stage.family);
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(vec![one(b), one(stage.beside)]));
    let apart = Spell::One(member(family, 2));
    let (doc, other) = listing(&doc, Bodies::Spelled(vec![one(list), apart]));
    let mut session = making(&doc, list.into());
    let all = volume(A) + volume(B) + volume(D);
    assert!(near(common::body_volume(&mut session, other, tol), all));
    for (spec, stands) in [
        (joined(&[list, b]), all),
        (joined(&[b, list]), all),
        (cut(list, b), all - volume(B)),
    ] {
        let what = format!("{spec:?}");
        let op = combine(&session, spec);
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{what}: {:?}", out.refusal);
        let made = out.made.expect("a result");
        assert_eq!(
            session.committed_doc().upstream(other),
            [made, family],
            "{what}"
        );
        let got = common::body_volume(&mut session, other, tol);
        assert!(near(got, stands), "{what}: {got} for {stands}");
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
    }
}

/// **The product shows a body through a feature of its list**: the result
/// goes to that list. Red if the body goes from the product with the result
/// nowhere in it.
#[test]
fn a_body_shown_through_a_feature_keeps_its_place() {
    let (doc, [a, b, c, d]) = four();
    let (doc, list) = listing(&doc, Bodies::Spelled(vec![one(b), one(c)]));
    let feature = Node::Union {
        members: Bodies::Spelled(vec![one(list), one(d)]),
    };
    let (doc, feature) = common::inserted(&doc, feature, Tol::witness());
    let (doc, copy) = placed(&doc, feature, [0.0; 3]);
    let (doc, unread) = listing(&doc, Bodies::Spelled(vec![one(a), one(d)]));
    let shared = B[0] * B[1] * A[2];
    let rest = 2.0 * volume(D);
    let mut session = making(&doc, copy.into());
    for (what, spec, left) in [
        ("a ∪ b", joined(&[a, b]), volume(A) + proud()),
        ("a − b", cut(a, b), volume(A) - shared),
    ] {
        let op = combine(&session, spec);
        pressed(
            &mut session,
            op,
            what,
            left + rest,
            Out::Nothing,
            |doc, made| {
                let first = |list| doc.operation_of(viewer::lists::entries(doc, list)[0].var());
                assert_eq!(first(list), made, "{what}: in the list the product shows");
                // What is cut is cut wherever it is listed.
                let other = if what == "a − b" { made } else { Some(d) };
                assert_eq!(first(unread), other, "{what}: in the other");
            },
        );
    }
}

/// **A list whose every body is picked beside it is refused**, one body or
/// several. Red if it lands with a `⊔` of nothing in no space.
#[test]
fn a_list_picked_with_all_it_lists_is_refused() {
    let (doc, [_, b, c, _]) = four();
    for of in [vec![b], vec![b, c]] {
        let entries = of.iter().map(|&body| one(body)).collect();
        let (doc, list) = listing(&doc, Bodies::Spelled(entries));
        let session = common::inline_without_door(doc, Tol::witness());
        let picks: Vec<_> = [list].into_iter().chain(of).collect();
        held(&session, joined(&picks), "all of it", |why| {
            *why == Listed::Emptied
        });
    }
}

/// **A refusal advises only a step that there is**: a member of a group in
/// the product can be taken out of it, and then the combine lands; where a
/// feature reads the list there is no such press, and the reader is named
/// alone. A list whose every body is a tool is said to be cut away. Red if
/// the words send a person to a control that is not there.
#[test]
fn a_held_list_advises_only_what_can_be_done() {
    let (doc, [_, b, c, d]) = four();
    let (doc, list) = listing(&doc, Bodies::Spelled(vec![one(b), one(c)]));
    let (group, copy) = placed(&doc, list, [0.0; 3]);
    let said = |session: &DocSession, spec: BooleanSpec| {
        let held = session.combine_offer(&spec).op;
        held.expect_err("it is held").to_string()
    };
    let mut session = making(&group, copy.into());
    let why = said(&session, joined(&[list, b]));
    assert!(why.ends_with("out of the product first"), "{why}");
    let taken = session.perform(SessionOp::TakeFromProduct {
        node: b,
        body: None,
    });
    assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
    session.pump();
    let offered = session.combine_offer(&joined(&[list, b])).op;
    assert!(offered.is_ok(), "the step advised is enough: {offered:?}");

    let feature = Node::Union {
        members: Bodies::Spelled(vec![one(list), one(d)]),
    };
    let (feature_doc, feature) = common::inserted(&doc, feature, Tol::witness());
    let (feature_doc, shown) = placed(&feature_doc, feature, [0.0; 3]);
    let session = making(&feature_doc, shown.into());
    let why = said(&session, joined(&[list, b]));
    assert!(why.ends_with("with it"), "{why}");

    let session = common::inline_without_door(doc, Tol::witness());
    let every = BooleanSpec::Subtract {
        from: list.into(),
        tool: vec![b.into(), c.into()],
    };
    held(&session, every, "all of it cut", |why| {
        *why == Listed::CutAway
    });
}

/// **A list that is a tool of a cut gives no body up without a result in
/// its place**, itself or through a union: the cut would be filled where
/// the body was. Red if the press lands and the product gains what was cut
/// away.
#[test]
fn a_tool_of_a_cut_keeps_its_bodies() {
    let tol = Tol::witness();
    let (doc, [a, b, c, d]) = four();
    let (doc, list) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    for through_a_union in [false, true] {
        let (doc, tool) = if through_a_union {
            let members = Bodies::Spelled(vec![one(list)]);
            common::inserted(&doc, Node::Union { members }, tol)
        } else {
            (doc.clone(), list)
        };
        let cut_by = Node::Subtract {
            from: BodyRead::plain(Operand::Node(a)),
            tool: Bodies::Spelled(vec![one(tool)]),
        };
        let (doc, made) = common::inserted(&doc, cut_by, tol);
        let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(made), one(c)]));
        let (doc, copy) = placed(&doc, top, [0.0; 3]);
        let session = making(&doc, copy.into());
        for spec in [joined(&[c, b]), joined(&[b, c])] {
            held(
                &session,
                spec,
                "a tool",
                |why| matches!(why, Listed::Shapes(cut) if cut.id() == made),
            );
        }
    }
}

/// **A combine keeps what the product holds, and only what the product
/// shows can stop it**: a union that lands, of bodies that do not touch,
/// takes nothing from the product and adds only what it did not show. Red if a list gives a body up that a
/// cut of the product is shaped by (at the tool of a cut whose other side
/// reads the same family, or through a feature or another cut), if the
/// result goes where the cut takes it away again, or if a cut that nothing
/// shows stops the press.
#[test]
fn a_combine_keeps_what_the_product_holds() {
    let tol = Tol::witness();
    let (doc, [a, b, c, d]) = four();
    let minus = |doc: &Doc<ProfileProgram>, from: BodyRead<Formula>, tool: BodyRead<Formula>| {
        let tool = Bodies::Spelled(vec![Spell::One(tool)]);
        common::inserted(doc, Node::Subtract { from, tool }, tol)
    };
    let plain = |node: RecipeNodeId| BodyRead::plain(Operand::Node(node));
    // `x` beside `other` in the product, `other` united with `b`: what the
    // product gains, or `None` where the press is refused.
    let check = |what: &str, doc: &Doc<ProfileProgram>, x, other, gains: Option<f64>| {
        let (doc, top) = listing(doc, Bodies::Spelled(vec![one(x), one(other)]));
        let (doc, copy) = placed(&doc, top, [0.0; 3]);
        let mut session = making(&doc, copy.into());
        let before = product_volume(&session, what);
        for picks in [[other, b], [b, other]] {
            match session.combine_offer(&joined(&picks)).op {
                Ok(op) => {
                    let out = session.perform(op);
                    assert!(out.refusal.is_none(), "{what}: {:?}", out.refusal);
                    session.pump();
                    let after = product_volume(&session, what);
                    let want = before + gains.unwrap_or_default();
                    assert!(near(after, want), "{what}: {before} to {after}");
                    assert!(gains.is_some(), "{what}: lands");
                    assert!(session.perform(SessionOp::Undo).refusal.is_none());
                    session.pump();
                }
                Err(why) => assert!(gains.is_none(), "{what}: {why}"),
            }
        }
    };

    let (with_d, l) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let (next, inner) = minus(&with_d, plain(l), plain(c));
    let (next, x) = minus(&next, plain(a), plain(inner));
    check("a - (l - c)", &next, x, c, None);
    let shell = Node::shell(plain(l), common::len(0.001), Vec::new());
    let (next, shell) = common::inserted(&with_d, shell, tol);
    let (next, x) = minus(&next, plain(a), plain(shell));
    check("a - shell(l)", &next, x, c, None);
    let mut session = common::inline_without_door(with_d.clone(), tol);
    session.pump();
    let apart = session_insert(&mut session, row(d.into(), TargetAxis::Z, 2, 0.1));
    let (next, x) = minus(session.committed_doc(), plain(l), member(apart, 1));
    check("l - a body that it does not hold", &next, x, c, Some(0.0));

    let (with_c, l) = listing(&doc, Bodies::Spelled(vec![one(b), one(c)]));
    let (next, m) = listing(&with_c, Bodies::Spelled(vec![one(l), one(a)]));
    let (next, x) = minus(&next, plain(m), plain(l));
    check("[l, a] - l", &next, x, d, None);
    let mut session = common::inline_without_door(with_c.clone(), tol);
    session.pump();
    let family = session_insert(&mut session, row(l.into(), TargetAxis::Y, 2, 0.1));
    let (next, x) = minus(
        session.committed_doc(),
        member(family, 0),
        member(family, 1),
    );
    check("P[0] - P[1], P of l", &next, x, d, None);

    // Nothing shows the cut that the list shapes.
    let (next, l) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let (next, _) = minus(&next, plain(a), plain(l));
    check("d, and a - l unread", &next, d, c, Some(volume(B)));
}

/// **What shapes the product is found through a piece, an intersection, and
/// an empty product**: a union that would take `b` out of a list that
/// shapes a cut is refused, and names that cut. Red if a pick hides the list
/// behind it, or if a cut that is drawn beside an empty product is passed
/// over.
#[test]
fn a_shaping_list_is_found_wherever_the_product_reads_it() {
    let tol = Tol::witness();
    let (doc, [a, b, c, d]) = four();
    let minus = |doc: &Doc<ProfileProgram>, tool: BodyRead<Formula>| {
        let from = BodyRead::plain(Operand::Node(a));
        let tool = Bodies::Spelled(vec![Spell::One(tool)]);
        common::inserted(doc, Node::Subtract { from, tool }, tol)
    };
    let (doc, l) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let shown = |doc: &Doc<ProfileProgram>, of: &[RecipeNodeId]| {
        let entries = of.iter().map(|&node| one(node)).collect();
        let (doc, top) = listing(doc, Bodies::Spelled(entries));
        let (doc, copy) = placed(&doc, top, [0.0; 3]);
        making(&doc, copy.into())
    };
    let piece = |doc: &Doc<ProfileProgram>, copy: RecipeNodeId, of: RecipeNodeId| {
        Operand::pick(copy, vec![doc.output(of, 0).expect("a body")])
    };
    let refused = |session: &DocSession, what: &str, by: RecipeNodeId| {
        for spec in [joined(&[c, b]), joined(&[b, c])] {
            held(
                session,
                spec,
                what,
                |why| matches!(why, Listed::Shapes(cut) if cut.id() == by),
            );
        }
    };

    // The tool is a piece of a copy, and the piece a list.
    let space = doc.node_space(a).expect("a space");
    let (next, group) = listing(&doc, Bodies::Spelled(vec![one(l)]));
    let place = Node::place(
        BodyRead::plain(Operand::Node(group)),
        Operand::Var(space),
        pncad::document::stand().bundle(),
    );
    let (next, copy) = common::inserted(&next, place, tol);
    let of = BodyRead::plain(piece(&next, copy, l));
    let (next, x) = minus(&next, of);
    refused(&shown(&next, &[x, c]), "a - a piece", x);

    // The product is a piece.
    let (next, x) = minus(&doc, BodyRead::plain(Operand::Node(l)));
    let (next, both) = listing(&next, Bodies::Spelled(vec![one(x), one(c)]));
    let (next, copy) = placed(&next, both, [0.0; 3]);
    let of = piece(&next, copy, x);
    let mut session = making(&next, of);
    // The product does not show `c`, so nothing is lost with the result in
    // `b`'s place, where it goes on cutting.
    let before = product_volume(&session, "a piece");
    for of in [[b, c], [c, b]] {
        let (read, made, shown) = tried(&mut session, joined(&of), [l]);
        assert_eq!(read, [vec![made, d]], "{of:?}");
        assert!(near(shown, before), "{of:?}: {before} to {shown}");
    }

    let members = Bodies::Spelled(vec![one(l), one(a)]);
    let (next, x) = common::inserted(&doc, Node::Intersect { members }, tol);
    refused(&shown(&next, &[x, c]), "l ∩ a", x);

    // Nothing in the product: the cut is drawn, and `c` stands in a list.
    let (next, x) = minus(&doc, BodyRead::plain(Operand::Node(l)));
    let (next, _) = listing(&next, Bodies::Spelled(vec![one(c)]));
    let mut session = common::inline_without_door(next, tol);
    session.pump();
    refused(&session, "an empty product", x);
}

/// **The result takes the place of the operand that the product lists
/// itself**, before one that it shows only in a copy, whatever the order of
/// the picks, so nothing that stands there goes from there. Red if `a` goes
/// from where it stands and the result is only in the copy.
#[test]
fn the_result_stands_where_the_product_lists_an_operand_itself() {
    let tol = Tol::witness();
    let stage = stage();
    let (b, d) = (stage.b, stage.beside);
    let (doc, group) = listing(&stage.doc, Bodies::Spelled(vec![one(d), one(b)]));
    let (doc, copy) = common::inserted(&doc, common::world_place(group.into()), tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated([0.0, 0.0, 0.3]));
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(copy), one(b)]));
    let mut session = making(&doc, top.into());
    let before = product_volume(&session, "the premise");
    for picks in [[d, b], [b, d]] {
        let op = combine(&session, joined(&picks));
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
        let made = out.made.expect("a union");
        assert_eq!(session.committed_doc().upstream(top), [copy, made]);
        assert_eq!(session.committed_doc().upstream(group), [made]);
        // `d` joins `b` where `b` stands.
        let after = product_volume(&session, "united");
        assert!(near(after, before + volume(D)), "{before} to {after}");
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
        session.pump();
    }
}

/// What each of `lists` reads in `doc`, in its order.
fn read_by_each<const N: usize>(
    doc: &Doc<ProfileProgram>,
    lists: [RecipeNodeId; N],
) -> [Vec<RecipeNodeId>; N] {
    lists.map(|list| {
        let entries = viewer::lists::entries(doc, list).into_iter();
        let reads = entries.filter_map(|entry| doc.operation_of(entry.var()));
        reads.collect()
    })
}

/// `spec` pressed in `session` and undone: what each of `lists` reads after
/// it, the result, and the product's volume.
fn tried<const N: usize>(
    session: &mut DocSession,
    spec: BooleanSpec,
    lists: [RecipeNodeId; N],
) -> ([Vec<RecipeNodeId>; N], RecipeNodeId, f64) {
    let op = combine(session, spec);
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    let read = read_by_each(session.committed_doc(), lists);
    let shown = product_volume(session, "combined");
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    session.pump();
    (read, out.made.expect("a result"), shown)
}

/// **The operand that stands in every list of the others gives its place**,
/// whichever is picked first: `a` in one placed list, `b` in that and in one
/// far away, so the result is in both, and neither copy loses a body. The
/// same of three, and of an intersection. Red if the first picked gives its
/// place, and the far copy loses `b`.
#[test]
fn the_operand_in_every_list_of_the_others_gives_its_place() {
    let (doc, [a, b, c, d]) = four();
    let far = |x: f64| [x, 0.0, 0.3];
    let (doc, first) = listing(&doc, Bodies::Spelled(vec![one(a), one(b)]));
    let (doc, near_copy) = placed(&doc, first, [0.0; 3]);
    let (doc, second) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let (doc, far_copy) = placed(&doc, second, far(0.0));
    let (two, top) = listing(&doc, Bodies::Spelled(vec![one(near_copy), one(far_copy)]));
    let mut session = making(&two, top.into());
    let shared = B[0] * B[1] * A[2];
    let both = volume(A) + volume(B) - shared;
    let met = |of: [RecipeNodeId; 2]| BooleanSpec::Intersect(of.map(Into::into).to_vec());
    for (what, spec, one_of) in [
        ("a ∪ b", joined(&[a, b]), both),
        ("b ∪ a", joined(&[b, a]), both),
        ("a ∩ b", met([a, b]), shared),
        ("b ∩ a", met([b, a]), shared),
    ] {
        let (read, made, shown) = tried(&mut session, spec, [first, second]);
        assert_eq!(read, [vec![made], vec![made, d]], "{what}");
        let want = 2.0 * one_of + volume(D);
        assert!(near(shown, want), "{what}: {shown}, not {want}");
    }

    // A list outside the product that has `a` as well does not say more.
    let (beside, _) = listing(&two, Bodies::Spelled(vec![one(a), one(c)]));
    let mut session = making(&beside, top.into());
    for of in [[a, b], [b, a]] {
        let (read, made, _) = tried(&mut session, joined(&of), [first, second]);
        assert_eq!(
            read,
            [vec![made], vec![made, d]],
            "{of:?}, and a list beside"
        );
    }

    // `c` is in one list, `a` in two and `b` in those and a third.
    let (doc, third) = listing(&doc, Bodies::Spelled(vec![one(c), one(b), one(a)]));
    let (doc, third_copy) = placed(&doc, third, far(0.3));
    let copies = vec![one(near_copy), one(far_copy), one(third_copy)];
    let (doc, top) = listing(&doc, Bodies::Spelled(copies));
    let mut session = making(&doc, top.into());
    for of in [[a, b, c], [b, c, a], [c, a, b], [c, b, a]] {
        let (read, made, shown) = tried(&mut session, joined(&of), [first, second, third]);
        assert_eq!(read, [vec![made], vec![made, d], vec![made]], "{of:?}");
        let want = 3.0 * (both + volume(D)) + volume(D);
        assert!(near(shown, want), "{of:?}: {shown}, not {want}");
    }
}

/// **What the product lists itself gives its place, though the other is in a
/// shell of it**, in either order: `b` beside a shell of `[d, …]`. The union
/// is solid where `b` stood, and `d` goes from under the shell. Where all of
/// it is a placed copy, the product lists neither itself, and the one made
/// first gives its place, in either order too. Red if the picks say which.
#[test]
fn an_operand_listed_itself_gives_its_place_before_one_in_a_shell() {
    let tol = Tol::witness();
    let stage = stage();
    let (b, d) = (stage.b, stage.beside);
    let far = Spell::One(member(stage.family, 2));
    let (doc, group) = listing(&stage.doc, Bodies::Spelled(vec![one(d), far]));
    let of_group = BodyRead::plain(Operand::Node(group));
    let shell = Node::shell(of_group, common::len(0.001), Vec::new());
    let (doc, shell) = common::inserted(&doc, shell, tol);
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(shell), one(b)]));
    let mut session = making(&doc, top.into());
    for of in [[d, b], [b, d]] {
        let (read, made, _) = tried(&mut session, joined(&of), [group, top]);
        assert_eq!(read, [vec![stage.family], vec![shell, made]], "{of:?}");
    }
    assert!(b < d, "the premise: b was made first");
    let (doc, copy) = placed(&doc, top, [0.0; 3]);
    let mut session = making(&doc, copy.into());
    let [one_way, other] = [[d, b], [b, d]].map(|of| {
        let (read, made, shown) = tried(&mut session, joined(&of), [group, top]);
        assert_eq!(read, [vec![stage.family], vec![shell, made]], "{of:?}");
        shown
    });
    assert!(near(one_way, other), "{one_way}, {other}");
}

/// **Of two places, the one that can be written**, in either order, though
/// the other's body was made first: `b` stands in `l`, which cuts `a` and is
/// shown beside, and `c` alone. The result goes on cutting in `b`'s place; in
/// `c`'s, `b` would leave the cut. Red if one order is refused, or if only the
/// place of the body made first is tried.
#[test]
fn a_place_that_can_be_written_comes_before_one_that_cannot() {
    let tol = Tol::witness();
    let (doc, [c, a, b, d]) = four();
    let (doc, l) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let minus = Node::Subtract {
        from: BodyRead::plain(Operand::Node(a)),
        tool: Bodies::Spelled(vec![one(l)]),
    };
    let (doc, x) = common::inserted(&doc, minus, tol);
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(x), one(l), one(c)]));
    let (doc, copy) = placed(&doc, top, [0.0; 3]);
    let mut session = making(&doc, copy.into());
    let [one_way, other] = [[b, c], [c, b]].map(|of| {
        let (read, made, shown) = tried(&mut session, joined(&of), [l, top]);
        assert_eq!(read, [vec![made, d], vec![x, l]], "{of:?}");
        shown
    });
    assert!(near(one_way, other), "{one_way}, {other}");
}

/// Boxes in spaces of their own, each a size, a place and which space, made
/// in this order.
fn in_spaces<const N: usize>(
    boxes: [([f64; 3], [f64; 3], usize); N],
) -> (Doc<ProfileProgram>, [RecipeNodeId; N], Vec<VarId>) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("spaces", tol), tol);
    let count = boxes.iter().map(|(_, _, space)| space + 1).max();
    let spaces: Vec<VarId> = (0..count.unwrap_or(0))
        .map(|_| {
            let home = common::xy_box_in(&mut session, D);
            session.committed_doc().node_space(home).expect("a space")
        })
        .collect();
    let made = boxes.map(|(size, at, space)| {
        let made = common::xy_box_in(&mut session, size);
        let place = Node::place(
            BodyRead::plain(Operand::Node(made)),
            Operand::Var(spaces[space]),
            pncad::document::stand().bundle(),
        );
        let (doc, copy) = common::inserted(session.committed_doc(), place, tol);
        let doc = drawn::pinned(doc, copy, &drawn::translated(at));
        session = common::inline_without_door(doc, tol);
        copy
    });
    (session.committed_doc().clone(), made, spaces)
}

/// The space of what `spec` makes, and what the product then holds.
fn space_of(session: &mut DocSession, spec: BooleanSpec) -> (Option<VarId>, f64) {
    let op = combine(session, spec);
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    let made = out.made.expect("a result");
    let space = session.committed_doc().node_space(made);
    let shown = product_volume(session, "combined");
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    session.pump();
    (space, shown)
}

/// **The space is part of the place**: `b`, made first, stands in a placed
/// list of one space, and `a` in one of another that a cut there reads too.
/// `a` cannot leave its space, so in either order the result takes `a`'s
/// place, and `b` comes to it. A third operand in a third space changes
/// nothing. Red if the place is chosen before the space, so that `b`'s is
/// asked for in both.
#[test]
fn a_result_stands_in_the_space_of_a_place_that_its_operands_can_come_to() {
    let tol = Tol::witness();
    let (doc, [b, a, k, d, e], spaces) = in_spaces([
        (B, [0.0; 3], 1),
        (A, [0.0; 3], 0),
        (D, [0.0, 0.2, 0.0], 0),
        (D, [0.0, 0.1, 0.0], 1),
        (D, [0.0, 0.4, 0.0], 2),
    ]);
    let minus = Node::Subtract {
        from: BodyRead::plain(Operand::Node(k)),
        tool: Bodies::Spelled(vec![one(a)]),
    };
    let (doc, x) = common::inserted(&doc, minus, tol);
    let (doc, l1) = listing(&doc, Bodies::Spelled(vec![one(a), one(x)]));
    let (doc, l2) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let (doc, c1) = placed(&doc, l1, [0.0; 3]);
    let (doc, c2) = placed(&doc, l2, [0.3, 0.0, 0.0]);
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(c1), one(c2)]));
    for orders in [
        vec![vec![a, b], vec![b, a]],
        vec![vec![a, b, e], vec![e, b, a], vec![b, e, a]],
    ] {
        let mut held = Vec::new();
        for of in orders {
            // Each order asks a session of its own: an offer is kept.
            let mut session = making(&doc, top.into());
            let (read, made, shown) = tried(&mut session, joined(&of), [l1, l2]);
            assert_eq!(read, [vec![made, x], vec![d]], "{of:?}");
            let (space, _) = space_of(&mut session, joined(&of));
            assert_eq!(space, Some(spaces[0]), "{of:?}");
            held.push(shown);
        }
        assert!(held.iter().all(|&shown| near(shown, held[0])), "{held:?}");
    }
}

/// **Two bodies that no list shows come together in the space of the one made
/// first**, whichever is picked first. Red if the first pick says it.
#[test]
fn two_bodies_in_no_list_meet_in_the_space_of_the_one_made_first() {
    let (doc, [b, a, d], spaces) =
        in_spaces([(B, [0.0; 3], 1), (A, [0.0; 3], 0), (D, [0.0, 0.1, 0.0], 0)]);
    let (doc, copy) = placed(&doc, d, [0.0; 3]);
    for of in [[a, b], [b, a]] {
        let mut session = making(&doc, copy.into());
        let (space, _) = space_of(&mut session, joined(&of));
        assert_eq!(space, Some(spaces[1]), "{of:?}");
    }
}

/// **A place that a list holds back in one space gives way to one in
/// another**: `b`, made first, stands in a plain placed list, and `a` in one of
/// another space that cuts a third body. In `b`'s place `a` would leave the
/// cut, so in either order the result takes `a`'s and goes on cutting. Red if
/// a list's refusal in the first space is taken for the whole press's.
#[test]
fn a_place_held_back_in_one_space_gives_way_to_one_in_another() {
    let tol = Tol::witness();
    let (doc, [b, a, k, e, d], spaces) = in_spaces([
        (B, [0.0; 3], 1),
        (A, [0.0; 3], 0),
        (D, [0.0, 0.2, 0.0], 0),
        (D, [0.0, 0.3, 0.0], 0),
        (D, [0.0, 0.1, 0.0], 1),
    ]);
    let (doc, cuts) = listing(&doc, Bodies::Spelled(vec![one(a), one(e)]));
    let minus = Node::Subtract {
        from: BodyRead::plain(Operand::Node(k)),
        tool: Bodies::Spelled(vec![one(cuts)]),
    };
    let (doc, x) = common::inserted(&doc, minus, tol);
    let (doc, near_list) = listing(&doc, Bodies::Spelled(vec![one(x), one(cuts)]));
    let (doc, plain) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let (doc, c1) = placed(&doc, near_list, [0.0; 3]);
    let (doc, c2) = placed(&doc, plain, [0.3, 0.0, 0.0]);
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(c1), one(c2)]));
    for of in [[a, b], [b, a]] {
        let mut session = making(&doc, top.into());
        let (read, made, _) = tried(&mut session, joined(&of), [cuts, plain]);
        assert_eq!(read, [vec![made, e], vec![d]], "{of:?}");
        let (space, _) = space_of(&mut session, joined(&of));
        assert_eq!(space, Some(spaces[0]), "{of:?}");
    }
}

/// **Where no space will do, the refusal is one**: each of three bodies is
/// read by a cut in its own space, so none can leave it. Every order is
/// refused for the same body, the one made first of those that would have to
/// move. Red if the picks say which.
#[test]
fn bodies_that_cannot_meet_are_refused_alike_in_every_order() {
    let tol = Tol::witness();
    let (doc, [b, a, c, k, d, e], _) = in_spaces([
        (B, [0.0; 3], 1),
        (A, [0.0; 3], 0),
        (A, [0.0; 3], 2),
        (D, [0.0, 0.2, 0.0], 0),
        (D, [0.0, 0.1, 0.0], 1),
        (D, [0.0, 0.3, 0.0], 2),
    ]);
    let mut doc = doc;
    let mut shown = Vec::new();
    for (from, tool) in [(k, a), (d, b), (e, c)] {
        let minus = Node::Subtract {
            from: BodyRead::plain(Operand::Node(from)),
            tool: Bodies::Spelled(vec![one(tool)]),
        };
        let (next, x) = common::inserted(&doc, minus, tol);
        let (next, list) = listing(&next, Bodies::Spelled(vec![one(tool), one(x)]));
        let (next, copy) = placed(&next, list, [0.0; 3]);
        doc = next;
        shown.push(one(copy));
    }
    let (doc, top) = listing(&doc, Bodies::Spelled(shown));
    let said = [[a, b, c], [c, b, a], [b, c, a], [c, a, b]].map(|of| {
        let session = making(&doc, top.into());
        let offer = session.combine_offer(&joined(&of));
        format!("{:?}", offer.op.expect_err("nowhere to meet"))
    });
    for other in &said {
        assert_eq!(*other, said[0]);
    }
}

/// **A result that would shape itself is refused for one body whatever the
/// picks**: `l` cuts a list that holds `a` and `b`, and shows `c`, made first.
/// The union of the three would stand in `c`'s place and cut both, so it is
/// refused for `a`, made before `b`. Red if the first of them picked is named.
#[test]
fn a_result_that_would_shape_itself_is_refused_alike_in_every_order() {
    let tol = Tol::witness();
    let (doc, [c, a, b, d]) = four();
    let (doc, both) = listing(&doc, Bodies::Spelled(vec![one(a), one(b), one(d)]));
    let (doc, l) = listing(&doc, Bodies::Spelled(vec![one(c)]));
    let minus = Node::Subtract {
        from: BodyRead::plain(Operand::Node(both)),
        tool: Bodies::Spelled(vec![one(l)]),
    };
    let (doc, x) = common::inserted(&doc, minus, tol);
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(x), one(l)]));
    let (doc, copy) = placed(&doc, top, [0.0; 3]);
    for of in [[a, b, c], [b, a, c], [c, b, a]] {
        let session = making(&doc, copy.into());
        let offer = session.combine_offer(&joined(&of));
        let why = offer.op.expect_err("it would shape itself");
        assert!(
            matches!(&*why, Refusal::ListedInOperand { held, why: Listed::ShapesItself(_), .. } if held.id() == a),
            "{of:?}: {why:?}"
        );
    }
}

/// **A pattern picked whole takes the place that a member of it can give**: a
/// list of member 1 alone cuts a body that the product shows, beside the
/// pattern. The result stands for member 1 there and goes on cutting, as it
/// does where each member is picked. Red if the members are told apart by the
/// lists of the product alone, so that member 0 answers for all.
#[test]
fn a_pattern_picked_whole_gives_the_place_of_a_member_that_can() {
    let tol = Tol::witness();
    let stage = stage();
    let (family, b, d) = (stage.family, stage.b, stage.beside);
    let (doc, l) = listing(
        &stage.doc,
        Bodies::Spelled(vec![Spell::One(member(family, 1))]),
    );
    let minus = Node::Subtract {
        from: BodyRead::plain(Operand::Node(d)),
        tool: Bodies::Spelled(vec![one(l)]),
    };
    let (doc, x) = common::inserted(&doc, minus, tol);
    let (doc, top) = listing(&doc, Bodies::Spelled(vec![all(family), one(x)]));
    let whole = |of: [RecipeNodeId; 2]| joined(&of);
    let each = (0..3).map(|at| member(family, at)).chain([b.into()]);
    let mut held = Vec::new();
    for spec in [
        whole([family, b]),
        whole([b, family]),
        BooleanSpec::Union(each.collect()),
    ] {
        let mut session = making(&doc, top.into());
        let (read, made, shown) = tried(&mut session, spec, [l]);
        assert_eq!(read, [vec![made]]);
        held.push(shown);
    }
    assert!(held.iter().all(|&shown| near(shown, held[0])), "{held:?}");
}

/// **A cut stands where the body cut stood**, however the product shows it,
/// and the tool that the product lists itself goes: in a far copy, in a
/// shell, and in a list with a hole in it already. So what was made of the
/// body cut is made of the result, and holds all that it did. Red if the
/// result takes the tool's place, and leaves the shell or the first hole.
#[test]
fn a_cut_stands_where_the_body_cut_stood() {
    let tol = Tol::witness();
    let stage = stage();
    let (b, d) = (stage.b, stage.beside);
    let far = Spell::One(member(stage.family, 2));
    let (doc, group) = listing(&stage.doc, Bodies::Spelled(vec![one(d), far]));
    let copy = |doc: &Doc<ProfileProgram>, of: RecipeNodeId, by: [f64; 3]| {
        let (doc, copy) = common::inserted(doc, common::world_place(of.into()), tol);
        (drawn::pinned(doc, copy, &drawn::translated(by)), copy)
    };
    let of_group = BodyRead::plain(Operand::Node(group));
    let shell = Node::shell(of_group.clone(), common::len(0.001), Vec::new());
    // A drill that takes half of `d`.
    let mut session = common::inline_without_door(doc.clone(), tol);
    let raw = common::xy_box_in(&mut session, D);
    let (drilled, drill) = copy(session.committed_doc(), raw, [D[0] / 2.0, 0.1, 0.0]);
    let minus = Node::Subtract {
        from: of_group,
        tool: Bodies::Spelled(vec![one(drill)]),
    };
    for (what, (doc, x)) in [
        ("a far copy", copy(&doc, group, [0.0, 0.0, 0.3])),
        ("a shell", common::inserted(&doc, shell, tol)),
        ("drilled", common::inserted(&drilled, minus, tol)),
    ] {
        let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(x), one(b)]));
        let mut session = making(&doc, top.into());
        let before = product_volume(&session, what);
        let op = combine(&session, cut(d, b));
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{what}: {:?}", out.refusal);
        session.pump();
        let made = out.made.expect("a cut");
        let reads = |node| session.committed_doc().upstream(node);
        assert_eq!(reads(group), [made, stage.family], "{what}");
        assert_eq!(reads(top), [x], "{what}: the tool is used up");
        // `b` does not meet `d`, so the cut takes nothing from it.
        let after = product_volume(&session, what);
        assert!(
            near(after, before - volume(B)),
            "{what}: {before} to {after}"
        );
    }
}

/// **No result stands in a list that shapes what it is made of**: `a − l`,
/// `c` a drill of `l` and shown beside it. A union of `a` with `c` among the
/// drills would cut `a` by itself, and a cut of `c` by `a` would fill the
/// hole. Red if either lands.
#[test]
fn a_result_does_not_cut_what_it_is_made_of() {
    let tol = Tol::witness();
    let (doc, [a, b, c, _]) = four();
    let (doc, l) = listing(&doc, Bodies::Spelled(vec![one(c), one(b)]));
    let minus = Node::Subtract {
        from: BodyRead::plain(Operand::Node(a)),
        tool: Bodies::Spelled(vec![one(l)]),
    };
    let meet = Node::Intersect {
        members: Bodies::Spelled(vec![one(l), one(a)]),
    };
    for (what, node) in [("a - l", minus), ("l ∩ a", meet)] {
        let (doc, x) = common::inserted(&doc, node, tol);
        let (doc, top) = listing(&doc, Bodies::Spelled(vec![one(x), one(c)]));
        let (doc, copy) = placed(&doc, top, [0.0; 3]);
        let session = making(&doc, copy.into());
        for spec in [joined(&[a, c]), joined(&[c, a]), cut(c, a)] {
            held(
                &session,
                spec,
                what,
                |why| matches!(why, Listed::ShapesItself(cut) if cut.id() == x),
            );
        }
        // The drill cut by the plate, which the product lists itself or
        // holds in the cut alone: the result goes in the drill's place.
        let (doc, beside) = listing(&doc, Bodies::Spelled(vec![one(x), one(a)]));
        for shown in [x, beside] {
            let (doc, copy) = placed(&doc, shown, [0.0; 3]);
            held(
                &making(&doc, copy.into()),
                cut(b, a),
                what,
                |why| matches!(why, Listed::ShapesItself(cut) if cut.id() == x),
            );
        }
        // Two drills are one drill.
        assert!(session.combine_offer(&joined(&[b, c])).op.is_ok(), "{what}");
        // The same, with that cut or intersection the drill of another.
        let (doc, block) = {
            let mut session = common::inline_without_door(doc.clone(), tol);
            let raw = common::xy_box_in(&mut session, [0.1, 0.1, 0.05]);
            (session.committed_doc().clone(), raw)
        };
        let space = doc.node_space(a).expect("a space");
        let block = Node::place(
            BodyRead::plain(Operand::Node(block)),
            Operand::Var(space),
            pncad::document::stand().bundle(),
        );
        let (doc, block) = common::inserted(&doc, block, tol);
        let outer = Node::Subtract {
            from: BodyRead::plain(Operand::Node(block)),
            tool: Bodies::Spelled(vec![one(x)]),
        };
        let (doc, outer) = common::inserted(&doc, outer, tol);
        let (doc, copy) = placed(&doc, outer, [0.0; 3]);
        let session = making(&doc, copy.into());
        held(
            &session,
            cut(c, a),
            what,
            |why| matches!(why, Listed::ShapesItself(cut) if cut.id() == x),
        );
        // Neither place can be written, and the refusal is that of the one
        // made first: in `a`'s, `c` would leave the drills.
        for of in [[a, c], [c, a]] {
            held(
                &session,
                joined(&of),
                what,
                |why| matches!(why, Listed::Shapes(cut) if cut.id() == outer),
            );
        }
    }
}

/// **A family less some members is, to a combine, the members that stay**:
/// `m − l` or `l ∩ m`, `m` or `l` written with the members left out or with those that
/// stay, answers a union of two operands alike, in either order. A member that
/// `m` leaves out is no material of the cut, so a union with it may stand
/// among the drills; one that stays is, unless the result takes its place in
/// `m` too; and a family less all its members holds
/// nothing of the body it copies. Red if an entry is read as its whole
/// family.
#[test]
fn a_combine_reads_a_family_less_members_as_those_that_stay() {
    const LANDS: &str = "lands";
    let tol = Tol::witness();
    let Stage {
        doc,
        family,
        b,
        beside,
    } = stage();
    let copied = *doc.upstream(family).first().expect("what it copies");
    let at = |at| Spell::One(member(family, at));
    let but = |out: &[i64]| {
        let keys = out.iter().map(|&at| vec![Formula::count(at)]).collect();
        Spell::less(BodyRead::plain(family), keys)
    };
    let of = |at| member(family, at);
    let plain = |node: RecipeNodeId| BodyRead::from(node);
    let drill = || vec![one(b)];
    let cases = [
        (
            "one left out of what is cut",
            [vec![but(&[0])], vec![at(1), at(2)]],
            [drill(), drill()],
            [of(0), plain(b)],
            LANDS,
        ),
        (
            "one that stays in what is cut",
            [vec![but(&[1])], vec![at(0), at(2)]],
            [drill(), drill()],
            [of(0), plain(b)],
            // The result stands in what is cut, and the drills are none.
            "emptied",
        ),
        (
            "one that goes from the drills",
            [vec![at(1), one(beside)], vec![at(1), one(beside)]],
            [vec![all(family)], vec![at(0), at(1), at(2)]],
            [of(0), of(1)],
            LANDS,
        ),
        (
            "none that stays",
            [vec![one(beside), but(&[0, 1, 2])], vec![one(beside)]],
            [drill(), drill()],
            [plain(copied), plain(b)],
            LANDS,
        ),
    ];
    let shared = [
        ("one that goes from an intersection", [of(0), of(1)], LANDS),
        (
            "all that go from an intersection",
            [plain(family), plain(b)],
            "itself",
        ),
    ];
    // It meets member 1 itself, and what is cut is read by nothing.
    let shared = shared.map(|(what, picks, want)| {
        let cut = || vec![one(beside)];
        let met = [vec![all(family)], vec![at(0), at(1), at(2)]];
        ((what, [cut(), cut()], met, picks, want), true)
    });
    let cuts = cases.into_iter().map(|case| (case, false));
    for ((what, cut, drills, picks, want), shared) in cuts.chain(shared) {
        let answers = cut.into_iter().zip(drills).map(|(cut, drills)| {
            let (doc, m) = listing(&doc, Bodies::Spelled(cut));
            let (doc, l) = listing(&doc, Bodies::Spelled(drills));
            let shaped = if shared {
                Node::Intersect {
                    members: Bodies::Spelled(vec![one(l), at(1)]),
                }
            } else {
                Node::Subtract {
                    from: BodyRead::plain(Operand::Node(m)),
                    tool: Bodies::Spelled(vec![one(l)]),
                }
            };
            let (doc, x) = common::inserted(&doc, shaped, tol);
            let mut session = making(&doc, x.into());
            let before = product_volume(&session, what);
            let mut other_way = picks.to_vec();
            other_way.reverse();
            let lands = |picks| session.combine_offer(&BooleanSpec::Union(picks)).op;
            let offer = lands(picks.to_vec());
            assert_eq!(offer.is_ok(), lands(other_way).is_ok(), "{what}");
            match offer {
                Err(why) => {
                    let said = match &*why {
                        Refusal::ListedInOperand { why, .. } => match why {
                            Listed::ShapesItself(cut) if cut.id() == x => "itself",
                            Listed::ReadBy { reader, .. } if reader.id() == x => "emptied",
                            _ => "another",
                        },
                        _ => "another",
                    };
                    (said, 1.0)
                }
                Ok(op) => {
                    let out = session.perform(op);
                    assert!(out.refusal.is_none(), "{what}: {:?}", out.refusal);
                    session.pump();
                    let shown = product_volume(&session, what);
                    // Each of these is where it was, in the cut or shared.
                    if what.starts_with("one that goes") {
                        assert!(near(shown, before), "{what}: {before} to {shown}");
                    }
                    (LANDS, shown)
                }
            }
        });
        let answers: Vec<(&str, f64)> = answers.collect();
        let alike = answers.iter().all(|(said, _)| *said == want);
        let alike = alike && near(answers[0].1, answers[1].1);
        assert!(alike, "{what}: {answers:?}");
    }
}

/// **A cut leaves its tool in a list that shapes the product**, where it
/// goes on cutting, so one drill cuts two bodies: by one cut, by a second
/// with the same tool, and by a cut of each member of a family. The body
/// cut gives way to the result there as elsewhere. By volume. Red if the
/// result takes the drill's place, which cuts the first body with it, or if
/// the drill goes, which fills its hole.
#[test]
fn a_cut_leaves_its_tool_where_it_shapes_the_product() {
    let tol = Tol::witness();
    let (doc, [a, b, c, d]) = four();
    let drilled = |doc: &Doc<ProfileProgram>, l: RecipeNodeId| {
        let from = BodyRead::plain(Operand::Node(a));
        let tool = Bodies::Spelled(vec![one(l)]);
        common::inserted(doc, Node::Subtract { from, tool }, tol)
    };
    let (next, l) = listing(&doc, Bodies::Spelled(vec![one(b), one(d)]));
    let (next, x) = drilled(&next, l);
    let (next, top) = listing(&next, Bodies::Spelled(vec![one(x), one(c)]));
    let (next, copy) = placed(&next, top, [0.0; 3]);
    let mut session = making(&next, copy.into());
    let before = product_volume(&session, "drilled");
    for cut_body in [c, d] {
        let reads = |session: &DocSession| session.committed_doc().upstream(l);
        let op = combine(&session, cut(cut_body, b));
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
        let made = out.made.expect("a cut");
        let kept = if cut_body == d { [b, made] } else { [b, d] };
        assert_eq!(reads(&session), kept, "the drill stays, and `d` gives way");
        // Neither `c` nor `d` meets `b`.
        let after = product_volume(&session, "again");
        assert!(near(after, before), "{before} to {after}");
    }

    let stage = stage();
    let entries = vec![all(stage.family), one(stage.b)];
    let (doc, l) = listing(&stage.doc, Bodies::Spelled(entries));
    let from = BodyRead::plain(Operand::Node(stage.beside));
    let tool = Bodies::Spelled(vec![one(l)]);
    let (doc, x) = common::inserted(&doc, Node::Subtract { from, tool }, tol);
    let mut session = making(&doc, x.into());
    let each = combine_each(&mut session, stage.family, stage.b);
    let out = session.perform(each);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let made = out.made.expect("the cuts");
    assert_eq!(session.committed_doc().upstream(l), [made, stage.b]);
}

/// **A piece is not cut by a list that holds it**, as a body is not. Red if
/// the cut is offered, and leaves nothing.
#[test]
fn a_piece_is_not_cut_by_a_list_that_holds_it() {
    let stage = stage();
    let (doc, list, _) = mixed(&stage);
    let session = making(&doc, list.into());
    let piece = viewer::lists::entries(&doc, list)[2]
        .written
        .afresh
        .read()
        .clone();
    held(&session, cut(piece, list), "a piece", |why| {
        *why == Listed::Cuts
    });
}

/// **Each member cut by a body of the product leaves a list of none of them
/// alone**: the tool's entry stays, and no family comes in. Red if the
/// product gains members that nothing listed.
#[test]
fn each_member_cut_leaves_a_list_of_the_tool_alone() {
    let stage = stage();
    let entries = vec![one(stage.b), one(stage.beside)];
    let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries));
    let (doc, unread) = listing(
        &doc,
        Bodies::Spelled(vec![Spell::One(member(stage.family, 1))]),
    );
    let mut session = making(&doc, list.into());
    let each = combine_each(&mut session, stage.family, stage.b);
    let stood = volume(B) + volume(D);
    pressed(
        &mut session,
        each,
        "the tool",
        stood,
        Out::Made,
        |doc, made| {
            assert_eq!(listed(doc), [whole(stage.b), whole(stage.beside)]);
            let entry = &viewer::lists::entries(doc, unread)[0];
            assert_eq!(doc.operation_of(entry.var()), made, "in the member's place");
            assert!(entry.is_member(), "and that member alone");
        },
    );
}

/// **One member's half taken leaves every other half in the list**, the
/// same half of the other members among them: by a union, and by a press
/// that takes it out of the product. Red if a half is known by its side
/// alone.
#[test]
fn a_half_of_one_member_taken_leaves_the_other_halves() {
    let stage = stage();
    let (family, beside) = (stage.family, stage.beside);
    let mut session = common::inline_without_door(stage.doc.clone(), Tol::witness());
    session.pump();
    let split = SessionOp::EachMember(EachMember::Split {
        target: family.into(),
        plane: common::cut_across(&session, beside, A[2] / 2.0),
    });
    let split = session_insert(&mut session, split);
    let half = |port, at| BodyRead::indexed(Operand::output(split, port), vec![Formula::count(at)]);
    let halves = [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)];
    let entries = halves.map(|(port, at)| Spell::One(half(port, at)));
    let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries.to_vec()));
    let mut session = making(&doc, list.into());
    let before = viewer::lists::of_the_product(session.committed_doc());
    let union = combine(
        &session,
        BooleanSpec::Union(vec![half(0, 1), beside.into()]),
    );
    let all = 3.0 * volume(A);
    pressed(
        &mut session,
        union,
        "one half",
        all + volume(D),
        Out::Nothing,
        |doc, made| {
            let after = viewer::lists::of_the_product(doc);
            assert_eq!(after.len(), before.len());
            for (at, (was, now)) in before.iter().zip(&after).enumerate() {
                if at == 2 {
                    assert_eq!(doc.operation_of(now.var()), made, "the union");
                } else {
                    assert_eq!(was.reads, now.reads, "entry {at}");
                }
            }
        },
    );
    let take = SessionOp::TakeFromProduct {
        node: split,
        body: Some(viewer::world::half_body(1, 0)),
    };
    pressed(
        &mut session,
        take,
        "out",
        all - volume(A) / 2.0,
        Out::Node(split),
        |doc, _| {
            let reads = |entries: &[viewer::lists::Entry]| -> Vec<_> {
                entries.iter().map(|entry| entry.reads.clone()).collect()
            };
            let mut rest = reads(&before);
            rest.remove(2);
            assert_eq!(reads(&viewer::lists::of_the_product(doc)), rest);
        },
    );
}

/// **No combine over random lists loses a body that it does not name**:
/// boxes in the world, lists of them and of each other, copies of those and
/// features on them, and a product of any. Every box that the press does
/// not name is in the product as often as before, and one that is named
/// goes from it only for the result. Red if a list
/// that something else reads gives a body up, or if the result goes where
/// the product does not look.
#[test]
fn random_combines_lose_no_body_they_do_not_name() {
    let mut rng = test_utils::fuzz::start("lists-combines");
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("random", tol), tol);
    let boxes = [0.0, 0.1, 0.2, 0.3].map(|up| {
        let made = common::xy_box_in(&mut session, D);
        let (doc, copy) = common::world_copy(session.committed_doc(), made, tol);
        let doc = drawn::pinned(doc, copy, &drawn::translated([0.0, up, 0.0]));
        session = common::inline_without_door(doc, tol);
        copy
    });
    let base = session.committed_doc().clone();
    let (mut landed, mut refused) = (0, 0);
    for round in 0..test_utils::fuzz::scaled(24) {
        // Two lists of boxes, then lists, features and copies of any of
        // these, each mostly of what came last, so that chains form.
        let (mut doc, mut bodies) = (base.clone(), boxes.to_vec());
        for step in 0..2 + 1 + rng.below(4) {
            let mut some = BTreeSet::from([bodies[bodies.len() - 1 - rng.below(2)]]);
            while some.len() < 2 {
                some.insert(bodies[rng.below(bodies.len())]);
            }
            let members = Bodies::Spelled(some.into_iter().map(one).collect());
            let node = match rng.below(4) {
                0 if step > 1 => Node::Union { members },
                1 if step > 1 => common::world_place(bodies[bodies.len() - 1].into()),
                _ => Node::Assemble { members },
            };
            let (next, made) = common::inserted(&doc, node, tol);
            (doc, bodies) = (next, bodies.into_iter().chain([made]).collect());
        }
        let last = bodies.len() - 1;
        let mut session = making_unread(&doc, bodies[last - rng.below(2)].into());
        let lists = |&at: &RecipeNodeId| matches!(doc.node(at), Some(Node::Assemble { .. }));
        let lists: Vec<RecipeNodeId> = bodies.iter().copied().filter(lists).collect();
        let list = lists[rng.below(lists.len())];
        // One of the boxes it holds, or any body.
        let within: Vec<usize> = boxes_of(&doc, list, &boxes).into_iter().collect();
        let other = if rng.below(4) == 0 {
            bodies[rng.below(bodies.len())]
        } else {
            boxes[within[rng.below(within.len())]]
        };
        let (first, second) = if rng.below(2) == 0 {
            (list, other)
        } else {
            (other, list)
        };
        let cuts = rng.below(2) == 0;
        let spec = if cuts {
            cut(first, second)
        } else {
            joined(&[first, second])
        };
        let what = format!("round {round}: {spec:?} ({})", test_utils::fuzz::replay());
        let Ok(op) = session.combine_offer(&spec).op else {
            refused += 1;
            continue;
        };
        landed += 1;
        let before = held_boxes(session.committed_doc(), &boxes);
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{what}: {:?}", outcome.refusal);
        let after = held_boxes(session.committed_doc(), &boxes);
        let named = |node| boxes_of(&doc, node, &boxes);
        let (first, second) = (named(first), named(second));
        let made = outcome.made.expect("a result");
        let doc = session.committed_doc();
        let result = common::times_in_the_product(doc, |_| true).contains_key(&(made, 0));
        for at in 0..boxes.len() {
            let (was, now) = (before[at], after[at]);
            if !first.contains(&at) && !second.contains(&at) {
                assert_eq!(now, was, "{what}: box {at} is not named");
            }
            // What is cut may be cut away, and a tool is in no result.
            assert!(now >= was || result, "{what}: box {at} went for no result");
            assert!(cuts || now > 0 || was == 0, "{what}: box {at} is gone");
        }
    }
    eprintln!("{landed} landed, {refused} refused");
}

/// [`making`], for a product that need not gather.
fn making_unread(doc: &Doc<ProfileProgram>, product: Operand) -> DocSession {
    let edit = DocEdit::SetProduct {
        product: Some(product),
    };
    let doc = pncad::document::apply(doc, &edit, Tol::witness()).expect("the slot");
    let mut session = common::inline_without_door(doc.doc, Tol::witness());
    session.pump();
    session
}

/// How often the product holds each of `boxes`.
fn held_boxes(doc: &Doc<ProfileProgram>, boxes: &[RecipeNodeId]) -> Vec<usize> {
    let times = common::times_in_the_product(doc, |_| true);
    let of = |node: &RecipeNodeId| times.get(&(*node, 0)).copied().unwrap_or_default();
    boxes.iter().map(of).collect()
}

/// Which of `boxes` the body of `node` is made of.
fn boxes_of(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    boxes: &[RecipeNodeId],
) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    let mut next = vec![node];
    while let Some(at) = next.pop() {
        found.extend(boxes.iter().position(|&of| of == at));
        next.extend(
            viewer::world::made_of(doc, at)
                .into_iter()
                .map(|read| read.node),
        );
    }
    found
}

mod review_10573 {
    #![allow(clippy::print_stderr)]
    use super::*;
    use pncad::prelude::BooleanOp;

    fn vol(session: &DocSession) -> String {
        let tol = Tol::witness();
        let Some((doc, ev)) = session.landed_pair() else { return "not landed".into() };
        match pncad::document::product(doc, ev, tol) {
            Err(e) => format!("NO PRODUCT: {e}"),
            Ok(body) if body.points().next().is_none() => "EMPTY BODY".into(),
            Ok(body) => {
                let body = topo::Built::of(pncad::topo::Body::clone(&body));
                match pncad::topo::finish(body, tol) {
                    Err(e) => format!("tier3 {e:?}"),
                    Ok(b) => format!("{:.3e}", pncad::topo::test_support::pinned_volume("m", &b, tol).volume),
                }
            }
        }
    }
    fn state(session: &DocSession) -> String {
        let doc = session.committed_doc();
        let slot = doc.product().and_then(|v| doc.operation_of(v)).map(|n| format!("{n}"));
        format!("vol {} | slot {slot:?} | listed {:?} | outside {:?} | at rest {:?}", vol(session), listed(doc), outside(session), session.at_rest())
    }
    fn go(session: &mut DocSession, what: &str, op: SessionOp) -> Option<RecipeNodeId> {
        let out = session.perform(op);
        session.pump();
        if let Some(r) = &out.refusal {
            eprintln!("  {what}: REFUSED {:?}", format!("{r:?}").chars().take(300).collect::<String>());
        } else {
            eprintln!("  {what}: {}", state(session));
        }
        out.made
    }
    fn reopened(session: &DocSession) -> DocSession {
        let tol = Tol::witness();
        let text = pncad::document::save(session.committed_doc(), tol).expect("saves");
        let mut s = common::inline_without_door(pncad::document::load(&text, tol).expect("opens"), tol);
        s.pump();
        s
    }
    fn chamfer_of(session: &DocSession, family: RecipeNodeId, i: u32) -> SessionOp {
        let ev = session.evaluation().expect("landed");
        let read = session.committed_doc().output(family, 0).expect("family");
        let edge = pncad::select::all_edges(ev, family).into_iter().find(|name| {
            pncad::select::member_entity(ev, read, name).is_some_and(|(at, _)| at == [i]) && format!("{name:?}").contains("LateralEdge")
        }).expect("edge");
        SessionOp::AddChamfer { target: family, distance: len(0.002), selection: vec![edge] }
    }
    fn fillet_of(session: &DocSession, family: RecipeNodeId, i: u32) -> SessionOp {
        let SessionOp::AddChamfer { target, distance, selection } = chamfer_of(session, family, i) else { panic!() };
        SessionOp::AddFillet { target, radius: distance, selection }
    }
    const DEL: fn(RecipeNodeId) -> SessionOp = |node| SessionOp::DeleteNode { node };

    #[test]
    fn v1_gestures() {
        let stage = stage();
        let (family, b) = (stage.family, stage.b);
        for (what, spec) in [
            ("union", BooleanSpec::Union(vec![member(family, 0), b.into()])),
            ("b first", BooleanSpec::Union(vec![b.into(), member(family, 0)])),
            ("intersect", BooleanSpec::Intersect(vec![member(family, 0), b.into()])),
            ("from", BooleanSpec::Subtract { from: member(family, 0), tool: vec![b.into()] }),
            ("tool", BooleanSpec::Subtract { from: b.into(), tool: vec![member(family, 0)] }),
            ("two members", BooleanSpec::Union(vec![member(family, 0), member(family, 2), b.into()])),
        ] {
            let mut s = making(&stage.doc, family.into());
            eprintln!("V1 {what}: {}", state(&s));
            let op = combine(&s, spec);
            let made = go(&mut s, "press", op);
            for n in [4, 2, 0] {
                let mut t = common::inline_without_door(recounted(s.committed_doc(), family, n), Tol::witness());
                t.pump();
                eprintln!("  count {n}: {}", state(&t));
            }
            let Some(made) = made else { continue };
            go(&mut s, "delete", DEL(made));
            go(&mut s, "undo", SessionOp::Undo);
            go(&mut s, "redo", SessionOp::Redo);
            let mut s = reopened(&s);
            eprintln!("  reopened: {}", state(&s));
            go(&mut s, "add member 0 back", SessionOp::AddToProduct { node: family, body: Some(0) });
            go(&mut s, "take member 0 out", SessionOp::TakeFromProduct { node: family, body: Some(0) });
        }
    }

    /// Each member featured in turn, then deleted in each order.
    #[test]
    fn v5_orders() {
        let stage = stage();
        let family = stage.family;
        for order in [[0usize, 1], [1, 0]] {
            let mut s = making(&stage.doc, family.into());
            let first = s.committed_doc().clone();
            eprintln!("V5 order {order:?}: {}", state(&s));
            let op = chamfer_of(&s, family, 0);
            let c0 = go(&mut s, "chamfer 0", op).expect("made");
            let op = fillet_of(&s, family, 1);
            let c1 = go(&mut s, "fillet 1", op).expect("made");
            for i in order {
                go(&mut s, &format!("delete of {i}"), DEL([c0, c1][i]));
            }
            eprintln!("  document as it was: {}; product read same {}", s.committed_doc().bit_eq(&first), s.committed_doc().product() == first.product());
        }
        // All three taken, then the count goes up.
        let mut s = making(&stage.doc, family.into());
        for i in 0..3 {
            let op = chamfer_of(&s, family, i);
            go(&mut s, &format!("V4 chamfer {i}"), op);
        }
        let mut t = common::inline_without_door(recounted(s.committed_doc(), family, 4), Tol::witness());
        t.pump();
        eprintln!("V4 count 4: {}", state(&t));
    }

    /// The feature of a member alone in the product, deleted.
    #[test]
    fn v3_lone_feature_in_the_slot() {
        let stage = stage();
        let family = stage.family;
        let mut s = common::inline_without_door(stage.doc.clone(), Tol::witness());
        s.pump();
        let op = fillet_of(&s, family, 1);
        let f = go(&mut s, "V3 fillet of 1", op).expect("made");
        go(&mut s, "add to product", SessionOp::AddToProduct { node: f, body: None });
        let out = s.perform(DEL(f));
        eprintln!("V3 delete: {}", out.refusal.as_ref().map_or("lands".into(), |r| pncad_said(&s, r)));
        s.pump();
        eprintln!("V3 after: {}", state(&s));
    }
    fn pncad_said(s: &DocSession, r: &Refusal) -> String {
        format!("{} [[{}]]", viewer::nodes::said_in(s.committed_doc(), &r.said(pncad::document::Speaker::of(s.committed_doc()), None)), format!("{r:?}").chars().take(200).collect::<String>())
    }

    /// A list that leaves a member out and lists it by itself last.
    #[test]
    fn v6_a_list_of_all_but_one_and_that_one() {
        let tol = Tol::witness();
        for (what, entries) in [
            ("less 0 then 0", (|f| vec![Spell::less(BodyRead::plain(f), vec![vec![Formula::count(0)]]), Spell::One(member(f, 0))]) as fn(RecipeNodeId) -> Vec<Entry>),
            ("0 then less 0", |f| vec![Spell::One(member(f, 0)), Spell::less(BodyRead::plain(f), vec![vec![Formula::count(0)]])]),
            ("two halves", |f| vec![Spell::less(BodyRead::plain(f), vec![vec![Formula::count(0)]]), Spell::less(BodyRead::plain(f), vec![vec![Formula::count(1)], vec![Formula::count(2)]])]),
        ] {
            let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
            let a = common::xy_box_in(&mut session, A);
            let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
            let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries(across)));
            let mut s = common::inline_without_door(doc, tol);
            s.pump();
            eprintln!("V6 {what}");
            go(&mut s, "add the list", SessionOp::AddToProduct { node: list, body: None });
            eprintln!("  list entries {:?}", viewer::lists::entries(s.committed_doc(), list).iter().map(|e| format!("{:?}", e.reads)).collect::<Vec<_>>());
            // In the world: the slot reads the list itself.
            let stage = stage();
            let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries(stage.family)));
            let mut s = making(&doc, list.into());
            eprintln!("V6 world {what}: {}", state(&s));
            for i in 0..3 {
                let spec = BooleanSpec::Union(vec![member(stage.family, i), stage.beside.into()]);
                let op = combine(&s, spec);
                go(&mut s, &format!("union of {i}"), op);
                s.perform(SessionOp::Undo);
                s.pump();
            }
            go(&mut s, "each cut", { let mut t = making(&doc, list.into()); combine_each(&mut t, stage.family, stage.b) });
        }
    }

    /// The family in another space, listed less one, brought into the world.
    #[test]
    fn v7_brought_in() {
        let tol = Tol::witness();
        let stage = stage();
        let family = stage.family;
        for (what, entries) in [
            ("less 0", vec![Spell::less(BodyRead::plain(family), vec![vec![Formula::count(0)]])]),
            ("less 0, 0", vec![Spell::less(BodyRead::plain(family), vec![vec![Formula::count(0)]]), Spell::One(member(family, 0))]),
        ] {
            for shelled in [false, true] {
                let (doc, list) = listing(&stage.doc, Bodies::Spelled(entries.clone()));
                let mut s = making(&doc, list.into());
                if shelled {
                    let shell = Node::shell(member(family, 0), len(0.002), Vec::new());
                    let (doc, _) = common::inserted(s.committed_doc(), shell, tol);
                    s = common::inline_without_door(doc, tol);
                }
                let (doc, space) = common::inserted(s.committed_doc(), Node::Space, tol);
                let away = DocEdit::SetParam {
                    node: family,
                    slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Space),
                    value: pncad::document::SlotValue::Read(space.into()),
                    fresh: Vec::new(),
                };
                let doc = pncad::document::apply(&doc, &away, tol).expect("leaves");
                let mut s = common::inline_without_door(doc.doc, tol);
                s.pump();
                go(&mut s, &format!("V7 {what} shelled {shelled}: into world"), SessionOp::ProductIntoWorld);
            }
        }
    }

    /// What reads a fillet of a member, by reader, on delete.
    #[test]
    fn v8_readers_of_a_deleted_feature() {
        let stage = stage();
        let family = stage.family;
        let mut s = making(&stage.doc, family.into());
        let op = fillet_of(&s, family, 1);
        let f = go(&mut s, "V8 fillet", op).expect("made");
        let plane = common::cut_across(&s, stage.beside, A[2] / 2.0);
        for (what, op) in [
            ("split", SessionOp::AddSplit { target: f.into(), plane: plane.clone() }),
            ("subtract", combine(&s, BooleanSpec::Subtract { from: f.into(), tool: vec![stage.b.into()] })),
            ("tool", combine(&s, BooleanSpec::Subtract { from: stage.beside.into(), tool: vec![f.into()] })),
            ("union", combine(&s, BooleanSpec::Union(vec![f.into(), stage.b.into()]))),
            ("pattern", row(f.into(), TargetAxis::Y, 2, 0.05)),
        ] {
            let mut s = common::inline_without_door(s.committed_doc().clone(), Tol::witness());
            s.pump();
            let made = go(&mut s, what, op);
            let n = s.committed_doc().ids().len();
            let out = s.perform(DEL(f));
            eprintln!("   delete: {}", out.refusal.as_ref().map_or("lands".into(), |r| pncad_said(&s, r)));
            s.pump();
            eprintln!("   reader live {:?}; nodes {n} -> {}; {}", made.map(|m| s.committed_doc().node(m).is_some()), s.committed_doc().ids().len(), state(&s));
        }
    }

    /// The tool at each op with a click, for the seat a click takes.
    #[test]
    fn v9_combine_through_a_variable_index() {
        let stage = stage();
        let family = stage.family;
        let tol = Tol::witness();
        let def = pncad::document::VarDecl::Free(pncad::document::FreeVar::Count { value: 0 });
        let name = pncad::document::VarName::new("which").expect("a name");
        let doc = pncad::document::apply(&stage.doc, &DocEdit::DeclareVar { name: name.clone(), def }, tol).expect("declares").doc;
        let mut s = making(&doc, family.into());
        let var = s.committed_doc().var_named("which").expect("named");
        let read = BodyRead::indexed(family, vec![Formula::var(var, pncad::document::Dimension::Count)]);
        let spec = BooleanSpec::Union(vec![read, stage.b.into()]);
        let op = SessionOp::AddBoolean { spec, relates: Vec::new() };
        go(&mut s, "V9 union of xs[which]", op);
        eprintln!("  entries {:?}", viewer::lists::of_the_product(s.committed_doc()).iter().map(|e| format!("{:?}", e.written.kept)).collect::<Vec<_>>());
        let _ = BooleanOp::Union;
    }

    /// Every member featured, then every feature deleted.
    #[test]
    fn w1_all_three_and_back() {
        let stage = stage();
        let family = stage.family;
        for order in [[0usize, 1, 2], [2, 1, 0]] {
            let mut s = making(&stage.doc, family.into());
            let mut made = Vec::new();
            for i in 0..3 {
                let op = chamfer_of(&s, family, i);
                made.push(go(&mut s, &format!("W1 chamfer {i}"), op).expect("made"));
            }
            for i in order {
                go(&mut s, &format!("delete of {i}"), DEL(made[i]));
            }
            let mut t = common::inline_without_door(recounted(s.committed_doc(), family, 4), Tol::witness());
            t.pump();
            eprintln!("  W1 count 4 after: {}", state(&t));
        }
    }
    /// The group door over a list in its own space that spells one family twice.
    #[test]
    fn w2_group_door() {
        let tol = Tol::witness();
        let key = |i| vec![Formula::count(i)];
        for (what, entries) in [
            ("less 0 then 0", (|f| vec![Spell::less(BodyRead::plain(f), vec![vec![Formula::count(0)]]), Spell::One(member(f, 0))]) as fn(RecipeNodeId) -> Vec<Entry>),
            ("0 then less 0", |f| vec![Spell::One(member(f, 0)), Spell::less(BodyRead::plain(f), vec![vec![Formula::count(0)]])]),
            ("less 0", |f| vec![Spell::less(BodyRead::plain(f), vec![vec![Formula::count(0)]])]),
            ("written out", |f| (0..3).map(|i| Spell::One(member(f, i))).collect()),
        ] {
            for body in [0, 1] {
                for copied in [false, true] {
                    let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
                    let a = common::xy_box_in(&mut session, A);
                    let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
                    let (mut doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries(across)));
                    if copied {
                        doc = common::inserted(&doc, common::world_place(list.into()), tol).0;
                    }
                    let mut s = common::inline_without_door(doc, tol);
                    s.pump();
                    go(&mut s, &format!("W2 {what} copied {copied}: add member {body}"), SessionOp::AddToProduct { node: across, body: Some(body) });
                    eprintln!("     entries {:?}", viewer::lists::entries(s.committed_doc(), list).iter().map(|e| format!("{:?}", e.reads)).collect::<Vec<_>>());
                }
            }
        }
        let _ = key;
    }
    /// The whole family, as V7, for comparison.
    #[test]
    fn w3_whole_family_brought_in() {
        let tol = Tol::witness();
        let stage = stage();
        let family = stage.family;
        let mut s = making(&stage.doc, family.into());
        let shell = Node::shell(member(family, 0), len(0.002), Vec::new());
        let (doc, _) = common::inserted(s.committed_doc(), shell, tol);
        let (doc, space) = common::inserted(&doc, Node::Space, tol);
        let away = DocEdit::SetParam {
            node: family,
            slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Space),
            value: pncad::document::SlotValue::Read(space.into()),
            fresh: Vec::new(),
        };
        s = common::inline_without_door(pncad::document::apply(&doc, &away, tol).expect("leaves").doc, tol);
        s.pump();
        go(&mut s, "W3 whole", SessionOp::ProductIntoWorld);
    }

    /// A split of one member, read through a source, the slot reading the family.
    #[test]
    fn x1_split_of_a_member() {
        let stage = stage();
        let family = stage.family;
        let mut s = making(&stage.doc, family.into());
        let plane = common::cut_across(&s, stage.beside, A[2] / 2.0);
        let target = Operand::source(member(family, 1));
        go(&mut s, "X1 split", SessionOp::AddSplit { target, plane });
    }

    /// Every member combined in turn with a body, the combines deleted.
    #[test]
    fn y1_combines_used_up_and_deleted() {
        let tol = Tol::witness();
        let stage = stage();
        let family = stage.family;
        for order in [[0usize, 1, 2], [2, 0, 1]] {
            let mut doc = stage.doc.clone();
            let mut tools = Vec::new();
            for i in 0..3 {
                let mut t = common::inline_without_door(doc.clone(), tol);
                let b = common::xy_box_in(&mut t, B);
                let (d, c) = common::world_copy(t.committed_doc(), b, tol);
                doc = drawn::pinned(d, c, &drawn::translated([AT[0] + STEP * f64::from(i), 0.0, 0.0]));
                tools.push(c);
            }
            let mut s = making(&doc, family.into());
            let mut made = Vec::new();
            for i in 0..3 {
                let op = combine(&s, BooleanSpec::Union(vec![member(family, i as i64), tools[i].into()]));
                made.push(go(&mut s, &format!("Y1 union {i}"), op).expect("made"));
            }
            for i in order { go(&mut s, &format!("delete {i}"), DEL(made[i])); }
            let mut t = common::inline_without_door(recounted(s.committed_doc(), family, 4), tol);
            t.pump();
            eprintln!("  count 4: {}", state(&t));
            for body in [None, Some(1)] {
                let mut u = common::inline_without_door(s.committed_doc().clone(), tol);
                u.pump();
                let out = u.perform(SessionOp::AddToProduct { node: family, body });
                eprintln!("  add {body:?}: {}", out.refusal.as_ref().map_or("lands".into(), |r| pncad_said(&u, r)));
                u.pump();
                eprintln!("   {}", state(&u));
            }
            go(&mut s, "take out", SessionOp::TakeFromProduct { node: family, body: None });
            go(&mut s, "add", SessionOp::AddToProduct { node: family, body: None });
        }
    }
    /// A family of one, combined, filleted, recounted.
    #[test]
    fn y2_a_family_of_one() {
        let stage = stage();
        let doc = recounted(&stage.doc, stage.family, 1);
        for deleted in [false, true] {
            let mut s = making(&doc, stage.family.into());
            let op = chamfer_of(&s, stage.family, 0);
            let made = go(&mut s, "Y2 chamfer", op).expect("made");
            if deleted { go(&mut s, "delete", DEL(made)); }
            let mut t = common::inline_without_door(recounted(s.committed_doc(), stage.family, 2), Tol::witness());
            t.pump();
            eprintln!("  count 2: {}", state(&t));
        }
        let mut s = making(&doc, stage.family.into());
        let op = combine(&s, BooleanSpec::Union(vec![stage.family.into(), stage.b.into()]));
        go(&mut s, "Y2 union of the family whole", op);
    }
    /// The same list in its own space, two families' members interleaved.
    #[test]
    fn y3_two_halves_grouped() {
        let tol = Tol::witness();
        let c = |i| vec![Formula::count(i)];
        let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
        let a = common::xy_box_in(&mut session, A);
        let f = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
        for (what, entries) in [
            ("less0, less 1 2", vec![Spell::less(BodyRead::plain(f), vec![c(0)]), Spell::less(BodyRead::plain(f), vec![c(1), c(2)])]),
            ("less0, less1, 2", vec![Spell::less(BodyRead::plain(f), vec![c(0)]), Spell::less(BodyRead::plain(f), vec![c(1)]), Spell::One(member(f, 2))]),
            ("2, less 0", vec![Spell::One(member(f, 2)), Spell::less(BodyRead::plain(f), vec![c(0)])]),
            ("less all, 1", vec![Spell::less(BodyRead::plain(f), vec![c(0), c(1), c(2)]), Spell::One(member(f, 1))]),
        ] {
            for body in [None, Some(0), Some(1), Some(2)] {
                let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(entries.clone()));
                let doc = common::inserted(&doc, common::world_place(list.into()), tol).0;
                let mut s = common::inline_without_door(doc, tol);
                s.pump();
                go(&mut s, &format!("Y3 {what}: add {body:?}"), SessionOp::AddToProduct { node: f, body });
                eprintln!("     entries {:?}", viewer::lists::entries(s.committed_doc(), list).iter().map(|e| format!("{:?}", e.reads)).collect::<Vec<_>>());
            }
        }
    }

    /// `…xs less …` and the members written out answer a random press alike.
    fn alike(seed0: u64, runs: u64) {
        let tol = Tol::witness();
        let st = stage();
        let f = st.family;
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        let mut bad = 0;
        for seed in seed0..seed0 + runs {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            let mut r = |n: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) % n };
            let set = |bits: u64| -> Vec<i64> { (0..3).filter(|i| bits >> i & 1 == 1).collect() };
            // (members shown, with b, with beside) of two lists.
            let shape: Vec<(Vec<i64>, bool, bool)> = (0..2).map(|_| (set(1 + r(7)), r(3) == 0, r(3) == 0)).collect();
            let kind = r(4);
            let read = |k: u64| match k { 0..=2 => member(f, k as i64), 3 => BodyRead::from(st.b), 4 => BodyRead::from(st.beside), _ => BodyRead::from(f) };
            let a = r(6);
            let mut b = r(5);
            if b == a || (a == 5 && b < 3) { b = 3; }
            if a == b { continue; }
            let op = r(3);
            let spec = || match op {
                0 => BooleanSpec::Union(vec![read(a), read(b)]),
                1 => BooleanSpec::Intersect(vec![read(a), read(b)]),
                _ => BooleanSpec::Subtract { from: read(a), tool: vec![read(b)] },
            };
            let mut said = Vec::new();
            for spliced in [true, false] {
                let list = |doc: &Doc<ProfileProgram>, (at, with_b, with_d): &(Vec<i64>, bool, bool)| {
                    let mut e: Vec<Entry> = if spliced {
                        let out = (0..3).filter(|i| !at.contains(i)).map(|i| vec![Formula::count(i)]).collect();
                        vec![Spell::less(BodyRead::plain(f), out)]
                    } else { at.iter().map(|&i| Spell::One(member(f, i))).collect() };
                    if *with_b { e.push(one(st.b)); }
                    if *with_d { e.push(one(st.beside)); }
                    listing(doc, Bodies::Spelled(e))
                };
                let (doc, m) = list(&st.doc, &shape[0]);
                let (doc, l) = list(&doc, &shape[1]);
                let (doc, top) = match kind {
                    0 => common::inserted(&doc, Node::Subtract { from: BodyRead::plain(Operand::Node(m)), tool: Bodies::Spelled(vec![one(l)]) }, tol),
                    1 => common::inserted(&doc, Node::Intersect { members: Bodies::Spelled(vec![one(l), one(m)]) }, tol),
                    2 => common::inserted(&doc, Node::Subtract { from: BodyRead::from(st.beside), tool: Bodies::Spelled(vec![one(l)]) }, tol),
                    _ => (doc, m),
                };
                let edit = DocEdit::SetProduct { product: Some(top.into()) };
                let doc = pncad::document::apply(&doc, &edit, tol).expect("slot").doc;
                let mut s = common::inline_without_door(doc, tol);
                s.pump();
                let offer = s.combine_offer(&spec());
                let word = match offer.op {
                    Err(why) => { let t = format!("{why:?}"); 
                        let k = ["ShapesItself", "Shapes", "ReadByTheProduct", "ReadBy", "Emptied", "CutAway", "Cuts", "Built"].into_iter().find(|k| t.contains(&format!("why: {k}")));
                        k.map_or_else(|| t.split([' ', '(', '{']).next().unwrap_or("").to_owned(), ToOwned::to_owned) }
                    Ok(op) => {
                        let out = s.perform(op);
                        s.pump();
                        if let Some(e) = out.refusal { format!("PRESS REFUSED {}", format!("{e:?}").chars().take(60).collect::<String>()) }
                        else {
                            let v = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| vol(&s))).unwrap_or_else(|_| "unmeasured".into());
                            let v = if v.starts_with("NO PRODUCT") { "NO PRODUCT".to_owned() } else { v };
                            let out: Vec<_> = outside(&s).iter().filter(|n| **n == f || **n == st.b || **n == st.beside).map(|n| if *n == f { "f" } else if *n == st.b { "b" } else { "d" }).collect();
                            format!("lands {v} outside {out:?}")
                        }
                    }
                };
                said.push(word);
            }
            let key = said[0].split(' ').next().unwrap_or("").to_owned();
            *tally.entry(key).or_default() += 1;
            if said[0] != said[1] { bad += 1; eprintln!("DIFF seed {seed} kind {kind} m {:?} l {:?} op {op} reads {a},{b}: {said:?}", shape[0], shape[1]); }
        }
        eprintln!("ALIKE from {seed0}: {bad} differ; {tally:?}");
    }
    #[test] fn z1() { alike(5000, 60); }
    #[test] fn z2() { alike(6000, 60); }
    #[test] fn z3() { alike(7000, 60); }
    #[test] fn z4() { alike(8000, 60); }

    /// The family read whole by a union, shown by a list that meets one member.
    #[test]
    fn z5_whole_family_against_a_member() {
        let tol = Tol::witness();
        let st = stage();
        let f = st.family;
        for (what, entries) in [("spliced", vec![all(f)]), ("written out", (0..3).map(|i| Spell::One(member(f, i))).collect())] {
            let (doc, l) = listing(&st.doc, Bodies::Spelled(entries));
            let node = Node::Intersect { members: Bodies::Spelled(vec![one(l), Spell::One(member(f, 1))]) };
            let (doc, x) = common::inserted(&doc, node, tol);
            let mut s = making(&doc, x.into());
            eprintln!("Z5 {what}: {}", state(&s));
            let offer = s.combine_offer(&BooleanSpec::Union(vec![f.into(), st.b.into()]));
            match offer.op {
                Err(why) => eprintln!("  held {}", format!("{why:?}").chars().take(200).collect::<String>()),
                Ok(op) => { go(&mut s, "press", op); }
            }
        }
    }
    fn act(s: &mut DocSession, node: RecipeNodeId, body: Option<u32>) -> String {
        let var = viewer::world::body_read(s.committed_doc(), node, body).and_then(|r| viewer::world::read_var(s.committed_doc(), &r));
        let Some(var) = var else { return "no body".into() };
        let doc = s.committed_doc();
        let held = viewer::world::product_holds(doc, var, body) || viewer::group::holds_in_product(doc, var, body);
        let out = held.then(|| viewer::group::take_out_label(doc, var, body));
        let act = s.tried_out(|s| s.product_act(node, body)).answer;
        format!("held {held} take {out:?} add {:?}", act.map(|a| (a.label, a.joins, a.held)))
    }
    fn take(node: RecipeNodeId, body: Option<u32>) -> SessionOp { SessionOp::TakeFromProduct { node, body } }
    fn add(node: RecipeNodeId, body: Option<u32>) -> SessionOp { SessionOp::AddToProduct { node, body } }
    fn shown_now(s: &DocSession) -> BTreeMap<(RecipeNodeId, u32), usize> { times_shown(s.committed_doc()) }

    #[test]
    fn a1_add_one_of_none() {
        let st = stage();
        let f = st.family;
        for with in [false, true] {
            let mut s = if with { making(&st.doc, st.beside.into()) } else { let mut s = common::inline_without_door(st.doc.clone(), Tol::witness()); s.pump(); s };
            eprintln!("A1 never in, beside {with}: member 1 {}", act(&mut s, f, Some(1)));
            eprintln!("      graph {}", act(&mut s, f, None));
            go(&mut s, "add member 1", add(f, Some(1)));
        }
        let mut s = making(&st.doc, f.into());
        for i in 0..3 { eprintln!("  before take {i}: {}", act(&mut s, f, Some(i))); go(&mut s, &format!("take {i}"), take(f, Some(i))); }
        eprintln!("  all out: member 1 {}", act(&mut s, f, Some(1)));
        go(&mut s, "add member 1", add(f, Some(1)));
        // One left out.
        let mut s = making(&st.doc, f.into());
        eprintln!("A1 graph on a whole family: {}", act(&mut s, f, None));
        go(&mut s, "take 1", take(f, Some(1)));
        eprintln!("  graph now {}\n  member 0 {}\n  member 1 {}", act(&mut s, f, None), act(&mut s, f, Some(0)), act(&mut s, f, Some(1)));
        // The list's order when the one goes and comes, written out.
        let (doc, list) = listing(&st.doc, Bodies::Spelled(vec![one(st.beside), Spell::One(member(f, 0)), Spell::One(member(f, 1))]));
        let mut s = making(&doc, list.into());
        go(&mut s, "written out: take 0", take(f, Some(0)));
        go(&mut s, "add 0", add(f, Some(0)));
        go(&mut s, "add 2", add(f, Some(2)));
        go(&mut s, "add family", add(f, None));
    }

    #[test]
    fn a2_counts_after_a_hand() {
        let st = stage();
        let f = st.family;
        for (what, outs) in [("2 out", vec![2]), ("all out beside d", vec![0, 1, 2])] {
            let (doc, list) = listing(&st.doc, Bodies::Spelled(vec![one(st.beside), all(f)]));
            let mut s = making(&doc, list.into());
            for i in outs { go(&mut s, &format!("A2 {what}: take {i}"), take(f, Some(i))); }
            let mut s = reopened(&s);
            for n in [4, 2] {
                let mut t = common::inline_without_door(recounted(s.committed_doc(), f, n), Tol::witness());
                t.pump();
                eprintln!("  count {n}: {}", state(&t));
                eprintln!("    graph {}", act(&mut t, f, None));
                eprintln!("    member 0 {}", act(&mut t, f, Some(0)));
                go(&mut t, "   add family", add(f, None));
                let up = recounted(t.committed_doc(), f, 3);
                let mut u = common::inline_without_door(up, Tol::witness());
                u.pump();
                eprintln!("    back to 3: {}", state(&u));
            }
            go(&mut s, "undo nothing", SessionOp::Undo);
        }
    }

    #[test]
    fn a4_a_member_a_feature_reads() {
        let st = stage();
        let f = st.family;
        for what in ["union", "chamfer", "tool", "from"] {
            let mut s = making(&st.doc, f.into());
            let op = match what {
                "union" => combine(&s, BooleanSpec::Union(vec![member(f, 1), st.beside.into()])),
                "tool" => combine(&s, BooleanSpec::Subtract { from: st.b.into(), tool: vec![member(f, 1)] }),
                "from" => combine(&s, BooleanSpec::Subtract { from: member(f, 1), tool: vec![st.beside.into()] }),
                _ => chamfer_of(&s, f, 1),
            };
            go(&mut s, &format!("A4 {what}"), op);
            let doc = s.committed_doc();
            let pic = viewer::world::Picture::of(doc, &s.run_standing());
            eprintln!("  member 1 drawn {}", pic.drawn.iter().any(|d| d.draws(f, 1)));
            eprintln!("  member 1 {}", act(&mut s, f, Some(1)));
            eprintln!("  graph {}", act(&mut s, f, None));
            go(&mut s, "add member 1", add(f, Some(1)));
            eprintln!("  member 1 {}", act(&mut s, f, Some(1)));
            go(&mut s, "take member 1", take(f, Some(1)));
            go(&mut s, "take member 0", take(f, Some(0)));
            eprintln!("  graph {}", act(&mut s, f, None));
            go(&mut s, "add family", add(f, None));
        }
    }

    #[test]
    fn a5_two_lists() {
        let st = stage();
        let f = st.family;
        let (doc, l1) = listing(&st.doc, Bodies::Spelled(vec![all(f)]));
        for (what, entries) in [
            ("nested", vec![one(l1), one(st.beside)]),
            ("nested and beside", vec![one(l1), Spell::less(BodyRead::plain(f), (0..3).map(|i| vec![Formula::count(i)]).collect()), one(st.beside)]),
            ("two entries", vec![Spell::less(BodyRead::plain(f), vec![vec![Formula::count(0)]]), Spell::less(BodyRead::plain(f), vec![vec![Formula::count(1)], vec![Formula::count(2)]]), one(st.beside)]),
            ("shown twice", vec![all(f), Spell::One(member(f, 1)), one(st.beside)]),
        ] {
            let (doc, top) = listing(&doc, Bodies::Spelled(entries));
            let mut s = making(&doc, top.into());
            eprintln!("A5 {what}: {}", state(&s));
            for i in 0..3 {
                eprintln!("  member {i} {}", act(&mut s, f, Some(i)));
                for (w, op) in [("take", take(f, Some(i))), ("add", add(f, Some(i)))] {
                    let was = shown_now(&s);
                    let n = go(&mut s, &format!("{w} {i}"), op).is_some();
                    let _ = n;
                    let now = shown_now(&s);
                    if now != was { eprintln!("     times shown of the family {:?}", now.iter().filter(|((n, _), _)| *n == f).map(|((_, b), t)| (*b, *t)).collect::<Vec<_>>()); s.perform(SessionOp::Undo); s.pump(); }
                }
            }
        }
    }

    /// A group in its own space, with a name held on one member's face.
    #[test]
    fn a6_a_group_with_a_name_on_another_member() {
        let tol = Tol::witness();
        let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
        let a = common::xy_box_in(&mut session, A);
        let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
        let hollow = session_insert(&mut session, SessionOp::AddShell { target: a, thickness: len(0.002), open: Vec::new() });
        let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(vec![all(across), one(hollow)]));
        let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
        let mut s = making(&doc, copy.into());
        let ev = s.evaluation().expect("landed");
        let mut faces: BTreeMap<u32, pncad::prelude::StableName> = BTreeMap::new();
        for name in pncad::select::all_faces(ev, copy) {
            if let (n, Some(b)) = viewer::group::body_picked(&doc, copy, Some(0), Some(&name)) && n == across { faces.entry(b).or_insert(name); }
        }
        eprintln!("A6 members with faces {:?}", faces.keys().collect::<Vec<_>>());
        // A shell of the copy open at a face of member 2 holds a name there.
        let open = faces.get(&2).cloned().expect("a face of member 2");
        let doc2 = common::inserted(&doc, Node::shell(BodyRead::plain(Operand::Node(copy)), len(0.001), vec![open]), tol).0;
        let edit = DocEdit::SetProduct { product: Some(copy.into()) };
        let doc2 = pncad::document::apply(&doc2, &edit, tol).expect("slot").doc;
        let mut t = common::inline_without_door(doc2, tol);
        t.pump();
        for (w, s) in [("no name held", &mut s), ("a name on member 2", &mut t)] {
            for i in [1, 2] {
                eprintln!("  {w}: member {i} {}", act(s, across, Some(i)));
                let out = s.perform(take(across, Some(i)));
                eprintln!("   take {i}: {}", out.refusal.as_ref().map_or("lands".into(), |r| pncad_said(s, r)));
                if out.refusal.is_none() { s.perform(SessionOp::Undo); }
                s.pump();
            }
            eprintln!("  {w}: graph {}", act(s, across, None));
        }
    }

    /// A grid (a pattern of a pattern), its members by hand and by combine.
    #[test]
    fn a7_grid() {
        let st = stage();
        let mut s = common::inline_without_door(st.doc.clone(), Tol::witness());
        s.pump();
        let grid = go(&mut s, "A7 grid", row(st.family.into(), TargetAxis::Y, 2, 0.05));
        let Some(grid) = grid else { return };
        go(&mut s, "add the grid", add(grid, None));
        eprintln!("  members {:?}", viewer::world::members_of(s.committed_doc(), grid));
        for i in [0, 3, 5] {
            eprintln!("  member {i} {}", act(&mut s, grid, Some(i)));
            go(&mut s, &format!("take {i}"), take(grid, Some(i)));
        }
        eprintln!("  graph {}", act(&mut s, grid, None));
        let mut s = reopened(&s);
        go(&mut s, "add 3", add(grid, Some(3)));
        go(&mut s, "add the rest", add(grid, None));
        let key = viewer::world::members_of(s.committed_doc(), grid).expect("a family")[0].clone();
        let mut made = Vec::new();
        for at in viewer::world::members_of(s.committed_doc(), grid).expect("a family") {
            let op = combine(&s, BooleanSpec::Union(vec![viewer::combine::member_read(grid, &at), st.beside.into()]));
            if made.len() < 2 { made.push(go(&mut s, &format!("combine {at:?}"), op).expect("made")); s.perform(SessionOp::Undo); s.pump(); }
        }
        let op = combine(&s, BooleanSpec::Union(vec![viewer::combine::member_read(grid, &key), st.b.into()]));
        let u = go(&mut s, "combine the first", op).expect("made");
        go(&mut s, "delete it", DEL(u));
        eprintln!("  member 0 {}", act(&mut s, grid, Some(0)));
        go(&mut s, "add it back", add(grid, Some(0)));
    }

    /// The family in its own space, brought to the world by the door.
    #[test]
    fn a8_through_a_copy() {
        let tol = Tol::witness();
        let mut s = common::inline_without_door(Doc::empty_derived("own", tol), tol);
        let a = common::xy_box_in(&mut s, A);
        let across = session_insert(&mut s, row(a.into(), TargetAxis::X, 3, STEP));
        s.pump();
        eprintln!("A8 member 1 {}", act(&mut s, across, Some(1)));
        go(&mut s, "add member 1", add(across, Some(1)));
        for n in s.committed_doc().ids() { let v = viewer::world::members_of(s.committed_doc(), n).map(|m| m.len()); if v.is_some() { eprintln!("   family {n}: {v:?} space world {}", s.committed_doc().node_space(n) == Some(VarId::WORLD)); } }
        for node in s.committed_doc().ids() {
            if viewer::world::members_of(s.committed_doc(), node).is_none() { continue; }
            for body in [None, Some(1)] { eprintln!("  {node} {body:?}: {}", act(&mut s, node, body)); }
            let was = s.committed_doc().clone();
            go(&mut s, "take 1", take(node, Some(1)));
            if !s.committed_doc().bit_eq(&was) { go(&mut s, "add 1", add(node, Some(1))); }
        }
    }

    /// Shells of members, deleted in both orders after members by hand.
    #[test]
    fn a9_shells() {
        let st = stage();
        let f = st.family;
        for order in [[0usize, 1], [1, 0]] {
            let mut s = making(&st.doc, f.into());
            let mut made = Vec::new();
            for i in 0..2 {
                let (doc, _) = (s.committed_doc().clone(), 0);
                let ev = s.evaluation().expect("landed");
                let read = doc.output(f, 0).expect("family");
                let cap = pncad::select::all_faces(ev, f).into_iter().find(|n| pncad::select::member_entity(ev, read, n).is_some_and(|(at, _)| at == [i]) && format!("{n:?}").contains("Cap(End)")).expect("cap");
                made.push(go(&mut s, &format!("A9 shell {i}"), SessionOp::AddShell { target: f, thickness: len(0.002), open: vec![cap] }).expect("made"));
            }
            go(&mut s, "take 2", take(f, Some(2)));
            for i in order { go(&mut s, &format!("delete {i}"), DEL(made[i])); }
            eprintln!("  graph {}", act(&mut s, f, None));
            go(&mut s, "add family", add(f, None));
        }
    }

    /// Random presses: each take or add of one member moves that one and
    /// no other, its label names it, and undo and a file keep the document.
    fn walk(seed0: u64, runs: u64) {
        let tol = Tol::witness();
        let st = stage();
        let f = st.family;
        let (mut steps, mut bad): (usize, BTreeMap<String, usize>) = (0, BTreeMap::new());
        for seed in seed0..seed0 + runs {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            let mut r = |n: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) % n };
            let mut doc = st.doc.clone();
            let start = r(4);
            let slot: Operand = match start {
                0 => f.into(),
                1 => { let (d, l) = listing(&doc, Bodies::Spelled(vec![one(st.beside), all(f)])); doc = d; l.into() }
                2 => { let (d, l) = listing(&doc, Bodies::Spelled(vec![Spell::One(member(f, 2)), one(st.beside)])); doc = d; l.into() }
                _ => st.beside.into(),
            };
            let doc = pncad::document::apply(&doc, &DocEdit::SetProduct { product: Some(slot) }, tol).expect("slot").doc;
            let mut s = common::inline_without_door(doc, tol);
            s.pump();
            let mut trail = format!("start {start}");
            let mut feats: Vec<RecipeNodeId> = Vec::new();
            for _ in 0..6 {
                steps += 1;
                let i = u32::try_from(r(3)).expect("small");
                let kind = r(7);
                let was = shown_now(&s);
                let before = s.committed_doc().clone();
                let var = before.output(f, 0).expect("family");
                let (op, label, what) = match kind {
                    0 | 1 | 2 => (take(f, Some(i)), viewer::group::take_out_label(&before, var, Some(i)), format!("take {i}")),
                    3 | 4 => { let l = s.tried_out(|s| s.product_act(f, Some(i))).answer.map(|a| a.named).unwrap_or_default(); (add(f, Some(i)), l, format!("add {i}")) }
                    5 => { let spec = BooleanSpec::Union(vec![member(f, i64::from(i)), if r(2) == 0 { st.b.into() } else { st.beside.into() }]);
                        match s.combine_offer(&spec).op { Ok(op) => (op, String::new(), format!("unite {i}")), Err(_) => continue } }
                    _ => { let Some(n) = feats.pop() else { continue }; (DEL(n), String::new(), "delete".to_owned()) }
                };
                let out = s.perform(op);
                s.pump();
                trail += &format!(", {what}{}", if out.refusal.is_some() { " (refused)" } else { "" });
                if out.refusal.is_some() {
                    let has = was.get(&(f, i)).is_some_and(|n| *n > 0);
                    if (kind <= 2 && has) || (matches!(kind, 3 | 4) && !has) { *bad.entry("refused wrongly".into()).or_default() += 1; eprintln!("W seed {seed}: {trail}: {:?}", out.refusal.map(|r| format!("{r:?}").chars().take(120).collect::<String>())); }
                    continue;
                }
                if let (5, Some(m)) = (kind, out.made) { feats.push(m); }
                let now = shown_now(&s);
                let mut moved: Vec<u32> = (0..3).filter(|b| was.get(&(f, *b)).copied().unwrap_or(0) != now.get(&(f, *b)).copied().unwrap_or(0)).collect();
                moved.sort_unstable();
                let mut say = |k: &str, more: String| { let n = bad.entry(k.to_owned()).or_default(); *n += 1; if *n <= 4 { eprintln!("W {k} seed {seed}: {trail}: {more}"); } };
                if kind <= 4 {
                    if moved != [i] { say("moved others", format!("moved {moved:?}, label {label:?}")); }
                    if !label.contains(&format!("[{i}]")) { say("label unnamed", format!("label {label:?}, moved {moved:?}")); }
                }
                if now.values().any(|n| *n > 1) && was.values().all(|n| *n < 2) { say("twice", format!("{now:?}").chars().take(80).collect()); }
                let text = pncad::document::save(s.committed_doc(), tol).expect("saves");
                if !pncad::document::load(&text, tol).expect("opens").bit_eq(s.committed_doc()) { say("file", String::new()); }
                let after = s.committed_doc().clone();
                s.perform(SessionOp::Undo);
                if !s.committed_doc().bit_eq(&before) { say("undo", String::new()); }
                s.perform(SessionOp::Redo);
                if !s.committed_doc().bit_eq(&after) { say("redo", String::new()); }
                s.pump();
                if !now.is_empty() {
                    let ok = s.landed_pair().is_some_and(|(d, e)| pncad::document::product(d, e, tol).is_ok());
                    if !ok { say("no product", String::new()); }
                }
            }
        }
        eprintln!("WALK from {seed0}: {steps} steps, bad {bad:?}");
    }
    #[test] fn b1() { walk(0, 40); }
    #[test] fn b2() { walk(1000, 40); }
    #[test] fn b3() { walk(2000, 40); }
    #[test] fn b4() { walk(3000, 40); }

    /// Random takes and adds of members of a family that a group lists,
    /// whole or split: what the list shows moves by the one asked for.
    fn group_walk(seed0: u64, runs: u64, split: bool) {
        let tol = Tol::witness();
        let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
        let a = common::xy_box_in(&mut session, A);
        let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
        session.pump();
        let hollow = session_insert(&mut session, SessionOp::AddShell { target: a, thickness: len(0.002), open: Vec::new() });
        session.pump();
        let mut bad: BTreeMap<String, usize> = BTreeMap::new();
        let mut steps = 0;
        let mut fam = across;
        if split {
            let plane = common::cut_across(&session, a, A[2] / 2.0);
            fam = session_insert(&mut session, SessionOp::EachMember(EachMember::Split { target: across.into(), plane }));
            session.pump();
        }
        let ports: u8 = if split { 2 } else { 1 };
        let mut e: Vec<Entry> = (0..ports).map(|p| Spell::all(BodyRead::plain(Operand::output(fam, p)))).collect();
        if !split { e.push(one(hollow)); }
        let (doc, list) = listing(session.committed_doc(), Bodies::Spelled(e));
        let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
        let s0 = making(&doc, copy.into());
        let picked: BTreeSet<_> = { let ev = s0.evaluation().expect("landed");
            pncad::select::all_faces(ev, copy).into_iter().map(|n| viewer::group::body_picked(&doc, copy, Some(0), Some(&n))).filter(|(n, _)| *n == fam).map(|(_, b)| b).collect() };
        eprintln!("GW split {split}: bodies picked {picked:?}");
        let shown = |s: &DocSession| -> BTreeSet<u32> {
            let d = s.committed_doc();
            if d.product().is_none() { return BTreeSet::new(); }
            viewer::lists::entries(d, list).iter().filter_map(|e| viewer::lists::shows(d, list, &e.reads)).filter(|r| r.node == fam).flat_map(|r| (0..6).filter(|b| r.covers.covers(*b)).collect::<Vec<_>>()).filter(|b| *b < 3 * u32::from(ports)).collect()
        };
        for seed in seed0..seed0 + runs {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            let mut r = |n: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) % n };
            let mut s = common::inline_without_door(s0.committed_doc().clone(), tol);
            s.pump();
            let mut trail = String::new();
            for _ in 0..6 {
                steps += 1;
                let i = u32::try_from(r(3 * u64::from(ports))).expect("small");
                let was = shown(&s);
                let before = s.committed_doc().clone();
                let taking = r(3) > 0;
                let label = if taking { let v = viewer::world::read_var(&before, &viewer::world::body_read(&before, fam, Some(i)).expect("a read")).expect("var"); viewer::group::take_out_label(&before, v, Some(i)) }
                    else { s.tried_out(|s| s.product_act(fam, Some(i))).answer.map(|a| a.label).unwrap_or_default() };
                let out = s.perform(if taking { take(fam, Some(i)) } else { add(fam, Some(i)) });
                s.pump();
                trail += &format!(", {} {i}{}", if taking { "take" } else { "add" }, if out.refusal.is_some() { " (refused)" } else { "" });
                let now = shown(&s);
                let want: BTreeSet<u32> = { let mut w = was.clone(); if taking { w.remove(&i); } else { w.insert(i); } w };
                let mut say = |k: &str, more: String| { let n = bad.entry(k.to_owned()).or_default(); *n += 1; if *n <= 3 { eprintln!("GW {k} seed {seed}{trail}: {more}"); } };
                if out.refusal.is_some() { if want != was { say("refused", format!("{:?}", out.refusal).chars().take(140).collect()); } continue; }
                if now != want { say("moved others", format!("{was:?} -> {now:?}, wanted {want:?}, label {label:?}")); }
                s.perform(SessionOp::Undo);
                if !s.committed_doc().bit_eq(&before) { say("undo", String::new()); }
                s.perform(SessionOp::Redo);
                s.pump();
                if s.committed_doc().product().is_some() && !s.landed_pair().is_some_and(|(d, e)| pncad::document::product(d, e, tol).is_ok()) { say("no product", String::new()); }
            }
        }
        eprintln!("GWALK split {split} from {seed0}: {steps} steps, bad {bad:?}");
    }
    #[test] fn g1() { group_walk(0, 14, false); }
    #[test] fn g2() { group_walk(0, 14, true); }

    /// A family in a group beside an unrelated body: used up by hand, or by
    /// unions that are deleted, and asked for again.
    #[test]
    fn h1_used_up_in_a_group() {
        let tol = Tol::witness();
        let mut session = common::inline_without_door(Doc::empty_derived("group", tol), tol);
        let a = common::xy_box_in(&mut session, A);
        let d = common::xy_box_in(&mut session, D);
        let across = session_insert(&mut session, row(a.into(), TargetAxis::X, 3, STEP));
        session.pump();
        let doc = session.committed_doc().clone();
        let space = doc.node_space(across).expect("a space");
        let mut doc = doc;
        let mut stand = |at: [f64; 3]| {
            let node = Node::place(BodyRead::plain(d), Operand::Var(space), pncad::document::stand().bundle());
            let (next, copy) = common::inserted(&doc, node, tol);
            doc = drawn::pinned(next, copy, &drawn::translated(at));
            copy
        };
        let beside = stand([0.0, 0.2, 0.0]);
        let tools: Vec<_> = (0..3).map(|i| stand([STEP * f64::from(i), 0.0, 0.0])).collect();
        let (doc, list) = listing(&doc, Bodies::Spelled(vec![all(across), one(beside)]));
        let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
        let entries = |s: &DocSession| viewer::lists::entries(s.committed_doc(), list).iter().filter_map(|e| viewer::lists::shows(s.committed_doc(), list, &e.reads)).map(|r| format!("{}{:?}", if r.node == across { "xs" } else if r.node == beside { "d" } else { "other" }, r.covers)).collect::<Vec<_>>().join(", ");
        for by_hand in [true, false] {
            let mut s = making(&doc, copy.into());
            eprintln!("H1 by hand {by_hand}: vol {}", vol(&s));
            if by_hand {
                for i in 0..3 { let out = s.perform(take(across, Some(i))); s.pump(); eprintln!("  take {i} refused {}: vol {} [{}]", out.refusal.is_some(), vol(&s), entries(&s)); }
            } else {
                let mut made = Vec::new();
                for i in 0..3 {
                    let op = combine(&s, BooleanSpec::Union(vec![member(across, i as i64), tools[i].into()]));
                    let out = s.perform(op); s.pump();
                    made.push(out.made.expect("a union"));
                }
                eprintln!("  united: vol {} [{}]", vol(&s), entries(&s));
                for m in made { let out = s.perform(DEL(m)); s.pump(); eprintln!("  delete refused {}: vol {} [{}]", out.refusal.is_some(), vol(&s), entries(&s)); }
            }
            for body in [Some(1), None] {
                let mut t = common::inline_without_door(s.committed_doc().clone(), tol);
                t.pump();
                eprintln!("  {body:?} {}", act(&mut t, across, body));
                let out = t.perform(add(across, body));
                t.pump();
                eprintln!("   add: {} | vol {} [{}]", out.refusal.as_ref().map_or("lands".into(), |r| pncad_said(&t, r)), vol(&t), entries(&t));
            }
        }
    }
}
