---
id: the-tied-vertex-arm-reads-no-rim-run-on-along-a-second-arc
kind: issue
title: The tied-vertex arm reads no rim run on along a second arc of its conic, so two tangent rims with a vertex off the touch are refused
status: review
pr: 10398
branch: embedgate/tied-vertex-run
opened: 2026-12-23
priority: P1
cost: E
---

## Finding

Cause 6 of EMBEDGATE's diagnosis of the at-rest gate's "tangent at a vertex"
refusals (`fourteen-bodies-refused-where-two-faces-meet-at-one-vertex` on
`embedgate/tangent-at-a-vertex`), measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Tests:** `crates/sweep/tests/sheets_part_on_slanted_rims.rs`,
`two_slanted_rims_tangent_on_the_ruling_build_at_their_touch` and
`the_bodies_at_the_slanted_rims_touch_read_right_point_by_point`, one pair of
walls in each, at tilt 0.3.

One wall's rim is read through the vertex as one curve along two arcs
(`Curved::run`). `tied_curve` answers `None` for a run, and `on_its_tie`
answers no where the tie is on the other arc. The rims part at 0.46 per metre.

The same bodies' other refused pair is
`embedchart/a-face-whose-both-shared-run-the-carrier-signs-is-still-typed-stuck-by-unsigned-against`.

## Fix

`tied_curve` reads a run as two arms, one on each arc, each off that arc's own
image over what the rectangle's columns hold of it (`injective::arcs_through`,
`NextImage::held`). Each arc is checked as a lone curve is: on `ψ`, through the
vertex, leaving it along the ray, bending apart. `on_its_tie` takes a tie on
either arc. The same reading at the vertex alone decides whether the stuck pair
is asked at all (`tied_at_a_limit`).

With this and the row above fixed, nothing else refuses the two tests: on
`embedgate/gate` at `4fc26d2e47`, with a stand-in for this one, both pass.
