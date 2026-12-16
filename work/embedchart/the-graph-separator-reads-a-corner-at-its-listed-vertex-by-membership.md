---
id: the-graph-separator-reads-a-corner-at-its-listed-vertex-by-membership
kind: issue
title: The graph separator reads a corner at its listed vertex by membership, where the vertex's end tolerance and the corner's residual can sum past the order-zero concession
status: open
opened: 2026-12-16
priority: P2
cost: M
---


## Finding

Found by review A of PR 9461 (MINOR-1), first named by designer 1 off the keel question (`notes/design-keel-1.md:78` on `embedchart/design-keel-1`: "the conic-end concession is the same hazard at ε").

- **Where.** `sign_on`'s `Zero::Point` arm (`crates/topo/src/injective.rs:18836`): under the graph separator (`graphs_of`, `injective.rs:21560`), a corner at the listed vertex is read zero by membership. Every other separator reads it by `ψ`'s value at the corner as presented, within ε (PR 9461). The graph's `ψ` has no closed form (`Psi::value` answers `None`), so the value reading is not available to it as built.
- **Why it is not the clause's concession.** The graph vanishes exactly on the carrier at the arc's end parameter. V's stored point lies off it by up to the edge's certified end tolerance, and the corner the partner presents may sit off V's stored point by V's residual on the partner's carrier. Membership sees neither, so the two can sum. DESIGN's "A side, and the order it is read at" concedes the crossing held within ε on its own, "not summed" with the vertex's error. A misread within the sum, over `ψ`'s lean across the partner, is outside that.
- **No witness.** No measured body reads a false certificate through it. The module docs state the sum ("A corner at a listed vertex").

## What would fix it

Read the graph's corner by value as the other separators do: `ψ = h(p) − γ(s(p))` at the presented corner, `γ` the edge's graph read at `s(corner)` inside its piece (or its extension's slope bound past it), over the gradient norm the graph already encloses (`Psi::gradient_norm`'s graph arm). Then decide it within ε. Re-measure what the one-shared-vertex arm certifies under the graph (the census door on the corpus witnesses that reach `graphs_of` at a vertex alone).
