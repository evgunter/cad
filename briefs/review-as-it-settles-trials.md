# Full review: an act that was tried is pressed for nothing (`ux/as-it-settles-trials`)

Read `briefs/review-common.md` first. Then read what this is built on: `crates/editor-core/README.md` ("Results that outlive a run"), the head of `crates/editor-core/src/eval/kept.rs`, and the body of PR 10917, which is on main. The row it closes is `work/ux/pressing-an-act-that-was-tried-works-it-out-again.md`.

## What it is for

A control that offers an act tries it first, on a scratch copy of the document, to learn whether the act would land and what it would leave wrong. Until now the trial's results were dropped, so pressing the act worked the same operations out again: on a plate with three slow cuts, about 17 s of boolean per act. A trial also started again what a run of the document was still making. Now a trial is a run over the document's kept results (`KeptResults`) of a kind of its own (`RunOf::Trial`), and so is each round of a takeover.

**It was first written for a store that weighed what it held. The store now counts states** ("what the last three committed runs used, and one version more of each node"). So look hardest where the two rules meet.

## Claims to break

1. **A press after its trial works out nothing.** For each kind of act that a control tries: into the product, out of it, a combine, an accept of a part's new version, a takeover with rebinds, one that writes several edits. Do the trial and the press mint the same node ids and the same content keys? Where they do not, the claim fails without a sound: name each act for which it does.
2. **A press while its own trial works waits for that one**, and one while another act's trial works waits for nothing.
3. **A trial moves nothing that an undo or a redo finds**, whatever the order: trial, edit, undo; edit, trial, undo, undo; a drag with trials between its steps; a trial that ends after the run that replaced it began.
4. **What trials leave is bounded.** A trial can make nodes that the document never gets, under ids that no later run asks for. "One version more of each node" bounds nothing there. Try a hundred acts in a session where none is pressed, and count what is held. Then edit, and count again.
5. **A trial takes no place that a run of the document needs.** At most two versions of a node run at once for the document, with one more for a trial. Look at a trial's step that a document's run then waits for, and at one that a document's run began and a trial waits for: what does each count as, and after a cancel of either?
6. **A canceled trial stops nothing of the document's, and a canceled run no trial's.** They share the steps that they wait for. Pressing an act cancels the trials beside it: is the pressed one's own trial canceled too, and what has the press then?
7. **The window waits for no trial.** A press takes over an answer that the trial has; a takeover was on the window's thread. Drive a press while a slow trial runs, and time the frame.
8. **Which answers are the same.** `a_run_over_a_memo_is_the_run_from_nothing` draws trials among its runs. Run it with more seeds than the committed ones, and say how many.

## Your judgement

- Is there a simpler rule than a third kind of run? A trial as a preview that is not the newest, say, or the trial's evaluation handed to the press as it is. Say what each would lose.
- Can each new row go red? Put in each breakage that the PR's body names, and one of your own.
- Does `kept.rs` still read as one rule, stated once?
