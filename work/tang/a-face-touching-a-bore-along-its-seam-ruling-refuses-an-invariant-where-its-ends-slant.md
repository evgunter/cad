---
id: a-face-touching-a-bore-along-its-seam-ruling-refuses-an-invariant-where-its-ends-slant
kind: issue
title: A face that touches a bore along the bore's seam ruling refuses ClassificationInvariant where the tool's end faces slant
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by `lathe/boolean-elliptic-wall` beside its own fence, on a round bore
as on an elliptic one.

A rounded rectangle 4 by 4, 2 thick, with a round bore of radius 0.6 about
`(0, 0.1)`, its wall's two faces joined along the rulings at `(±0.6, 0.1)`. A
block fills the bore up to the plane `x = 0.6`, which touches the bore's wall
along the seam ruling there: `x` from −0.9 to 0.6, `y` from −0.6 to 1.0, and
its two end faces, about `z = 0.5` and `z = 1.6`, lean by `(0, ±0.2, ±1)`. So
the end faces' edges in the touching face meet the ruling at a slant.

All four of the union, the meet and the two differences refuse, at ε 1e-6 and
1e-9:

`ClassificationInvariant { what: "single-on-edge crossing without a flanking record" }`

That refusal says that the kernel is at fault, and it is: the same block
turned to touch amid the wall builds all but the meet
(`a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`), and one
that touches a post from outside along its seam ruling builds all four. With
the ends square to the ruling the union and both differences build.

The probe's geometry is `beside` in
`crates/sweep/tests/a_box_and_a_leaned_wall_combine_as_their_twins.rs`, with
`a = π/2` and `out` false, which that file leaves out for this row.

**Done when** the four build, or refuse for what the pose is, on the round
bore and on the leaned one.
