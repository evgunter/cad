//! **What a frame derives of the whole document, counted**: how many of
//! the tables a document keeps a frame builds, and how many environments
//! of its variables it binds. A document drawn once has all of them, so
//! the frames after it derive none. A row whose own question does either
//! is paid for by the square of the document, and a document of a few
//! hundred nodes is then a tenth of a second a frame. Only those two are
//! counted: a plain loop over the nodes or the variables for each row
//! goes unseen here.

#![cfg(feature = "app")]
#![allow(clippy::expect_used, clippy::panic)]

use editor_core::test_support::{assemble_world_copies, derivations};
use eframe::egui;
use pncad::document::{
    Bodies, BodyRead, Constraint, Coord, Dimension, Doc, DocEdit, Formula, FreeVar, Node, Operand,
    ProfileProgram, RecipeNodeId, TargetAxis, Value, VarDecl, VarId, VarName, stand,
};
use pncad::geom_core::Tol;
use viewer::app::drive::Driver;
use viewer::test_support::{edited, inserted, len, placed, rectangle, row_of_copies, translation};

use crate::common;

/// `body` copied into the world, slid by `by` along x.
fn copied(
    doc: &Doc<ProfileProgram>,
    body: Operand,
    by: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let [slide, ..] = translation([by, 0.0, 0.0]);
    let along = Coord::slide(TargetAxis::X);
    let mut bundle = stand().bundle();
    for constraint in &mut bundle {
        if constraint.value().is_some_and(|held| held.coord == along) {
            let value = Value {
                coord: along.clone(),
                by: slide.clone(),
            };
            *constraint = Constraint::of_value(constraint.id, value);
        }
    }
    let node = Node::place(BodyRead::plain(body), Operand::Var(VarId::WORLD), bundle);
    inserted(doc, node, tol)
}

/// A square block drawn at `x`.
fn block(doc: &Doc<ProfileProgram>, x: f64, tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, profile) = inserted(doc, rectangle([x, 0.0], 0.01, 0.01), tol);
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(0.01),
    };
    inserted(&doc, extrude, tol)
}

/// `n` bodies of their own, each placed once.
pub(crate) fn bodies(n: u8, tol: Tol) -> Doc<ProfileProgram> {
    let mut doc = Doc::empty_derived("frame-steps", tol);
    for i in 0..n {
        let (next, body) = block(&doc, 0.02 * f64::from(i), tol);
        doc = copied(&next, Operand::Node(body), 0.0, tol).0;
    }
    assemble_world_copies(doc, tol)
}

/// One body placed `n` times.
pub(crate) fn copies(n: u8, tol: Tol) -> Doc<ProfileProgram> {
    let (doc, body) = block(&Doc::empty_derived("frame-steps", tol), 0.0, tol);
    // A body placed again is read by its source's name.
    let part = DocEdit::DeclareVar {
        name: VarName::from_static("part"),
        def: VarDecl::Source(BodyRead::plain(Operand::Node(body))),
    };
    let mut doc = edited(&doc, part, tol).0;
    let part = doc.var_named("part").expect("declared");
    for i in 0..n {
        doc = copied(&doc, Operand::Var(part), 0.02 * f64::from(i), tol).0;
    }
    assemble_world_copies(doc, tol)
}

/// One family of `n` bodies, and `n` unions each reading a member of it
/// by an index spelled for it, placed once.
pub(crate) fn members(n: u8, tol: Tol) -> Doc<ProfileProgram> {
    let (doc, body) = block(&Doc::empty_derived("frame-steps", tol), 0.0, tol);
    let along = (TargetAxis::X, 0.02);
    let (mut doc, row) = row_of_copies(&doc, body, i64::from(n), along, tol);
    for i in 0..n {
        let member = BodyRead::indexed(row, vec![Formula::count(i64::from(i))]);
        let members = Bodies::spelled(vec![member]);
        let (next, union) = inserted(&doc, Node::Union { members }, tol);
        doc = copied(&next, Operand::Node(union), 0.0, tol).0;
    }
    assemble_world_copies(doc, tol)
}

/// `n` bodies of their own, each written three times over in a row.
pub(crate) fn patterns(n: u8, tol: Tol) -> Doc<ProfileProgram> {
    let mut doc = Doc::empty_derived("frame-steps", tol);
    for i in 0..n {
        let (next, body) = block(&doc, 0.02 * f64::from(i), tol);
        let index = VarName::new(format!("k{i}")).expect("a name");
        let declares = pncad::pattern::index_decl(index.clone(), Formula::count(3), None);
        let next = edited(&next, declares, tol).0;
        let row = pncad::pattern::linear_pattern(
            &index,
            BodyRead::plain(Operand::Node(body)),
            Operand::Var(VarId::WORLD),
            &[(pncad::pattern::RowDirection::Axis(TargetAxis::Y), len(0.02))],
            None,
        )
        .expect("a length pitch");
        let (next, row) = inserted(&next, row, tol);
        let binder = next.var_named(index.as_str()).expect("declared");
        let copy = next.output(row, 0).expect("a placement defines its copy");
        let yields = pncad::pattern::yields_edit(binder, &[copy]);
        doc = edited(&next, yields, tol).0;
    }
    assemble_world_copies(doc, tol)
}

/// One body, and `n` variables each defined from the one before.
pub(crate) fn variables(n: u8, tol: Tol) -> Doc<ProfileProgram> {
    let (doc, body) = block(&Doc::empty_derived("frame-steps", tol), 0.0, tol);
    let mut doc = placed(&doc, body, tol).0;
    let mut before = None;
    for i in 0..n {
        let name = VarName::new(format!("v{i}")).expect("a name");
        let def = match before {
            None => VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.01)),
            Some(before) => VarDecl::defined(Formula::var(before, Dimension::Length)),
        };
        doc = edited(&doc, DocEdit::DeclareVar { name, def }, tol).0;
        before = doc.var_named(&format!("v{i}"));
    }
    doc
}

/// The frames counted, in the order [`derived`] counts them: a
/// still one, one the pointer moves over the picture in, one the picture
/// turns in, a still one with a body selected, and one with the split tool
/// open on that body and a plane held.
const FRAMES: [&str; 5] = ["still", "hovered", "turned", "selected", "splitting"];

/// How many tables and environments of `doc` each of [`FRAMES`] derives.
fn derived(label: &str, doc: Doc<ProfileProgram>, tol: Tol) -> [usize; 5] {
    let prefs = common::tempdir(label).join("prefs.toml");
    let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("starts");
    d.settle().expect("settles");
    let frame = |d: &mut Driver, events| derivations(|| d.step(events));
    let at = egui::pos2(400.0, 400.0);
    let middle = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Middle,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let still = frame(&mut d, vec![]);
    let hovered = frame(&mut d, vec![egui::Event::PointerMoved(at)]);
    frame(&mut d, vec![middle(true)]);
    let to = at + egui::vec2(20.0, 0.0);
    let turned = frame(&mut d, vec![egui::Event::PointerMoved(to)]);
    d.step(vec![middle(false)]);
    d.click("Find a node", 0).expect("focused");
    d.type_text("Extrude").expect("typed");
    d.key(egui::Key::Enter, egui::Modifiers::NONE)
        .expect("entered");
    assert!(d.shows("distance"), "a body is selected:\n{}", d.dump());
    let selected = frame(&mut d, vec![]);
    d.click("Combine", 0).expect("the menu");
    d.click("Split tool…", 0).expect("the tool");
    d.settle().expect("settles");
    // A body stands wherever the document puts it: the first the picture
    // shows a face of gives its plane.
    let held = (0_u8..=40).any(|down| {
        (0_u8..=20).any(|across| {
            let part = |n: u8, of: f32| 0.3 + 0.4 * f32::from(n) / of;
            let at = d.in_viewport(part(across, 20.0), part(down, 40.0));
            let at = at.expect("the viewport");
            d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("clicked");
            d.settle().expect("settles");
            !d.shows("split plane: none picked")
        })
    });
    assert!(held, "a plane is held:\n{}", d.dump());
    let splitting = frame(&mut d, vec![]);
    [still, hovered, turned, selected, splitting]
}

/// **A frame of a document already drawn derives nothing of it whole.**
/// Red where a row's own question builds a table or binds an environment.
fn derives_nothing(name: &str, shape: fn(u8, Tol) -> Doc<ProfileProgram>) {
    let tol = pncad::tolerance::witness();
    let counts = derived(&format!("frame-steps-{name}"), shape(8, tol), tol);
    for (frame, count) in FRAMES.into_iter().zip(counts) {
        assert_eq!(count, 0, "{name}, {frame}: derived of the whole document");
    }
}

#[test]
fn a_frame_derives_nothing_over_many_bodies() {
    derives_nothing("bodies", bodies);
}

#[test]
fn a_frame_derives_nothing_over_many_patterns() {
    derives_nothing("patterns", patterns);
}

#[test]
fn a_frame_derives_nothing_over_many_copies() {
    derives_nothing("copies", copies);
}

#[test]
fn a_frame_derives_nothing_over_many_variables() {
    derives_nothing("variables", variables);
}

#[test]
fn a_frame_derives_nothing_over_many_members() {
    derives_nothing("members", members);
}
