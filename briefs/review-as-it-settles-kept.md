# Review: a document's results outlive the run that made them (`ux/as-it-settles-kept`)

Read `briefs/review-common.md` first, then the lane's brief `briefs/as-it-settles.md` if it is there, and the agreed design, `design/beside/round-2.md`. The PR and its head are in your prompt.

**What it is for.** In the viewer, an edit started a whole new evaluation and threw away what the last one was in the middle of. A slow operation that nobody had touched ran again, and a cheap result beside it waited. Here one store per open document holds each node's results past the run that made them, the newest run starts at once beside a run that it replaces, no result is worked out twice, and the viewer runs a document's nodes in parallel. **No result, name, record, count or refusal may depend on any of it.**

**Where to look.** `editor-core`: `eval/kept.rs` (the slots: who works out what, who waits, what is dropped), `eval/resident.rs` (what a kept result is held to beside its keys, and what it weighs), `eval/crew.rs` (seats that step aside), `eval/mod.rs` (`evaluate_kept`), `eval/parts.rs`, `take_over.rs`. `viewer`: `evalseam.rs`, `session.rs`, `parts.rs`.

## Claims to try to break

Beside the ones in the PR's body. Say of each: held or broken, and how you tried.

1. **An equal key is an equal result, with its record.** `resident.rs` lists what an operation reads that no key says. Is the list whole? Go through what `EvalOptions` holds, one field at a time, and through what an operation can reach that is no option: a part resolved again, a clearance's rebuild, a refusal's allowance, a preview's override, an appearance, a name given by the document. For each: which key, which seat, or which question holds it. A run over a warm store equals the run from nothing in everything that `evaluate` answers: values, names, verdicts, escalations, marks, counters, blame, refusals and their words.
2. **It always ends.** Look for a wait that nothing wakes and for a circle: a claim whose step waits itself (a part's build, a family's member, a nested run); two runs, each holding what the other wants; two older versions at work while a third is wanted by two runs; a run cancelled while it waits; a step that panics; a wake that comes between the ask and the sleep. Rehearse orders by seed, as PR 10701's rows do, and run real threads under load for minutes.
3. **At most two versions of one node are at work, and the newest is never behind two that nobody wants for longer than one of them takes.** Ten quick edits to what a slow operation reads. Count the threads too: how many runs that were given up can be alive at once, each with a pool of its own, and what does the machine have left for the window?
4. **What stands stays, and the bound holds the rest.** Drive the store past its bound in a long drag, with undo and redo after it. Is the state under the pointer ever worked out again? Does anything else keep dropped results alive (the session, the picture, the history), so that the bound bounds less than it says? Weigh the process and not only the store.
5. **The store's own cost.** `trim` walks everything held as each run ends, under the lock, and each result is weighed as it is published. Measure both, and a run in which nothing changed, at 10, 400 and 3,000 nodes with several states held, against main. A drag ends a run many times a second.
6. **What a person sees** (drive the app): an edit beside a slow boolean; a drag of what the slow boolean reads; the same with undo in the middle; Cancel, and what the busy mark says then; another file opened, New, and quitting, each while a slow step runs. Does quitting wait for the step? Does a step of the old document hold memory, or land in the new one?
7. **A run that is given up finishes its placements and begins nothing else.** What does that cost in a document of many placements, when edits come faster than runs end?
8. **Nothing small got slower**: a one-block document, the corpus, a script through Python, a drive.

9. **A window that never settled.** The lane's frame measurement met this and did not find why: three cuts of 25 holes each, an evaluator of 3 threads, and the window had not settled in 3,000 frames before the drag began, twice. With 4 threads it settled. Find out why, or find that it is the measuring driver and not the program. A run that never lands, a seat that is never given back, a wake that is lost and a thread count that a machine with 2 or 3 cores has by default are all MAJOR if they are so. Try 1, 2 and 3 threads, natively, and what the browser build does with one.

## What I would like your judgement on

- Whether this store and a drive's (`eval/store.rs`) should be one, given what the README says keeps them apart. The same for the memo that a run takes from a prior `Evaluation`: are there now two ways for a run to be served, and does each still earn its place?
- Whether `AT_ONCE = 2` and the bound of 1 GB are the right rules, or stand in for something simpler.
- Which of the new rows would go red with the thing that each is there for taken out.
