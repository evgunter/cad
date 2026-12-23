//! **What a frame costs, counted in steps**: the entries of the
//! document's tables a frame walks, over documents of two sizes. A frame
//! that asks the document one question of each node is paid for by the
//! size of the document; one whose question walks the document is paid
//! for by its square, and a document of a few hundred nodes is then a
//! tenth of a second a frame.

#![cfg(feature = "app")]
#![allow(clippy::expect_used, clippy::panic)]

use editor_core::test_support::{assemble_world_copies, entries_walked};
use eframe::egui;
use pncad::document::{
    BodyRead, Constraint, Coord, Dimension, Doc, DocEdit, Formula, FreeVar, Node, Operand,
    ProfileProgram, RecipeNodeId, TargetAxis, Value, VarDecl, VarId, VarName, stand,
};
use pncad::geom_core::Tol;
use viewer::app::drive::Driver;
use viewer::test_support::{edited, inserted, len, placed, rectangle, translation};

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
fn bodies(n: u8, tol: Tol) -> Doc<ProfileProgram> {
    let mut doc = Doc::empty_derived("frame-steps", tol);
    for i in 0..n {
        let (next, body) = block(&doc, 0.02 * f64::from(i), tol);
        doc = copied(&next, Operand::Node(body), 0.0, tol).0;
    }
    assemble_world_copies(doc, tol)
}

/// One body placed `n` times.
fn copies(n: u8, tol: Tol) -> Doc<ProfileProgram> {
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

/// One body, and `n` variables each defined from the one before.
fn variables(n: u8, tol: Tol) -> Doc<ProfileProgram> {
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

/// The frames counted, in the order [`walked_per_entry`] counts them: a
/// still one, one the pointer moves over the picture in, one the picture
/// turns in, and a still one with a body selected.
const FRAMES: [&str; 4] = ["still", "hovered", "turned", "selected"];

/// The entries walked by each of [`FRAMES`], for each entry `doc` holds.
fn walked_per_entry(label: &str, doc: Doc<ProfileProgram>, tol: Tol) -> [f64; 4] {
    let held = doc.ids().len() + doc.var_ids().len();
    let prefs = common::tempdir(label).join("prefs.toml");
    let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("starts");
    d.settle().expect("settles");
    let frame = |d: &mut Driver, events| {
        let walked = entries_walked(|| d.step(events));
        f64::from(u32::try_from(walked).expect("small"))
            / f64::from(u32::try_from(held).expect("small"))
    };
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
    [still, hovered, turned, selected]
}

/// **A frame walks the document as many times at three times the size.**
/// Red where a row's own question walks the document: each entry is then
/// walked close to three times as often.
fn walks_no_more_often(name: &str, shape: fn(u8, Tol) -> Doc<ProfileProgram>) {
    let tol = pncad::tolerance::witness();
    let small = walked_per_entry(&format!("frame-steps-{name}-4"), shape(4, tol), tol);
    let large = walked_per_entry(&format!("frame-steps-{name}-12"), shape(12, tol), tol);
    for (at, frame) in FRAMES.into_iter().enumerate() {
        let (small, large) = (small[at], large[at]);
        assert!(
            large <= 1.3 * small,
            "{name}, {frame}: {small:.1} walks of the document at 4, {large:.1} at 12"
        );
    }
}

#[test]
fn a_frame_walks_many_bodies_no_more_often() {
    walks_no_more_often("bodies", bodies);
}

#[test]
fn a_frame_walks_many_copies_no_more_often() {
    walks_no_more_often("copies", copies);
}

#[test]
fn a_frame_walks_many_variables_no_more_often() {
    walks_no_more_often("variables", variables);
}
