---
id: a-thin-corner-within-ten-bands-is-unread-by-a-long-edge
kind: issue
title: A corner whose two faces part by no more than about ten ε as far as they run is unread by an edge far longer than it, where main read more of them
status: open
opened: 2026-12-25
priority: P2
cost: M
---

A cost of PR 10991's cure
(`a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds`).

`link::Cone::reads_tied` reads a reference's side of another sheet as far out as
both sheets run. A corner whose two faces part by a few ε there is in the band,
so no reference on either reads. `main` read the side at the probe's distance,
where a long probe is decidedly off the plane, and answered.

## Measured

`probe_short_ridge` of `attempts/review-tie-reach`: one thin corner with a ridge
0.001 to 1 long between two edges 1 long, 15 to 100,000 ε apart at their ends,
read by 14,400 directions clear of it, at ε 1e-9.

| | Unread | Wrong |
|---|---|---|
| `main` | 990 | 0 |
| with the cure | 3,690 | 0 |

Those looked at are corners 15 or 100 ε thick. No drawn document shows it: of
the review's 144 shims through a document, the same 131 build as on `main`.

## A way back

Where the near reading is decidedly past ε and still within the band, the two
sheets are no tie, and the probe's distance reads the side truly. That is one
more rule, with a threshold at ε that no reading takes today. It waits for a body
that needs it.
