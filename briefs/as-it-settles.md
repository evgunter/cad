**Branch:** `ux/as-it-settles`, from `origin/main`. **Rows:** the evaluator's half of `work/ux/a-cheap-result-waits-for-the-slow-one-beside-it.md` (P1) and, in the second PR, `work/doctail/evaluation-has-no-resident-cache.md` (P3 there, and needed now: take it as a dependency of the P1 and say so in the row).

A quick operation is not shown until the slow one beside it has finished. Two designers weighed what the window should do (`design/beside/A1.md` and `B1.md` on this branch: read both whole). They split on one question of drawing, which goes to Ev and is not yours. On what the evaluator has to offer they agree, and that is this unit:

1. **A node starts when what it reads is settled**, not when its level comes up.
2. **A result is handed out when it settles**, and not when the run ends.
3. **An operation belongs to its inputs, and not to the run that asked for it.** An edit that leaves a running operation's inputs alone neither restarts it nor waits for it.

## PR 1: a run in progress is a value of its own (1 and 2)

- **Two types where one is today.** `Evaluation` means that every node has its result. A run in progress, or one that stopped, is another type (B calls it `Underway`): each node is *settled* or *owed*, and an owed one says why: running, waiting on which node, or stopped (cancelled, out of the member budget). `NodeStanding::NotEvaluated` and `outcome` leave `Evaluation`, so a door that reads the whole document cannot be handed a half-done one. A door that reads some nodes takes those with all that they read, as `ReadEvaluation` does now; the type in progress hands one out as soon as they are settled. Names are yours.
- **What the schedule may not reach.** The same bits and the same records as today's serial walk, whatever finished first. The recordings are spliced in `sched.order` already. Look for every other place where order leaks: the admission and its crossing node, the parts entered ahead of the nodes, the refusal that is reported first, `recomputed` and `reused`, the deferring sessions that need the serial walk.
- **No task waits inside a task** (`eval/store.rs`, "Why no leaf waits"): a node is not started before its inputs are published.
- **Parts are entered one after another before any node runs**, so a slow operation in a part holds up everything. A part's run is an input of its instance: schedule it as one if that is straightforward, else file it with what stands in the way. (`work/ux/an-edit-throws-away-a-parts-finished-work-when-it-stops-the-run.md` is its neighbour.)
- **Settle first, by a measurement, and tell me:** on 4 cores, how long does a small extrude take while a slow boolean runs its own parallel work in the same pool? If the boolean starves it, 1 and 2 buy nothing by themselves, and what cures it (a pool of its own, a place kept free) is part of this PR.
- **And by reading:** does any content key hash a *value* from upstream? Then that node's key is not known until its inputs have run; say which ones, since the window will want to know at an edit which bodies still stand.

The viewer keeps landing whole runs in this PR. Change of it only what the types force.

## PR 2: results outlive the run (3)

- **One store of node results for each open document**, keyed as the memo is now. A slot is held, or being computed. At an edit the new document is scheduled at once: a held key settles, a key being computed is adopted, and only the rest starts.
- **At most one computation runs for a node.** One that nobody wants any more runs to its end, since an operation cannot be stopped part-way, and its node's newer version waits for it; the latest wins and those between are never started. A drag over a slow boolean must not pile booleans up.
- **A bound, and what is dropped first.** Say it in the code's README and test it. Undo back to the state before is the case that the bound has to keep.
- **What goes:** `PriorRun` in `viewer/src/evalseam.rs`, and `EvalRequest::seed` if the store makes it needless. Do not leave a second memo beside the store. `eval/store.rs` is a drive's store under another key; say whether they are one thing.
- An equal key has to be an equal result whole, its record with it. `eval/store.rs` explains where a content key was not enough, and why. Answer that for this store.

## Tests

- PR 1: a differential one over random documents, the schedule shuffled by a seed, equal to the serial walk in results, records and refusals. One with an operation held back by the test: everything beside it settles, and what reads it says which node it waits for. A stopped run says stopped.
- PR 2: an edit beside an operation that is held back does not start it a second time (count the starts, not the time). Ten edits to what it reads start at most two.

## Ground and review

`crates/editor-core/src/eval/` has other readers: run `python3 scripts/work.py territory --base origin/main` and announce the overlap in the PR body. Three open units touch it: `ux/axis-line` (PR 10323, landing now), `ux/copys-names-on-delete` (PR 10367) and `ux/checks-off-the-window` (PR 10425, `evalseam.rs` and `session.rs`: PR 2 is built on it). DESIGN's Band 1 says "scheduled in deterministic parallel levels" and "returns the completed prefix as a typed outcome": write the text that would be true, in the PR, and tell me; whether it waits for Ev is mine to judge.

Each PR gets two full reviews: a schedule that leaks into a result is silent. List the claims to break. Send me the measurement and the types (signatures, a page) before you build PR 1 out.
