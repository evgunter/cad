//! **A pattern of a pattern is a grid**, made by the window's own op: its
//! members stand where `pncad::pattern::grid` puts them, in its order; the
//! family it repeats stays what it was, with all that reads it; and the
//! family's count becomes a variable that both read.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::gated_to![
    "crates/viewer/src/combine.rs",
    "crates/viewer/src/lists.rs",
    "crates/viewer/src/session.rs",
    "crates/viewer/tests/common/",
    "crates/viewer/tests/fixture/",
];

use crate::common::{self, len, near, session_insert};
use pncad::document::{
    Bodies, BodyRead, Doc, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell, TargetAxis,
    VarId, VarName,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::props::SlotValue;
use viewer::session::{DocSession, PatternDirection, PatternRuleSpec, SessionOp};

const SIZE: [f64; 3] = [0.02, 0.02, 0.01];
const ALONG_X: f64 = 0.05;
const ALONG_Y: f64 = 0.04;

fn row(input: impl Into<Operand>, axis: TargetAxis, count: i64, spacing: f64) -> SessionOp {
    SessionOp::AddPattern {
        input: input.into(),
        count,
        rule: PatternRuleSpec::Linear {
            direction: PatternDirection::Axis(axis),
            spacing: len(spacing),
        },
    }
}

/// A box in the world, and a row of three of it along `x`.
fn a_row() -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("grid", tol), tol);
    let raw = common::xy_box_in(&mut session, SIZE);
    let (doc, body) = common::world_copy(session.committed_doc(), raw, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let family = session_insert(&mut session, row(body, TargetAxis::X, 3, ALONG_X));
    session.pump();
    (session, body, family)
}

/// Each member of `family`: its key, and its least corner.
fn members(session: &DocSession, family: RecipeNodeId) -> Vec<(Vec<u32>, [f64; 3])> {
    let eval = session.evaluation().expect("landed");
    let stand = eval
        .stand(family)
        .ok()
        .unwrap_or_else(|| panic!("the family evaluates: {:?}", eval.node_error(family)));
    let family = stand.family().expect("a family");
    let corner = |value: &pncad::document::NodeValue<f64>| {
        let body = value.payload.one_body().flatten().expect("a body");
        let placed = pncad::document::in_space(body);
        body.body()
            .vertex_points()
            .map(|(_, p)| placed.map_or(p, |map| map.transform_point(p)))
            .fold([f64::INFINITY; 3], |m, p| {
                [m[0].min(p.x), m[1].min(p.y), m[2].min(p.z)]
            })
    };
    let members = family.members.members.iter();
    members
        .map(|(at, value)| (at.clone(), corner(value)))
        .collect()
}

fn assert_stand(got: &[(Vec<u32>, [f64; 3])], want: &[(Vec<u32>, [f64; 3])], what: &str) {
    let keys = |of: &[(Vec<u32>, [f64; 3])]| -> Vec<Vec<u32>> {
        of.iter().map(|(at, _)| at.clone()).collect()
    };
    assert_eq!(keys(got), keys(want), "{what}");
    for ((at, got), (_, want)) in got.iter().zip(want) {
        let apart = (0..3).any(|i| (got[i] - want[i]).abs() > 1e-9);
        assert!(
            !apart,
            "{what}: member {at:?} stands at {got:?}, not {want:?}"
        );
    }
}

/// The grid that the façade writes over the same box.
fn by_hand(doc: &Doc<ProfileProgram>, body: RecipeNodeId) -> Vec<(Vec<u32>, [f64; 3])> {
    let tol = Tol::witness();
    let name = |text: &str| VarName::new(text).expect("a name");
    let (i, j) = (name("i"), name("j"));
    let mut doc = doc.clone();
    for (index, count, after) in [(&i, 3, None), (&j, 2, Some(&i))] {
        let edit = pncad::pattern::index_decl(index.clone(), Formula::count(count), after);
        doc = pncad::document::apply(&doc, &edit, tol)
            .expect("an index")
            .doc;
    }
    let along = |axis, by| (pncad::pattern::RowDirection::Axis(axis), len(by));
    let grid = pncad::pattern::grid(
        (&i, along(TargetAxis::X, ALONG_X)),
        (&j, along(TargetAxis::Y, ALONG_Y)),
        BodyRead::plain(Operand::from(body)),
        Operand::Var(VarId::WORLD),
        None,
    );
    let (doc, grid) = common::inserted(&doc, grid.expect("length pitches"), tol);
    let binder = doc.var_named("i").expect("the outer index");
    let copies = doc.output(grid, 0).expect("the copies");
    let yields = pncad::pattern::yields_edit(binder, &[copies]);
    let doc = pncad::document::apply(&doc, &yields, tol)
        .expect("yields")
        .doc;
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    members(&session, grid)
}

/// **The grid stands where the façade's does, member by member**, along a
/// line and about an axis; one undo takes it all back, the count's name with
/// it; it saves and opens again. Red if the press is refused, if the
/// members stand elsewhere or in another order, or if something stays after
/// the undo.
#[test]
fn a_pattern_of_a_pattern_is_a_grid() {
    let (mut session, body, family) = a_row();
    let before = session.committed_doc().clone();
    let want = by_hand(&before, body);
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
    session.pump();
    assert_stand(&members(&session, grid), &want, "along y");
    assert_eq!(
        viewer::world::members_of(session.committed_doc(), grid).map(|m| m.len()),
        Some(6)
    );
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&before), "one undo");

    let quarter = pncad::document::Formula::literal(
        core::f64::consts::FRAC_PI_2,
        pncad::document::Dimension::Angle,
    );
    let ring = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: family.into(),
            count: 2,
            rule: PatternRuleSpec::Circular {
                axis: PatternDirection::Axis(TargetAxis::Z),
                step: quarter.expect("an angle"),
            },
        },
    );
    session.pump();
    // A quarter turn about `z` takes the corner that is least in `y` and
    // most in `y` to the ones in `x`.
    let row = members(&session, family);
    let want: Vec<(Vec<u32>, [f64; 3])> = (row.iter())
        .flat_map(|(at, [x, y, z])| {
            [
                (vec![at[0], 0], [*x, *y, *z]),
                (vec![at[0], 1], [-y - SIZE[1], *x, *z]),
            ]
        })
        .collect();
    assert_stand(&members(&session, ring), &want, "about z");
    common::saves_and_reloads_bit_for_bit(&mut session, "a-ring-of-a-row");
}

/// **A grid of a grid** keeps the first grid's keys and adds its own, and
/// names the one count still written out. Red if the third pattern is
/// refused or its members come in another order.
#[test]
fn a_pattern_of_a_grid_has_three_keys() {
    let (mut session, _, family) = a_row();
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
    session.pump();
    let flat = members(&session, grid);
    let stack = session_insert(&mut session, row(grid, TargetAxis::Z, 2, 0.03));
    session.pump();
    let want: Vec<(Vec<u32>, [f64; 3])> = (flat.iter())
        .flat_map(|(at, [x, y, z])| {
            [0u32, 1].map(|k| {
                let at = at.iter().copied().chain([k]).collect();
                (at, [*x, *y, z + 0.03 * f64::from(k)])
            })
        })
        .collect();
    assert_stand(&members(&session, stack), &want, "stacked");
    let doc = session.committed_doc();
    assert!(doc.var_named("copies").is_some() && doc.var_named("copies1").is_some());
    assert!(
        doc.var_named("copies2").is_none(),
        "each count is named once"
    );
}

/// **What reads the inner family reads what it did**: a union with one
/// member, a union of them all, a copy of that union, a shell of one member
/// opened at a face picked on it, and a copy mated onto one. (A list gives
/// way to the grid.) Red if the family's keys
/// change, which strands each read of a member and repeats each body in a
/// read of them all.
#[test]
fn what_reads_the_inner_family_stays() {
    let tol = Tol::witness();
    let (session, body, family) = a_row();
    let member = |at: i64| BodyRead::indexed(Operand::Node(family), vec![Formula::count(at)]);
    let cap = |end| StableName {
        kind: EntityKind::Face,
        node: raw_of(session.committed_doc(), body),
        path: vec![RoleSeg::Cap(end)],
    };
    let union = |members| Node::Union {
        members: Bodies::Spelled(members),
    };
    let doc = session.committed_doc().clone();
    let (doc, one) = common::inserted(&doc, union(vec![Spell::One(member(1))]), tol);
    let whole = Spell::all(BodyRead::plain(Operand::Node(family)));
    let (doc, all) = common::inserted(&doc, union(vec![whole]), tol);
    let (doc, copied) = common::inserted(&doc, common::world_place(all.into()), tol);
    let shell = Node::shell(member(2), len(0.002), vec![cap(CapEnd::End)]);
    let (doc, shell) = common::inserted(&doc, shell, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let raw = raw_of(session.committed_doc(), body);
    let place = common::place_named(session.committed_doc(), raw, "loose");
    let loose = common::placed_by(&mut session, place);
    common::into_space(&mut session, loose, VarId::WORLD);
    session.pump();
    common::commit_mate(
        &mut session,
        SessionOp::AddMate {
            placement: loose,
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(raw), vec![cap(CapEnd::Start)]),
                Operand::select(member(1), vec![cap(CapEnd::End)]),
            )),
            values: Vec::new(),
        },
    );
    session.pump();
    let readers = [one, all, copied, shell, loose];
    let read =
        |session: &mut DocSession| readers.map(|node| common::body_volume(session, node, tol));
    let reads =
        |session: &DocSession| readers.map(|node| session.committed_doc().node(node).cloned());
    let (was, spelled) = (read(&mut session), reads(&session));
    let stood = members(&session, family);
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
    session.pump();
    assert_eq!(members(&session, grid).len(), 6);
    assert_stand(&members(&session, family), &stood, "the row itself");
    assert_eq!(reads(&session), spelled, "each is written as it was");
    for (now, was) in read(&mut session).into_iter().zip(was) {
        assert!(near(now, was), "{was} is now {now}");
    }
    common::saves_and_reloads_bit_for_bit(&mut session, "a-grid-beside-readers");
}

/// The body that the copy `body` copies.
fn raw_of(doc: &Doc<ProfileProgram>, body: RecipeNodeId) -> RecipeNodeId {
    viewer::world::made_of(doc, body)[0].node
}

/// **The grid takes the row's place** in the product and in a group that
/// the product shows, once. Red if the row stays under the grid, or if the
/// grid is drawn outside.
#[test]
fn the_grid_takes_the_place_of_the_row() {
    let tol = Tol::witness();
    for grouped in [false, true] {
        let (session, _, family) = a_row();
        let doc = session.committed_doc().clone();
        let (doc, shown) = if grouped {
            let members = Bodies::Spelled(vec![Spell::all(BodyRead::plain(Operand::Node(family)))]);
            let (doc, list) = common::inserted(&doc, Node::Assemble { members }, tol);
            common::inserted(&doc, common::world_place(list.into()), tol)
        } else {
            (doc, family)
        };
        let edit = pncad::document::DocEdit::SetProduct {
            product: Some(Operand::Node(shown)),
        };
        let doc = pncad::document::apply(&doc, &edit, tol)
            .expect("the slot")
            .doc;
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        // How often the product holds each body of `of`, itself and not as
        // what another pattern copies.
        let held = |session: &DocSession, of: RecipeNodeId| -> Vec<usize> {
            let times = common::times_in_the_product(session.committed_doc(), |node| {
                session.committed_doc().members(node).is_none()
            });
            let of = times.into_iter().filter(|((node, _), _)| *node == of);
            of.map(|(_, times)| times).collect()
        };
        let once = |held: Vec<usize>| !held.is_empty() && held.iter().all(|&times| times == 1);
        assert!(
            once(held(&session, family)),
            "the premise, grouped {grouped}"
        );
        let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
        session.pump();
        assert!(once(held(&session, grid)), "grouped {grouped}");
        assert!(held(&session, family).is_empty(), "grouped {grouped}");
    }
}

/// **Both patterns read one count**: the press names it `copies`, so the variable's own row changes both. A number
/// typed at the row's count replaces what stood there, as at every row, and
/// parts the two: the grid stays at `copies`, says which member it misses
/// where the row has fewer, and an undo brings them together. A count that
/// reads a variable already is read as it is.
///
/// Red if a count is copied as a number, or if the grid misses a member in
/// silence.
#[test]
fn both_patterns_read_one_count() {
    let (mut session, _, family) = a_row();
    let index = common::family_index(session.committed_doc(), family);
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
    session.pump();
    let copies = common::var_of(session.committed_doc(), "copies");
    let count = viewer::props::index_count_row(session.committed_doc(), index).expect("a count");
    assert_eq!(
        count.definition.formula, "copies",
        "what the row's own count reads"
    );
    let set = |session: &mut DocSession, var, value| {
        let value = SlotValue::Count(value);
        let out = session.perform(SessionOp::SetVariable { var, value });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
    };
    let sizes = |session: &DocSession| {
        [family, grid].map(|node| {
            let doc = session.committed_doc();
            viewer::world::members_of(doc, node).map(|members| members.len())
        })
    };
    set(&mut session, copies, 4);
    assert_eq!(
        sizes(&session),
        [Some(4), Some(8)],
        "both follow the variable"
    );
    assert_eq!(members(&session, grid).len(), 8);

    set(&mut session, index, 5);
    assert_eq!(
        sizes(&session),
        [Some(5), Some(8)],
        "a number typed parts them"
    );
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert_eq!(
        sizes(&session),
        [Some(4), Some(8)],
        "and an undo joins them"
    );
    set(&mut session, copies, 5);
    assert_eq!(sizes(&session), [Some(5), Some(10)]);

    set(&mut session, index, 2);
    let error = session
        .evaluation()
        .expect("landed")
        .node_error(grid)
        .map(ToString::to_string);
    let error = error.expect("the grid reads a member that the row has not");
    assert!(error.contains("has no member at [2]"), "{error}");
    // The panel says which variable brings them together, and at what.
    let offers = session.tried_out(DocSession::node_rows);
    let offers = &common::row_of(&offers, grid).offers;
    let [viewer::recourse::Offer::Commit(offer)] = &offers[..] else {
        panic!("one press: {offers:?}")
    };
    assert_eq!(offer.label, "Set copies to 2");
    let set_to = session.perform(offer.op.clone());
    assert!(set_to.refusal.is_none(), "{:?}", set_to.refusal);
    session.pump();
    assert_eq!(sizes(&session), [Some(2), Some(4)]);
    assert_eq!(members(&session, grid).len(), 4, "it stands again");
    assert!(session.perform(SessionOp::Undo).refusal.is_none());

    // A second pattern of the same row names nothing more.
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    session.pump();
    session_insert(&mut session, row(family, TargetAxis::Z, 2, 0.05));
    assert!(
        session.committed_doc().var_named("copies1").is_none(),
        "one name"
    );
}

/// **The pattern tool presses a row of a row as the window does**: the pick,
/// the spacing measured off what is picked, and the op, whose members clear
/// each other. The tool says beforehand which count becomes a variable. Red
/// if the measure refuses a pattern, which leaves the button dead, or if it
/// clears one member and lays the copies over each other.
#[test]
fn the_tool_presses_a_row_of_a_row() {
    use viewer::combine::{PATTERN_COUNT, PatternOutputChoice, PatternTool, row_spacing};
    let (mut session, body, family) = a_row();
    let doc = session.committed_doc();
    let mut tool = PatternTool::new();
    tool.pick(doc, family);
    let read = tool.read().expect("the row is picked");
    let index = common::family_index(doc, family);
    let keys = viewer::combine::KeyBinder::family(doc, &[index]).expect("its keys");
    assert_eq!(
        keys.said(doc).expect("one count is written out"),
        "The count of k becomes the variable copies, which both patterns read."
    );
    assert!(
        viewer::combine::KeyBinder::family(doc, &[])
            .expect("no keys")
            .said(doc)
            .is_none(),
        "a pattern of {body:?} alone says nothing"
    );
    let clears = session.step_clear_of(&read).expect("the row is measured");
    let spacing = row_spacing(clears, pncad::quantity::MM).expect("a figure");
    let op = tool.linear_op(
        PatternOutputChoice::Instances,
        PATTERN_COUNT,
        PatternDirection::Axis(viewer::combine::STEP_ALONG),
        spacing,
    );
    let line = session_insert(&mut session, op.expect("a body is picked"));
    session.pump();
    let mut at: Vec<f64> = members(&session, line).iter().map(|(_, p)| p[0]).collect();
    at.sort_by(f64::total_cmp);
    assert_eq!(at.len(), 12);
    let apart = at.windows(2).all(|two| two[1] - two[0] > SIZE[0]);
    assert!(apart, "no two boxes meet: {at:?}");
}

/// **A count that was typed as arithmetic is the variable's definition, as
/// it was typed**, and a bare number its value. Red if the press works it
/// out and writes the number.
#[test]
fn a_count_typed_as_arithmetic_is_kept_as_typed() {
    let (mut session, _, family) = a_row();
    let index = common::family_index(session.committed_doc(), family);
    let text = "2 * 3".to_owned();
    let typed = session.perform(SessionOp::SetVariableText { var: index, text });
    assert!(typed.refusal.is_none(), "{:?}", typed.refusal);
    session.pump();
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
    session.pump();
    assert_eq!(members(&session, grid).len(), 12);
    let doc = session.committed_doc();
    let copies = common::var_of(doc, "copies");
    let rows = viewer::props::defined_rows(doc);
    let row = rows.iter().find(|row| row.var == copies);
    let kept = &row.expect("a definition").definition.formula;
    assert_eq!(kept, "2 * 3");
}

/// **A pattern of each copy cut says that it is several bodies**, and that
/// one body of them is what it takes; and their union is patterned. Red if
/// the refusal says that a cut is no body.
#[test]
fn a_pattern_of_each_copy_cut_says_what_it_takes() {
    let (mut session, _, family) = a_row();
    let plane = {
        let doc = session.committed_doc();
        let raw = viewer::world::original_of(doc, family);
        let copy = viewer::world::copy_source(doc, family, 0).expect("a copy");
        assert_ne!(raw, copy.operation);
        common::cut_across(&session, copy.operation, SIZE[2] / 2.0)
    };
    let mirror = SessionOp::EachMember(viewer::session::EachMember::Mirror {
        body: family.into(),
        plane,
    });
    let images = session_insert(&mut session, mirror);
    session.pump();
    let refused = session.perform(row(images, TargetAxis::Y, 2, ALONG_Y));
    let refusal = refused.refusal.expect("it is no pattern's copies");
    let by = pncad::document::Speaker::of(session.committed_doc());
    let said = viewer::nodes::said_in(session.committed_doc(), &refusal.said(by, None));
    assert!(
        said.contains("is several bodies, one for each copy")
            && said.contains("unite them into one body first"),
        "{said}"
    );
    let (doc, union) = common::inserted(
        session.committed_doc(),
        Node::Union {
            members: Bodies::Spelled(vec![Spell::all(BodyRead::plain(Operand::from(images)))]),
        },
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    let grid = session_insert(&mut session, row(union, TargetAxis::Y, 2, ALONG_Y));
    session.pump();
    assert_eq!(members(&session, grid).len(), 2, "what it says works");
}

/// The volume of the product, in cubic centimetres.
fn product_volume(session: &DocSession, what: &str) -> f64 {
    let tol = Tol::witness();
    let (doc, eval) = session.landed_pair().expect("landed");
    let body = pncad::document::product(doc, eval, tol)
        .unwrap_or_else(|fault| panic!("{what}: the product gathers: {fault:?}"));
    let body = topo::Built::of(pncad::topo::Body::clone(&body));
    let body = pncad::topo::finish(body, tol)
        .unwrap_or_else(|open| panic!("{what}: the product is at rest: {open:?}"));
    1e6 * pncad::topo::test_support::pinned_volume(what, &body, tol).volume
}

/// **The grid brings into a list the copies of what the list held, and no
/// others**: all of them for the whole row; for members written out, for one
/// read through a source, and for a row less some, those of the members it
/// held; and nothing for a member that only a feature of it stood for, whose
/// place the member's first copy does not take. By volume, where the list is
/// the product, stands in it, and is placed as a copy.
///
/// Red if the grid's entry is the whole grid whatever the list held, which
/// puts a plain box over its own shell.
#[test]
fn a_grid_brings_a_list_the_copies_of_what_it_held() {
    let tol = Tol::witness();
    let (session, _, family) = a_row();
    let doc = session.committed_doc();
    let raw = viewer::world::original_of(doc, family);
    let at = |i: i64| viewer::combine::member_read(family, &[i]);
    let whole = || Spell::all(BodyRead::plain(Operand::from(family)));
    let less = |i: i64| {
        Spell::less(
            BodyRead::plain(Operand::from(family)),
            vec![vec![Formula::count(i)]],
        )
    };
    let alone = |node: RecipeNodeId| Spell::One(BodyRead::plain(Operand::from(node)));
    let (doc, shell) = common::inserted(doc, Node::shell(at(1), len(0.002), Vec::new()), tol);
    let (doc, loose) = common::world_copy(&doc, raw, tol);
    let doc = common::drawn::pinned(doc, loose, &common::drawn::translated([0.0, 0.3, 0.0]));
    let one = 4.0;
    let shelled = one - 1.6 * 1.6 * 0.6;
    let source = Spell::One(BodyRead::plain(Operand::source(at(1))));
    let cases = [
        ("the row", vec![whole(), alone(loose)], 4.0 * one, 7.0 * one),
        (
            "two members",
            vec![Spell::One(at(1)), Spell::One(at(2)), alone(loose)],
            3.0 * one,
            5.0 * one,
        ),
        (
            "a source of one",
            vec![source, alone(loose)],
            2.0 * one,
            3.0 * one,
        ),
        (
            "two and a shell of the third",
            vec![Spell::One(at(0)), alone(shell), Spell::One(at(2))],
            2.0 * one + shelled,
            4.0 * one + shelled,
        ),
        (
            "the row less one",
            vec![less(1), alone(loose)],
            3.0 * one,
            5.0 * one,
        ),
        (
            "the row less one, and its shell",
            vec![less(1), alone(shell)],
            2.0 * one + shelled,
            5.0 * one + shelled,
        ),
    ];
    for (what, entries, was, want) in cases {
        let listing = |doc: &Doc<ProfileProgram>, entries| {
            let members = Bodies::Spelled(entries);
            common::inserted(doc, Node::Assemble { members }, tol)
        };
        let (doc, list) = listing(&doc, entries);
        let (grouped, group) = listing(&doc, vec![alone(list)]);
        let (placed, copy) = common::world_copy(&doc, list, tol);
        let placed =
            common::drawn::pinned(placed, copy, &common::drawn::translated([0.0, 0.0, 0.3]));
        let ways = [
            ("in the slot", doc, list),
            ("in a group", grouped, group),
            ("in a placed copy", placed, copy),
        ];
        for (way, doc, product) in ways {
            let (case, what) = (what, format!("{what}, {way}"));
            let product = pncad::document::DocEdit::SetProduct {
                product: Some(product.into()),
            };
            let doc = pncad::document::apply(&doc, &product, tol).expect("a product");
            let mut session = common::inline_without_door(doc.doc, tol);
            session.pump();
            let before = session.committed_doc().clone();
            let fused = session.fused_in_lists(&family.into());
            assert_eq!(fused.is_some(), case != "the row", "{what}: {fused:?}");
            let stood = product_volume(&session, &what);
            assert!(near(stood, was), "{what}: the premise, {stood} not {was}");
            session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
            session.pump();
            let got = product_volume(&session, &what);
            assert!(near(got, want), "{what}: {got}, not {want}");
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            assert!(session.committed_doc().bit_eq(&before), "{what}: one undo");
        }
    }
}

/// **A count changed later at the grid is followed by what each list held,
/// and by nothing else**: more copies, one, none, and the row's own count,
/// for members listed one by one, a row less a member, that beside what
/// stands for the member, and a pattern of the grid. The lists say it as
/// rows. Red if a larger count adds a copy of a member that the list left
/// out, or none of one that it holds, or if one copy leaves an entry that
/// reads nothing.
#[test]
fn a_later_count_brings_in_the_copies_of_what_each_list_held() {
    let tol = Tol::witness();
    let (session, _, family) = a_row();
    let at = |i: i64| viewer::combine::member_read(family, &[i]);
    let less = |i: i64| {
        let whole = BodyRead::plain(Operand::from(family));
        Spell::less(whole, vec![vec![Formula::count(i)]])
    };
    let doc = session.committed_doc();
    let (doc, shell) = common::inserted(doc, Node::shell(at(1), len(0.002), Vec::new()), tol);
    let one = 4.0;
    let shelled = one - 1.6 * 1.6 * 0.6;
    let stands = Spell::One(BodyRead::plain(Operand::from(shell)));
    // Each list, how many members it holds of a row of three and of four,
    // and whether a shell stands for the first copy of the one left out.
    let cases = [
        (
            "one by one",
            vec![Spell::One(at(1)), Spell::One(at(2))],
            [2, 2],
            false,
        ),
        ("less one", vec![less(0)], [2, 3], false),
        (
            "less one, and its shell",
            vec![less(1), stands],
            [2, 3],
            true,
        ),
    ];
    for (what, members, [now, more], shell) in cases {
        let (doc, list) = common::inserted(
            &doc,
            Node::Assemble {
                members: Bodies::Spelled(members),
            },
            tol,
        );
        let product = pncad::document::DocEdit::SetProduct {
            product: Some(list.into()),
        };
        let doc = pncad::document::apply(&doc, &product, tol).expect("a product");
        let mut session = common::inline_without_door(doc.doc, tol);
        session.pump();
        let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
        session.pump();
        let spelled = viewer::lists::entries(session.committed_doc(), list);
        let short = |entry: &viewer::lists::Entry| {
            entry.is_row() || entry.reads.left_out().iter().any(|key| key.len() == 1)
        };
        assert_eq!(spelled.iter().any(short), !shell, "{what}: by rows");
        let own = *(session.committed_doc().node_reach(grid).chain())
            .and_then(|keys| keys.last())
            .expect("the grid's own index");
        // `each` copies of each of `members`, and where a shell stands for
        // one member's first copy, the shell and the others of that one.
        let volume = |members: i64, each: i64| {
            let stood_for = if shell { each - 1 } else { 0 };
            let boxes = i32::try_from(members * each + stood_for).expect("a few");
            f64::from(boxes) * one + if shell { shelled } else { 0.0 }
        };
        let typed = |session: &mut DocSession, var, count| {
            let value = SlotValue::Count(count);
            let typed = session.perform(SessionOp::SetVariable { var, value });
            assert!(typed.refusal.is_none(), "{:?}", typed.refusal);
            session.pump();
        };
        for each in [2, 3, 5, 1] {
            typed(&mut session, own, each);
            let (got, want) = (product_volume(&session, what), volume(now, each));
            assert!(near(got, want), "{what}, {each} copies: {got}, not {want}");
        }
        typed(&mut session, own, 2);
        let copies = common::var_of(session.committed_doc(), "copies");
        typed(&mut session, copies, 4);
        let (got, want) = (product_volume(&session, what), volume(more, 2));
        assert!(
            near(got, want),
            "{what}, one member more: {got}, not {want}"
        );
        typed(&mut session, copies, 3);

        // A pattern of the grid holds twice as much, where no shell stands
        // for a copy of the grid
        // (`a-third-pattern-forgets-that-a-feature-stands-for-a-left-out-copy`).
        if !shell {
            session_insert(&mut session, row(grid, TargetAxis::Z, 2, 0.05));
            session.pump();
            // The variable that both patterns read from now on.
            let both = common::var_of(session.committed_doc(), "copies1");
            typed(&mut session, both, 3);
            let (got, want) = (product_volume(&session, what), 2.0 * volume(now, 3));
            assert!(
                near(got, want),
                "{what}, patterned again: {got}, not {want}"
            );
        }
    }
}

/// **A combine that uses one member of a listed row leaves the rest of the
/// row, and deleted gives it back**: by volume, through a later count, and
/// an undo. Red if the row goes with the member, or if the member comes back
/// beside a row that holds it.
#[test]
fn a_combine_of_one_member_of_a_row_gives_it_back_when_deleted() {
    let tol = Tol::witness();
    let (mut session, _, family) = a_row();
    let at = |i: i64| Spell::One(viewer::combine::member_read(family, &[i]));
    let raw = common::xy_box_in(&mut session, SIZE);
    let (doc, bit) = common::world_copy(session.committed_doc(), raw, tol);
    let aside = common::drawn::translated([ALONG_X + 0.01, 0.0, 0.0]);
    let doc = common::drawn::pinned(doc, bit, &aside);
    let (doc, list) = common::inserted(
        &doc,
        Node::Assemble {
            members: Bodies::Spelled(vec![at(1), at(2)]),
        },
        tol,
    );
    let product = pncad::document::DocEdit::SetProduct {
        product: Some(list.into()),
    };
    let doc = pncad::document::apply(&doc, &product, tol).expect("a product");
    let mut session = common::inline_without_door(doc.doc, tol);
    session.pump();
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
    session.pump();
    let what = "a row";
    let holds = |session: &DocSession, boxes: f64, when: &str| {
        let got = product_volume(session, what);
        assert!(near(got, boxes * 4.0), "{when}: {got}, not {}", boxes * 4.0);
    };
    holds(&session, 4.0, "the premise");
    let before = session.committed_doc().clone();
    let entries = viewer::lists::entries(&before, list);
    // Half of member (1, 0) cut away.
    let cut = SessionOp::AddBoolean {
        spec: viewer::session::BooleanSpec::Subtract {
            from: viewer::combine::member_read(grid, &[1, 0]),
            tool: vec![bit.into()],
        },
        relates: Vec::new(),
    };
    let cut = session_insert(&mut session, cut);
    session.pump();
    holds(&session, 3.5, "half of one cut away");
    // A cut goes on as its target once its tool is deleted (DM6).
    let deleted = session.perform(SessionOp::DeleteNode { node: bit });
    assert!(session.committed_doc().node(cut).is_none(), "the cut went");
    assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
    session.pump();
    holds(&session, 4.0, "given back");
    let after = viewer::lists::entries(session.committed_doc(), list);
    assert_eq!(after.len(), entries.len(), "no entry of its own");
    assert!(after.iter().all(viewer::lists::Entry::is_row));
    let own = *(session.committed_doc().node_reach(grid).chain())
        .and_then(|keys| keys.last())
        .expect("the grid's own index");
    let value = SlotValue::Count(3);
    let typed = session.perform(SessionOp::SetVariable { var: own, value });
    assert!(typed.refusal.is_none(), "{:?}", typed.refusal);
    session.pump();
    holds(&session, 6.0, "one copy more");
    for _ in 0..3 {
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
    }
    assert!(session.committed_doc().bit_eq(&before), "undone");
}

/// **A list written before a row could be said keeps what it says**: two
/// copies of one member written out are two entries, after a larger count
/// as well, and through a save and a reopen. Red if they are read as a row.
#[test]
fn a_list_written_out_member_by_member_stays_so() {
    let tol = Tol::witness();
    let (mut session, _, family) = a_row();
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, ALONG_Y));
    let at = |j: i64| Spell::One(viewer::combine::member_read(grid, &[1, j]));
    let (doc, list) = common::inserted(
        session.committed_doc(),
        Node::Assemble {
            members: Bodies::Spelled(vec![at(0), at(1)]),
        },
        tol,
    );
    let product = pncad::document::DocEdit::SetProduct {
        product: Some(list.into()),
    };
    let doc = pncad::document::apply(&doc, &product, tol).expect("a product");
    let text = pncad::document::save(&doc.doc, tol).expect("saves");
    let doc = pncad::document::load(&text, tol).expect("opens");
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let own = *(session.committed_doc().node_reach(grid).chain())
        .and_then(|keys| keys.last())
        .expect("the grid's own index");
    let value = SlotValue::Count(4);
    let typed = session.perform(SessionOp::SetVariable { var: own, value });
    assert!(typed.refusal.is_none(), "{:?}", typed.refusal);
    session.pump();
    let entries = viewer::lists::entries(session.committed_doc(), list);
    assert!(entries.len() == 2 && entries.iter().all(viewer::lists::Entry::is_member));
    let got = product_volume(&session, "written out");
    assert!(near(got, 8.0), "{got}");
}
