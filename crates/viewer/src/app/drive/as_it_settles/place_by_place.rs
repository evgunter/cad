//! What the picture of a run that lands part by part shows of each node.
//!
//! Module kind: **driver** — tests of the app driver.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use super::*;
use crate::evalseam::{
    FitRequest, FitService, FitSubject, ThreadCertifier, ThreadChecker, ThreadFitter, ThreadProver,
};
use crate::tools::ToolKind;
use pncad::document::Evaluation;

fn set(node: RecipeNodeId, mm: f64) -> SessionOp {
    SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(mm * 1e-3),
    }
}

/// **A fit asked for a later part of a run is answered for that part**, and
/// not by the one that was being priced when it was asked.
///
/// *Red if* the threaded fitter takes the answer for one part of a run as
/// the answer for the next.
#[test]
fn the_fit_worker_prices_the_part_it_is_asked_for() {
    let tol = Tol::witness();
    let doc = std::sync::Arc::new(rings());
    let never = pncad::document::CancelToken::new();
    let run = pncad::document::evaluate(&doc, None, &never, &Default::default(), tol);
    let run = std::sync::Arc::new(run.expect("nothing stops it"));
    let request = |part| FitRequest {
        of: crate::evalseam::FitKey {
            landing: crate::generation::Landed {
                run: crate::generation::Generation::FIRST,
                part,
            },
            requested: crate::scene::DisplayTolerance::new(FINE).expect("a tolerance"),
        },
        subject: FitSubject::Ungathered {
            doc: std::sync::Arc::clone(&doc),
            evaluation: std::sync::Arc::clone(&run),
        },
        tol,
    };
    let mut fitter = ThreadFitter::spawn().expect("a worker");
    fitter.submit(request(0));
    // The worker takes it.
    std::thread::sleep(Duration::from_millis(2));
    fitter.submit(request(1));
    let mut answered = Vec::new();
    let from = Instant::now();
    while fitter.busy() && from.elapsed() < Duration::from_secs(60) {
        answered.extend(fitter.poll().map(|done| done.of.landing.part));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(!fitter.busy(), "it answered");
    assert_eq!(answered.last(), Some(&1), "{answered:?}");
}

/// Eight rings, and a block after them that is worked out at once.
fn rings_and_a_block() -> Doc<ProfileProgram> {
    use pncad::document::{Formula, LoopProgram, Pose2Def, SketchAxis};
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("rings", tol);
    for ring in 0..8 {
        let major = 0.04 + 0.01 * f64::from(ring);
        let section = Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle(major, 0.0, 0.01)
                    .expect("a circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        });
        let (with, section) = inserted(&doc, section, tol);
        let turn = Formula::turn_over(4).expect("a quarter turn");
        let ring = Node::Revolve {
            profile: section.into(),
            axis: Pose2Def::moved(SketchAxis::X, [len(0.0), len(0.0)], turn).into(),
            angle: crate::test_support::ang(core::f64::consts::TAU),
        };
        let (with, ring) = inserted(&with, ring, tol);
        let body = pncad::document::Operand::Var(with.output(ring, 0).expect("its body"));
        doc = crate::test_support::placed_read(&with, body, tol).0;
    }
    let (doc, block) = block_of(&doc, [0.2, 0.0], [0.02, 0.02, 0.02]);
    let body = pncad::document::Operand::Var(doc.output(block, 0).expect("its body"));
    crate::test_support::placed_read(&doc, body, tol).0
}

/// A run that comes in whole one frame after its first part.
struct InTwo(PacedEvaluator, Option<crate::evalseam::EvalSeen>);

impl crate::evalseam::EvalService for InTwo {
    fn submit(&mut self, request: crate::evalseam::EvalRequest) {
        self.0.submit(request);
    }
    fn cancel(&mut self) {
        self.0.cancel();
    }
    fn poll(&mut self) -> Option<crate::evalseam::EvalSeen> {
        if let Some(whole) = self.1.take() {
            return Some(whole);
        }
        let next = self.0.poll();
        if self.0.stands() {
            self.0.hold(None);
            self.1 = self.0.poll();
        }
        next
    }
    fn busy(&self) -> bool {
        self.1.is_some() || self.0.busy()
    }
}

/// The tolerance `rings_and_a_block` opens at over the app's own fit worker, and
/// whether the ask for it is still open. In `parts`, what is left of the run
/// comes in while the first two rings are being priced.
fn opens_at(parts: bool) -> (f64, bool) {
    let mut bench = Bench::at_rest();
    let doc = rings_and_a_block();
    let last = doc.ids().last().copied();
    let paced = PacedEvaluator::default();
    paced.hold(last.filter(|_| parts));
    let app = &mut bench.driver.app;
    let checker = ThreadChecker::spawn(std::sync::Arc::new(|| {})).expect("a worker");
    app.session = DocSession::new(doc, Tol::witness(), Box::new(InTwo(paced.clone(), None)))
        .with_checker(Box::new(checker))
        .with_door(Box::new(ThreadProver::spawn().expect("a worker")))
        .with_certifier(Box::new(ThreadCertifier::spawn().expect("a worker")));
    app.picks = crate::pickcache::PickCache::new(Box::new(Asked::default()));
    app.fit = Box::new(ThreadFitter::spawn().expect("a worker"));
    app.document_replaced();
    app.delta = crate::scene::DisplayTolerance::new(FINE).expect("a tolerance");
    if parts {
        // Its first part is being priced when the whole comes in.
        while !bench.driver.app.fit.busy() {
            bench.frames(1);
        }
        bench.frames(1);
        let run = bench.driver.session().landed_run().expect("a run");
        assert!(run.is_whole() && bench.driver.app.fit.busy(), "the premise");
    }
    let from = Instant::now();
    while (bench.driver.app.session.busy()
        || bench.driver.app.derived.fit_delta
        || bench.driver.app.fit.busy())
        && from.elapsed() < Duration::from_secs(60)
    {
        bench.frames(1);
    }
    bench.frames(3);
    let app = &bench.driver.app;
    (app.delta.get(), app.derived.fit_from.is_some())
}

/// **A document opens at the tolerance that the whole of it is priced at**,
/// also where the run ends while a part of it is being priced, through the
/// fit worker that the app has.
///
/// *Red if* the price of a part is taken for the whole's.
#[test]
fn a_document_opens_at_the_same_tolerance_over_the_threaded_fitter() {
    let (whole, parts) = (opens_at(false), opens_at(true));
    assert!(whole.0 > FINE, "the premise: {whole:?}");
    assert_eq!(
        whole, parts,
        "(the tolerance, still asked) whole and in parts"
    );
}

/// **The plane of a face held for a cut is drawn on that face**, where the
/// face was picked in a run that a later one replaced before it was whole.
///
/// *Red if* the plane is read in the last whole run, whose face stood
/// elsewhere.
#[test]
fn the_plane_taken_is_the_one_of_the_body_drawn() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    let edits = vec![set(bench.height, 15.0), set(bench.plate, 15.0)];
    bench.driver.app.perform_batch(edits);
    bench.until_held();
    bench.driver.app.tools.open(ToolKind::Split);
    bench.frames(2);
    bench.click_at([0.07, 0.01, 0.015]);
    bench.frames(2);
    let foot = |bench: &Bench| {
        let tool = bench.driver.app.tools.split().expect("open");
        let plane = tool.body_and_plane().taken().expect("a plane");
        let taken = bench.driver.session().plane_taken(&plane);
        taken.map(|taken| (taken.foot.z * 1e6).round() / 1e3)
    };
    assert_eq!(foot(&bench), Some(15.0), "the premise");
    // The block is worked out again, and its last body is 15 mm high.
    bench.paced.hold(Some(bench.height));
    bench
        .driver
        .app
        .perform_batch(vec![set(bench.height, 25.0)]);
    bench.until_held();
    assert!(bench.drawn()[1].contains(&bench.block), "the premise");
    assert_eq!(foot(&bench), Some(15.0), "where the body drawn has it");
}

/// What the picture of `doc` should come to.
struct Whole {
    doc: Doc<ProfileProgram>,
    run: Evaluation<f64>,
    draws: BTreeSet<RecipeNodeId>,
}

type Key = editor_core::eval::ContentKey;

impl Whole {
    fn of(doc: &Doc<ProfileProgram>) -> Self {
        let never = pncad::document::CancelToken::new();
        let run = pncad::document::evaluate(doc, None, &never, &Default::default(), Tol::witness());
        let run = run.expect("nothing stops it");
        let standing = crate::world::RunStanding::of(&run);
        let draws = crate::world::Picture::of(doc, &standing).nodes();
        Self {
            doc: doc.clone(),
            draws: draws.into_iter().collect(),
            run,
        }
    }

    fn key(run: &Evaluation<f64>, node: RecipeNodeId) -> Option<Key> {
        run.stand(node).ok().map(|stand| stand.content_key())
    }

    /// `node`, and all that it takes.
    fn under(&self, node: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
        let mut all = BTreeSet::from([node]);
        let mut next = vec![node];
        while let Some(node) = next.pop() {
            for (taken, _) in crate::world::takes(&self.doc, node) {
                if all.insert(taken) {
                    next.push(taken);
                }
            }
        }
        all
    }
}

struct Watched {
    bench: Bench,
    whole: Whole,
    frame: usize,
    /// When each content of a node stopped being the document's.
    ended: BTreeMap<(RecipeNodeId, Key), usize>,
    /// The nodes that were drawn as the document has them, by their content.
    right: BTreeMap<RecipeNodeId, Key>,
    /// The last frame of a canceled run.
    stopped: usize,
    /// The nodes in whose place something was drawn.
    covered: BTreeSet<RecipeNodeId>,
    /// The nodes marked in the frame before.
    marked: BTreeSet<RecipeNodeId>,
    log: Vec<String>,
    wrong: Vec<String>,
}

impl Watched {
    fn changed(&mut self) {
        let doc = self.bench.driver.session().committed_doc();
        if *doc == self.whole.doc {
            return;
        }
        let next = Whole::of(doc);
        for node in self.whole.doc.ids() {
            if let Some(key) = Whole::key(&self.whole.run, node)
                && Whole::key(&next.run, node) != Some(key)
            {
                self.ended.insert((node, key), self.frame);
            }
        }
        self.right.retain(|&node, key| {
            next.draws.contains(&node) && Whole::key(&next.run, node) == Some(*key)
        });
        self.covered.retain(|node| next.draws.contains(node));
        self.whole = next;
    }

    fn blame(&mut self, what: &str) {
        let at = format!("{what} at frame {}: {:?}", self.frame, self.log);
        self.wrong.push(at);
    }

    fn frame(&mut self) {
        self.bench.frames(1);
        self.frame += 1;
        let app = &self.bench.driver.app;
        let Some(index) = app.drawn.index().cloned() else {
            return;
        };
        let drawn = app.drawn.run().expect("a run");
        let (overtaken, (_, run)) = (drawn.overtaken(), drawn.pair());
        let waiting = app.drawn.waiting();
        let landed = app.session.landed_run().expect("a run");
        let lands = *landed.pair().0 == self.whole.doc && landed.generation() == index.generation();
        // A canceled run leaves what it did not work out to its inputs.
        if !landed.is_whole() && !landed.goes_on() {
            self.stopped = self.frame;
        }
        let stopped = self.frame < self.stopped + 3;
        let own: BTreeSet<_> = index.parts().iter().map(|part| part.node()).collect();
        let held: BTreeSet<_> = index.held().iter().map(|part| part.node()).collect();
        let mut said = Vec::new();
        for part in index.parts() {
            let (node, body) = (part.node(), part.body());
            let Some(key) = Whole::key(run, node) else {
                continue;
            };
            let now = Whole::key(&self.whole.run, node) == Some(key);
            if now && self.whole.draws.contains(&node) {
                self.right.insert(node, key);
                // While only replaced runs are seen, a mark stays: they do
                // not say whether the document's own would leave the body so.
                let stays = overtaken && self.marked.contains(&node);
                if waiting.contains_key(&(node, body)) && !stays {
                    said.push(format!("{node:?} is right and marked"));
                }
            }
            let age = self.ended.get(&(node, key)).map(|at| self.frame - at);
            let plain =
                !waiting.contains_key(&(node, body)) && index.stands_in_for(node, body).is_none();
            // The seam hands an older run out a frame late, and more.
            if !now && plain && lands && age.is_some_and(|age| age > A_GLANCE + 2) {
                said.push(format!("{node:?} is {age:?} frames old and plain"));
            }
        }
        // What was drawn as the document has it stays.
        for node in self.right.keys() {
            if !stopped && !own.contains(node) && !held.contains(node) {
                said.push(format!("{node:?} was right, and is gone"));
            }
        }
        // A place that had something in it is never empty.
        for &node in &self.whole.draws {
            let under = self.whole.under(node);
            if stopped {
                self.covered.remove(&node);
            } else if under.iter().any(|at| own.contains(at) || held.contains(at)) {
                self.covered.insert(node);
            } else if self.covered.contains(&node) {
                said.push(format!("nothing is drawn for {node:?}"));
            }
        }
        self.marked = app.drawn.marked().clone();
        for what in said {
            self.blame(&what);
        }
    }

    fn rests(&mut self) {
        self.bench.paced.hold(None);
        if let Err(unsettled) = self.bench.driver.settle() {
            self.blame(&format!("{unsettled:?}"));
            return;
        }
        self.frame += 2 * A_GLANCE;
        let app = &self.bench.driver.app;
        if app.session.busy() {
            return; // canceled
        }
        let index = app.drawn.index().expect("a picture").clone();
        let key = crate::pickindex::PictureKey::of(
            index.generation(),
            app.delta,
            crate::world::Shown::none(),
        );
        let (doc, run) = (&self.whole.doc, &self.whole.run);
        let fresh = crate::pickindex::PickIndex::build(doc, run, key, Tol::witness());
        let fresh = fresh.expect("builds").scene().expect("a scene");
        let other = fresh.positions() != app.scene.positions();
        let marked = app.scene.flags().iter().any(|flags| flags & FADED != 0);
        if other {
            self.blame("at rest, the picture is not the document's");
        }
        if marked || !index.held().is_empty() {
            self.blame("at rest, something is held or faded");
        }
    }
}

/// **What the picture shows of each node, act after act, is that node's**:
/// something is drawn for each, what was right stays while the document has
/// it so, a body older than a glance is marked while the drag goes on, and
/// at rest the picture is the one built from nothing.
///
/// [`sweep_acts_that_leave_every_node_its_place`] is the larger one.
#[test]
fn acts_leave_every_node_its_place() {
    acts_leave_places(0..2);
}

/// [`acts_leave_every_node_its_place`], over forty more seeds.
#[test]
#[ignore = "a sweep: cargo nextest run -p viewer --features app --ignore-default-filter \
            --run-ignored only -E 'test(sweep_acts_that_leave)'"]
fn sweep_acts_that_leave_every_node_its_place() {
    acts_leave_places(2..42);
}

fn acts_leave_places(seeds: std::ops::Range<u64>) {
    let mut wrong = BTreeMap::<String, (usize, String)>::new();
    let mut acts = 0;
    for seed in seeds {
        for blame in watched(seed, &mut acts) {
            let what = blame.split(" at frame").next().unwrap_or("").to_owned();
            let entry = wrong.entry(what).or_insert((0, blame));
            entry.0 += 1;
        }
    }
    assert!(wrong.is_empty(), "{acts} acts: {wrong:#?}");
}

fn watched(seed: u64, acts: &mut usize) -> Vec<String> {
    let mut drawn = 0x9e37_79b9_7f4a_7c15_u64.wrapping_mul(seed + 1) | 1;
    let mut draw = |below: usize| {
        drawn ^= drawn << 13;
        drawn ^= drawn >> 7;
        drawn ^= drawn << 17;
        usize::try_from(drawn >> 33).expect("31 bits") % below
    };
    let bench = Bench::at_rest();
    if draw(2) == 0 {
        bench.paced.finishes();
    }
    let whole = Whole::of(bench.driver.session().committed_doc());
    let mut at = Watched {
        bench,
        whole,
        frame: 100,
        ended: BTreeMap::new(),
        right: BTreeMap::new(),
        stopped: 0,
        covered: BTreeSet::new(),
        marked: BTreeSet::new(),
        log: vec![format!("seed {seed}")],
        wrong: Vec::new(),
    };
    at.frame();
    let mut mm = 20.0;
    for _ in 0..14 {
        *acts += 1;
        let slow = [
            None,
            Some(at.bench.cut),
            Some(at.bench.plate),
            Some(at.bench.height),
        ][draw(4)];
        let act = draw(8);
        if act != 3 {
            at.bench.paced.hold(slow);
        }
        // How many frames until the next act: often fewer than a glance.
        let frames = [1, 2, 3, 3 * A_GLANCE][draw(4)];
        let names = [
            "drag",
            "block",
            "plate",
            "cancel",
            "undo",
            "redo",
            "delete",
            "cancel+edit",
        ];
        at.log
            .push(format!("{} slow {slow:?} {frames}", names[act]));
        let (height, plate, cut) = (at.bench.height, at.bench.plate, at.bench.cut);
        let steps = if act == 0 { 12 } else { 1 };
        for _ in 0..steps {
            mm += 1.0;
            let ops = match act {
                0 => vec![set(height, mm), set(plate, mm - 5.0)],
                1 => vec![set(height, mm)],
                2 => vec![set(plate, mm - 5.0)],
                3 => vec![SessionOp::CancelEvaluation, SessionOp::CancelEvaluation],
                4 => vec![SessionOp::Undo],
                5 => vec![SessionOp::Redo],
                6 => vec![SessionOp::DeleteNode { node: cut }],
                _ => vec![SessionOp::CancelEvaluation, set(height, mm)],
            };
            at.bench.driver.app.perform_batch(ops);
            at.changed();
            (0..frames).for_each(|_| at.frame());
        }
        if draw(3) == 0 {
            at.log.push("rests".to_owned());
            at.rests();
        }
    }
    at.rests();
    at.wrong
}
