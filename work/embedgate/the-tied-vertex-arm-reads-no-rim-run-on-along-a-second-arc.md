---
id: the-tied-vertex-arm-reads-no-rim-run-on-along-a-second-arc
kind: issue
title: The tied-vertex arm reads no rim run on along a second arc of its conic, so two tangent rims with a vertex off the touch are refused
status: open
opened: 2026-12-23
priority: P1
cost: E
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 6 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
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

## Next

`tied_curve` reads the second arm off the next edge's own image
(`Curved::next`), checked to lie on `ψ` as the first is. Two such faces are
also typed stuck before the arm is asked, as PR 9990 finds for two curves with
no run; `past_at_a_tie` there leaves a run out for that reason.
