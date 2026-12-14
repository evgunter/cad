---
id: an-arc-held-extent-reads-at-the-arcs-scale-only-at-the-seam-vertex-phase
kind: issue
title: An arc-held conic's extent reads at the arc's scale only at the seam-vertex phase; at the other phases it reads at u times the semi-axis
status: closed
closed: 2026-12-14
pr: 9159
opened: 2026-12-14
priority: P2
cost: M
---

Filed by the CONIC orchestrator at PR 9150's merge, from its first reviewer's third delta read (note f3, demonstrated; probes and `EXT` lines on `conic/review-9150-r1` at `4fb0eb56`, `analysis/review-9150-r1/delta3/`).

## The finding

`ConicPoly::extent_rounded` (`crates/geom/src/curves/conic/polynomial.rs:946`) bounds an arc-held conic's extent over a window. PR 9150's E3 made the in-window crest read at the window's scale. The reviewer measured it against exact extremes (37,422 windows, worst 0.42 of bound, so it is sound). But the bound is at the arc's scale only for the anchor phase `(1, 0)`, the seam vertex. At `a = 1e9`, on a window `2e-9` wide at the anchor:

| phase `(cos θ₀, sin θ₀)` | bound (median) |
|---|---|
| `(1, 0)` | `1.3e-15` m |
| `(−1, 0)`, `(0, 1)`, `(0, −1)` | `4e-7` to `5.5e-7` m, whatever the window |

The size is the evaluator's own offsets `cos θ − cos θ₀`, `sin θ − sin θ₀` cancelling at `u` there, as `point_at` does. It is sound and older than 9150. The claim "back to the arc's scale" holds at one phase in four.

## Why P2

Today a section is anchored at its principal vertex, phase `(1, 0)`. `a-section-conic-is-anchored-at-a-general-point-of-its-arc` (PR 9159) anchors at a general point of the arc. Once it lands, the off-vertex phases are the common case for a far cylinder section, and a reader of the extent loses the anchored form's gain there. That unit is the place to check whether its anchored offsets already carry the extent to the arc's scale at its phases. If they do, this row closes with its row; if not, the extent's offsets are formed at the anchor as the position's are.

## Under PR 9159 (2026-12-14, CONIC lane)

On `conic/anchor` the position turns its pairs by the stored phase
(`Position`, `Turn::back`), so every polynomial a conic's position forms
is written at form `(1, 0)` about the anchor, whatever the anchor's phase.
Measured with a temporary probe on that head. A height formed through
`Conic::position` of an arc-held ellipse, `a = 1e9`, `b = 3e8`, anchor
about `2.3e3` from the origin, has its `extent_rounded` bounds over the
window `(−1e-9, 1e-9)` at the anchor of:

| phase `θ₀` | bound |
|---|---|
| `0` | `1.2e-16` m |
| `π` | `1.5e-16` m |
| `±π/2` | `8.3e-16` m |
| `0.45` | `3.1e-16` m |
| `2.3` | `7.5e-16` m |

That is the arc's scale at every phase. The off-vertex cost measured above
came from a polynomial written at its anchor's phase, which no conic's
position forms once PR 9159 lands. This row closes with it.

## Closed (2026-12-14, PR 9159)

With the position written at the anchor (PR 9159), an arc-held conic's
extent reads at its arc's scale at every phase measured above. The
off-vertex cost came from a polynomial written at its anchor's phase, which
no conic's position forms any more.
