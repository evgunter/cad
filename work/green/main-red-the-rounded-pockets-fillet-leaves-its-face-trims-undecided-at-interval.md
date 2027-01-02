---
id: main-red-the-rounded-pockets-fillet-leaves-its-face-trims-undecided-at-interval
kind: issue
title: main red (slow set): every edge of a rounded pocket filleted at Interval is refused, FaceTrims undecided over an enclosure a metre wide
status: closed
opened: 2026-12-29
priority: P2
cost: M
closed: 2027-01-01
---

## Finding

From EMBEDGATE, 2026-12-29. `sweep::all
band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
(slow set) is red on main at ε 1e-9 and at 1.37e-12, with one text but for the
band (the landing census's run at `2a4ce41365e`, and the same on main
`0ae19f465d`; not run again here):

```
every edge of the rounded pocket on the grid, at Interval: every edge fillets, got
BlendRefusal { verb: Fillet, error: Escalated { site: Chain, decision: FaceTrims,
source: Indeterminate { margin: Enclosure { lo: -0.10000000000001646,
hi: 0.9174122298434175 }, band: { zero: 1e-9, escalate: 1e-8 },
predicate: "sweep::BlendDecision::FaceTrims" } } }
```

The margin's enclosure is a metre wide on a pocket of that size, so it is a box
that was not cut and not a pose near its band: the same at both ε.

**Not read:** which face's trims, since when, and whether `f64` passes (the row
asks it first, and stops here at `Interval`).

`work/pcert/the-mirror-of-a-filleted-pocket-off-the-grid-escalates-its-rows-envelopes-at-1e-12.md`
names the same test for another stop, the mirror image's envelopes.

## Closed (GREEN, lane C, PR 12400)

The same red as `main-red-a-rounded-pocket-filleted-escalates-its-face-trims-at-interval`,
closed with it: turned at BOXFINISH PR 11156 and pinned at 1e-9 and the least ε,
with a P2 on BOXFINISH
(`work/boxfinish/a-rounded-pockets-fillet-at-interval-escalates-its-face-trims-since-pr-11156.md`).
