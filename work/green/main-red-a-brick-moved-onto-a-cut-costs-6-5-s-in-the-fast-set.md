---
id: main-red-a-brick-moved-onto-a-cut-costs-6-5-s-in-the-fast-set
kind: issue
title: main-red: a brick moved onto a loft's cut costs 6.5 s in the fast set, whose bar is 1 s
status: closed
closed: 2026-12-26
opened: 2026-12-26
priority: P1
---


`sweep::all a_brick_through_what_a_cut_took_from_a_loft::a_brick_moved_onto_a_cut_whose_edge_is_not_shown_one_arc_is_a_limit`
(`crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs:592`) runs
in the fast set and costs 6.487 s there, scaled to the median runner (7.947 s
alone on one at 1.225x, 14.293 s in the parallel pass). `check-fast-set-times`
fails `test (kernel)` on it at the default ε.

Seen on the run of `7ac220e4672` (PR 11611), which touches demos and two test
comments of the kernel only. Every other slow row of the same file is in the
slow set (`.config/nextest.toml`, "a_brick_through_what_a_cut_took_from_a_loft"),
and this one, added by `e0df25ea267`, is not. It fails the job of each PR
whose diff runs sweep's tests.

**Cure**: add it to the slow set with the others, or make it faster. The entry
that the check asks for:
`binary_id(sweep::all) & test(=a_brick_through_what_a_cut_took_from_a_loft::a_brick_moved_onto_a_cut_whose_edge_is_not_shown_one_arc_is_a_limit)`.

## Closed (2026-12-26)

Moved to the slow set beside the file's other rows in `.config/nextest.toml` (7.9 s alone on a hosted runner at 1.225x the median, 6.5 s scaled), by GREEN.
