---
id: the-conical-wedges-certificate-time-is-its-curved-edges-graph-read
kind: issue
title: On the conical wedge's cavity the certificate's time is present_curved's graph_read, 5 ms a call over 473 calls, and the copy-scan fix does not reach it
status: open
opened: 2026-12-08
priority: P2
cost: M
refs: [the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells]
---


Found by EMBEDWALK's cavity-cost lane
(`work/embedwalk/the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells.md`),
on the same hosted probes as
`a-cells-presentation-is-read-again-for-every-pair-it-joins`.

## Finding

The same PR reads a wall's pieces once for every whole-turn copy
(`wall_told`, `copy_misses`), which took the torus and spiric cavities
from 3.3 s to 0.7 to 1.0 s on the hosted runner. The conical wedge
(`sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`)
moved only from 2.6 s and 1.7 s to 2.1 s and 1.7 s, its receipts the
same before and after (156 discharged and 142 splits in each ask, 50
and 44 certified), because its time is elsewhere.

Every top-level `fn` of `injective.rs` timed (inclusive, so nested
entries overlap), first of the wedge's two asks, before the fix:

| function | calls | time |
|---|---|---|
| `first_order` | 165 | 2667 ms |
| `present` | 330 | 2639 ms |
| `present_curved_as` | 238 | 2413 ms |
| `graph_read` | 473 | 2381 ms |
| `monotone_run` | 473 | 790 ms |
| `advance` | 17 190 | 768 ms |
| `runs` | 473 | 645 ms |
| `narrowed` / `halved` | 231 / 462 | 511 ms |
| `run_reach` | 501 | 355 ms |
| `plane_curve` | 732 | 133 ms |

So `graph_read` costs 5 ms a call. Its pieces (`Pieces::of`, built in
`present_curved_as` per call) are a fact of the edge's chart curve, the
column and the span, not of the cell; `runs`, `monotone_run` and
`narrowed` then read them again. Whether the time is that rebuilding or
`monotone_run`'s advance per piece is not split further: the methods
under `graph_read` were not timed. `plane_curve` re-derives a plane
face's curved edge's chart pcurve (`geom_brep::chart_pcurve_over`) on
each call, 732 times in the ask, which is a face fact too.

Half of this ask's `present` calls repeated a cell already presented.
The walk keeps presentations since
`a-cells-presentation-is-read-again-for-every-pair-it-joins` closed,
which takes that half; the per-call cost is this row.

## 2026-12-24, tracker clean-up

One of the two parts is built: a plane face's image of a curved edge is
derived once for the edge and kept (`Rim::plane_image`). What is left is
`Pieces::of`, still built for each column in every call of
`present_curved_as` (`crates/topo/src/injective.rs`), and the readings of
`graph_read` over it. The times above are from before that change, so time it
again first.
