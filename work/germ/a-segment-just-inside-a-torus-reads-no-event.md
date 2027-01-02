---
id: a-segment-just-inside-a-torus-reads-no-event
kind: issue
title: A line segment inside a torus solid whose shallowest point stands 4ε to 9ε under the surface reads as no event: the both-ends-inside torus arm takes certified roots past the span as NoInterior
status: open
opened: 2026-11-23
priority: P3
cost: M
refs: [the-line-torus-door-misses-silently-within-the-band]
---


Found by ORBIT's torus-touch build (branch `orbit/torus-touch-build`),
beside `the-line-torus-door-misses-silently-within-the-band`.

## Measured (ε = 1e-9, K = 10; donut `R = 2`, `r = 0.5` about y)

A segment of half-length 1e-6 centred a depth `g` under the outer
equator's top `(0, 0, 2.5)`, read by `line_quadric_roots`:

| direction | g ≤ 5e-10 | 2e-9 | 4e-9 | 9e-9 | 2.4e-8 |
|---|---|---|---|---|---|
| along the axis | Tangency | escalates | escalates | roots past the span | roots past the span |
| generic (1, 0.6, 0) | Tangency or escalates | escalates | roots past the span | roots past the span | roots past the span |

`reduce.rs`'s both-ends-on-one-side arm for a torus reads certified
roots none of which lies inside the span as `NoInterior`, no event. A
segment whose ends stand decided inside (past `Kε`) while its middle
rises to within 4ε–9ε of the surface (the torus's residual is concave
along a line) is therefore silent in the band's sliver.

## What it touches

The section certificate's touch needs the sweep to see an edge within
the touch's margin `m ≤ 2ε` of the other carrier (premise S′,
`boolean::section_cert`, "A touch"). This band, 4ε–9ε, lies past that,
so a touch at an extreme does not lean on it; a reading that widened
the touch's margin, or a touch at a saddle (whose reach is about `2m`,
4ε), would. The fix it wants is the sibling's: the silent answer
decided as a clearance in metres (the residual's extreme over the
span).

## Measured again (2026-12-22, SPLICE's `splice/gap-end-escalates`)

`curve_face::cross` now reads each span end against the surface (C5: an end the band reads in its gap owns no meeting, ruled on PR 9733). The generic segment `6ε` under the top, its ends about `6ε` deep and in the gap, refuses instead of reading no event (`section_cert_touch_doors_rows::a_segment_just_inside_the_torus_with_its_ends_in_the_gap_refuses`). A segment whose ends stand decided inside, past `Kε`, while its middle rises into the band is owed nothing at its ends and still reads as before: this row stays open for it.

## 2027-01-02: what PR 12486 changes here

The line's count is read by its side of the tube at each turn, in metres. So
the whole line of this row, 4 ε to 9 ε deep at its shallowest, is refused and not
given two roots past the span.
