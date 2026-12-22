---
id: tier-3-reads-a-crease-outside-the-cells-range
kind: issue
title: tier 3's crease check reads the whole carrier or net, not only the cell's range
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [tier-3-refuses-a-carrier-with-an-interior-c0-knot]
---

Check 1's crease reading (`crates/topo/src/validate.rs:8334`, `curve_crease_errors`, and `:8304`, `surface_crease_errors`, PR 8861) names every interior crease run of the whole carrier's or net's knot vector (`knot_creases`, `:8289`). It does not read the cell's range: an edge's `curve.params()` (`(t0, t1)`, as `:8564` reads it for check 2), or the part of a face's chart its loops bound. A carrier whose crease lies outside `[t0, t1]`, or a net whose crease line misses the trimmed face, is refused although the cell itself is C¹.

That is stricter than the rule the check cites. The variant docs (`validate.rs:1253`, `:1273`) and `boolean/edge_join.rs:79` say "C¹ by its knot structure strictly inside its cell"; DESIGN `[topology]` itself (`docs/DESIGN.md:1260`) says "where a face or edge carrier is not C¹ by its knot structure", without the range. No producer is known to mint such a carrier or net today: an edge trimmed from a longer spline, or a face cut from a creased net away from its crease, would be the first.

Fix: read an edge's crease runs only strictly inside `(t0, t1)`, and decide what a face's cell is for this read (the loops' parameter box is a cheap over-approximation that never refuses less than the exact trim would; the exact read tests each crease line against the face). Or, if the whole-carrier reading is the intended contract, say so in the variant docs and drop "strictly inside its cell" there.
