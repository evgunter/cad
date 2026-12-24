# Designer B: the window while part of the document is being worked out

## 1. Recommendation

**Every answer in the window is about the document as it now stands, or says at itself that it is still being worked out. An answer waits exactly for what it reads, and for nothing else.**

"Answer" means anything computed: a drawn body, a node's status, a measured value, a check, the product. It is *settled* once every node it reads has its result for the current document, and *owed* until then. This one rule decides each surface in section 4. Confidence: sure.

Two decisions follow from it:

- **D1. What stands where an owed body goes.** The body that node last had, faded and named as owed, *only while its replacement is being computed*. If it never had one, its inputs are drawn, as GQ2 already does for a failed node. Once nothing is computing the replacement (Cancel, or out of the member budget), the old body goes too and the inputs are drawn. Likely; section 5 gives the close alternative.
- **D2. An operation belongs to its inputs, not to the run that asked for it.** An edit that leaves a running operation's inputs alone adopts it, and does not wait for it or restart it. Sure that it is needed; likely on the shape.

D1 is Ev's to rule on. D2 is engineering, but without it D1 does not deliver Ev's **Wanted** line (section 2, point 3).

## 2. Corrections to the premise

1. **"Never behind" is not what the page does today.** The bullets under that sentence in GUI-DESIGN GQ6 say the viewport "keeps the last mesh" while an index is built, and "keeps the older picture too" while a run is running, cancelled or out of budget. During a run the *whole* window is behind: the tree's rows are also read from the last landed pair (`DocSession::rows_pair`). So the choice is not whether to allow something old on screen, but whether to keep all of it old, unmarked, or only the part that must be, marked.
2. **The unit is wrong, not the rule.** GQ2 already says evaluation returns a result per node and the picture is partial the same way. `DocSession::land` then accepts or refuses a run whole. The missing concept is "this node has no result *yet*". `NodeStanding::NotEvaluated` covers both that and "the run was stopped before it".
3. **Landing in parts is not enough.** The evaluation worker is one thread that runs one request to its end (`ThreadEvaluator`, `run_once`), and an operation cannot stop part-way. An edit made *during* the slow operation, which is the brief's own example, does not start until that operation ends, however results are published. Hence D2.
4. **Levels are a second wait.** `evaluate_at_descent` finishes a whole level before the next, so a profile's extrude in level 1 waits for a slow node in level 0. Parts are also entered one after another before any node runs, so a slow operation inside a part delays everything.
5. **The viewer has no export.** I found no call to a STEP or STL door in `crates/viewer/src`; export is a library and Python door over an `Evaluation`. The window needs no export state. The door must be unable to take a half-done run (section 3).

## 3. The state behind it

**A run in progress is its own type.** Call it `Underway`: for one document, each node is *settled* (value, failed, poisoned) or *owed*, and an owed node says why: `Running`, `Waiting { on }`, or `Stopped` (cancelled, out of budget).

- `Evaluation` then means every node has a result. `NotEvaluated` and `outcome` leave it, and a cancelled or exhausted run is an `Underway` whose owed nodes are `Stopped`. Today one type means both "the document's answer" and "a prefix of it", and callers must check `outcome`.
- Doors that read the whole document (the checks registry, export) take `&Evaluation`, so handing them a half-done run does not typecheck.
- Doors that read some nodes take those nodes with everything they read. That type exists: `ReadEvaluation`, made separate for this very reason (its doc: a door "would take the nodes left out for nodes a stopped run never reached"). `Underway` hands one out once those nodes are settled. The product's gather belongs here, since it reads the product slot's inputs and not the whole document.

**One store of node results per open document**, keyed as the memo is now (node, content key, naming key). A slot is *held* or *being computed*. It replaces the worker's `PriorRun`, and likely `EvalRequest::seed` too.

- On an edit, the new document is scheduled at once. A node whose key is held settles immediately. One whose key is being computed is `Running` and adopts that computation.
- **A node starts when its inputs are settled**, not when its level comes up. Results stay keyed by node, and the recorded decisions are already spliced in `sched.order` at the end, so no schedule reaches a result ([determinism] holds).
- **No task ever blocks on another's computation.** A reader is simply not started until its input is published. That avoids the deadlock that `eval/store.rs` describes ("Why no leaf waits"), which concerns a pool thread waiting inside a task.
- **At most one computation per node runs at a time.** An operation nobody wants any more still runs to its end. Its node's newer version waits for it, latest wins. Without this bound, a drag over a 3 s boolean would pile up booleans.
- The browser's inline evaluator may go on answering whole: it never publishes an `Underway`, and nothing above the seam changes.

The session holds one document with its latest `Underway`, plus the held bodies. "Is the session busy?" stops being a question that a pane asks; each asks whether what it reads is settled.

## 4. What each surface says

| Surface | While something it reads is owed |
|---|---|
| Bodies | D1. Settled bodies are drawn as always, in the current document's state |
| Picking | Settled bodies, stand-ins included, pick as now. A held old body blocks the ray and refuses, naming its node. It must block, or a click would select something hidden behind it. This keeps Ev's 2026-09-15 ruling (`NotIndexed::AnotherPicture`) |
| Recipe graph | Always the current document. The running node wears the mark; nodes waiting on it are quiet and point at it, as poisoned nodes point at a failed one |
| Properties | Fields come from the document, so they are always current and editable. The status and measured values are the node's own, settled or owed |
| Offers and buttons | Enabled once the nodes they read are settled. Revolve waits for its profile, not for a boolean elsewhere |
| Selection, held names | Judged once the node named is settled. Until then the last verdict stands, as `name_run` abstains today |
| Checks badge | *Pending* until its inputs are settled. A finding from an earlier product is not shown as this one's |
| Clearance rows | As today: an answer whose content key is unchanged is current, so it stays (`answers_kept`) |
| Toolbar | Names the running operation ("working out Subtract 1") with Cancel |

**Checks after the picture.** A body is drawn when it settles; the gather and the checks follow. This changes `ux/checks-off-the-window`, where a run lands only once its product is read (`EvalDone::completed`): `ProductRead` stays on the worker, but becomes an answer owed by the landing, like the coincidence door's.

**No flicker.** An owed mark appears only after the thing has been owed for about a glance (0.2 s today), counted from when that node was last settled, not from the last edit. Before that, the last picture and badge stand unmarked. So a 50 ms edit looks as it does now, and a long drag over a slow boolean stays marked throughout. One timer rule, in one place, for every surface.

### Worked example
A plate with 36 holes: `Extrude 1` (plate), the hole tools, `Subtract 1` (3 s), which the product reads. `Extrude 2` stands beside it.

- **0 s, Subtract is pressed.** The plate and tools stay on screen. After 0.2 s they are captioned as standing in for `Subtract 1`, whose box shows it running. Checks: pending. All that is drawn can be picked.
- **1 s, a new depth is typed on `Extrude 2`.** It is redrawn in about the time it would take without the boolean, and can be picked and measured. `Subtract 1` runs on: its inputs did not change. Checks stay pending, because the product reads `Subtract 1`.
- **3 s.** The holed plate replaces the stand-ins. The checks answer up to about 0.9 s later (the branch's figure); the picture does not wait for them.
- **5 s, the plate's thickness goes from 8 to 10 mm.** `Extrude 1` settles in milliseconds and its Properties are current. The 8 mm holed plate stays, and after 0.2 s fades, captioned "Subtract 1 is being worked out; this is the body before the change". A click on it says the same. `Extrude 2` is unaffected.
- **6 s, 12 mm is typed instead.** The 10 mm boolean cannot be stopped, so it ends at 8 s and is not shown; the 12 mm one lands at about 11 s. An edit to `Extrude 2` in between still shows at once.
- **If Cancel is pressed at 7 s instead**, the faded body goes. The 12 mm plate and the tools are drawn as stand-ins, `Subtract 1` reads "not worked out", and Re-evaluate is offered.

## 5. Alternatives

- **B. Inputs always, never an old body.** The literal reading of "current or absent", and the close one. For: the picture depends on the document and what has settled, with no history; the new thickness shows at once; there is no unpickable body. Against: a thickness edit turns a finished part into a slab with 36 cylinders for 3 s, then back; a drag over a 300 ms boolean strobes between the two, and a delay only moves the threshold. I lean against it because the thing being worked on should not change shape twice for one edit. B is D1 with one clause removed, so either choice is easy to reverse.
- **C. Keep the old body after Cancel, budget exhaustion or failure as well.** Then the picture in a *resting* state depends on session history, and reopening the file shows something else. Designers on fork 9035 rejected a "last good body" for failures for that reason. D1 allows it only in a state that ends by itself.
- **D. Keep the old body unmarked.** Today's behaviour, per node. It shows an edit as having had no effect, which is what PR 6197 set out to stop.
- **E. Draw nothing in its place.** The part vanishes for the length of every slow edit.
- **F. Leave landings whole, and only make operations stoppable or adopted.** Stopping helps when the operation is no longer wanted. In the Wanted case it still is, so the cheap result would still wait. Stopping is worth having for the 6 s moment above, as its own row.
- **G. A second evaluator for cheap nodes.** Needs a guess at cost, and gives two owners of one document's results.

## 6. Ratified text to change

- **GUI-DESIGN GQ6**, "its result is current or absent, never behind". Replace it with the rule in section 1, and D1 as today's means. The bullet on running, cancelled and out-of-budget runs keeping the older picture goes. Provenance: `work/chrome/log.md` (2026-11-01) and fork-log row 228 say GQ2 and GQ6 gained this in PR 6197: agent-written, approved whole by Ev with "sounds good!". My checkout is shallow, so I did not trace the exact wording to its commit. Its reason (never show edits as taking effect when they have not) survives, and is met better.
- **GUI-DESIGN GQ2**: "has no value" is said of a node that failed or is owed, so one stand-in rule covers both.
- **DESIGN, Band 1**: "scheduled in deterministic parallel levels" becomes "scheduled as inputs settle, results keyed by node"; "Cancelation" returns the in-progress type; the "resident cache" *Not yet* is met for an open session. The level wording describes a mechanism, so I would change it with the code; check that against `CLAUDE.md`'s sign-off test.
- `crates/viewer/README.md`: `LandedRun`, *Work outstanding*, and `evalseam`'s "cancel and restart" section.

## 7. For the orchestrator

- **Order of building:** (1) `Underway`, readiness scheduling, per-node landing; (2) the store with adoption. The Wanted line is met only after (2). (1) alone helps when the cheap edit came *before* the slow operation started.
- **Opening a slow document:** the display tolerance is fitted to the whole product (`fit_delta`, from the landed body). With partial landings the fit should price the drawn bodies and stay armed until the first run is whole. `fit_delta`'s own doc says the two triangle counts agreed exactly where measured.
- **The picture's key** (`PictureKey`) holds a generation, and one generation now has several pictures. It needs a landing number.
- **Same class, next seam:** the pick index is dropped and rebuilt whole, so one slow tessellation makes every body unpickable. The rule applies there per body. It deserves a row; I filed nothing.
- **Parts:** a part's run should be an owed input of its instance, scheduled like a node. This meets `work/ux/an-edit-throws-away-a-parts-finished-work-when-it-stops-the-run.md`.
- **Reach:** about 45 lines in `crates/viewer/src` call `.current()`, which refuses while anything is owed. Each must name what it reads. That is most of the viewer work.
- **Not checked:** I read source only; I built, timed and drove nothing, and the timings are the row's and the branch's. Unsure: whether a slow boolean's own parallel work can starve a cheap node on 4 cores (`topo` uses rayon). Measure that before promising "about as fast".
- **For Ev, one question:** while a body is being recomputed, should its place show the body from before the change, faded and labelled (recommended), or its inputs, as for a failed operation (B)?
