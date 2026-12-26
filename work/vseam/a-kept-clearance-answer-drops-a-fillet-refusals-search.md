---
id: a-kept-clearance-answer-drops-a-fillet-refusals-search
kind: issue
title: A clearance answer kept through an edit tells a fillet's refusal without the search that a fresh run reports
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-25
pr: 11111
---

`certify_reads_review::the_corpus_answers_as_a_run_from_nothing` (`crates/viewer/tests/certify_reads_review.rs`) fails with `CAD_FUZZ_SEED=0x980f8f64007e615e` at `die_fillet: step 3`. Run on main `cc38bd4ea` by the unit `doors/lists-keep-their-entries`, which met it first on its own branch.

The two answers differ in one field. The fillet's refusal is `BlendToldAt { error: FaceClearanceUncertified { .., fit: Some(ClearanceFit { .., search } ) } }`. The kept answer has `search: None`, and the run from nothing has `search: Some(Search { apart: false, built: Some(0.0134), tries: 1, edges: 12, through: true, .. })`.

Not traced further: whether the kept run skipped the search or its record was dropped. The seed is random on each run, so the test is red only sometimes.

**Closed by PR 11111.** The row compared two questions: the certify door's run asks
no refused blend for a size that builds (`Stop::options`), and the row's run from
nothing did. The seed only decided whether an edit made a blend too big.
