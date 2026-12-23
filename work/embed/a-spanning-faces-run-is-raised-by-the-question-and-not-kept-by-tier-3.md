---
id: a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3
kind: issue
title: A spanning face's run is raised by the question and not kept by tier 3
status: closed
opened: 2026-11-30
priority: P2
cost: M
pr: 8634
branch: embed/contact-depth
closed: 2026-12-15
---


## What is so

Tier 3 keeps each face's run from each of its edges as the face's
boundary stations read it (`topo::Tier3Facts::edge_run`,
`WedgeReach::run_from_edge`). A face that spans the closed curve one of
its edges lies on (a disc on its rim, a cap, a tilted cut) has every
station on that curve, so that run is a rounding. The embedding
question raises it where it reads the facts
(`crates/topo/src/injective.rs`, `Facts::of`, by
`wedge_reach::spanned`: the curve's distance from its own centre line,
where the face's whole boundary crosses a half-plane on that line an
odd number of times). So a disc's run has two homes: the verdict holds
the stations' value, and the question's reading holds the lever.

## Why it is not moved into tier 3

It was, on PR 7666's fix pass (review item G), and taken back. Moved
into tier 3 the crossing count runs `decide` at the body's scalar, at
`self_intersection_spans`, over 64 pieces of every boundary edge of
every face with an edge on a closed oval. At the symbolic scalar those
reads freeze, and
`sweep::all mass_props_are_thread_count_invariant::the_walk_matches_the_serial_walk_at_one_and_four_threads`
goes red: "sym_arc_loft validate_geometric: 1432 of 2217 contradiction
checks saw a whole form, under the floor of 4/5" (`checks_frozen:
785`). Measured on `embed/verdict-read`: green in the slow set at
`0926a9fe67` (before the move), red at `5703bbb90f` (after it) and at
`d8d0e71836` (after it, on the landing tip `5285a2d569`), with the same
counts.

The move is right in principle: the verdict's run should be the run.
What blocks it is the cost at a symbolic scalar. One way through, not
built: read the count's sides by the enclosure's bounds with no funnel
(no symbolic check), which needs `Decide + Bounds` on `WedgeReach`'s
readers, a bounds-allowlist marker and an endpoint-census entry, and
withdraws `self_intersection_spans` as a decided name.

The run's recipe itself is under question (PR 7673, what
`[topology.tiers]` means by a face's run); this row waits on that.

## 2026-12-15: closed as moot (`embed/contact-depth`, PR 8634)

The embedding question reads no run. PR 8634 removed its last readers
of one (`extent_of`, the test-only `parts`, the question's kept
`edge_runs`/`vertex_runs`) and, with nothing left to raise,
`wedge_reach::spanned`, `self_intersection_spans` and its fuzz row. No
reading of the question raises a spanning face's run, so there is no
raise to keep in tier 3 or anywhere else. What tier 3 still computes of
the runs is filed on its own (`work/embed/tier-3-computes-face-runs-no-production-code-reads.md`).
