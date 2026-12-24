---
id: a-booleans-own-overlap-check-misses-a-run-that-pass-5-reports
kind: issue
title: a boolean's own overlap check reads two line edges on two records by the chain, and misses runs that pass 5 reports
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
refs: [the-line-pair-chain-goes-once-one-record-pairs-read-the-plane-instance]
branch: onecopy/census-line-pairs
---

**Two readings of one question.** Whether two line edges overlap along a
length is asked by census pass 5 and by the boolean of its own bodies. For
two edges on different plane records, pass 5 asks the curve-pair table
(`crates/topo/src/census.rs`, `lines_meeting`). `collinear_overlaps`, in the
same file, asks the census's older chain (`parallel_overlap`) whatever the
records. Its callers are in `crates/topo/src/boolean/`:

- `ops.rs` `no_unjoined_coincidence`, before ∖ reverts an operand part;
- `ops.rs` `coincident_wedges_disjoint`, on every result;
- `fate.rs`, over a dropped face.

**Where they differ.** Two lines that stay within ε of each other over
their whole overlap, where the shorter edge as a whole tilts past `Kε`. The
table reads a run. The chain's parallel screen levers the tilt at the
shorter edge's whole length, reads the two not parallel, and answers that
they do not overlap. The overlap can have any length: PR 10658's review has
one 2.26 million ε long, at `5.7e-8` radians.

## Tried: a boolean that hands such a run back

Run at `f64`, ε = 1e-9, on `8eac18ddcd5`. A block `[-1, 1] ×
[-1, 0] × [0, 1]`, and a prism `0.5` square whose near side leaves the line
`y = 0` at `3e-8` to `1e-2` radians from a corner short of the block's, so
that the two stay within the zero over the whole overlap or a little past
it. Both sides of the line, five height ranges, three operations, both
orders: 16,800 runs.

- **348 unions build a body that holds the run**: two solids, one above the
  block's top and one below it, touching along the overlap. Their materials
  are on opposite sides of the line, so the bodies are right. `1e-2` m of
  overlap at `3e-8` radians is one.
- **Pass 5 does not report it there either.** The union puts the two
  coplanar faces on one surface key, so the pair is on one plane record and
  pass 5 reads it by the chain, a crossing. With its own records each of the
  348 validates clean. Grafted into one body without a boolean, such a pair
  keeps two records and reads as the run.
- **1,720 other runs build or come out empty and clean**; the rest refuse,
  typed. No run handed back a body whose materials overlap along such a run.
- Seen beside it: of a pair stacked so, `union(b, a)` builds and `union(a,
  b)` refuses `CurvedPierceUnsupported`, though every face is a plane.

So no wrong body is known. What is known is that
`coincident_wedges_disjoint` never read the wedges of those 348 lines.

**To do.** Read a pair on two records through `lines_meeting`, as pass 5
does; nothing about that waits for PLANAR. A pair on one record, the 348
among them, follows with the parked row in `refs`. `collinear_overlaps`
needs the run's ends, which the table does not give: `ee_overlap_span` is
how pass 5 has them.

**Done when** `collinear_overlaps` and pass 5 answer one way for every pair
on two records, with a row on the class above.
