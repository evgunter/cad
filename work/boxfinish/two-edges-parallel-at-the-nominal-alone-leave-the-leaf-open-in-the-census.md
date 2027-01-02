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

## Three lofts stop at this alone (2026-12-27, main `86874631adc`)

A loft whose section has two sides parallel at the nominal alone: a corner square there (2 documents), and a spin about zero. The
harness is the loft survey's. Each leaves `CensusRead::EdgesParallel` open 4 to 8 times on the leaf that holds the nominal, and nothing else.

**Where.** Two edges of one cap, so on one plane record: `ee_meeting` and `parallel_overlap` (`crates/topo/src/census.rs`). Whether the two
share a run is a question recorded as its answer (`EdgesShareRun`). It stands right behind the screen, and answers "nowhere" in both lanes.

**A trial**, in a throwaway tree: where either answers "nowhere", the screen's reading is dropped, verdict and escalation. All three then
certify in one leaf at ±1e-3 and ±1e-7. Dropping the escalation alone parts them, since the nominal keeps a "parallel".

**What the cure must not do.** `settle_in_band`'s argument holds where the screen is in band at every member. Over a box it is only
undecided, and a member may be tilted enough to cross. "Nowhere" is a proof at any tilt where the two projections stand clear, or where
the gap over the run is definite. Where the projections share only a point it is none: two edges that cross square read so too.

That main is from before PR 11208, whose question gives this answer: a definite gap says "nowhere" and leaves nothing of the screen.
With it the three certify in one leaf at ±0.05, ±1e-3 and ±1e-7.
