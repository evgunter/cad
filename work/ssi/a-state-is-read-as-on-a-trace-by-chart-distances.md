---
id: a-state-is-read-as-on-a-trace-by-chart-distances
kind: issue
title: ssi: whether a settled seed lies on a refused trace is read by distances taken through both charts
status: open
opened: 2026-12-29
priority: P3
cost: C
---

`on_the_trace` (`crates/geom-brep/src/ssi/handle.rs`) says whether a settled
seed lies on an arc that limb 3 refused: within an eighth of a step's length
(`ON_THE_TRACE`) of the step. The distance, the length and the foot on the
step are taken between states, so through both charts. On a chart much longer
one way than the other, a state beside the curve across the long way counts
as on it, and one on the curve between two samples can count as off.

It is a steer and proves nothing: a seed wrongly taken for one on the arc is
traced itself at the end if no tube holds it, and one wrongly taken as off it
is traced at once. So it costs time, and which refusal is reported first. No
pose has been measured.

**Fix.** Read it between the places in space, as the march reads its return
(`ssi::march`'s `meeting`).

Found by a search of `ssi/` and `curve_face/` for angles and distances read
between chart states, after the march's own were read in space. No other was
found: `curve_face/` takes its directions in space.
