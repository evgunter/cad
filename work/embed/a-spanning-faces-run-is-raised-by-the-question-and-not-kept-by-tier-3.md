---
id: a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3
kind: issue
title: A spanning face's run is raised by the question and not kept by tier 3
status: parked
opened: 2026-11-30
priority: P2
cost: M
blocked_on: [no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question]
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

## What an edge's class reads (2026-12-24)

PR 10099 reads an edge's class over the narrower face's run, so a disc's run
of 0 came to matter to tier 3 itself: a rim's class was decided one way at
`f64` and another over a box. The class's reader now raises the run of a face
that the edge's own conic bounds whole (`EdgeReach::spanned_run`,
`crates/topo/src/wedge_reach.rs`). It knows such a face by the body's
structure: one loop, each edge used once, one other surface past all of them,
and a plane and a cylinder, a cone or a sphere for the two. So it asks no
count and freezes nothing. Both raises read the length from one place
(`oval_run`).

**What is left of this row.** The count (`spanned`) still answers for the
faces that rule does not know: a rim on a torus or a spiric, one whose edges
border several surfaces. And `Tier3Facts::edge_run` still keeps the stations'
value for every face. It could take the rule's raise as it stands; that
moves what the question is handed, and is not done here.

## Parked (2026-12-24, tracker clean-up)

On `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`: it takes out the kept runs and the raise that this row would move. Read this row again when that lands, and close it if nothing is left of it.
