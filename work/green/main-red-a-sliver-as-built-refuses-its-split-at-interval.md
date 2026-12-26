---
id: main-red-a-sliver-as-built-refuses-its-split-at-interval
kind: issue
title: "Main red: a sliver beside an ellipse refuses its split at Interval in the as-built pose (every_rest_of_a_sliver…)"
status: open
opened: 2026-12-26
priority: P2
---

The slow row
`splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form`
(`crates/topo/src/splitting/lens_rest_rows.rs:195`) fails on main at
`9e4c0fc6a0`, at the default ε of 1e-9, run locally on 2026-12-26 in a debug
build:

```
crates/topo/src/lens_fixture.rs:177: the sliver as built, at Interval: splits:
Join(Escalated { face, diag: Indeterminate { margin: Enclosure { lo: 0.0,
hi: 1.6650441064026225 }, band: { zero: 1e-9, escalate: 1e-8 },
predicate: "topo::RingPathRead::Turn" } })
```

The four poses at `f64` pass. The row expects the split to refuse at
`Interval` only in a pose that turns the drum's axis off `z`
(`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`).
It now refuses in the pose as built as well, at the same reading of the ring
path's turn. The other `Interval` pose is not reached.

Not known: which change did it. Nothing is bisected.
