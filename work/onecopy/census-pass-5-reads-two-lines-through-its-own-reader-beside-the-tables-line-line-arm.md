---
id: census-pass-5-reads-two-lines-through-its-own-reader-beside-the-tables-line-line-arm
kind: issue
title: census pass 5 reads two line edges through its own reader beside the curve-pair table's LineLine arm
status: closed
opened: 2026-11-22
priority: P1
cost: M
branch: onecopy/census-line-pairs
closed: 2026-12-24
pr: 10658
---


Found by the PLANAR weighing (fork log row 299, 2026-11-21), filed by
PROFILE's cut of the plane ruling (PR 7290), on ONECOPY as PROFILE's log
of 2026-11-21 directs. Read, not run.

**Two readings of one question.** Tier 3′'s pass 5
(`crates/topo/src/census.rs` `sweep_edge_edge` → `pair_edge_edge` →
`ee_meeting`, near :5188–5290) decides where two line edges' interiors
meet through its own chain: the parallel screen `parallel_reading`
(:5472), the crossing `crossing_reading` (:5821), the collinear arm
`collinear_overlap` (:6154) and `settle_in_band` (:5440). The curve-pair
table answers the same question in `geom_brep::curve_pair::pose`
`line_line` (`crates/geom-brep/src/curve_pair/pose.rs` :1489: `route`'s
parallel and gap arguments, the tilt, the offset, `one_line`), which pass
5′ already reads for every pair with a curved side
(`census::curved::interiors_meeting` → `meet`). Two line edges in pass 5
and a line against an arc in pass 5′ are therefore read by two different
rules in one census.

**Scope against PLANAR.** PLANAR's
`the-census-reads-one-plane-records-pairs-through-the-plane-instance`
moves pass 5's pairs on one plane record onto the plane instance (C5,
PR 7290). This row is the rest: two line edges on different records,
which are a curve pair for `meet` and should read its `LineLine` arm
rather than pass 5's chain. Whether pass 5's `Meeting::Overlap` margin
and its region-door lane (`ee_crossing_lane`) read anything `meet`'s
answer does not carry is the first thing to check.

**Not measured:** whether the two readings disagree anywhere.

## Measured, 2026-12-24: the two readings disagree

Probe commit `797e9c8fd9` on `onecopy/census-line-pairs` (over main
`8636efbd3`), taken out by the commit after it. Seeded random segments
near the band at ε = 1e-6 and 1e-9, at `f64` and `Interval`, with an
exact oracle for distance; and both readings logged at each caller of
`ee_meeting` over the topo and sweep suites (ci profile).

**The two rows where the chain was right are the table's now**
(`curve_pair/pose.rs` `beside`, PR 10373). What is left differs where
the table is right, or neither is.

**No definite answer of either reading was false about distance.** They
differ in which entity owns a meeting, in runs, and in what they leave
undecided:

| Chain | Table | Where | Right |
| --- | --- | --- | --- |
| crossing | none | a shallow crossing an end rests beside (493 draws at `f64`) | the table: C5 gives it to the end, and a vertex event was always there |
| overlap | none | a short span along a long one that leaves it | **the chain**: `the-curve-pair-line-arm-gives-a-run-along-a-short-span-to-its-end` |
| overlap | escalates | the long span leaves by 1–20 ε, or the overlap is 10–20 ε long | the chain: `the-curve-pair-line-arm-escalates-where-two-spans-share-only-an-end-or-nothing` |
| none | escalates | a bend of 1–10 ε at a shared vertex; lines 10–12.8 ε apart | the chain: `the-curve-pair-line-arm-escalates-where-two-spans-share-only-an-end-or-nothing` |
| none | escalates | an end of one edge in band of the other's line | neither: passes 1 and 2 escalate the body already |
| escalates | none or crossing | an end's meeting with its span in band; long or far `f64` poses that the chain's charge leaves open | the table |
| crossing | escalates | an end in band of the other edge; long or far `Interval` poses | neither |

**In the suites**, 272 logged pairs in 18 tests disagree, 228 of them
in pass 5 on different records. With every different-record
pair answered by the table (`CLP_TABLE=1`), 17 of the 18 tests pass, and
`census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug`
loses four `CensusRead::EdgesSpan` findings on a body refused either way.
No suite body holds the silent class on different records. The one-record
body that holds it is in `the-curve-pair-line-arm-gives-a-run-along-a-short-span-to-its-end`.

**What the pass reads that `meet` does not carry:** the overlap's
span (from `ee_overlap_span`, by value), and the margin of the lines' gap
(the table gives the first edge's own margin at the point). The region
door, the records and the declared pairs are read after the meeting, from
its point, and neither reading takes them.

**Nothing can be deleted until PLANAR's row lands**: pairs on one record
and the siblings that read the same chain (`line_overlap`,
`collinear_overlaps`, `line_holds_another_edge`, `line_segments_overlap`,
`span_clear_as`, `line_segments_meet`) call every part of it.

## Closed

Pass 5, a record's confirm and the planar interiors' reading ask the table
for two line edges on different plane records (`lines_meeting`). Nothing of
the chain could be deleted; its readers and what follows them are in
`the-line-pair-chain-goes-once-one-record-pairs-read-the-plane-instance`.
