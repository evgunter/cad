//! Every frame of drawn sequences of acts, held to what the picture owes.
//!
//! Module kind: **driver** — tests of the app driver.
use super::*;
use pncad::document::Evaluation;

crate::vocab::vocabulary! {
    /// What a person does.
    #[derive(Clone, Copy, Debug)]
    enum Act {
        /// The next step of a drag of the block's and the plate's heights.
        Drag,
        /// The block's alone.
        Beside,
        /// A shell of the cut.
        Create,
        /// The cut goes.
        Delete,
        Undo,
        Redo,
        Cancel,
        /// The document is saved, and opened again.
        Open,
    }

    /// Every act.
    const ALL;
}

/// A document as it stands, worked out whole.
struct Truth {
    doc: Doc<ProfileProgram>,
    run: Evaluation<f64>,
}

impl Truth {
    fn of(doc: &Doc<ProfileProgram>) -> Self {
        let tol = Tol::witness();
        let never = pncad::document::CancelToken::new();
        let run = pncad::document::evaluate(doc, None, &never, &Default::default(), tol);
        Self {
            doc: doc.clone(),
            run: run.expect("nothing stops it"),
        }
    }

    /// Whether `run` has of `node` what the document has.
    fn agrees(&self, run: &Evaluation<f64>, node: RecipeNodeId) -> bool {
        let key = |run: &Evaluation<f64>| run.stand(node).ok().map(|stand| stand.content_key());
        self.doc.node(node).is_some() && key(run).is_some() && key(run) == key(&self.run)
    }
}

/// The bench, and what was done to it.
struct Acted {
    bench: Bench,
    truth: Truth,
    /// The frames since the document changed.
    since: usize,
    /// Whether a body of the open document was drawn yet: until the first is
    /// worked out there is none to draw.
    pictured: bool,
    heights: [f64; 2],
    /// Where it is saved and opened from.
    folder: std::path::PathBuf,
    log: Vec<String>,
}

impl Acted {
    fn act(&mut self, act: Act) {
        let bench = &mut self.bench;
        let set = |node, mm: f64| SessionOp::SetSlot {
            node,
            slot: SlotId::Distance,
            value: crate::props::SlotValue::Continuous(mm * 1e-3),
        };
        let (plate, height) = (bench.plate, bench.height);
        match act {
            Act::Drag | Act::Beside => {
                self.heights[0] += 1.0;
                let mut ops = vec![set(height, self.heights[0])];
                if matches!(act, Act::Drag) {
                    self.heights[1] += 1.0;
                    ops.push(set(plate, self.heights[1]));
                }
                bench.driver.app.perform_batch(ops);
            }
            Act::Create => {
                let shell = SessionOp::AddShell {
                    target: bench.cut,
                    thickness: len(0.001),
                    open: Vec::new(),
                };
                bench.driver.app.perform_batch(vec![shell]);
            }
            Act::Delete => {
                let node = bench.cut;
                (bench.driver.app).perform_batch(vec![SessionOp::DeleteNode { node }]);
            }
            Act::Undo => bench.driver.app.perform_batch(vec![SessionOp::Undo]),
            Act::Redo => bench.driver.app.perform_batch(vec![SessionOp::Redo]),
            Act::Cancel => (bench.driver.app).perform_batch(vec![SessionOp::CancelEvaluation]),
            Act::Open => {
                self.pictured = false;
                let path = self.folder.join("acted.pncad");
                (bench.driver.app)
                    .perform_batch(vec![SessionOp::Save(path.clone()), SessionOp::Open(path)]);
            }
        }
        let doc = bench.driver.session().committed_doc();
        if *doc != self.truth.doc || matches!(act, Act::Open) {
            self.truth = Truth::of(doc);
            self.since = 0;
        }
    }

    /// One frame, and what it owes: what is drawn plain is of the document as
    /// it stands, or was within a glance; what is not says so.
    fn frame(&mut self) {
        self.bench.frames(1);
        let app = &self.bench.driver.app;
        let Some(index) = app.drawn.index() else {
            return;
        };
        let at = || format!("{:#?}, frame {}", self.log, self.since);
        let (run, waiting) = (app.drawn.run().expect("its run"), app.drawn.waiting());
        let (_, evaluation) = run.pair();
        let place = |part: &pncad::select::NodePick| (part.node(), part.body());
        // The frame that a glance ends in is on either side of it.
        if self.since > A_GLANCE {
            for part in index.parts() {
                let (node, body) = place(part);
                let said = waiting.contains_key(&(node, body))
                    || index.stands_in_for(node, body).is_some();
                assert!(
                    said || self.truth.agrees(evaluation, node),
                    "a body of an older document is drawn plain: {node:?}, {}",
                    at()
                );
            }
            for part in index.held() {
                assert!(
                    waiting.contains_key(&place(part)),
                    "a held body is drawn plain: {:?}, {}",
                    part.node(),
                    at()
                );
            }
        }
        // Nothing is waited for of a node that is deleted.
        let waits = (waiting.values()).any(|waited| self.truth.doc.node(waited.node()).is_some());
        let faded = (self.bench.shades().iter()).any(|flags| flags & FADED != 0);
        // The inputs of what a stopped run did not get to wear the shade too:
        // nothing is waited for there, and nothing refused.
        let stopped = index.parts().iter().any(|part| {
            let (node, body) = place(part);
            (index.stands_in_for(node, body)).is_some_and(|place| {
                let mut readers = place.readers.iter();
                readers.all(|&at| crate::world::is_owed(evaluation, at))
            })
        });
        assert_eq!(faded, stopped || !waiting.is_empty(), "the shade: {}", at());
        assert!(
            !waits || self.bench.says("worked out"),
            "nothing says what is waited for: {}",
            at()
        );
        let blank = self.bench.driver.scene().positions().is_empty();
        assert!(!(blank && self.pictured), "a blank picture: {}", at());
        self.pictured |= !blank;
        self.since += 1;
    }

    /// Nothing runs, and nothing waits.
    fn rests(&mut self) {
        self.bench.paced.hold(None);
        let settled = self.bench.driver.settle();
        let at = format!("{:#?}", self.log);
        settled.unwrap_or_else(|unsettled| panic!("{unsettled:?}: {at}"));
        let app = &self.bench.driver.app;
        assert!(!app.session.checking(), "{at}");
        assert!(app.drawn.marked().is_empty(), "{at}");
        assert!(app.drawn.waiting().is_empty(), "{at}");
        let index = app.drawn.index().expect("a picture");
        assert!(index.held().is_empty(), "{at}");
        for said in ["being worked out", "to be worked out", "pending"] {
            assert!(!self.bench.says(said), "{said}: {at}");
        }
    }
}

/// **Whatever is done, with quick operations and with slow ones, every frame
/// is true of the document as it stands, or says what of it is not, and once
/// nothing runs nothing waits.**
///
/// It draws two short streams of acts; [`sweep_every_frame_of_drawn_acts`]
/// is the larger one.
///
/// *Red if* some sequence of acts leaves a body of an older document plain,
/// a blank picture, a shade with no words, or a wait that nothing ends.
#[test]
fn every_frame_of_drawn_acts_says_what_is_not_up_to_date() {
    acts_drawn_from(0, 4);
    // One that cancels a run in the middle of an operation.
    acts_drawn_from(1, 1);
}

/// [`every_frame_of_drawn_acts_says_what_is_not_up_to_date`], over ten
/// sequences for each of twelve seeds.
#[test]
#[ignore = "a sweep of some twelve minutes: cargo nextest run -p viewer --features app \
            --ignore-default-filter --run-ignored only -E 'test(sweep_every_frame)'"]
fn sweep_every_frame_of_drawn_acts() {
    (1..=12).for_each(|seed| acts_drawn_from(seed, 10));
}

/// Holds every frame of `sequences` sequences of acts, drawn from `seed`, to
/// what the picture owes.
fn acts_drawn_from(seed: u64, sequences: usize) {
    let mut drawn = 0x2545_f491_4f6c_dd1d_u64 ^ (seed << 20);
    let mut draw = |below: usize| {
        drawn ^= drawn << 13;
        drawn ^= drawn >> 7;
        drawn ^= drawn << 17;
        usize::try_from(drawn >> 33).expect("31 bits") % below
    };
    for sequence in 0..sequences {
        let bench = Bench::at_rest();
        bench.paced.finishes();
        let truth = Truth::of(bench.driver.session().committed_doc());
        let folder = std::env::temp_dir().join(format!("acted-{}-{sequence}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let mut acted = Acted {
            folder: folder.clone(),
            bench,
            truth,
            since: 2 * A_GLANCE,
            pictured: true,
            heights: [20.0, 10.0],
            log: vec![format!("seed {seed}, sequence {sequence}")],
        };
        for _ in 0..6 {
            let act = Act::ALL[draw(Act::ALL.len())];
            let slow = [
                None,
                Some(acted.bench.cut),
                Some(acted.bench.plate),
                Some(acted.bench.height),
            ][draw(4)];
            let frames = 1 + draw(2 * A_GLANCE);
            (acted.log).push(format!("{act:?}, slow {slow:?}, {frames} frames"));
            // A run stops where it has got to, never before that.
            if !matches!(act, Act::Cancel) {
                acted.bench.paced.hold(slow);
            }
            acted.act(act);
            (0..frames).for_each(|_| acted.frame());
            if draw(4) == 0 {
                acted.log.push("at rest".to_owned());
                acted.rests();
            }
        }
        acted.rests();
        std::fs::remove_dir_all(folder).expect("its own folder");
    }
}
