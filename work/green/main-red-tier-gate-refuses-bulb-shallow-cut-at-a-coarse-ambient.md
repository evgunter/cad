---
id: main-red-tier-gate-refuses-bulb-shallow-cut-at-a-coarse-ambient
kind: issue
title: Main red: the tier gate refuses bulb_shallow_cut.step at ambient ε 1e-6, where it pins a pass
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`step-import`'s `tier_gate::every_corpus_import_passes_the_shared_gate`,
a slow-set row, at `CAD_TOLERANCE_EPS=1e-6`:

    tests/fixtures/doubling/bulb_shallow_cut.step @ eps file: disposition
    changed — want Pass(1, 1, 6, 12, 8), got Err(TierInvalid { errors:
    [LoopSelfMeetingUndecided { parts: [Edge(EdgeKey(1v1)), Edge(EdgeKey(1v1))],
    why: Escalated(margin 9.983286369243303e-6, band 1e-6 to
    9.999999999999999e-6, geom::CarrierRead::PieceClear…) }] })

It is green at 1e-9. The margin stands 0.2 % inside the band's upper end.
The test stops at the first file that moves, so the files after this one
are not read at 1e-6 until it is settled.

Seen on `ovoid/spheroid-step` (PR 11607) over `1b4bca6ef4`, whose diff
changes no library code that the import runs. Not run on main itself.
