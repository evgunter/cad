---
id: a-booleans-own-overlap-check-misses-a-run-that-pass-5-reports
kind: issue
title: a boolean's own overlap check reads two line edges on two records by the chain, and misses runs that pass 5 reports
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [the-line-pair-chain-goes-once-one-record-pairs-read-the-plane-instance]
branch: onecopy/census-line-pairs
closed: 2026-12-24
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

## What it reads now

`census.rs` `edges_overlap` is the one answer to "do these two line edges
overlap along a length". `collinear_overlaps`, `line_holds_another_edge`
(the sliver's reading) and `line_overlap` (the tied corner's, check 9's and
the wedge backing's) all ask it. A pair on two plane records is read by the
curve-pair table, through the pose of the two lines and not through the
whole meeting: an end of one edge near the other leaves a meeting undecided,
and says nothing about an overlap. A pair on one record, the 348 among them,
keeps the chain and follows with the parked row in `refs`.

`line_holds_another_edge` also answers past a pair it cannot read, where
another edge overlaps for certain. It refused at the first such pair.

Over a box the answer is every member's (`pose::run_left_open`). The whole
meeting does not have that yet:
`a-meeting-over-a-box-decides-no-run-where-a-member-shares-one`.

**What it changed, measured** (`f64`, ε = 1e-9, before and after on one
build):

- The 16,800 runs above: nothing. Their pairs are on one record.
- The same solids turned about the shared edge, so that no face of one is in
  a plane of the other: every union, intersection and difference is the
  same, the unions that build two solids with the run among them. Their
  wedges are now read, and pass.
- A box less such a union: 386 runs refused already, at the finish
  (`ResultInvalid`, overlapping wedges). They now refuse
  `Revert` on operand B, before the reversal is made, as the same solids with
  no tilt always have. That is right: the reversal pairs the run's four sheets wrongly.
- A thin rod less such a union: refused at the finish (`ResultInvalid`), and
  now refuses the overlap of the wedges (`LineWedges`), 308 scenes of the
  review's.
- A few operations that the chain left undecided (`LineEdges`: the turn is in
  the band over the shorter edge) now build two solids: 4 unions and 3
  intersections of such a union with a rod, in the review's scenes. Eight such
  intersections built again: each passes both validators, and its volume is
  its two parts', cut separately, to 2e-12.
- The `topo` and `sweep` suites: no test turns. In one test
  (`bricks_a_hair_apart_on_one_line_escalate_with_the_move_that_builds`) an
  undecided pair names another predicate, under the same decision and lever.

**Rows.** `census::shallow_runs::every_reader_of_an_overlap_reads_the_shallow_run_on_two_records`,
`census::segment_fuzz::two_segments_overlap_exactly_where_their_meeting_is_a_run`,
`…::an_end_in_the_gap_leaves_no_overlap_undecided`,
`…::a_pair_the_table_refuses_can_still_not_overlap`,
`…::a_box_and_its_members_read_one_overlap`,
`…::a_box_that_holds_a_run_and_a_crossing_reads_undecided`,
`…::an_overlaps_reading_logs_its_escalation_and_no_verdict`,
`census::shallow_runs::an_undecided_edge_leaves_the_line_held_by_another`, and
`a_doubled_line_does_not_revert::a_brick_balanced_on_an_edge_at_a_shallow_angle_is_refused_its_revert`.

The pair that builds in one order alone has a row of its own:
`a-union-of-two-stacked-prisms-builds-in-one-order-and-refuses-the-pierce-in-the-other`.
