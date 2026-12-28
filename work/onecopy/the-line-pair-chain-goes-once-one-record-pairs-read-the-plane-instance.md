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

**What still reads the chain** (`parallel_reading`, `crossing_run`,
`collinear_run`, `collinear_overlap`, `parallel_overlap`, `no_run`, `no_crossing`):

| Reader | Asks |
| --- | --- |
| `lines_meeting`, for a pair on one plane record | how the two interiors meet |
| `interiors_meet`, under `line_segments_meet` and `span_clear_as`'s sides | whether two segments' interiors meet, some held by no body |
| `edges_overlap`, for a pair on one plane record (`collinear_overlaps`, `line_holds_another_edge`, `line_overlap`) | whether two edges overlap along a length |
| `edges_overlap`, for a pair on two, where the table refuses (`collinear_overlap` alone) | whether they definitely do not overlap |
| `line_segments_overlap` | whether two segments overlap |

**To do, once PLANAR's one-record unit lands.** Read each of these
through the plane instance or the table, by record, as `lines_meeting`
does. Then `ee_meeting`, `crossing_run`, `parallel_reading`,
`parallel_overlap`, `collinear_overlap`, `no_run` and `no_crossing` have no
caller and go, with the rows that read them alone
(`edge_pairs_as_segments`). Segments no body holds have no record; `meet`
reads them as it reads any two spans. `census::Meeting` goes with the
chain: it is the table's `curved::Interior` but for the overlap's span,
which the chain decides and the table does not give.

**The chain is one question on the log**, `CensusRead::EdgesMeet`: nowhere, at a
point, or along a length and between whose ends. Its readings leave nothing
beside a definite "nowhere" (`ee_meeting`'s docs list them). The table's `meet`
records its own answer, so a pair that moves to it changes the name on the log
and not whether its route is there.

The table's refusal of an overlap needs an answer before
`collinear_overlap` goes: `edges_overlap` still asks it there.

**What differs until then.** Every reader of one pair hears one answer, by
its records. The same two lines can read differently on one record and on
two: where they stay within ε of each other over their whole overlap, and
the shorter edge as a whole tilts past `Kε`. That is a run to the table,
and a crossing or nothing to the chain. A loft and a boolean can part so too: `line_segments_overlap`
(`crates/sweep/src/loft/stacking.rs`) reads segments that no body holds, and
keeps the chain only by schedule. The overlap can have any length: one is 2.26 million ε long, at
`5.7e-8` radians.
