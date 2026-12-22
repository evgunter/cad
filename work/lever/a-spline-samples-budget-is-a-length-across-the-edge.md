---
id: a-spline-samples-budget-is-a-length-across-the-edge
kind: issue
title: a spline lane's per-sample budget is a length across the edge, and which one is README Open item 1's question
status: open
opened: 2026-12-19
priority: P3
cost: M
---


Filed by the ONEROUND orchestrator from the design fork on the definite-sign scoping's §5 Q2 (`[ev]` PR 9594; the designers' reports are on `analysis/design-fork/oneround-sine-claim`). Cut from the row `spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter`, which lands the tube check and not this.

**What it is.** Each spline lane reads transversality at its samples (`crates/geom-brep/src/certify.rs`, the residual × NURBS lane, `extent = edge_extent_inf(&spec.carrier, t0, t1)`; `crates/geom-brep/src/edge_nurbs.rs`, `nurbs_pair_feet` and `row_transversality`). A sample's definite sine licenses the residual-to-distance conversion: a point within ε of both walls is within ε/sine of the curve. That distance is held against a budget, `point_arm(κ, extent)`, read from below. Under PR 9594's clause it is a licence, not a claim: it proves nothing about any point but the sample.

**The question.** What length is the budget? The displacement it holds, ε/sine, lies across the edge, in the edge's normal plane, so the budget is a length across the edge, capped by `1/κ`. Two readings remain, and the fork did not choose between them:
- **along the edge:** the curve pinned across to ε/sine must stay shorter than the edge for it still to be this edge (the planar corner's argument, "a length at which this is still a corner");
- **across the edge:** how far the faces run across the edge at the sample, which ties the length to the faces. That is README Open item 1 (`crates/geom-core/README.md`, "Open": what a dihedral along a curved edge holds each face against).

The span's reach from the sample (PR 7661's rule) and the span's diameter both run along the edge, and differ by at most 2.

**Why nothing waits on it.** A budget decides which edges admit, not soundness: no length proves a claim. Whole-span transversality is the tube's, and the row above checks that. Settle this with README Open item 1.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
