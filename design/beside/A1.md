# Designer A — what the window shows while part of the document is still being worked out

## Recommendation (likely)

**Rule.** Everything the window shows is a reading of one document, the *shown* one (the document the forms edit). Each thing on screen appears as soon as what it reads has been worked out, and until then says that it is being worked out and names the node it waits for. Nothing of an earlier document is drawn as a result.

**Why.** A node's value is already identified by its content key (the hash of its operation, its parameters and the keys of what it reads). So "is this body the shown document's?" has an exact answer per node, with no need for a whole-document run to finish. The wait Ev reported exists only because the unit of work and of showing is *the run of a whole document*, while the unit of meaning and reuse is *one node's value at its key*. Make the node the unit in both places and the cheap extrude costs what it changes.

Two parts, one for the kernel and one for the window. The second does not work without the first.

## Premise check

1. **"Current or absent, never behind" is not what the window does today, and Ev did not write it.** The same paragraph of `crates/viewer/GUI-DESIGN.md` goes on: "An evaluation that is running, was cancelled or ran out of its member budget keeps the older picture too, and the toolbar names each." The rule holds for one thing, a click on an index not yet built (`NotIndexed`). The sentence came in commit `c2577da52` (2026-12-23, an agent's rewrite of the page "from the principles"), summarising older agent text about the pick index. I found no words of Ev's behind it (the GitHub server did not connect here, so I could not read the PR). Weigh it as a description, not a ruling.
2. **The window already shows two documents at once.** While a run is owed, the forms show the new document (`DocSession::doc`), and the picture, the recipe graph (`graph_doc`, `rows_pair`) and the checks show the last landed one. A node just added has no box in the graph until its run lands. `Names::{Landed, Seeded, Abstain}`, `names_ahead_of_the_picture`, the kept `verdict`, `SeededRun` and the clearance answers `kept` are the guards that stop the two from being read against each other.
3. **"What is a landing?" is the symptom.** A landing is where a whole run becomes the session's. The part of the code this points at is the run itself as the unit. Three of the row's four bullets follow from it: nothing shows until everything has run; an edit cancels work the new document still wants (PR 10305 then recovers it through the prior, which is compensation); and a cheap node waits behind a slow one in an earlier level of the schedule.
4. **The kernel gap is already disclosed.** DESIGN Band 1, "Incremental recompute": "*Not yet:* a resident cache (the memo is the prior `Evaluation` the caller hands back)", row `work/doctail/evaluation-has-no-resident-cache.md`, P3 because "nobody is known to need it yet". This problem is the need.

## Part 1 — the kernel: a value belongs to its key, not to a run (likely)

- **A resident store** keyed as the memo is (content key and naming key). An entry is *in* (a value or a typed failure) or *being worked out*.
- **Evaluating a document is reading it against the store.** Each node gets its key; the store answers a value, a failure, or "not yet". `Evaluation` stays the paired value it is (document plus per-node answers), and can be taken at any moment, not only at the end.
- **A node starts when what it reads is in**, not when its level comes up. That removes the row's "Order" bullet.
- **A job in flight belongs to its key.** An edit changes which keys are wanted. A key still wanted is never restarted. A key no longer wanted and not started is dropped. One already started runs to its end (an operation cannot be stopped part-way, the doctail row) and its value stays in the store, where an undo finds it.
- **One job per node at a time**, the newest want taking the waiting slot. A drag's previews then waste at most one operation per node, as today's cancel-and-restart does for the whole run.
- **`NodeStanding::NotEvaluated` splits in two**: *pending* (wanted, with the node it waits on) and *stopped* (the person cancelled, or the member budget ran out). Today a node the run has not reached and one it was cancelled before read the same, which is the row's third bullet.

A signature is a claim: `evaluate` today claims "the answer for this document, once". The claim after is "this document as far as the store has it now", total as before, with *pending* a typed answer per node.

What goes away: `PriorRun`, `Seed` and `SeededRun` (a door's evaluation simply leaves its values in the store), generation comparison as the staleness rule for evaluation, and `Landing::Canceled` as "a prefix nobody asked to see".

## Part 2 — the window, surface by surface

| Surface | A picture of | While something is pending |
|---|---|---|
| Recipe graph | the shown document, always | a new box appears at once; a box wears *working* (its own job runs), *waiting* (it reads a working one), or *stopped* |
| Properties | the shown document (as today) | the status row says the same as the box |
| A body in the view | its node's value in the shown document | a pending node is drawn by **GQ2's existing rule**: "where one has none, the input is drawn, marked as standing in for it". Same rule, a mark of its own (being worked out, not failed) |
| Pick, measure | one body's value | a body that is in can be picked and measured as soon as its mesh is; a stand-in is picked as the input it is; a held name on a pending body stands unjudged and its mark is not drawn (today's `Abstain`, per body in place of per window) |
| The product, export | every copy together | has no value while any copy is pending; export refuses, naming the node |
| Checks badge | the product's report | "waiting for <node>", then the checks worker's own running badge from `ux/checks-off-the-window`, then the counts |
| Toolbar | what is being worked out | names the node, with the cancel that makes it *stopped* |

The display tolerance δ is a choice about drawing, not a result of the document, so the last fit stays until the product is whole again (unsure: I did not trace the fit worker).

Design principles: `[unrepresentable]` (a body of another document cannot be on screen, so no reader needs a guard against it), one source of truth (the store), and GQ2 "a partial build is shown as far as it got", which this extends from *failed* to *not yet*.

## Worked example

A plate: Extrude 1 (the blank), a pattern of 36 hole tools, Boolean 1 subtracts them (about 3 s). Beside it, Extrude 2 on its own profile.

1. **Boolean 1 is running.** Graph: every box; Boolean 1 wears *working*. View: Extrude 2 drawn as a solid. Where the plate will be: the blank and the 36 cylinders, in the being-worked-out mark. Toolbar: "working out Boolean 1", with cancel. Badge: "waiting for Boolean 1". Export refuses with the same words. A click on Extrude 2 selects and measures.
2. **Type 15 for 12 on Extrude 2's distance.** Extrude 2's key changes; Boolean 1's does not, so its job is untouched. Extrude 2 is redrawn at 15 in about the time it takes in a document without the plate. Nothing else moves. Boolean 1 finishes 3 s after it started, not 3 s after the typing.
3. **Boolean 1 comes in.** The stand-ins are replaced by the plate with its holes. The product is whole: the badge reads checking, then its counts; export is offered.
4. **Type 8 for 6 on the hole diameter**, which Boolean 1 reads. The 36 tools are recomputed in milliseconds. Boolean 1 has a new key with nothing in the store: the Ø6 plate leaves the view (it is a value of the document before), and the blank with 36 Ø8 cylinders stands in, marked. Badge waiting, export refused. A face that was selected on the plate stays selected, unjudged, unmarked, and Properties says it waits for Boolean 1. Extrude 2 is untouched and pickable throughout. After 3 s the Ø8 plate is drawn and the selection is judged.
5. **Undo at once.** The Ø6 key is still in the store: the Ø6 plate is back with no wait.

Today, steps 2 and 4 both show the older whole picture under "evaluating…" until the boolean ends, and in step 2 Extrude 2's box does not change either.

## Alternatives

- **B. The pending node keeps its older body, marked as behind** (everything else as recommended). Defensible, and the one real fork. For: no change of shape on screen between edits, and it is what other CAD programs do. Against: (i) in step 4 the view draws Ø6 holes beside a form that says 8; (ii) every reader of a body (pick, measure, the clearance witness, the checks, export) needs its own guard against the behind one, which is the `Names`/`verdict` machinery multiplied per body; (iii) a node with no earlier value (step 1) needs the stand-in rule anyway, so B has two rules where the recommendation has one; (iv) the stand-ins show at once what was typed (the cylinders grow), which the older body cannot. B is easy to reach later from the recommendation (it adds a drawing), and hard to leave (its guards spread). I lean against it, likely not sure: I did not try it in the app.
- **C. The pending node draws nothing.** The strict reading of "absent". The person loses where the plate is. GQ2 already decided this for a failure, and the reason is the same.
- **D. Keep the run as the unit and land its prefixes**, with the edit's run on a second worker. The boolean then runs twice unless the two runs share work in flight by key, which is Part 1's store; the level barrier and the pending/cancelled conflation stay. It is Part 1 reached by patches.
- **E. Leave the whole window behind, as today.** Coherent as a display rule, but it is the wait Ev asked to end.

## Ratified text I would change

- `GUI-DESIGN.md`, Toolkit: replace "its result is current or absent, never behind" and its first bullet with the rule at the top. The index bullets become instances of it (an index piece reads one body's value and δ).
- `GUI-DESIGN.md` GQ2: "has no value" covers *not yet*, with its own mark; the *Not yet* on progress stays with the doctail row.
- `DESIGN.md` Band 1, "Incremental recompute": "scheduled in deterministic parallel levels" is today's means; the principle is that a result's bits do not depend on the schedule. The resident cache stops being *Not yet*.
- Tracker: `evaluation-has-no-resident-cache` is needed now and should rank with this row.

## For Ev, as I would put it

1. May the window draw, as a result, a body that is not a value of the document the forms show? (Recommended: no.)
2. If no: is a node still being worked out drawn as a failed one is, by its inputs standing in, under a different mark? (Recommended: yes; B is the other answer.)

Part 1 follows from the Wanted line and a disclosed *Not yet*; I would not ask it, only state it.

## What I could not check, and what I assumed

- I did not run the app. The stand-in picture in steps 1 and 4 is argued, not seen. Thirty-six marked cylinders over a blank may read as clutter; that is a question about the mark, not the rule.
- **Keys before values** (likely): `eval/memo.rs` says a key hashes the op, structural parameters, expression values as bits and upstream keys, so a node's key is known before any operation runs and the window knows at once which bodies are already in. If some key reads an upstream *value*, that node's key is known when its input is in, and the rule still holds.
- **Schedule-independent bits** (unsure): the level walk splices each node's K-funnel recordings in `sched.order` at the end of the run. With no "end", a recording has to live with its value in the store and be spliced per reading. I did not trace it.
- **Parts**: an instance's own run is one node's job with a store one level down (`an-edit-throws-away-a-parts-finished-work-when-it-stops-the-run`). Same principle, not designed here.
- **The store's bound** is not designed (the resident-cache row asks for one).
- **wasm**: the inline seam runs one ready node per poll in place of a whole evaluation per poll, which helps it.
- How a failed node's stand-in is picked today, and whether any check reads fewer bodies than the whole product, I did not trace; the table assumes "as a failed stand-in" and "product-wide".
- Feasibility, kept out of the ranking: Part 1 reworks the scheduler in `editor-core/src/eval/mod.rs` and removes much of `evalseam.rs` and `DocSession::land`. It is large.

Brief: no errors found, beyond the premise corrections above. No defects filed off the question.
