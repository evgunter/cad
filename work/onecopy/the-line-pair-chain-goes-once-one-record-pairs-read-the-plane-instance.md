---
id: the-line-pair-chain-goes-once-one-record-pairs-read-the-plane-instance
kind: issue
title: the census's own line-pair chain goes once one-record pairs read the plane instance
status: parked
opened: 2026-12-24
priority: P2
cost: M
blocked_on: [the-census-reads-one-plane-records-pairs-through-the-plane-instance]
---


Follows `census-pass-5-reads-two-lines-through-its-own-reader-beside-the-tables-line-line-arm`,
which moved pass 5, a record's confirm and the planar interiors' reading
onto the curve-pair table for two line edges on different plane records
(`crates/topo/src/census.rs` `lines_meeting`).

**What still reads the chain** (`parallel_reading`, `crossing_reading`,
`collinear_overlap`, `parallel_overlap`, `settle_in_band`):

| Reader | Asks |
| --- | --- |
| `lines_meeting`, for a pair on one plane record | how the two interiors meet |
| `interiors_meet`, under `line_segments_meet` and `span_clear_as`'s sides | whether two segments' interiors meet, some held by no body |
| `line_overlap` (`tied_vertex.rs`, tier 3) | whether two edges overlap along a length |
| `collinear_overlaps` (`boolean/ops.rs`), an open row of its own: `a-booleans-own-overlap-check-misses-a-run-that-pass-5-reports` | every overlapping pair of line edges |
| `line_holds_another_edge` (`boolean/slit.rs`) | whether an edge's line holds another edge |
| `line_segments_overlap` | whether two segments overlap |

**To do, once PLANAR's one-record unit lands.** Read each of these
through the plane instance or the table, by record, as `lines_meeting`
does. Then `ee_meeting`, `crossing_reading`, `parallel_reading`,
`parallel_overlap`, `collinear_overlap` and `settle_in_band` have no
caller and go, with the rows that read them alone
(`edge_pairs_as_segments`). Segments no body holds have no record; `meet`
reads them as it reads any two spans. `census::Meeting` goes with the
chain: it is the table's `curved::Interior` but for the overlap's span,
which the chain decides and the table does not give.

**What differs until then.** On two records the overlap readers above
and pass 5 can disagree about one pair: two lines that stay within ε of
each other over their whole overlap, where the shorter edge as a whole
tilts past `Kε`. That is a run to the table, and a crossing or nothing to
the chain. The overlap can have any length: one is 2.26 million ε long, at
`5.7e-8` radians.
