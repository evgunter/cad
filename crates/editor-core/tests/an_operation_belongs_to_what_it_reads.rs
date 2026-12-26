//! **An operation belongs to what it reads, and not to the run that began
//! it** ([`KeptResults`]): a run that begins while an earlier one of its
//! document still goes takes what that one made, waits for what it is
//! making, and starts none of it again.
//!
//! What is counted is how often an operation starts, and never a time: a
//! node is held back in its operation until the row lets it go.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::blocks::block;
use crate::fixture::{self, on_pool};
use editor_core::{
    Bodies, CancelToken, DocEdit, DocRef, EvalOptions, Evaluation, Halted, KeptResults, Mispaired,
    Node, Owed, PartResolver, PriorRefusal, ProfileDoc, RecipeNodeId, Rehearsal, ResolveFailure,
    ResolveFault, RunOf, RunWatch, SlotId, Underway, evaluate_kept,
};
use geom_core::Tol;

type Ran = Result<Evaluation<f64>, Underway<f64>>;

/// Past this a row that waits fails.
const LONG: Duration = Duration::from_secs(60);

/// `slow`, a block, its copy in the world and a `⊔` over that; `beside`,
/// another block.
struct Doc {
    doc: ProfileDoc,
    slow: RecipeNodeId,
    copy: RecipeNodeId,
    over: RecipeNodeId,
    beside: RecipeNodeId,
}

fn doc() -> Doc {
    let doc = ProfileDoc::empty_derived("an-operation-belongs", Tol::witness());
    let (doc, slow) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, copy) = fixture::insert(doc, fixture::stood(slow));
    let joins = Node::Assemble {
        members: Bodies::spelled(vec![copy.into()]),
    };
    let (doc, over) = fixture::insert(doc, joins);
    let (doc, beside) = block(doc, (3.0, 4.0), (0.0, 1.0), 0.5);
    Doc {
        doc,
        slow,
        copy,
        over,
        beside,
    }
}

fn deep(doc: &ProfileDoc, node: RecipeNodeId, depth: f64) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node,
        slot: SlotId::Distance,
        value: fixture::len(depth).into(),
        fresh: Vec::new(),
    };
    doc.apply(&edit, Tol::witness()).expect("a depth").doc
}

/// How often each node's operation started, over every run, those of `slow`
/// held until let go one by one.
struct Starts {
    counts: Arc<Mutex<BTreeMap<RecipeNodeId, usize>>>,
    /// Hears of each start of the held node.
    began: Receiver<()>,
    let_go: Sender<()>,
    opts: EvalOptions,
}

impl Starts {
    fn holding(slow: RecipeNodeId) -> Self {
        let counts = Arc::new(Mutex::new(BTreeMap::new()));
        let (begins, began) = channel();
        let (let_go, go) = channel();
        let (begins, go) = (Mutex::new(begins), Mutex::new(go));
        let counting = Arc::clone(&counts);
        let before = Arc::new(move |id| {
            *counting.lock().unwrap().entry(id).or_insert(0) += 1;
            if id == slow {
                begins.lock().unwrap().send(()).unwrap();
                go.lock().unwrap().recv_timeout(LONG).expect("let go");
            }
        });
        let opts = EvalOptions {
            parallel: true,
            rehearsal: Some(Rehearsal {
                draw: None,
                before: Some(before),
            }),
            ..EvalOptions::default()
        };
        Self {
            counts,
            began,
            let_go,
            opts,
        }
    }

    fn of(&self, id: RecipeNodeId) -> usize {
        self.counts.lock().unwrap().get(&id).copied().unwrap_or(0)
    }
}

fn run(
    doc: &ProfileDoc,
    (kept, of): (&KeptResults<f64>, RunOf),
    cancel: &CancelToken,
    opts: &EvalOptions,
    seen: &(dyn Fn(&Underway<f64>) + Sync),
) -> Ran {
    on_pool(2, || {
        let watch = RunWatch::telling(seen);
        evaluate_kept(doc, (kept, of), cancel, opts, &watch, Tol::witness())
    })
}

/// `doc` run alone, to its end.
fn whole(doc: &ProfileDoc, kept: &KeptResults<f64>, of: RunOf) -> Evaluation<f64> {
    let opts = EvalOptions::default();
    run(doc, (kept, of), &CancelToken::new(), &opts, &|_| ()).expect("it finishes")
}

/// **An edit beside an operation does not start it again.** With one block
/// held in its operation, another is made deeper: the first run is canceled
/// and the next begun at once. The next settles everything beside the held
/// block, says that the block is being worked out, and finishes on the
/// result that the first run's operation makes. Red (two starts) if a run
/// starts what another is making.
#[test]
fn an_edit_beside_an_operation_does_not_start_it_again() {
    let Doc {
        doc,
        slow,
        copy,
        over,
        beside,
    } = doc();
    let edited = deep(&doc, beside, 0.75);
    let starts = Starts::holding(slow);
    let kept = KeptResults::default();
    let cancel = CancelToken::new();
    let settled_beside = Mutex::new(false);
    let seen = |run: &Underway<f64>| {
        let mut done = settled_beside.lock().unwrap();
        if !*done && run.owed(beside).is_none() && run.owed(slow) == Some(Owed::Running) {
            assert_eq!(run.owed(copy), Some(Owed::Waiting { on: slow }));
            *done = true;
            starts.let_go.send(()).unwrap();
        }
    };
    let seen = Mutex::new(seen);
    std::thread::scope(|scope| {
        let first = scope.spawn(|| {
            let of = (&kept, RunOf::Committed);
            run(&doc, of, &cancel, &starts.opts, &|_| ())
        });
        starts.began.recv_timeout(LONG).unwrap();
        cancel.give_up();
        let next = run(
            &edited,
            (&kept, RunOf::Committed),
            &CancelToken::new(),
            &starts.opts,
            &|run| seen.lock().unwrap()(run),
        )
        .expect("it finishes");
        assert!(next.stands().all(|(_, stand)| stand.is_ok()));
        // It takes what the next one made meanwhile, so it may end whole.
        let finished = match first.join().unwrap() {
            Ok(first) => first.stand(slow).is_ok(),
            Err(first) => first.stand(slow).is_ok(),
        };
        assert!(finished, "what ran, finished");
    });
    let started = [slow, copy, over].map(|id| starts.of(id));
    assert_eq!(started, [1, 1, 1]);
}

/// **Ten edits to what an operation reads start it three times**: the first,
/// the second beside it, and the last. Red (ten starts) if each run starts
/// its own, and (it never ends) if the newest waits for one that nobody
/// wants.
#[test]
fn ten_edits_to_what_an_operation_reads_start_it_three_times() {
    let Doc { doc, slow, .. } = doc();
    let starts = Starts::holding(slow);
    let kept = KeptResults::default();
    std::thread::scope(|scope| {
        let mut runs = Vec::new();
        for edit in 0..10u8 {
            let doc = deep(&doc, slow, 0.5 + 0.0625 * f64::from(edit));
            let cancel = CancelToken::new();
            let (stop, opts, kept) = (cancel.clone(), &starts.opts, &kept);
            let (waits, waiting) = channel();
            let waits = Mutex::new(waits);
            let run = scope.spawn(move || {
                let seen = |run: &Underway<f64>| {
                    if run.owed(slow) == Some(Owed::Queued) {
                        let _ = waits.lock().unwrap().send(());
                    }
                };
                run(&doc, (kept, RunOf::Preview), &stop, opts, &seen)
            });
            if edit < 2 {
                starts.began.recv_timeout(LONG).unwrap();
            } else {
                waiting.recv_timeout(LONG).unwrap();
            }
            if edit < 9 {
                cancel.give_up();
            }
            // One that waited ends at its cancel, with both still held.
            if (2..9).contains(&edit) {
                run.join().unwrap().expect_err("it was canceled");
            } else {
                runs.push(run);
            }
        }
        assert_eq!(starts.of(slow), 2);
        starts.let_go.send(()).unwrap();
        // One of the two has ended, and the last starts beside the other.
        starts.began.recv_timeout(LONG).unwrap();
        for _ in 0..2 {
            starts.let_go.send(()).unwrap();
        }
        let last = runs.pop().unwrap().join().unwrap();
        assert!(last.expect("the last was not canceled").stand(slow).is_ok());
        for run in runs {
            assert!(
                run.join()
                    .unwrap()
                    .expect_err("canceled")
                    .stand(slow)
                    .is_ok()
            );
        }
    });
    assert_eq!(starts.of(slow), 3);
}

/// A store that holds one part, a block, and the part.
fn a_part(tol: Tol) -> (fixture::resolver::PartStore, DocRef) {
    let part = ProfileDoc::empty_derived("a-held-part", tol);
    let (part, product) = block(part, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (part, product) = fixture::insert(part, fixture::stood(product));
    let set = DocEdit::SetProduct {
        product: Some(product.into()),
    };
    let part = part.apply(&set, tol).expect("a product").doc;
    let mut parts = fixture::resolver::PartStore::default();
    let part = parts.insert(part, tol);
    (parts, part)
}

/// Finds no part, and says why.
#[derive(Debug)]
struct Lacks(ResolveFault);

impl PartResolver for Lacks {
    fn resolve(&self, _: &DocRef, _: Tol) -> Result<ProfileDoc, ResolveFailure> {
        Err(ResolveFailure {
            fault: self.0,
            message: String::new().into(),
        })
    }
}

/// **A part inside a part that was not found is looked for again**, whether
/// the part around it stands without it or its product is that part's: its
/// build is served to no other run, over kept results or over a prior, and
/// once both are found it is served as any. Red if the build that lacks one
/// is kept, or (it panics) if what it was charged without the one below is.
#[test]
fn a_part_that_lacks_a_part_is_built_again() {
    lacks_a_part(true);
    lacks_a_part(false);
}

/// The row above, where the outer part `stands` without the inner.
fn lacks_a_part(stands: bool) {
    let tol = Tol::witness();
    let (mut parts, inner) = a_part(tol);
    let outer = ProfileDoc::empty_derived("a-part-that-lacks-one", tol);
    let (outer, solid) = block(outer, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (outer, inside) = fixture::insert(outer, fixture::mated_instance(inner));
    let (outer, product) = fixture::insert(outer, fixture::stood(solid));
    let set = DocEdit::SetProduct {
        product: Some(if stands { product } else { inside }.into()),
    };
    let outer = outer.apply(&set, tol).expect("a product").doc;
    let mut lacking = fixture::resolver::PartStore::default();
    lacking.insert(outer.clone(), tol);
    let outer = parts.insert(outer, tol);
    let host = ProfileDoc::empty_derived("a-lacking-parts-host", tol);
    let (host, instance) = fixture::insert(host, fixture::mated_instance(outer));
    let resolvers: [Arc<dyn PartResolver>; 2] = [Arc::new(lacking), Arc::new(parts)];
    let built = |evaluate: &mut dyn FnMut(&EvalOptions) -> (usize, bool)| {
        [0, 0, 1, 1].map(|found: usize| {
            let resolver = Some(Arc::clone(&resolvers[found]));
            let (built, there) = evaluate(&EvalOptions {
                resolver,
                ..EvalOptions::default()
            });
            assert_eq!(there, stands || found == 1);
            built
        })
    };
    let (kept, cancel) = (KeptResults::default(), CancelToken::new());
    let over_kept = built(&mut |opts| {
        let of = (&kept, RunOf::Committed);
        let ran = run(&host, of, &cancel, opts, &|_| ()).expect("it finishes");
        (ran.part_evaluations, ran.stand(instance).is_ok())
    });
    let mut prior: Option<Evaluation<f64>> = None;
    let over_a_prior = built(&mut |opts| {
        let before = prior.as_ref().map(|prior| prior as _);
        let ran = editor_core::evaluate(&host, before, &cancel, opts, tol).expect("it finishes");
        let built = (ran.part_evaluations, ran.stand(instance).is_ok());
        prior = Some(ran);
        built
    });
    assert_eq!([over_kept, over_a_prior], [[1, 1, 2, 0]; 2]);
}

/// **A part that was not found is looked for again**: why it was not is the
/// word of the run's resolver, and of no key, so each run says its own
/// resolver's. Red if the instance's refusal is kept.
#[test]
fn a_part_that_was_not_found_is_looked_for_again() {
    let tol = Tol::witness();
    let (parts, part) = a_part(tol);
    let host = ProfileDoc::empty_derived("a-part-found-later", tol);
    let (host, instance) = fixture::insert(host, fixture::mated_instance(part));
    let kept = KeptResults::default();
    let run = |resolver: Arc<dyn PartResolver>| {
        let opts = EvalOptions {
            resolver: Some(resolver),
            ..EvalOptions::default()
        };
        let of = (&kept, RunOf::Committed);
        run(&host, of, &CancelToken::new(), &opts, &|_| ()).expect("it finishes")
    };
    for fault in [ResolveFault::Unresolved, ResolveFault::NotHeld] {
        let lacks = run(Arc::new(Lacks(fault)));
        let said = format!("{:?}", lacks.node_error(instance).expect("no part"));
        assert!(said.contains(&format!("{fault:?}")), "{said}");
    }
    assert!(run(Arc::new(parts)).stand(instance).is_ok());
}

/// Answers `parts`: the first run asks to price the part, and then to build
/// it, which waits until it is let go.
struct HeldPart {
    parts: fixture::resolver::PartStore,
    go: Mutex<Receiver<()>>,
    asked: AtomicUsize,
}

impl core::fmt::Debug for HeldPart {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("HeldPart")
    }
}

impl PartResolver for HeldPart {
    fn resolve(&self, doc_ref: &DocRef, tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        if self.asked.fetch_add(1, Ordering::SeqCst) == 1 {
            let go = self.go.lock().unwrap();
            go.recv_timeout(LONG).expect("what is beside it settles");
        }
        self.parts.resolve(doc_ref, tol)
    }
}

/// **A part that is being built holds only its instances**, in the run that
/// builds it and in one that waits for that build on a single seat. Red (the
/// part gives up) if a node beside it waits, and (two builds) if the second
/// run builds the part again.
#[test]
fn a_part_that_is_being_built_holds_only_its_instances() {
    let tol = Tol::witness();
    let (parts, part) = a_part(tol);
    let host = ProfileDoc::empty_derived("a-held-parts-host", tol);
    let (host, instance) = fixture::insert(host, fixture::mated_instance(part));
    let (host, beside) = block(host, (3.0, 4.0), (0.0, 1.0), 0.5);
    let (let_go, go) = channel();
    let held = Arc::new(HeldPart {
        parts,
        go: Mutex::new(go),
        asked: AtomicUsize::new(0),
    });
    let kept = KeptResults::default();
    // Each run says so once it has settled what is beside the part.
    let watched = |parallel: bool, settled: Sender<()>| {
        let opts = EvalOptions {
            parallel,
            resolver: Some(held.clone()),
            ..EvalOptions::default()
        };
        let settled = Mutex::new(Some(settled));
        let seen = move |run: &Underway<f64>| {
            if run.owed(beside).is_none()
                && run.owed(instance).is_some()
                && let Some(settled) = settled.lock().unwrap().take()
            {
                settled.send(()).unwrap();
            }
        };
        let of = (&kept, RunOf::Committed);
        run(&host, of, &CancelToken::new(), &opts, &seen).expect("it finishes")
    };
    std::thread::scope(|scope| {
        let watched = &watched;
        let mut runs = Vec::new();
        for parallel in [true, false] {
            let (says, settled) = channel();
            runs.push(scope.spawn(move || watched(parallel, says)));
            settled.recv_timeout(LONG).expect("the block beside it");
        }
        let_go.send(()).unwrap();
        for run in runs {
            let run = run.join().unwrap();
            assert!(run.stand(instance).is_ok());
        }
    });
    // Priced once and built once, for both runs.
    assert_eq!(held.asked.load(Ordering::SeqCst), 2);
}

/// **A run given up for a newer one places the body that it had running**,
/// and begins nothing else: not the family of its copies, which could be any
/// number. Canceled, it places nothing, given up before or not. Red if a
/// window that draws copies is shown nothing of a body that finished; and if
/// a person's Cancel ends in the canceled edit.
#[test]
fn a_given_up_run_places_what_it_had_running() {
    let Doc {
        doc,
        slow,
        copy,
        over,
        ..
    } = doc();
    let (doc, _, row) = fixture::linear(doc, slow, [0.0, 1.0, 0.0], 2.0, 3);
    type Stop = fn(&CancelToken);
    let stops: [(&[Stop], bool); 3] = [
        (&[CancelToken::give_up], true),
        (&[CancelToken::cancel], false),
        (&[CancelToken::give_up, CancelToken::cancel], false),
    ];
    for (stops, places) in stops {
        let starts = Starts::holding(slow);
        let kept = KeptResults::default();
        let cancel = CancelToken::new();
        let opts = EvalOptions {
            parallel: false,
            ..starts.opts.clone()
        };
        let ran = std::thread::scope(|scope| {
            let going = scope.spawn(|| run(&doc, (&kept, RunOf::Preview), &cancel, &opts, &|_| ()));
            starts.began.recv_timeout(LONG).unwrap();
            stops.iter().for_each(|stop| stop(&cancel));
            starts.let_go.send(()).unwrap();
            going.join().unwrap().expect_err("it was stopped")
        });
        assert!(ran.stand(slow).is_ok(), "what ran, finished");
        assert_eq!(ran.stand(copy).is_ok(), places);
        for id in [over, row] {
            assert_eq!(ran.owed(id), Some(Owed::Stopped));
        }
    }
}

/// **What an edit does not reach is there before anything works**, though
/// it comes last and one seat walks the document: a block and a row of
/// copies of it, behind a deeper block and a row of that. So too where the
/// run is canceled in the first operation or before it began, and where it is
/// over its budget in the first row. Red if what is held waits its turn, or
/// goes with the stop.
#[test]
fn what_an_edit_does_not_reach_is_there_before_anything_works() {
    #[derive(Debug, PartialEq, Clone, Copy)]
    enum Stops {
        Never,
        InTheFirst,
        Before,
        OverBudget,
    }
    let doc = ProfileDoc::empty_derived("what-an-edit-does-not-reach", Tol::witness());
    let (doc, slow) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, _, copies) = fixture::linear(doc, slow, [1.0, 0.0, 0.0], 2.0, 9);
    let (doc, beside) = block(doc, (0.0, 1.0), (3.0, 4.0), 0.5);
    let (doc, _, row) = fixture::linear(doc, beside, [1.0, 0.0, 0.0], 2.0, 7);
    let edited = deep(&doc, slow, 0.75);
    let there = |run: &Underway<f64>| [beside, row].iter().all(|&id| run.stand(id).is_ok());
    for stops in [
        Stops::Never,
        Stops::InTheFirst,
        Stops::Before,
        Stops::OverBudget,
    ] {
        let kept = KeptResults::default();
        whole(&doc, &kept, RunOf::Committed);
        let cancel = CancelToken::new();
        if stops == Stops::Before {
            cancel.cancel();
        }
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (at_first, stop) = (Arc::clone(&seen), cancel.clone());
        let opts = EvalOptions {
            member_budget: if stops == Stops::OverBudget { 8 } else { 100 },
            rehearsal: Some(Rehearsal {
                draw: None,
                before: Some(Arc::new(move |id| {
                    if id == slow {
                        assert_eq!(at_first.lock().unwrap().last(), Some(&true), "{stops:?}");
                        if stops == Stops::InTheFirst {
                            stop.cancel();
                        }
                    }
                })),
            }),
            ..EvalOptions::default()
        };
        assert!(!opts.parallel);
        let ran = run(&edited, (&kept, RunOf::Committed), &cancel, &opts, &|run| {
            seen.lock().unwrap().push(there(run));
        });
        if stops == Stops::Never {
            assert_eq!(ran.expect("it finishes").recomputed, 2);
            continue;
        }
        let ran = ran.expect_err("it is stopped");
        assert!(there(&ran), "{stops:?}");
        assert!(ran.owed(copies).is_some(), "{stops:?}");
        assert_eq!(ran.recomputed(), usize::from(stops != Stops::Before));
        assert_eq!(
            ran.halted() == Some(Halted::Canceled),
            stops != Stops::OverBudget
        );
    }
}

/// **What is told of a run may stop it**: a caller that has seen enough
/// cancels, or gives up, from inside the telling, at one seat and at many.
/// Red (it never ends) if the stop waits for the telling that it is in.
#[test]
fn a_run_is_stopped_from_what_is_told_of_it() {
    let Doc {
        doc, slow, over, ..
    } = doc();
    for parallel in [false, true] {
        for stop in [CancelToken::cancel, CancelToken::give_up] {
            let cancel = CancelToken::new();
            let opts = EvalOptions {
                parallel,
                ..EvalOptions::default()
            };
            let kept = KeptResults::default();
            let of = (&kept, RunOf::Committed);
            let ran = on_pool(3, || {
                run(&doc, of, &cancel, &opts, &|ran| {
                    if ran.stand(slow).is_ok() {
                        stop(&cancel);
                    }
                })
            });
            let ran = ran.expect_err("it is stopped");
            assert_eq!(ran.halted(), Some(Halted::Canceled));
            assert!(ran.owed(over).is_some());
        }
    }
}

/// **A run canceled before its last copy was placed says that it was
/// canceled**, over the kept results as over none: a block and its copy in
/// the world, as a window's documents end, canceled while the block runs.
/// Red if what is left are placements and the canceled run ends whole.
#[test]
fn a_canceled_run_says_so() {
    let doc = ProfileDoc::empty_derived("a-canceled-run", Tol::witness());
    let (doc, slow) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, _) = fixture::insert(doc, fixture::stood(slow));
    for kept in [None, Some(KeptResults::default())] {
        let cancel = CancelToken::new();
        let stop = cancel.clone();
        let opts = EvalOptions {
            rehearsal: Some(Rehearsal {
                draw: None,
                before: Some(Arc::new(move |id| {
                    if id == slow {
                        stop.cancel();
                    }
                })),
            }),
            ..EvalOptions::default()
        };
        let ran = match &kept {
            Some(kept) => run(&doc, (kept, RunOf::Committed), &cancel, &opts, &|_| ()),
            None => editor_core::evaluate(&doc, None, &cancel, &opts, Tol::witness()),
        };
        let halted = ran.expect_err("it was canceled").halted();
        assert_eq!(halted, Some(Halted::Canceled), "kept: {}", kept.is_some());
    }
}

/// **An undo after a drag runs nothing**, and neither does the redo.
#[test]
fn an_undo_after_a_drag_runs_nothing() {
    let Doc { doc, slow, .. } = doc();
    let kept = KeptResults::default();
    let first = whole(&doc, &kept, RunOf::Committed);
    assert!(first.recomputed > 0);
    let mut dragged = doc.clone();
    for step in 1..20u8 {
        dragged = deep(&doc, slow, 0.5 + 0.0625 * f64::from(step));
        assert_eq!(whole(&dragged, &kept, RunOf::Preview).recomputed, 3);
    }
    for doc in [&dragged, &doc, &dragged] {
        assert_eq!(whole(doc, &kept, RunOf::Committed).recomputed, 0);
    }
}

/// **What a trial made serves the press, and an undo after a trial runs
/// nothing.** Red if a trial leaves nothing, or is taken for a state.
#[test]
fn a_press_after_its_trial_runs_nothing() {
    let Doc { doc, slow, .. } = doc();
    let (edited, tried) = (deep(&doc, slow, 0.75), deep(&doc, slow, 0.875));
    let (pressed, undone) = ([&tried, &edited, &doc], [&doc, &edited]);
    for then in [&pressed[..], &undone] {
        let kept = KeptResults::default();
        whole(&doc, &kept, RunOf::Committed);
        whole(&edited, &kept, RunOf::Committed);
        let trying = kept.trying();
        assert_eq!(whole(&edited, &trying, RunOf::Trial).recomputed, 0);
        assert_eq!(whole(&tried, &trying, RunOf::Trial).recomputed, 3);
        for doc in then {
            assert_eq!(whole(doc, &kept, RunOf::Committed).recomputed, 0);
        }
    }
}

/// **An edit during a trial starts at once**, though an older run still
/// works on the same operation: the newest finishes with both of them held.
/// Red (it waits until the row fails) if a trial's operation counts among
/// the two versions that the document's runs may have at work.
#[test]
fn an_edit_during_a_trial_starts_at_once() {
    let Doc { doc, slow, .. } = doc();
    let starts = Starts::holding(slow);
    let kept = KeptResults::default();
    std::thread::scope(|scope| {
        let held = [(RunOf::Trial, 0.625), (RunOf::Preview, 0.75)].map(|(of, depth)| {
            let (doc, opts, kept) = (deep(&doc, slow, depth), &starts.opts, &kept);
            let run =
                scope.spawn(move || run(&doc, (kept, of), &CancelToken::new(), opts, &|_| ()));
            starts.began.recv_timeout(LONG).unwrap();
            run
        });
        let newest = whole(&deep(&doc, slow, 0.875), &kept, RunOf::Committed);
        assert!(newest.stand(slow).is_ok());
        assert_eq!(starts.of(slow), 2, "both still held");
        for _ in 0..2 {
            starts.let_go.send(()).unwrap();
        }
        for run in held {
            assert!(run.join().unwrap().is_ok());
        }
    });
}

/// **A press while its own trial is at work waits for that one**, and starts
/// no second.
#[test]
fn a_press_during_its_trial_waits_for_it() {
    let Doc { doc, slow, .. } = doc();
    let starts = Starts::holding(slow);
    let kept = KeptResults::default();
    std::thread::scope(|scope| {
        let trial = scope.spawn(|| {
            run(
                &doc,
                (&kept, RunOf::Trial),
                &CancelToken::new(),
                &starts.opts,
                &|_| (),
            )
        });
        starts.began.recv_timeout(LONG).unwrap();
        let let_go = Mutex::new(Some(starts.let_go.clone()));
        let seen = |run: &Underway<f64>| {
            if run.owed(slow) == Some(Owed::Running)
                && let Some(let_go) = let_go.lock().unwrap().take()
            {
                let_go.send(()).unwrap();
            }
        };
        let press = run(
            &doc,
            (&kept, RunOf::Committed),
            &CancelToken::new(),
            &starts.opts,
            &seen,
        );
        assert!(press.expect("it finishes").stand(slow).is_ok());
        assert!(trial.join().unwrap().is_ok());
    });
    assert_eq!(starts.of(slow), 1);
}

/// **A run that its member budget halted is a state to go back to, and one
/// that was canceled is not**: another run comes to its end, and then an
/// undo. Red if a halted run is taken for a stopped one.
#[test]
fn an_undo_to_a_run_over_its_budget_runs_nothing() {
    let Doc {
        doc, slow, beside, ..
    } = doc();
    let (doc, _, _) = fixture::linear(doc, beside, [1.0, 0.0, 0.0], 2.0, 50);
    let tight = EvalOptions {
        member_budget: 10,
        ..EvalOptions::default()
    };
    for canceled in [false, true] {
        let kept = KeptResults::default();
        let halts = |depth, cancel: &CancelToken, opts: &EvalOptions| {
            let doc = deep(&doc, slow, depth);
            let ran = run(&doc, (&kept, RunOf::Committed), cancel, opts, &|_| ());
            let ran = ran.expect_err("it halts");
            (ran.halted(), ran.recomputed())
        };
        let shown = if canceled {
            let cancel = CancelToken::new();
            let stop = cancel.clone();
            let opts = EvalOptions {
                rehearsal: Some(Rehearsal {
                    draw: None,
                    before: Some(Arc::new(move |id| {
                        if id == slow {
                            stop.cancel();
                        }
                    })),
                }),
                ..EvalOptions::default()
            };
            halts(0.75, &cancel, &opts)
        } else {
            halts(0.75, &CancelToken::new(), &tight)
        };
        assert_eq!(shown.0 == Some(Halted::Canceled), canceled);
        assert!(shown.1 > 0);
        whole(&deep(&doc, slow, 0.875), &kept, RunOf::Committed);
        let undone = halts(0.75, &CancelToken::new(), &tight).1;
        assert_eq!(undone > 0, canceled, "{undone} run again");
    }
}

/// **A refusal is kept as an answer is**: a block of no depth refuses once.
/// Red if a refusing operation runs again at the next edit beside it.
#[test]
fn an_operation_that_refused_is_not_asked_again() {
    let Doc {
        doc, slow, beside, ..
    } = doc();
    let kept = KeptResults::default();
    let doc = deep(&doc, slow, 0.0);
    let first = whole(&doc, &kept, RunOf::Committed);
    assert!(first.node_error(slow).is_some());
    let next = whole(&deep(&doc, beside, 0.75), &kept, RunOf::Committed);
    assert_eq!(next.recomputed, 1, "the block beside it alone");
    assert_eq!(
        format!("{:?}", first.node_error(slow)),
        format!("{:?}", next.node_error(slow))
    );
}

/// A part that stands, and beside its product holds a refusal.
fn a_refusing_part(tol: Tol) -> (Arc<dyn PartResolver>, DocRef) {
    let part = ProfileDoc::empty_derived("a-part-that-refuses", tol);
    let (part, solid) = block(part, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (part, _) = too_thick(part, solid);
    let part = fixture::place(part, solid).0;
    let mut parts = fixture::resolver::PartStore::default();
    let part = parts.insert(part, tol);
    (Arc::new(parts), part)
}

/// `doc` with `of` shelled by a wall thicker than it is, which refuses.
fn too_thick(doc: ProfileDoc, of: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let shell = Node::Shell {
        thickness: fixture::len(3.0),
        open: editor_core::Operand::select(of, vec![]),
    };
    fixture::insert(doc, shell)
}

fn times(factor: u32) -> EvalOptions {
    EvalOptions {
        allowance: geom_core::test_support::work_factor(factor),
        ..EvalOptions::default()
    }
}

/// **A stop ends the search for what builds in a refused operation's
/// place, and a refusal cut short is not kept**: a blend too big for its
/// block, given up or canceled as it starts. The run says that the blend is
/// owed, and the next works it out and says the whole refusal. Red if the
/// search goes on after a stop, or if what it had said is served.
#[test]
fn a_refusal_that_was_cut_short_is_not_kept() {
    let (doc, solid) = block(
        ProfileDoc::empty_derived("a-refusal-cut-short", Tol::witness()),
        (0.0, 1.0),
        (0.0, 1.0),
        0.5,
    );
    let (doc, blend) = too_thick(doc, solid);
    let said = |ran: &Evaluation<f64>| format!("{:?}", ran.node_error(blend).expect("it refuses"));
    let alone = said(&whole(&doc, &KeptResults::default(), RunOf::Committed));
    for stop in [CancelToken::give_up, CancelToken::cancel] {
        let (kept, cancel) = (KeptResults::default(), CancelToken::new());
        let stops = cancel.clone();
        let opts = EvalOptions {
            rehearsal: Some(Rehearsal {
                draw: None,
                before: Some(Arc::new(move |id| {
                    if id == blend {
                        stop(&stops);
                    }
                })),
            }),
            ..EvalOptions::default()
        };
        let ran = run(&doc, (&kept, RunOf::Committed), &cancel, &opts, &|_| ());
        assert!(ran.expect_err("it is stopped").owed(blend).is_some());
        let next = whole(&doc, &kept, RunOf::Committed);
        assert_eq!((next.recomputed, said(&next)), (1, alone.clone()));
    }
}

/// **A refusal answers for what it was asked under**: the work it was
/// allowed, and whether it looked for what builds in its place. A run at
/// others asks that node again and no other, and one at the same asks
/// nothing. Red if a kept refusal serves them all: "allow more work" then
/// changes nothing.
#[test]
fn a_refusal_is_asked_again_under_other_terms() {
    let Doc { doc, slow, .. } = doc();
    let (doc, shell) = too_thick(doc, slow);
    let kept = KeptResults::default();
    let of = (&kept, RunOf::Committed);
    let run = |opts: &EvalOptions| {
        let run = run(&doc, of, &CancelToken::new(), opts, &|_| ()).expect("it finishes");
        assert!(run.node_error(shell).is_some());
        run.recomputed
    };
    run(&times(1));
    let without = EvalOptions {
        remedies: false,
        ..times(2)
    };
    for terms in [times(2), without] {
        assert_eq!([run(&terms), run(&terms)], [1, 0]);
    }
}

/// **A part that holds a refusal is built again at another allowance**, and
/// its instance copies that build: the refusal stands beside the product, so
/// the instance's keys are the same over both. Red (no build) if the part's
/// row serves a run at any allowance, and (nothing recomputed) if the
/// instance is served over a build that is not the run's.
#[test]
fn a_part_that_holds_a_refusal_is_built_again_at_another_allowance() {
    let tol = Tol::witness();
    let (resolver, part) = a_refusing_part(tol);
    let host = ProfileDoc::empty_derived("a-refusing-parts-host", tol);
    let (host, instance) = fixture::insert(host, fixture::mated_instance(part));
    let kept = KeptResults::default();
    let run = |factor| {
        let opts = EvalOptions {
            resolver: Some(Arc::clone(&resolver)),
            ..times(factor)
        };
        let of = (&kept, RunOf::Committed);
        let run = run(&host, of, &CancelToken::new(), &opts, &|_| ()).expect("it finishes");
        assert!(run.stand(instance).is_ok(), "{:?}", run.stand(instance));
        (run.part_evaluations, run.recomputed)
    };
    assert_eq!([1, 1, 2, 2].map(run), [(1, 1), (0, 0), (1, 1), (0, 0)]);
}

/// **A family is the one of its own run's members**, and not one kept
/// under the same keys: two instances of a part that holds a refusal, which
/// another allowance builds again. Red if the family of the first allowance
/// is handed out at the second.
#[test]
fn a_family_is_of_its_own_runs_members() {
    let (resolver, part) = a_refusing_part(Tol::witness());
    let host = ProfileDoc::empty_derived("a-family-of-instances", Tol::witness());
    let (host, k) = fixture::index(host, "k", 2);
    let along = fixture::slides_along(k, [1.0, 0.0, 0.0], 2.0);
    let along = editor_core::Placed::of(&host, Vec::new(), along).bundle();
    let world = editor_core::Operand::Var(editor_core::VarId::WORLD);
    let (host, copies) = fixture::insert(host, Node::instantiate_part(part, world, along));
    let copy = host
        .output(copies, 0)
        .expect("a placement defines its copy");
    let host = fixture::yield_more(host, k, &[copy]);
    let kept = KeptResults::default();
    let run = |factor| {
        let opts = EvalOptions {
            resolver: Some(Arc::clone(&resolver)),
            ..times(factor)
        };
        let of = (&kept, RunOf::Committed);
        let run = run(&host, of, &CancelToken::new(), &opts, &|_| ()).expect("it finishes");
        let Ok(editor_core::Stand::Family(family)) = run.stand(copies) else {
            panic!("a family: {:?}", run.stand(copies));
        };
        let members = &family.members.members;
        assert_eq!(members.len(), 2);
        (members.iter())
            .map(|(_, member)| Arc::clone(&member.verdicts))
            .collect::<Vec<_>>()
    };
    let [first, again, other] = [1, 1, 2].map(run);
    let served = |by: &[Arc<_>]| [0, 1].map(|at| Arc::ptr_eq(&first[at], &by[at]));
    assert_eq!([served(&again), served(&other)], [[true; 2], [false; 2]]);
}

/// **A store is one document's**: a run of another takes nothing from it and
/// says so, and leaves it as it was.
#[test]
fn a_store_serves_no_other_document() {
    let Doc { doc, .. } = doc();
    let kept = KeptResults::default();
    whole(&doc, &kept, RunOf::Committed);
    let other = ProfileDoc::empty_derived("another", Tol::witness());
    let (other, _) = block(other, (0.0, 1.0), (0.0, 1.0), 0.5);
    let ran = whole(&other, &kept, RunOf::Committed);
    assert_eq!(ran.reused, 0);
    assert!(matches!(
        ran.prior_refused,
        Some(PriorRefusal::Document(Mispaired { .. }))
    ));
    assert_eq!(whole(&doc, &kept, RunOf::Committed).recomputed, 0);
}
