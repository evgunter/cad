---
id: an-arc-rims-second-derivative-has-no-reader
kind: issue
title: An arc rim's chart second derivative has no reader: its closed form (and its far end past the arc) waits for one
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P4
cost: C
---



## Finding

From the straight-angle corner unit
(`a-straight-angle-corner-of-one-face-is-read-one-order-up`, branch
`embed/corner-order-up`, 2026-12-07).

`geom_brep::Pcurve::second_rate_box` (`crates/geom-brep/src/pcurve_cache/rate.rs`)
answers `NoClosedForm` for an arc rim (`Pcurve::IsoArc`). A closed form
was built and pinned on the branch (`58f5987795`, `096d423aa3`): line
direction × `gd·g″`, `g = (k + σ(s))/m`, `s = ½ + τ/(2·tan(h/4))`,
`τ = tan(φ/2)`, so `s′ = (1 + τ²)/(4·tan(h/4))`,
`s″ = τ·(1 + τ²)/(4·tan(h/4))`, and at unequal end weights the Möbius
`D = 1 + (λ − 1)·s`, `σ′ = λ/D²`, `σ″ = −2λ(λ − 1)/D³`,
`g″ = (σ″·s′² + σ′·s″)/m`, `τ` read at the piece's ends clipped per
sub-arc. It was taken out before landing because no reader's verdict
depends on it:

- An arc rim's chart image is a straight segment on a chart row or
  column. Off that line its second derivative is exactly zero; `g″`
  only changes the speed along it.
- Read through a corner (the first edge), a rim is an iso line, read by
  `leaves_line`, which asks no second derivative of the line.
- As the other edge it is straight: `leaving` reads its chart direction,
  not its parameter, and in `leaves_line` its height off a line it is
  tangent to is identically zero, an undecided bend whether the box
  answers `[0, 0]` or nothing.

## What a reader would need

A reader for which a rim's `g″` along its own line matters (a height
measured against something that is not a chart line). It then also
inherits the far end:

- **The start end** reads by identity with the stored `t0` (a piece whose
  lower end is that same point).
- **The far end** `t0 + angle` is computed, and an edge's span may run
  past the arc inside the band (`run_iso_arc_checks`, `slack_span`), or a
  built span end may round half an ulp past it. Past the arc the map is
  clamped, so `g′` jumps to 0 on that sliver. As built (choice A), a piece
  not decidedly inside the arc at its far end answers `ThroughJoint`.
- **Candidate B**, if a body reaches the far end: the box encloses `g″`
  over the part of the piece inside the arc, and its doc says past the
  arc the image stands at the arc's end point. That is sound for a depth
  reading, since the height past the arc is constant at its value at the
  arc's end, so it adds no lower point, and the rate at the vertex
  (`rate_box` at the point, `[0, most]` past the arc) still encloses the
  rate at the arc's end. But it changes what the box means for one kind,
  which every later reader would inherit, so it was not built.
- At sub-arc joints `g″` jumps even at one end weight (`g` is only `C¹`
  there), and at unequal end weights `g′` jumps too.

## Band

P4 (re-banded from P3 at the unit's review, 2026-12-13): no reader asks
for it, and no body reaches the far end it would have to settle.

## Closed (2026-12-24, tracker clean-up): not wanted

Nothing reads an arc rim's second derivative, and this row has named no reader since 2026-12-06. The closed form is in the commits named above, for whoever needs it.
