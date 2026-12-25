---
id: a-landing-during-the-display-fit-loses-the-budget
kind: issue
title: A run that lands while the display budget is being fitted discards the budget for good, so a dense document is then built at the unbudgeted δ
status: open
opened: 2026-12-25
priority: P3
cost: E
---

**What.** `ViewerApp::sync_scene` (`crates/viewer/src/app.rs:1725`)
clears `fit_delta` when it SUBMITS the fit. `take_fit`
(`crates/viewer/src/app.rs:1637`) then drops an answer whose generation is
not the landed one, or whose requested δ is not the one in force, and only
the `NoProduct` refusal puts `fit_delta` back. So where a newer run of the
same document lands before the answer does, the answer is dropped and
nothing asks again: `fit_delta` stays false until another document
replaces this one.

**Why it matters.** The document is then indexed and drawn at the δ in
force, which is the starting δ or the last document's, with no budget and
no badge. That is the build that the comment at the submit says is "never
paid for, only avoided". The fit takes longest on the dense documents that
the budget is for, so the window is widest there: open one, and make an
edit or undo before the picture appears.

`take_fit`'s doc gives the reason for dropping the answer ("a document
nobody is looking at"), and that holds for the answer. It does not say the
ask is spent with it, and `fit_delta`'s doc says that it is cleared "the
moment it is spent".

**Fix shape.** Put `fit_delta` back where the dropped answer is the one
last asked for (`fit_asked == Some(done.generation)`) and the generation
is what mismatched, as the `NoProduct` arm does. `set_delta` sets
`fit_asked` to `None`, so a δ that the person typed still wins. A stream
of edits then asks once per landing, and the picture waits on each fit:
`fit_refused`'s doc records that cost for its own case, so weigh it here.

**Not verified.** Read from the code (2026-12-25), and not run. No test
was found that lands a second run during a fit;
`a_fit_refused_for_want_of_a_product_is_asked_again_of_the_next_landing`
covers the `NoProduct` arm alone.
