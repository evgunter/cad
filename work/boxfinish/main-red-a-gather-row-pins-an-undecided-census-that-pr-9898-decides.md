---
id: main-red-a-gather-row-pins-an-undecided-census-that-pr-9898-decides
kind: issue
title: Main red: with the read door shut, the census of two carried copies apart now finds nothing, where the row pins that it escalates
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10119
priority: P2
cost: E
refs: [the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart, 9898]
---


`editor-core`
`a_gather_carries_its_finished_members::at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart`
(slow set) is red on main: "door shut, apart: the census escalates and
finds nothing definite: []". The census is empty.

**Which merge.** `10736f64a0`, PR 9898 (a turned pin's census over a real
box). Measured, the row alone: green at that merge's first parent
`b9ec77c9eb`, red at the merge.

**It is no defect.** The two copies stand 6 cm apart, and a census that
finds nothing is the right answer; the row pinned that the value alone
could not give it. PR 9898 cancels a circle's radii and an edge's crossing
length where the reading took the box twice, so with the door shut the
margins between copies apart now decide. That those are the readings here
is inferred from the PR, not traced.

**The fix.** The row's `("shut", "apart")` arm expects an empty census, as
`("open", "apart")` does, and its doc says that the shut door still
leaves only undecided findings with the copies in one place (that arm
runs before the red one and passes).
`the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart`
records the shut door's reading as undecided in both places, so it takes
a dated line saying that apart is now decided.

It is not part of
`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`,
which lists this row as untraced.

## Closed (2026-12-23, PR 10119)

The arm expects an empty census, and the row that it cites has its dated
line. The reading is now measured: with only `Span::extent`'s old length
put back, the census apart holds `pm_census_ee_parallel` undecided again
(lower bound zero) and the arm is red.
