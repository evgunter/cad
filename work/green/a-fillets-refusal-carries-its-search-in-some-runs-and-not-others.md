---
id: a-fillets-refusal-carries-its-search-in-some-runs-and-not-others
kind: issue
title: certify_reads_review's corpus row fails in some runs: a fillet's refusal carries its search in one of two evaluations and not in the other
status: open
opened: 2026-12-24
priority: P2
cost: M
---


`viewer::all certify_reads_review::the_corpus_answers_as_a_run_from_nothing`
(`crates/viewer/tests/certify_reads_review.rs:604`) fails on `die_fillet`
in some runs, on main too:

- main at `e8d662c96`, a clean checkout: fails at step 5.
- `doors/author-a-sweep` with that main merged: fails at step 4 in a run of
  the whole suite, and passes when run again with 21 others.
- The same branch over main at `3f11449ae`: passes.

In the failure at step 4 the two answers differ in one thing: the refusal
`FaceClearanceUncertified` has `search: None` in one, and in the other
`search: Some(Search { built: Some(0.000499), tries: 1, edges: 12,
through: true, .. })`. The document has no path in it. So one evaluation
ran the fillet's search and the other did not. What decides that (a
budget, or a memo that another thread fills) was not looked into.
