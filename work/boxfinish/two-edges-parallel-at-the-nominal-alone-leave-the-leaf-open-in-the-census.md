---
id: two-edges-parallel-at-the-nominal-alone-leave-the-leaf-open-in-the-census
kind: issue
title: Two edges parallel at the nominal alone leave every leaf that holds it open: the census asks whether they are parallel, or which ends first
status: closed
opened: 2026-12-24
priority: P2
pr: 11208
closed: 2026-12-25
refs: [faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open, a-line-clear-of-a-plane-is-asked-whether-it-is-parallel-to-it, 10267]
---


The third question of the same kind behind
`faces-parallel-at-the-nominal-alone-…`, on the same draws
(`probe/leaf-draws` on `boxfinish/probe-section-line-leaf-draws` at
`a555d10d24`, never merge).

**Measured**, on main `d626a2cfc5` with prototypes that close the plane
question and the edge-against-plane one. Four of that row's ten draws then
certify. The other six stop in the census, each at one question that is open
over the box and definite at the nominal:

| Draw | Open |
|---|---|
| 1 #122, 1 #161, 2 #165 (subtract) | `CensusRead::EdgesParallel` |
| 1 #158, 4 #173 (union) | `CensusRead::EdgesParallel` |
| 2 #123 (union) | `CensusRead::SpanOrder` |

With PR 10267 (at `ff6ccf581f`) merged in, all six stay as they are.

**Read.** `parallel_reading` (`crates/topo/src/census.rs`) asks whether two
straight spans are parallel. Where that is in band, `settle_in_band` reads
their overlap, and a pair that it refuses is settled "with nothing pushed" on
the errors. The first reading's escalation is on the log all the same.

**Not read:** whether a gap between the two edges is definite in these draws,
so whether the rule that cured the first two questions fits this one; and what
leaves `SpanOrder` open.

**Done** when the six certify, with the two questions ahead of it closed.

## Cured

How two straight edges' interiors meet is one question of the reader door
(`CensusRead::EdgesMeet`). A definite gap says "nowhere", and leaves nothing of
whether the two are parallel or which ends first.

All six draws certify with it, and with the plane question ahead of them closed
by a prototype. Main with that same prototype certifies none of the six, and
each stops at `CensusRead::EdgesParallel`. Without the prototype all six stop at
`PlaneEqRead::Parallel`, which is
`faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open`'s.
