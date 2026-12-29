---
id: a-round-legs-smooth-joint-near-the-axis-refuses-to-revolve
kind: issue
title: A round ellipse leg's smooth joint near a revolve's axis refuses, where the leg drawn as a circle builds
status: open
opened: 2026-12-26
priority: P2
cost: M
---


A nearly round ellipse leg is stored as a circle's arc where one stands in
for it (`crates/profile/src/round_leg.rs`, `circle_for`). The circle is at
the mean of the semi-axes, so it misses the leg's vertices by up to half of
`2g`, within ε. Revolved about an axis near a smooth joint of the leg, the
body can refuse (`SliverJoin`, `ContactRead::Touch`) where the same drawing
with its ellipses exactly round builds.

**Demonstrated**, at ε = 1e-9: of 2,000 random smooth joints that took a
circle's arc, on legs of radius 1 with the part 0.001 to 1 from the axis, 54
refuse, and none the other way. In those looked at, the joint is 0.006 to
0.12 from the axis.

One of them, with everything fixed but the axis. The leg has radius 1,
`g = 0.49 ε`, and runs from anomaly −1.2044 to −0.2656 smooth on into an arc
of radius 3.2112 that bends the same way. As stored, the joint turns by
0.248 ε and the vertex is 0.211 ε off the circle, so the choice reads
about half of ε.

| joint to axis | 0.0956 | 0.0976 | 0.1046 | 0.1246 | 0.1946 and more |
|---|---|---|---|---|---|
| `ContactRead::Touch` reads, in ε | 1.398 | 1.364 | 1.256 | 1.013 | builds |

The reading fits `A/d + B`, `d` the distance to the axis, with `A` of the
size of the miss. So the miss is divided by the distance to the axis, and
no share kept back by the profile is enough as the axis nears: the profile
does not know the axis. Two plain arcs whose vertex is on both do not show
it: their least refused turn is the same at every distance from 0.001 to 100.

The refusal is loud, and it is not the ellipse's alone: any joint whose
vertex is off its arc within ε meets the same reader.

## To look at first

**A circle through the leg's own two ends**, in place of the one at the mean
radius about the ellipse's centre. It has no miss at all, so nothing is left
to divide. It pays with a turn that may be larger, and the turn is read over
levers of its own (`turn_in_metres`), so what has to be found out is how many
more joints keep the ellipse. It has not been tried. A whole ellipse has no
two ends and keeps the circle it has.

## Done when

The example above builds or keeps its ellipse arc, and the *Not yet* in
`crates/profile/README.md` (the nearly round arc) goes.
