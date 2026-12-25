//! **A drag's runs come to their end while it goes on**: moves that come
//! faster than the steps before the last one take still leave whole runs
//! behind them, a run or two late. Counted in runs and paced by held steps, so
//! no row here reads a clock.

#![cfg(not(target_family = "wasm"))]
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use pncad::document::{
    DocEdit, KeptResults, Node, Operand, ProfileDoc, RecipeNodeId, RunOf, SlotId,
};
use pncad::geom_core::Tol;
use viewer::evalseam::{EvalRequest, EvalSeen, EvalService, ThreadEvaluator, Word};
use viewer::generation::Generation;

use crate::common;

/// Longer than anything here takes.
const LONG: Duration = Duration::from_secs(20);

/// **Holds each operation of one node** from its start until it is let go, by
/// the order in which they started.
#[derive(Default)]
struct Gate {
    /// How many started, and which of them were let go.
    seen: Mutex<(usize, Vec<usize>)>,
    moved: Condvar,
}

impl Gate {
    fn holding(self: &Arc<Self>, at: RecipeNodeId) -> KeptResults<f64> {
        let gate = Arc::clone(self);
        KeptResults::rehearsing(move |id| {
            if id == at {
                let mut seen = gate.seen.lock().expect("a lock");
                let mine = seen.0;
                seen.0 += 1;
                gate.moved.notify_all();
                let held = |seen: &mut (usize, Vec<usize>)| !seen.1.contains(&mine);
                drop(gate.moved.wait_timeout_while(seen, LONG, held));
            }
        })
    }

    fn started(&self, count: usize) {
        let seen = self.seen.lock().expect("a lock");
        let (seen, _) = (self.moved)
            .wait_timeout_while(seen, LONG, |seen| seen.0 < count)
            .expect("a lock");
        assert!(seen.0 >= count, "{} of {count} started", seen.0);
    }

    fn let_go(&self, which: usize) {
        self.seen.lock().expect("a lock").1.push(which);
        self.moved.notify_all();
    }
}

/// A block, bored: the block's extrude, and the cut after it, which alone is
/// drawn.
fn bored(tol: Tol) -> (ProfileDoc, [RecipeNodeId; 2]) {
    let doc = ProfileDoc::empty_derived("a-drag-is-drawn", tol);
    let block = |doc: &ProfileDoc, side, depth| {
        let (doc, profile) = common::inserted(doc, common::square(side), tol);
        let extrude = Node::Extrude {
            profile: profile.into(),
            distance: common::len(depth),
            slide: pncad::document::straight(),
        };
        common::inserted(&doc, extrude, tol)
    };
    let (doc, slow) = block(&doc, 0.02, 0.01);
    let (doc, tool) = block(&doc, 0.01, 0.05);
    let (doc, room) = common::inserted(&doc, Node::Space, tol);
    let room = doc.output(room, 0).expect("its space");
    let stood = |doc: &ProfileDoc, body: RecipeNodeId| {
        let body = pncad::document::BodyRead::plain(Operand::from(body));
        let stand = pncad::document::stand().bundle();
        common::inserted(doc, Node::place(body, Operand::Var(room), stand), tol)
    };
    let (doc, block) = stood(&doc, slow);
    let (doc, tool) = stood(&doc, tool);
    let cut = Node::Subtract {
        from: block.into(),
        tool: tool.into(),
    };
    let (doc, cut) = common::inserted(&doc, cut, tol);
    (doc, [slow, cut])
}

/// The next last word of a run that worked something out, waited for.
fn ends(seam: &mut ThreadEvaluator) -> EvalSeen {
    let over = std::time::Instant::now() + LONG;
    while std::time::Instant::now() < over {
        match seam.poll() {
            Some(seen) if seen.is_last() => return seen,
            _ => std::thread::sleep(Duration::from_millis(1)),
        }
    }
    panic!("no run ended")
}

/// Which of the two steps is the slow one.
#[derive(Clone, Copy)]
enum Slow {
    First,
    Last,
}

/// Drags the block's depth, `fast` moves to each slow step that ends, and
/// answers which run each end was of and whether it was whole.
fn dragged(of: RunOf, step: Slow, fast: usize) -> Vec<(usize, bool)> {
    let tol = Tol::witness();
    let mut seam = ThreadEvaluator::new();
    let gate = Arc::new(Gate::default());
    let (doc, [slow, cut]) = bored(tol);
    let kept = gate.holding(match step {
        Slow::First => slow,
        Slow::Last => cut,
    });
    let (mut generation, mut asked) = (Generation::FIRST, Vec::new());
    let mut ended = Vec::new();
    for _ in 0..4 {
        for _ in 0..fast {
            let depth = 0.011 + 1e-4 * asked.len() as f64;
            let edit = DocEdit::SetParam {
                node: slow,
                slot: SlotId::Distance,
                value: common::len(depth).into(),
                fresh: Vec::new(),
            };
            seam.submit(EvalRequest {
                generation,
                doc: Arc::new(common::edited(&doc, edit, tol).0),
                tol,
                resolver: None,
                kept: (kept.clone(), of),
            });
            asked.push(generation);
            generation = generation.next();
            // One that is given up before it begins never starts, so with one
            // move to a step each is waited for: the ends are then of the
            // runs in order. With more, a later one may wait for a place.
            let all = asked.len();
            gate.started(if fast == 1 { all } else { all.min(2) });
        }
        if asked.len() < 2 {
            continue;
        }
        gate.let_go(ended.len());
        let seen = ends(&mut seam);
        let whole = matches!(seen.word, Word::Last(Ok(_)));
        let run = asked.iter().position(|&at| at == seen.generation);
        ended.push((run.expect("a run asked for"), whole));
    }
    for which in ended.len()..64 {
        gate.let_go(which);
    }
    while seam.busy() {
        let seen = ends(&mut seam);
        if seen.generation == *asked.last().expect("a move") {
            assert!(matches!(seen.word, Word::Last(Ok(_))), "the last move");
            assert!(!seam.busy(), "nothing comes after it");
        }
    }
    ended
}

/// **A drag is drawn while it goes on**, however many moves come in the time
/// that a step before the last one takes.
///
/// Red if every run that a move replaces is given up: the cut is then never
/// begun, and each end is of a run that has no picture.
#[test]
fn a_drags_runs_come_to_their_end_while_it_goes_on() {
    for fast in [1, 3] {
        let ended = dragged(RunOf::Preview, Slow::First, fast);
        let whole: Vec<usize> = (ended.iter().filter(|(_, whole)| *whole))
            .map(|&(run, _)| run)
            .collect();
        assert!(
            whole.len() >= ended.len() / 2,
            "{fast} to a step: {ended:?}"
        );
        assert!(whole.is_sorted(), "{fast} to a step: {ended:?}");
    }
}

/// **An edit gives up every run before it**: nobody waits for those. Red if
/// what holds for a drag's moves holds for committed states.
#[test]
fn an_edits_run_leaves_none_before_it_to_go_on() {
    for (_, whole) in dragged(RunOf::Committed, Slow::First, 1) {
        assert!(!whole);
    }
}

/// **A run that is in its last step ends whole**, whoever gave it up: a drag
/// of a document with nothing after its slow step is drawn by this alone.
#[test]
fn a_run_given_up_in_its_last_step_ends_whole() {
    for of in [RunOf::Preview, RunOf::Committed] {
        let ended = dragged(of, Slow::Last, 1);
        assert!(ended.iter().all(|&(_, whole)| whole), "{of:?}: {ended:?}");
    }
}

/// Moves the block's depth by the `at`th step of a drag.
fn moved(
    seam: &mut ThreadEvaluator,
    (doc, slow): (&ProfileDoc, RecipeNodeId),
    generation: Generation,
    at: u32,
    kept: &KeptResults<f64>,
) {
    let tol = Tol::witness();
    let edit = DocEdit::SetParam {
        node: slow,
        slot: SlotId::Distance,
        value: common::len(0.011 + 1e-4 * f64::from(at)).into(),
        fresh: Vec::new(),
    };
    seam.submit(EvalRequest {
        generation,
        doc: Arc::new(common::edited(doc, edit, tol).0),
        tol,
        resolver: None,
        kept: (kept.clone(), RunOf::Preview),
    });
}

/// Review of PR 11194. **A run that was canceled is not the one that goes
/// on**: it ends in no body, so while its step lasts a drag would draw
/// nothing. *Red if* the canceled run takes the older run's place.
#[test]
fn review_a_canceled_run_is_not_the_one_that_goes_on() {
    let (doc, [slow, _]) = bored(Tol::witness());
    let gate = Arc::new(Gate::default());
    let kept = gate.holding(slow);
    let mut seam = ThreadEvaluator::new();
    let first = Generation::FIRST;
    let (second, third) = (first.next(), first.next().next());
    moved(&mut seam, (&doc, slow), first, 0, &kept);
    gate.started(1);
    seam.cancel();
    moved(&mut seam, (&doc, slow), second, 1, &kept);
    gate.started(2);
    moved(&mut seam, (&doc, slow), third, 2, &kept);
    gate.let_go(1);
    let seen = ends(&mut seam);
    let whole = matches!(seen.word, Word::Last(Ok(_)));
    (0..64).for_each(|which| gate.let_go(which));
    assert_eq!(seen.generation, second, "the premise");
    assert!(whole, "the oldest that nobody stopped goes on");
}

/// Review of PR 11194. **However long a drag, few runs are there at once.**
/// It counts this process's threads, so it is run alone.
#[test]
#[cfg(target_os = "linux")]
#[ignore = "counts the threads of the process: run it alone"]
fn review_a_long_drag_leaves_few_runs() {
    let (doc, [slow, _]) = bored(Tol::witness());
    let gate = Arc::new(Gate::default());
    let kept = gate.holding(slow);
    let mut seam = ThreadEvaluator::new();
    let mut generation = Generation::FIRST;
    let runs = || {
        let tasks = std::fs::read_dir("/proc/self/task").expect("tasks");
        let name = |task: std::io::Result<std::fs::DirEntry>| {
            std::fs::read_to_string(task.ok()?.path().join("comm")).ok()
        };
        (tasks.filter_map(name))
            .filter(|name| name.trim() == "viewer-eval")
            .count()
    };
    let mut most = 0;
    for at in 0..60 {
        moved(&mut seam, (&doc, slow), generation, at, &kept);
        generation = generation.next();
        std::thread::sleep(Duration::from_millis(20));
        while seam.poll().is_some() {}
        most = most.max(runs());
    }
    (0..64).for_each(|which| gate.let_go(which));
    while seam.busy() {
        let _ = seam.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    drop(seam);
    std::thread::sleep(Duration::from_millis(50));
    // The threads that work the steps out are named as the first that asked
    // for them, and stay.
    let stay = runs();
    assert!(most <= stay + 3, "{most}, of which {stay} are no runs");
}

/// Review of PR 11194. **The threads hand out the newest run's state first,
/// and the older run's last word beside it**, as the paced service of the
/// app's rows does. *Red if* the older one comes first, or not beside.
#[test]
fn review_the_newest_state_comes_first_and_the_older_word_beside_it() {
    let (doc, [slow, _]) = bored(Tol::witness());
    let gate = Arc::new(Gate::default());
    let kept = gate.holding(slow);
    let mut seam = ThreadEvaluator::new();
    let first = Generation::FIRST;
    moved(&mut seam, (&doc, slow), first, 0, &kept);
    gate.started(1);
    moved(&mut seam, (&doc, slow), first.next(), 1, &kept);
    gate.started(2);
    gate.let_go(0);
    // Long enough for the older one to end. Where it has not, the row says
    // nothing.
    std::thread::sleep(Duration::from_millis(500));
    let newest = seam.poll().expect("a state");
    let older = seam.beside();
    (0..64).for_each(|which| gate.let_go(which));
    assert_eq!(newest.generation, first.next());
    assert!(!newest.is_last());
    assert!(older.is_some_and(|older| older.generation == first && older.is_last()));
}

/// Review of PR 11194. **The older run is given up once the newest has
/// ended.** *Red if* it goes on through its other steps, for nobody.
#[test]
fn review_the_older_run_is_given_up_when_the_newest_ends() {
    let (doc, [slow, _]) = bored(Tol::witness());
    let gate = Arc::new(Gate::default());
    let kept = gate.holding(slow);
    let mut seam = ThreadEvaluator::new();
    let first = Generation::FIRST;
    moved(&mut seam, (&doc, slow), first, 0, &kept);
    gate.started(1);
    moved(&mut seam, (&doc, slow), first.next(), 1, &kept);
    gate.started(2);
    gate.let_go(1);
    let seen = ends(&mut seam);
    assert_eq!(seen.generation, first.next(), "the premise");
    // Another drag's move, which finds the first run in its step still.
    moved(&mut seam, (&doc, slow), first.next().next(), 2, &kept);
    gate.started(3);
    gate.let_go(0);
    let seen = ends(&mut seam);
    (0..64).for_each(|which| gate.let_go(which));
    assert_eq!(seen.generation, first, "the premise");
    assert!(matches!(seen.word, Word::Last(Err(_))), "it was given up");
}
