//! Review of PR 11194: a slow body dragged by hand over the app's own
//! threads, with a copy of it and a block that the value does not reach, held
//! in every frame to what the document of each run says.
//!
//! Module kind: **driver** — tests of the app driver.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use pncad::document::{
    Dimension, Doc, DocEdit, EvalOptions, Formula, Frame, FreeVar, LoopProgram, Node,
    ProfileProgram, RecipeNodeId, VarDecl, VarId, VarName,
};
use pncad::geom_core::Tol;

use super::Driver;
use crate::generation::Generation;
use crate::props::SlotValue;
use crate::session::SessionOp;
use crate::test_support::{against_in, edited, inserted, len, placed_read, rectangle_loop};

struct Hand {
    driver: Driver,
    high: VarId,
    /// The cut in the world, the copy of the cut, and the block beside them.
    nodes: [RecipeNodeId; 3],
    /// The value of the document of each generation asked for.
    value: BTreeMap<Generation, f64>,
    /// The run that each body drawn was of, in the frame before.
    before: [Option<Generation>; 3],
    now: f64,
    /// Pictures in which some body of an older run than the document's came.
    fills: usize,
    /// The frames in which each was marked, as runs of them.
    marks: [Vec<bool>; 3],
}

impl Hand {
    fn new(sides: u32) -> Self {
        let tol = Tol::witness();
        let doc = Doc::empty_derived("review-11194", tol);
        let edit = DocEdit::DeclareVar {
            name: VarName::from_static("high"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.02)),
        };
        let doc = edited(&doc, edit, tol).0;
        let high = doc.var_named("high").expect("declared");
        let extrude = |doc: &Doc<ProfileProgram>, outline: LoopProgram<Formula>, by: Formula| {
            let profile = Node::Profile(ProfileProgram {
                loops: vec![outline],
                ids: Vec::new(),
                on: None,
            });
            let (doc, profile) = inserted(doc, profile, tol);
            let extrude = Node::Extrude {
                profile: profile.into(),
                distance: by,
                slide: pncad::document::straight(),
            };
            inserted(&doc, extrude, tol)
        };
        let corner = |i| {
            let (y, x) = (std::f64::consts::TAU * f64::from(i) / f64::from(sides)).sin_cos();
            (0.03 * x, 0.03 * y)
        };
        let outline = LoopProgram::polygon((0..sides).map(corner)).expect("finite");
        let (doc, prism) = extrude(&doc, outline, Formula::var(high, Dimension::Length));
        let rod = LoopProgram::circle(0.0, 0.0, 0.01).expect("finite");
        let (doc, rod) = extrude(&doc, rod, len(0.2));
        let at = Frame::translation([0.0, 0.0, -0.05]);
        let opts = EvalOptions::default();
        let (doc, tool) = against_in(&doc, prism.into(), rod.into(), &at, &opts, tol);
        let cut = Node::Subtract {
            from: prism.into(),
            tool: tool.into(),
        };
        let (doc, cut) = inserted(&doc, cut, tol);
        let (doc, shown) = placed_read(&doc, cut.into(), tol);
        let at = Frame::translation([0.0, 0.08, 0.0]);
        let (doc, copy) = against_in(&doc, shown.into(), cut.into(), &at, &opts, tol);
        let (doc, block) = extrude(&doc, rectangle_loop([0.05, 0.0], 0.02, 0.02), len(0.015));
        let (doc, block) = placed_read(&doc, block.into(), tol);
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let prefs = std::env::temp_dir().join(format!("review-11194-{}-{run}", std::process::id()));
        let driver = Driver::start_on(prefs, tol, Some(doc)).expect("starts");
        let mut hand = Self {
            driver,
            high,
            nodes: [shown, copy, block],
            value: BTreeMap::new(),
            before: [None; 3],
            now: 0.02,
            fills: 0,
            marks: Default::default(),
        };
        hand.value.insert(hand.driver.session().generation(), 0.02);
        hand.looks("at rest");
        hand
    }

    /// `op`, after which the document's value is `to`.
    fn does(&mut self, op: SessionOp, to: f64) {
        self.driver.app.perform_batch(vec![op]);
        self.now = to;
        self.value.insert(self.driver.session().generation(), to);
    }

    fn moves(&mut self, to: f64) {
        let var = self.high;
        self.does(SessionOp::PreviewVariableGesture { var, value: to }, to);
    }

    fn types(&mut self, to: f64) {
        let var = self.high;
        let value = SlotValue::Continuous(to);
        self.does(SessionOp::SetVariable { var, value }, to);
    }

    /// One frame of a 60 Hz screen, and what it shows.
    fn frame(&mut self, at: &str) {
        let began = Instant::now();
        self.driver.step(Vec::new());
        self.looks(at);
        std::thread::sleep(Duration::from_micros(16_667).saturating_sub(began.elapsed()));
    }

    /// **Each body is one whole body of one run's document, none goes back to
    /// an older run, and none is newly of a run that the person went back
    /// from.**
    fn looks(&mut self, at: &str) {
        let session = self.driver.session();
        let since = session.forward_from();
        let newest = session.generation();
        let index = self.driver.app.drawn.index().expect("a picture");
        let marked = self.driver.app.drawn.marked().clone();
        for (which, &node) in self.nodes.iter().enumerate() {
            let own: Vec<_> = (index.parts().iter())
                .filter(|p| p.node() == node)
                .map(|p| (index.generation(), p))
                .collect();
            let held = (index.held().iter()).filter(|p| p.node() == node).map(|p| {
                let of = self.driver.app.drawn.last().run_of(node).expect("its run");
                (of, p)
            });
            let bodies: Vec<_> = own.into_iter().chain(held).collect();
            let [(of, body)] = bodies[..] else {
                panic!("{at}: {} bodies of node {which}", bodies.len());
            };
            let heights = body.mesh().positions.iter().map(|p| p.z);
            let high = heights.fold(0.0, f64::max);
            let wants = if which == 2 { 0.015 } else { self.value[&of] };
            assert!((high - wants).abs() < 1e-9, "{at}: {high} is not {wants}");
            if let Some(before) = self.before[which] {
                assert!(of >= before, "{at}: node {which} went back");
                assert!(of == before || of >= since, "{at}: of what was left");
                if of != before && of != newest && which < 2 {
                    self.fills += 1;
                }
            }
            self.before[which] = Some(of);
            self.marks[which].push(marked.contains(&node));
        }
    }

    fn rests(&mut self, at: &str) {
        let from = Instant::now();
        loop {
            self.frame(at);
            let newest = self.driver.session().generation();
            if self.before == [Some(newest); 3] && !self.driver.session().busy() {
                break;
            }
            assert!(from.elapsed() < Duration::from_secs(60), "{at}: never");
        }
        for _ in 0..12 {
            self.frame(at);
            let marked = self.driver.app.drawn.marked();
            assert!(marked.is_empty(), "{at}: {marked:?} of {:?}", self.nodes);
        }
        let index = self.driver.app.drawn.index().expect("a picture");
        assert!(index.held().is_empty(), "{at}: held at rest");
    }
}

/// **A drag, and each way in which it is replaced**, at every distance from
/// its last move: whatever the older runs still finish, the picture comes to
/// the newest document's and stays there.
#[test]
fn review_a_drag_is_replaced_at_every_point_of_its_runs() {
    let mut hand = Hand::new(60);
    let var = hand.high;
    let mut committed = 0.02;
    for round in 0..18_u32 {
        let at = format!("round {round}");
        hand.does(SessionOp::BeginVariableGesture { var }, committed);
        let mut to = committed;
        for step in 0..8 {
            to = 0.021 + 1e-4 * f64::from(round * 10 + step);
            hand.moves(to);
            for _ in 0..=(step % 3) {
                hand.frame(&at);
            }
        }
        for _ in 0..(round * 5 % 17) {
            hand.frame(&at);
        }
        if round % 6 == 0 {
            hand.does(SessionOp::CancelGesture, committed);
        } else {
            hand.does(SessionOp::CommitVariableGesture { var }, to);
            let was = std::mem::replace(&mut committed, to);
            for _ in 0..(round * 3 % 5) {
                hand.frame(&at);
            }
            match round % 6 {
                1 => {
                    hand.does(SessionOp::Undo, was);
                    committed = was;
                }
                2 => {
                    committed = 0.05 + 1e-4 * f64::from(round);
                    hand.types(committed);
                }
                3 => {
                    hand.does(SessionOp::Undo, was);
                    hand.frame(&at);
                    hand.does(SessionOp::Redo, to);
                }
                // Another drag at once.
                4 => continue,
                _ => {}
            }
        }
        hand.rests(&at);
    }
    assert!(hand.fills > 0, "the premise: an older run's body was drawn");
    eprintln!("{} bodies of an older run", hand.fills);
}

/// **In a drag each body shades once and stays so to its end, the copy as the
/// body does.**
#[test]
fn review_no_mark_blinks_in_a_drag_of_a_slow_body() {
    let mut hand = Hand::new(100);
    let var = hand.high;
    hand.does(SessionOp::BeginVariableGesture { var }, 0.02);
    for step in 0..150 {
        hand.moves(0.021 + 1e-4 * f64::from(step));
        hand.frame("the drag");
    }
    let during = hand.fills;
    hand.does(SessionOp::CommitVariableGesture { var }, hand.now);
    hand.rests("released");
    let changes = |marks: &[bool]| marks.windows(2).filter(|w| w[0] != w[1]).count();
    eprintln!("{during} bodies in the drag");
    assert!(during > 0, "the drag draws");
    // The block is not held to this here: on a loaded machine the newest run
    // is seen before it has handed out what is kept, and the block is then
    // marked, as it was before this change.
    eprintln!("the block's mark changes {} times", changes(&hand.marks[2]));
    assert_eq!([0, 1].map(|which| changes(&hand.marks[which])), [2, 2]);
}

/// The same drag, photographed: `REVIEW_PICTURES` names the folder.
#[test]
#[ignore = "pictures, to be looked at"]
fn review_pictures_of_a_drag() {
    let Some(folder) = std::env::var_os("REVIEW_PICTURES") else {
        return;
    };
    let folder = std::path::PathBuf::from(folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let (device, queue) = pollster::block_on(super::picture_device()).expect("a device");
    let mut hand = Hand::new(100);
    let snap = |hand: &Hand, name: &str| {
        let picture = hand.driver.picture(&device, &queue).expect("a picture");
        let [w, h] = picture.size;
        let file = std::fs::File::create(folder.join(name)).expect("a file");
        let mut png = png::Encoder::new(file, w, h);
        png.set_color(png::ColorType::Rgba);
        let mut writer = png.write_header().expect("written");
        writer.write_image_data(&picture.rgba).expect("written");
    };
    hand.driver.click("Zoom to fit", 0).expect("framed");
    snap(&hand, "0-before.png");
    let var = hand.high;
    hand.does(SessionOp::BeginVariableGesture { var }, 0.02);
    for step in 0..90 {
        hand.moves(0.021 + 3e-4 * f64::from(step));
        hand.frame("the drag");
        if step == 45 || step == 89 {
            snap(&hand, &format!("1-drag-{step}.png"));
        }
    }
    hand.does(SessionOp::CommitVariableGesture { var }, hand.now);
    hand.rests("released");
    snap(&hand, "2-after.png");
    hand.does(SessionOp::Undo, 0.02);
    hand.rests("undone");
    snap(&hand, "3-undone.png");
}
