---
id: an-elbow-united-with-its-side-notch-refuses-the-same-notch-again
kind: issue
title: An elbow united with a notch from one side of its bend refuses the same notch again, on the fitted edge the union leaves on the bend
status: open
opened: 2026-12-29
priority: P2
cost: M
---

An elbow (0.25 on 1, 1 rad) notched over its joint at x > 0.1, x < -0.1 or x > 0,
the notch ending in a plane through the bend's axis, unites with the notch in both
orders (`an_elbow_cut_on_one_side_of_its_bend_unites`, `crates/sweep/tests`). The
united body less the same brick refuses `EdgeCarrierUnsupported { GermFrame }`, at
1e-9 in all six. The other two ε were not run.

The notch's plane leaves a fitted spline on the bend's torus, and the union keeps it
there as an edge between two faces of one surface. The brick's plane then meets the
body along that edge. **Not traced past the refusal's name.** A cure in the union,
which would drop the edge, and one in the germ's frame, which would read a spline,
are both open.

## The bricks whose top is level in the bend, too (2026-12-30)

The six bricks of `an-elbow-cut-across-its-joint-refuses-the-union-on-a-contact-of-no-margin`
unite, and the united body less the same brick refuses by the same name in all
six, at 1e-6, 1e-9 and 1.37e-12. The edge kept on the bend is a spiric or a fitted
spline there. `germ_locus` (`crates/topo/src/boolean/join.rs`) has no locus for
either where one solid alone holds the edge, as in SECTARMS's
`a-half-torus-standing-on-a-block-refuses-its-union` and
`a-brick-flush-on-a-seam-cut-in-one-torus-refuses-at-the-germ-frame`. SECTARMS's
PR 12196 gives such a germ the pair's section where the join carries the pair; not
run here.
