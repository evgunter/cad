---
id: a-sketch-with-an-ellipse-arc-certifies-over-no-box
kind: issue
title: A sketch with an ellipse arc certifies over no box, however narrow: its one leaf is refused as parted, after a minute
status: dispatched
opened: 2026-12-27
priority: P1
cost: H
branch: ovoid/plane-instance
---

**The document.** One sketch of one loop. Its roof is the upper half of the 2:1 ellipse from `(2, 0)` to
`(-2, 0)`. Its floor is at `y = -1`, from `(-1.5, -1)` to `(1.5, -1)`, with a spike up from
`(±0.3, -1)` to `(±0.3 + s, 0.3 + s)`. The spike's tip stands 0.7 under the roof at `s = 0`, where it builds.

Driven over `s` in ±`half`, ε 1e-9, unoptimised build:

| `half` | leaves allowed | result | time |
|---|---|---|---|
| 1e-6 | 1 and 8 | one leaf, refused `parted`, no split | 61 s, 45 s |
| 1e-3 | 1 and 8 | the same | 60 s, 66 s |
| 0.1 | 1 | refused on the budget | 9 s |
| 0.1 | 8 | stopped at about 160 s | |

No member of the first two boxes, nor of ±0.1, has its spike near the roof. **The same sketch with a half circle for its roof**, its spike
to `1.3 + s`, over ±1: 76.1 % certified, 23.9 % refused as a flip, 51 splits, 2.5 s.

**Where the time goes.** Three stack samples of a wider drive (±1), all in the search for a point's foot on a curve
(`geom::curves::one_foot::search`, under `Span`), in the symbolic tier's reductions.

**Not known:** which two decisions part. The report's reason (`RefusalReason::Parted`) names them and was not
printed. Whether the parting and the time have one cause.

**Done when** the sketch certifies in one leaf at ±1e-3, in seconds.
