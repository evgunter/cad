---
id: the-crossing-proofs-search-runs-away-in-memory-over-a-family
kind: issue
title: Over a family, the crossing proof's search halves a path to f64's floor and logs an escalation at every decide, so a refusing ask exhausts memory
status: dispatched
opened: 2026-12-20
priority: P1
cost: M
branch: embed/crossing-search-ends
---


## Finding (2026-12-20)

From the moving-corner scope measure: branch
`embed/moving-corner-scope-measure` @ `436c2b93c9`,
`moving-corner-measure/` (README, `gdb-oom-backtrace.txt`, `peak-rss.log`,
`instrument5.patch`). Gate `test` env, ε 1e-9, budgets 40 / 65,536,
`Sym<Interval>`, each ask alone under a 10 GB address cap.

**The bodies.** The PR 9639 reviewer's V-notch plate
(`crates/sweep/tests/review_notch_over_a_box.rs` on
`embed/docbox-pair-chart-review-36451b`), clear at every member:
- tip `Right`, `t ∈ [0.45, 0.55]`, with the test-only order-zero switch on
  (`CAD_ORDER_ZERO`, `embed/round-hole-notch-measure`'s instrument4);
- tip `Corner`, `t ∈ [0.5, 0.501]`, with that switch off.

**What happens.** Neither ask ends. Its resident memory climbs to 8.4 GB,
then one 16 GiB allocation fails and the process aborts. The backtrace:
- `alloc::raw_vec::RawVec<geom_core::k_stats::Escalation>::grow_one`;
- `geom_core::k_stats::record_escalation`, from `geom_core::k_stats::decide`;
- `topo::injective::where_it_meets` (`crates/topo/src/injective.rs`), recursing
  more than 40 frames deep;
- reached from `shown_to_cross`.

Uncapped, the same run lost three more asks to the kernel's OOM killer.

**Why.** `where_it_meets` halves the path piece until it is decided past the
band, its value lies within the band, its value spans no more than the band,
or its parameters stop halving. Over a family, the value on a piece stays as
wide as the members' spread. So none of the first three holds, and the search
runs to `f64`'s parameter floor down every branch. Each `decide` it makes is
an undecided reading, and the open frame logs it as an escalation.

**What a probe cap showed.** A test-only switch on the measure branch,
`CAD_WIM_CAP`, gives up a search past 100,000 calls (counted). With it on:
- every ask of the measure ends, peak RSS 0.3–3.4 GB;
- the cap fired 4 to 509 times per ask;
- those asks then refuse at the pair budget.
The cap is an instrument, not the cure: it changes what the search answers.

**What this row asks.** A refusing ask refuses typed, within bounded memory
and time. The crossing proof's search has neither bound over a family whose
members' spread exceeds the band.

**One unit with `shown-to-cross-halves-a-path-without-end-where-a-familys-value-never-narrows`**: the same function and the same runaway, found twice. The rows that item owes are this unit's too.

**Review tier: single, FULL, letter M** (logged before any draw). The search's interval must hold every parameter where the path can meet the carrier: one too small tells a crossing that is not there, and the change is small enough for one reviewer to falsify. (EMBED orchestrator, 2026-12-22)
