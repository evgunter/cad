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
