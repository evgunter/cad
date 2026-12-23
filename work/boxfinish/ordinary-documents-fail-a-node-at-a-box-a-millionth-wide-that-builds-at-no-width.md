---
id: ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width
kind: issue
title: Four of ten ordinary documents fail a node over a box of half-width 1e-6 that builds at no width: the die's and the slot's Subtract, the chamfered plate's Chamfer
status: parked
opened: 2026-12-06
priority: P1
cost: M
blocked_on: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice]
---


Found by M30, item 5 (`probe/briefs/M30-report.md` on
`boxfinish/briefs`; `probe/m30/out/item5.txt` on `boxfinish/probe-5` at
`d4ea6ad47`), main `13a8c849f`.

Ten documents that escalate at the nominal at `Sym<Interval>` and are
decided at `f64` with every node built were replayed at `Sym<Interval>`
over a box of half-width 1e-6 on their first continuous parameter (a
placement offset; not chosen for its relevance to the escalating site).
The same parameter as an axis of no width reproduces the zero-width
replay in 10 of 10, so what changes below is the width.

- Nothing decides at 1e-6 that escalated at no width.
- 3 keep the same escalations (the `gap` measure twice, the fillet-arc
  profile); 3 unions add predicates (`curve_pair_meet_same`; one also
  `curve_pair_pose_gap`, `bool_overlap_cut_order` and
  `curve_pair_span_end_chord`).
- **4 fail a node that built at no width:** the die's composed
  selection, twice (its `Subtract` fails `CrossingInsertion` /
  `DescriptionUncertified` on `pcurve_closed_bound` and
  `pcurve_closed_miss`); the slot across a sunk boss (its `Subtract`
  fails `EdgeOnFaces`, escalated); the holed plate chamfered all round
  (its `Chamfer` fails `DescriptionUncertified` on
  `carrier_on_surface_2`).

Not traced. The failing margins read like incidences (a pcurve closed,
a carrier on its surface), which is the population the read door reads
through its expression, so this row is parked on the read door: the
first step is the same ten replays on its head, and a trace of whatever
still fails.
(BOXFINISH orchestrator)
