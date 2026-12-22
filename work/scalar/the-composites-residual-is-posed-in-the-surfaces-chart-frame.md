---
id: the-composites-residual-is-posed-in-the-surfaces-chart-frame
kind: issue
title: the ring composite's residual is posed about the world origin, so a crossing's lever carries terms the surface's own frame would drop
status: open
opened: 2026-12-13
priority: P3
refs: [9147]
---


Filed by the composite-enclosure unit (PR 9147, F1), 2026-12-13.

A crossing's lever is `L` over a lower bound on its sine, with `L`
(`lever_length`, `crates/geom-brep/src/curve_face/composite/walk.rs:846`)
the larger of two sizes. One is the span's farthest point from the
world origin (its cover's distance range) plus the chart frame's
origin's distance from it. The other is the form's constants (the
radius, or the larger of a torus's two radii).
The world-origin terms are there because the walk writes the carrier
in the surface's chart frame (`chart`,
`crates/geom-brep/src/curve_face/composite/chart.rs:45`, then each
control point less the frame's origin, turned onto its axes) from
world coordinates, and that writing rounds at the world coordinates'
size. The re-posing is to read the residual in the chart frame as the
model's own data: the carrier's offset from the surface's origin
formed where it rounds at its own size (or held so), so the rows'
terms, and `L`, are of the span's distance from the surface's origin
plus its radii, and `L` drops the two world-origin terms.

What it buys: a part a kilometre off the origin keeps the lever of the
same part at the origin, so fewer of its crossings are posed shallow
and placed by the band (F1's measured split is 2,470 steep to 13
shallow over the suites at the default ε, every shallow one a
deliberately shallow fixture). What it costs: the offset has to be
formed once per carrier at the scalar, ahead of the turn onto the
axes, and the README's re-posing paragraph's reading of a far
coordinate's rounding has to be shown to cover it.

Not blocked; P3 because no row is known that this would turn from a
refusal into an answer.

## After PR 9181 (2026-12-14)

The designers agreed in round 4 that the residual should be formed locally. 9181's first diff put that into "Float rounding" as a sentence. The ruled text drops it, for three reasons:
- Under "no" it carries no weight in the decision.
- "A formula that loses digits where its result is decided … is re-posed" already covers it.
- Main does not do it yet: `walk.rs` forms `implicit_residual(surface, net.eval(t))` in world coordinates, and `lever_length` charges the world coordinate and the chart origin.

So this stays a conditioning row. It now matters chiefly to `slope_lever`'s monotone verdict and to how far past the reach a stored root can miss.
