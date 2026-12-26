---
id: a-checks-refusal-discards-every-residents-findings
kind: issue
title: A check's refusal discards every other resident's findings
status: open
opened: 2026-10-30
priority: P2
cost: M
design: true
---


Found by the review of #6081 (the `unused` check), which pins today's behaviour as `intent_unused_check::a_product_refusal_discards_the_unused_findings`.

`run_checks_at_rest_on` (`crates/editor-core/src/checks.rs`) returns `Err` for the whole report as soon as one enabled resident cannot run:

- `connectedness` and `chart_coherence` each read `ev.usable(placement)` and refuse `ChecksError::Placement` on the first placement that did not evaluate;
- `unproven-coincidence` and `at-rest` refuse `ChecksError::Product` when the product does not gather.

Every finding the other residents already produced goes with it. The `unused` check reads only the recipe and has an answer on every document, yet under the default configuration a document whose product refuses (a mate naming no face) reports nothing of its unused named parameter; with the subject-reading residents `Off` it does. The registry's ordering (`CheckId::ALL`) decides only which refusal is reported, not whether findings survive.

The question is the report's shape: whether a resident's refusal becomes a per-resident entry beside the others' findings (a report that says "connectedness could not run: …" and still lists what `unused` found), or whether the all-or-nothing `Err` is the intended posture (`ChecksError` documents itself as "the checks could not RUN"). The viewer's Checks window shows the refusal alone today.

- 2026-11-21 (TESSLIE) — the chart-coherence examination is retired: `work/tesslane/chart-coherence-ships-off-and-nothing-schedules-turning-it-on.md`. `chart_coherence` is no longer one of the residents that refuse `ChecksError::Placement`; `connectedness` still does.

## Read 2026-12-26 (nothing run)

Which refusals can become per-resident, from `run_checks_at_rest_on`
(`crates/editor-core/src/checks.rs`):

- Three `Err`s come before any resident runs: the two `mispaired` pairings,
  and `ChecksError::Placement` where `ev.partial()` is set. They are about the
  whole input, and no finding exists yet to lose.
- Three belong to one resident: `pieces::connectedness(..)?`, and the
  `Subject::Unavailable` arms of `UnprovenCoincidence` and `AtRest`. The last
  two return the same `ChecksError::Product`, so per-resident entries would
  carry one refusal twice unless it is held once.
- `unused` runs after `connectedness`, so a placement refusal there stops it
  from running at all, where a product refusal discards what it found.
- `run_checks_on` adds a further one, `ChecksError::Canceled` from the door's
  `job.run`, which also drops the finished report.

`ChecksReport` already lists residents by outcome (`skipped`, `pending`), so a
"could not run" entry has a neighbour in the shape. The fork is unanswered.
