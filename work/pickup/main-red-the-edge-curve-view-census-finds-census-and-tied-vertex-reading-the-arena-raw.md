---
id: main-red-the-edge-curve-view-census-finds-census-and-tied-vertex-reading-the-arena-raw
kind: issue
title: Main red at 1c22b9c7ec: live's view census finds census.rs curved_edge_at and tied_vertex.rs leaving reading the curve arena raw
status: closed
opened: 2026-12-05
priority: P2
cost: E
closed: 2026-12-15
---


Found by PR 7262 (`oneround/turn-lever`): its hosted `test (kernel)`
(run 47440370502, on GitHub's merge into main `057f3b2f6c`) was red on
this row, and it is red the same way on a clean build of main's tip.

## Measured

On main `1c22b9c7ec`, `cargo nextest run --profile ci
--ignore-default-filter -p topo` (default ε, and at 1e-12 alike),
`live::tests::production_reads_an_edges_curve_only_through_the_view`
panics at `crates/topo/src/live.rs:2526`:

    an edge's curve is read through `EdgeView` (`Body::edge`, `proven_edge`,
    `linked_edge`, `edge_views`); a raw read is listed here only for a reader
    that reports its own miss:
    topo/src/census.rs:6723 (`curved_edge_at`) reads the curve arena raw (`get_curve_geom(`)
    topo/src/tied_vertex.rs:66 (`leaving`) reads the curve arena raw (`get_curve_geom(`)

The two `work/walks/` rows on edge-to-curve reads
(`edge-carrier-walks-and-tag-matches-outside-the-one-door`,
`topo-internal-stored-curve-ladders-can-read-through-body-stored-curve`)
are closed, and no open row names these sites. No cause is measured
here: which merges added the two reads is open.

## Done when

Each site reads the edge's curve through `EdgeView`, or is on the
census's `RAW` list with the miss it reports, and the row is green on
main.

## Closed

2026-12-15, by PICKUP. Re-read on main `80508e943a` (hosted probe run 49569272899). `tied_vertex.rs`'s read is gone from main. The census names two sites:
- **`topo/src/boolean/slit.rs` `disc_loop`: now through the view.** It already resolves its half-edge and edge with `proven` (a miss is a kernel bug), so its curve is read as `body.proven_edge(half.edge).certified()`. Null scaffolding still refuses as `JoinDesync` ("a closed edge's ring has no carrier"). Only a dangling curve link, a kernel bug by the same rule, now panics naming the link, where it was a desync.
- **`topo/src/census.rs` `curved_edge_at`: on the census's `RAW` list.** The census reads bodies tier 1 has not vouched for, and this reader reports its own miss: an edge or a curve it cannot read is `WedgeRefusal::Unread(edge, Curved(Unreadable))`. That is the list's stated class, beside `census/curved.rs`'s `read`.
