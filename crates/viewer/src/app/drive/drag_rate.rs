//! **How many pictures a drag draws, and how long the last one takes**: a
//! measurement on the clock, run by hand over the threaded seams, in a release
//! build. It asserts nothing about time.
//!
//! Module kind: **driver** — a measurement of the app driver.

#![allow(clippy::expect_used)]

use std::time::{Duration, Instant};

use pncad::document::{
    AuthoredNode, Bodies, Dimension, Doc, DocEdit, EvalOptions, Formula, FreeVar, LoopProgram,
    Node, Operand, ProfileProgram, RecipeNodeId, VarDecl, VarId, VarName,
};
use pncad::geom_core::Tol;

use super::Driver;
use crate::session::SessionOp;
use crate::test_support::{against_in, edited, inserted, len, placed_read, rectangle_loop};

/// One frame of a 60 Hz screen.
const FRAME: Duration = Duration::from_micros(16_667);

/// A document whose bodies read one length variable, dragged from 20 mm.
struct Dragged {
    doc: Doc<ProfileProgram>,
    high: VarId,
    /// The last node, which is drawn.
    last: RecipeNodeId,
}

impl Dragged {
    fn new() -> Self {
        let edit = DocEdit::DeclareVar {
            name: VarName::from_static("high"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.02)),
        };
        let doc = Doc::empty_derived("drag-rate", Tol::witness());
        let doc = edited(&doc, edit, Tol::witness()).0;
        let high = doc.var_named("high").expect("declared");
        Self {
            doc,
            high,
            last: RecipeNodeId::WORLD,
        }
    }

    fn add(&mut self, node: AuthoredNode) -> RecipeNodeId {
        (self.doc, self.last) = inserted(&self.doc, node, Tol::witness());
        self.last
    }

    fn extrude(&mut self, outline: LoopProgram<Formula>, distance: Formula) -> RecipeNodeId {
        let profile = self.add(Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on: None,
        }));
        self.add(Node::Extrude {
            profile: profile.into(),
            distance,
            slide: pncad::document::straight(),
        })
    }

    fn high(&self) -> Formula {
        Formula::var(self.high, Dimension::Length)
    }

    /// `body` in the space of `onto`, `x` and `z` from it.
    fn beside(&mut self, onto: RecipeNodeId, body: RecipeNodeId, x: f64, z: f64) -> RecipeNodeId {
        let at = editor_core::test_support::shift([x, 0.0, z]);
        let opts = EvalOptions::default();
        let tol = Tol::witness();
        (self.doc, self.last) = against_in(&self.doc, onto.into(), body.into(), &at, &opts, tol);
        self.last
    }

    fn in_the_world(&mut self, body: RecipeNodeId) {
        (self.doc, self.last) = placed_read(&self.doc, body.into(), Tol::witness());
    }

    /// `blocks` in the world, each reading the value, and after them a prism
    /// of `sides` that reads it too, bored through.
    fn bored(blocks: u32, sides: u32) -> Self {
        let mut to = Self::new();
        for i in 0..blocks {
            let origin = [0.1 + 0.03 * f64::from(i), 0.0];
            let block = to.extrude(rectangle_loop(origin, 0.02, 0.02), to.high());
            to.in_the_world(block);
        }
        let corner = |i| {
            let (y, x) = (std::f64::consts::TAU * f64::from(i) / f64::from(sides)).sin_cos();
            (0.03 * x, 0.03 * y)
        };
        let prism = LoopProgram::polygon((0..sides).map(corner)).expect("finite");
        let prism = to.extrude(prism, to.high());
        let rod = LoopProgram::circle(0.0, 0.0, 0.01).expect("finite");
        let rod = to.extrude(rod, len(0.1));
        let tool = to.beside(prism, rod, 0.0, -0.05).into();
        let from = prism.into();
        let cut = to.add(Node::Subtract { from, tool });
        to.in_the_world(cut);
        to
    }

    /// `blocks` in a row that touch, each reading the value, in one union.
    fn row(blocks: u32) -> Self {
        let mut to = Self::new();
        let mut members = Vec::new();
        for i in 0..blocks {
            let block = to.extrude(rectangle_loop([0.0, 0.0], 0.02, 0.02), to.high());
            members.push(match members.first() {
                None => block,
                Some(&first) => to.beside(first, block, 0.02 * f64::from(i), 0.0),
            });
        }
        let members = members.into_iter().map(|b| Operand::Node(b).into());
        let members = Bodies::spelled(members.collect());
        let union = to.add(Node::Union { members });
        to.in_the_world(union);
        to
    }

    /// `blocks` in the world, of which the last alone reads the value.
    fn many(blocks: u32) -> Self {
        let mut to = Self::new();
        for i in 0..blocks {
            let origin = [0.03 * f64::from(i % 20), 0.03 * f64::from(i / 20)];
            let high = if i + 1 == blocks {
                to.high()
            } else {
                len(0.02)
            };
            let block = to.extrude(rectangle_loop(origin, 0.02, 0.02), high);
            to.in_the_world(block);
        }
        to
    }

    /// Drags the value by 0.1 mm at every `every`th of `frames`, and says what
    /// was seen. A picture is counted where the body drawn of the last node is
    /// of another run than in the frame before. Answers the milliseconds from
    /// the last move until that body is the last move's own.
    fn drag(self, name: &str, every: u32, frames: u32) -> u128 {
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let prefs = std::env::temp_dir().join(format!("drag-rate-{}-{run}", std::process::id()));
        let (high, last) = (self.high, self.last);
        let mut driver = Driver::start_on(prefs, Tol::witness(), Some(self.doc)).expect("starts");
        let of = |driver: &Driver| driver.app.drawn.last().run_of(last);
        let mut shown = of(&driver);
        assert!(shown.is_some(), "the last node is drawn");
        let begin = SessionOp::BeginVariableGesture { var: high };
        driver.app.perform_batch(vec![begin]);
        let (mut pictures, mut spent, mut moved) = (0, Vec::new(), Instant::now());
        let (mut drawn, mut wait) = (Instant::now(), Duration::ZERO);
        for frame in 0..frames {
            let began = Instant::now();
            if frame % every == 0 {
                let value = 0.02 + 1e-4 * f64::from(frame / every + 1);
                let to = SessionOp::PreviewVariableGesture { var: high, value };
                driver.app.perform_batch(vec![to]);
                moved = Instant::now();
            }
            driver.step(Vec::new());
            spent.push(began.elapsed());
            if of(&driver) != shown {
                (pictures, drawn) = (pictures + 1, Instant::now());
            }
            shown = of(&driver);
            wait = wait.max(drawn.elapsed());
            std::thread::sleep(FRAME.saturating_sub(began.elapsed()));
        }
        let wanted = driver.session().generation();
        while of(&driver) != Some(wanted) {
            driver.step(Vec::new());
            std::thread::sleep(Duration::from_millis(1));
            assert!(moved.elapsed() < Duration::from_secs(60), "never drawn");
        }
        let rest = moved.elapsed().as_millis();
        spent.sort();
        let (median, longest) = (spent[spent.len() / 2], spent[spent.len() - 1]);
        eprintln!(
            "{name}, a move every {every}: {pictures} pictures in {frames} frames, \
             the longest wait {wait:.0?}, the last {rest} ms after its move; a frame {median:.1?}, the longest {longest:.1?}"
        );
        rest
    }
}

/// What a document is called, and how it is made.
type Case = (&'static str, fn() -> Dragged);

/// Three rounds of 2 s for each document, then the time from the last move to
/// its picture over nine drags of 40 frames.
fn measured(cases: &[Case]) {
    for _ in 0..3 {
        for (name, of) in cases {
            for every in [1, 2] {
                of().drag(name, every, 120);
            }
        }
    }
    for (name, of) in cases {
        let mut rests: Vec<_> = (0..9).map(|_| of().drag(name, 1, 40)).collect();
        rests.sort_unstable();
        eprintln!(
            "{name}: the last picture after {} ms of {rests:?}",
            rests[4]
        );
    }
}

#[test]
#[ignore = "a measurement: cargo test --release -p viewer --features app --lib -- \
            --ignored --nocapture --test-threads 1 drag_rate"]
fn bores() {
    measured(&[
        ("bore of 60 sides", || Dragged::bored(0, 60)),
        ("bore of 100 sides", || Dragged::bored(0, 100)),
        ("bore of 400 sides", || Dragged::bored(0, 400)),
    ]);
}

#[test]
#[ignore = "a measurement, as `bores`"]
fn unions() {
    measured(&[
        ("union of 4 blocks", || Dragged::row(4)),
        ("union of 6 blocks", || Dragged::row(6)),
        ("union of 12 blocks", || Dragged::row(12)),
    ]);
}

#[test]
#[ignore = "a measurement, as `bores`"]
fn many_blocks() {
    measured(&[("200 blocks", || Dragged::many(200))]);
}

#[test]
#[ignore = "a measurement, as `bores`"]
fn blocks_beside_a_bore() {
    measured(&[
        ("40 blocks and a bore of 100", || Dragged::bored(40, 100)),
        ("40 blocks and a bore of 400", || Dragged::bored(40, 400)),
    ]);
}
