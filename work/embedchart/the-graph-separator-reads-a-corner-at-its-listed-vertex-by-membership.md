---
id: the-graph-separator-reads-a-corner-at-its-listed-vertex-by-membership
kind: issue
title: The graph separator reads a corner at its listed vertex by membership, where the vertex's end tolerance and the corner's residual can sum past the order-zero concession
status: closed
closed: 2026-12-16
pr: 9466
branch: embedchart/graph-corner-value
opened: 2026-12-16
priority: P1
cost: M
---


## Finding

Found by review A of PR 9461 (MINOR-1), first named by designer 1 off the keel question (`notes/design-keel-1.md:78` on `embedchart/design-keel-1`: "the conic-end concession is the same hazard at ε").

- **Where.** `sign_on`'s `Zero::Point` arm (`crates/topo/src/injective.rs:18836`): under the graph separator (`graphs_of`, `injective.rs:21560`), a corner at the listed vertex is read zero by membership. Every other separator reads it by `ψ`'s value at the corner as presented, within ε (PR 9461). The graph's `ψ` has no closed form (`Psi::value` answers `None`), so the value reading is not available to it as built.
- **Why it is not the clause's concession.** The graph vanishes exactly on the carrier at the arc's end parameter. V's stored point lies off it by up to the edge's certified end tolerance, and the corner the partner presents may sit off V's stored point by V's residual on the partner's carrier. Membership sees neither, so the two can sum. DESIGN's "A side, and the order it is read at" concedes the crossing held within ε on its own, "not summed" with the vertex's error. A misread within the sum, over `ψ`'s lean across the partner, is outside that.
- **No witness when filed.** No measured body read a false certificate through it, and the module docs stated the sum ("A corner at a listed vertex"). PR 9466 later built a presentation-level witness, and still no body (Closed, below).

## What would fix it

Read the graph's corner by value as the other separators do: `ψ = h(p) − γ(s(p))` at the presented corner, `γ` the edge's graph read at `s(corner)` inside its piece (or its extension's slope bound past it), over the gradient norm the graph already encloses (`Psi::gradient_norm`'s graph arm). Then decide it within ε. Re-measure what the one-shared-vertex arm certifies under the graph (the census door on the corpus witnesses that reach `graphs_of` at a vertex alone).

## Closed (2026-12-16, lane `embedchart/graph-corner-value`)

The graph reads a corner at its listed vertex by value, as every other separator does (DESIGN's "A side, and the order it is read at"). No separator reads a corner by membership.

- **The reading.** `Psi::Graph` carries a root: the carrier's point at V's end parameter, held to the piece (the piece's middle where no vertex is listed). `Psi::corner_value` reads `ψ` at the presented corner off it (one entry point for every separator), `m·w − (t·w)·slope` with `w = corner − root`. By the mean value theorem that encloses `ψ` wherever `γ`'s slopes lie in `slope`, on the edge's own piece and its extension. `sign_on`'s `Zero::Point` arm divides it by `Psi::gradient_norm` and decides it within ε through `is_zero` (whose `decide` asks `is_certified()`). The listing test stays.
- **Measured** (census door, `TMP_GATE`, on `embedchart/graph-corner-value-measure`, topo lib, membership vs value in one build): 1554 asks each way, 1530 `Embedded` / 24 `Crosses`, identical test by test. No body reaches the graph's corner arm at a listed vertex: its 1122 reaches are unit rows, all but 7 with the vertex unlisted, and in those 7 (three rows) the value reads `|ψ| ≤ 3.3e-16` and decides zero as membership did.
- **Not closed: the run case.** Where the graph runs on along a next edge, `γ` is not shown to be continuous at `s(V)`. On the run's side of V the value reading therefore holds the corner only to within the step there, as membership did. Filed P1: `the-graph-separators-corner-value-on-a-run-is-not-shown-across-the-junction`.
- **Rows.** `a_corner_point_is_read_zero_by_its_value_off_the_graphs_root` (the value reading, `|m|` 1e-3 to 1e3, the slope read, `trv`, the listing) and `a_corner_crossing_the_disc_off_the_graphs_vertex_is_not_parted` (the witness: a quadrant crossing the disc 2ε off the vertex, parted under membership).

