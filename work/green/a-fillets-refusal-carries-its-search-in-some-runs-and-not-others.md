---
id: a-fillets-refusal-carries-its-search-in-some-runs-and-not-others
kind: issue
title: certify_reads_review's corpus row fails in some runs: a blend's refusal carries its search in one of two evaluations and not in the other
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-25
pr: 11111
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

**A chamfer too**: the review of PR 10516 saw the row fail on
`die_chamfer` at step 3 (`doors/author-a-sweep` at `395df3c78`), again
with `search` present in one answer and `None` in the other. So it is the
blend's search, and not the fillet's.

**A seed that fails every time** (2026-12-25, main at `3ce352c8986`, before
the viewer kept results between runs): `CAD_FUZZ_SEED=0x4827cf5551faae6a`
fails at `die_chamfer`, step 5, in each run. So what decides it is in the
drawn edits, and not in the threads alone.

**Closed by PR 11111.** The row compared two questions: the certify door's run asks
no refused blend for a size that builds (`Stop::options`), and the row's run from
nothing did. The seed only decided whether an edit made a blend too big.
