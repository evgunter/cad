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

/// How each box of the row was changed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Each {
    /// A quarter of it cut away along one side.
    Cut,
    /// Split at three quarters of its height, and the half below read, or
    /// the one above.
    Half(u8),
    /// Reflected in a plane over it.
    Mirrored,
}

const EACH: [Each; 4] = [Each::Cut, Each::Half(0), Each::Half(1), Each::Mirrored];

/// `session`'s document with `product` in the slot, landed.
fn showing(doc: &Doc<ProfileProgram>, product: impl Into<Operand>) -> DocSession {
    let tol = Tol::witness();
    let edit = pncad::document::DocEdit::SetProduct {
        product: Some(product.into()),
    };
    let doc = pncad::document::apply(doc, &edit, tol).expect("the slot");
    let mut session = common::inline_without_door(doc.doc, tol);
    session.pump();
    session
}

/// The row with a plate beside it that a box is cut by, `wide` in `x` and
/// centred at `at`; the session, the row and the plate.
fn a_row_and_a_plate(size: [f64; 3], at: [f64; 3]) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let (mut session, _, family) = a_row();
    let plate = common::xy_box_in(&mut session, size);
    let (doc, plate) = common::world_copy(session.committed_doc(), plate, tol);
    let doc = common::drawn::pinned(doc, plate, &common::drawn::translated(at));
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    (session, family, plate)
}

/// `family` with `plate` cut from each member, by the window's own op.
fn each_cut(session: &mut DocSession, family: RecipeNodeId, plate: RecipeNodeId) -> RecipeNodeId {
    let cut = SessionOp::EachMember(viewer::session::EachMember::Subtract {
        from: family.into(),
        tool: vec![BodyRead::plain(Operand::from(plate))],
        relates: Vec::new(),
    });
    let made = session_insert(session, cut);
    session.pump();
    made
}

/// The row with each of its boxes changed as `how` says, the product
/// showing those and nothing else: the session, what was made, how it is
/// read, and the volume of one, in cubic centimetres.
fn each_changed(how: Each) -> (DocSession, RecipeNodeId, Operand, f64) {
    let long = [0.6, 0.01, 0.04];
    let (mut session, family, plate) = a_row_and_a_plate(long, [0.0, 0.01, -0.01]);
    let doc = session.committed_doc();
    let raw = viewer::world::copy_source(doc, family, 0).expect("a copy");
    let up = if how == Each::Mirrored { 1.5 } else { 0.75 };
    let plane = common::cut_across(&session, raw.operation, up * SIZE[2]);
    let body = Operand::from(family);
    let (made, read, volume) = match how {
        Each::Cut => {
            let made = each_cut(&mut session, family, plate);
            (made, made.into(), 3.0)
        }
        Each::Half(port) => {
            let split = viewer::session::EachMember::Split {
                target: body,
                plane,
            };
            let made = session_insert(&mut session, SessionOp::EachMember(split));
            // The plane faces into the box, so `above` it is the far part.
            let volume = if port == 0 { 1.0 } else { 3.0 };
            (made, Operand::output(made, port), volume)
        }
        Each::Mirrored => {
            let mirror = viewer::session::EachMember::Mirror { body, plane };
            let made = session_insert(&mut session, SessionOp::EachMember(mirror));
            (made, made.into(), 4.0)
        }
    };
    let session = showing(session.committed_doc(), read.clone());
    let stood = product_volume(&session, "each");
    assert!(near(stood, 3.0 * volume), "{how:?}, the premise: {stood}");
    (session, made, read, volume)
}

/// Sets the count of the index `var`, or of the variable it is, to `count`.
fn count_set(session: &mut DocSession, var: VarId, count: i64) {
    let value = SlotValue::Count(count);
    let out = session.perform(SessionOp::SetVariable { var, value });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
}

/// The own index of the pattern `grid`.
fn own_index(session: &DocSession, grid: RecipeNodeId) -> VarId {
    let reach = session.committed_doc().node_reach(grid);
    *reach
        .chain()
        .and_then(|keys| keys.last())
        .expect("an index")
}

/// **A row whose boxes were each cut, split or mirrored is patterned as a
/// row is**: a grid of what was made, in its place in the product. It
/// follows both counts, up and down, one undo takes it back, it saves and
/// opens again, and it is patterned in turn. The tool measures its step off
/// what was made. Red if the press is refused, or repeats the plain boxes.
#[test]
fn a_pattern_of_each_changed_copy_is_a_grid() {
    for how in EACH {
        let (mut session, made, read, volume) = each_changed(how);
        let holds = |session: &DocSession, count: f64, what: &str| {
            let got = product_volume(session, what);
            assert!(near(got, count * volume), "{how:?}, {what}: {got}");
        };
        // A quarter past the width of the row, which no change here narrows.
        let clears = session.step_clear_of(&read).expect("a step");
        let wide = 2.0 * ALONG_X + SIZE[0];
        assert!(clears > wide && clears < 1.3 * wide, "{how:?}: {clears}");

        let before = session.committed_doc().clone();
        let grid = session_insert(&mut session, row(read, TargetAxis::Y, 2, ALONG_Y));
        session.pump();
        let entries = viewer::lists::of_the_product(session.committed_doc());
        let whole = entries.len() == 1 && entries[0].reads.left_out().is_empty();
        assert!(whole && !entries[0].is_member(), "{how:?}: {entries:?}");
        holds(&session, 6.0, "a grid");
        // The picture draws the six, and not what they are copies of.
        let index = common::plate_index(&session);
        assert!(index.undrawn().is_empty(), "{how:?}: {:?}", index.undrawn());
        let doc = session.committed_doc();
        let drawn = viewer::world::drawn_bodies(doc, &session.run_standing());
        let draws = |node, body| drawn.iter().any(|drawn| drawn.draws(node, body));
        assert!((0..6).all(|body| draws(grid, body)), "{how:?}: {drawn:?}");
        let repeated = (0..3).map(|member| match how {
            Each::Half(port) => viewer::world::half_body(member, port),
            Each::Cut | Each::Mirrored => member,
        });
        let mut repeated = repeated.filter(|&body| draws(made, body));
        assert_eq!(repeated.next(), None, "{how:?}: {drawn:?}");
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
        assert!(session.committed_doc().bit_eq(&before), "{how:?}: one undo");
        assert!(session.perform(SessionOp::Redo).refusal.is_none());
        session.pump();

        let doc = session.committed_doc();
        let inner = doc.var_named("copies").expect("the row's count");
        let outer = own_index(&session, grid);
        count_set(&mut session, inner, 4);
        holds(&session, 8.0, "four boxes");
        count_set(&mut session, outer, 3);
        holds(&session, 12.0, "three rows");
        count_set(&mut session, inner, 2);
        holds(&session, 6.0, "two boxes");
        count_set(&mut session, outer, 1);
        holds(&session, 2.0, "one row");
        count_set(&mut session, outer, 2);
        common::saves_and_reloads_bit_for_bit(&mut session, "a-grid-of-changed-copies");
        session.pump();
        holds(&session, 4.0, "opened again");
        count_set(&mut session, inner, 3);
        holds(&session, 6.0, "counted once it is opened");

        let stack = session_insert(&mut session, row(grid, TargetAxis::Z, 2, 0.06));
        session.pump();
        holds(&session, 12.0, "the pattern of the pattern");
        let keys = viewer::world::members_of(session.committed_doc(), stack);
        assert_eq!(keys.map(|keys| keys.len()), Some(12), "{how:?}");
    }
}

/// **A grid whose boxes were each cut is patterned too**, its three keys the
/// grid's two and its own; and fused, a row of cut boxes is one body. Red if
/// only a single row of changed copies is taken.
#[test]
fn a_grid_of_boxes_each_cut_is_patterned() {
    let long = [0.6, 0.01, 0.04];
    let (mut session, family, plate) = a_row_and_a_plate(long, [0.0, 0.01, -0.01]);
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.06));
    session.pump();
    let cut = each_cut(&mut session, grid, plate);
    let mut stacked = showing(session.committed_doc(), cut);
    let got = product_volume(&stacked, "the premise");
    assert!(near(got, 3.0 * 3.0 + 3.0 * 4.0), "one row meets it: {got}");
    session_insert(&mut stacked, row(cut, TargetAxis::Z, 2, 0.03));
    stacked.pump();
    let got = product_volume(&stacked, "stacked");
    assert!(near(got, 2.0 * 21.0), "{got}");

    let (session, _, read, volume) = each_changed(Each::Cut);
    let mut session = showing(session.committed_doc(), read.clone());
    let SessionOp::AddPattern { input, count, rule } = row(read, TargetAxis::Y, 2, ALONG_Y) else {
        unreachable!("a pattern")
    };
    let fused = SessionOp::AddFusedPattern { input, count, rule };
    let fused = session_insert(&mut session, fused);
    session.pump();
    let doc = session.committed_doc();
    assert!(viewer::world::members_of(doc, fused).is_none(), "one body");
    let got = product_volume(&session, "fused");
    assert!(near(got, 6.0 * volume), "{got}");
}

/// **The grid brings the copies of what the list held**, where a feature
/// took one of the changed boxes and where the list leaves one out, as a
/// pattern of a plain row does. Red if the box that a shell was made of is
/// back under its shell.
#[test]
fn a_grid_of_changed_copies_follows_what_the_list_held() {
    let tol = Tol::witness();
    let (session, made, _, volume) = each_changed(Each::Mirrored);
    let at = |i: i64| viewer::combine::member_read(made, &[i]);
    let whole = BodyRead::plain(Operand::from(made));
    let less = Spell::less(whole, vec![vec![Formula::count(1)]]);
    let shell = Node::shell(at(1), len(0.002), Vec::new());
    let (doc, shell) = common::inserted(session.committed_doc(), shell, tol);
    let alone = Spell::One(BodyRead::plain(Operand::from(shell)));
    let shelled = 4.0 - 1.6 * 1.6 * 0.6;
    let cases = [
        ("one was shelled", vec![less.clone(), alone], shelled, 5.0),
        ("one is left out", vec![less], 0.0, 4.0),
        (
            "two are listed",
            vec![Spell::One(at(0)), Spell::One(at(2))],
            0.0,
            4.0,
        ),
    ];
    for (what, entries, beside, grown) in cases {
        let members = Bodies::Spelled(entries);
        let (doc, list) = common::inserted(&doc, Node::Assemble { members }, tol);
        let mut session = showing(&doc, list);
        let stood = product_volume(&session, what);
        assert!(near(stood, 2.0 * volume + beside), "{what}: {stood}");
        session_insert(&mut session, row(made, TargetAxis::Y, 2, ALONG_Y));
        session.pump();
        let got = product_volume(&session, what);
        assert!(near(got, grown * volume + beside), "{what}: {got}");
    }
}

/// **A box that the cut left nothing of is in nobody's way**: the step is
/// measured off the others, whichever box is gone, and the grid has theirs.
/// Where nothing is left of any, the tool says that. Red if one empty member
/// leaves the pattern without a step.
#[test]
fn a_member_cut_away_whole_is_not_measured() {
    for (gone, want) in [(0, ALONG_X), (1, 2.0 * ALONG_X), (2, ALONG_X)] {
        let block = [0.03, 0.03, 0.04];
        let over = [f64::from(gone) * ALONG_X, 0.0, -0.01];
        let (mut session, family, plate) = a_row_and_a_plate(block, over);
        let cut = each_cut(&mut session, family, plate);
        let mut session = showing(session.committed_doc(), cut);
        let wide = want + SIZE[0];
        let clears = session.step_clear_of(&cut.into()).expect("a step");
        assert!(clears > wide && clears < 1.3 * wide, "{gone}: {clears}");
        session_insert(&mut session, row(cut, TargetAxis::Y, 2, ALONG_Y));
        session.pump();
        let got = product_volume(&session, "two are left");
        assert!(near(got, 2.0 * 2.0 * 4.0), "{gone}: {got}");
    }
    let (mut session, family, plate) = a_row_and_a_plate([0.6, 0.03, 0.04], [0.0, 0.0, -0.01]);
    let cut = each_cut(&mut session, family, plate);
    let refused = session.step_clear_of(&cut.into()).expect_err("nothing");
    assert!(
        matches!(
            &*refused,
            viewer::Refusal::StepClear(viewer::combine::StepClearFault::Empty { .. })
        ),
        "{refused:?}"
    );
}

/// **A placement takes one body, and says so of changed copies**, and what
/// it says to do works: their union is placed. Red if the edit door's own
/// refusal comes through, which speaks of a binder.
#[test]
fn a_placement_of_changed_copies_says_what_it_takes() {
    let tol = Tol::witness();
    let (mut session, made, _, _) = each_changed(Each::Mirrored);
    let place = |body: RecipeNodeId| SessionOp::Place {
        body: body.into(),
        target: Operand::Var(VarId::WORLD),
        name: None,
    };
    let refusal = session.perform(place(made)).refusal.expect("several");
    let by = pncad::document::Speaker::of(session.committed_doc());
    let said = viewer::nodes::said_in(session.committed_doc(), &refusal.said(by, None));
    assert!(
        said.contains("is several bodies, one for each copy")
            && said.contains("unite them into one body first"),
        "{said}"
    );
    let members = Bodies::Spelled(vec![Spell::all(BodyRead::plain(Operand::from(made)))]);
    let doc = session.committed_doc();
    let (doc, union) = common::inserted(doc, Node::Union { members }, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session_insert(&mut session, place(union));
}

/// **A source of one member is one body**: placed, its copy takes that
/// member's place in the product, and the others stay. The pattern itself is
/// refused, though that source is the one source that reads it. Red if the
/// source is refused as several, or if the others leave the product.
#[test]
fn a_source_of_one_member_is_placed_alone() {
    let tol = Tol::witness();
    for changed in [false, true] {
        let (session, family, volume) = if changed {
            let (session, made, _, volume) = each_changed(Each::Cut);
            (session, made, volume)
        } else {
            let (session, _, family) = a_row();
            (showing(session.committed_doc(), family), family, 4.0)
        };
        let member = viewer::combine::member_read(family, &[1]);
        let first = Node::place(
            BodyRead::plain(Operand::source(member)),
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        );
        let (doc, first) = common::inserted(session.committed_doc(), first, tol);
        let source = doc.copied_read(first).expect("a source");
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        let place = |body| SessionOp::Place {
            body,
            target: Operand::Var(VarId::WORLD),
            name: Some(VarName::new("m").expect("a name")),
        };
        let before = session.committed_doc().clone();
        assert!(session.perform(place(family.into())).refusal.is_some());
        assert!(session.committed_doc().bit_eq(&before));
        let copy = common::placed_by(&mut session, place(Operand::Var(source)));
        session.pump();
        let got = product_volume(&session, "placed");
        assert!(near(got, 3.0 * volume), "changed {changed}: {got}");
        let doc = session.committed_doc();
        let entries = viewer::lists::of_the_product(doc);
        let copy = doc.output(copy, 0).expect("a copy");
        assert!(entries.iter().any(|entry| entry.var() == copy));
    }
}

/// **Changed copies in a space of their own come into the product**, all of
/// them or the one clicked, as a pattern's do. Red if the door says to unite
/// them.
#[test]
fn changed_copies_in_their_own_space_are_added() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("own", tol), tol);
    let raw = common::xy_box_in(&mut session, SIZE);
    let family = session_insert(&mut session, row(raw, TargetAxis::X, 3, ALONG_X));
    session.pump();
    let mirror = viewer::session::EachMember::Mirror {
        body: family.into(),
        plane: common::cut_across(&session, raw, 1.5 * SIZE[2]),
    };
    let node = session_insert(&mut session, SessionOp::EachMember(mirror));
    let doc = session.committed_doc().clone();
    for (body, want) in [(None, 3.0), (Some(1), 1.0)] {
        let mut session = common::inline_without_door(doc.clone(), tol);
        session.pump();
        let added = session.perform(SessionOp::AddToProduct { node, body });
        assert!(added.refusal.is_none(), "{body:?}: {:?}", added.refusal);
        session.pump();
        let got = product_volume(&session, "added");
        assert!(near(got, want * 4.0), "{body:?}: {got}");
    }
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

// Review probes of PR 11186: they print, and assert little.
pub mod fxprobe {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    pub fn vol(s: &DocSession) -> String {
        let tol = Tol::witness();
        let Some((doc, ev)) = s.landed_pair() else { return "not landed".into() };
        let body = match pncad::document::product(doc, ev, tol) {
            Ok(b) => b,
            Err(f) => return format!("NO PRODUCT {f:?}").chars().take(160).collect(),
        };
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for (_, p) in body.vertex_points() {
            for (i, c) in [p.x, p.y, p.z].into_iter().enumerate() { lo[i] = lo[i].min(c); hi[i] = hi[i].max(c); }
        }
        let body = topo::Built::of(pncad::topo::Body::clone(&body));
        let v = match pncad::topo::finish(body, tol) {
            Ok(b) => format!("{:.3}", 1e6 * pncad::topo::test_support::pinned_volume("p", &b, tol).volume),
            Err(e) => format!("NOT AT REST {e:?}").chars().take(120).collect(),
        };
        format!("{v} cm3, x {:.3}..{:.3} y {:.3}..{:.3}", lo[0], hi[0], lo[1], hi[1])
    }
    fn outside(s: &DocSession) -> Vec<RecipeNodeId> {
        let doc = s.committed_doc();
        let picture = viewer::world::Picture::of(doc, &s.run_standing());
        picture.drawn.iter().filter(|d| {
            let several = viewer::world::members_of(doc, d.node).map(|all| all.len()).unwrap_or(doc.outputs(d.node).len());
            (0u32..).take(several).any(|b| d.covers.covers(b) && picture.is_outside(d.node, b))
        }).map(|d| d.node).filter(|&n| doc.node_space(n) == Some(VarId::WORLD)).collect()
    }
    fn lists(s: &DocSession) -> String {
        let doc = s.committed_doc();
        let one = |es: Vec<viewer::lists::Entry>, l| es.iter().map(|e| match viewer::lists::shows(doc, l, &e.reads) {
            Some(r) => format!("{}:{:?}", r.node.0, r.covers), None => "-".into() }).collect::<Vec<_>>().join(" ; ");
        let mut out = one(viewer::lists::of_the_product(doc), RecipeNodeId::WORLD);
        for id in doc.ids() { if matches!(doc.node(id), Some(Node::Assemble { .. })) { out += &format!(" || list {}: {}", id.0, one(viewer::lists::entries(doc, id), id)); } }
        out
    }
    pub fn say(s: &DocSession, what: &str) { println!("  {what}: {} | {} | outside {:?}", vol(s), lists(s), outside(s).iter().map(|n| n.0).collect::<Vec<_>>()); }
    pub fn act(s: &mut DocSession, op: SessionOp, what: &str) -> Option<RecipeNodeId> {
        let before = s.committed_doc().clone();
        let label = match &op { SessionOp::AddToProduct { node, body } => {
            let a = s.tried_out(|s| s.product_act(*node, *body));
            a.answer.map(|a| format!(" [{} held {:?}]", a.label, a.held)).unwrap_or_default() }, _ => String::new() };
        let out = s.perform(op);
        if let Some(r) = &out.refusal { println!("  {what}{label}: REFUSED {}", format!("{r:?}").chars().take(230).collect::<String>()); return None; }
        s.pump();
        say(s, &format!("{what}{label}"));
        let after = s.committed_doc().clone();
        assert!(s.perform(SessionOp::Undo).refusal.is_none());
        if !s.committed_doc().bit_eq(&before) { println!("  !! UNDO DIFFERS"); }
        assert!(s.perform(SessionOp::Redo).refusal.is_none());
        if !s.committed_doc().bit_eq(&after) { println!("  !! REDO DIFFERS"); }
        s.pump();
        out.made
    }
    pub fn reopened(s: &DocSession) {
        let text = match pncad::document::save(s.committed_doc(), Tol::witness()) { Ok(t) => t, Err(e) => { println!("  !! SAVE {e:?}"); return } };
        let doc = pncad::document::load(&text, Tol::witness()).expect("load");
        if !doc.bit_eq(s.committed_doc()) { println!("  !! RELOAD DIFFERS"); }
        let mut t = common::inline_without_door(doc, Tol::witness()); t.pump();
        println!("  reopened: {}", vol(&t));
    }
    fn fresh(doc: &Doc<ProfileProgram>) -> DocSession { let mut s = common::inline_without_door(doc.clone(), Tol::witness()); s.pump(); s }
    fn each_made(doc: &Doc<ProfileProgram>, family: RecipeNodeId, node: impl Fn(BodyRead<Formula>) -> pncad::document::AuthoredNode) -> (Doc<ProfileProgram>, RecipeNodeId) {
        let reach = doc.node_reach(family);
        let keys: Vec<VarId> = reach.chain().expect("keys").to_vec();
        let read = BodyRead::indexed(Operand::from(family), keys.iter().map(|&k| Formula::var(k, pncad::document::Dimension::Count)).collect());
        let (doc, made) = common::inserted(doc, node(read), Tol::witness());
        let edit = pncad::document::DocEdit::yielding_more(&doc, keys[0], &doc.outputs(made));
        (pncad::document::apply(&doc, &edit, Tol::witness()).expect("yields").doc, made)
    }
    fn tried(what: &str, f: impl FnOnce()) { println!("== {what}"); if catch_unwind(AssertUnwindSafe(f)).is_err() { println!("  !! PANIC in {what}"); } }

    pub fn patterned(mut s: DocSession, read: Operand) {
        say(&s, "before");
        match s.step_clear_of(&read) { Ok(c) => println!("  clears {c:.4}"), Err(e) => println!("  clears REFUSED {e:?}") }
        let Some(p) = act(&mut s, row(read.clone(), TargetAxis::Y, 2, 0.5), "patterned x2 y .5") else { return };
        reopened(&s);
        let v = super::own_index(&s, p);
        super::count_set(&mut s, v, 3); say(&s, "outer 3");
        super::count_set(&mut s, v, 1); say(&s, "outer 1");
        super::count_set(&mut s, v, 2);
        act(&mut s, SessionOp::TakeFromProduct { node: p, body: Some(1) }, "copy body 1 out");
        act(&mut s, SessionOp::AddToProduct { node: p, body: Some(1) }, "copy body 1 back");
    }

    fn ring(changed_gone: Option<usize>) -> (DocSession, Operand) {
        let tol = Tol::witness();
        let (s, body, _) = super::a_row();
        let doc = common::drawn::pinned(s.committed_doc().clone(), body, &common::drawn::translated([0.1, 0.0, 0.0]));
        let mut s = fresh(&doc);
        let ring = session_insert(&mut s, SessionOp::AddPattern { input: body.into(), count: 5, rule: PatternRuleSpec::Circular {
            axis: PatternDirection::Axis(TargetAxis::Z), step: common::ang(std::f64::consts::PI / 5.0) } });
        s.pump();
        let plate = common::xy_box_in(&mut s, [0.05, 0.05, 0.05]);
        let (doc, plate) = common::world_copy(s.committed_doc(), plate, tol);
        let at = changed_gone.map_or([9.0, 0.0, 0.0], |g| { let a = std::f64::consts::PI / 5.0 * g as f64; [0.1 * a.cos(), 0.1 * a.sin(), -0.02] });
        let doc = common::drawn::pinned(doc, plate, &common::drawn::translated(at));
        let mut s = fresh(&doc);
        let cut = super::each_cut(&mut s, ring, plate);
        (super::showing(s.committed_doc(), cut), cut.into())
    }

    #[test]
    fn fx_families() {
        let tol = Tol::witness();
        for how in super::EACH { tried(&format!("{how:?}"), || { let (s, _, read, _) = super::each_changed(how); patterned(s, read); }); }
        tried("each cut, only member 2", || {
            let (mut s, f, p) = super::a_row_and_a_plate([0.03, 0.01, 0.04], [0.1, 0.01, -0.01]);
            let c = super::each_cut(&mut s, f, p); patterned(super::showing(s.committed_doc(), c), c.into()); });
        tried("each shelled by hand", || { let (s, _, f) = super::a_row();
            let (doc, m) = each_made(s.committed_doc(), f, |r| Node::shell(r, len(0.002), Vec::new()));
            patterned(super::showing(&doc, m), m.into()); });
        tried("each united with one box", || { let (s, f, p) = super::a_row_and_a_plate([0.01, 0.1, 0.005], [0.0, 0.3, 0.0]);
            let (doc, m) = each_made(s.committed_doc(), f, |r| Node::Union { members: Bodies::Spelled(vec![Spell::One(r), Spell::One(BodyRead::plain(Operand::from(p)))]) });
            patterned(super::showing(&doc, m), m.into()); });
        tried("grid each cut less [1,0]", || { let (mut s, f, p) = super::a_row_and_a_plate([0.6, 0.01, 0.04], [0.0, 0.01, -0.01]);
            let g = session_insert(&mut s, row(f, TargetAxis::Y, 2, 0.06)); s.pump();
            let c = super::each_cut(&mut s, g, p);
            let keys = viewer::world::members_of(s.committed_doc(), c).expect("keys");
            println!("  keys {keys:?}");
            let less = Spell::less(BodyRead::plain(Operand::from(c)), vec![vec![Formula::count(1), Formula::count(0)]]);
            let (doc, l) = common::inserted(s.committed_doc(), Node::Assemble { members: Bodies::Spelled(vec![less]) }, tol);
            patterned(super::showing(&doc, l), c.into()); });
        tried("each cut, patterned, each mirrored, patterned", || { let (mut s, _, read, _) = super::each_changed(super::Each::Cut);
            let g = session_insert(&mut s, row(read, TargetAxis::Y, 2, 0.06)); s.pump();
            let (doc, m) = each_made(s.committed_doc(), g, |r| Node::shell(r, len(0.001), Vec::new()));
            patterned(super::showing(&doc, m), m.into()); });
        for gone in [None, Some(0), Some(2), Some(4)] { tried(&format!("ring, gone {gone:?}"), || { let (s, r) = ring(gone); patterned(s, r); }); }
    }

    #[test]
    fn fx_the_gone_comes_back() {
        for gone in 0..3 { tried(&format!("gone {gone}"), || {
            let (mut s, f, p) = super::a_row_and_a_plate([0.03, 0.03, 0.04], [f64::from(gone) * ALONG_X, 0.0, -0.01]);
            let c = super::each_cut(&mut s, f, p);
            let mut s = super::showing(s.committed_doc(), c);
            let clears = s.step_clear_of(&c.into()).expect("a step");
            println!("  clears {clears}");
            act(&mut s, row(c, TargetAxis::X, 2, clears), "along x by it");
            let doc = common::drawn::pinned(s.committed_doc().clone(), p, &common::drawn::translated([0.0, 5.0, 0.0]));
            let s = fresh(&doc);
            println!("  back: {} | clears now {:?}", vol(&s), s.step_clear_of(&c.into()).ok());
        }); }
    }

    fn place(body: impl Into<Operand>, target: VarId, name: Option<&str>) -> SessionOp {
        SessionOp::Place { body: body.into(), target: Operand::Var(target), name: name.map(|n| VarName::new(n).expect("a name")) }
    }
    /// A source of `member` minted by a placement nothing lists.
    fn sourced(doc: &Doc<ProfileProgram>, member: BodyRead<Formula>, at: [f64; 3]) -> (Doc<ProfileProgram>, RecipeNodeId, VarId) {
        let node = Node::place(BodyRead::plain(Operand::source(member)), Operand::Var(VarId::WORLD), pncad::document::stand().bundle());
        let (doc, c) = common::inserted(doc, node, Tol::witness());
        let doc = common::drawn::pinned(doc, c, &common::drawn::translated(at));
        let m = doc.copied_read(c).expect("a source");
        (doc, c, m)
    }

    #[test]
    fn fx_place() {
        let tol = Tol::witness();
        let (s, body, f) = super::a_row();
        let at = |i: i64| viewer::combine::member_read(f, &[i]);
        let (doc, c0, m) = sourced(s.committed_doc(), at(1), [0.0, 0.3, 0.0]);
        let plain = |r: Operand| Spell::One(BodyRead::plain(r));
        let whole = || Spell::all(BodyRead::plain(Operand::from(f)));
        let less = |i: i64| Spell::less(BodyRead::plain(Operand::from(f)), vec![vec![Formula::count(i)]]);
        let src = || plain(Operand::Var(m));
        let forms: Vec<(&str, Vec<Spell<Formula>>)> = vec![
            ("whole", vec![whole()]), ("less 0", vec![less(0)]), ("less 1", vec![less(1)]), ("less 1 and its copy", vec![less(1), plain(c0.into())]),
            ("whole and its copy", vec![whole(), plain(c0.into())]),
            ("written out", vec![Spell::One(at(0)), Spell::One(at(1)), Spell::One(at(2))]), ("m1 alone", vec![Spell::One(at(1))]),
            ("less 1 and the source", vec![less(1), src()]), ("source alone", vec![src()]), ("m1's copy alone", vec![plain(c0.into())]),
        ];
        for (what, es) in forms { for place_copy in [false, true] { tried(&format!("{what}, in a placed group {place_copy}"), || {
            let (doc, l) = common::inserted(&doc, Node::Assemble { members: Bodies::Spelled(es.clone()) }, tol);
            let (doc, slot) = if place_copy { common::inserted(&doc, common::world_place(l.into()), tol) } else { (doc, l) };
            let mut s = super::showing(&doc, slot);
            say(&s, "before");
            act(&mut s, place(Operand::Var(m), VarId::WORLD, Some("m")), "place m");
            reopened(&s);
            act(&mut s, place(Operand::Var(m), VarId::WORLD, None), "place m again");
        }); } }
        tried("whole, a shell of m1", || {
            let (doc, sh) = common::inserted(&doc, Node::shell(at(1), len(0.002), Vec::new()), tol);
            let (doc, l) = common::inserted(&doc, Node::Assemble { members: Bodies::Spelled(vec![less(1), plain(sh.into())]) }, tol);
            let mut s = super::showing(&doc, l); say(&s, "before");
            act(&mut s, place(Operand::Var(m), VarId::WORLD, Some("m")), "place m"); });
        tried("two sources of m1", || {
            let (doc, _, n) = sourced(&doc, at(1), [0.0, 0.5, 0.0]);
            let mut s = super::showing(&doc, f); say(&s, "before");
            act(&mut s, place(Operand::Var(n), VarId::WORLD, Some("n")), "place n");
            act(&mut s, place(Operand::Var(m), VarId::WORLD, Some("m")), "place m");
            act(&mut s, place(f, VarId::WORLD, None), "place the family"); });
        tried("the inline source of m1", || {
            let mut s = super::showing(&doc, f);
            act(&mut s, place(Operand::source(at(1)), VarId::WORLD, None), "place source(m1)"); });
        tried("a grid; m reads the row, and a grid's member", || {
            let mut s = super::showing(&doc, f);
            let g = act(&mut s, row(f, TargetAxis::Y, 2, 0.06), "a grid").expect("made");
            let mut t = fresh(s.committed_doc());
            act(&mut t, place(Operand::Var(m), VarId::WORLD, Some("m")), "place m of the row");
            let (doc, _, n) = sourced(s.committed_doc(), viewer::combine::member_read(g, &[1, 1]), [0.0, 0.5, 0.0]);
            let mut t = fresh(&doc);
            act(&mut t, place(Operand::Var(n), VarId::WORLD, Some("n")), "place n=g[1,1]");
            act(&mut t, SessionOp::TakeFromProduct { node: g, body: Some(0) }, "g body 0 out"); 
            let v = super::own_index(&t, g); super::count_set(&mut t, v, 3); say(&t, "outer 3"); });
        tried("a half's member", || {
            let (s, made, read, _) = super::each_changed(super::Each::Half(1));
            let half = BodyRead::indexed(read.clone(), vec![Formula::count(1)]);
            let (doc, _, n) = sourced(s.committed_doc(), half, [0.0, 0.5, 0.0]);
            let (doc, l) = common::inserted(&doc, Node::Assemble { members: Bodies::Spelled(vec![Spell::all(BodyRead::plain(Operand::output(made, 0))), Spell::all(BodyRead::plain(read))]) }, tol);
            let mut s = super::showing(&doc, l); say(&s, "before");
            act(&mut s, place(Operand::Var(n), VarId::WORLD, Some("n")), "place n");
            act(&mut s, place(made, VarId::WORLD, None), "place the split"); });
        tried("a plain body, already placed twice", || {
            let raw = viewer::world::original_of(&doc, f);
            let mut s = super::showing(&doc, body);
            act(&mut s, place(raw, VarId::WORLD, Some("raw")), "place raw");
            act(&mut s, place(body, VarId::WORLD, None), "place a copy"); });
    }

    #[test]
    fn fx_halves_back() {
        let tol = Tol::witness();
        for how in super::EACH { for grouped in [false, true] { tried(&format!("{how:?} group {grouped}"), || {
            let mut s = common::inline_without_door(Doc::empty_derived("own", tol), tol);
            let raw = common::xy_box_in(&mut s, SIZE);
            let f = session_insert(&mut s, row(raw, TargetAxis::X, 3, ALONG_X)); s.pump();
            if grouped {
                let (doc, l) = common::inserted(s.committed_doc(), Node::Assemble { members: Bodies::Spelled(vec![Spell::all(BodyRead::plain(Operand::from(f)))]) }, tol);
                let (doc, c) = common::inserted(&doc, common::world_place(l.into()), tol);
                s = super::showing(&doc, c);
            }
            let plane = common::cut_across(&s, raw, 0.75 * SIZE[2]);
            let op = match how { super::Each::Half(_) => viewer::session::EachMember::Split { target: f.into(), plane }, super::Each::Mirrored => viewer::session::EachMember::Mirror { body: f.into(), plane: common::cut_across(&s, raw, 1.5 * SIZE[2]) },
                super::Each::Cut => { let sp = s.committed_doc().node_space(f).expect("space"); let t = common::xy_box_in(&mut s, [0.6, 0.01, 0.04]);
                    let (doc, t) = common::inserted(s.committed_doc(), Node::place(BodyRead::plain(Operand::from(t)), Operand::Var(sp), pncad::document::stand().bundle()), tol);
                    let doc = common::drawn::pinned(doc, t, &common::drawn::translated([0.0, 0.01, -0.01])); s = fresh(&doc);
                    viewer::session::EachMember::Subtract { from: f.into(), tool: vec![BodyRead::plain(Operand::from(t))], relates: Vec::new() } } };
            let Some(m) = act(&mut s, SessionOp::EachMember(op), "each") else { return };
            let (step, off) = match how { super::Each::Half(p) => (2, u32::from(p)), _ => (1, 0) };
            let doc = s.committed_doc().clone();
            let mut t = fresh(&doc);
            for b in 0..3 { act(&mut t, SessionOp::TakeFromProduct { node: m, body: Some(b * step + off) }, "out"); }
            act(&mut t, SessionOp::AddToProduct { node: m, body: Some(step + off) }, "one back");
            act(&mut t, SessionOp::AddToProduct { node: m, body: Some(off) }, "another back");
            act(&mut t, SessionOp::AddToProduct { node: m, body: None }, "all back");
            reopened(&t);
        }); } }
    }

    #[test]
    fn fx_more() {
        let tol = Tol::witness();
        let (s, _, f) = super::a_row();
        let at = |i: i64| viewer::combine::member_read(f, &[i]);
        let (doc, c0, m) = sourced(s.committed_doc(), at(1), [0.0, 0.3, 0.0]);
        let named = pncad::document::DocEdit::RenameVar { var: m.into(), name: Some(VarName::new("m").expect("a name")) };
        let doc = pncad::document::apply(&doc, &named, tol).expect("named").doc;
        let less = |i: i64| Spell::less(BodyRead::plain(Operand::from(f)), vec![vec![Formula::count(i)]]);
        let src = || Spell::One(BodyRead::plain(Operand::Var(m)));
        for (what, es) in [("less 1 and the named source", vec![less(1), src()]), ("the named source alone", vec![src()]), ("whole", vec![Spell::all(BodyRead::plain(Operand::from(f)))])] {
            tried(what, || {
                let (doc, l) = common::inserted(&doc, Node::Assemble { members: Bodies::Spelled(es.clone()) }, tol);
                let mut s = super::showing(&doc, l); say(&s, "before");
                act(&mut s, place(Operand::Var(m), VarId::WORLD, None), "place m");
                super::count_set(&mut s, common::family_index(&doc, f), 4); say(&s, "count 4");
                super::count_set(&mut s, common::family_index(&doc, f), 1); say(&s, "count 1"); }); }
        let _ = c0;
        // One member, or one body, mirrored in a placed group, then added.
        for each in [false, true] { for grouped in [true, false] { for body in [None, Some(1u32)] { tried(&format!("mirror each {each}, grouped {grouped}, add {body:?}"), || {
            let mut s = common::inline_without_door(Doc::empty_derived("own", tol), tol);
            let raw = common::xy_box_in(&mut s, SIZE);
            let f = session_insert(&mut s, row(raw, TargetAxis::X, 3, ALONG_X)); s.pump();
            let space = s.committed_doc().node_space(f).expect("space");
            let (doc, one) = common::inserted(s.committed_doc(), Node::place(BodyRead::plain(Operand::from(raw)), Operand::Var(space), pncad::document::stand().bundle()), tol);
            let base = if each { f } else { one };
            let doc = if grouped {
                let (doc, l) = common::inserted(&doc, Node::Assemble { members: Bodies::Spelled(vec![if each { Spell::all(BodyRead::plain(Operand::from(f))) } else { Spell::One(BodyRead::plain(Operand::from(one))) }]) }, tol);
                let (doc, c) = common::inserted(&doc, common::world_place(l.into()), tol);
                super::showing(&doc, c).committed_doc().clone()
            } else { doc };
            let mut s = fresh(&doc);
            let plane = common::cut_across(&s, raw, 1.5 * SIZE[2]);
            let mut made = session_insert(&mut s, SessionOp::EachMember(viewer::session::EachMember::Mirror { body: f.into(), plane }));
            if !each {
                let Some(Node::Mirror { plane, .. }) = s.committed_doc().node(made).cloned() else { return };
                let (doc, n) = common::inserted(s.committed_doc(), Node::mirror(Operand::from(base), plane.map(|&v| Operand::Var(v))), tol);
                s = fresh(&doc); made = n;
            }
            s.pump(); say(&s, "mirrored");
            if !each && body.is_some() { return }
            act(&mut s, SessionOp::AddToProduct { node: made, body }, "add"); }); } } }
    }

    /// A row's measured spacing, once the row's own count is raised.
    #[test]
    fn fy_raised_count() {
        let (s, _, f) = super::a_row();
        let mut s = super::showing(s.committed_doc(), f);
        let clears = s.step_clear_of(&f.into()).expect("a step");
        println!("== raised count: clears {clears}");
        act(&mut s, row(f, TargetAxis::X, 2, clears), "along x by it");
        let inner = s.committed_doc().var_named("copies").expect("the row's count");
        super::count_set(&mut s, inner, 4);
        say(&s, "the row is four");
        println!("  clears now {:?}", s.step_clear_of(&f.into()).ok());
    }

    /// Place of a source of `g[1, 1]` where a list has rows of the grid `g`.
    #[test]
    fn fy_place_beside_rows() {
        let tol = Tol::witness();
        let (s, _, f) = super::a_row();
        let mut s = super::showing(s.committed_doc(), f);
        let g = act(&mut s, row(f, TargetAxis::Y, 2, 0.06), "a grid").expect("made");
        let (doc, _, n) = sourced(s.committed_doc(), viewer::combine::member_read(g, &[1, 1]), [0.0, 0.5, 0.0]);
        let one = |at: &[i64]| Spell::One(viewer::combine::member_read(g, at));
        let less = |keys: &[&[i64]]| Spell::less(BodyRead::plain(Operand::from(g)), keys.iter().map(|k| k.iter().map(|&i| Formula::count(i)).collect()).collect());
        for (what, es) in [("the row 1", vec![one(&[1])]), ("rows 0 and 1", vec![one(&[0]), one(&[1])]), ("less row 0", vec![less(&[&[0]])]), ("less row 1", vec![less(&[&[1]])]), ("less row 0 and [2,1]", vec![less(&[&[0], &[2, 1]])])] {
            for placed in [false, true] { tried(&format!("{what}, placed group {placed}"), || {
                let (doc, l) = common::inserted(&doc, Node::Assemble { members: Bodies::Spelled(es.clone()) }, tol);
                let (doc, slot) = if placed { common::inserted(&doc, common::world_place(l.into()), tol) } else { (doc, l) };
                let mut s = super::showing(&doc, slot); say(&s, "before");
                act(&mut s, place(Operand::Var(n), VarId::WORLD, Some("n")), "place n");
                let v = super::own_index(&s, g); super::count_set(&mut s, v, 3); say(&s, "outer 3"); super::count_set(&mut s, v, 1); say(&s, "outer 1"); }); } }
    }
}
